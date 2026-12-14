use std::fs;
use std::path::{Path, PathBuf};

use pulldown_cmark::{html, Event, Options, Parser};

pub struct Snippet {
    pub name: String,
    pub source: String,
}

pub struct Lesson {
    pub slug: String,
    pub title: String,
    pub order: String,
    pub pass: &'static str,
    pub body_html: String,
    pub snippets: Vec<Snippet>,
    /// Highest `Since Rust 1.N` in the lesson, if any.
    pub needs_rust: Option<u32>,
}

pub fn resources_dir() -> Result<PathBuf, String> {
    let dir = if let Ok(dir) = std::env::var("RESOURCES_DIR") {
        PathBuf::from(dir)
    } else {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../resources")
    };
    fs::canonicalize(&dir).map_err(|err| format!("{}: {err}", dir.display()))
}

pub fn load(resources: &Path) -> Result<Vec<Lesson>, String> {
    let lessons_dir = resources.join("lessons");
    let snippets_dir = resources.join("snippets");
    let mut paths = Vec::new();
    let entries = fs::read_dir(&lessons_dir)
        .map_err(|err| format!("read {}: {err}", lessons_dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|err| format!("read {}: {err}", lessons_dir.display()))?;
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) == Some("md") {
            paths.push(path);
        }
    }
    paths.sort();

    let mut lessons = Vec::new();
    for path in paths {
        lessons.push(read_lesson(&path, &snippets_dir)?);
    }
    lessons.sort_by(|a, b| a.order.cmp(&b.order).then(a.slug.cmp(&b.slug)));
    if lessons.is_empty() {
        return Err(format!("no lessons in {}", lessons_dir.display()));
    }
    Ok(lessons)
}

fn read_lesson(path: &Path, snippets_dir: &Path) -> Result<Lesson, String> {
    let slug = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .ok_or_else(|| format!("bad lesson name {}", path.display()))?
        .to_string();
    let order = number_prefix(&slug).unwrap_or("99").to_string();
    let markdown = fs::read_to_string(path).map_err(|err| format!("read {}: {err}", path.display()))?;
    let (title, body) = split_title(&markdown);
    let snippets = matching_snippets(&order, snippets_dir)?;
    Ok(Lesson {
        slug,
        title,
        pass: pass_of(&order),
        order,
        body_html: markdown_to_html(body),
        snippets,
        needs_rust: crate::toolchain::since_rust_minor(&markdown),
    })
}

fn number_prefix(stem: &str) -> Option<&str> {
    let (num, _) = stem.split_once('-')?;
    if num.len() == 2 && num.bytes().all(|byte| byte.is_ascii_digit()) {
        Some(num)
    } else {
        None
    }
}

fn pass_of(order: &str) -> &'static str {
    let number: u32 = order.parse().unwrap_or(99);
    if number <= 12 {
        "Language"
    } else if number <= 21 {
        "Practice"
    } else {
        "Build"
    }
}

fn matching_snippets(order: &str, dir: &Path) -> Result<Vec<Snippet>, String> {
    let prefix = format!("{order}_");
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return Ok(Vec::new()),
    };
    let mut snippets = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|err| format!("read {}: {err}", dir.display()))?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with(&prefix) && name.ends_with(".rs") {
            let source = fs::read_to_string(entry.path())
                .map_err(|err| format!("read {}: {err}", entry.path().display()))?;
            snippets.push(Snippet {
                name: name.into_owned(),
                source,
            });
        }
    }
    snippets.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(snippets)
}

pub fn split_title(markdown: &str) -> (String, &str) {
    let trimmed = markdown.trim_start_matches(['\n', '\r']);
    let Some(rest) = trimmed.strip_prefix("# ") else {
        return ("Untitled".to_string(), markdown);
    };
    match rest.split_once('\n') {
        Some((title, body)) => (title.trim().to_string(), body),
        None => (rest.trim().to_string(), ""),
    }
}

/// Lesson text is trusted, and raw HTML in the markdown is still turned into text.
pub fn markdown_to_html(markdown: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    let parser = Parser::new_ext(markdown, options).map(|event| match event {
        Event::Html(text) | Event::InlineHtml(text) => Event::Text(text),
        other => other,
    });
    let mut html_out = String::new();
    html::push_html(&mut html_out, parser);
    html_out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_lessons_and_matching_snippets() {
        let lessons = load(&resources_dir().unwrap()).unwrap();
        assert_eq!(lessons.len(), 24);
        assert!(lessons.iter().all(|lesson| lesson.slug != "my-notes"));
        let toolchain = lessons
            .iter()
            .find(|lesson| lesson.slug == "01-toolchain")
            .unwrap();
        assert!(toolchain.title.contains("Toolchain"));
        assert!(toolchain.needs_rust.is_some());
        assert!(toolchain.snippets.is_empty());
        assert!(toolchain.body_html.contains("cargo"));
        let ownership = lessons
            .iter()
            .find(|lesson| lesson.slug == "04-ownership")
            .unwrap();
        assert_eq!(ownership.needs_rust, None);
        assert!(
            ownership
                .snippets
                .iter()
                .any(|snippet| snippet.name == "04_ownership.rs")
        );
        let flow = lessons
            .iter()
            .find(|lesson| lesson.slug == "03-control-flow")
            .unwrap();
        assert_eq!(flow.needs_rust, Some(95));
    }

    #[test]
    fn escapes_raw_html_in_markdown() {
        let html = markdown_to_html("<script>alert(1)</script>\n");
        assert!(!html.to_ascii_lowercase().contains("<script"));
    }

    #[test]
    fn splits_the_first_heading() {
        let (title, body) = split_title("# 01. Toolchain\n\nHello\n");
        assert_eq!(title, "01. Toolchain");
        assert!(body.contains("Hello"));
    }
}
