//! Platform-specific adapters for the shared workspace service.
use super::workspace::WorkspaceStore;
use anyhow::{Context, Result};
use async_trait::async_trait;
use serde_json::Value;

#[cfg(not(target_arch = "wasm32"))]
pub struct SqliteWorkspaceStore {
    repository: crate::storage::repository::WorkspaceRepository,
}

#[cfg(not(target_arch = "wasm32"))]
impl SqliteWorkspaceStore {
    pub async fn connect(database_url: &str) -> Result<Self> {
        let pool = crate::storage::sqlite::connect(database_url).await
            .context("Não foi possível abrir o banco local do estúdio")?;
        Ok(Self { repository: crate::storage::repository::WorkspaceRepository::new(pool) })
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[async_trait(?Send)]
impl WorkspaceStore for SqliteWorkspaceStore {
    async fn authenticate(&self, _password: &str) -> Result<()> { Ok(()) }
    async fn save(&self, entity: &str, value: &Value) -> Result<()> { self.repository.save(entity, value).await }
    async fn list(&self, entity: &str, project_id: Option<&str>) -> Result<Vec<Value>> { self.repository.list(entity, project_id).await }
    async fn get(&self, entity: &str, id: &str) -> Result<Option<Value>> { self.repository.get(entity, id).await }
    async fn delete(&self, entity: &str, id: &str) -> Result<()> { self.repository.delete(entity, id).await.map(|_| ()) }
}

/// Browser adapter. Requests same-origin API routes; browser session cookies are
/// used by the host browser, so API secrets are never compiled into WebAssembly.
#[cfg(target_arch = "wasm32")]
pub struct HttpWorkspaceStore {
    client: reqwest::Client,
    base_url: String,
}

#[cfg(target_arch = "wasm32")]
impl HttpWorkspaceStore {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self { client: reqwest::Client::new(), base_url: base_url.into().trim_end_matches('/').to_string() }
    }

    fn origin(&self) -> Result<String> {
        if !self.base_url.is_empty() { return Ok(self.base_url.clone()); }
        web_sys::window().ok_or_else(||anyhow::anyhow!("Janela do navegador indisponível"))?
            .location().origin().map_err(|_|anyhow::anyhow!("Origem da aplicação Web indisponível"))
    }

    fn endpoint(&self, entity: &str) -> Result<String> {
        Ok(format!("{}/api/workspace/{}", self.origin()?, urlencoding::encode(entity)))
    }
}

#[cfg(target_arch = "wasm32")]
#[async_trait(?Send)]
impl WorkspaceStore for HttpWorkspaceStore {
    async fn authenticate(&self, password: &str) -> Result<()> {
        self.client.post(format!("{}/api/session", self.origin()?)).json(&serde_json::json!({"password":password}))
            .send().await?.error_for_status().context("Falha na autenticação da API Web")?;
        Ok(())
    }

    async fn save(&self, entity: &str, value: &Value) -> Result<()> {
        self.client.post(self.endpoint(entity)?).json(value).send().await?
            .error_for_status().context("API recusou o salvamento do registro")?;
        Ok(())
    }

    async fn list(&self, entity: &str, project_id: Option<&str>) -> Result<Vec<Value>> {
        let mut request = self.client.get(self.endpoint(entity)?);
        if let Some(project_id) = project_id { request = request.query(&[("project_id", project_id)]); }
        Ok(request.send().await?.error_for_status()?.json().await?)
    }

    async fn get(&self, entity: &str, id: &str) -> Result<Option<Value>> {
        let response = self.client.get(format!("{}/{}", self.endpoint(entity)?, urlencoding::encode(id))).send().await?;
        if response.status() == reqwest::StatusCode::NOT_FOUND { return Ok(None); }
        Ok(Some(response.error_for_status()?.json().await?))
    }

    async fn delete(&self, entity: &str, id: &str) -> Result<()> {
        self.client.delete(format!("{}/{}", self.endpoint(entity)?, urlencoding::encode(id))).send().await?
            .error_for_status().context("API recusou a exclusão do registro")?;
        Ok(())
    }
}
