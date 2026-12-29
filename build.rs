fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=logo.ico");
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        winresource::WindowsResource::new()
            .set("ProductName", "AirPlay")
            .set("FileDescription", "AirPlay")
            .set_icon("logo.ico")
            .compile()?;
    }
    Ok(())
}
