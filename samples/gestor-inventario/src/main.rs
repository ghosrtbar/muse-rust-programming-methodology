//! Gestor de inventario por consola. Sin dependencias: JSON propio,
//! precio en centavos enteros, guardado atómico con bloqueo flock.
use std::collections::HashSet;
use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug, PartialEq)]
struct Producto {
    id: u64,
    nombre: String,
    precio_centavos: u64,
    cantidad: u64,
}

#[derive(Clone, Debug, PartialEq)]
struct Movimiento {
    seq: u64,
    tipo: String, // alta | entrada | salida | eliminacion
    producto_id: u64,
    cantidad: u64,
    motivo: String,
    instante: u64, // segundos desde epoch
}

#[derive(Default, Debug, PartialEq)]
struct Inventario {
    productos: Vec<Producto>,
    movimientos: Vec<Movimiento>,
}

fn ahora() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl Inventario {
    fn buscar_id(&self, id: u64) -> Option<&Producto> {
        self.productos.iter().find(|p| p.id == id)
    }
    fn puede_registrar(&self) -> Result<(), String> {
        if self.movimientos.iter().any(|m| m.seq == u64::MAX) {
            return Err("historial lleno: seq máximo alcanzado".into());
        }
        Ok(())
    }
    fn registrar(&mut self, tipo: &str, id: u64, cantidad: u64, motivo: &str) {
        let seq = self.movimientos.iter().map(|m| m.seq).max().map_or(1, |m| m + 1);
        self.movimientos.push(Movimiento {
            seq,
            tipo: tipo.to_string(),
            producto_id: id,
            cantidad,
            motivo: motivo.to_string(),
            instante: ahora(),
        });
    }
    fn agregar(&mut self, p: Producto) -> Result<(), String> {
        if self.buscar_id(p.id).is_some() {
            return Err(format!("ya existe un producto con ID {}", p.id));
        }
        if self.movimientos.iter().any(|m| m.producto_id == p.id) {
            return Err(format!(
                "el ID {} ya se usó antes; no se reutiliza para no confundir el historial",
                p.id
            ));
        }
        self.puede_registrar()?;
        let (id, cant) = (p.id, p.cantidad);
        self.productos.push(p);
        self.registrar("alta", id, cant, "registro inicial");
        Ok(())
    }
    fn actualizar(
        &mut self,
        id: u64,
        nombre: Option<String>,
        precio: Option<u64>,
    ) -> Result<(), String> {
        let p = self
            .productos
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or_else(|| format!("no existe producto con ID {id}"))?;
        if let Some(n) = nombre {
            p.nombre = n;
        }
        if let Some(pr) = precio {
            p.precio_centavos = pr;
        }
        Ok(())
    }
    fn eliminar(&mut self, id: u64) -> Result<(), String> {
        let pos = self
            .productos
            .iter()
            .position(|p| p.id == id)
            .ok_or_else(|| format!("no existe producto con ID {id}"))?;
        self.puede_registrar()?;
        let p = self.productos.remove(pos);
        self.registrar("eliminacion", id, p.cantidad, "producto eliminado");
        Ok(())
    }
    fn mover(&mut self, id: u64, cantidad: u64, entrada: bool, motivo: &str) -> Result<(), String> {
        if cantidad == 0 {
            return Err("la cantidad del movimiento debe ser mayor que cero".into());
        }
        self.puede_registrar()?;
        let p = self
            .productos
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or_else(|| format!("no existe producto con ID {id}"))?;
        if entrada {
            p.cantidad = p
                .cantidad
                .checked_add(cantidad)
                .ok_or("la cantidad desborda el máximo permitido")?;
        } else {
            if cantidad > p.cantidad {
                return Err(format!(
                    "salida de {cantidad} supera el stock {} del producto {id}",
                    p.cantidad
                ));
            }
            p.cantidad -= cantidad;
        }
        self.registrar(if entrada { "entrada" } else { "salida" }, id, cantidad, motivo);
        Ok(())
    }
    fn buscar_texto(&self, texto: &str) -> Vec<&Producto> {
        if let Ok(id) = texto.parse::<u64>() {
            return self.buscar_id(id).into_iter().collect();
        }
        let t = texto.to_lowercase();
        self.productos
            .iter()
            .filter(|p| p.nombre.to_lowercase().contains(&t))
            .collect()
    }
}

