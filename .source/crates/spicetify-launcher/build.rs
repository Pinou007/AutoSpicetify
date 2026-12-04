fn main() {
    #[cfg(windows)]
    {
        let mut res = tauri_winres::WindowsResource::new();
        res.set_icon("../../assets/icons/spicetify.ico");
        res.set("ProductName", "Spicetify");
        res.set("FileDescription", "Spicetify Launcher (Auto-restored by AutoSpicetify)");
        res.compile().expect("Failed compiling Windows resources for Spicetify");
    }
}
