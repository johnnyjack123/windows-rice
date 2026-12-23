//! Clipboard history and Screenshots folder (docs/BACKEND.md §4
//! "Zwischenablage"): what was copied, newest first and without duplicates,
//! kept in memory only; and which files of the Screenshots folder rice shows.

use crate::contract::{ClipEntry, ClipKind};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};

/// Entries kept; older ones drop off.
pub const LIMIT: usize = 50;
/// Characters of a text the frontend gets; it shows a few lines.
pub const PREVIEW_CHARS: usize = 2000;
/// Longer texts (UTF-8 bytes) are not recorded (Windows' own history stops at 4 MB).
pub const TEXT_MAX_BYTES: usize = 1 << 20;
/// Screenshots `screenshots_list` returns, newest first.
pub const SCREENSHOTS_SHOWN: usize = 30;

/// What was copied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipContent {
    Text(String),
    /// An image, saved as PNG in rice's cache folder.
    Image { file: PathBuf, width: u32, height: u32, hash: u64 },
    Files(Vec<PathBuf>),
}

impl ClipContent {
    /// The same thing copied again (an image is a new file each time).
    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Text(a), Self::Text(b)) => a == b,
            (Self::Image { hash: a, width: aw, height: ah, .. }, Self::Image { hash: b, width: bw, height: bh, .. }) => {
                (a, aw, ah) == (b, bw, bh)
            }
            (Self::Files(a), Self::Files(b)) => a == b,
            _ => false,
        }
    }
}

/// One entry with its id and time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipItem {
    pub id: String,
    pub time: String,
    pub content: ClipContent,
}

impl ClipItem {
    /// How the frontend sees it.
    pub fn entry(&self) -> ClipEntry {
        let mut entry =
            ClipEntry { id: self.id.clone(), kind: ClipKind::Text, time: self.time.clone(), text: None, width: None, height: None, files: Vec::new() };
        match &self.content {
            ClipContent::Text(text) => entry.text = Some(text.chars().take(PREVIEW_CHARS).collect()),
            ClipContent::Image { width, height, .. } => {
                entry.kind = ClipKind::Image;
                entry.width = Some(*width);
                entry.height = Some(*height);
            }
            ClipContent::Files(paths) => {
                entry.kind = ClipKind::Files;
                entry.files = paths.iter().map(|p| file_name(p)).collect();
            }
        }
        entry
    }
}

fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(|| path.to_string_lossy().into_owned(), |n| n.to_string_lossy().into_owned())
}

/// The history, newest first.
#[derive(Debug, Default)]
pub struct ClipHistory {
    items: VecDeque<ClipItem>,
    next: u64,
}

impl ClipHistory {
    /// Puts what was just copied on top; something already in the history
    /// moves up instead of appearing twice. Returns contents nobody needs any
    /// more (the duplicate, entries that fell off), so their files can go.
    pub fn add(&mut self, content: ClipContent, time: String) -> Vec<ClipContent> {
        let mut unused = Vec::new();
        if let Some(index) = self.items.iter().position(|item| item.content.same(&content)) {
            if let Some(mut item) = self.items.remove(index) {
                item.time = time;
                if item.content != content {
                    unused.push(content);
                }
                self.items.push_front(item);
            }
            return unused;
        }
        self.next += 1;
        self.items.push_front(ClipItem { id: format!("c{}", self.next), time, content });
        while self.items.len() > LIMIT {
            unused.extend(self.items.pop_back().map(|item| item.content));
        }
        unused
    }

    pub fn get(&self, id: &str) -> Option<&ClipItem> {
        self.items.iter().find(|item| item.id == id)
    }

    pub fn remove(&mut self, id: &str) -> Option<ClipItem> {
        let index = self.items.iter().position(|item| item.id == id)?;
        self.items.remove(index)
    }

    /// Empties the history and returns what was in it.
    pub fn clear(&mut self) -> Vec<ClipItem> {
        self.items.drain(..).collect()
    }

    /// Newest first.
    pub fn entries(&self) -> Vec<ClipEntry> {
        self.items.iter().map(ClipItem::entry).collect()
    }
}

/// Whether a name from the Screenshots folder (or from the frontend) is a
/// picture directly in that folder: no path parts, an image extension.
pub fn is_screenshot_name(name: &str) -> bool {
    const EXTENSIONS: [&str; 6] = ["png", "jpg", "jpeg", "gif", "bmp", "webp"];
    let plain = !name.is_empty() && !name.starts_with('.') && !name.contains(['/', '\\', ':']) && name != "..";
    let extension = Path::new(name).extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase);
    plain && extension.is_some_and(|e| EXTENSIONS.contains(&e.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image(name: &str, hash: u64) -> ClipContent {
        ClipContent::Image { file: PathBuf::from(name), width: 10, height: 5, hash }
    }

    #[test]
    fn keeps_newest_first_without_duplicates() {
        let mut history = ClipHistory::default();
        assert!(history.add(ClipContent::Text("a".into()), "t1".into()).is_empty());
        assert!(history.add(image("1.png", 7), "t2".into()).is_empty());
        assert!(history.add(ClipContent::Text("b".into()), "t3".into()).is_empty());
        // Copying "a" again moves it up and keeps its id.
        assert!(history.add(ClipContent::Text("a".into()), "t4".into()).is_empty());
        let entries = history.entries();
        assert_eq!(entries.iter().map(|e| e.text.as_deref()).collect::<Vec<_>>(), [Some("a"), Some("b"), None]);
        assert_eq!((entries[0].id.as_str(), entries[0].time.as_str()), ("c1", "t4"));
        // The same picture again: the new file is not needed.
        assert_eq!(history.add(image("2.png", 7), "t5".into()), [image("2.png", 7)]);
        assert_eq!(history.entries()[0].kind, ClipKind::Image);
        assert_eq!(history.entries()[0].width, Some(10));
    }

    #[test]
    fn drops_the_oldest_beyond_the_limit() {
        let mut history = ClipHistory::default();
        history.add(image("first.png", 0), "t".into());
        let mut unused = Vec::new();
        for i in 1..=LIMIT {
            unused.extend(history.add(ClipContent::Text(i.to_string()), "t".into()));
        }
        assert_eq!(unused, [image("first.png", 0)]);
        assert_eq!(history.entries().len(), LIMIT);
        assert!(history.get("c1").is_none());
        assert!(history.remove("c2").is_some());
        assert_eq!(history.clear().len(), LIMIT - 1);
        assert!(history.entries().is_empty());
    }

    #[test]
    fn shows_files_by_name_and_shortens_long_text() {
        let mut history = ClipHistory::default();
        history.add(ClipContent::Files(vec![PathBuf::from(r"C:\x\a.txt"), PathBuf::from(r"C:\y\b.png")]), "t".into());
        assert_eq!(history.entries()[0].files, ["a.txt", "b.png"]);
        history.add(ClipContent::Text("x".repeat(PREVIEW_CHARS + 5)), "t".into());
        assert_eq!(history.entries()[0].text.as_ref().map(String::len), Some(PREVIEW_CHARS));
    }

    #[test]
    fn accepts_only_pictures_in_the_folder() {
        assert!(is_screenshot_name("Screenshot 2026-12-22 140312.png"));
        assert!(is_screenshot_name("Bild.JPG"));
        for bad in ["", "..", ".hidden.png", r"..\secret.png", "a/b.png", "C:x.png", "notes.txt", "noext"] {
            assert!(!is_screenshot_name(bad), "{bad}");
        }
    }
}
