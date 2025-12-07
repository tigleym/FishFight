use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

fn main() {
    // Solo generamos recursos cuando el target es Windows
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR not set");
    let rc_path = Path::new(&out_dir).join("app.rc");
    let res_path = Path::new(&out_dir).join("app_res.o");

    // Ruta absoluta al manifest en el raíz del proyecto
    let manifest_path = Path::new("app.manifest")
        .canonicalize()
        .expect("app.manifest not found");

    // Crear el archivo .rc que referencia el manifest
    let rc_content = format!("1 24 \"{}\"\n", manifest_path.display());
    fs::write(&rc_path, rc_content).expect("failed to write app.rc");

    // Seleccionar windres. Preferimos el toolchain mingw instalado por Homebrew.
    let windres = if cfg!(unix) {
        "/opt/homebrew/bin/x86_64-w64-mingw32-windres"
    } else {
        "windres"
    };

    // Ejecutar windres para generar el .o de recursos
    let status = Command::new(windres)
        .args([
            "-i",
            rc_path.to_str().unwrap(),
            "-o",
            res_path.to_str().unwrap(),
            "-O",
            "coff",
            "--target=pe-x86-64",
        ])
        .status()
        .expect("failed to run windres");

    if !status.success() {
        panic!("windres failed with status {}", status);
    }

    // Instruir a cargo/rustc a enlazar el recurso
    println!("cargo:rustc-link-arg={}", res_path.display());
}
