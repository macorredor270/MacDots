//! El actualizador nunca puede dejar un equipo atascado: ver tests/actualizador.sh.

#[test]
fn el_actualizador_no_se_atasca() {
    let raiz = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let salida = std::process::Command::new("sh")
        .arg(format!("{raiz}/tests/actualizador.sh"))
        .env_remove("ACTUALIZAR")
        .output()
        .expect("no pude ejecutar sh");
    assert!(
        salida.status.success(),
        "{}",
        String::from_utf8_lossy(&salida.stdout)
    );
}