// ---------- validación de entrada ----------
fn parse_id(s: &str) -> Result<u64, String> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("ID inválido: {s}"));
    }
    let id: u64 = s.parse().map_err(|_| format!("ID inválido: {s}"))?;
    if id == 0 {
        return Err("el ID debe ser mayor que cero".into());
    }
    Ok(id)
}
fn parse_cantidad(s: &str) -> Result<u64, String> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("cantidad inválida: {s} (entero >= 0)"));
    }
    s.parse::<u64>()
        .map_err(|_| format!("cantidad inválida: {s} (entero >= 0)"))
}
fn parse_motivo(s: &str) -> Result<String, String> {
    let m = s.trim();
    if m.is_empty() || m.chars().count() > 200 || m.chars().any(|c| c.is_control()) {
        return Err("el motivo debe tener entre 1 y 200 caracteres sin controles".into());
    }
    Ok(m.to_string())
}
fn parse_nombre(s: &str) -> Result<String, String> {
    let n = s.trim();
    if n.is_empty() || n.chars().count() > 100 || n.chars().any(|c| c.is_control()) {
        return Err("el nombre debe tener entre 1 y 100 caracteres".into());
    }
    Ok(n.to_string())
}
/// "12", "12.5", "12.50" -> centavos. Sin flotantes, sin negativos.
fn parse_precio(s: &str) -> Result<u64, String> {
    let err = || format!("precio inválido: {s} (ejemplo 12.50)");
    let (entero, frac) = match s.split_once('.') {
        Some((e, f)) => (e, f),
        None => (s, ""),
    };
    if entero.is_empty()
        || !entero.bytes().all(|b| b.is_ascii_digit())
        || frac.len() > 2
        || !frac.bytes().all(|b| b.is_ascii_digit())
        || (s.contains('.') && frac.is_empty())
    {
        return Err(err());
    }
    let e: u64 = entero.parse().map_err(|_| err())?;
    let f: u64 = if frac.is_empty() {
        0
    } else {
        frac.parse::<u64>().map_err(|_| err())? * if frac.len() == 1 { 10 } else { 1 }
    };
    e.checked_mul(100)
        .and_then(|v| v.checked_add(f))
        .ok_or_else(err)
}
fn fmt_precio(centavos: u64) -> String {
    format!("{}.{:02}", centavos / 100, centavos % 100)
}

// ---------- JSON propio (solo este esquema) ----------
fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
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
fn a_json(inv: &Inventario) -> String {
    let mut s = String::from("{\"productos\":[");
    for (i, p) in inv.productos.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!(
            "{{\"id\":{},\"nombre\":\"{}\",\"precio_centavos\":{},\"cantidad\":{}}}",
            p.id,
            escapar(&p.nombre),
            p.precio_centavos,
            p.cantidad
        ));
    }
    s.push_str("],\"movimientos\":[");
    for (i, m) in inv.movimientos.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!(
            "{{\"seq\":{},\"tipo\":\"{}\",\"producto_id\":{},\"cantidad\":{},\"motivo\":\"{}\",\"instante\":{}}}",
            m.seq,
            escapar(&m.tipo),
            m.producto_id,
            m.cantidad,
            escapar(&m.motivo),
            m.instante
        ));
    }
    s.push_str("]}\n");
    s
}

