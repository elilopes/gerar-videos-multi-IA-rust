use anyhow::{anyhow, bail, Context, Result};
use base64::Engine;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderRequest {
    pub prompt: String,
    pub model: Option<String>,
    #[serde(default)]
    pub negative_prompt: Option<String>,
    #[serde(default)]
    pub seed: Option<u64>,
    #[serde(default)]
    pub reference_images: Vec<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    #[serde(default)]
    pub frames: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderJob {
    pub provider_job_id: String,
    pub status: String,
    pub output_url: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ProviderCategory {
    Text,
    Image,
    Video,
    Audio,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProviderDefinition {
    pub id: &'static str,
    pub name: &'static str,
    pub category: ProviderCategory,
    pub capabilities: &'static [&'static str],
    pub connection: &'static str,
}

/// Catalog migrated from src/lib/providers.ts in the React application.
/// "planned" means the original application listed the provider but did not
/// supply a working adapter; it must not be presented as connected.
pub fn provider_catalog() -> Vec<ProviderDefinition> {
    vec![
        ProviderDefinition { id: "openai", name: "OpenAI", category: ProviderCategory::Text, capabilities: &["roteiro", "resumo", "texto"], connection: "planned" },
        ProviderDefinition { id: "gemini", name: "Google Gemini", category: ProviderCategory::Text, capabilities: &["roteiro", "análise", "texto"], connection: "planned" },
        ProviderDefinition { id: "claude", name: "Anthropic Claude", category: ProviderCategory::Text, capabilities: &["roteiro", "contexto", "texto"], connection: "planned" },
        ProviderDefinition { id: "openai-image", name: "OpenAI Images", category: ProviderCategory::Image, capabilities: &["text-to-image", "referência"], connection: "planned" },
        ProviderDefinition { id: "veo", name: "Google Veo", category: ProviderCategory::Video, capabilities: &["text-to-video", "image-to-video"], connection: "planned" },
        ProviderDefinition { id: "kling", name: "Kling", category: ProviderCategory::Video, capabilities: &["text-to-video", "image-to-video"], connection: "planned" },
        ProviderDefinition { id: "runway", name: "Runway", category: ProviderCategory::Video, capabilities: &["text-to-video", "image-to-video"], connection: "planned" },
        ProviderDefinition { id: "elevenlabs", name: "ElevenLabs", category: ProviderCategory::Audio, capabilities: &["voz", "narração"], connection: "planned" },
        ProviderDefinition { id: "minimax", name: "MiniMax", category: ProviderCategory::Video, capabilities: &["text-to-video", "image-to-video", "áudio"], connection: "planned" },
        ProviderDefinition { id: "huggingface", name: "Hugging Face", category: ProviderCategory::Video, capabilities: &["modelos abertos", "downloads locais"], connection: "planned" },
        ProviderDefinition { id: "comfyui", name: "ComfyUI", category: ProviderCategory::Image, capabilities: &["workflow API", "modelos locais", "image-to-image"], connection: "adapter-ready" },
    ]
}

#[async_trait]
pub trait VideoProvider: Send + Sync {
    fn id(&self) -> &'static str;
    async fn submit(&self, request: ProviderRequest) -> Result<ProviderJob>;
    async fn status(&self, job_id: &str) -> Result<ProviderJob>;
}

/// Node mapping for a ComfyUI API-format workflow. Each mapping identifies
/// a node ID and input key; unmapped inputs are left untouched.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComfyUiNodeMappings {
    pub model: Option<NodeInput>,
    pub prompt: Option<NodeInput>,
    pub negative_prompt: Option<NodeInput>,
    pub seed: Option<NodeInput>,
    pub width: Option<NodeInput>,
    pub height: Option<NodeInput>,
    pub frames: Option<NodeInput>,
    pub image: Option<NodeInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeInput {
    pub node_id: String,
    pub input: String,
}

#[derive(Clone)]
pub struct ComfyUiProvider {
    pub base_url: String,
    pub workflow: Value,
    pub mappings: ComfyUiNodeMappings,
    client: reqwest::Client,
}

impl ComfyUiProvider {
    pub fn new(base_url: impl Into<String>, workflow: Value, mappings: ComfyUiNodeMappings) -> Self {
        Self { base_url: base_url.into().trim_end_matches('/').to_owned(), workflow, mappings, client: reqwest::Client::new() }
    }

    fn workflow_for(&self, request: &ProviderRequest, uploaded_image: Option<&str>) -> Result<Value> {
        if !self.workflow.is_object() {
            bail!("O workflow do ComfyUI deve ser um objeto no formato API.");
        }
        let mut workflow = self.workflow.clone();
        set_node_input(&mut workflow, self.mappings.prompt.as_ref(), json!(request.prompt))?;
        if let Some(model) = request.model.as_ref() {
            set_node_input(&mut workflow, self.mappings.model.as_ref(), json!(model))?;
        }
        if let Some(negative_prompt) = request.negative_prompt.as_ref() {
            set_node_input(&mut workflow, self.mappings.negative_prompt.as_ref(), json!(negative_prompt))?;
        }
        if let Some(seed) = request.seed {
            set_node_input(&mut workflow, self.mappings.seed.as_ref(), json!(seed))?;
        }
        set_node_input(&mut workflow, self.mappings.width.as_ref(), json!(request.width.unwrap_or(1024)))?;
        set_node_input(&mut workflow, self.mappings.height.as_ref(), json!(request.height.unwrap_or(1024)))?;
        if let Some(frames) = request.frames {
            set_node_input(&mut workflow, self.mappings.frames.as_ref(), json!(frames))?;
        }
        if let Some(image) = uploaded_image {
            set_node_input(&mut workflow, self.mappings.image.as_ref(), json!(image))?;
        }
        Ok(workflow)
    }

    async fn upload_reference_image(&self, data_url: &str) -> Result<String> {
        if !data_url.starts_with("data:") {
            // A non-data value is treated as an existing ComfyUI input filename.
            // Arbitrary remote URLs are not silently passed to LoadImage nodes.
            if data_url.starts_with("http://") || data_url.starts_with("https://") {
                bail!("A imagem de referência precisa ser enviada como Data URL ou já existir no diretório de entrada do ComfyUI.");
            }
            return Ok(data_url.to_owned());
        }
        let (header, encoded) = data_url.split_once(",").ok_or_else(|| anyhow!("Data URL de imagem inválida."))?;
        if !header.ends_with(";base64") { bail!("A imagem de referência precisa usar codificação base64."); }
        let mime = header.strip_prefix("data:").and_then(|v| v.strip_suffix(";base64")).unwrap_or("image/png");
        if !mime.starts_with("image/") { bail!("O arquivo enviado não é uma imagem."); }
        let bytes = base64::engine::general_purpose::STANDARD.decode(encoded).context("Base64 da imagem de referência inválido")?;
        if bytes.is_empty() { bail!("A imagem de referência está vazia."); }
        if bytes.len() > 8 * 1024 * 1024 { bail!("A imagem de referência excede o limite de 8 MB."); }
        let extension = match mime { "image/jpeg" => "jpg", "image/webp" => "webp", "image/gif" => "gif", _ => "png" };
        let filename = format!("multiai-reference-{}.{}", Uuid::new_v4(), extension);
        let part = reqwest::multipart::Part::bytes(bytes).file_name(filename).mime_str(mime).context("MIME de imagem inválido")?;
        let form = reqwest::multipart::Form::new().part("image", part).text("overwrite", "true");
        let response = self.client.post(self.endpoint("/upload/image")?).multipart(form).send().await.context("Falha no upload multipart da imagem para ComfyUI")?;
        let status = response.status();
        let body: Value = response.json().await.context("ComfyUI retornou resposta inválida no upload da imagem")?;
        if !status.is_success() { bail!("ComfyUI recusou o upload (HTTP {status}): {}", body.get("error").and_then(Value::as_str).unwrap_or("erro não especificado")); }
        let name = body.get("name").and_then(Value::as_str).ok_or_else(|| anyhow!("ComfyUI não retornou o nome da imagem enviada."))?;
        let subfolder = body.get("subfolder").and_then(Value::as_str).unwrap_or("");
        Ok(if subfolder.is_empty() { name.to_owned() } else { format!("{subfolder}/{name}") })
    }

    fn endpoint(&self, path: &str) -> Result<String> {
        if self.base_url.is_empty() {
            bail!("Configure o endereço do servidor ComfyUI.");
        }
        Ok(format!("{}{path}", self.base_url))
    }
}

fn set_node_input(workflow: &mut Value, mapping: Option<&NodeInput>, value: Value) -> Result<()> {
    let Some(mapping) = mapping else { return Ok(()); };
    let node = workflow.get_mut(&mapping.node_id)
        .ok_or_else(|| anyhow!("Nó ComfyUI '{}' não existe no workflow.", mapping.node_id))?;
    let inputs = node.get_mut("inputs")
        .and_then(Value::as_object_mut)
        .ok_or_else(|| anyhow!("Nó ComfyUI '{}' não possui objeto inputs.", mapping.node_id))?;
    inputs.insert(mapping.input.clone(), value);
    Ok(())
}

#[async_trait]
impl VideoProvider for ComfyUiProvider {
    fn id(&self) -> &'static str { "comfyui" }

    async fn submit(&self, request: ProviderRequest) -> Result<ProviderJob> {
        let uploaded_image = if let Some(reference) = request.reference_images.first() { Some(self.upload_reference_image(reference).await?) } else { None };
        let workflow = self.workflow_for(&request, uploaded_image.as_deref())?;
        let client_id = Uuid::new_v4().to_string();
        let url = self.endpoint("/prompt")?;
        let response = self.client.post(url)
            .json(&json!({ "prompt": workflow, "client_id": client_id }))
            .send().await.context("Falha de conexão com ComfyUI ao enviar workflow")?;
        let status = response.status();
        let body: Value = response.json().await.context("ComfyUI retornou uma resposta inválida ao enfileirar workflow")?;
        if !status.is_success() {
            bail!("ComfyUI recusou o workflow (HTTP {status}): {}", body.get("error").and_then(Value::as_str).unwrap_or("erro não especificado"));
        }
        let prompt_id = body.get("prompt_id").and_then(Value::as_str)
            .ok_or_else(|| anyhow!("ComfyUI não retornou prompt_id; workflow não foi confirmado como enfileirado."))?;
        Ok(ProviderJob { provider_job_id: prompt_id.to_owned(), status: "queued".into(), output_url: None })
    }

    async fn status(&self, job_id: &str) -> Result<ProviderJob> {
        if job_id.trim().is_empty() { bail!("Identificador do job ComfyUI vazio."); }
        let url = self.endpoint(&format!("/history/{}", urlencoding::encode(job_id)))?;
        let response = self.client.get(url).send().await.context("Falha ao consultar histórico do ComfyUI")?;
        let http_status = response.status();
        if !http_status.is_success() { bail!("ComfyUI retornou HTTP {http_status} ao consultar o job."); }
        let history: Value = response.json().await.context("Resposta inválida do histórico ComfyUI")?;
        let Some(entry) = history.get(job_id) else {
            return Ok(ProviderJob { provider_job_id: job_id.to_owned(), status: "running".into(), output_url: None });
        };
        let completed = entry.pointer("/status/completed").and_then(Value::as_bool).unwrap_or(false);
        let failed = entry.pointer("/status/status_str").and_then(Value::as_str)
            .map(|s| s.eq_ignore_ascii_case("error")).unwrap_or(false);
        if failed {
            return Ok(ProviderJob { provider_job_id: job_id.to_owned(), status: "failed".into(), output_url: None });
        }
        let output = first_output_url(entry);
        let status = if completed || output.is_some() { "completed" } else { "running" };
        Ok(ProviderJob { provider_job_id: job_id.to_owned(), status: status.into(), output_url: output.map(|path| format!("{}{path}", self.base_url)) })
    }
}

fn first_output_url(entry: &Value) -> Option<String> {
    let outputs = entry.get("outputs")?.as_object()?;
    for node_output in outputs.values() {
        for kind in ["videos", "gifs", "images"] {
            if let Some(items) = node_output.get(kind).and_then(Value::as_array) {
                if let Some(item) = items.first() {
                    let filename = item.get("filename")?.as_str()?;
                    let subfolder = item.get("subfolder").and_then(Value::as_str).unwrap_or("");
                    let media_type = item.get("type").and_then(Value::as_str).unwrap_or("output");
                    let query = [("filename", filename), ("subfolder", subfolder), ("type", media_type)];
                    let encoded = query.iter().map(|(k,v)| format!("{k}={}", urlencoding::encode(v))).collect::<Vec<_>>().join("&");
                    return Some(format!("/view?{encoded}"));
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_catalog_keeps_unimplemented_services_marked_planned() {
        let catalog = provider_catalog();
        assert!(catalog.iter().any(|p| p.id == "comfyui" && p.connection == "adapter-ready"));
        assert!(catalog.iter().filter(|p| p.id != "comfyui").all(|p| p.connection == "planned"));
    }

    #[test]
    fn mapped_prompt_and_dimensions_are_injected_without_changing_other_inputs() {
        let workflow = json!({"1":{"inputs":{"text":"old","width":512,"keep":true}}});
        let provider = ComfyUiProvider::new("http://localhost:8188", workflow, ComfyUiNodeMappings {
            prompt: Some(NodeInput { node_id:"1".into(), input:"text".into() }),
            width: Some(NodeInput { node_id:"1".into(), input:"width".into() }),
            ..Default::default()
        });
        let result = provider.workflow_for(&ProviderRequest {
            prompt:"new prompt".into(), model:None, negative_prompt:None, seed:None, reference_images:vec![], width:Some(1280), height:Some(720), frames:None
        }, None).unwrap();
        assert_eq!(result.pointer("/1/inputs/text").and_then(Value::as_str), Some("new prompt"));
        assert_eq!(result.pointer("/1/inputs/width").and_then(Value::as_u64), Some(1280));
        assert_eq!(result.pointer("/1/inputs/keep").and_then(Value::as_bool), Some(true));
    }
}
