//! Embeds assets/icon.ico into the Windows .exe and sets the details Windows shows in Task Manager,
//! the Open with list and the Default apps picker. If the Windows resource compiler is not available,
//! the build continues without the icon or metadata.

#[cfg(windows)]
fn embed_icon() {
    let mut res = winres::WindowsResource::new();
    res.set_icon("assets/icon.ico")
        .set("ProductName", "Parquet Viewer")
        // Task Manager and the Open with / Default apps pickers show FileDescription as the
        // app's name, so it has to stay short. The tagline lives in Comments instead.
        .set("FileDescription", "Parquet Viewer")
        .set("Comments", "Fast viewer and search tool for large Parquet files")
        .set("LegalCopyright", "Copyright © 2026 mathias-ted (MIT license)")
        .set("OriginalFilename", "parquet-viewer.exe")
        .set("InternalName", "parquet-viewer");
    // FileVersion and ProductVersion come from package.version in Cargo.toml.
    if let Err(e) = res.compile() {
        println!("cargo:warning=could not embed the exe icon and metadata ({e}); the program still works");
    }
}

#[cfg(not(windows))]
fn embed_icon() {}

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=Cargo.toml");
    embed_icon();
}
