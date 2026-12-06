fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "Larp Launcher");
        res.set(
            "FileDescription",
            "Instalador y lanzador de larp para Windows",
        );
        res.set("LegalCopyright", "GPL-3.0-or-later");
        if let Err(err) = res.compile() {
            println!("cargo:warning=no pude compilar el icono de Windows: {err}");
        }
    }
}
