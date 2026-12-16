// Local history is unique by full URL. Keep row identities stable when a tab
// finishes loading and moves an entry while the history panel is open.
use crate::Entry;
use serde::Serialize;
use sha2::{Digest, Sha256};

const PAGE: usize = 100;

#[derive(Serialize)]
pub(crate) struct Row<'a> {
    pub index: usize,
    pub key: String,
    pub url: &'a str,
    pub title: &'a str,
}

fn key(entry: &Entry) -> String {
    // A fixed-size key also works for addresses longer than the IPC limit.
    format!("{:x}", Sha256::digest(entry.url.as_bytes()))
}

pub(crate) fn remove(entries: &mut Vec<Entry>, index: usize, expected: &str) -> bool {
    if expected.len() != 64 || !expected.bytes().all(|b| b.is_ascii_hexdigit()) {
        return false;
    }
    let found = if entries.get(index).is_some_and(|e| key(e) == expected) {
        Some(index)
    } else {
        entries.iter().position(|e| key(e) == expected)
    };
    if let Some(i) = found {
        entries.remove(i);
        return true;
    }
    false
}

fn matches(entry: &Entry, words: &[&str]) -> bool {
    if words.is_empty() { return true; }
    let mut text = entry.title.to_lowercase();
    text.push(' ');
    text.push_str(&entry.url.to_lowercase());
    if words.iter().all(|w| text.contains(*w)) { return true; }
    // Searches can be saved as e.g. ?q=caf%C3%A9+tables even without a page title.
    if let Some((_, query)) = entry.url.split_once('?') {
        let query = query.split('#').next().unwrap_or("");
        if query.contains('%') || query.contains('+') {
            for (_, value) in url::form_urlencoded::parse(query.as_bytes()) {
                text.push(' ');
                text.push_str(&value.to_lowercase());
            }
            return words.iter().all(|w| text.contains(*w));
        }
    }
    false
}

pub(crate) fn page<'a>(entries: &'a [Entry], query: &str, requested: usize)
    -> (usize, usize, Vec<Row<'a>>)
{
    let lower = query.to_lowercase();
    let words: Vec<_> = lower.split_whitespace().collect();
    let mut indices = Vec::new();
    if !words.is_empty() {
        indices.extend(entries.iter().enumerate().filter_map(|(i, e)| matches(e, &words).then_some(i)));
    }
    let total = if words.is_empty() { entries.len() } else { indices.len() };
    let current = requested.min(total.saturating_sub(1) / PAGE);
    let offset = current * PAGE;
    let rows = (offset..(offset + PAGE).min(total)).map(|position| {
        let index = if words.is_empty() { position } else { indices[position] };
        let entry = &entries[index];
        Row { index, key: key(entry), title: &entry.title, url: &entry.url }
    }).collect();
    (current, total, rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn entry(i: usize) -> Entry {
        Entry { title: format!("Velocity results {i}"), url: format!("https://example.org/search?q={i}") }
    }
    #[test]
    fn finds_titles_addresses_and_encoded_searches() {
        let entries = [
            entry(1),
            Entry { title: "".into(), url: "https://search.test/?q=caf%C3%A9+tables".into() },
        ];
        assert_eq!(page(&entries,"  RESULTS ExAmPle.OrG ",0).1,1);
        assert_eq!(page(&entries,"CAFÉ tables",0).2[0].index,1);
        assert_eq!(page(&entries,"no match",usize::MAX).0,0);
        assert_eq!(page(&entries,"   ",0).1,2);
    }
    #[test]
    fn deletion_survives_reordering_and_preserves_similar_searches() {
        let mut entries = vec![entry(1), entry(10), entry(11)];
        let id = page(&entries,"q=1",0).2[0].key.clone();
        entries.insert(0,entry(2));
        assert!(remove(&mut entries,0,&id));
        assert!(!remove(&mut entries,0,&id));
        assert!(!remove(&mut entries,1,""));
        assert_eq!(entries.len(),3);
        assert_eq!(entries[1].url,entry(10).url);
        assert_eq!(entries[2].url,entry(11).url);
    }
    #[test]
    fn deleting_last_result_clamps_to_previous_filtered_page() {
        let mut entries: Vec<_> = (0..101).map(entry).collect();
        entries.extend((101..701).map(|i| Entry { title:"Unrelated".into(), ..entry(i) }));
        let last = page(&entries,"velocity",1).2.pop().unwrap();
        let (i,id)=(last.index,last.key);
        assert!(remove(&mut entries,i,&id));
        let (current,count,rows)=page(&entries,"velocity",1);
        assert_eq!((current,count,rows.len()),(0,100,100));
        assert_eq!(page(&entries,"q=700",0).1,1);
    }
}
