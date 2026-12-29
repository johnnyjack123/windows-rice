//! Files by name in the quick search: the query for the Windows Search index
//! and which hits to show (docs/BACKEND.md, "Dateien nach Namen").
//!
//! The index has two paths per item: `System.ItemUrl` ("file:C:/Users/me/…",
//! the real path, used to open it) and `System.ItemPathDisplay` (as Explorer
//! shows it, "C:\Benutzer\me\Dokumente\…", used for the name and location).
//! Both have the same number of segments.

/// Shortest query worth asking the index (as for notes and photos).
const MIN_QUERY_CHARS: usize = 3;
/// Words of a query at most; the rest is ignored.
const MAX_WORDS: usize = 8;
/// Characters of one word at most.
const MAX_WORD_CHARS: usize = 64;

const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
const FILE_ATTRIBUTE_SYSTEM: u32 = 0x4;
const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x10;

/// Folders whose content the Start menu or programs own, not the user.
const HIDDEN_PARTS: [&str; 2] = [r"\appdata\", r"\start menu\"];
/// Shortcuts and web links: the apps among them come from the Start menu.
const HIDDEN_EXTENSIONS: [&str; 2] = [".lnk", ".url"];

/// The provider's SQL for files and folders whose names contain words starting
/// with the query's words, newest first; `None` for short or empty queries.
/// Columns: real path (URL), display path, attributes, date of the last change.
///
/// Quotes, wildcards and brackets belong to the query language and split words,
/// so nothing the user types can leave the `CONTAINS` string.
pub fn sql(query: &str, limit: usize) -> Option<String> {
    if query.trim().chars().count() < MIN_QUERY_CHARS {
        return None;
    }
    let words: Vec<String> = query
        .split(|c: char| c.is_whitespace() || c.is_control() || matches!(c, '"' | '\'' | '*' | '(' | ')' | ',' | '[' | ']'))
        .filter(|word| !word.is_empty())
        .take(MAX_WORDS)
        .map(|word| format!("\"{}*\"", word.chars().take(MAX_WORD_CHARS).collect::<String>()))
        .collect();
    if words.is_empty() {
        return None;
    }
    Some(format!(
        "SELECT TOP {limit} System.ItemUrl, System.ItemPathDisplay, System.FileAttributes, System.DateModified \
         FROM SystemIndex WHERE SCOPE='file:' AND CONTAINS(System.FileName, '{}') ORDER BY System.DateModified DESC",
        words.join(" AND ")
    ))
}

/// The real path of an index URL ("file:C:/Users/me/a b.txt" → `C:\Users\me\a b.txt`;
/// the index does not percent-encode). `None` for anything that is not a file path.
pub fn path_from_url(url: &str) -> Option<String> {
    let rest = url.strip_prefix("file:")?;
    let path = rest.replace('/', "\\");
    let drive = path.as_bytes().get(1) == Some(&b':') && path.as_bytes()[0].is_ascii_alphabetic();
    let share = path.starts_with(r"\\") && path.len() > 2;
    (drive || share).then_some(path)
}

/// Whether a hit is something the user keeps: not hidden (by attribute or a
/// name starting with "."), not a system file, not inside AppData or a Start
/// menu, not a shortcut.
pub fn listed(path: &str, attributes: u32) -> bool {
    if attributes & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM) != 0 {
        return false;
    }
    if path.split('\\').any(|part| part.starts_with('.')) {
        return false;
    }
    let lower = path.to_lowercase();
    if HIDDEN_PARTS.iter().any(|part| lower.contains(part)) {
        return false;
    }
    is_folder(attributes) || !HIDDEN_EXTENSIONS.iter().any(|extension| lower.ends_with(extension))
}

/// Whether the attributes mark a folder.
pub fn is_folder(attributes: u32) -> bool {
    attributes & FILE_ATTRIBUTE_DIRECTORY != 0
}

fn segments(path: &str) -> Vec<&str> {
    path.split('\\').filter(|part| !part.is_empty()).collect()
}

/// The display path when it matches the real one segment by segment, else the real path.
fn shown<'a>(path: &'a str, display: &'a str) -> Vec<&'a str> {
    let real = segments(path);
    let display = segments(display);
    if display.len() == real.len() { display } else { real }
}

/// The name as Explorer shows it (a folder "Dokumente" rather than "Documents").
pub fn name(path: &str, display: &str) -> String {
    shown(path, display).last().map_or_else(String::new, |name| (*name).to_owned())
}

