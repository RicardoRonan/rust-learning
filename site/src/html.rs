use crate::lessons::{Lesson, Snippet};
use crate::runner::RunOutput;
use crate::toolchain::Toolchain;

pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn home(lessons: &[Lesson], toolchain: &Toolchain) -> String {
    let main = format!(
        "<h1>Lessons</h1>\
         <p class=\"note\">Twenty-four lessons. Read one, then run the snippet or write your own in the <a href=\"/sandbox\">sandbox</a>.</p>\
         <p class=\"note\">{}</p>\
         <div class=\"map\">{}</div>",
        toolchain_note(toolchain),
        grouped_links(lessons, None)
    );
    page("Lessons", "", &main)
}

pub fn lesson(lessons: &[Lesson], lesson: &Lesson, toolchain: &Toolchain) -> String {
    let mut main = format!(
        "<article class=\"doc\"><h1>{}</h1>{}{}</article>",
        escape(&lesson.title),
        gate(lesson, toolchain),
        lesson.body_html
    );
    if !lesson.snippets.is_empty() {
        main.push_str(&snippet_section(&lesson.snippets));
    }
    page(&lesson.title, &nav(lessons, Some(&lesson.slug)), &main)
}

pub fn not_found(lessons: &[Lesson]) -> String {
    let main = "<h1>Lesson not found</h1><p class=\"note\">That slug is not one of the lesson files.</p>";
    page("Not found", &nav(lessons, None), main)
}

pub fn sandbox(
    lessons: &[Lesson],
    code: &str,
    output: Option<&RunOutput>,
    toolchain: &Toolchain,
) -> String {
    let mut main = format!(
        "<h1>Sandbox</h1>\
         <p class=\"note\">One file with a main function, compiled as edition {} by rustc {}. The compiler output is the point.</p>\
         <p class=\"note\">The server listens on 127.0.0.1. Your program runs in a jail with no network, a private directory, and limits on time, memory, processes, and file size.</p>\
         <form method=\"post\" action=\"/sandbox\">\
         <label for=\"code\">Program</label>\
         <textarea id=\"code\" name=\"code\" spellcheck=\"false\" autocapitalize=\"off\" autocomplete=\"off\">{}</textarea>\
         <div class=\"actions\"><button type=\"submit\">Run</button></div>\
         </form>",
        escape(toolchain.edition),
        escape(&toolchain.version),
        escape(code)
    );
    if let Some(output) = output {
        main.push_str(&result_section(output));
    }
    page("Sandbox", &nav(lessons, None), &main)
}

pub const STARTER: &str = "fn main() {\n    println!(\"hello\");\n}\n";

fn toolchain_note(toolchain: &Toolchain) -> String {
    format!(
        "This compiler is rustc {}. The sandbox uses edition {}, the newest it can compile. A line that says Since Rust 1.x is syntax an older compiler rejects. The concept around that line is the same.",
        escape(&toolchain.version),
        escape(toolchain.edition)
    )
}

fn gate(lesson: &Lesson, toolchain: &Toolchain) -> String {
    let Some(minor) = lesson.needs_rust else {
        return String::new();
    };
    if !toolchain.is_older_than(1, minor) {
        return String::new();
    }
    format!(
        "<p class=\"gate\">Since Rust 1.{minor} is in this lesson. You have rustc {}. That syntax will not compile here. The concept in the other sections still applies.</p>",
        escape(&toolchain.version)
    )
}

fn result_section(output: &RunOutput) -> String {
    let status = if output.timed_out && !output.compiled {
        "Compile timed out."
    } else if !output.compiled {
        "Did not compile."
    } else if output.timed_out {
        "Run timed out."
    } else if !output.ran {
        "Compiled. The program did not start."
    } else if !output.ok {
        "Program exited with an error."
    } else {
        "Finished."
    };
    let mut html = format!(
        "<section class=\"result\"><p class=\"status\">{status}</p><h2>Compiler</h2>{} ",
        pre_text(&output.compiler, "(no diagnostics)")
    );
    if output.compiled {
        html.push_str("<h2>Program stdout</h2>");
        html.push_str(&pre_text(&output.stdout, "(empty)"));
        html.push_str("<h2>Program stderr</h2>");
        html.push_str(&pre_text(&output.stderr, "(empty)"));
    } else {
        html.push_str("<h2>Program</h2><p class=\"note\">Not run.</p>");
    }
    html.push_str("</section>");
    html
}

fn pre_text(text: &str, empty: &str) -> String {
    let body = if text.is_empty() { empty } else { text };
    format!("<pre>{}</pre>", escape(body))
}

fn snippet_section(snippets: &[Snippet]) -> String {
    let mut html = String::from(
        "<section class=\"snippet\"><h2>Snippet</h2><p class=\"note\">Worked example from the notes. Read-only. Paste it into the sandbox if you want to run it.</p>",
    );
    for snippet in snippets {
        html.push_str(&format!("<h3>{}</h3>", escape(&snippet.name)));
        html.push_str(&pre_text(&snippet.source, ""));
    }
    html.push_str("</section>");
    html
}

fn nav(lessons: &[Lesson], current: Option<&str>) -> String {
    format!(
        "<nav class=\"lessons\" aria-label=\"Lessons\">{}</nav>",
        grouped_links(lessons, current)
    )
}

fn grouped_links(lessons: &[Lesson], current: Option<&str>) -> String {
    let mut out = String::new();
    for pass in ["Language", "Practice", "Build"] {
        let group: Vec<&Lesson> = lessons.iter().filter(|lesson| lesson.pass == pass).collect();
        if group.is_empty() {
            continue;
        }
        out.push_str(&format!("<section><h2>{}</h2><ol>", escape(pass)));
        for lesson in group {
            let current_attr = if current == Some(lesson.slug.as_str()) {
                " aria-current=\"page\""
            } else {
                ""
            };
            out.push_str(&format!(
                "<li><a href=\"/docs/{slug}\"{current_attr}>{title}</a></li>",
                slug = escape(&lesson.slug),
                title = escape(&lesson.title),
            ));
        }
        out.push_str("</ol></section>");
    }
    out
}

fn page(title: &str, nav: &str, main: &str) -> String {
    let class = if nav.is_empty() { "frame single" } else { "frame" };
    format!(
        "<!DOCTYPE html>\
         <html lang=\"en\">\
         <head>\
         <meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>{title} - Rust notes</title>\
         <link rel=\"stylesheet\" href=\"/style.css\">\
         </head>\
         <body>\
         <header class=\"top\">\
         <div class=\"bar\">\
         <a class=\"mark\" href=\"/\">Rust notes</a>\
         <nav class=\"top-nav\" aria-label=\"Site\">\
         <a href=\"/\">Lessons</a>\
         <a href=\"/sandbox\">Sandbox</a>\
         </nav>\
         </div>\
         </header>\
         <div class=\"{class}\">{nav}<main>{main}</main></div>\
         </body>\
         </html>",
        title = escape(title),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_markup() {
        assert!(!escape("</textarea><script>").contains('<'));
        assert!(escape("a & b").contains("&amp;"));
    }
}
