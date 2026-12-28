//! Parseo de líneas, estadísticas y render de salida.
use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{self, BufRead};

pub const NIVELES: [&str; 4] = ["INFO", "WARN", "ERROR", "DEBUG"];
const ERROR: usize = 2;
/// Línea más larga que esto se cuenta malformada sin guardarla entera.
const MAX_LINEA: usize = 1 << 20;
/// Tope de mensajes de error distintos rastreados para el top.
const MAX_ERRORES_DISTINTOS: usize = 100_000;

#[derive(Default)]
pub struct Estadisticas {
    pub total: u64,
    pub malformadas: u64,
    pub por_nivel: [u64; 4],
    pub desde: Option<String>,
    pub hasta: Option<String>,
    pub errores_no_rastreados: u64,
    errores: HashMap<String, u64>,
}

impl Estadisticas {
    pub fn procesar(&mut self, linea: &str) {
        self.total += 1;
        let linea = linea.strip_suffix('\r').unwrap_or(linea);
        match parsear_linea(linea) {
            Some((ts, nivel, mensaje)) => {
                self.por_nivel[nivel] += 1;
                if self.desde.as_deref().map_or(true, |d| ts < d) {
                    self.desde = Some(ts.to_string());
                }
                if self.hasta.as_deref().map_or(true, |h| ts > h) {
                    self.hasta = Some(ts.to_string());
                }
                if nivel == ERROR {
                    self.contar_error(mensaje);
                }
            }
            None => self.malformadas += 1,
        }
    }

    fn contar_error(&mut self, mensaje: &str) {
        if let Some(v) = self.errores.get_mut(mensaje) {
            *v += 1;
        } else if self.errores.len() < MAX_ERRORES_DISTINTOS {
            self.errores.insert(mensaje.to_string(), 1);
        } else {
            self.errores_no_rastreados += 1;
        }
    }

    pub fn registrar_malformada(&mut self) {
        self.total += 1;
        self.malformadas += 1;
    }

    pub fn validas(&self) -> u64 {
        self.total - self.malformadas
    }

    fn top_errores(&self, n: usize) -> Vec<(&String, &u64)> {
        let mut v: Vec<_> = self.errores.iter().collect();
        v.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
        v.truncate(n);
        v
    }

    pub fn texto(&self, top: usize) -> String {
        let niveles: String = NIVELES
            .iter()
            .zip(&self.por_nivel)
            .map(|(n, c)| format!("  {n}: {c}\n"))
            .collect();
        let rango = match (&self.desde, &self.hasta) {
            (Some(d), Some(h)) => format!("{d} .. {h}"),
            _ => "sin datos".to_string(),
        };
        let top = self.top_errores(top);
        let errores: String = if top.is_empty() {
            "  (ninguno)\n".to_string()
        } else {
            top.iter()
                .map(|(m, v)| format!("  {v} x {}\n", sin_controles(m)))
                .collect()
        };
        let no_rastreados = if self.errores_no_rastreados > 0 {
            format!(
                "Errores no rastreados (tope de {MAX_ERRORES_DISTINTOS} mensajes distintos): {}\n",
                self.errores_no_rastreados
            )
        } else {
            String::new()
        };
        format!(
            "Total: {}\nVálidas: {}\nMalformadas: {}\nPor nivel:\n{niveles}Rango: {rango}\nTop errores:\n{errores}{no_rastreados}",
            self.total,
            self.validas(),
            self.malformadas
        )
    }

