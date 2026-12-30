fn main() {
    println!("cargo:rerun-if-changed=halo.ico");
    println!("cargo:rerun-if-changed=halo.rc");
    if std::env::var("TARGET").unwrap() == "x86_64-pc-windows-gnu" {
        let obj = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("icon.o");
        let mut tool = std::process::Command::new(
            std::env::var("WINDRES").unwrap_or_else(|_| "x86_64-w64-mingw32-windres".into()),
        );
        if let Ok(cpp) = std::env::var("HALO_CPP") {
            tool.arg(format!("--preprocessor={cpp}"));
        }
        if tool
            .args(["-i", "halo.rc", "-O", "coff", "-o"])
            .arg(&obj)
            .status()
            .is_ok_and(|s| s.success())
        {
            println!("cargo:rustc-link-arg={}", obj.display());
        }
    }
}
