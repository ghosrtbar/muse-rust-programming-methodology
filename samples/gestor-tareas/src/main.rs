//! Gestor de tareas CLI en JSON, solo std (parser propio del formato).
use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

#[derive(Debug, Clone, PartialEq)]
struct Tarea {
    id: u64,
    titulo: String,
    prioridad: String,
    hecha: bool,
}

const PRIORIDADES: [&str; 3] = ["baja", "media", "alta"];
const TITULO_MAX: usize = 200;
const AYUDA: &str = "Uso: gestor-tareas [--archivo RUTA] <comando>\n  agregar \"título\" [--prioridad baja|media|alta]\n  listar\n  editar ID [\"nuevo título\"] [--prioridad P]\n  completar ID\n  eliminar ID\n  ayuda";

/// Bloqueo entre procesos: flock del sistema (std `File::try_lock`)
/// sobre el archivo .lock. El núcleo lo libera al morir el proceso,
/// así un bloqueo huérfano se recupera solo, sin borrar nada.
/// El .lock queda en disco a propósito: borrarlo con el bloqueo
/// tomado rompería la exclusión (otro proceso crearía otro inode).
struct Bloqueo { _archivo: fs::File } // se guarda para mantener el flock
impl Bloqueo {
    fn tomar(ruta: &Path) -> Result<Self, String> {
        Self::intentar(ruta, 100)
    }
    fn intentar(ruta: &Path, intentos: u32) -> Result<Self, String> {
        let lock = ruta.with_extension("lock");
        let archivo = fs::OpenOptions::new().write(true).create(true).truncate(false).open(&lock)
            .map_err(|e| format!("no se pudo bloquear {}: {e}", lock.display()))?;
        for _ in 0..intentos {
            match archivo.try_lock() {
                Ok(()) => return Ok(Bloqueo { _archivo: archivo }),
                Err(fs::TryLockError::WouldBlock) => {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                Err(fs::TryLockError::Error(e)) => {
                    return Err(format!("no se pudo bloquear {}: {e}", lock.display()));
                }
            }
        }
        Err(format!("otro proceso usa {} (espera agotada)", ruta.display()))
    }
}

fn validar_titulo(t: &str) -> Result<String, String> {
    let t = t.trim();
    if t.is_empty() {
        return Err("el título no puede estar vacío".into());
    }
    if t.chars().count() > TITULO_MAX {
        return Err(format!("el título supera {TITULO_MAX} caracteres"));
    }
    Ok(t.to_string())
}

fn validar_prioridad(p: &str) -> Result<String, String> {
    let p = p.to_lowercase();
    if PRIORIDADES.contains(&p.as_str()) {
        Ok(p)
    } else {
        Err(format!("prioridad inválida: {p} (baja, media o alta)"))
    }
}

fn parse_id(s: &str) -> Result<u64, String> {
    match s.parse::<u64>() {
        Ok(0) | Err(_) => Err(format!("id inválido: {s} (entero mayor que 0)")),
        Ok(n) => Ok(n),
    }
}

fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn a_json(tareas: &[Tarea]) -> String {
    if tareas.is_empty() {
        return "[]\n".into();
    }
    let mut s = String::from("[\n");
    for (i, t) in tareas.iter().enumerate() {
        s.push_str(&format!(
            "  {{\"id\": {}, \"titulo\": \"{}\", \"prioridad\": \"{}\", \"hecha\": {}}}{}\n",
            t.id,
            escapar(&t.titulo),
            t.prioridad,
            t.hecha,
            if i + 1 < tareas.len() { "," } else { "" }
        ));
    }
    s.push_str("]\n");
    s
}

struct Parser<'a> {
    b: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn error(&self, msg: &str) -> String {
        format!("archivo corrupto: {msg} (posición {})", self.pos)
    }
    fn espacios(&mut self) {
        while self.pos < self.b.len() && self.b[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
    fn espera(&mut self, c: u8) -> Result<(), String> {
        self.espacios();
        if self.pos < self.b.len() && self.b[self.pos] == c {
            self.pos += 1;
            Ok(())
        } else {
            Err(self.error(&format!("se esperaba '{}'", c as char)))
        }
    }
    fn cadena(&mut self) -> Result<String, String> {
        self.espera(b'"')?;
        let mut out = String::new();
        loop {
            let Some(&c) = self.b.get(self.pos) else {
                return Err(self.error("cadena sin cerrar"));
            };
            self.pos += 1;
            match c {
                b'"' => return Ok(out),
                b'\\' => {
                    let Some(&e) = self.b.get(self.pos) else {
                        return Err(self.error("escape incompleto"));
                    };
                    self.pos += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'u' => {
                            let hex = self.b.get(self.pos..self.pos + 4)
                                .ok_or_else(|| self.error("\\u incompleto"))?;
                            let hex = std::str::from_utf8(hex)
                                .map_err(|_| self.error("\\u inválido"))?;
                            let n = u32::from_str_radix(hex, 16)
                                .map_err(|_| self.error("\\u inválido"))?;
                            self.pos += 4;
                            if (0xD800..0xDC00).contains(&n) {
                                // Par subrogado: \uXXXX\uXXXX = un carácter.
                                if !self.b[self.pos..].starts_with(b"\\u") {
                                    return Err(self.error("subrogado sin pareja"));
                                }
                                let hex2 = self.b.get(self.pos + 2..self.pos + 6)
                                    .ok_or_else(|| self.error("\\u incompleto"))?;
                                let bajo = u32::from_str_radix(
                                    std::str::from_utf8(hex2).map_err(|_| self.error("\\u inválido"))?,
                                    16).map_err(|_| self.error("\\u inválido"))?;
                                if !(0xDC00..0xE000).contains(&bajo) {
                                    return Err(self.error("subrogado sin pareja"));
                                }
                                self.pos += 6;
                                let c = 0x10000 + ((n - 0xD800) << 10) + (bajo - 0xDC00);
                                out.push(char::from_u32(c).unwrap());
                            } else {
                                out.push(char::from_u32(n)
                                    .ok_or_else(|| self.error("\\u fuera de rango"))?);
                            }
                        }
                        _ => return Err(self.error("escape desconocido")),
                    }
                }
                c if c < 0x20 => return Err(self.error("control sin escapar en cadena")),
                _ => {
                    // Carácter UTF-8: longitud según el primer byte.
                    let inicio = self.pos - 1;
                    let len = match c { 0..=0x7F => 1, 0xC0..=0xDF => 2, 0xE0..=0xEF => 3, _ => 4 };
                    let bytes = self.b.get(inicio..inicio + len)
                        .ok_or_else(|| self.error("UTF-8 incompleto"))?;
                    let ch = std::str::from_utf8(bytes)
                        .map_err(|_| self.error("UTF-8 inválido"))?
                        .chars().next().unwrap();
                    out.push(ch);
                    self.pos = inicio + len;
                }
            }
        }
    }
    fn numero(&mut self) -> Result<u64, String> {
        self.espacios();
        let inicio = self.pos;
        while self.pos < self.b.len() && self.b[self.pos].is_ascii_digit() {
            self.pos += 1;
        }
        if inicio == self.pos {
            return Err(self.error("se esperaba un número"));
        }
        if self.pos - inicio > 1 && self.b[inicio] == b'0' {
            return Err(self.error("número con cero inicial"));
        }
        std::str::from_utf8(&self.b[inicio..self.pos]).unwrap()
            .parse().map_err(|_| self.error("número fuera de rango"))
    }
    fn booleano(&mut self) -> Result<bool, String> {
        self.espacios();
        for (txt, val) in [("true", true), ("false", false)] {
            if self.b[self.pos..].starts_with(txt.as_bytes()) {
                self.pos += txt.len();
                return Ok(val);
            }
        }
        Err(self.error("se esperaba true o false"))
    }
}

fn desde_json(texto: &str) -> Result<Vec<Tarea>, String> {
    let mut p = Parser { b: texto.as_bytes(), pos: 0 };
    let mut tareas = Vec::new();
    p.espera(b'[')?;
    p.espacios();
    if p.espera(b']').is_ok() {
        p.espacios();
        if p.pos != p.b.len() {
            return Err(p.error("sobra contenido tras ]"));
        }
        return Ok(tareas);
    }
    loop {
        p.espera(b'{')?;
        let (mut id, mut titulo, mut prioridad, mut hecha) = (None, None, None, None);
        loop {
            let clave = p.cadena()?;
            p.espera(b':')?;
            let repetida = match clave.as_str() {
                "id" => id.replace(p.numero()?).is_some(),
                "titulo" => titulo.replace(p.cadena()?).is_some(),
                "prioridad" => prioridad.replace(p.cadena()?).is_some(),
                "hecha" => hecha.replace(p.booleano()?).is_some(),
                otra => return Err(p.error(&format!("campo desconocido: {otra}"))),
            };
            if repetida {
                return Err(p.error(&format!("campo repetido: {clave}")));
            }
            p.espacios();
            if p.espera(b',').is_err() {
                break;
            }
        }
        p.espera(b'}')?;
        let tarea = Tarea {
            id: id.ok_or_else(|| p.error("falta id"))?,
            titulo: validar_titulo(&titulo.ok_or_else(|| p.error("falta titulo"))?)
                .map_err(|e| p.error(&e))?,
            prioridad: validar_prioridad(&prioridad.ok_or_else(|| p.error("falta prioridad"))?)
                .map_err(|e| p.error(&e))?,
            hecha: hecha.ok_or_else(|| p.error("falta hecha"))?,
        };
        if tarea.id == 0 || tareas.iter().any(|t: &Tarea| t.id == tarea.id) {
            return Err(p.error("id cero o duplicado"));
        }
        tareas.push(tarea);
        p.espacios();
        if p.espera(b',').is_err() {
            break;
        }
    }
    p.espera(b']')?;
    p.espacios();
    if p.pos != p.b.len() {
        return Err(p.error("sobra contenido tras ]"));
    }
    Ok(tareas)
}

fn cargar(ruta: &Path) -> Result<Vec<Tarea>, String> {
    match fs::read_to_string(ruta) {
        Ok(texto) => desde_json(&texto),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("no se pudo leer {}: {e}", ruta.display())),
    }
}