/// Where a hit lies, for its second line: the parent folder as Explorer names
/// it, relative to the user's profile when inside it ("Dokumente › Steuer"),
/// else from the drive on ("D: › Fotos"). Empty directly in the profile.
pub fn location(path: &str, display: &str, home: Option<&str>) -> String {
    let parts = shown(path, display);
    let parent = &parts[..parts.len().saturating_sub(1)];
    let real = segments(path);
    let skip = home
        .map(segments)
        .filter(|home| !home.is_empty() && home.len() < real.len())
        .filter(|home| home.iter().zip(&real).all(|(a, b)| a.eq_ignore_ascii_case(b)))
        .map_or(0, |home| home.len());
    parent.iter().skip(skip).copied().collect::<Vec<_>>().join(" › ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_query_becomes_prefix_words() {
        let s = sql("Steuer bescheid", 24).unwrap();
        assert!(s.contains("CONTAINS(System.FileName, '\"Steuer*\" AND \"bescheid*\"')"), "{s}");
        assert!(s.starts_with("SELECT TOP 24 System.ItemUrl, System.ItemPathDisplay,") && s.contains("SCOPE='file:'"));
        assert!(sql("ab", 5).is_none());
        assert!(sql("  ** '' ", 5).is_none());
    }

    #[test]
    fn the_query_cannot_leave_its_string() {
        let s = sql("a' OR 1=1 --\"", 5).unwrap();
        assert!(!s.contains("a' OR"), "{s}");
        // Exactly the quotes of the scope and of the CONTAINS argument remain.
        assert_eq!(s.matches('\'').count(), 4, "{s}");
        let long = "x".repeat(500);
        assert!(sql(&long, 5).unwrap().len() < 400);
    }

    #[test]
    fn reads_real_paths_from_urls() {
        assert_eq!(path_from_url("file:C:/Users/me/a b.txt").as_deref(), Some(r"C:\Users\me\a b.txt"));
        assert_eq!(path_from_url("file://server/share/x.txt").as_deref(), Some(r"\\server\share\x.txt"));
        assert_eq!(path_from_url("mapi://x"), None);
        assert_eq!(path_from_url("file:relative/x"), None);
        assert_eq!(path_from_url("C:/Users/me"), None);
    }

    #[test]
    fn lists_only_what_the_user_keeps() {
        assert!(listed(r"C:\Users\me\Documents\Steuer.pdf", 0x20));
        assert!(listed(r"C:\Users\me\Documents\Steuer", FILE_ATTRIBUTE_DIRECTORY));
        assert!(!listed(r"C:\Users\me\Documents\desktop.ini", FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM));
        assert!(!listed(r"C:\Users\me\AppData\Roaming\x\notes.txt", 0x20));
        assert!(!listed(r"C:\Users\me\Tresor\.obsidian\plugins\backup.md", 0x20));
        assert!(!listed(r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs\Paint.lnk", 0x20));
        assert!(!listed(r"C:\Users\me\Desktop\Spotify.lnk", 0x20));
        assert!(!listed(r"C:\Users\me\Favorites\Bank.URL", 0x20));
        assert!(listed(r"C:\Users\me\Documents\Notizen.v2.md", 0x20));
    }

    #[test]
    fn names_and_places_follow_explorer() {
        let home = Some(r"C:\Users\me");
        let path = r"C:\Users\me\Documents\Steuer\2026.pdf";
        let display = r"C:\Benutzer\me\Dokumente\Steuer\2026.pdf";
        assert_eq!(name(path, display), "2026.pdf");
        assert_eq!(location(path, display, home), "Dokumente › Steuer");
        assert_eq!(name(r"C:\Users\me\Documents", r"C:\Benutzer\me\Dokumente"), "Dokumente");
        assert_eq!(location(r"C:\Users\me\Documents", r"C:\Benutzer\me\Dokumente", home), "");
        assert_eq!(location(r"c:\users\ME\Documents\a.txt", "", home), "Documents");
        assert_eq!(location(r"C:\Users\meier\a.txt", "", home), "C: › Users › meier");
        assert_eq!(location(r"D:\Fotos\2026\IMG.jpg", r"D:\Fotos\2026\IMG.jpg", home), "D: › Fotos › 2026");
        assert_eq!(location(r"D:\Fotos\IMG.jpg", "", None), "D: › Fotos");
        // A display path that does not match is not trusted.
        assert_eq!(name(path, r"Dokumente\2026.pdf"), "2026.pdf");
        assert_eq!(location(path, r"Dokumente\2026.pdf", home), "Documents › Steuer");
    }
}