    pub fn json(&self, top: usize) -> String {
        let niveles: Vec<String> = NIVELES
            .iter()
            .zip(&self.por_nivel)
            .map(|(n, c)| format!("    \"{n}\": {c}"))
            .collect();
        let rango = match (&self.desde, &self.hasta) {
            (Some(d), Some(h)) => {
                format!("{{\n    \"desde\": \"{d}\",\n    \"hasta\": \"{h}\"\n  }}")
            }
            _ => "null".to_string(),
        };
        let top: Vec<String> = self
            .top_errores(top)
            .iter()
            .map(|(m, v)| format!("    {{\"mensaje\": \"{}\", \"veces\": {v}}}", escapar_json(m)))
            .collect();
        let top = if top.is_empty() {
            "[]".to_string()
        } else {
            format!("[\n{}\n  ]", top.join(",\n"))
        };
        let no_rastreados = if self.errores_no_rastreados > 0 {
            format!(",\n  \"errores_no_rastreados\": {}", self.errores_no_rastreados)
        } else {
            String::new()
        };
        format!(
            "{{\n  \"total\": {},\n  \"validas\": {},\n  \"malformadas\": {},\n  \"por_nivel\": {{\n{}\n  }},\n  \"rango\": {rango},\n  \"top_errores\": {top}{no_rastreados}\n}}\n",
            self.total,
            self.validas(),
            self.malformadas,
            niveles.join(",\n")
        )
    }
}

/// Lee en streaming línea a línea sin cargar el archivo ni una línea
/// gigante. Un error de IO (p. ej. es un directorio) se propaga; una
/// línea con UTF-8 inválido o de más de MAX_LINEA cuenta malformada.
pub fn procesar_lector<R: BufRead>(
    mut lector: R,
    stats: &mut Estadisticas,
) -> io::Result<()> {
    let mut linea: Vec<u8> = Vec::new();
    let mut demasiado_larga = false;
    let mut pendiente = false;
    let mut primera = true;
    loop {
        let buf = lector.fill_buf()?;
        if buf.is_empty() {
            if pendiente {
                registrar(stats, &linea, demasiado_larga, primera);
            }
            return Ok(());
        }
        match buf.iter().position(|&b| b == b'\n') {
            Some(i) => {
                acumular(&mut linea, &mut demasiado_larga, &buf[..i]);
                registrar(stats, &linea, demasiado_larga, primera);
                primera = false;
                linea.clear();
                demasiado_larga = false;
                pendiente = false;
                lector.consume(i + 1);
            }
            None => {
                acumular(&mut linea, &mut demasiado_larga, buf);
                pendiente = true;
                let n = buf.len();
                lector.consume(n);
            }
        }
    }
}

fn acumular(linea: &mut Vec<u8>, demasiado_larga: &mut bool, trozo: &[u8]) {
    if *demasiado_larga {
        return;
    }
    if linea.len() + trozo.len() > MAX_LINEA {
        *demasiado_larga = true;
        linea.clear();
        linea.shrink_to_fit();
    } else {
        linea.extend_from_slice(trozo);
    }
}

fn registrar(stats: &mut Estadisticas, linea: &[u8], demasiado_larga: bool, primera: bool) {
    if demasiado_larga {
        stats.registrar_malformada();
        return;
    }
    // BOM UTF-8 solo al principio del archivo.
    let linea = if primera {
        linea.strip_prefix(b"\xef\xbb\xbf".as_slice()).unwrap_or(linea)
    } else {
        linea
    };
    match std::str::from_utf8(linea) {
        Ok(s) => stats.procesar(s),
        Err(_) => stats.registrar_malformada(),
    }
}

fn parsear_linea(linea: &str) -> Option<(&str, usize, &str)> {
    let (ts, resto) = partir(linea)?;
    if !fecha_valida(ts) {
        return None;
    }
    let (nivel, mensaje) = partir(resto)?;
    let nivel = NIVELES.iter().position(|n| *n == nivel)?;
    let mensaje = mensaje.trim();
    if mensaje.is_empty() {
        return None;
    }
    Some((ts, nivel, mensaje))
}

/// Parte en el primer campo y el resto sin espacios iniciales.
fn partir(s: &str) -> Option<(&str, &str)> {
    let i = s.find(char::is_whitespace)?;
    Some((&s[..i], s[i..].trim_start()))
}

