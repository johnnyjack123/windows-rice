//! The app launcher's pure parts: which Start menu entries are worth listing,
//! and the launch counts that rank them (`launcher.json`).

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Start menu entries that open documents or links rather than apps.
const DOCUMENT_EXTENSIONS: [&str; 11] = [".url", ".website", ".txt", ".md", ".rtf", ".pdf", ".htm", ".html", ".chm", ".ini", ".log"];

/// Whether a Start menu entry belongs in the launcher: apps yes; uninstallers,
/// read-me files and web links no.
///
/// `id` is the entry's parsing name in `shell:AppsFolder` (an AUMID or a path
/// below a known folder), `name` its display name.
pub fn is_listed(id: &str, name: &str) -> bool {
    if id.trim().is_empty() || name.trim().is_empty() {
        return false;
    }
    let id = id.to_lowercase();
    if id.starts_with("http://") || id.starts_with("https://") {
        return false;
    }
    if DOCUMENT_EXTENSIONS.iter().any(|ext| id.ends_with(ext)) {
        return false;
    }
    let file = id.rsplit(['\\', '/']).next().unwrap_or_default();
    !(file.starts_with("unins") || file.contains("uninstall"))
}

/// Keeps the first entry per display name: some apps appear twice in the
/// Start menu (once by AUMID, once by path), and two equal rows only confuse.
pub fn dedupe(entries: Vec<(String, String)>) -> Vec<(String, String)> {
    let mut seen = HashSet::new();
    entries.into_iter().filter(|(_, name)| seen.insert(name.to_lowercase())).collect()
}

/// Launch counts by app id.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    #[serde(default)]
    pub launches: HashMap<String, u32>,
}

impl Usage {
    /// Reads `launcher.json`; a missing or broken file starts from zero.
    pub fn from_json(text: &str) -> Self {
        serde_json::from_str(text).unwrap_or_default()
    }

    /// How often `id` was started from rice.
    pub fn count(&self, id: &str) -> u32 {
        self.launches.get(id).copied().unwrap_or(0)
    }

    /// Counts one more start of `id`.
    pub fn record(&mut self, id: &str) {
        let count = self.launches.entry(id.to_owned()).or_insert(0);
        *count = count.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_apps_but_not_uninstallers_or_documents() {
        assert!(is_listed("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App", "Rechner"));
        assert!(is_listed(r"{6D809377-6AF0-444B-8957-A3773F02200E}\Mozilla Firefox\firefox.exe", "Firefox"));
        assert!(is_listed("Microsoft.Windows.Explorer", "Explorer"));
        assert!(!is_listed(r"{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}\Foo\unins000.exe", "Foo deinstallieren"));
        assert!(!is_listed(r"{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}\Foo\Uninstall Foo.exe", "Uninstall Foo"));
        assert!(!is_listed(r"{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}\Foo\README.TXT", "Liesmich"));
        assert!(!is_listed("https://example.org/", "Website"));
        assert!(!is_listed("C:\\Foo\\Help.chm", "Hilfe"));
        assert!(!is_listed("", "Leer"));
        assert!(!is_listed("App!Id", "  "));
    }

    #[test]
    fn keeps_the_first_entry_per_name() {
        let entries = vec![
            ("a".to_owned(), "Terminal".to_owned()),
            ("b".to_owned(), "terminal".to_owned()),
            ("c".to_owned(), "Rechner".to_owned()),
        ];
        let ids: Vec<_> = dedupe(entries).into_iter().map(|(id, _)| id).collect();
        assert_eq!(ids, ["a", "c"]);
    }

    #[test]
    fn counts_launches_and_survives_a_broken_file() {
        let mut usage = Usage::from_json("{ not json");
        assert_eq!(usage, Usage::default());
        usage.record("app");
        usage.record("app");
        assert_eq!(usage.count("app"), 2);
        assert_eq!(usage.count("other"), 0);
        let text = serde_json::to_string(&usage).unwrap();
        assert_eq!(Usage::from_json(&text), usage);
        assert_eq!(Usage::from_json("{}"), Usage::default());
    }
}
