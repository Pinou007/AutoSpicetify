fn main() {
    #[cfg(windows)]
    {
        let mut res = tauri_winres::WindowsResource::new();
        res.set_icon("../../assets/icons/autospicetify.ico");
        res.set("ProductName", "AutoSpicetify");
        res.set("FileDescription", "AutoSpicetify — Spicetify Manager & Automation Suite");
        res.compile().expect("Failed compiling Windows resources for AutoSpicetify");
    }
}
