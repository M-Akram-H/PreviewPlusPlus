//! Gives the program its icon and its name on Windows.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS")? != "windows" {
        return Ok(());
    }
    let icon = "../../packaging/windows/previewplusplus.ico";
    println!("cargo::rerun-if-changed={icon}");
    let mut resources = winresource::WindowsResource::new();
    resources.set_icon(icon);
    // What "Open with" and the task manager show.
    resources.set("FileDescription", "Preview++").set("ProductName", "Preview++");
    if std::env::var("CARGO_CFG_TARGET_ENV")? == "msvc" {
        resources.set_manifest_file("../../packaging/windows/previewplusplus.manifest");
    }
    Ok(resources.compile()?)
}
