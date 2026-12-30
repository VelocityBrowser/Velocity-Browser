// Player-only navigation stays in a normal website WebView. Page scripts can
// report a playback time, never a destination or a privileged shell command.
use url::Url;

pub const MANUAL: &str = concat!("(", include_str!("../ui/youtube-position.js"), ")(false)");
pub const IDLE: &str = concat!("(", include_str!("../ui/youtube-position.js"), ")(true)");
const MAX_SECONDS: u32 = 7 * 24 * 60 * 60;

pub fn seconds(result: &str) -> Option<u32> {
    result.trim().parse().ok().filter(|n| *n <= MAX_SECONDS)
}

struct Video {
    url: Url,
    id: String,
    player: bool,
}

fn video(raw: &str) -> Option<Video> {
    let url = Url::parse(raw).ok()?;
    if url.scheme() != "https" || !url.username().is_empty() || url.password().is_some()
        || url.port().is_some()
        || !matches!(url.host_str()?, "www.youtube.com" | "youtube.com" | "m.youtube.com")
    {
        return None;
    }
    let player = url.path() != "/watch";
    let id = if player {
        url.path().strip_prefix("/embed/")?.to_owned()
    } else {
        let mut ids = url.query_pairs().filter(|(key, _)| key == "v");
        let id = ids.next()?.1.into_owned();
        if ids.next().is_some() { return None; }
        id
    };
    if id.len() != 11 || !id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-') {
        return None;
    }
    Some(Video { url, id, player })
}

pub fn mode(raw: &str) -> &'static str {
    match video(raw) {
        Some(v) if v.player => "player",
        Some(_) => "watch",
        None => "",
    }
}

fn at(mut v: Video, position: u32) -> String {
    let keep: Vec<_> = v.url.query_pairs()
        .filter(|(k, _)| !matches!(k.as_ref(), "t" | "start" | "time_continue" | "autoplay"))
        .map(|(k, val)| (k.into_owned(), val.into_owned())).collect();
    v.url.set_query(None);
    if v.url.fragment().is_some_and(|f| f.starts_with("t=")) {
        v.url.set_fragment(None);
    }
    let mut pairs = v.url.query_pairs_mut();
    pairs.extend_pairs(keep);
    if position > 0 {
        if v.player {
            pairs.append_pair("start", &position.to_string());
        } else {
            pairs.append_pair("t", &format!("{position}s"));
        }
    }
    drop(pairs);
    v.url.to_string()
}

pub fn resume(raw: &str, position: u32) -> String {
    video(raw).map_or_else(|| raw.to_owned(), |v| at(v, position))
}

fn player_url(id: &str, position: u32) -> String {
    let base = format!("https://www.youtube.com/embed/{id}?playsinline=1");
    if position == 0 { base } else { format!("{base}&start={position}") }
}

// If a video disallows embedding, its player may never expose a time.
// Use the requested start time to make the return trip reversible.
fn requested(v: &Video) -> u32 {
    v.url.query_pairs()
        .find(|(k, _)| k == "start" || k == "t")
        .and_then(|(_, s)| seconds(s.trim_end_matches('s'))).unwrap_or(0)
}

pub fn switch(raw: &str, previous: Option<&str>, position: Option<u32>) -> Option<String> {
    let v = video(raw)?;
    let pos = position.unwrap_or_else(|| requested(&v));
    if v.player {
        let watch = previous.and_then(video).filter(|w| !w.player && w.id == v.id)
            .or_else(|| video(&format!("https://www.youtube.com/watch?v={}", v.id)))?;
        Some(at(watch, pos))
    } else {
        Some(player_url(&v.id, pos))
    }
}

// Identify the Windows app to the official player, including on a cold restore.
// Never attach this header to arbitrary web requests or other destinations.
fn player_request(raw: &str) -> bool {
    if !raw.starts_with("https://www.youtube.com/embed/") { return false; }
    video(raw).is_some_and(|v| v.player && raw == player_url(&v.id, requested(&v)))
}

// One pending navigation per website view. A reload or cold restore passes
// through the same top-level navigation handler as a click on Lite.
#[derive(Default, Clone)]
pub struct PlayerRequest(std::sync::Arc<std::sync::Mutex<Option<String>>>);

impl PlayerRequest {
    pub fn start(&self, url: &str) {
        if let Ok(mut pending) = self.0.lock() {
            *pending = player_request(url).then(|| url.to_owned());
        }
    }

    pub fn pending(&self) -> bool {
        self.0.lock().is_ok_and(|p| p.is_some())
    }

