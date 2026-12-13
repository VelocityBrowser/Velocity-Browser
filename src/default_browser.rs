//! Per-user registration for HTTP/HTTPS links. Windows owns the user's default choice.
#[cfg(windows)]
mod platform {
    use std::{io, path::Path};
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    const NAME: &str = "Velocity Browser";
    const PROG_ID: &str = "VelocityBrowser.URL";
    const CLIENT: &str = r"Software\Clients\StartMenuInternet\VelocityBrowser";
    const CAPABILITIES: &str = r"Software\Clients\StartMenuInternet\VelocityBrowser\Capabilities";
    const COMMAND: &str = r"Software\Classes\VelocityBrowser.URL\shell\open\command";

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
        // No changes to UserChoice, other browsers, or the global HTTP/HTTPS classes.
        Ok(())
    }
    pub fn register_and_open() -> Result<(), String> {
        register().map_err(|e| format!("Could not register Velocity with Windows: {e}"))?;
        std::process::Command::new("explorer.exe")
            .arg("ms-settings:defaultapps?registeredAppUser=Velocity%20Browser")
            .spawn().map_err(|e| format!("Open Windows Settings > Apps > Default apps manually: {e}"))?;
        Ok(())
    }
    pub fn status() -> &'static str {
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
pub use platform::{register_and_open, status};
#[cfg(not(windows))]
pub fn register_and_open() -> Result<(), String> { Err("Default browser integration is available on Windows.".into()) }
#[cfg(not(windows))]
pub fn status() -> &'static str { "unsupported" }