fn guardar(ruta: &Path, tareas: &[Tarea]) -> Result<(), String> {
    // Enlace: guardar en el destino, no reemplazar el enlace.
    let destino = fs::canonicalize(ruta).unwrap_or_else(|_| ruta.to_path_buf());
    // Atómico: temporal único exclusivo + renombrar.
    let tmp = destino.with_extension(format!("tmp.{}", std::process::id()));
    let mut f = fs::OpenOptions::new().write(true).create_new(true).open(&tmp)
        .map_err(|e| format!("no se pudo escribir {}: {e}", tmp.display()))?;
    use std::io::Write;
    let escrito = f.write_all(a_json(tareas).as_bytes()).and_then(|_| f.sync_all());
    drop(f);
    if let Err(e) = escrito {
        fs::remove_file(&tmp).ok();
        return Err(format!("no se pudo escribir {}: {e}", tmp.display()));
    }
    if let Ok(meta) = fs::metadata(&destino) {
        fs::set_permissions(&tmp, meta.permissions()).ok();
    }
    fs::rename(&tmp, &destino).map_err(|e| {
        fs::remove_file(&tmp).ok();
        format!("no se pudo guardar {}: {e}", destino.display())
    })
}

fn buscar(tareas: &mut [Tarea], id: u64) -> Result<&mut Tarea, String> {
    tareas.iter_mut().find(|t| t.id == id)
        .ok_or_else(|| format!("no existe la tarea {id}"))
}

