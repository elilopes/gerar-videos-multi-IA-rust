//! Authenticated same-origin HTTP API used by the Web workspace adapter.
//! Put this service behind HTTPS and set MULTIAI_API_SESSION to a high-entropy
//! secret. The browser sends it as an HttpOnly, Secure, SameSite cookie.
use crate::storage::{repository::WorkspaceRepository, sqlite};
use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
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
    login_password: Arc<String>,
    secure_cookie: bool,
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

#[derive(Deserialize)]
struct LoginInput { password: String }

async fn login(
    State(state): State<ApiState>, Json(input): Json<LoginInput>,
) -> Result<impl IntoResponse, StatusCode> {
    if !constant_time_eq(input.password.as_bytes(), state.login_password.as_bytes()) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let secure = if state.secure_cookie { "; Secure" } else { "" };
    let cookie = format!("multiai_session={}; Path=/; HttpOnly; SameSite=Strict{secure}", state.session);
    let mut response = StatusCode::NO_CONTENT.into_response();
    response.headers_mut().insert(header::SET_COOKIE, HeaderValue::from_str(&cookie).map_err(|_|StatusCode::INTERNAL_SERVER_ERROR)?);
    Ok(response)
}

async fn logout() -> impl IntoResponse {
    let mut response = StatusCode::NO_CONTENT.into_response();
    response.headers_mut().insert(header::SET_COOKIE, HeaderValue::from_static("multiai_session=; Path=/; HttpOnly; SameSite=Strict; Max-Age=0; Secure"));
    response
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
struct ProviderSecretInput { secret: String }

fn provider_secret_entry(provider_id: &str) -> anyhow::Result<keyring::Entry> {
    super::workspace::validate_provider_id(provider_id)?;
    Ok(keyring::Entry::new("multi-ai-film-studio", &format!("provider:{provider_id}"))?)
}

async fn save_provider_secret(
    State(state): State<ApiState>, headers: HeaderMap, Path(provider_id): Path<String>, Json(input): Json<ProviderSecretInput>,
) -> Result<StatusCode, StatusCode> {
    if !authorized(&headers, &state.session) { return Err(StatusCode::UNAUTHORIZED); }
    if input.secret.trim().is_empty() || input.secret.len() > 8192 { return Err(StatusCode::BAD_REQUEST); }
    let entry = provider_secret_entry(&provider_id).map_err(|_|StatusCode::BAD_REQUEST)?;
    entry.set_password(&input.secret).map_err(|_|StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn provider_secret_status(
    State(state): State<ApiState>, headers: HeaderMap, Path(provider_id): Path<String>,
) -> Result<Json<Value>, StatusCode> {
    if !authorized(&headers, &state.session) { return Err(StatusCode::UNAUTHORIZED); }
    let entry = provider_secret_entry(&provider_id).map_err(|_|StatusCode::BAD_REQUEST)?;
    let configured = match entry.get_password() {
        Ok(_) => true,
        Err(keyring::Error::NoEntry) => false,
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR),
    };
    Ok(Json(serde_json::json!({"configured":configured})))
}

async fn delete_provider_secret(
    State(state): State<ApiState>, headers: HeaderMap, Path(provider_id): Path<String>,
) -> Result<StatusCode, StatusCode> {
    if !authorized(&headers, &state.session) { return Err(StatusCode::UNAUTHORIZED); }
    let entry = provider_secret_entry(&provider_id).map_err(|_|StatusCode::BAD_REQUEST)?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(StatusCode::NO_CONTENT),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

#[derive(Deserialize)]
struct ComfySubmitInput {
    base_url: String,
    workflow: Value,
    prompt: String,
    negative_prompt: Option<String>,
    seed: Option<u64>,
    width: Option<u32>,
    height: Option<u32>,
    frames: Option<u32>,
    image: Option<String>,
    prompt_node: String,
    prompt_input: String,
    negative_node: String,
    negative_input: String,
    seed_node: String,
    seed_input: String,
    frames_node: String,
    frames_input: String,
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
        negative_prompt: node_mapping(input.negative_node, input.negative_input),
        seed: node_mapping(input.seed_node, input.seed_input),
        frames: node_mapping(input.frames_node, input.frames_input),
        image: node_mapping(input.image_node, input.image_input),
        width: node_mapping(input.width_node, input.width_input),
        height: node_mapping(input.height_node, input.height_input),
        ..Default::default()
    });
    let request = ProviderRequest {
        prompt: input.prompt,
        model: None,
        negative_prompt: input.negative_prompt,
        seed: input.seed,
        reference_images: input.image.filter(|v|!v.is_empty()).into_iter().collect(),
        width: input.width.or(Some(1024)),
        height: input.height.or(Some(1024)),
        frames: input.frames,
    };
    let job = provider.submit(request).await.map_err(|_| StatusCode::BAD_GATEWAY)?;
    Ok(Json(serde_json::json!({"job_id":job.provider_job_id,"status":job.status})))
}

#[derive(Deserialize)]
struct ComfyDiagnosticsQuery { base_url: String }

async fn comfy_diagnostics(
    State(state): State<ApiState>, headers: HeaderMap, Query(query): Query<ComfyDiagnosticsQuery>,
) -> Result<Json<Value>, StatusCode> {
    if !authorized(&headers, &state.session) { return Err(StatusCode::UNAUTHORIZED); }
    let base = query.base_url.trim_end_matches('/');
    if !(base.starts_with("http://") || base.starts_with("https://")) { return Err(StatusCode::BAD_REQUEST); }
    let client = reqwest::Client::new();
    let fetch = |path: &'static str| {
        let client = client.clone();
        let url = format!("{base}{path}");
        async move {
            let response = client.get(url).send().await?;
            let status = response.status();
            if !status.is_success() { anyhow::bail!("ComfyUI respondeu HTTP {status}"); }
            Ok::<Value, anyhow::Error>(response.json().await?)
        }
    };
    let (system, nodes, queue) = tokio::try_join!(fetch("/system_stats"), fetch("/object_info"), fetch("/queue"))
        .map_err(|_|StatusCode::BAD_GATEWAY)?;
    let device_name = system.pointer("/devices/0/name").and_then(Value::as_str)
        .or_else(||system.pointer("/system/device_name").and_then(Value::as_str)).unwrap_or("Não informado");
    let vram_total = system.pointer("/devices/0/vram_total").and_then(Value::as_u64).unwrap_or(0);
    let node_count = nodes.as_object().map(|v|v.len()).unwrap_or(0);
    let queue_running = queue.get("queue_running").and_then(Value::as_array).map(|v|v.len()).unwrap_or(0);
    let queue_pending = queue.get("queue_pending").and_then(Value::as_array).map(|v|v.len()).unwrap_or(0);
    Ok(Json(serde_json::json!({
        "connected":true,"device_name":device_name,"vram_total":vram_total,
        "node_count":node_count,"queue_running":queue_running,"queue_pending":queue_pending
    })))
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
    let login_password = std::env::var("MULTIAI_LOGIN_PASSWORD")
        .map_err(|_| anyhow::anyhow!("MULTIAI_LOGIN_PASSWORD precisa estar configurado"))?;
    if login_password.len() < 12 {
        anyhow::bail!("MULTIAI_LOGIN_PASSWORD deve conter ao menos 12 caracteres");
    }
    let secure_cookie = std::env::var("MULTIAI_COOKIE_SECURE").map(|v|v!="false").unwrap_or(true);
    let pool = sqlite::connect(database_url).await?;
    let state = ApiState {
        repository: WorkspaceRepository::new(pool),
        session: Arc::new(session),
        login_password: Arc::new(login_password),
        secure_cookie,
    };
    let app = Router::new()
        .route("/api/session", post(login).delete(logout))
        .route("/api/provider-secrets/:provider_id", post(save_provider_secret).get(provider_secret_status).delete(delete_provider_secret))
        .route("/api/workspace/:entity", get(list_records).post(save_record))
        .route("/api/workspace/:entity/:id", get(get_record).delete(delete_record))
        .route("/api/comfy/submit", post(submit_comfy))
        .route("/api/comfy/diagnostics", get(comfy_diagnostics))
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
