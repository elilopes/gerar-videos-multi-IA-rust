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
use crate::services::providers::{ComfyUiNodeMappings, ComfyUiProvider, NodeInput, ProviderRequest, VideoProvider};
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


#[derive(Deserialize)]
struct ComfySubmitInput {
    base_url: String,
    workflow: Value,
    prompt: String,
    image: Option<String>,
    prompt_node: String,
    prompt_input: String,
    image_node: String,
    image_input: String,
    width_node: String,
    width_input: String,
    height_node: String,
    height_input: String,
}

fn node_mapping(node: String, input: String) -> Option<NodeInput> {
    if node.trim().is_empty() { None } else { Some(NodeInput { node_id: node, input }) }
}

async fn submit_comfy(
    State(state): State<ApiState>, headers: HeaderMap, Json(input): Json<ComfySubmitInput>,
) -> Result<Json<Value>, StatusCode> {
    if !authorized(&headers, &state.session) { return Err(StatusCode::UNAUTHORIZED); }
    let provider = ComfyUiProvider::new(input.base_url, input.workflow, ComfyUiNodeMappings {
        prompt: node_mapping(input.prompt_node, input.prompt_input),
        image: node_mapping(input.image_node, input.image_input),
        width: node_mapping(input.width_node, input.width_input),
        height: node_mapping(input.height_node, input.height_input),
        ..Default::default()
    });
    let request = ProviderRequest {
        prompt: input.prompt,
        model: None,
        negative_prompt: None,
        seed: None,
        reference_images: input.image.filter(|v|!v.is_empty()).into_iter().collect(),
        width: Some(1024),
        height: Some(1024),
    };
    let job = provider.submit(request).await.map_err(|_| StatusCode::BAD_GATEWAY)?;
    Ok(Json(serde_json::json!({"job_id":job.provider_job_id,"status":job.status})))
}

#[derive(Deserialize)]
struct ComfyStatusQuery { base_url: String }

async fn comfy_status(
    State(state): State<ApiState>, headers: HeaderMap, Path(job_id): Path<String>, Query(query): Query<ComfyStatusQuery>,
) -> Result<Json<Value>, StatusCode> {
    if !authorized(&headers, &state.session) { return Err(StatusCode::UNAUTHORIZED); }
    let provider = ComfyUiProvider::new(query.base_url, serde_json::json!({}), ComfyUiNodeMappings::default());
    let job = provider.status(&job_id).await.map_err(|_| StatusCode::BAD_GATEWAY)?;
    Ok(Json(serde_json::json!({"job_id":job.provider_job_id,"status":job.status,"output_url":job.output_url})))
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
        .route("/api/comfy/submit", post(submit_comfy))
        .route("/api/comfy/status/:job_id", get(comfy_status))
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
