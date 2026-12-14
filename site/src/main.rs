mod html;
mod lessons;
mod runner;
mod toolchain;

use std::sync::Arc;

use axum::extract::{DefaultBodyLimit, Form, Path, State};
use axum::http::{header, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use serde::Deserialize;

use runner::{JailedRunner, RunOutput, Runner};
use toolchain::Toolchain;

#[derive(Clone)]
struct AppState {
    lessons: Arc<Vec<lessons::Lesson>>,
    runner: Arc<dyn Runner>,
    toolchain: Toolchain,
}

#[derive(Deserialize)]
struct SandboxForm {
    code: String,
}

#[tokio::main]
async fn main() -> Result<(), String> {
    let app = router(boot()?);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .map_err(|err| format!("bind 127.0.0.1:3000: {err}"))?;
    println!("http://127.0.0.1:3000");
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .map_err(|err| format!("server: {err}"))?;
    Ok(())
}

fn boot() -> Result<AppState, String> {
    let lessons = Arc::new(lessons::load(&lessons::resources_dir()?)?);
    let jailed = JailedRunner::new()?;
    let toolchain = jailed.toolchain().clone();
    let runner: Arc<dyn Runner> = Arc::new(jailed);
    Ok(AppState {
        lessons,
        runner,
        toolchain,
    })
}

fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/docs/{slug}", get(doc))
        .route("/sandbox", get(sandbox_form).post(sandbox_run))
        .route("/style.css", get(css))
        .layer(DefaultBodyLimit::max(64 * 1024))
        .with_state(state)
}

async fn index(State(state): State<AppState>) -> Html<String> {
    Html(html::home(&state.lessons, &state.toolchain))
}

async fn doc(State(state): State<AppState>, Path(slug): Path<String>) -> Response {
    match state.lessons.iter().find(|lesson| lesson.slug == slug) {
        Some(lesson) => Html(html::lesson(&state.lessons, lesson, &state.toolchain)).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Html(html::not_found(&state.lessons)),
        )
            .into_response(),
    }
}

async fn sandbox_form(State(state): State<AppState>) -> Html<String> {
    Html(html::sandbox(
        &state.lessons,
        html::STARTER,
        None,
        &state.toolchain,
    ))
}

async fn sandbox_run(State(state): State<AppState>, Form(form): Form<SandboxForm>) -> Html<String> {
    let code = form.code;
    let runner = Arc::clone(&state.runner);
    let source = code.clone();
    let output = tokio::task::spawn_blocking(move || runner.run(&source))
        .await
        .unwrap_or_else(|err| RunOutput {
            compiled: false,
            ran: false,
            ok: false,
            timed_out: false,
            compiler: format!("runner task stopped: {err}"),
            stdout: String::new(),
            stderr: String::new(),
        });
    Html(html::sandbox(
        &state.lessons,
        &code,
        Some(&output),
        &state.toolchain,
    ))
}

async fn css() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        include_str!("../static/style.css"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn body_of(response: Response) -> String {
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    #[tokio::test]
    async fn home_lists_every_lesson() {
        let app = router(boot().unwrap());
        let response = app
            .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = body_of(response).await;
        assert_eq!(body.matches("href=\"/docs/").count(), 24);
        assert!(body.contains("Toolchain"));
        assert!(!body.contains("my-notes"));
    }

    #[tokio::test]
    async fn lesson_page_includes_commands_and_skips_missing_slugs() {
        let app = router(boot().unwrap());
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/docs/01-toolchain")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = body_of(response).await;
        assert!(body.contains("cargo new"));
        assert!(body.contains("<pre>"));

        let missing = app
            .oneshot(
                Request::builder()
                    .uri("/docs/not-a-lesson")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(missing.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn sandbox_runs_a_program() {
        let app = router(boot().unwrap());
        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/sandbox")
                    .header("content-type", "application/x-www-form-urlencoded")
                    .body(Body::from("code=fn+main()+%7B+println!(%22hi-web%22)%3B+%7D"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = body_of(response).await;
        assert!(body.contains("Finished"), "{body}");
        assert!(body.contains("hi-web"), "{body}");
    }
}
