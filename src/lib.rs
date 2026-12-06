//! rusmirskopljak.com — Axum on Cloudflare Workers.

use axum::{Router, response::Html, routing::get};
use tower_service::Service;
use worker::{Context, Env, HttpRequest, event};

pub fn router() -> Router {
    Router::new()
        .route("/", get(index))
        .route("/healthz", get(healthz))
}

async fn index() -> Html<&'static str> {
    Html(include_str!("../templates/index.html"))
}

async fn healthz() -> &'static str {
    "ok"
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
}
