use super::{PathValue, get, ordering};
use axum::{
    Router,
    extract::{Request, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use std::path::{Component, Path, PathBuf};
use tower_http::{services::ServeFile, set_header::SetResponseHeaderLayer};

pub(super) fn routes(root: PathBuf) -> Router {
    Router::new()
        .route("/o/{code}", get(page))
        .route("/o/{code}/order", get(page))
        .route("/assets/{*path}", get(asset))
        .with_state(root)
        .layer(SetResponseHeaderLayer::overriding(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static("default-src 'self'; frame-ancestors 'none'"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_FRAME_OPTIONS,
            HeaderValue::from_static("DENY"),
        ))
}

async fn page(
    State(root): State<PathBuf>,
    PathValue(code): PathValue,
    request: Request,
) -> Result<Response, StatusCode> {
    if !ordering::valid(&code) {
        return Err(StatusCode::NOT_FOUND);
    }
    let mut response = file(&root, "index.html", request).await?;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/html; charset=utf-8"),
    );
    Ok(response)
}

async fn asset(
    State(root): State<PathBuf>,
    PathValue(path): PathValue,
    request: Request,
) -> Result<Response, StatusCode> {
    if path.ends_with('/')
        || path.contains('\\')
        || Path::new(&path)
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err(StatusCode::NOT_FOUND);
    }
    let assets = root.join("assets");
    if !tokio::fs::symlink_metadata(&assets)
        .await
        .is_ok_and(|m| m.is_dir())
    {
        return Err(StatusCode::NOT_FOUND);
    }
    file(&assets, &path, request).await
}

async fn file(root: &Path, name: &str, mut request: Request) -> Result<Response, StatusCode> {
    use tokio::fs;
    let missing = StatusCode::NOT_FOUND;
    let root = fs::canonicalize(root).await.map_err(|_| missing)?;
    let path = fs::canonicalize(root.join(name))
        .await
        .map_err(|_| missing)?;
    if !path.starts_with(root) || !fs::metadata(&path).await.is_ok_and(|m| m.is_file()) {
        return Err(missing);
    }
    // Only a normal read or a freshness check may reach the file service.
    request.headers_mut().remove(header::RANGE);
    request.headers_mut().remove(header::IF_UNMODIFIED_SINCE);
    let response = ServeFile::new(path)
        .try_call(request)
        .await
        .map_err(|_| missing)?;
    match response.status() {
        StatusCode::OK | StatusCode::NOT_MODIFIED => Ok(response.into_response()),
        _ => Err(missing),
    }
}

// Axum's wildcard needs a nonempty tail. Route the empty directory to
// the same rejection as any other directory, with the same log pattern.
pub(super) async fn directory(mut request: Request) -> Request {
    if request.uri().path() == "/assets/" {
        *request.uri_mut() = axum::http::Uri::from_static("/assets//");
    }
    request
}