struct Parser<'a> {
    b: &'a [u8],
    pos: usize,
}
impl<'a> Parser<'a> {
    fn ws(&mut self) {
        while self.pos < self.b.len() && matches!(self.b[self.pos], b' ' | b'\t' | b'\n' | b'\r') {
            self.pos += 1;
        }
    }
    fn esperar(&mut self, c: u8) -> Result<(), String> {
        self.ws();
        if self.pos < self.b.len() && self.b[self.pos] == c {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("JSON inválido en la posición {}", self.pos))
        }
    }
    fn mirar(&mut self) -> Option<u8> {
        self.ws();
        self.b.get(self.pos).copied()
    }
    fn cadena(&mut self) -> Result<String, String> {
        self.esperar(b'"')?;
        let mut out = String::new();
        loop {
            let c = *self.b.get(self.pos).ok_or("cadena sin cerrar")?;
            self.pos += 1;
            match c {
                b'"' => return Ok(out),
                b'\\' => {
                    let e = *self.b.get(self.pos).ok_or("escape incompleto")?;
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
                            let hex = self
                                .b
                                .get(self.pos..self.pos + 4)
                                .ok_or("escape \\u incompleto")?;
                            let hex = std::str::from_utf8(hex).map_err(|_| "escape \\u inválido")?;
                            let mut code =
                                u32::from_str_radix(hex, 16).map_err(|_| "escape \\u inválido")?;
                            self.pos += 4;
                            if (0xD800..0xDC00).contains(&code) {
                                // par sustituto
                                if self.b.get(self.pos..self.pos + 2) == Some(b"\\u") {
                                    let hex2 = self
                                        .b
                                        .get(self.pos + 2..self.pos + 6)
                                        .ok_or("par sustituto incompleto")?;
                                    let hex2 = std::str::from_utf8(hex2)
                                        .map_err(|_| "par sustituto inválido")?;
                                    let bajo = u32::from_str_radix(hex2, 16)
                                        .map_err(|_| "par sustituto inválido")?;
                                    if !(0xDC00..0xE000).contains(&bajo) {
                                        return Err("par sustituto inválido".into());
                                    }
                                    code = 0x10000 + ((code - 0xD800) << 10) + (bajo - 0xDC00);
                                    self.pos += 6;
                                } else {
                                    return Err("sustituto alto sin pareja".into());
                                }
                            }
                            out.push(char::from_u32(code).ok_or("carácter \\u inválido")?);
                        }
                        _ => return Err("escape inválido".into()),
                    }
                }
                c if c < 0x20 => return Err("carácter de control crudo en cadena".into()),
                _ => {
                    // byte UTF-8: reunir la secuencia completa
                    let inicio = self.pos - 1;
                    let extra = if c >= 0xF0 {
                        3
                    } else if c >= 0xE0 {
                        2
                    } else if c >= 0xC0 {
                        1
                    } else {
                        0
                    };
                    let fin = inicio + 1 + extra;
                    let trozo = self.b.get(inicio..fin).ok_or("UTF-8 truncado")?;
                    out.push_str(std::str::from_utf8(trozo).map_err(|_| "UTF-8 inválido")?);
                    self.pos = fin;
                }
            }
        }
    }
    fn numero(&mut self) -> Result<u64, String> {
        self.ws();
        let inicio = self.pos;
        while self.pos < self.b.len() && self.b[self.pos].is_ascii_digit() {
            self.pos += 1;
        }
        if inicio == self.pos {
            return Err(format!("se esperaba un número en la posición {inicio}"));
        }
        if self.pos - inicio > 1 && self.b[inicio] == b'0' {
            return Err("número con ceros a la izquierda".into());
        }
        std::str::from_utf8(&self.b[inicio..self.pos])
            .unwrap()
            .parse::<u64>()
            .map_err(|_| "número fuera de rango".to_string())
    }
    /// Objeto plano clave -> valor (cadena o número), en cualquier orden.
    fn objeto(&mut self) -> Result<Vec<(String, Valor)>, String> {
        self.esperar(b'{')?;
        let mut pares = Vec::new();
        if self.mirar() == Some(b'}') {
            self.pos += 1;
            return Ok(pares);
        }
        loop {
            let clave = self.cadena()?;
            self.esperar(b':')?;
            let valor = if self.mirar() == Some(b'"') {
                Valor::Texto(self.cadena()?)
            } else {
                Valor::Numero(self.numero()?)
            };
            if pares.iter().any(|(k, _)| *k == clave) {
                return Err(format!("clave duplicada: {clave}"));
            }
            pares.push((clave, valor));
            match self.mirar() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(pares);
                }
                _ => return Err("se esperaba ',' o '}' en objeto".into()),
            }
        }
    }
    fn lista_objetos(&mut self) -> Result<Vec<Vec<(String, Valor)>>, String> {
        self.esperar(b'[')?;
        let mut lista = Vec::new();
        if self.mirar() == Some(b']') {
            self.pos += 1;
            return Ok(lista);
        }
        loop {
            lista.push(self.objeto()?);
            match self.mirar() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(lista);
                }
                _ => return Err("se esperaba ',' o ']' en lista".into()),
            }
        }
    }
}
enum Valor {
    Texto(String),
    Numero(u64),
}
fn campo_num(pares: &[(String, Valor)], clave: &str) -> Result<u64, String> {
    pares
        .iter()
        .find(|(k, _)| k == clave)
        .and_then(|(_, v)| match v {
            Valor::Numero(n) => Some(*n),
            _ => None,
        })
        .ok_or_else(|| format!("falta el campo numérico {clave}"))
}
fn campo_txt(pares: &[(String, Valor)], clave: &str) -> Result<String, String> {
    pares
        .iter()
        .find(|(k, _)| k == clave)
        .and_then(|(_, v)| match v {
            Valor::Texto(t) => Some(t.clone()),
            _ => None,
        })
        .ok_or_else(|| format!("falta el campo de texto {clave}"))
}

