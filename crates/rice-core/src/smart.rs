//! Smart search (notes and photos through Emberwick's semantic search): the
//! requests rice sends and how it reads the answers (docs/BACKEND.md, "Smarte Suche").
//! Protocol: <https://github.com/johnnyjack123/emberwick/blob/main/docs/runtime-api.md>.

use crate::contract::{SmartContent, SmartFolder, SmartResult};
use serde_json::{Value, json};

/// Results per kind the launcher shows at most.
pub const RESULTS_PER_KIND: usize = 3;
/// Cosine similarity a note needs (EmbeddingGemma): below it, matches are guesses.
pub const NOTE_MIN_SCORE: f64 = 0.35;
/// Cosine similarity a photo needs (SigLIP 2): fitting photos score 0.10–0.14,
/// others below 0.09 (Emberwick's measurements).
pub const PHOTO_MIN_SCORE: f64 = 0.10;
/// Shortest query worth searching; shorter ones match everything a little.
pub const MIN_QUERY_CHARS: usize = 3;
/// Longest query Emberwick accepts.
const MAX_QUERY_CHARS: usize = 2000;

/// The query as rice sends it, or `None` if it is too short to search.
pub fn usable_query(query: &str) -> Option<String> {
    let query = query.trim();
    (query.chars().count() >= MIN_QUERY_CHARS).then(|| query.chars().take(MAX_QUERY_CHARS).collect())
}

/// Parameters of `index.search`: by meaning (`semantic`), or by words only when
/// the models cannot load.
pub fn search_params(query: &str, semantic: bool) -> Value {
    json!({
        "query": query,
        "k": RESULTS_PER_KIND,
        "kind": ["note", "photo"],
        "mode": if semantic { "semantic" } else { "keyword" },
    })
}

/// The results of an `index.search` answer worth showing, best first per kind.
/// Scores only count for `semantic` answers; keyword scores (BM25) have no scale.
pub fn results(answer: &Value, semantic: bool) -> Vec<SmartResult> {
    let mut found = Vec::new();
    let (mut notes, mut photos) = (0, 0);
    for result in answer["results"].as_array().into_iter().flatten() {
        let Some(path) = text(&result["path"]) else {
            continue;
        };
        let photo = result["kind"].as_str() == Some("photo");
        let (count, min_score) = if photo { (&mut photos, PHOTO_MIN_SCORE) } else { (&mut notes, NOTE_MIN_SCORE) };
        let score = result["score"].as_f64().unwrap_or(0.0);
        if *count >= RESULTS_PER_KIND || (semantic && score < min_score) {
            continue;
        }
        *count += 1;
        let relative = result["relative_path"].as_str().unwrap_or_default();
        found.push(SmartResult {
            kind: if photo { "photo" } else { "note" },
            title: text(&result["title"]).unwrap_or_else(|| file_name(&path)),
            folder: relative.rsplit_once('/').map_or("", |(folder, _)| folder).to_owned(),
            heading: if photo { None } else { text(&result["heading"]) },
            snippet: if photo { None } else { text(&result["snippet"]).map(|snippet| one_line(&snippet)) },
            taken: if photo { text(&result["taken"]) } else { None },
            path,
        });
    }
    found
}

/// The folders of an `index.list` answer.
pub fn folders(answer: &Value) -> Vec<SmartFolder> {
    answer["indexes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let content: Vec<SmartContent> = entry["content"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|kind| match kind.as_str() {
                    Some("notes") => Some(SmartContent::Notes),
                    Some("photos") => Some(SmartContent::Photos),
                    _ => None,
                })
                .collect();
            let state = entry["state"]
                .as_str()
                .filter(|state| matches!(*state, "new" | "queued" | "syncing" | "pending" | "ready"))
                .unwrap_or("new");
            Some(SmartFolder {
                index: text(&entry["index"])?,
                path: text(&entry["path"])?,
                notes: if content.contains(&SmartContent::Notes) { entry["files"].as_u64() } else { None },
                photos: if content.contains(&SmartContent::Photos) { entry["photos"]["photos"].as_u64() } else { None },
                state: state.to_owned(),
                content,
            })
        })
        .collect()
}

/// The first problem (in Emberwick's own words) of a module the search needs,
/// from a `runtime.status` answer; photo folders also need the photo module.
pub fn module_problem(status: &Value, photos: bool) -> Option<String> {
    let needed: &[&str] = if photos { &["embed", "index", "photos"] } else { &["embed", "index"] };
    needed.iter().find_map(|id| text(&status["modules"][*id]["problem"]))
}

fn text(value: &Value) -> Option<String> {
    value.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned)
}

fn file_name(path: &str) -> String {
    path.rsplit(['\\', '/']).next().unwrap_or(path).to_owned()
}

/// Line breaks and runs of spaces in a snippet become single spaces.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_queries_are_not_searched() {
        assert_eq!(usable_query("  ab "), None);
        assert_eq!(usable_query(" Brot ").as_deref(), Some("Brot"));
        assert_eq!(usable_query(&"x".repeat(3000)).map(|q| q.len()), Some(2000));
    }

    #[test]
    fn keeps_good_matches_per_kind() {
        let answer = json!({ "results": [
            { "path": "C:\\Tresor\\Rezepte\\Brot.md", "relative_path": "Rezepte/Brot.md", "title": "Brot",
              "heading": "Sauerteig", "snippet": "Über Nacht\n  gehen lassen.", "score": 0.61 },
            { "path": "C:\\Tresor\\Einkauf.md", "relative_path": "Einkauf.md", "title": "Einkauf", "score": 0.2 },
            { "kind": "photo", "path": "C:\\Bilder\\2024\\IMG_1.jpg", "relative_path": "2024/IMG_1.jpg",
              "title": "IMG_1.jpg", "taken": "2024-08-12T14:03:00", "score": 0.12 },
            { "kind": "photo", "path": "C:\\Bilder\\IMG_2.jpg", "relative_path": "IMG_2.jpg", "score": 0.05 },
        ]});
        let found = results(&answer, true);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].title, "Brot");
        assert_eq!(found[0].folder, "Rezepte");
        assert_eq!(found[0].heading.as_deref(), Some("Sauerteig"));
        assert_eq!(found[0].snippet.as_deref(), Some("Über Nacht gehen lassen."));
        assert_eq!(found[1].kind, "photo");
        assert_eq!(found[1].folder, "2024");
        assert_eq!(found[1].taken.as_deref(), Some("2024-08-12T14:03:00"));
        // Keyword answers keep every result, and a missing title becomes the file name.
        let words = results(&answer, false);
        assert_eq!(words.len(), 4);
        assert_eq!(words[3].title, "IMG_2.jpg");
        assert_eq!(words[3].folder, "");
    }

    #[test]
    fn reads_folders_and_problems() {
        let list = json!({ "indexes": [
            { "index": "7842", "path": "C:\\Tresor", "state": "ready", "files": 1834, "content": ["notes"] },
            { "index": "9a1b", "path": "C:\\Bilder", "state": "odd", "content": ["photos"], "photos": { "photos": 4211 } },
            { "path": "missing index" },
        ]});
        let found = folders(&list);
        assert_eq!(found.len(), 2);
        assert_eq!((found[0].notes, found[0].photos), (Some(1834), None));
        assert_eq!((found[1].state.as_str(), found[1].photos), ("new", Some(4211)));
        let status = json!({ "modules": { "embed": { "state": "idle" }, "photos": { "problem": "Fotosuche fehlt." } } });
        assert_eq!(module_problem(&status, false), None);
        assert_eq!(module_problem(&status, true).as_deref(), Some("Fotosuche fehlt."));
    }
}
