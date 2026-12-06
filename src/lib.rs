//! rusmirskopljak.com — Axum on Cloudflare Workers.

pub mod content;

use askama::Template;
use axum::{Router, extract::Path, http::StatusCode, response::Html, routing::get};
use content::{SYSTEMS, Segment, System};
use tower_service::Service;
use worker::{Context, Env, HttpRequest, event};

pub fn router() -> Router {
    Router::new()
        .route("/", get(index))
        .route("/healthz", get(healthz))
        .route("/projects", get(projects))
        .route("/projects/{slug}", get(project))
}

async fn index() -> Html<&'static str> {
    Html(include_str!("../templates/index.html"))
}

async fn healthz() -> &'static str {
    "ok"
}

#[derive(Template)]
#[template(path = "projects.html")]
struct ProjectsPage {
    systems: &'static [System],
}

#[derive(Template)]
#[template(path = "project.html")]
struct ProjectPage {
    system: &'static System,
}

async fn projects() -> Result<Html<String>, StatusCode> {
    render(ProjectsPage { systems: SYSTEMS })
}

async fn project(Path(slug): Path<String>) -> Result<Html<String>, StatusCode> {
    let system = content::system(&slug).ok_or(StatusCode::NOT_FOUND)?;
    render(ProjectPage { system })
}

fn render(page: impl Template) -> Result<Html<String>, StatusCode> {
    page.render()
        .map(Html)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

#[event(fetch)]
async fn fetch(
    req: HttpRequest,
    _env: Env,
    _ctx: Context,
) -> worker::Result<axum::http::Response<axum::body::Body>> {
    Ok(router().call(req).await?)
}

#[cfg(test)]
mod tests {
    use super::router;
    use axum::{body::Body, http::{Request, StatusCode}};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn get(path: &str) -> (StatusCode, String) {
        let res = router()
            .oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8(bytes.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn healthz_returns_ok() {
        assert_eq!(get("/healthz").await, (StatusCode::OK, "ok".into()));
    }

    #[tokio::test]
    async fn index_is_html() {
        let (status, body) = get("/").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("Rusmir Skopljak"));
    }

    #[tokio::test]
    async fn unknown_path_is_404() {
        assert_eq!(get("/nope").await.0, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn projects_lists_five_links() {
        let (status, body) = get("/projects").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body.matches("<a href=\"/projects/").count(), 5);
    }

    #[tokio::test]
    async fn each_project_renders_its_title() {
        for s in crate::content::SYSTEMS {
            let (status, body) = get(&format!("/projects/{}", s.slug)).await;
            assert_eq!(status, StatusCode::OK, "{}", s.slug);
            assert!(
                body.contains(&format!("<h1>{}</h1>", escaped(s.title))),
                "{}",
                s.slug
            );
            assert_eq!(
                body.matches("<span>ADR-").count(),
                s.decisions.len(),
                "{}",
                s.slug
            );
        }
    }

    #[tokio::test]
    async fn unknown_project_is_404() {
        assert_eq!(get("/projects/nope").await.0, StatusCode::NOT_FOUND);
    }

    /// Askama escapes `&` in text as `&#38;`.
    fn escaped(s: &str) -> String {
        s.replace('&', "&#38;")
    }
}
