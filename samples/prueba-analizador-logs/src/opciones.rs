//! Args y validación en la frontera.
use std::ffi::OsString;
use std::path::PathBuf;

pub const USO: &str = "Uso: analizador-logs [--json] [--top N] <archivo.log>\n  --json    salida en JSON\n  --top N   mensajes de error a mostrar (1-100, defecto 5)\n  --help    esta ayuda";

#[derive(Debug, PartialEq)]
pub struct Opciones {
    pub archivo: PathBuf,
    pub json: bool,
    pub top: usize,
}

#[derive(Debug, PartialEq)]
pub enum Resultado {
    Opciones(Opciones),
    Ayuda,
}

pub fn parsear(args: &[OsString]) -> Result<Resultado, String> {
    let mut archivo: Option<PathBuf> = None;
    let mut json = false;
    let mut top: Option<usize> = None;
    let mut solo_posicionales = false;
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        // Un arg no-UTF8 no puede ser opción: es nombre de archivo.
        let texto = if solo_posicionales { None } else { arg.to_str() };
        match texto {
            Some("--help" | "-h") => return Ok(Resultado::Ayuda),
            Some("--json") => {
                if json {
                    return Err("--json repetido".to_string());
                }
                json = true;
            }
            Some("--top") => {
                if top.is_some() {
                    return Err("--top repetido".to_string());
                }
                i += 1;
                let valor = args
                    .get(i)
                    .ok_or("--top necesita un número (1-100)")?
                    .to_string_lossy();
                let n = valor
                    .parse::<usize>()
                    .map_err(|_| format!("--top debe ser un número (recibido: {valor})"))?;
                if !(1..=100).contains(&n) {
                    return Err(format!("--top debe ser 1-100 (recibido: {n})"));
                }
                top = Some(n);
            }
            Some("--") => solo_posicionales = true,
            Some(otro) if otro.starts_with('-') && otro.len() > 1 => {
                return Err(format!("opción desconocida: {otro}"));
            }
            _ => {
                if archivo.is_some() {
                    return Err(format!(
                        "solo un archivo, sobra: {}",
                        arg.to_string_lossy()
                    ));
                }
                archivo = Some(PathBuf::from(arg));
            }
        }
        i += 1;
    }
    match archivo {
        Some(archivo) => Ok(Resultado::Opciones(Opciones {
            archivo,
            json,
            top: top.unwrap_or(5),
        })),
        None => Err("falta el archivo de log".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<OsString> {
        v.iter().map(OsString::from).collect()
    }

    fn esperado(archivo: &str, json: bool, top: usize) -> Resultado {
        Resultado::Opciones(Opciones { archivo: archivo.into(), json, top })
    }

    #[test]
    fn defecto() {
        let r = parsear(&args(&["a.log"])).unwrap();
        assert_eq!(r, esperado("a.log", false, 5));
    }

    #[test]
    fn json_y_top() {
        let r = parsear(&args(&["--json", "--top", "3", "a.log"])).unwrap();
        assert_eq!(r, esperado("a.log", true, 3));
    }

    #[test]
    fn ayuda() {
        assert_eq!(parsear(&args(&["--help"])).unwrap(), Resultado::Ayuda);
    }

    #[test]
    fn errores_de_uso() {
        assert!(parsear(&args(&[])).is_err());
        assert!(parsear(&args(&["a.log", "b.log"])).is_err());
        assert!(parsear(&args(&["--inventado", "a.log"])).is_err());
        assert!(parsear(&args(&["--top"])).is_err());
        assert!(parsear(&args(&["--top", "x", "a.log"])).is_err());
        assert!(parsear(&args(&["--top", "0", "a.log"])).is_err());
        assert!(parsear(&args(&["--top", "101", "a.log"])).is_err());
    }

    #[test]
    fn separador_doble_guion() {
        let r = parsear(&args(&["--", "-raro.log"])).unwrap();
        assert_eq!(r, esperado("-raro.log", false, 5));
    }

    #[test]
    fn duplicados_rechazados() {
        assert!(parsear(&args(&["--json", "--json", "a.log"])).is_err());
        assert!(parsear(&args(&["--top", "3", "--top", "5", "a.log"])).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn archivo_no_utf8_es_posicional() {
        use std::os::unix::ffi::OsStringExt;
        let nombre = OsString::from_vec(b"log-\xff.log".to_vec());
        let r = parsear(&[nombre]).unwrap();
        match r {
            Resultado::Opciones(o) => {
                assert_eq!(o.archivo.as_os_str().as_encoded_bytes(), b"log-\xff.log")
            }
            _ => panic!("debía ser opciones"),
        }
    }
}
