//! Seed cargo-packager's AppImage tool cache with the repo's launcher.
//!
//! cargo-packager 0.11.8 downloads `AppRun` with mode 0764 and skips the
//! download when the cache file exists. Current appimagetool builds reject an
//! `AppRun` that group/others cannot execute, so packaging installs the
//! repo's 0755 passthrough launcher first. AppImage packaging is Unix-only;
//! this is a no-op elsewhere.

fn main() {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        use std::path::PathBuf;

        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let Some(repo) = manifest.parent().and_then(|path| path.parent()) else {
            return;
        };
        let source = repo.join("packaging/appimage/AppRun");
        let Some(cache) = cache_dir().map(|base| base.join(".cargo-packager/AppImage")) else {
            return;
        };
        if std::fs::create_dir_all(&cache).is_err() {
            return;
        }
        let destination = cache.join("AppRun-x86_64");
        if std::fs::copy(&source, &destination).is_ok() {
            let _ = std::fs::set_permissions(&destination, std::fs::Permissions::from_mode(0o755));
        }
    }
}

#[cfg(unix)]
fn cache_dir() -> Option<std::path::PathBuf> {
    if let Some(base) = std::env::var_os("XDG_CACHE_HOME") {
        return Some(base.into());
    }
    std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(".cache"))
}
