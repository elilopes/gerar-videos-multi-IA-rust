//! Authenticated same-origin HTTP API used by the Web workspace adapter.
//! Put this service behind HTTPS and set MULTIAI_API_SESSION to a high-entropy
//! secret. The browser sends it as an HttpOnly, Secure, SameSite cookie.
use crate::storage::{repository::WorkspaceRepository, sqlite};
use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{delete, get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::Value;
use std::{net::SocketAddr, sync::Arc};

#[derive(Clone)]
struct ApiState {
    repository: WorkspaceRepository,
    session: Arc<String>,
}

#[derive(Deserialize)]
struct ListQuery {
    project_id: Option<String>,
}

fn authorized(headers: &HeaderMap, expected: &str) -> bool {
    let Some(cookie) = headers.get(axum::http::header::COOKIE).and_then(|v| v.to_str().ok()) else {
        return false;
    };
    cookie.split(';').map(str::trim).any(|part| {
        let Some((name, value)) = part.split_once('=') else { return false; };
        name == "multiai_session" && constant_time_eq(value.as_bytes(), expected.as_bytes())
    })
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() { return false; }
    a.iter().zip(b).fold(0u8, |diff, (x, y)| diff | (x ^ y)) == 0
}

async fn list_records(
    State(state): State<ApiState>, headers: HeaderMap, Path(entity): Path<String>, Query(query): Query<ListQuery>,
) -> Result<Json<Vec<Value>>, StatusCode> {
    if !authorized(&headers, &state.session) { return Err(StatusCode::UNAUTHORIZED); }
    let rows = state.repository.list(&entity, query.project_id.as_deref()).await.map_err(|_| StatusCode::BAD_REQUEST)?;
    Ok(Json(rows))
}

async fn get_record(
    State(state): State<ApiState>, headers: HeaderMap, Path((entity, id)): Path<(String, String)>,
) -> Result<Json<Value>, StatusCode> {
    if !authorized(&headers, &state.session) { return Err(StatusCode::UNAUTHORIZED); }
    state.repository.get(&entity, &id).await.map_err(|_| StatusCode::BAD_REQUEST)?
        .map(Json).ok_or(StatusCode::NOT_FOUND)
}

async fn save_record(
    State(state): State<ApiState>, headers: HeaderMap, Path(entity): Path<String>, Json(value): Json<Value>,
) -> Result<StatusCode, StatusCode> {
    if !authorized(&headers, &state.session) { return Err(StatusCode::UNAUTHORIZED); }
    state.repository.save(&entity, &value).await.map_err(|_| StatusCode::BAD_REQUEST)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn delete_record(
    State(state): State<ApiState>, headers: HeaderMap, Path((entity, id)): Path<(String, String)>,
) -> Result<StatusCode, StatusCode> {
    if !authorized(&headers, &state.session) { return Err(StatusCode::UNAUTHORIZED); }
    state.repository.delete(&entity, &id).await.map_err(|_| StatusCode::BAD_REQUEST)?;
    Ok(StatusCode::NO_CONTENT)
}

/// Starts the Web persistence API. Configure the reverse proxy to issue the
/// HttpOnly cookie `multiai_session` with the same secret and enforce HTTPS.
pub async fn serve(database_url: &str, address: SocketAddr) -> anyhow::Result<()> {
    let session = std::env::var("MULTIAI_API_SESSION")
        .map_err(|_| anyhow::anyhow!("MULTIAI_API_SESSION precisa estar configurado"))?;
    if session.len() < 32 {
        anyhow::bail!("MULTIAI_API_SESSION deve conter ao menos 32 caracteres");
    }
    let pool = sqlite::connect(database_url).await?;
    let state = ApiState { repository: WorkspaceRepository::new(pool), session: Arc::new(session) };
    let app = Router::new()
        .route("/api/workspace/:entity", get(list_records).post(save_record))
        .route("/api/workspace/:entity/:id", get(get_record).delete(delete_record))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind(address).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cookie_authentication_requires_exact_session_value() {
        let mut headers = HeaderMap::new();
        headers.insert(axum::http::header::COOKIE, "multiai_session=secret-token".parse().unwrap());
        assert!(authorized(&headers, "secret-token"));
        assert!(!authorized(&headers, "another-token"));
        assert!(!authorized(&HeaderMap::new(), "secret-token"));
    }
}