fn campos_exactos(pares: &[(String, Valor)], esperados: &[&str]) -> Result<(), String> {
    if pares.len() != esperados.len()
        || !esperados.iter().all(|e| pares.iter().any(|(k, _)| k == e))
    {
        return Err("campos inesperados o faltantes en un objeto".into());
    }
    Ok(())
}
fn desde_json(texto: &str) -> Result<Inventario, String> {
    let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);
    if texto.trim().is_empty() {
        return Ok(Inventario::default());
    }
    let mut p = Parser {
        b: texto.as_bytes(),
        pos: 0,
    };
    p.esperar(b'{')?;
    if p.mirar() == Some(b'}') {
        return Err("faltan claves productos/movimientos".into());
    }
    let mut inv = Inventario::default();
    let (mut ids, mut seqs) = (HashSet::new(), HashSet::new());
    let (mut vio_productos, mut vio_movimientos) = (false, false);
    loop {
        let clave = p.cadena()?;
        p.esperar(b':')?;
        match clave.as_str() {
            "productos" => {
                if vio_productos {
                    return Err("clave duplicada: productos".into());
                }
                vio_productos = true;
                for pares in p.lista_objetos()? {
                    campos_exactos(&pares, &["id", "nombre", "precio_centavos", "cantidad"])?;
                    let nombre_crudo = campo_txt(&pares, "nombre")?;
                    if nombre_crudo.trim() != nombre_crudo {
                        return Err("nombre con espacios extremos en el archivo".into());
                    }
                    let prod = Producto {
                        id: campo_num(&pares, "id")?,
                        nombre: parse_nombre(&nombre_crudo)?,
                        precio_centavos: campo_num(&pares, "precio_centavos")?,
                        cantidad: campo_num(&pares, "cantidad")?,
                    };
                    if prod.id == 0 {
                        return Err("producto con ID cero en el archivo".into());
                    }
                    if !ids.insert(prod.id) {
                        return Err(format!("ID duplicado {} en el archivo", prod.id));
                    }
                    inv.productos.push(prod);
                }
            }
            "movimientos" => {
                if vio_movimientos {
                    return Err("clave duplicada: movimientos".into());
                }
                vio_movimientos = true;
                for pares in p.lista_objetos()? {
                    campos_exactos(
                        &pares,
                        &["seq", "tipo", "producto_id", "cantidad", "motivo", "instante"],
                    )?;
                    let tipo = campo_txt(&pares, "tipo")?;
                    if !matches!(tipo.as_str(), "alta" | "entrada" | "salida" | "eliminacion") {
                        return Err(format!("tipo de movimiento desconocido: {tipo}"));
                    }
                    let mov = Movimiento {
                        seq: campo_num(&pares, "seq")?,
                        tipo,
                        producto_id: campo_num(&pares, "producto_id")?,
                        cantidad: campo_num(&pares, "cantidad")?,
                        motivo: parse_motivo(&campo_txt(&pares, "motivo")?)?,
                        instante: campo_num(&pares, "instante")?,
                    };
                    if mov.seq == 0 || mov.producto_id == 0 {
                        return Err("movimiento con seq o producto_id cero".into());
                    }
                    if matches!(mov.tipo.as_str(), "entrada" | "salida") && mov.cantidad == 0 {
                        return Err("movimiento de entrada/salida con cantidad cero".into());
                    }
                    if !seqs.insert(mov.seq) {
                        return Err(format!("seq duplicado {} en el archivo", mov.seq));
                    }
                    inv.movimientos.push(mov);
                }
            }
            otra => return Err(format!("clave desconocida en el archivo: {otra}")),
        }
        match p.mirar() {
            Some(b',') => p.pos += 1,
            Some(b'}') => {
                p.pos += 1;
                break;
            }
            _ => return Err("se esperaba ',' o '}'".into()),
        }
    }
    p.ws();
    if p.pos != p.b.len() {
        return Err("contenido extra tras el JSON".into());
    }
    if !vio_productos || !vio_movimientos {
        return Err("faltan claves productos/movimientos".into());
    }
    Ok(inv)
}

