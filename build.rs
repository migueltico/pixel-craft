fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=icons/icon.ico");
        winresource::WindowsResource::new()
            .set_icon("icons/icon.ico")
            .set("ProductName", "Pixel Craft")
            .set(
                "FileDescription",
                "Pixel Craft · Editor de animación pixel art",
            )
            .compile()
            .expect("No se pudo incorporar el icono del ejecutable");
    }
}
