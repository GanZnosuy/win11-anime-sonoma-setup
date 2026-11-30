// c:\Users\vuong\OneDrive\Desktop\CAIDATHETTHONG\freecode\antigravity-custom-theme-mod\boot-welcome-rs\build.rs — Rust build script (winres icon embed)
fn main() {
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let mut res = winres::WindowsResource::new();
        let ico = "../themes/assets/anime_studio_icon.ico";
        if std::path::Path::new(ico).exists() {
            res.set_icon(ico);
        }
        let _ = res.compile();
    }
}
