//! Analizador de logs: orquestación e IO.
mod analisis;
mod opciones;

use std::fs::File;
use std::io::{self, BufReader, Write};
use std::process::exit;

use analisis::{procesar_lector, Estadisticas};
use opciones::{parsear, Resultado, USO};

fn main() {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let opciones = match parsear(&args) {
        Ok(Resultado::Ayuda) => {
            imprimir(&format!("{USO}\n"));
            return;
        }
        Ok(Resultado::Opciones(o)) => o,
        Err(e) => fallar(format!("{e}\n{USO}"), 2),
    };
    let nombre = opciones.archivo.to_string_lossy();
    let archivo = File::open(&opciones.archivo)
        .unwrap_or_else(|e| fallar(format!("no se puede abrir {nombre}: {e}"), 1));
    let mut stats = Estadisticas::default();
    if let Err(e) = procesar_lector(BufReader::new(archivo), &mut stats) {
        fallar(format!("error leyendo {nombre}: {e}"), 1);
    }
    if opciones.json {
        imprimir(&stats.json(opciones.top));
    } else {
        imprimir(&stats.texto(opciones.top));
    }
}

/// Escribe a stdout sin panic si el lector cierra la tubería (head).
fn imprimir(texto: &str) {
    let mut salida = io::stdout().lock();
    match salida.write_all(texto.as_bytes()).and_then(|()| salida.flush()) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => exit(0),
        Err(e) => fallar(format!("no se puede escribir la salida: {e}"), 1),
    }
}

fn fallar(mensaje: String, codigo: i32) -> ! {
    eprintln!("Error: {mensaje}");
    exit(codigo);
}