    pub fn take(&self, uri: &str) -> bool {
        if !uri.starts_with("https://www.youtube.com/embed/") { return false; }
        let Ok(mut pending) = self.0.lock() else { return false; };
        if pending.as_deref() != Some(uri) { return false; }
        *pending = None;
        true
    }
}

pub fn recovery_script(url: &str, previous: Option<&str>) -> Option<String> {
    if !player_request(url) { return None; }
    let watch = switch(url,previous,None)?;
    let expected = serde_json::to_string(url).ok()?;
    let target = serde_json::to_string(&watch).ok()?;
    let guard = include_str!("../ui/youtube-fallback.js");
    Some(format!("({guard})({expected},{target})"))
}

#[cfg(test)]
mod tests {
    use super::*;
    const WATCH: &str = "https://www.youtube.com/watch?v=Abc-123_456&list=PL123&index=4&t=5s#t=12";
    const PLAYER: &str = "https://www.youtube.com/embed/Abc-123_456?playsinline=1&start=67";

    #[test]
    fn round_trip_and_resume() {
        assert_eq!(switch(WATCH, None, Some(67)).as_deref(), Some(PLAYER));
        assert!(player_request(PLAYER));
        assert_eq!(resume(PLAYER, 8), PLAYER.replace("67", "8"));
        assert_eq!(switch(PLAYER, Some(WATCH), None).unwrap(),
                   "https://www.youtube.com/watch?v=Abc-123_456&list=PL123&index=4&t=67s");
        assert_eq!(resume(WATCH, 0), "https://www.youtube.com/watch?v=Abc-123_456&list=PL123&index=4");
        assert_eq!(switch(PLAYER, Some(&WATCH.replace("Abc", "Def")), Some(9)).unwrap(),
                   "https://www.youtube.com/watch?v=Abc-123_456&t=9s");
        assert_eq!(resume("https://www.youtube.com/feed/subscriptions", 0), "https://www.youtube.com/feed/subscriptions");
        assert_eq!(mode("https://m.youtube.com/watch?v=Abc-123_456"), "watch");
        assert_eq!(mode(PLAYER), "player");
    }

    #[test]
    fn lite_request_is_exact_one_shot_and_per_view() {
        let tab = PlayerRequest::default();
        let handler = tab.clone();
        assert!(!handler.take(PLAYER));
        tab.start(PLAYER);
        assert!(handler.pending());
        assert!(!PlayerRequest::default().take(PLAYER));
        assert!(!handler.take(&PLAYER.replace("Abc", "Def")));
        assert!(!handler.take(&PLAYER.replace(".com/", ".com.evil/")));
        assert!(!handler.take(&format!("{PLAYER}&extra=1")));
        assert!(handler.take(PLAYER));
        assert!(!handler.pending());
        assert!(!handler.take(PLAYER));
        tab.start(PLAYER);
        tab.start(WATCH);
        assert!(!handler.take(PLAYER));
        tab.start(PLAYER);
        assert!(handler.take(PLAYER));
    }

    #[test]
    fn error_return_is_for_the_same_video_and_start() {
        let player = "https://www.youtube.com/embed/Abc-123_456?playsinline=1&start=15";
        let guard = recovery_script(player,Some(WATCH)).unwrap();
        assert!(guard.contains("watch?v=Abc-123_456&list=PL123&index=4&t=15s"));
        assert!(recovery_script(WATCH, None).is_none());
        assert!(recovery_script(&format!("{PLAYER}&other=1"), None).is_none());
        assert!(recovery_script(player,Some("https://other.test/")).unwrap()
            .contains("https://www.youtube.com/watch?v=Abc-123_456&t=15s"));
    }

    #[test]
    fn reject_ambiguous_or_untrusted_destinations() {
        for raw in [WATCH.replace(".com/", ".com.test/"), WATCH.replace("https:", "http:"),
                    WATCH.replace("www.", "user@www."), WATCH.replace(".com/", ".com:9999/"),
                    WATCH.replace("Abc", "%2Fx"), WATCH.replace("Abc", "xy"),
                    WATCH.replace("index=", "v="), PLAYER.replace("456?", "456/x?")] {
            assert_eq!(mode(&raw), "");
            assert!(switch(&raw, None, None).is_none());
        }
        assert!(!player_request(&format!("{PLAYER}&other=1")));
        assert!(!player_request(&PLAYER.replace(".com/", ".com.test/")));
        for bad in ["null", "true", "-1", "1.2", "99999999", "NaN", "{}", ""] {
            assert_eq!(seconds(bad), None);
        }
    }
}
