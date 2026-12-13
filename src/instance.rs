//! One process per Windows profile directory, with local launch-request forwarding.
#[cfg(windows)]
mod platform {
    use std::{fs::{self, File, OpenOptions}, io::{self, Read, Write}, os::windows::fs::OpenOptionsExt, path::{Path, PathBuf}, time::Duration};

    fn lock(dir: &Path) -> io::Result<File> {
        OpenOptions::new().read(true).write(true).create(true).share_mode(0).open(dir.join("instance.lock"))
    }
    fn busy(e: &io::Error) -> bool { matches!(e.raw_os_error(), Some(32 | 33)) }
    fn queue(dir: &Path) -> PathBuf { dir.join("launch-requests") }

    pub fn acquire(dir: &Path, url: Option<&str>) -> io::Result<Option<(File,bool)>> {
        fs::create_dir_all(dir)?;
        match lock(dir) {
            Ok(file) => return Ok(Some((file,false))),
            Err(e) if busy(&e) => {},
            Err(e) => return Err(e),
        }
        let folder = queue(dir);
        fs::create_dir_all(&folder)?;
        let id = uuid::Uuid::new_v4();
        let temp = folder.join(format!("{id}.tmp"));
        let request = folder.join(format!("{id}.url"));
        let result = (|| {
            let mut file = OpenOptions::new().write(true).create_new(true).open(&temp)?;
            file.write_all(url.unwrap_or("").as_bytes())?;
            file.sync_all()?;
            drop(file);
            fs::rename(&temp, &request)
        })();
        if result.is_err() { let _ = fs::remove_file(&temp); }
        result?;
        // If the primary exits during delivery, become the next primary and
        // consume the queued request at startup. Otherwise leave it for the primary.
        for _ in 0..20 {
            if !request.exists() { return Ok(None); }
            match lock(dir) {
                Ok(file) => return Ok(Some((file,true))),
                Err(e) if busy(&e) => {},
                Err(e) => return Err(e),
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        Ok(None)
    }

    pub fn pending(dir: &Path) -> bool {
        fs::read_dir(queue(dir)).ok().is_some_and(|entries| entries.flatten().any(|e| e.path().extension().is_some_and(|x| x == "url")))
    }

    pub fn take(dir: &Path) -> Vec<String> {
        let mut requests = Vec::new();
        let Ok(entries) = fs::read_dir(queue(dir)) else { return requests; };
        for entry in entries.flatten().take(200) {
            let path = entry.path();
            if path.extension().is_none_or(|x| x != "url") { continue; }
            if !entry.file_type().is_ok_and(|t| t.is_file()) { continue; }
            let mut body = String::new();
            let valid = File::open(&path).and_then(|f| f.take(16385).read_to_string(&mut body)).is_ok() && body.len() <= 16384;
            if valid && (body.is_empty() || super::external_url(&body).is_some()) {
                // Remove only after reading; avoid duplicate delivery.
                if fs::remove_file(&path).is_ok() { requests.push(body); }
            } else {
                let _ = fs::remove_file(&path);
            }
        }
        requests
    }
}
#[cfg(windows)]
pub use platform::{acquire, pending, take};

pub fn external_url(value: &str) -> Option<String> {
    if value.len() > 16384 || value.chars().any(char::is_control) { return None; }
    let url = url::Url::parse(value).ok()?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() || !url.username().is_empty() || url.password().is_some() {
        return None;
    }
    Some(url.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn external_launch_only_accepts_web_links() {
        assert_eq!(external_url("https://example.com/a?q=b").as_deref(), Some("https://example.com/a?q=b"));
        for rejected in ["file:///C:/secret", "javascript:alert(1)", "velocity://settings", "--setup-after-install", "https://user:pass@example.com", "https://example.com/\n"] {
            assert!(external_url(rejected).is_none());
        }
    }
}
