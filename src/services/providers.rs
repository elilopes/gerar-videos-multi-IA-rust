use anyhow::{bail, Result};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderRequest {
    pub prompt: String,
    pub model: Option<String>,
    pub reference_images: Vec<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderJob {
    pub provider_job_id: String,
    pub status: String,
    pub output_url: Option<String>,
}

#[async_trait]
pub trait VideoProvider: Send + Sync {
    fn id(&self) -> &'static str;
    async fn submit(&self, request: ProviderRequest) -> Result<ProviderJob>;
    async fn status(&self, job_id: &str) -> Result<ProviderJob>;
}

/// ComfyUI adapter placeholder: deliberately fails until endpoint, workflow and
/// node mappings are configured. It never reports a fake successful generation.
pub struct ComfyUiProvider {
    pub base_url: String,
    pub workflow: serde_json::Value,
}

#[async_trait]
impl VideoProvider for ComfyUiProvider {
    fn id(&self) -> &'static str { "comfyui" }

    async fn submit(&self, _request: ProviderRequest) -> Result<ProviderJob> {
        if self.base_url.trim().is_empty() || self.workflow.is_null() {
            bail!("Configure o endereço e o workflow API do ComfyUI antes de gerar.");
        }
        bail!("Adaptador ComfyUI ainda requer implementação do mapeamento de nós e envio do workflow.");
    }

    async fn status(&self, _job_id: &str) -> Result<ProviderJob> {
        bail!("Polling do ComfyUI ainda não foi implementado neste port Rust.");
    }
}
