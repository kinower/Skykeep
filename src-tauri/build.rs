fn main() {
    // Skykeep modificado (SKYKEEP/MODS): el hilo principal de Windows tiene 1 MB de pila y, con
    // las órdenes del oficial 0.1.54 más las propias, el arranque lo desbordaba (0xc00000fd).
    // 8 MB, como el hilo principal en Linux y macOS.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
    {
        println!("cargo:rustc-link-arg-bins=/STACK:8388608");
    }
    tauri_build::build()
}