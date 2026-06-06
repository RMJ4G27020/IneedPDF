use std::env;
use std::path::PathBuf;

fn main() {
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap();

    let (lib_name, search_dirs) = match target_os.as_str() {
        "windows" => (
            "pdfium.dll",
            vec!["pdfium/bin", "pdfium/lib", "pdfium"],
        ),
        "linux" => (
            "libpdfium.so",
            vec!["pdfium/lib", "pdfium"],
        ),
        "macos" => (
            "libpdfium.dylib",
            vec!["pdfium/lib", "pdfium"],
        ),
        other => panic!("OS no soportado: {other}"),
    };

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let profile = env::var("PROFILE").unwrap();

    // Busca la DLL en las ubicaciones posibles
    let found = search_dirs.iter().find_map(|dir| {
        let candidate = manifest_dir.join(dir).join(lib_name);
        if candidate.exists() { Some(candidate) } else { None }
    });

    if let Some(dll_path) = found {
        let out_dir = manifest_dir.join("target").join(&profile);
        std::fs::create_dir_all(&out_dir).ok();
        std::fs::copy(&dll_path, out_dir.join(lib_name)).ok();
        println!("cargo:rerun-if-changed={}", dll_path.display());
    }

    println!("cargo:rerun-if-changed=build.rs");
}
