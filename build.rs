// Intègre l'icône (assets/icon.ico) et les infos de version dans le .exe
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "Corex Suite");
        res.set("FileDescription", "Corex Suite");
        res.set("CompanyName", "Corex Institut");
        res.compile().expect("échec de l'intégration de l'icône");
    }
}