fn extraer_prioridad(args: &[String]) -> Result<(Option<String>, Vec<String>), String> {
    let mut prioridad = None;
    let mut resto = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--" {
            resto.extend_from_slice(&args[i + 1..]);
            break;
        } else if args[i] == "--prioridad" {
            if prioridad.is_some() {
                return Err("--prioridad repetida".into());
            }
            let v = args.get(i + 1).ok_or("--prioridad necesita un valor")?;
            prioridad = Some(validar_prioridad(v)?);
            i += 2;
        } else if args[i].starts_with("--") {
            return Err(format!("opción desconocida: {}", args[i]));
        } else {
            resto.push(args[i].clone());
            i += 1;
        }
    }
    Ok((prioridad, resto))
}

fn ejecutar(ruta: &Path, args: &[String]) -> Result<String, String> {
    let (cmd, resto) = args.split_first().ok_or("falta el comando (prueba: ayuda)")?;
    if matches!(cmd.as_str(), "ayuda" | "--help" | "-h") {
        if !resto.is_empty() {
            return Err("uso: ayuda".into());
        }
        return Ok(AYUDA.into());
    }
    let _bloqueo = Bloqueo::tomar(ruta)?;
    let mut tareas = cargar(ruta)?;
    match cmd.as_str() {
        "agregar" => {
            let (prioridad, pos) = extraer_prioridad(resto)?;
            if pos.len() != 1 {
                return Err("uso: agregar \"título\" [--prioridad baja|media|alta]".into());
            }
            let id = tareas.iter().map(|t| t.id).max().unwrap_or(0).checked_add(1)
                .ok_or("no quedan ids disponibles")?;
            tareas.push(Tarea {
                id,
                titulo: validar_titulo(&pos[0])?,
                prioridad: prioridad.unwrap_or_else(|| "media".into()),
                hecha: false,
            });
            guardar(ruta, &tareas)?;
            Ok(format!("Agregada tarea {id}."))
        }
        "listar" => {
            if !resto.is_empty() {
                return Err("uso: listar".into());
            }
            if tareas.is_empty() {
                return Ok("Sin tareas.".into());
            }
            Ok(tareas.iter().map(|t| format!(
                "{} [{}] ({}) {}",
                t.id,
                if t.hecha { "x" } else { " " },
                t.prioridad,
                t.titulo
            )).collect::<Vec<_>>().join("\n"))
        }
        "editar" => {
            let (prioridad, pos) = extraer_prioridad(resto)?;
            if pos.is_empty() || pos.len() > 2 || (pos.len() == 1 && prioridad.is_none()) {
                return Err("uso: editar ID [\"nuevo título\"] [--prioridad P]".into());
            }
            let id = parse_id(&pos[0])?;
            let nuevo = pos.get(1).map(|t| validar_titulo(t)).transpose()?;
            let t = buscar(&mut tareas, id)?;
            if let Some(titulo) = nuevo {
                t.titulo = titulo;
            }
            if let Some(p) = prioridad {
                t.prioridad = p;
            }
            guardar(ruta, &tareas)?;
            Ok(format!("Editada tarea {id}."))
        }
        "completar" | "eliminar" => {
            if resto.len() != 1 {
                return Err(format!("uso: {cmd} ID"));
            }
            let id = parse_id(&resto[0])?;
            if cmd == "completar" {
                buscar(&mut tareas, id)?.hecha = true;
                guardar(ruta, &tareas)?;
                Ok(format!("Completada tarea {id}."))
            } else {
                let antes = tareas.len();
                tareas.retain(|t| t.id != id);
                if tareas.len() == antes {
                    return Err(format!("no existe la tarea {id}"));
                }
                guardar(ruta, &tareas)?;
                Ok(format!("Eliminada tarea {id}."))
            }
        }
        otro => Err(format!("comando desconocido: {otro} (prueba: ayuda)")),
    }
}