fn fecha_valida(ts: &str) -> bool {
    let b = ts.as_bytes();
    if b.len() != 19
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
    {
        return false;
    }
    if !b
        .iter()
        .enumerate()
        .all(|(i, c)| matches!(i, 4 | 7 | 10 | 13 | 16) || c.is_ascii_digit())
    {
        return false;
    }
    let num = |r: std::ops::Range<usize>| ts[r].parse::<u32>().unwrap();
    let (anio, mes, dia) = (num(0..4), num(5..7), num(8..10));
    let (hora, min, seg) = (num(11..13), num(14..16), num(17..19));
    if anio == 0 || !(1..=12).contains(&mes) || hora > 23 || min > 59 || seg > 59 {
        return false;
    }
    let bisiesto = (anio % 4 == 0 && anio % 100 != 0) || anio % 400 == 0;
    let dias_mes = [31, if bisiesto { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
        [(mes - 1) as usize];
    (1..=dias_mes).contains(&dia)
}

/// En texto, los controles (ANSI, campana…) no llegan al terminal;
/// en JSON el mensaje va exacto, escapado.
fn sin_controles(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_control() && c != '\t' { '\u{fffd}' } else { c })
        .collect()
}

fn escapar_json(s: &str) -> String {
    let mut salida = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => salida.push_str("\\\""),
            '\\' => salida.push_str("\\\\"),
            '\n' => salida.push_str("\\n"),
            '\r' => salida.push_str("\\r"),
            '\t' => salida.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(salida, "\\u{:04x}", c as u32);
            }
            c => salida.push(c),
        }
    }
    salida
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn stats(lineas: &[&str]) -> Estadisticas {
        let mut e = Estadisticas::default();
        for l in lineas {
            e.procesar(l);
        }
        e
    }

    #[test]
    fn cuenta_por_nivel_y_malformadas() {
        let e = stats(&[
            "2026-12-27T10:00:00 INFO hola",
            "2026-12-27T10:01:00 ERROR fallo",
            "basura",
            "",
            "2026-12-27T10:02:00 DEBUG detalle",
        ]);
        assert_eq!((e.total, e.validas(), e.malformadas), (5, 3, 2));
        assert_eq!(e.por_nivel, [1, 0, 1, 1]);
    }

    #[test]
    fn malformadas_varias() {
        let e = stats(&[
            "2026-12-27T10:00:00 FATAL nivel desconocido",
            "2026-12-27T10:00:00 info minúsculas",
            "2026-12-27T10:00:00 INFO",
            "2026-12-27T10:00:00 INFO   ",
            "2026-13-27T10:00:00 INFO mes imposible",
            "2026-02-29T10:00:00 INFO 2026 no es bisiesto",
            "2026-12-27 10:00:00 INFO sin T",
            "   ",
        ]);
        assert_eq!(e.malformadas, 8);
        assert_eq!(e.validas(), 0);
    }

    #[test]
    fn bisiesto_y_crlf_validos() {
        let e = stats(&[
            "2024-02-29T23:59:59 INFO bisiesto\r",
            "2026-12-27T10:00:00\tWARN\tcon tabs",
        ]);
        assert_eq!(e.validas(), 2);
    }

    #[test]
    fn rango_es_min_max_no_primero_ultimo() {
        let e = stats(&[
            "2026-12-27T10:00:00 INFO a",
            "2026-12-27T09:00:00 INFO b",
            "2026-12-27T11:00:00 INFO c",
        ]);
        assert_eq!(e.desde.as_deref(), Some("2026-12-27T09:00:00"));
        assert_eq!(e.hasta.as_deref(), Some("2026-12-27T11:00:00"));
    }

    #[test]
    fn top_errores_orden_y_empates() {
        let e = stats(&[
            "2026-12-27T10:00:00 ERROR zeta",
            "2026-12-27T10:01:00 ERROR alfa",
            "2026-12-27T10:02:00 ERROR zeta",
            "2026-12-27T10:03:00 ERROR alfa",
            "2026-12-27T10:04:00 ERROR medio",
            "2026-12-27T10:05:00 INFO zeta",
        ]);
        let top: Vec<_> = e.top_errores(5).iter().map(|(m, v)| (m.as_str(), **v)).collect();
        assert_eq!(top, [("alfa", 2), ("zeta", 2), ("medio", 1)]);
        assert_eq!(e.top_errores(1).len(), 1);
    }

    #[test]
    fn json_escapa_y_sin_datos() {
        let e = stats(&["2026-12-27T10:00:00 ERROR comilla \" y barra \\"]);
        let j = e.json(5);
        assert!(j.contains(r#"comilla \" y barra \\"#), "{j}");
        let vacio = Estadisticas::default();
        assert!(vacio.json(5).contains("\"rango\": null"));
        assert!(vacio.texto(5).contains("Rango: sin datos"));
        assert!(vacio.texto(5).contains("(ninguno)"));
    }

    #[test]
    fn lector_utf8_invalido_y_bom() {
        let datos: &[u8] = b"\xef\xbb\xbf2026-12-27T10:00:00 INFO con bom\n\
            2026-12-27T10:01:00 ERROR mal \xff bytes\n\
            2026-12-27T10:02:00 INFO sigue";
        let mut e = Estadisticas::default();
        procesar_lector(Cursor::new(datos), &mut e).unwrap();
        assert_eq!((e.total, e.validas(), e.malformadas), (3, 2, 1));
    }

    #[test]
    fn lector_error_io_se_propaga() {
        struct Falla;
        impl io::Read for Falla {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::new(io::ErrorKind::Other, "boom"))
            }
        }
        impl BufRead for Falla {
            fn fill_buf(&mut self) -> io::Result<&[u8]> {
                Err(io::Error::new(io::ErrorKind::Other, "boom"))
            }
            fn consume(&mut self, _: usize) {}
        }
        let mut e = Estadisticas::default();
        assert!(procesar_lector(Falla, &mut e).is_err());
        assert_eq!(e.total, 0);
    }

    #[test]
    fn lector_linea_gigante_malformada_y_sigue() {
        let prefijo = "2026-12-27T10:00:00 ERROR ";
        let linea_de = |n: usize| {
            let mut d = prefijo.as_bytes().to_vec();
            d.extend(std::iter::repeat(b'x').take(n - prefijo.len()));
            d.push(b'\n');
            d
        };
        let mut datos = linea_de(MAX_LINEA + 1);
        datos.extend(b"2026-12-27T10:01:00 INFO despues\n");
        let mut e = Estadisticas::default();
        procesar_lector(Cursor::new(datos), &mut e).unwrap();
        assert_eq!((e.total, e.validas(), e.malformadas), (2, 1, 1));
        // Exactamente MAX_LINEA sí es válida.
        let mut e = Estadisticas::default();
        procesar_lector(Cursor::new(linea_de(MAX_LINEA)), &mut e).unwrap();
        assert_eq!(e.validas(), 1);
    }

    #[test]
    fn tope_errores_distintos() {
        let mut e = Estadisticas::default();
        for i in 0..=MAX_ERRORES_DISTINTOS {
            e.procesar(&format!("2026-12-27T10:00:00 ERROR unico {i}"));
        }
        assert_eq!(e.errores_no_rastreados, 1);
        assert!(e.texto(5).contains("Errores no rastreados"));
        assert!(e.json(5).contains("\"errores_no_rastreados\": 1"));
    }

    #[test]
    fn texto_sin_controles_json_exacto() {
        let e = stats(&["2026-12-27T10:00:00 ERROR \u{1b}[31mrojo\u{7}"]);
        assert!(!e.texto(5).contains('\u{1b}'));
        assert!(e.json(5).contains("\\u001b"));
    }
}
