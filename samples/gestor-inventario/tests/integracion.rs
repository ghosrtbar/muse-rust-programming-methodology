use std::path::PathBuf;
use std::process::{Command, Output};

fn correr(archivo: &PathBuf, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gestor-inventario"))
        .arg("--archivo")
        .arg(archivo)
        .args(args)
        .output()
        .unwrap()
}
fn texto(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}
fn temporal(nombre: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("inv-test-{}-{nombre}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("inventario.json")
}

#[test]
fn flujo_completo() {
    let f = temporal("flujo");
    let _ = std::fs::remove_file(&f);
    assert!(correr(&f, &["agregar", "1", "Tornillos", "12.50", "100"]).status.success());
    assert!(correr(&f, &["agregar", "2", "Tuercas", "0.30", "50"]).status.success());
    // duplicado rechazado
    assert!(!correr(&f, &["agregar", "1", "Otro", "1", "1"]).status.success());
    assert!(correr(&f, &["entrada", "1", "50", "compra"]).status.success());
    assert!(correr(&f, &["salida", "1", "30", "venta"]).status.success());
    // salida que supera stock rechazada y no altera
    assert!(!correr(&f, &["salida", "1", "999"]).status.success());
    let lista = texto(&correr(&f, &["listar"]));
    assert!(lista.contains("1 | Tornillos | 12.50 | 120"), "{lista}");
    assert!(texto(&correr(&f, &["buscar", "tuer"])).contains("Tuercas"));
    assert!(texto(&correr(&f, &["buscar", "2"])).contains("Tuercas"));
    assert!(correr(&f, &["actualizar", "2", "--precio", "0.45"]).status.success());
    assert!(texto(&correr(&f, &["buscar", "2"])).contains("0.45"));
    let hist = texto(&correr(&f, &["historial"]));
    assert_eq!(hist.lines().count(), 4, "{hist}"); // 2 altas + entrada + salida
    assert!(correr(&f, &["eliminar", "2"]).status.success());
    assert_eq!(texto(&correr(&f, &["buscar", "2"])), "sin resultados");
}

#[test]
fn corrupto_no_se_sobrescribe() {
    let f = temporal("corrupto");
    std::fs::write(&f, "no es json").unwrap();
    assert!(!correr(&f, &["listar"]).status.success());
    assert!(!correr(&f, &["agregar", "1", "X", "1", "1"]).status.success());
    assert_eq!(std::fs::read_to_string(&f).unwrap(), "no es json");
}

#[test]
fn concurrencia_sin_perdidas() {
    let f = temporal("concurrencia");
    let _ = std::fs::remove_file(&f);
    assert!(correr(&f, &["agregar", "1", "Base", "1", "0"]).status.success());
    let mut hijos = Vec::new();
    for _ in 0..20 {
        hijos.push(
            Command::new(env!("CARGO_BIN_EXE_gestor-inventario"))
                .arg("--archivo")
                .arg(&f)
                .args(["entrada", "1", "1"])
                .spawn()
                .unwrap(),
        );
    }
    for mut h in hijos {
        assert!(h.wait().unwrap().success());
    }
    assert!(texto(&correr(&f, &["buscar", "1"])).contains("| 20"));
}
