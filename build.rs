// Embeds the icon and the version info (name, description...) into the .exe.
// Looks for the icon in assets/icon.ico, then icon.ico at the project root.
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=icon.ico");
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(windows)]
    {
        // absolute path with "/": rc.exe does not always run from the project root
        let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default().replace('\\', "/");
        let ico = ["assets/icon.ico", "icon.ico"].iter().map(|p| format!("{}/{}", dir, p)).find(|p| std::path::Path::new(p).exists());
        let Some(ico) = ico else {
            println!("cargo:warning=icon.ico not found (neither assets/icon.ico nor icon.ico): the exe will be built without an icon");
            return;
        };
        let mut res = winresource::WindowsResource::new();
        res.set_icon(&ico);
        res.set("ProductName", "Corex Suite");
        res.set("FileDescription", "Corex Suite - app launcher for Corex Institut apps");
        res.set("Comments", "A lightweight native Windows launcher that finds, installs, launches and manages the Corex Institut apps in one place.");
        res.set("CompanyName", "Corex Institut");
        res.set("LegalCopyright", "Copyright (c) 2026 Corex Institut");
        res.set("OriginalFilename", "corex-suite.exe");
        if let Err(e) = res.compile() {
            println!("cargo:warning=icon not embedded ({e}): the exe will be built without an icon");
        }
    }
}
