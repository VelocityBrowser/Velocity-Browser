use crate::{Disk, SpeedDial};

const LAYOUT: u8 = 2;
const SITES: [(&str,&str,&str);7] = [
    ("youtube", "YouTube", "https://www.youtube.com/"),
    ("netflix", "Netflix", "https://www.netflix.com/"),
    ("twitch", "Twitch", "https://www.twitch.tv/"),
    ("spotify", "Spotify", "https://open.spotify.com/"),
    ("google", "Google", "https://www.google.com/"),
    ("discord", "Discord", "https://discord.com/app"),
    ("github", "GitHub", "https://github.com/"),
];

// Apply the new layout once, including on upgrades. Additional user shortcuts
// remain available under +. Later edits, even an empty sidebar, survive restart.
pub(crate) fn migrate(disk: &mut Disk) {
    if disk.sidebar_layout >= LAYOUT { return; }
    // Restore Settings on the first upgrade from the simplified sidebar, without
    // resetting any other tool visibility or custom shortcuts.
    if disk.sidebar_layout == 1 {
        disk.sidebar_hidden.retain(|id| id != "settings");
        disk.sidebar_layout = LAYOUT;
        return;
    }
    let mut previous = disk.sidebar_links.take().unwrap_or_default();
    let mut links = Vec::new();
    disk.sidebar_hidden = ["download","reopen","cad","chatgpt","reader","math"]
        .into_iter().map(str::to_owned).collect();
    for (id,title,url) in SITES {
        let existing = previous.iter().position(|d| d.url == url).map(|i| previous.remove(i));
        links.push(existing.unwrap_or_else(|| SpeedDial {
            id:id.into(), title:title.into(), url:url.into(), colour:"#5865f2".into(), icon:None,
        }));
    }
    for mut link in previous {
        if links.iter().any(|d| d.id == link.id) {
            link.id = uuid::Uuid::new_v4().to_string();
        }
        disk.sidebar_hidden.push(format!("link:{}", link.id));
        links.push(link);
    }
    disk.sidebar_links = Some(links);
    disk.sidebar_layout = LAYOUT;
}

const TOOLS: [&str; 10] = [
    "home", "star", "history", "performance", "download", "reopen", "cad", "chatgpt", "reader", "math",
];

// Keep the original app list intact. Hidden shortcuts keep their place when restored.
pub(crate) fn reorder(disk: &mut Disk, id: &str, target: &str, after: bool) -> bool {
    let mut keys: Vec<String> = disk.sidebar_links.iter().flatten()
        .map(|app| format!("link:{}", app.id)).collect();
    let mut tools: Vec<String> = TOOLS.iter().map(|key| key.to_string()).collect();
    if disk.settings.easy.minimal && disk.settings.sidebar {
        keys.append(&mut tools);
    } else {
        tools.append(&mut keys);
        keys = tools;
    }
    keys.sort_by_key(|key| disk.sidebar_order.iter().position(|k| k == key).unwrap_or(usize::MAX));
    let Some(from) = keys.iter().position(|k| k == id) else { return false };
    let Some(to) = keys.iter().position(|k| k == target) else { return false };
    if from == to || disk.sidebar_hidden.iter().any(|k| k == id || k == target) { return false; }
    let slot = to + usize::from(after) - usize::from(from < to);
    if slot == from { return false; }
    let item = keys.remove(from);
    keys.insert(slot, item);
    disk.sidebar_order = keys;
    true
}

pub(crate) fn toggle(disk: &mut Disk, id: &str) {
    let valid = id == "settings" || TOOLS.contains(&id)
        || id.strip_prefix("link:").is_some_and(|key|
            disk.sidebar_links.iter().flatten().any(|d| d.id == key));
    if !valid { return; }
    if disk.sidebar_hidden.iter().any(|v| v==id) {
        disk.sidebar_hidden.retain(|v| v!=id);
    } else {
        disk.sidebar_hidden.push(id.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn existing_shortcuts_are_recoverable_and_edits_persist() {
        let mut disk:Disk=serde_json::from_str(r##"{"sidebar_links":[
          {"id":"mine","title":"My link","url":"https://example.com/","colour":"#333333"},
          {"id":"yt","title":"YouTube","url":"https://www.youtube.com/","colour":"#222222"}]}"##).unwrap();
        migrate(&mut disk);
        let links=disk.sidebar_links.as_ref().unwrap();
        assert_eq!(links.len(),8);
        assert_eq!(links[0].id,"yt");
        assert_eq!(links[6].title,"GitHub");
        assert!(disk.sidebar_hidden.iter().any(|id| id=="link:mine"));
        toggle(&mut disk,"link:mine");
        toggle(&mut disk,"history");
        disk.sidebar_links.as_mut().unwrap().remove(0);
        let mut saved:Disk=serde_json::from_str(&serde_json::to_string(&disk).unwrap()).unwrap();
        migrate(&mut saved);
        assert!(!saved.sidebar_hidden.iter().any(|id|id=="link:mine"));
        assert!(saved.sidebar_hidden.iter().any(|id|id=="history"));
        assert_eq!(saved.sidebar_links.unwrap()[0].title,"Netflix");
    }
    #[test]
    fn upgrade_restores_settings_only_once() {
        let mut disk=Disk::default();
        migrate(&mut disk);
        disk.sidebar_layout=1;
        disk.sidebar_hidden=vec!["settings".into(),"history".into(),"link:youtube".into()];
        let links=serde_json::to_value(&disk.sidebar_links).unwrap();
        migrate(&mut disk);
        assert_eq!(disk.sidebar_hidden,["history","link:youtube"]);
        assert_eq!(serde_json::to_value(&disk.sidebar_links).unwrap(),links);
        toggle(&mut disk,"settings");
        migrate(&mut disk);
        assert!(disk.sidebar_hidden.iter().any(|id|id=="settings"));
    }
    #[test]
    fn fresh_profile_has_seven_sites() {
        let mut disk=Disk::default();
        migrate(&mut disk);
        let sites:Vec<_>=disk.sidebar_links.iter().flatten().map(|d|d.title.as_str()).collect();
        assert!(!disk.sidebar_hidden.iter().any(|id|id=="settings"));
        assert_eq!(sites,["YouTube","Netflix","Twitch","Spotify","Google","Discord","GitHub"]);
    }
}

#[test]
fn mixed_sidebar_order_survives_restart() {
    let mut disk = Disk::default();
    migrate(&mut disk);
    disk.settings.easy.minimal = true;
    disk.settings.sidebar = true;
    let links = serde_json::to_value(&disk.sidebar_links).unwrap();
    assert!(reorder(&mut disk, "home", "link:youtube", false));
    assert!(reorder(&mut disk, "link:github", "home", true));
    assert_eq!(&disk.sidebar_order[..3], ["home", "link:github", "link:youtube"]);
    assert!(!reorder(&mut disk, "home", "missing", false));
    assert!(!reorder(&mut disk, "link:youtube", "link:youtube", true));
    toggle(&mut disk, "home");
    assert!(!reorder(&mut disk, "home", "history", false));
    let saved: Disk = serde_json::from_slice(&serde_json::to_vec(&disk).unwrap()).unwrap();
    assert_eq!(saved.sidebar_order, disk.sidebar_order);
    assert_eq!(serde_json::to_value(saved.sidebar_links).unwrap(), links);
}
