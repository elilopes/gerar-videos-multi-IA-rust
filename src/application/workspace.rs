use anyhow::{bail, Result};
use async_trait::async_trait;
use serde_json::Value;
use std::sync::Arc;

/// Persistence boundary shared by native and browser builds.
/// Implementations must preserve the same entity validation and JSON contract.
#[async_trait(?Send)]
pub trait WorkspaceStore {
    async fn authenticate(&self, _password: &str) -> Result<()> { Ok(()) }
    async fn set_secret(&self, _provider_id: &str, _secret: &str) -> Result<()> {
        bail!("Cofre de credenciais não disponível neste adaptador")
    }
    async fn has_secret(&self, _provider_id: &str) -> Result<bool> { Ok(false) }
    async fn delete_secret(&self, _provider_id: &str) -> Result<()> {
        bail!("Cofre de credenciais não disponível neste adaptador")
    }
    async fn save(&self, entity: &str, value: &Value) -> Result<()>;
    async fn list(&self, entity: &str, project_id: Option<&str>) -> Result<Vec<Value>>;
    async fn get(&self, entity: &str, id: &str) -> Result<Option<Value>>;
    async fn delete(&self, entity: &str, id: &str) -> Result<()>;
}

#[derive(Clone)]
pub struct WorkspaceService {
    store: Arc<dyn WorkspaceStore>,
}

impl WorkspaceService {
    pub fn new(store: Arc<dyn WorkspaceStore>) -> Self { Self { store } }

    pub async fn authenticate(&self, password: &str) -> Result<()> {
        self.store.authenticate(password).await
    }

    pub async fn set_secret(&self, provider_id: &str, secret: &str) -> Result<()> {
        validate_provider_id(provider_id)?;
        if secret.trim().is_empty() { bail!("A chave do provedor não pode ficar vazia"); }
        self.store.set_secret(provider_id, secret).await
    }

    pub async fn has_secret(&self, provider_id: &str) -> Result<bool> {
        validate_provider_id(provider_id)?;
        self.store.has_secret(provider_id).await
    }

    pub async fn delete_secret(&self, provider_id: &str) -> Result<()> {
        validate_provider_id(provider_id)?;
        self.store.delete_secret(provider_id).await
    }

    pub async fn save(&self, entity: &str, value: &Value) -> Result<()> {
        validate_entity(entity)?;
        validate_record(value)?;
        self.store.save(entity, value).await
    }

    pub async fn list(&self, entity: &str, project_id: Option<&str>) -> Result<Vec<Value>> {
        validate_entity(entity)?;
        self.store.list(entity, project_id).await
    }

    pub async fn get(&self, entity: &str, id: &str) -> Result<Option<Value>> {
        validate_entity(entity)?;
        if id.trim().is_empty() { bail!("O id do registro não pode ficar vazio"); }
        self.store.get(entity, id).await
    }

    pub async fn delete(&self, entity: &str, id: &str) -> Result<()> {
        validate_entity(entity)?;
        if id.trim().is_empty() { bail!("O id do registro não pode ficar vazio"); }
        self.store.delete(entity, id).await
    }
}

pub fn validate_provider_id(provider_id: &str) -> Result<()> {
    match provider_id {
        "comfyui" | "openai" | "openai-image" | "gemini" | "claude" | "veo" |
        "kling" | "runway" | "elevenlabs" | "minimax" | "huggingface" => Ok(()),
        _ => bail!("Provedor não permitido: {provider_id}"),
    }
}

pub fn validate_entity(entity: &str) -> Result<()> {
    match entity {
        "project" | "scene" | "character" | "conversation" | "message" | "video" |
        "production_settings" | "provider_config" | "comfy_settings" | "comfy_run" |
        "media_asset" | "app_setting" => Ok(()),
        _ => bail!("Tipo de registro não permitido: {entity}"),
    }
}

fn validate_record(value: &Value) -> Result<()> {
    let object = value.as_object().ok_or_else(|| anyhow::anyhow!("O registro deve ser um objeto JSON"))?;
    let id = object.get("id").and_then(Value::as_str).unwrap_or_default();
    if id.trim().is_empty() { bail!("O registro precisa de um id não vazio"); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn entity_allowlist_is_shared() {
        assert!(validate_entity("project").is_ok());
        assert!(validate_entity("message").is_ok());
        assert!(validate_entity("arbitrary_table").is_err());
    }

    #[test]
    fn provider_credentials_are_limited_to_known_providers() {
        assert!(validate_provider_id("openai").is_ok());
        assert!(validate_provider_id("comfyui").is_ok());
        assert!(validate_provider_id("unknown-provider").is_err());
        assert!(validate_provider_id("../workspace").is_err());
    }

    #[test]
    fn record_requires_stable_id() {
        assert!(validate_record(&json!({"id":"p1","title":"Projeto"})).is_ok());
        assert!(validate_record(&json!({"title":"sem id"})).is_err());
        assert!(validate_record(&json!(["not","an","object"])).is_err());
    }
}
