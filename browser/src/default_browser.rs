//! Per-user registration for HTTP/HTTPS links. Windows owns the user's default choice.
#[cfg(windows)]
mod platform {
    use std::{ffi::c_void, io, path::Path, ptr::null};
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    const NAME: &str = "Velocity Browser";
    const PROG_ID: &str = "VelocityBrowser.URL";
    const CLIENT: &str = r"Software\Clients\StartMenuInternet\VelocityBrowser";
    const CAPABILITIES: &str = r"Software\Clients\StartMenuInternet\VelocityBrowser\Capabilities";
    const COMMAND: &str = r"Software\Classes\VelocityBrowser.URL\shell\open\command";

    // ShellExecute invokes the registered URI handler, not explorer.exe's folder parser.
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn ShellExecuteW(hwnd: *mut c_void, operation: *const u16, file: *const u16, parameters: *const u16, directory: *const u16, show: i32) -> *mut c_void;
        fn SHChangeNotify(event: i32, flags: u32, item1: *const c_void, item2: *const c_void);
    }
    const DEFAULT_SETTINGS: &str = "ms-settings:defaultapps";
    const VELOCITY_SETTINGS: &str = "ms-settings:defaultapps?registeredAppUser=Velocity%20Browser";
    fn open_settings_uri(uri: &str) -> Result<(), String> {
        let verb: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();
        let target: Vec<u16> = uri.encode_utf16().chain(std::iter::once(0)).collect();
        let result = unsafe { ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), target.as_ptr(), null(), null(), 1) } as isize;
        if result > 32 { Ok(()) } else { Err(format!("Windows could not open Default apps (shell error {result}). Press Win+R and enter ms-settings:defaultapps.")) }
    }
    fn command(exe: &Path) -> io::Result<String> {
        let path = exe.to_str().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Executable path is not valid Unicode"))?;
        if path.contains('"') || path.chars().any(char::is_control) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Invalid executable path"));
        }
        Ok(format!("\"{path}\" \"%1\""))
    }
    fn set(root: &RegKey, path: &str, name: &str, value: &str) -> io::Result<()> {
        let (key, _) = root.create_subkey(path)?;
        key.set_value(name, &value)
    }
    fn register() -> io::Result<()> {
        let exe = std::env::current_exe()?;
        let launch = command(&exe)?;
        let icon = format!("\"{}\",0", exe.display());
        let root = RegKey::predef(HKEY_CURRENT_USER);
        let class = format!(r"Software\Classes\{PROG_ID}");
        set(&root, &class, "", "Velocity web link")?;
        set(&root, &class, "URL Protocol", "")?;
        set(&root, &format!(r"{class}\DefaultIcon"), "", &icon)?;
        set(&root, COMMAND, "", &launch)?;
        set(&root, CLIENT, "", NAME)?;
        set(&root, &format!(r"{CLIENT}\DefaultIcon"), "", &icon)?;
        set(&root, &format!(r"{CLIENT}\shell\open\command"), "", &format!("\"{}\"", exe.display()))?;
        set(&root, CAPABILITIES, "ApplicationName", NAME)?;
        set(&root, CAPABILITIES, "ApplicationDescription", "Velocity open-source web browser")?;
        set(&root, CAPABILITIES, "ApplicationIcon", &icon)?;
        for protocol in ["http", "https"] {
            set(&root, &format!(r"{CAPABILITIES}\URLAssociations"), protocol, PROG_ID)?;
        }
        set(&root, r"Software\RegisteredApplications", NAME, CAPABILITIES)?;
        // Notify Windows to refresh its association list after registration.
        // SHCNE_ASSOCCHANGED, SHCNF_IDLIST | SHCNF_FLUSH.
        unsafe { SHChangeNotify(0x08000000, 0x1000, null(), null()); }
        // No changes to UserChoice, other browsers, or the global HTTP/HTTPS classes.
        Ok(())
    }
    pub fn register_and_open() -> Result<(), String> {
        // Store package registration must be declared in its manifest, not a versioned exe path.
        if cfg!(feature="microsoft-store"){return Err("Default browser registration for this Store preview is not yet supported.".into());}
        register().map_err(|e| format!("Could not register Velocity with Windows: {e}"))?;
        open_settings_uri(VELOCITY_SETTINGS).or_else(|_| open_settings_uri(DEFAULT_SETTINGS))
    }
    pub fn open_default_apps() -> Result<(), String> {
        open_settings_uri(DEFAULT_SETTINGS)
    }
    pub fn status() -> &'static str {
        if cfg!(feature="microsoft-store"){return "store_preview";}
        let root = RegKey::predef(HKEY_CURRENT_USER);
        let expected = std::env::current_exe().ok().and_then(|p| command(&p).ok());
        let actual = root.open_subkey(COMMAND).and_then(|k| k.get_value::<String, _>("")).ok();
        if expected.is_none() || actual != expected {
            return "unregistered";
        }
        let selected = |protocol: &str| {
            let key = format!(r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\{protocol}\UserChoice");
            root.open_subkey(key).and_then(|k| k.get_value::<String, _>("ProgId"))
                .ok().is_some_and(|p| p.eq_ignore_ascii_case(PROG_ID))
        };
        match (selected("http"), selected("https")) {
            (true, true) => "default",
            (false, false) => "not_default",
            _ => "partial",
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn quotes_executable_and_url_argument() {
            assert_eq!(command(Path::new(r"C:\Users\Test User\Velocity.exe")).unwrap(), r#""C:\Users\Test User\Velocity.exe" "%1""#);
        }
    }
}
#[cfg(windows)]
pub use platform::{register_and_open, open_default_apps, status};
#[cfg(not(windows))]
pub fn register_and_open() -> Result<(), String> { Err("Default browser integration is available on Windows.".into()) }
#[cfg(not(windows))]
pub fn status() -> &'static str { "unsupported" }

#[cfg(not(windows))]
pub fn open_default_apps() -> Result<(), String> { Err("Default browser integration is available on Windows.".into()) }