fn main() {
    let args: Vec<String> = std::env::args_os().skip(1)
        .map(|a| a.into_string().unwrap_or_else(|_| {
            eprintln!("Error: argumento con UTF-8 inválido");
            exit(1);
        })).collect();
    let (ruta, resto): (PathBuf, &[String]) = if args.first().map(|s| s.as_str()) == Some("--archivo") {
        match args.get(1) {
            Some(r) => (PathBuf::from(r), &args[2..]),
            None => {
                eprintln!("Error: --archivo necesita una ruta");
                exit(1);
            }
        }
    } else {
        (PathBuf::from("tareas.json"), &args)
    };
    match ejecutar(&ruta, resto) {
        Ok(salida) => {
            use std::io::Write;
            writeln!(std::io::stdout(), "{salida}").ok();
        }
        Err(e) => {
            eprintln!("Error: {e}");
            exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tarea(id: u64, titulo: &str) -> Tarea {
        Tarea { id, titulo: titulo.into(), prioridad: "media".into(), hecha: false }
    }

    #[test]
    fn validaciones() {
        assert!(validar_titulo("  ").is_err());
        assert!(validar_titulo(&"x".repeat(201)).is_err());
        assert_eq!(validar_titulo("  hola ").unwrap(), "hola");
        assert_eq!(validar_prioridad("ALTA").unwrap(), "alta");
        assert!(validar_prioridad("urgente").is_err());
        assert!(parse_id("0").is_err());
        assert!(parse_id("-1").is_err());
        assert!(parse_id("abc").is_err());
    }

    #[test]
    fn json_ida_y_vuelta() {
        let tareas = vec![tarea(1, "comprar \"pan\" \\ ñ\nfin"), tarea(2, "segunda")];
        assert_eq!(desde_json(&a_json(&tareas)).unwrap(), tareas);
        assert_eq!(desde_json("[]").unwrap(), Vec::new());
        // Espacios y orden de campos distintos.
        let t = desde_json("[ { \"hecha\" : true, \"titulo\" : \"a\", \"id\" : 7, \"prioridad\" : \"alta\" } ]").unwrap();
        assert_eq!(t[0].id, 7);
        assert!(t[0].hecha);
    }

    #[test]
    fn json_corrupto() {
        for malo in ["", "[{]", "[{\"id\":1}]", "[] sobra",
                     "[{\"id\":1,\"titulo\":\"a\",\"prioridad\":\"media\",\"hecha\":false},\
                      {\"id\":1,\"titulo\":\"b\",\"prioridad\":\"media\",\"hecha\":false}]",
                     "[{\"id\":1,\"titulo\":\"a\",\"prioridad\":\"x\",\"hecha\":false}]"] {
            assert!(desde_json(malo).is_err(), "debía fallar: {malo}");
        }
    }

    #[test]
    fn bloqueo_huerfano_y_vivo() {
        let dir = std::env::temp_dir().join(format!("gestor-lock-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let ruta = dir.join("t.json");
        // Huérfano: .lock vacío de un proceso muerto (o de la versión
        // anterior) no bloquea; se recupera solo.
        fs::write(dir.join("t.lock"), "").unwrap();
        let args = vec!["agregar".to_string(), "tras huérfano".to_string()];
        ejecutar(&ruta, &args).unwrap();
        // Vivo: con el bloqueo tomado, otro intento respeta y falla.
        let _vivo = Bloqueo::tomar(&ruta).unwrap();
        assert!(Bloqueo::intentar(&ruta, 2).is_err());
        drop(_vivo);
        assert!(Bloqueo::intentar(&ruta, 2).is_ok());
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn flujo_completo_en_archivo() {
        let dir = std::env::temp_dir().join(format!("gestor-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let ruta = dir.join("t.json");
        let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(ejecutar(&ruta, &args(&["listar"])).unwrap().contains("Sin tareas"));
        ejecutar(&ruta, &args(&["agregar", "primera", "--prioridad", "alta"])).unwrap();
        ejecutar(&ruta, &args(&["agregar", "segunda"])).unwrap();
        ejecutar(&ruta, &args(&["editar", "2", "segunda editada"])).unwrap();
        ejecutar(&ruta, &args(&["completar", "1"])).unwrap();
        let lista = ejecutar(&ruta, &args(&["listar"])).unwrap();
        assert!(lista.contains("1 [x] (alta) primera"), "{lista}");
        assert!(lista.contains("2 [ ] (media) segunda editada"), "{lista}");
        ejecutar(&ruta, &args(&["eliminar", "1"])).unwrap();
        assert!(ejecutar(&ruta, &args(&["eliminar", "1"])).is_err());
        assert!(ejecutar(&ruta, &args(&["agregar", ""])).is_err());
        assert!(ejecutar(&ruta, &args(&["inventado"])).is_err());
        // Regresiones de auditoría: subrogados, clave repetida, cero inicial.
        assert_eq!(desde_json("[{\"id\":1,\"titulo\":\"\\ud83d\\ude00\",\"prioridad\":\"alta\",\"hecha\":false}]").unwrap()[0].titulo, "😀");
        assert!(desde_json("[{\"id\":1,\"id\":2,\"titulo\":\"a\",\"prioridad\":\"alta\",\"hecha\":false}]").is_err());
        assert!(desde_json("[{\"id\":01,\"titulo\":\"a\",\"prioridad\":\"alta\",\"hecha\":false}]").is_err());
        // El archivo en disco es JSON válido con una tarea.
        assert_eq!(cargar(&ruta).unwrap().len(), 1);
        fs::remove_dir_all(&dir).ok();
    }
}
