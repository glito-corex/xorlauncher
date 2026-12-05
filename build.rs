// Intègre l'icône (assets/icon.ico) et les infos de version dans le .exe
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(windows)]
    {
        // chemin absolu avec des « / » : rc.exe ne s'exécute pas toujours depuis la racine du projet
        let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default().replace('\\', "/");
        let ico = format!("{}/assets/icon.ico", dir);
        if !std::path::Path::new(&ico).exists() {
            println!("cargo:warning=assets/icon.ico est introuvable : le dossier assets n'a pas été poussé sur GitHub, l'exe sera compilé sans icône");
            return;
        }
        let mut res = winresource::WindowsResource::new();
        res.set_icon(&ico);
        res.set("ProductName", "Corex Suite");
        res.set("FileDescription", "Corex Suite");
        res.set("CompanyName", "Corex Institut");
        if let Err(e) = res.compile() {
            println!("cargo:warning=icône non intégrée ({e}) : l'exe sera compilé sans icône");
        }
    }
}