// ---------- archivo: bloqueo + guardado atómico ----------
fn bloquear(ruta: &Path) -> Result<File, String> {
    let lock = ruta.with_extension("lock");
    let f = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(&lock)
        .map_err(|e| format!("no se pudo abrir el bloqueo {}: {e}", lock.display()))?;
    for _ in 0..50 {
        match f.try_lock() {
            Ok(()) => return Ok(f),
            Err(std::fs::TryLockError::WouldBlock) => {
                std::thread::sleep(std::time::Duration::from_millis(100))
            }
            Err(e) => return Err(format!("no se pudo bloquear: {e}")),
        }
    }
    Err(format!(
        "otro proceso usa {}; inténtalo de nuevo",
        ruta.display()
    ))
}
fn cargar(ruta: &Path) -> Result<Inventario, String> {
    if let Ok(meta) = fs::metadata(ruta) {
        if !meta.is_file() {
            return Err(format!("{} no es un archivo regular", ruta.display()));
        }
        if meta.len() > 64 * 1024 * 1024 {
            return Err(format!("{} supera 64 MiB", ruta.display()));
        }
    }
    match fs::read_to_string(ruta) {
        Ok(texto) => desde_json(&texto)
            .map_err(|e| format!("{} corrupto ({e}); no se tocó el archivo", ruta.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Inventario::default()),
        Err(e) => Err(format!("no se pudo leer {}: {e}", ruta.display())),
    }
}
fn guardar(ruta: &Path, inv: &Inventario) -> Result<(), String> {
    // temporal único con create_new: nunca sigue un symlink plantado
    let mut temporal = PathBuf::new();
    let mut archivo = None;
    for intento in 0..100u32 {
        temporal = ruta.with_extension(format!("tmp{}-{intento}", std::process::id()));
        match OpenOptions::new().write(true).create_new(true).open(&temporal) {
            Ok(f) => {
                archivo = Some(f);
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("no se pudo crear {}: {e}", temporal.display())),
        }
    }
    let mut f = archivo.ok_or("no se pudo crear un temporal único")?;
    let resultado = (|| -> Result<(), String> {
        f.write_all(a_json(inv).as_bytes())
            .and_then(|_| f.sync_all())
            .map_err(|e| format!("no se pudo escribir {}: {e}", temporal.display()))?;
        if let Ok(meta) = fs::metadata(ruta) {
            let _ = fs::set_permissions(&temporal, meta.permissions());
        }
        drop(f);
        fs::rename(&temporal, ruta)
            .map_err(|e| format!("no se pudo guardar {}: {e}", ruta.display()))?;
        if let Some(dir) = ruta.parent().filter(|d| !d.as_os_str().is_empty()) {
            if let Ok(d) = File::open(dir) {
                let _ = d.sync_all();
            }
        }
        Ok(())
    })();
    if resultado.is_err() {
        let _ = fs::remove_file(&temporal);
    }
    resultado
}

// ---------- CLI ----------
const AYUDA: &str = "\
Gestor de inventario
Uso: gestor-inventario [--archivo RUTA] COMANDO
  agregar ID NOMBRE PRECIO CANTIDAD
  actualizar ID [--nombre N] [--precio P]
  eliminar ID
  entrada ID CANTIDAD [motivo...]
  salida ID CANTIDAD [motivo...]
  listar
  buscar TEXTO          (ID exacto o parte del nombre)
  historial
  ayuda";

fn unir(lineas: Vec<String>, vacio: &str) -> String {
    if lineas.is_empty() {
        vacio.to_string()
    } else {
        lineas.join("\n")
    }
}
fn linea_producto(p: &Producto) -> String {
    format!(
        "{} | {} | {} | {}",
        p.id,
        p.nombre,
        fmt_precio(p.precio_centavos),
        p.cantidad
    )
}

fn ejecutar(args: &[String]) -> Result<String, String> {
    // --archivo solo al principio, una vez: un motivo no redirige nada
    let mut ruta = PathBuf::from("inventario.json");
    let mut resto: &[String] = args;
    if args.first().map(|s| s.as_str()) == Some("--archivo") {
        let v = args.get(1).ok_or("--archivo necesita una ruta")?;
        if v.is_empty() {
            return Err("--archivo no puede estar vacío".into());
        }
        ruta = PathBuf::from(v);
        resto = &args[2..];
    }
    let comando = resto.first().map(|s| s.as_str()).unwrap_or("ayuda");
    if comando == "ayuda" || comando == "--help" || comando == "-h" {
        if resto.len() > 1 {
            return Err(format!("argumentos incorrectos para ayuda\n{AYUDA}"));
        }
        return Ok(AYUDA.to_string());
    }
    let a = &resto[1..];
    let exactos = |n: usize| -> Result<(), String> {
        if a.len() == n {
            Ok(())
        } else {
            Err(format!("argumentos incorrectos para {comando}\n{AYUDA}"))
        }
    };
    // validar argumentos antes de tocar el archivo
    enum Accion {
        Agregar(Producto),
        Actualizar(u64, Option<String>, Option<u64>),
        Eliminar(u64),
        Mover(u64, u64, bool, String),
        Listar,
        Buscar(String),
        Historial,
    }
    let accion = match comando {
        "agregar" => {
            exactos(4)?;
            Accion::Agregar(Producto {
                id: parse_id(&a[0])?,
                nombre: parse_nombre(&a[1])?,
                precio_centavos: parse_precio(&a[2])?,
                cantidad: parse_cantidad(&a[3])?,
            })
        }
        "actualizar" => {
            if a.is_empty() {
                return Err(format!("argumentos incorrectos para actualizar\n{AYUDA}"));
            }
            let id = parse_id(&a[0])?;
            let (mut nombre, mut precio) = (None, None);
            let mut j = 1;
            while j < a.len() {
                match a[j].as_str() {
                    "--nombre" => {
                        if nombre.is_some() {
                            return Err("--nombre repetido".into());
                        }
                        let v = a.get(j + 1).ok_or("--nombre necesita un valor")?;
                        if v.starts_with("--") {
                            return Err("--nombre necesita un valor".into());
                        }
                        nombre = Some(parse_nombre(v)?);
                        j += 2;
                    }
                    "--precio" => {
                        if precio.is_some() {
                            return Err("--precio repetido".into());
                        }
                        precio = Some(parse_precio(
                            a.get(j + 1).ok_or("--precio necesita un valor")?,
                        )?);
                        j += 2;
                    }
                    otro => return Err(format!("opción desconocida: {otro}")),
                }
            }
            if nombre.is_none() && precio.is_none() {
                return Err("actualizar necesita --nombre y/o --precio".into());
            }
            Accion::Actualizar(id, nombre, precio)
        }
        "eliminar" => {
            exactos(1)?;
            Accion::Eliminar(parse_id(&a[0])?)
        }
        "entrada" | "salida" => {
            if a.len() < 2 {
                return Err(format!("argumentos incorrectos para {comando}\n{AYUDA}"));
            }
            Accion::Mover(
                parse_id(&a[0])?,
                parse_cantidad(&a[1])?,
                comando == "entrada",
                if a.len() > 2 {
                    parse_motivo(&a[2..].join(" "))?
                } else {
                    comando.to_string()
                },
            )
        }
        "listar" => {
            exactos(0)?;
            Accion::Listar
        }
        "buscar" => {
            exactos(1)?;
            if a[0].trim().is_empty() {
                return Err("buscar necesita un texto no vacío".into());
            }
            Accion::Buscar(a[0].clone())
        }
        "historial" => {
            exactos(0)?;
            Accion::Historial
        }
        otro => return Err(format!("comando desconocido: {otro}\n{AYUDA}")),
    };

    if matches!(
        ruta.extension().and_then(|e| e.to_str()),
        Some("lock") | Some("tmp")
    ) {
        return Err("la ruta del inventario no puede terminar en .lock ni .tmp".into());
    }
    let ruta = fs::canonicalize(&ruta).unwrap_or(ruta);
    let _bloqueo = bloquear(&ruta)?;
    let mut inv = cargar(&ruta)?;
    let salida = match accion {
        Accion::Listar => unir(
            inv.productos.iter().map(linea_producto).collect(),
            "sin productos",
        ),
        Accion::Buscar(texto) => unir(
            inv.buscar_texto(&texto)
                .iter()
                .map(|p| linea_producto(p))
                .collect(),
            "sin resultados",
        ),
        Accion::Historial => unir(
            inv.movimientos
                .iter()
                .map(|m| {
                    format!(
                        "{} | {} | producto {} | {} | {}",
                        m.seq, m.tipo, m.producto_id, m.cantidad, m.motivo
                    )
                })
                .collect(),
            "sin movimientos",
        ),
        Accion::Agregar(p) => {
            let linea = linea_producto(&p);
            inv.agregar(p)?;
            guardar(&ruta, &inv)?;
            format!("agregado: {linea}")
        }
        Accion::Actualizar(id, nombre, precio) => {
            inv.actualizar(id, nombre, precio)?;
            guardar(&ruta, &inv)?;
            format!("actualizado: {}", linea_producto(inv.buscar_id(id).unwrap()))
        }
        Accion::Eliminar(id) => {
            inv.eliminar(id)?;
            guardar(&ruta, &inv)?;
            format!("eliminado: {id}")
        }
        Accion::Mover(id, cantidad, entrada, motivo) => {
            inv.mover(id, cantidad, entrada, &motivo)?;
            guardar(&ruta, &inv)?;
            format!(
                "{} registrada: {}",
                if entrada { "entrada" } else { "salida" },
                linea_producto(inv.buscar_id(id).unwrap())
            )
        }
    };
    Ok(salida)
}

fn main() -> ExitCode {
    let mut args: Vec<String> = Vec::new();
    for a in env::args_os().skip(1) {
        match a.into_string() {
            Ok(s) => args.push(s),
            Err(_) => {
                eprintln!("error: argumento no UTF-8");
                return ExitCode::FAILURE;
            }
        }
    }
    match ejecutar(&args) {
        Ok(texto) => {
            use std::io::Write as _;
            let _ = writeln!(std::io::stdout().lock(), "{texto}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inv_demo() -> Inventario {
        let mut inv = Inventario::default();
        inv.agregar(Producto {
            id: 1,
            nombre: "Tornillos".into(),
            precio_centavos: 1250,
            cantidad: 100,
        })
        .unwrap();
        inv
    }

    #[test]
    fn precio_sin_flotantes() {
        assert_eq!(parse_precio("12").unwrap(), 1200);
        assert_eq!(parse_precio("12.5").unwrap(), 1250);
        assert_eq!(parse_precio("0.07").unwrap(), 7);
        for malo in ["-1", "1.234", "abc", "1.", ".5", "", "1,50"] {
            assert!(parse_precio(malo).is_err(), "{malo}");
        }
        assert_eq!(fmt_precio(1250), "12.50");
    }

    #[test]
    fn duplicado_y_salida_excesiva_rechazados() {
        let mut inv = inv_demo();
        assert!(inv
            .agregar(Producto {
                id: 1,
                nombre: "Otro".into(),
                precio_centavos: 1,
                cantidad: 1
            })
            .is_err());
        assert!(inv.mover(1, 101, false, "venta").is_err());
        assert_eq!(inv.buscar_id(1).unwrap().cantidad, 100);
        assert!(inv.mover(1, 0, true, "nada").is_err());
        assert!(inv.mover(99, 1, true, "x").is_err());
    }

    #[test]
    fn movimientos_e_historial() {
        let mut inv = inv_demo();
        inv.mover(1, 50, true, "compra").unwrap();
        inv.mover(1, 30, false, "venta").unwrap();
        assert_eq!(inv.buscar_id(1).unwrap().cantidad, 120);
        assert_eq!(inv.movimientos.len(), 3); // alta + entrada + salida
        inv.eliminar(1).unwrap();
        assert!(inv.buscar_id(1).is_none());
        assert_eq!(inv.movimientos.last().unwrap().tipo, "eliminacion");
    }

    #[test]
    fn buscar_por_id_y_nombre() {
        let mut inv = inv_demo();
        inv.agregar(Producto {
            id: 2,
            nombre: "Tuercas M6".into(),
            precio_centavos: 30,
            cantidad: 5,
        })
        .unwrap();
        assert_eq!(inv.buscar_texto("2").len(), 1);
        assert_eq!(inv.buscar_texto("tuer").len(), 1);
        assert_eq!(inv.buscar_texto("TORN").len(), 1);
        assert!(inv.buscar_texto("zzz").is_empty());
    }

    #[test]
    fn json_ida_y_vuelta_con_escapes() {
        let mut inv = Inventario::default();
        inv.agregar(Producto {
            id: 7,
            nombre: "Café \"especial\" \\ ñ 😀".into(),
            precio_centavos: 999,
            cantidad: 3,
        })
        .unwrap();
        let texto = a_json(&inv);
        assert_eq!(desde_json(&texto).unwrap(), inv);
    }

    #[test]
    fn auditoria_regresiones() {
        // claves/campos duplicados y extra, ceros, control crudo
        for malo in [
            "{\"productos\":[],\"productos\":[],\"movimientos\":[]}",
            "{\"productos\":[{\"id\":1,\"id\":2,\"nombre\":\"x\",\"precio_centavos\":1,\"cantidad\":1}],\"movimientos\":[]}",
            "{\"productos\":[{\"id\":1,\"nombre\":\"x\",\"precio_centavos\":1,\"cantidad\":1,\"nota\":\"y\"}],\"movimientos\":[]}",
            "{\"productos\":[{\"id\":001,\"nombre\":\"x\",\"precio_centavos\":1,\"cantidad\":1}],\"movimientos\":[]}",
            "{}",
        ] {
            assert!(desde_json(malo).is_err(), "{malo}");
        }
        assert!(desde_json("\u{feff}{\"productos\":[],\"movimientos\":[]}").is_ok());
        assert!(desde_json("").is_ok());
        assert!(parse_id("+3").is_err());
        assert!(parse_nombre("a\nb").is_err());
        assert!(parse_motivo("").is_err());
        // ID reutilizado tras eliminar: rechazado
        let mut inv = inv_demo();
        inv.eliminar(1).unwrap();
        assert!(inv
            .agregar(Producto { id: 1, nombre: "Nuevo".into(), precio_centavos: 1, cantidad: 1 })
            .is_err());
    }

    #[test]
    fn json_corrupto_rechazado() {
        for malo in [
            "no es json",
            "{\"productos\":[]}",
            "{\"productos\":[{\"id\":1,\"nombre\":\"x\",\"precio_centavos\":1,\"cantidad\":-5}],\"movimientos\":[]}",
            "{\"productos\":[{\"id\":1,\"nombre\":\"x\",\"precio_centavos\":1,\"cantidad\":1},{\"id\":1,\"nombre\":\"y\",\"precio_centavos\":1,\"cantidad\":1}],\"movimientos\":[]}",
            "{\"productos\":[],\"movimientos\":[]} sobra",
        ] {
            assert!(desde_json(malo).is_err(), "{malo}");
        }
    }
}
