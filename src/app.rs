use dioxus::prelude::*;
use crate::application::workspace::WorkspaceService;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

const STYLES: &str = include_str!("../assets/styles.css");

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct UiProject {
    id: String,
    title: String,
    genre: String,
    description: String,
    #[serde(default, rename = "referenceImage")]
    reference_image: String,
    #[serde(default, rename = "updatedAt")]
    updated_at: String,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct UiScene {
    id: String,
    #[serde(rename = "projectId")]
    project_id: String,
    title: String,
    synopsis: String,
    status: String,
    #[serde(default, rename = "characterIds")]
    character_ids: Vec<String>,
    #[serde(default, rename = "createdAt")]
    created_at: String,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct UiCharacter {
    id: String,
    #[serde(rename = "projectId")]
    project_id: String,
    name: String,
    description: String,
    #[serde(default, rename = "visualIdentity")]
    visual_identity: String,
    #[serde(default, rename = "referenceImage")]
    reference_image: String,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct UiConversation {
    id: String,
    #[serde(rename = "projectId")]
    project_id: String,
    title: String,
    #[serde(default, rename = "createdAt")]
    created_at: String,
    #[serde(default, rename = "updatedAt")]
    updated_at: String,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct UiVideo {
    id: String,
    #[serde(rename = "projectId")]
    project_id: String,
    title: String,
    status: String,
    resolution: String,
    quality: String,
    #[serde(default, rename = "sceneId")]
    scene_id: String,
    #[serde(default, rename = "durationSeconds")]
    duration_seconds: u64,
    #[serde(default, rename = "variantsCount")]
    variants_count: u64,
    #[serde(default, rename = "audioMode")]
    audio_mode: String,
    #[serde(default, rename = "sourceImage")]
    source_image: String,
    #[serde(default, rename = "characterIds")]
    character_ids: Vec<String>,
    #[serde(default)]
    provider: String,
    #[serde(default)]
    url: String,
    #[serde(default, rename = "createdAt")]
    created_at: String,
}
#[component]
pub fn App() -> Element {
    let mut page = use_signal(|| "overview".to_string());
    let mut section = use_signal(|| "overview".to_string());
    let mut projects = use_signal(Vec::<UiProject>::new);
    let mut scenes = use_signal(Vec::<UiScene>::new);
    let mut characters = use_signal(Vec::<UiCharacter>::new);
    let mut conversations = use_signal(Vec::<UiConversation>::new);
    let mut videos = use_signal(Vec::<UiVideo>::new);
    let mut messages = use_signal(Vec::<serde_json::Value>::new);
    let mut media_assets = use_signal(Vec::<serde_json::Value>::new);
    let mut production_settings = use_signal(Vec::<serde_json::Value>::new);
    let mut comfy_runs = use_signal(Vec::<serde_json::Value>::new);
    let mut provider_configs = use_signal(Vec::<serde_json::Value>::new);
    let mut provider_modal = use_signal(String::new);
    let mut provider_endpoint = use_signal(String::new);
    let mut provider_model = use_signal(String::new);
    let mut provider_api_key = use_signal(String::new);
    let mut provider_secret_configured = use_signal(|| false);
    let mut active_project = use_signal(String::new);
    let mut active_conversation = use_signal(String::new);
    let mut view_character_id = use_signal(String::new);
    let mut notice = use_signal(String::new);
    let mut modal = use_signal(String::new);
    let mut project_title = use_signal(String::new);
    let mut project_description = use_signal(String::new);
    let mut project_genre = use_signal(|| "Drama".to_string());
    let mut item_title = use_signal(String::new);
    let mut item_description = use_signal(String::new);
    let mut item_reference_image = use_signal(String::new);
    let mut selected_character_ids = use_signal(Vec::<String>::new);
    let mut video_scene_id = use_signal(String::new);
    let mut video_duration = use_signal(|| "5".to_string());
    let mut video_variants = use_signal(|| "1".to_string());
    let mut video_audio = use_signal(|| "with-audio".to_string());
    let mut video_source_image = use_signal(String::new);
    let mut video_character_ids = use_signal(Vec::<String>::new);
    let mut comfy_url = use_signal(|| "http://127.0.0.1:8188".to_string());
    let mut comfy_project_id = use_signal(String::new);
    let mut comfy_scene_id = use_signal(String::new);
    let mut comfy_workflow = use_signal(String::new);
    let mut comfy_prompt_node = use_signal(String::new);
    let mut comfy_prompt_input = use_signal(|| "text".to_string());
    let mut comfy_negative_node = use_signal(String::new);
    let mut comfy_negative_input = use_signal(|| "text".to_string());
    let mut comfy_seed_node = use_signal(String::new);
    let mut comfy_seed_input = use_signal(|| "seed".to_string());
    let mut comfy_frames_node = use_signal(String::new);
    let mut comfy_frames_input = use_signal(|| "length".to_string());
    let mut comfy_negative_prompt = use_signal(String::new);
    let mut comfy_seed = use_signal(|| "-1".to_string());
    let mut comfy_width = use_signal(|| "1024".to_string());
    let mut comfy_height = use_signal(|| "1024".to_string());
    let mut comfy_frames = use_signal(|| "81".to_string());
    let mut comfy_image_node = use_signal(String::new);
    let mut comfy_image_input = use_signal(|| "image".to_string());
    let mut comfy_image_data = use_signal(String::new);
    let mut comfy_width_node = use_signal(String::new);
    let mut comfy_width_input = use_signal(|| "width".to_string());
    let mut comfy_height_node = use_signal(String::new);
    let mut comfy_height_input = use_signal(|| "height".to_string());
    let mut comfy_result = use_signal(String::new);
    let mut comfy_diagnostics = use_signal(|| None::<serde_json::Value>);
    let mut comfy_busy = use_signal(|| false);
    let mut prompt = use_signal(String::new);
    let mut draft_message = use_signal(String::new);
    let mut resolution = use_signal(|| "1080p".to_string());
    let mut quality = use_signal(|| "high".to_string());
    let mut search = use_signal(String::new);
    let mut workspace = use_signal(|| None::<WorkspaceService>);
    let mut persistence_status = use_signal(|| "Conectando ao armazenamento…".to_string());
    let mut auth_required = use_signal(|| false);
    let mut login_password = use_signal(String::new);
    let _workspace_init = use_future(move || async move {
        #[cfg(not(target_arch = "wasm32"))]
        let store_result = crate::application::adapters::SqliteWorkspaceStore::connect("sqlite://multiai-film-studio.db").await;
        #[cfg(target_arch = "wasm32")]
        let store_result: anyhow::Result<crate::application::adapters::HttpWorkspaceStore> = Ok(crate::application::adapters::HttpWorkspaceStore::new(""));
        match store_result {
            Ok(store) => {
                let service = WorkspaceService::new(Arc::new(store));
                workspace.set(Some(service.clone()));
                let p = service.list("project", None).await;
                let sc = service.list("scene", None).await;
                let ch = service.list("character", None).await;
                let co = service.list("conversation", None).await;
                let vi = service.list("video", None).await;
                let msg = service.list("message", None).await;
                let assets = service.list("media_asset", None).await;
                let production = service.list("production_settings", None).await;
                match (p, sc, ch, co, vi, msg, assets, production) {
                    (Ok(p), Ok(sc), Ok(ch), Ok(co), Ok(vi), Ok(msg), Ok(assets), Ok(production)) => {
                        projects.set(p.into_iter().filter_map(|v| serde_json::from_value::<UiProject>(v).ok()).collect());
                        scenes.set(sc.into_iter().filter_map(|v| serde_json::from_value::<UiScene>(v).ok()).collect());
                        characters.set(ch.into_iter().filter_map(|v| serde_json::from_value::<UiCharacter>(v).ok()).collect());
                        conversations.set(co.into_iter().filter_map(|v| serde_json::from_value::<UiConversation>(v).ok()).collect());
                        videos.set(vi.into_iter().filter_map(|v| serde_json::from_value::<UiVideo>(v).ok()).collect());
                        messages.set(msg);
                        media_assets.set(assets);
                        production_settings.set(production);
                        if let Ok(runs) = service.list("comfy_run", None).await { comfy_runs.set(runs); }
                        if let Ok(configs) = service.list("provider_config", None).await { provider_configs.set(configs); }
                        if let Ok(settings) = service.list("comfy_settings", None).await {
                            if let Some(config) = settings.first() {
                                if let Some(value) = config.get("baseUrl").and_then(|v|v.as_str()) { comfy_url.set(value.to_string()); }
                                if let Some(value) = config.get("workflow").and_then(|v|v.as_str()) { comfy_workflow.set(value.to_string()); }
                                if let Some(value) = config.get("promptNode").and_then(|v|v.as_str()) { comfy_prompt_node.set(value.to_string()); }
                                if let Some(value) = config.get("promptInput").and_then(|v|v.as_str()) { comfy_prompt_input.set(value.to_string()); }
                                if let Some(value) = config.get("negativeNode").and_then(|v|v.as_str()) { comfy_negative_node.set(value.to_string()); }
                                if let Some(value) = config.get("negativeInput").and_then(|v|v.as_str()) { comfy_negative_input.set(value.to_string()); }
                                if let Some(value) = config.get("seedNode").and_then(|v|v.as_str()) { comfy_seed_node.set(value.to_string()); }
                                if let Some(value) = config.get("seedInput").and_then(|v|v.as_str()) { comfy_seed_input.set(value.to_string()); }
                                if let Some(value) = config.get("framesNode").and_then(|v|v.as_str()) { comfy_frames_node.set(value.to_string()); }
                                if let Some(value) = config.get("framesInput").and_then(|v|v.as_str()) { comfy_frames_input.set(value.to_string()); }
                                if let Some(value) = config.get("imageNode").and_then(|v|v.as_str()) { comfy_image_node.set(value.to_string()); }
                                if let Some(value) = config.get("imageInput").and_then(|v|v.as_str()) { comfy_image_input.set(value.to_string()); }
                                if let Some(value) = config.get("widthNode").and_then(|v|v.as_str()) { comfy_width_node.set(value.to_string()); }
                                if let Some(value) = config.get("widthInput").and_then(|v|v.as_str()) { comfy_width_input.set(value.to_string()); }
                                if let Some(value) = config.get("heightNode").and_then(|v|v.as_str()) { comfy_height_node.set(value.to_string()); }
                                if let Some(value) = config.get("heightInput").and_then(|v|v.as_str()) { comfy_height_input.set(value.to_string()); }
                            }
                        }
                        auth_required.set(false);
                        #[cfg(not(target_arch = "wasm32"))]
                        persistence_status.set("SQLite local conectado".into());
                        #[cfg(target_arch = "wasm32")]
                        persistence_status.set("API Web conectada".into());
                    },
                    (p, sc, ch, co, vi, msg, assets, production) => {
                        let error = [p.err(),sc.err(),ch.err(),co.err(),vi.err(),msg.err(),assets.err(),production.err()].into_iter().flatten().map(|e|e.to_string()).collect::<Vec<_>>().join("; ");
                        if error.contains("401") {
                            auth_required.set(true);
                            persistence_status.set("A API Web exige autenticação.".into());
                        } else {
                            persistence_status.set(format!("Falha ao carregar dados: {error}"));
                        }
                    }
                }
            },
            Err(error) => persistence_status.set(format!("Falha ao abrir armazenamento: {error}")),
        }
    });

    let current_project_settings = production_settings.read().iter()
        .find(|v| v.get("projectId").and_then(|x|x.as_str()) == Some(active_project.read().as_str()))
        .cloned();
    let visual_memory_enabled = current_project_settings.as_ref()
        .and_then(|v|v.get("visualContinuity")).and_then(|v|v.get("visualMemoryEnabled")).and_then(|v|v.as_bool()).unwrap_or(false);
    let continuity_enabled = current_project_settings.as_ref()
        .and_then(|v|v.get("visualContinuity")).and_then(|v|v.get("sceneContinuityEnabled")).and_then(|v|v.as_bool()).unwrap_or(false);
    let production_mode = current_project_settings.as_ref().and_then(|v|v.get("mode")).and_then(|v|v.as_str()).unwrap_or("hybrid");
    let production_budget = current_project_settings.as_ref().and_then(|v|v.get("budgetLimit")).and_then(|v|v.as_f64()).map(|v|v.to_string()).unwrap_or_default();
    let production_parallel = current_project_settings.as_ref().and_then(|v|v.get("maxParallel")).and_then(|v|v.as_u64()).unwrap_or(2);
    let fallback_provider_id = current_project_settings.as_ref().and_then(|v|v.get("fallbackProviderId")).and_then(|v|v.as_str()).unwrap_or("");
    let simultaneous_provider_ids = current_project_settings.as_ref().and_then(|v|v.get("simultaneousProviderIds")).and_then(|v|v.as_array()).map(|values|values.iter().filter_map(|v|v.as_str()).collect::<Vec<_>>().join(", ")).unwrap_or_default();
    let production_retries = current_project_settings.as_ref().and_then(|v|v.get("maxRetries")).and_then(|v|v.as_u64()).unwrap_or(1);
    let bible_appearance = current_project_settings.as_ref().and_then(|v|v.get("visualBible")).and_then(|v|v.get("characterAppearance")).and_then(|v|v.as_str()).unwrap_or("");
    let bible_wardrobe = current_project_settings.as_ref().and_then(|v|v.get("visualBible")).and_then(|v|v.get("wardrobe")).and_then(|v|v.as_str()).unwrap_or("");
    let bible_locations = current_project_settings.as_ref().and_then(|v|v.get("visualBible")).and_then(|v|v.get("locations")).and_then(|v|v.as_str()).unwrap_or("");
    let bible_lighting = current_project_settings.as_ref().and_then(|v|v.get("visualBible")).and_then(|v|v.get("lighting")).and_then(|v|v.as_str()).unwrap_or("");
    let bible_palette = current_project_settings.as_ref().and_then(|v|v.get("visualBible")).and_then(|v|v.get("colorPalette")).and_then(|v|v.as_str()).unwrap_or("");
    let bible_style = current_project_settings.as_ref().and_then(|v|v.get("visualBible")).and_then(|v|v.get("cinematicStyle")).and_then(|v|v.as_str()).unwrap_or("");
    let preserve_face = current_project_settings.as_ref().and_then(|v|v.get("visualContinuity")).and_then(|v|v.get("preserveFace")).and_then(|v|v.as_bool()).unwrap_or(true);
    let preserve_wardrobe = current_project_settings.as_ref().and_then(|v|v.get("visualContinuity")).and_then(|v|v.get("preserveBodyAndWardrobe")).and_then(|v|v.as_bool()).unwrap_or(true);
    let preserve_locations = current_project_settings.as_ref().and_then(|v|v.get("visualContinuity")).and_then(|v|v.get("preserveLocations")).and_then(|v|v.as_bool()).unwrap_or(true);
    let preserve_lighting = current_project_settings.as_ref().and_then(|v|v.get("visualContinuity")).and_then(|v|v.get("preserveLightingAndPalette")).and_then(|v|v.as_bool()).unwrap_or(true);
    let preserve_temporal = current_project_settings.as_ref().and_then(|v|v.get("visualContinuity")).and_then(|v|v.get("preserveTemporalContinuity")).and_then(|v|v.as_bool()).unwrap_or(true);
    let use_previous_frame = current_project_settings.as_ref().and_then(|v|v.get("visualContinuity")).and_then(|v|v.get("usePreviousSceneLastFrame")).and_then(|v|v.as_bool()).unwrap_or(true);
    let frame_interpolation = current_project_settings.as_ref().and_then(|v|v.get("enhancements")).and_then(|v|v.get("frameInterpolation")).and_then(|v|v.as_bool()).unwrap_or(false);
    let upscaling = current_project_settings.as_ref().and_then(|v|v.get("enhancements")).and_then(|v|v.get("upscaling")).and_then(|v|v.as_bool()).unwrap_or(false);
    let quality_audit = current_project_settings.as_ref().and_then(|v|v.get("enhancements")).and_then(|v|v.get("qualityAudit")).and_then(|v|v.as_bool()).unwrap_or(false);
    let comfy_project_scenes: Vec<UiScene> = scenes.read().iter().filter(|scene| scene.project_id == *comfy_project_id.read()).cloned().collect();
    let current_project = projects.read().iter().find(|p| p.id == *active_project.read()).cloned();
    let project_id = active_project.read().clone();
    let project_scenes: Vec<UiScene> = scenes.read().iter().filter(|s| s.project_id == project_id).cloned().collect();
    let project_characters: Vec<UiCharacter> = characters.read().iter().filter(|c| c.project_id == project_id).cloned().collect();
    let project_conversations: Vec<UiConversation> = conversations.read().iter().filter(|c| c.project_id == project_id).cloned().collect();
    let project_videos: Vec<UiVideo> = videos.read().iter().filter(|v| v.project_id == project_id).cloned().collect();
    let comfy_scenes_for_submit = project_scenes.clone();
    let selected_conversation = conversations.read().iter().find(|c| c.id == *active_conversation.read()).cloned();
    let current_comfy_diag = comfy_diagnostics.read().clone();
    let diag_device_name = current_comfy_diag.as_ref().and_then(|v|v.get("device_name")).and_then(|v|v.as_str()).unwrap_or("Não informado");
    let diag_vram = current_comfy_diag.as_ref().and_then(|v|v.get("vram_total")).and_then(|v|v.as_u64()).unwrap_or(0);
    let diag_nodes = current_comfy_diag.as_ref().and_then(|v|v.get("node_count")).and_then(|v|v.as_u64()).unwrap_or(0);
    let diag_running = current_comfy_diag.as_ref().and_then(|v|v.get("queue_running")).and_then(|v|v.as_u64()).unwrap_or(0);
    let diag_pending = current_comfy_diag.as_ref().and_then(|v|v.get("queue_pending")).and_then(|v|v.as_u64()).unwrap_or(0);
    let selected_character = project_characters.iter().find(|c| c.id == *view_character_id.read()).cloned();
    let character_video_titles = selected_character.as_ref().map(|c| project_videos.iter().filter(|v|v.character_ids.contains(&c.id)).map(|v|v.title.clone()).collect::<Vec<_>>().join(" · ")).unwrap_or_default();
    let character_scene_titles = selected_character.as_ref().map(|c| project_scenes.iter().filter(|scene|scene.character_ids.contains(&c.id)).map(|scene|scene.title.clone()).collect::<Vec<_>>().join(" · ")).unwrap_or_default();

    let login_web = move |_| {
        let password = login_password.read().clone();
        let Some(service) = workspace.read().clone() else { persistence_status.set("API Web indisponível.".into()); return; };
        spawn(async move {
            match service.authenticate(&password).await {
                Ok(()) => {
                    let p = service.list("project",None).await;
                    let sc = service.list("scene",None).await;
                    let ch = service.list("character",None).await;
                    let co = service.list("conversation",None).await;
                    let vi = service.list("video",None).await;
                    let msg = service.list("message",None).await;
                    let assets = service.list("media_asset",None).await;
                    let production = service.list("production_settings",None).await;
                    match (p,sc,ch,co,vi,msg,assets,production) {
                        (Ok(p),Ok(sc),Ok(ch),Ok(co),Ok(vi),Ok(msg),Ok(assets),Ok(production)) => {
                            projects.set(p.into_iter().filter_map(|v|serde_json::from_value::<UiProject>(v).ok()).collect());
                            scenes.set(sc.into_iter().filter_map(|v|serde_json::from_value::<UiScene>(v).ok()).collect());
                            characters.set(ch.into_iter().filter_map(|v|serde_json::from_value::<UiCharacter>(v).ok()).collect());
                            conversations.set(co.into_iter().filter_map(|v|serde_json::from_value::<UiConversation>(v).ok()).collect());
                            videos.set(vi.into_iter().filter_map(|v|serde_json::from_value::<UiVideo>(v).ok()).collect());
                            messages.set(msg); media_assets.set(assets); production_settings.set(production);
                            if let Ok(runs)=service.list("comfy_run",None).await { comfy_runs.set(runs); }
                            if let Ok(configs)=service.list("provider_config",None).await { provider_configs.set(configs); }
                            if let Ok(settings)=service.list("comfy_settings",None).await {
                                if let Some(config)=settings.first() {
                                    if let Some(v)=config.get("baseUrl").and_then(|v|v.as_str()) { comfy_url.set(v.into()); }
                                    if let Some(v)=config.get("workflow").and_then(|v|v.as_str()) { comfy_workflow.set(v.into()); }
                                    if let Some(v)=config.get("promptNode").and_then(|v|v.as_str()) { comfy_prompt_node.set(v.into()); }
                                    if let Some(v)=config.get("promptInput").and_then(|v|v.as_str()) { comfy_prompt_input.set(v.into()); }
                                    if let Some(v)=config.get("negativeNode").and_then(|v|v.as_str()) { comfy_negative_node.set(v.into()); }
                                    if let Some(v)=config.get("negativeInput").and_then(|v|v.as_str()) { comfy_negative_input.set(v.into()); }
                                    if let Some(v)=config.get("seedNode").and_then(|v|v.as_str()) { comfy_seed_node.set(v.into()); }
                                    if let Some(v)=config.get("seedInput").and_then(|v|v.as_str()) { comfy_seed_input.set(v.into()); }
                                    if let Some(v)=config.get("framesNode").and_then(|v|v.as_str()) { comfy_frames_node.set(v.into()); }
                                    if let Some(v)=config.get("framesInput").and_then(|v|v.as_str()) { comfy_frames_input.set(v.into()); }
                                    if let Some(v)=config.get("imageNode").and_then(|v|v.as_str()) { comfy_image_node.set(v.into()); }
                                    if let Some(v)=config.get("imageInput").and_then(|v|v.as_str()) { comfy_image_input.set(v.into()); }
                                    if let Some(v)=config.get("widthNode").and_then(|v|v.as_str()) { comfy_width_node.set(v.into()); }
                                    if let Some(v)=config.get("widthInput").and_then(|v|v.as_str()) { comfy_width_input.set(v.into()); }
                                    if let Some(v)=config.get("heightNode").and_then(|v|v.as_str()) { comfy_height_node.set(v.into()); }
                                    if let Some(v)=config.get("heightInput").and_then(|v|v.as_str()) { comfy_height_input.set(v.into()); }
                                }
                            }
                            auth_required.set(false); login_password.set(String::new());
                            persistence_status.set("API Web autenticada e dados carregados.".into());
                        }
                        (p,sc,ch,co,vi,msg,assets,production) => {
                            let error=[p.err(),sc.err(),ch.err(),co.err(),vi.err(),msg.err(),assets.err(),production.err()].into_iter().flatten().map(|e|e.to_string()).collect::<Vec<_>>().join("; ");
                            persistence_status.set(format!("Login aceito, mas falhou ao carregar dados: {error}"));
                        }
                    }
                }
                Err(e) => persistence_status.set(format!("Falha no login Web: {e}")),
            }
        });
    };
    let create_project = move |_| {
        let title = project_title.read().trim().to_string();
        if title.is_empty() { notice.set("Informe o nome do projeto.".into()); return; }
        let Some(access) = workspace.read().clone() else { notice.set("Armazenamento indisponível; projeto não criado.".into()); return; };
        let project = UiProject { id: uuid::Uuid::new_v4().to_string(), title, genre: project_genre.read().clone(), description: project_description.read().clone(), reference_image: String::new(), updated_at: chrono::Utc::now().to_rfc3339() };
        let record = match serde_json::to_value(&project) { Ok(v) => v, Err(e) => { notice.set(e.to_string()); return; } };
        spawn(async move {
            match access.save("project", &record).await {
                Ok(()) => { let id = project.id.clone(); projects.write().push(project); project_title.set(String::new()); project_description.set(String::new()); modal.set(String::new()); active_project.set(id); page.set("projects".into()); section.set("overview".into()); notice.set("Projeto salvo no armazenamento compartilhado.".into()); },
                Err(e) => notice.set(format!("Falha ao salvar projeto: {e}")),
            }
        });
    };
    let create_item = move |_| {
        let title = item_title.read().trim().to_string();
        let project_id = active_project.read().clone();
        let kind = modal.read().clone();
        if title.is_empty() || project_id.is_empty() { return; }
        let Some(access) = workspace.read().clone() else { notice.set("Armazenamento indisponível; registro não criado.".into()); return; };
        let id = uuid::Uuid::new_v4().to_string();
        let description = item_description.read().clone();
        let video_resolution = resolution.read().clone();
        let video_quality = quality.read().clone();
        let reference_image = item_reference_image.read().clone();
        let scene_character_ids = selected_character_ids.read().clone();
        let selected_scene_id = video_scene_id.read().clone();
        let duration = video_duration.read().parse::<u64>().unwrap_or(5);
        let variants = video_variants.read().parse::<u64>().unwrap_or(1);
        let audio_mode = video_audio.read().clone();
        let source_image = video_source_image.read().clone();
        let selected_video_characters = video_character_ids.read().clone();
        let created_at = chrono::Utc::now().to_rfc3339();
        let (entity, record) = match kind.as_str() {
            "scene" => ("scene", serde_json::json!({"id":id,"projectId":project_id,"title":title,"synopsis":description,"status":"draft","characterIds":scene_character_ids,"createdAt":created_at})),
            "character" => ("character", serde_json::json!({"id":id,"projectId":project_id,"name":title,"description":description,"visualIdentity":description,"referenceImage":reference_image})),
            "conversation" => ("conversation", serde_json::json!({"id":id,"projectId":project_id,"title":title,"createdAt":created_at,"updatedAt":created_at})),
            "video" => ("video", serde_json::json!({"id":id,"projectId":project_id,"sceneId":selected_scene_id,"title":title,"provider":"Não selecionado","status":"draft","resolution":video_resolution,"quality":video_quality,"durationSeconds":duration,"variantsCount":variants,"audioMode":audio_mode,"sourceImage":source_image,"characterIds":selected_video_characters,"createdAt":created_at})),
            _ => { notice.set("Tipo de registro inválido.".into()); return; }
        };
        spawn(async move {
            match access.save(entity, &record).await {
                Ok(()) => {
                    match kind.as_str() {
                        "scene" => scenes.write().push(UiScene { id, project_id, title, synopsis: description, status: "draft".into(), character_ids: scene_character_ids, created_at }),
                        "character" => characters.write().push(UiCharacter { id, project_id, name: title, description: description.clone(), visual_identity: description, reference_image }),
                        "conversation" => { conversations.write().push(UiConversation { id: id.clone(), project_id, title, created_at: created_at.clone(), updated_at: created_at }); active_conversation.set(id); },
                        "video" => videos.write().push(UiVideo { id, project_id, title, status: "draft".into(), resolution: video_resolution, quality: video_quality, scene_id: selected_scene_id, duration_seconds: duration, variants_count: variants, audio_mode, source_image, character_ids: selected_video_characters, provider: "Não selecionado".into(), url: String::new(), created_at }),
                        _ => {}
                    }
                    item_title.set(String::new()); item_description.set(String::new()); item_reference_image.set(String::new()); selected_character_ids.set(Vec::new()); video_source_image.set(String::new()); video_character_ids.set(Vec::new()); video_scene_id.set(String::new()); modal.set(String::new()); notice.set("Registro salvo no armazenamento compartilhado.".into());
                },
                Err(e) => notice.set(format!("Falha ao salvar registro: {e}")),
            }
        });
    };
    let upload_project_reference = move |evt: Event<FormData>| {
        let Some(engine) = evt.files() else { return; };
        let Some(name) = engine.files().first().cloned() else { return; };
        let project_id = active_project.read().clone();
        let Some(access) = workspace.read().clone() else { notice.set("Armazenamento indisponível.".into()); return; };
        spawn(async move {
            if let Some(bytes) = engine.read_file(&name).await {
                if bytes.len() > 8 * 1024 * 1024 { notice.set("A imagem deve ter no máximo 8 MB.".into()); return; }
                let ext = name.rsplit('.').next().unwrap_or("png").to_ascii_lowercase();
                let mime = match ext.as_str() { "jpg"|"jpeg"=>"image/jpeg","webp"=>"image/webp","gif"=>"image/gif",_=>"image/png" };
                let encoded = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, bytes);
                let data = format!("data:{mime};base64,{encoded}");
                let existing = projects.read().iter().find(|p|p.id==project_id).cloned();
                if let Some(mut project) = existing {
                    project.reference_image = data;
                    project.updated_at = chrono::Utc::now().to_rfc3339();
                    match serde_json::to_value(&project) {
                        Ok(record) => match access.save("project",&record).await {
                            Ok(()) => {
                                if let Some(p) = projects.write().iter_mut().find(|p|p.id==project_id) { *p=project; }
                                notice.set("Imagem de referência do projeto salva.".into());
                            }
                            Err(e) => notice.set(format!("Falha ao salvar referência: {e}")),
                        },
                        Err(e) => notice.set(format!("Falha ao preparar imagem: {e}")),
                    }
                }
            }
        });
    };
    let upload_item_reference = move |evt: Event<FormData>| {
        let Some(engine) = evt.files() else { return; };
        let Some(name) = engine.files().first().cloned() else { return; };
        spawn(async move {
            if let Some(bytes) = engine.read_file(&name).await {
                if bytes.len() > 8 * 1024 * 1024 { notice.set("A imagem deve ter no máximo 8 MB.".into()); return; }
                let ext = name.rsplit('.').next().unwrap_or("png").to_ascii_lowercase();
                let mime = match ext.as_str() { "jpg"|"jpeg"=>"image/jpeg","webp"=>"image/webp","gif"=>"image/gif",_=>"image/png" };
                let data = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, bytes);
                item_reference_image.set(format!("data:{mime};base64,{data}"));
            }
        });
    };
    let upload_video_source = move |evt: Event<FormData>| {
        let Some(engine) = evt.files() else { return; };
        let Some(name) = engine.files().first().cloned() else { return; };
        spawn(async move {
            if let Some(bytes) = engine.read_file(&name).await {
                if bytes.len() > 8 * 1024 * 1024 { notice.set("A imagem de origem deve ter no máximo 8 MB.".into()); return; }
                let ext = name.rsplit('.').next().unwrap_or("png").to_ascii_lowercase();
                let mime = match ext.as_str() { "jpg"|"jpeg"=>"image/jpeg","webp"=>"image/webp","gif"=>"image/gif",_=>"image/png" };
                let data = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, bytes);
                video_source_image.set(format!("data:{mime};base64,{data}"));
            }
        });
    };
    let upload_media = move |evt: Event<FormData>| {
        let Some(engine) = evt.files() else { notice.set("Nenhum arquivo selecionado.".into()); return; };
        let Some(file_name) = engine.files().first().cloned() else { return; };
        let project_id = active_project.read().clone();
        let Some(access) = workspace.read().clone() else { notice.set("Armazenamento indisponível; arquivo não importado.".into()); return; };
        spawn(async move {
            if let Some(bytes) = engine.read_file(&file_name).await {
                if bytes.len() > 8 * 1024 * 1024 {
                    notice.set("Arquivo excede o limite de 8 MB.".into());
                    return;
                }
                let extension = file_name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
                let mime = match extension.as_str() {
                    "jpg" | "jpeg" => "image/jpeg",
                    "webp" => "image/webp",
                    "gif" => "image/gif",
                    "mp4" => "video/mp4",
                    "mp3" => "audio/mpeg",
                    "wav" => "audio/wav",
                    _ => "application/octet-stream",
                };
                let size = bytes.len();
                let encoded = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, bytes);
                let record = serde_json::json!({
                    "id":uuid::Uuid::new_v4().to_string(),
                    "projectId":project_id,
                    "fileName":file_name,
                    "mimeType":mime,
                    "dataBase64":encoded,
                    "sizeBytes":size
                });
                match access.save("media_asset",&record).await {
                    Ok(()) => { media_assets.write().push(record); notice.set("Arquivo importado e salvo na biblioteca.".into()); },
                    Err(e) => notice.set(format!("Falha ao salvar mídia: {e}")),
                }
            } else {
                notice.set("Não foi possível ler o arquivo selecionado.".into());
            }
        });
    };
    let send_message = move |_| {
        let content = draft_message.read().trim().to_string();
        let conversation_id = active_conversation.read().clone();
        let project_id = active_project.read().clone();
        if content.is_empty() || conversation_id.is_empty() { return; }
        let Some(access) = workspace.read().clone() else { notice.set("Armazenamento indisponível; mensagem não enviada.".into()); return; };
        let created_at = chrono::Utc::now().to_rfc3339();
        let record = serde_json::json!({"id":uuid::Uuid::new_v4().to_string(),"projectId":project_id,"conversationId":conversation_id,"role":"user","content":content,"createdAt":created_at});
        spawn(async move {
            match access.save("message", &record).await {
                Ok(()) => {
                    messages.write().push(record);
                    let existing_conversation = conversations.read().iter().find(|c|c.id==conversation_id).cloned();
                    if let Some(mut conversation) = existing_conversation {
                        conversation.updated_at = created_at;
                        if let Ok(value) = serde_json::to_value(&conversation) {
                            if let Err(e) = access.save("conversation",&value).await {
                                notice.set(format!("Mensagem salva, mas não foi possível atualizar a conversa: {e}"));
                            } else {
                                let mut all = conversations.write();
                                if let Some(existing) = all.iter_mut().find(|c|c.id==conversation_id) { *existing=conversation; }
                            }
                        }
                    }
                    draft_message.set(String::new());
                },
                Err(e) => notice.set(format!("Falha ao salvar mensagem: {e}")),
            }
        });
    };
    let test_comfy_connection = move |_| {
        let url = comfy_url.read().clone();
        comfy_result.set("Consultando /system_stats, /object_info e /queue…".into());
        spawn(async move {
            match diagnose_comfy(url).await {
                Ok(result) => {
                    comfy_diagnostics.set(Some(result));
                    comfy_result.set("ComfyUI conectado. Diagnóstico real atualizado.".into());
                }
                Err(e) => {
                    comfy_diagnostics.set(None);
                    comfy_result.set(format!("Falha no diagnóstico do ComfyUI: {e}"));
                }
            }
        });
    };
    let save_provider_config = move |_| {
        let provider_id = provider_modal.read().clone();
        let api_key = provider_api_key.read().clone();
        let Some(access) = workspace.read().clone() else { notice.set("Armazenamento indisponível.".into()); return; };
        let endpoint = provider_endpoint.read().trim().to_string();
        let model = provider_model.read().trim().to_string();
        spawn(async move {
            if !api_key.trim().is_empty() {
                if let Err(e) = access.set_secret(&provider_id,&api_key).await {
                    notice.set(format!("Falha ao gravar chave no cofre seguro: {e}"));
                    return;
                }
            }
            let configured = match access.has_secret(&provider_id).await {
                Ok(value) => value,
                Err(e) => { notice.set(format!("Metadados salvos não foram confirmados no cofre: {e}")); return; }
            };
            let record = serde_json::json!({
                "id":provider_id,"providerId":provider_id,"baseUrl":endpoint,"model":model,
                "credentialConfigured":configured,"updatedAt":chrono::Utc::now().to_rfc3339()
            });
            match access.save("provider_config",&record).await {
                Ok(()) => {
                    let mut all=provider_configs.write();
                    if let Some(existing)=all.iter_mut().find(|v|v.get("id").and_then(|x|x.as_str())==record.get("id").and_then(|x|x.as_str())) { *existing=record.clone(); } else { all.push(record); }
                    provider_secret_configured.set(configured);
                    provider_api_key.set(String::new());
                    provider_modal.set(String::new());
                    notice.set(if configured { "Configuração salva; a chave foi armazenada no cofre seguro.".into() } else { "Endpoint e modelo salvos; nenhuma chave foi configurada.".into() });
                }
                Err(e)=>notice.set(format!("Falha ao salvar configuração do provedor: {e}")),
            }
        });
    };
    let delete_provider_secret = move |_| {
        let provider_id = provider_modal.read().clone();
        let Some(access) = workspace.read().clone() else { notice.set("Armazenamento indisponível.".into()); return; };
        spawn(async move {
            match access.delete_secret(&provider_id).await {
                Ok(()) => {
                    provider_secret_configured.set(false);
                    provider_api_key.set(String::new());
                    let existing = provider_configs.read().iter().find(|v|v.get("providerId").and_then(|x|x.as_str())==Some(provider_id.as_str())).cloned();
                    if let Some(mut record) = existing {
                        record["credentialConfigured"] = serde_json::Value::Bool(false);
                        if let Err(e) = access.save("provider_config",&record).await {
                            notice.set(format!("Chave removida, mas o estado não foi atualizado no workspace: {e}"));
                        }
                        if let Some(item) = provider_configs.write().iter_mut().find(|v|v.get("providerId").and_then(|x|x.as_str())==Some(provider_id.as_str())) { *item=record; }
                    }
                    notice.set("Chave removida do cofre seguro.".into());
                }
                Err(e) => notice.set(format!("Falha ao remover chave: {e}")),
            }
        });
    };
    let save_comfy_settings = move |_| {
        let Some(access) = workspace.read().clone() else { comfy_result.set("Armazenamento indisponível; configurações não salvas.".into()); return; };
        let record = serde_json::json!({
            "id":"default","baseUrl":comfy_url.read().clone(),"workflow":comfy_workflow.read().clone(),
            "promptNode":comfy_prompt_node.read().clone(),"promptInput":comfy_prompt_input.read().clone(),
            "negativeNode":comfy_negative_node.read().clone(),"negativeInput":comfy_negative_input.read().clone(),
            "seedNode":comfy_seed_node.read().clone(),"seedInput":comfy_seed_input.read().clone(),
            "framesNode":comfy_frames_node.read().clone(),"framesInput":comfy_frames_input.read().clone(),
            "imageNode":comfy_image_node.read().clone(),"imageInput":comfy_image_input.read().clone(),
            "widthNode":comfy_width_node.read().clone(),"widthInput":comfy_width_input.read().clone(),
            "heightNode":comfy_height_node.read().clone(),"heightInput":comfy_height_input.read().clone()
        });
        spawn(async move { match access.save("comfy_settings",&record).await {
            Ok(())=>comfy_result.set("Configurações do ComfyUI salvas.".into()),
            Err(e)=>comfy_result.set(format!("Falha ao salvar configurações: {e}")),
        }});
    };
    let toggle_visual_memory = move |_| {
        persist_production_field(workspace, production_settings, notice, active_project.read().clone(),
            "visualContinuity.visualMemoryEnabled", serde_json::Value::Bool(!visual_memory_enabled));
    };
    let toggle_continuity = move |_| {
        persist_production_field(workspace, production_settings, notice, active_project.read().clone(),
            "visualContinuity.sceneContinuityEnabled", serde_json::Value::Bool(!continuity_enabled));
    };
    rsx! {
        style { "{STYLES}" }
        div { class: "app-shell",
            aside { class: "sidebar",
                div { class: "brand", div { class: "brand-mark", "🎬" }, div { strong { "MultiAI" } span { "FILM STUDIO · RUST" } } }
                div { class: "workspace-switch", span { class: "workspace-avatar", "M" } span { b { "Meu estúdio" } small { "Produção audiovisual" } } }
                div { class: "nav-label", "ESTÚDIO" }
                nav {
                    button { class: if *page.read()=="overview" {"nav-item active"} else {"nav-item"}, onclick: move |_| page.set("overview".into()), "▦ Visão geral" }
                    button { class: if *page.read()=="projects" {"nav-item active"} else {"nav-item"}, onclick: move |_| {page.set("projects".into());active_project.set(String::new());}, "▣ Projetos de vídeo" }
                }
                if current_project.is_some() && *page.read()=="projects" {
                    div { class: "nav-label", "PROJETO ATUAL" }
                    nav {
                        for (key,label) in [("overview","Visão do projeto"),("production","Produção multi-IA"),("storyboard","Cenas e storyboard"),("characters","Personagens"),("conversations","Conversas"),("videos","Vídeos gerados"),("assets","Biblioteca de mídia")] {
                            button { class: if *section.read()==key {"nav-item active"} else {"nav-item"}, onclick: move |_| section.set(key.into()), "{label}" }
                        }
                    }
                }
                div { class: "nav-label", "SISTEMA" }
                nav {
                    button { class: if *page.read()=="providers" {"nav-item active"} else {"nav-item"}, onclick: move |_| page.set("providers".into()), "✧ Provedores de IA" }
                    button { class: if *page.read()=="comfyui" {"nav-item active"} else {"nav-item"}, onclick: move |_| page.set("comfyui".into()), "▧ ComfyUI" }
                    button { class: if *page.read()=="settings" {"nav-item active"} else {"nav-item"}, onclick: move |_| page.set("settings".into()), "⚙ Configurações" }
                }
                div { class: "sidebar-bottom",
                    div { class: "storage-card", div { class: "storage-head", "▤ Armazenamento" }, small { "{persistence_status}" } }
                    div { class: "profile", div { class: "profile-avatar", "EL" }, span { b { "Meu perfil" } small { "Workspace pessoal" } } }
                }
            }
            main { class: "main-area",
                header { class: "topbar",
                    div { class: "breadcrumbs", "Estúdio　›　", strong { {match page.read().as_str() {"overview"=>"Visão geral","projects"=>"Projetos","providers"=>"Provedores de IA","comfyui"=>"ComfyUI",_=>"Configurações"}} } }
                    div { class: "top-actions",
                        label { class: "search", "⌕", input { placeholder: "Buscar projetos...", value: "{search}", oninput: move |e| search.set(e.value()) } }
                    }
                }
                div { class: "content",
                    if !notice.read().is_empty() {
                        div { class: "toast", "{notice}", button { onclick: move |_| notice.set(String::new()), "×" } }
                    }
                    if *auth_required.read() {
                        section { class: "settings-card",
                            h2 { "Entrar no workspace Web" }
                            p { "A API remota exige a senha do workspace. A senha é enviada somente ao endpoint de sessão; o navegador recebe um cookie HttpOnly." }
                            label { "Senha do workspace"
                                input { r#type: "password", value: "{login_password}", oninput: move |e| login_password.set(e.value()) }
                            }
                            button { class: "primary-button", onclick: login_web, "Entrar e carregar projetos" }
                        }
                    }
                    if *page.read()=="overview" {
                        div { class: "welcome-row",
                            div { div { class: "eyebrow", "✧ ESTÚDIO DE PRODUÇÃO AUDIOVISUAL" }, h1 { "Transforme ideias em ", em { "cinema." } }, p { "Roteiros, conversas, cenas e vídeos organizados em projetos." } }
                            button { class: "primary-button", onclick: move |_| modal.set("project".into()), "+ Novo projeto" }
                        }
                        section { class: "stats-grid",
                            Stat { label: "Projetos", value: projects.read().len() }
                            Stat { label: "Cenas", value: scenes.read().len() }
                            Stat { label: "Personagens", value: characters.read().len() }
                            Stat { label: "Vídeos", value: videos.read().len() }
                        }
                        section { class: "section-block",
                            div { class: "section-heading", div { h2 { "Seus projetos de vídeo" } p { "Cada projeto reúne conversas, cenas, personagens e resultados." } }, button { class: "text-button", onclick: move |_| page.set("projects".into()), "Ver projetos →" } }
                            if projects.read().is_empty() { EmptyState { title: "Comece seu primeiro projeto audiovisual", action: "Criar projeto", onclick: move |_| modal.set("project".into()) } }
                            else { div { class: "project-grid",
                                for project in projects.read().iter().filter(|p| p.title.to_lowercase().contains(&search.read().to_lowercase())) {
                                    button { class: "project-card", onclick: { let id=project.id.clone(); move |_| { active_project.set(id.clone()); section.set("overview".into()); page.set("projects".into()); active_conversation.set(String::new()); } },
                                        div { class: "project-art", if !project.reference_image.is_empty() { img { src: "{project.reference_image}", alt: "{project.title}" } } else { "🎬" }, span { "{project.genre}" } }
                                        div { class: "project-card-body", strong { "{project.title}" }, small { "{scenes.read().iter().filter(|s|s.project_id==project.id).count()} cenas · {videos.read().iter().filter(|v|v.project_id==project.id).count()} vídeos" } }
                                    }
                                }
                            }}
                        }
                        section { class: "section-block", div { class: "section-heading", h2 { "Fluxo de produção" } }
                            div { class: "workflow-grid",
                                WorkflowCard { title: "Conversas do projeto", description: "Desenvolva e refine narrativas mantendo o contexto." }
                                WorkflowCard { title: "Personagens consistentes", description: "Reutilize fichas e referências visuais entre cenas." }
                                WorkflowCard { title: "Cenas independentes", description: "Organize cenas sem perder a identidade do projeto." }
                                WorkflowCard { title: "Vídeos organizados", description: "Consulte versões e resultados da produção." }
                            }
                        }
                    }
                    if *page.read()=="projects" && current_project.is_none() {
                        PageHeading { title: "Projetos de vídeo", subtitle: "Projetos, conversas, cenas, personagens e vídeos." }
                        button { class: "primary-button", onclick: move |_| modal.set("project".into()), "+ Novo projeto" }
                        if projects.read().is_empty() { EmptyState { title: "Nenhum projeto cadastrado", action: "Criar projeto", onclick: move |_| modal.set("project".into()) } }
                        else { div { class: "project-grid",
                            for project in projects.read().iter().filter(|p| p.title.to_lowercase().contains(&search.read().to_lowercase())) {
                                button { class: "project-card", onclick: {let id=project.id.clone();move |_| {active_project.set(id.clone());section.set("overview".into());page.set("projects".into());active_conversation.set(String::new());}}, div { class: "project-art", if !project.reference_image.is_empty() { img { src: "{project.reference_image}", alt: "{project.title}" } } else { "🎬" } }, div { class: "project-card-body", strong { "{project.title}" }, small { "{project.genre}" } } }
                            }
                        }}
                    }
                    if *page.read()=="projects" && current_project.is_some() {
                        div { class: "project-heading",
                            button { class: "back-button", onclick: move |_| active_project.set(String::new()), "← Todos os projetos" }
                            div { class: "project-heading-row", div { div { class: "eyebrow", "PROJETO DE VÍDEO" }, h1 { "{current_project.as_ref().unwrap().title}" }, p { "Conversas, cenas, personagens e vídeos deste projeto." } },
                                button { class: "primary-button", onclick: move |_| modal.set(match section.read().as_str() {"storyboard"=>"scene","characters"=>"character","videos"=>"video",_=>"conversation"}.into()), "+ Adicionar" }
                            }
                            div { class: "project-tabs",
                                for (key,label) in [("overview","Visão geral"),("production","Produção multi-IA"),("storyboard","Storyboard"),("characters","Personagens"),("conversations","Conversas"),("videos","Vídeos gerados"),("assets","Biblioteca de mídia")] {
                                    button { class: if *section.read()==key {"active"} else {""}, onclick: move |_| section.set(key.into()), "{label}" }
                                }
                            }
                        }
                        if *section.read()=="overview" {
                            section { class: "project-reference-panel",
                                div { class: "project-reference-preview",
                                    if !current_project.as_ref().unwrap().reference_image.is_empty() { img { src: "{current_project.as_ref().unwrap().reference_image}", alt: "Referência visual do projeto" } } else { "▧" }
                                }
                                div { class: "project-reference-copy",
                                    strong { "Imagem de referência do projeto" }
                                    p { "Envie uma imagem de estilo, cenário ou identidade visual para orientar as cenas e vídeos desta produção." }
                                    label { class: "secondary-button",
                                        if current_project.as_ref().unwrap().reference_image.is_empty() { "Enviar imagem" } else { "Substituir imagem" }
                                        input { r#type: "file", accept: "image/*", onchange: upload_project_reference }
                                    }
                                }
                            }
                            section { class: "stats-grid",
                                Stat { label: "Cenas", value: project_scenes.len() }
                                Stat { label: "Personagens", value: project_characters.len() }
                                Stat { label: "Conversas", value: project_conversations.len() }
                                Stat { label: "Vídeos", value: project_videos.len() }
                            }
                            section { class: "project-summary-grid",
                                SummaryCard { title: "Storyboard", detail: "{project_scenes.len()} cenas", onclick: move |_| section.set("storyboard".into()) }
                                SummaryCard { title: "Personagens", detail: "{project_characters.len()} personagens", onclick: move |_| section.set("characters".into()) }
                                SummaryCard { title: "Conversas", detail: "{project_conversations.len()} conversas", onclick: move |_| section.set("conversations".into()) }
                                SummaryCard { title: "Vídeos", detail: "{project_videos.len()} vídeos", onclick: move |_| section.set("videos".into()) }
                            }
                        }
                        if *section.read()=="production" {
                            PageHeading { title: "Produção multi-IA", subtitle: "Planejamento, bíblia visual, memória visual, continuidade e pós-produção." }
                            div { class: "settings-grid",
                                div { class: "settings-card",
                                    h3 { "Orquestração de provedores" }
                                    label { "Modo de produção"
                                        select { value: "{production_mode}", oninput: move |e| persist_production_field(workspace, production_settings, notice, active_project.read().clone(), "mode", e.value().into()),
                                            option { value: "automatic", "Automático" }
                                            option { value: "manual", "Manual" }
                                            option { value: "hybrid", "Híbrido" }
                                            option { value: "simultaneous", "Simultâneo" }
                                        }
                                    }
                                    label { "Limite de orçamento (0 = sem limite)"
                                        input { r#type: "number", min: "0", value: "{production_budget}", oninput: move |e| {
                                            let parsed = e.value().parse::<f64>().ok();
                                            persist_production_field(workspace, production_settings, notice, active_project.read().clone(), "budgetLimit", parsed.map(serde_json::Value::from).unwrap_or(serde_json::Value::Null));
                                        } }
                                    }
                                    label { "Provedor de fallback"
                                        select { value: "{fallback_provider_id}", oninput: move |e| persist_production_field(workspace, production_settings, notice, active_project.read().clone(), "fallbackProviderId", e.value().into()),
                                            option { value: "", "Não definido" }
                                            option { value: "comfyui", "ComfyUI" }
                                            option { value: "openai", "OpenAI" }
                                            option { value: "gemini", "Google Gemini" }
                                            option { value: "veo", "Google Veo" }
                                            option { value: "kling", "Kling" }
                                            option { value: "runway", "Runway" }
                                            option { value: "minimax", "MiniMax" }
                                        }
                                    }
                                    label { "Provedores simultâneos (IDs separados por vírgula)"
                                        input { value: "{simultaneous_provider_ids}", oninput: move |e| {
                                            let ids = e.value().split(',').map(str::trim).filter(|v|!v.is_empty()).map(str::to_string).collect::<Vec<_>>();
                                            persist_production_field(workspace, production_settings, notice, active_project.read().clone(), "simultaneousProviderIds", serde_json::json!(ids));
                                        } }
                                    }
                                    label { "Máximo de tarefas paralelas"
                                        input { r#type: "number", min: "1", max: "32", value: "{production_parallel}", oninput: move |e| if let Ok(v)=e.value().parse::<u64>() { persist_production_field(workspace, production_settings, notice, active_project.read().clone(), "maxParallel", v.into()); } }
                                    }
                                    label { "Tentativas por tarefa"
                                        input { r#type: "number", min: "0", max: "10", value: "{production_retries}", oninput: move |e| if let Ok(v)=e.value().parse::<u64>() { persist_production_field(workspace, production_settings, notice, active_project.read().clone(), "maxRetries", v.into()); } }
                                    }
                                }
                                div { class: "settings-card",
                                    h3 { "Memória visual e continuidade" }
                                    label { input { r#type: "checkbox", checked: visual_memory_enabled, onclick: toggle_visual_memory } " Ativar memória visual" }
                                    label { input { r#type: "checkbox", checked: continuity_enabled, onclick: toggle_continuity } " Ativar continuidade entre cenas" }
                                    label { input { r#type: "checkbox", checked: preserve_face, onclick: move |_| persist_production_field(workspace, production_settings, notice, active_project.read().clone(), "visualContinuity.preserveFace", (!preserve_face).into()) } " Preservar rosto" }
                                    label { input { r#type: "checkbox", checked: preserve_wardrobe, onclick: move |_| persist_production_field(workspace, production_settings, notice, active_project.read().clone(), "visualContinuity.preserveBodyAndWardrobe", (!preserve_wardrobe).into()) } " Preservar corpo e figurino" }
                                    label { input { r#type: "checkbox", checked: preserve_locations, onclick: move |_| persist_production_field(workspace, production_settings, notice, active_project.read().clone(), "visualContinuity.preserveLocations", (!preserve_locations).into()) } " Preservar cenários" }
                                    label { input { r#type: "checkbox", checked: preserve_lighting, onclick: move |_| persist_production_field(workspace, production_settings, notice, active_project.read().clone(), "visualContinuity.preserveLightingAndPalette", (!preserve_lighting).into()) } " Preservar iluminação e paleta" }
                                    label { input { r#type: "checkbox", checked: preserve_temporal, onclick: move |_| persist_production_field(workspace, production_settings, notice, active_project.read().clone(), "visualContinuity.preserveTemporalContinuity", (!preserve_temporal).into()) } " Preservar continuidade temporal" }
                                    label { input { r#type: "checkbox", checked: use_previous_frame, onclick: move |_| persist_production_field(workspace, production_settings, notice, active_project.read().clone(), "visualContinuity.usePreviousSceneLastFrame", (!use_previous_frame).into()) } "Usar último frame da cena anterior" }
                                }
                            }
                            section { class: "section-block",
                                div { class: "section-heading", h2 { "Bíblia visual do projeto" } }
                                div { class: "planner-fields",
                                    label { "Aparência dos personagens" }
                                    textarea { rows: "3", value: "{bible_appearance}", oninput: move |e| persist_production_field(workspace, production_settings, notice, active_project.read().clone(), "visualBible.characterAppearance", e.value().into()) }
                                    label { "Figurino" }
                                    textarea { rows: "3", value: "{bible_wardrobe}", oninput: move |e| persist_production_field(workspace, production_settings, notice, active_project.read().clone(), "visualBible.wardrobe", e.value().into()) }
                                    label { "Cenários e locais" }
                                    textarea { rows: "3", value: "{bible_locations}", oninput: move |e| persist_production_field(workspace, production_settings, notice, active_project.read().clone(), "visualBible.locations", e.value().into()) }
                                    label { "Iluminação" }
                                    textarea { rows: "3", value: "{bible_lighting}", oninput: move |e| persist_production_field(workspace, production_settings, notice, active_project.read().clone(), "visualBible.lighting", e.value().into()) }
                                    label { "Paleta de cores" }
                                    textarea { rows: "3", value: "{bible_palette}", oninput: move |e| persist_production_field(workspace, production_settings, notice, active_project.read().clone(), "visualBible.colorPalette", e.value().into()) }
                                    label { "Estilo cinematográfico" }
                                    textarea { rows: "3", value: "{bible_style}", oninput: move |e| persist_production_field(workspace, production_settings, notice, active_project.read().clone(), "visualBible.cinematicStyle", e.value().into()) }
                                }
                            }
                            div { class: "settings-grid",
                                div { class: "settings-card",
                                    h3 { "Pós-produção e auditoria" }
                                    label { input { r#type: "checkbox", checked: frame_interpolation, onclick: move |_| persist_production_field(workspace, production_settings, notice, active_project.read().clone(), "enhancements.frameInterpolation", (!frame_interpolation).into()) } " Interpolação de frames" }
                                    label { input { r#type: "checkbox", checked: upscaling, onclick: move |_| persist_production_field(workspace, production_settings, notice, active_project.read().clone(), "enhancements.upscaling", (!upscaling).into()) } " Upscaling" }
                                    label { input { r#type: "checkbox", checked: quality_audit, onclick: move |_| persist_production_field(workspace, production_settings, notice, active_project.read().clone(), "enhancements.qualityAudit", (!quality_audit).into()) } " Auditoria de qualidade" }
                                    p { class: "chat-disclaimer", "Estas opções são preferências persistidas. Elas não executam interpolação, upscaling ou auditoria até que um adaptador compatível seja conectado." }
                                }
                            }
                        }
                        if *section.read()=="storyboard" {
                            PageHeading { title: "Cenas e storyboard", subtitle: "Cenas deste projeto e seus estados de produção." }
                            if project_scenes.is_empty() { EmptyState { title: "Nenhuma cena cadastrada", action: "Criar cena", onclick: move |_| modal.set("scene".into()) } }
                            div { class: "scene-grid", for scene in project_scenes.iter() {
                                article { class: "scene-card", div { class: "scene-art", "▧" }, div { class: "scene-body", div { strong { "{scene.title}" }, small { "{scene.synopsis}" }, small { "{scene.character_ids.len()} personagem(ns) associado(s)" } }, span { class: "status", "{scene.status}" } } }
                            }}
                        }
                        if *section.read()=="characters" {
                            PageHeading { title: "Personagens", subtitle: "Identidades e referências visuais do projeto." }
                            if project_characters.is_empty() { EmptyState { title: "Nenhum personagem cadastrado", action: "Criar personagem", onclick: move |_| modal.set("character".into()) } }
                            div { class: "character-grid", for character in project_characters.iter() {
                                button { class: "character-card character-card-button", onclick: { let id=character.id.clone(); move |_| view_character_id.set(id.clone()) },
                                    div { class: "character-avatar", if !character.reference_image.is_empty() { img { src: "{character.reference_image}", alt: "{character.name}" } } else { "♙" } },
                                    div { strong { "{character.name}" }, p { "{character.description}" }, small { "Abrir visualizador · {project_videos.iter().filter(|v|v.character_ids.contains(&character.id)).count()} vídeos associados" } }
                                }
                            }}
                        }
                        if *section.read()=="conversations" {
                            PageHeading { title: "Conversas", subtitle: "Discussões e mensagens vinculadas ao projeto." }
                            if let Some(conversation) = selected_conversation {
                                div { class: "chat-panel", div { class: "chat-head", h2 { "{conversation.title}" }, small { "Histórico de mensagens desta conversa" } },
                                    div { class: "chat-messages", for message in messages.read().iter().filter(|m| m.get("conversationId").and_then(|v|v.as_str()) == Some(conversation.id.as_str())) {
                                        div { class: if message.get("role").and_then(|v|v.as_str())==Some("user") {"chat-message user"} else {"chat-message assistant"},
                                            strong { {message.get("role").and_then(|v|v.as_str()).unwrap_or("message")} }
                                            p { {message.get("content").and_then(|v|v.as_str()).unwrap_or("")} }
                                        }
                                    } },
                                    div { class: "chat-composer", textarea { rows: "2", placeholder: "Escreva uma mensagem...", value: "{draft_message}", oninput: move |e| draft_message.set(e.value()) }, button { class: "primary-button", onclick: send_message, "Enviar" } }
                                }
                            } else {
                                if project_conversations.is_empty() { EmptyState { title: "Nenhuma conversa criada", action: "Nova conversa", onclick: move |_| modal.set("conversation".into()) } }
                                div { class: "conversation-list", for conversation in project_conversations.iter() {
                                    button { class: "conversation-row", onclick: {let id=conversation.id.clone();move |_|active_conversation.set(id.clone())}, div { class: "provider-icon", "✉" }, div { strong { "{conversation.title}" }, small { "Conversa do projeto" } }, "›" }
                                }}
                            }
                        }
                        if *section.read()=="videos" {
                            PageHeading { title: "Vídeos gerados", subtitle: "Histórico de rascunhos e resultados por projeto." }
                            if project_videos.is_empty() { EmptyState { title: "Nenhum vídeo registrado", action: "Configurar vídeo", onclick: move |_| modal.set("video".into()) } }
                            div { class: "video-list", for video in project_videos.iter() {
                                article { class: "video-row", div { class: "video-thumb", "▶" }, div {
                                    strong { "{video.title}" }
                                    small { "{video.status} · {video.provider} · {video.resolution} · {video.quality}" }
                                    small { "{video.duration_seconds}s · {video.variants_count} variante(s) · {video.audio_mode}" }
                                    if !video.scene_id.is_empty() { small { "Cena vinculada" } }
                                } if !video.url.is_empty() { a { href: "{video.url}", target: "_blank", "Abrir vídeo" } } }
                            }}
                        }
                        if *section.read()=="assets" {
                            PageHeading { title: "Biblioteca de mídia", subtitle: "Referências visuais e arquivos associados ao projeto." }
                            section { class: "project-reference-panel",
                                div { class: "project-reference-preview",
                                    if !current_project.as_ref().unwrap().reference_image.is_empty() { img { src: "{current_project.as_ref().unwrap().reference_image}", alt: "Referência visual do projeto" } } else { "▧" }
                                }
                                div { class: "project-reference-copy", strong { "Referência visual do projeto" }, label { class: "secondary-button", "Enviar / substituir imagem", input { r#type: "file", accept: "image/*", onchange: upload_project_reference } } }
                            }
                            label { "Importar arquivo (máximo 8 MB)"
                                input { r#type: "file", onchange: upload_media }
                            }
                            div { class: "asset-list",
                                for asset in media_assets.read().iter().filter(|a| a.get("projectId").and_then(|v| v.as_str()) == Some(active_project.read().as_str())) {
                                    MediaAssetRow { asset: asset.clone() }
                                }
                            }
                        }
                    }
                    if *page.read()=="providers" {
                        PageHeading { title: "Provedores de IA", subtitle: "Estado real das integrações migradas. Serviços pendentes não são apresentados como conectados." }
                        div { class: "provider-list",
                            for provider in [("comfyui","ComfyUI","Imagem / workflows","Adaptador real disponível"),("openai","OpenAI","Texto / imagem","Adaptador pendente"),("gemini","Google Gemini","Texto","Adaptador pendente"),("claude","Anthropic Claude","Texto","Adaptador pendente"),("veo","Google Veo","Vídeo","Adaptador pendente"),("kling","Kling","Vídeo","Adaptador pendente"),("runway","Runway","Vídeo","Adaptador pendente"),("elevenlabs","ElevenLabs","Áudio","Adaptador pendente"),("minimax","MiniMax","Vídeo / áudio","Adaptador pendente"),("huggingface","Hugging Face","Modelos locais","Adaptador pendente")] {
                                div { class: "provider-row",
                                    div { class: "provider-icon", "✧" }
                                    div { class: "provider-info",
                                        strong { "{provider.1}" }
                                        small { "{provider.2}" }
                                        if let Some(config) = provider_configs.read().iter().find(|v|v.get("providerId").and_then(|x|x.as_str())==Some(provider.0)) {
                                            small { "Endpoint: " {config.get("baseUrl").and_then(|v|v.as_str()).unwrap_or("não definido")} " · Modelo: " {config.get("model").and_then(|v|v.as_str()).unwrap_or("não definido")} }
                                        }
                                    }
                                    span { class: "planned-pill",
                                        if provider_configs.read().iter().any(|v|v.get("providerId").and_then(|x|x.as_str())==Some(provider.0) && v.get("credentialConfigured").and_then(|x|x.as_bool())==Some(true)) {
                                            "{provider.3} · chave no cofre"
                                        } else { "{provider.3}" }
                                    }
                                    button { class: "secondary-button", onclick: {
                                        let id=provider.0.to_string();
                                        move |_| {
                                            let existing=provider_configs.read().iter().find(|v|v.get("providerId").and_then(|x|x.as_str())==Some(id.as_str())).cloned();
                                            provider_endpoint.set(existing.as_ref().and_then(|v|v.get("baseUrl")).and_then(|v|v.as_str()).unwrap_or("").to_string());
                                            provider_model.set(existing.as_ref().and_then(|v|v.get("model")).and_then(|v|v.as_str()).unwrap_or("").to_string());
                                            provider_api_key.set(String::new());
                                            provider_secret_configured.set(existing.as_ref().and_then(|v|v.get("credentialConfigured")).and_then(|v|v.as_bool()).unwrap_or(false));
                                            if let Some(access) = workspace.read().clone() {
                                                let key_id=id.clone();
                                                spawn(async move {
                                                    match access.has_secret(&key_id).await {
                                                        Ok(configured) => provider_secret_configured.set(configured),
                                                        Err(error) => notice.set(format!("Cofre de credenciais indisponível: {error}")),
                                                    }
                                                });
                                            }
                                            provider_modal.set(id.clone());
                                        }
                                    }, "Configurar" }
                                }
                            }
                        }
                    }
                    if *page.read()=="comfyui" {
                        PageHeading { title: "ComfyUI", subtitle: "Configure o servidor, o workflow API e o mapeamento dos nós." }
                        section { class: "planner-panel",
                            label { "Projeto associado", select { value: "{comfy_project_id}", onchange: move |e| { comfy_project_id.set(e.value()); comfy_scene_id.set(String::new()); },
                                option { value: "", "Selecione um projeto" }
                                for project in projects.read().iter() { option { value: "{project.id}", "{project.title}" } }
                            } }
                            label { "Cena a gerar", select { value: "{comfy_scene_id}", onchange: move |e| comfy_scene_id.set(e.value()),
                                option { value: "", "Selecione uma cena" }
                                for scene in comfy_project_scenes.iter() { option { value: "{scene.id}", "{scene.title}" } }
                            } }
                            label { "Endereço base do ComfyUI", input { value: "{comfy_url}", oninput: move |e| comfy_url.set(e.value()), placeholder: "http://127.0.0.1:8188" } }
                            label { "Workflow no formato API (JSON)", textarea { rows: "10", value: "{comfy_workflow}", oninput: move |e| comfy_workflow.set(e.value()), placeholder: "Cole o JSON exportado em Save (API Format) no ComfyUI" } }
                            div { class: "planner-fields",
                                label { "Nó de prompt", input { value: "{comfy_prompt_node}", oninput: move |e| comfy_prompt_node.set(e.value()) } }
                                label { "Input de prompt", input { value: "{comfy_prompt_input}", oninput: move |e| comfy_prompt_input.set(e.value()) } }
                                label { "Nó de prompt negativo", input { value: "{comfy_negative_node}", oninput: move |e| comfy_negative_node.set(e.value()) } }
                                label { "Input negativo", input { value: "{comfy_negative_input}", oninput: move |e| comfy_negative_input.set(e.value()) } }
                                label { "Nó de seed", input { value: "{comfy_seed_node}", oninput: move |e| comfy_seed_node.set(e.value()) } }
                                label { "Input de seed", input { value: "{comfy_seed_input}", oninput: move |e| comfy_seed_input.set(e.value()) } }
                                label { "Nó de frames", input { value: "{comfy_frames_node}", oninput: move |e| comfy_frames_node.set(e.value()) } }
                                label { "Input de frames", input { value: "{comfy_frames_input}", oninput: move |e| comfy_frames_input.set(e.value()) } }
                                label { "Nó de imagem", input { value: "{comfy_image_node}", oninput: move |e| comfy_image_node.set(e.value()) } }
                                label { "Input de imagem", input { value: "{comfy_image_input}", oninput: move |e| comfy_image_input.set(e.value()) } }
                                label { "Nó de largura", input { value: "{comfy_width_node}", oninput: move |e| comfy_width_node.set(e.value()) } }
                                label { "Input de largura", input { value: "{comfy_width_input}", oninput: move |e| comfy_width_input.set(e.value()) } }
                                label { "Nó de altura", input { value: "{comfy_height_node}", oninput: move |e| comfy_height_node.set(e.value()) } }
                                label { "Input de altura", input { value: "{comfy_height_input}", oninput: move |e| comfy_height_input.set(e.value()) } }
                            }
                            label { "Prompt positivo", textarea { rows: "3", value: "{prompt}", oninput: move |e| prompt.set(e.value()), placeholder: "Descreva a imagem ou vídeo..." } }
                            label { "Prompt negativo (opcional)", textarea { rows: "2", value: "{comfy_negative_prompt}", oninput: move |e| comfy_negative_prompt.set(e.value()) } }
                            div { class: "planner-fields",
                                label { "Largura", input { r#type: "number", min: "64", max: "8192", step: "8", value: "{comfy_width}", oninput: move |e| comfy_width.set(e.value()) } }
                                label { "Altura", input { r#type: "number", min: "64", max: "8192", step: "8", value: "{comfy_height}", oninput: move |e| comfy_height.set(e.value()) } }
                                label { "Frames", input { r#type: "number", min: "1", max: "2000", value: "{comfy_frames}", oninput: move |e| comfy_frames.set(e.value()) } }
                                label { "Seed (-1 = aleatória)", input { r#type: "number", value: "{comfy_seed}", oninput: move |e| comfy_seed.set(e.value()) } }
                            }
                            label { "Imagem de referência (upload multipart)", input { r#type: "file", accept: "image/png,image/jpeg,image/webp,image/gif", onchange: move |evt| {
                                let Some(engine) = evt.files() else { comfy_result.set("Nenhum arquivo foi selecionado.".into()); return; };
                                let names = engine.files();
                                if let Some(file_name) = names.first().cloned() {
                                    spawn(async move {
                                        if let Some(bytes) = engine.read_file(&file_name).await {
                                            let extension = file_name.rsplit('.').next().unwrap_or("png").to_ascii_lowercase();
                                            let mime = match extension.as_str() {"jpg"|"jpeg"=>"image/jpeg","webp"=>"image/webp","gif"=>"image/gif",_=>"image/png"};
                                            let encoded = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, bytes);
                                            comfy_image_data.set(format!("data:{mime};base64,{encoded}"));
                                            comfy_result.set(format!("Imagem carregada: {file_name}. Será enviada ao ComfyUI por multipart/form-data."));
                                        } else { comfy_result.set("Não foi possível ler o arquivo selecionado.".into()); }
                                    });
                                }
                            } } }
                            p { class: "chat-disclaimer", "O arquivo selecionado é codificado localmente e enviado pelo adaptador Rust como multipart/form-data para /upload/image antes da execução. Limite de 8 MB." }
                            div { class: "planner-actions",
                                button { class: "secondary-button", onclick: test_comfy_connection, "Testar conexão e detectar recursos" }
                                button { class: "secondary-button", onclick: save_comfy_settings, "Salvar configurações" }
                                button { class: "secondary-button", onclick: move |_| {
                                    match serde_json::from_str::<serde_json::Value>(&comfy_workflow.read()) { Ok(_) => comfy_result.set("JSON do workflow válido.".into()), Err(e) => comfy_result.set(format!("JSON inválido: {e}")) }
                                }, "Validar workflow JSON" }
                                button { class: "primary-button", disabled: *comfy_busy.read() || prompt.read().trim().is_empty(), onclick: move |_| {
                                    let url = comfy_url.read().clone();
                                    let scene_snapshot = comfy_scenes_for_submit.clone();
                                    let project_id = comfy_project_id.read().clone();
                                    let scene_id = comfy_scene_id.read().clone();
                                    let Some(access) = workspace.read().clone() else { comfy_result.set("Armazenamento indisponível.".into()); return; };
                                    if project_id.is_empty() || scene_id.is_empty() { comfy_result.set("Selecione um projeto e uma cena antes de gerar.".into()); return; }
                                    let workflow = serde_json::from_str::<serde_json::Value>(&comfy_workflow.read());
                                    let prompt_text = prompt.read().clone();
                                    let negative_text = comfy_negative_prompt.read().clone();
                                    let seed_value = comfy_seed.read().parse::<i64>().ok().filter(|v|*v>=0).map(|v|v as u64);
                                    let width_value = comfy_width.read().parse::<u32>().unwrap_or(1024);
                                    let height_value = comfy_height.read().parse::<u32>().unwrap_or(1024);
                                    let frames_value = if comfy_frames_node.read().trim().is_empty() { None } else { comfy_frames.read().parse::<u32>().ok() };
                                    let image_data = comfy_image_data.read().clone();
                                    let prompt_node = comfy_prompt_node.read().clone();
                                    let prompt_input = comfy_prompt_input.read().clone();
                                    let negative_node = comfy_negative_node.read().clone();
                                    let negative_input = comfy_negative_input.read().clone();
                                    let seed_node = comfy_seed_node.read().clone();
                                    let seed_input = comfy_seed_input.read().clone();
                                    let frames_node = comfy_frames_node.read().clone();
                                    let frames_input = comfy_frames_input.read().clone();
                                    let image_node = comfy_image_node.read().clone();
                                    let image_input = comfy_image_input.read().clone();
                                    let width_node = comfy_width_node.read().clone();
                                    let width_input = comfy_width_input.read().clone();
                                    let height_node = comfy_height_node.read().clone();
                                    let height_input = comfy_height_input.read().clone();
                                    match workflow {
                                        Err(e) => comfy_result.set(format!("Workflow JSON inválido: {e}")),
                                        Ok(workflow) => {
                                            comfy_busy.set(true);
                                            comfy_result.set("Enviando imagem de referência e workflow ao ComfyUI…".into());
                                            spawn(async move {
                                                let result = submit_comfy_job(url, workflow, prompt_text, negative_text, seed_value, width_value, height_value, frames_value, image_data, prompt_node, prompt_input, negative_node, negative_input, seed_node, seed_input, frames_node, frames_input, image_node, image_input, width_node, width_input, height_node, height_input).await;
                                                match result {
                                                    Ok(job) => {
                                                        let now = chrono::Utc::now().to_rfc3339();
                                                        let video_id = uuid::Uuid::new_v4().to_string();
                                                        let scene_title = scene_snapshot.iter().find(|s|s.id==scene_id).map(|s|s.title.clone()).unwrap_or_else(||"Vídeo ComfyUI".into());
                                                        let video_record = serde_json::json!({
                                                            "id":video_id,"projectId":project_id,"sceneId":scene_id,"title":scene_title,
                                                            "provider":"ComfyUI","status":"queued","resolution":format!("{width_value}x{height_value}"),
                                                            "quality":quality.read().clone(),"durationSeconds":0,"variantsCount":1,"audioMode":"with-audio",
                                                            "characterIds":scene_snapshot.iter().find(|s|s.id==scene_id).map(|s|s.character_ids.clone()).unwrap_or_default(),
                                                            "url":"","createdAt":now
                                                        });
                                                        let record = serde_json::json!({
                                                            "id":uuid::Uuid::new_v4().to_string(),"videoId":video_id,"projectId":project_id,"sceneId":scene_id,
                                                            "promptId":job.0,"workflowName":"Workflow ComfyUI","status":job.1,
                                                            "createdAt":now,"updatedAt":now,"outputs":[]
                                                        });
                                                        match access.save("video",&video_record).await {
                                                            Ok(()) => {
                                                                if let Ok(video) = serde_json::from_value::<UiVideo>(video_record.clone()) { videos.write().push(video); }
                                                                match access.save("comfy_run",&record).await {
                                                                    Ok(()) => { comfy_runs.write().push(record); comfy_result.set(format!("Job enfileirado: {} · estado {}", job.0, job.1)); },
                                                                    Err(e) => comfy_result.set(format!("Vídeo salvo, mas falhou ao registrar o job: {e}")),
                                                                }
                                                            },
                                                            Err(e) => comfy_result.set(format!("Job enviado, mas falhou ao criar histórico do vídeo: {e}")),
                                                        }
                                                    },
                                                    Err(error) => comfy_result.set(format!("Falha na geração: {error}"))
                                                }
                                                comfy_busy.set(false);
                                            });
                                        }
                                    }
                                }, if *comfy_busy.read() { "Enviando…" } else { "Enviar para ComfyUI" } }
                            }
                            if current_comfy_diag.is_some() {
                                div { class: "comfy-diagnostics",
                                    div { small { "GPU / dispositivo" }, strong { "{diag_device_name}" } }
                                    div { small { "VRAM total" }, strong { "{diag_vram} bytes" } }
                                    div { small { "Nós detectados" }, strong { "{diag_nodes}" } }
                                    div { small { "Fila" }, strong { "{diag_running} executando · {diag_pending} pendentes" } }
                                }
                            }
                            if !comfy_result.read().is_empty() { p { class: "model-result", "{comfy_result}" } }
                        }
                        section { class: "section-block",
                            div { class: "section-heading", h2 { "Histórico de execuções ComfyUI" } }
                            if comfy_runs.read().is_empty() { p { class: "chat-disclaimer", "Nenhuma execução registrada." } }
                            for run in comfy_runs.read().iter() {
                                article { class: "video-row",
                                    div { class: "video-thumb", "▧" }
                                    div {
                                        strong { {run.get("workflowName").and_then(|v|v.as_str()).unwrap_or("Workflow ComfyUI")} }
                                        small { "Projeto: " {run.get("projectId").and_then(|v|v.as_str()).unwrap_or("—")} " · Cena: " {run.get("sceneId").and_then(|v|v.as_str()).unwrap_or("—")} }
                                        small { "Job: " {run.get("promptId").and_then(|v|v.as_str()).unwrap_or("—")} " · Estado: " {run.get("status").and_then(|v|v.as_str()).unwrap_or("unknown")} }
                                        if let Some(output) = run.get("outputUrl").and_then(|v|v.as_str()) { a { href: "{output}", target: "_blank", "Abrir saída gerada" } }
                                    }
                                    button { class: "secondary-button", onclick: {
                                        let snapshot = run.clone();
                                        let url = comfy_url.read().clone();
                                        move |_| {
                                            let Some(access) = workspace.read().clone() else { comfy_result.set("Armazenamento indisponível.".into()); return; };
                                            let job_id = snapshot.get("promptId").and_then(|v|v.as_str()).unwrap_or("").to_string();
                                            let run_id = snapshot.get("id").and_then(|v|v.as_str()).unwrap_or("").to_string();
                                            let video_id = snapshot.get("videoId").and_then(|v|v.as_str()).unwrap_or("").to_string();
                                            let url = url.clone();
                                            let old = snapshot.clone();
                                            spawn(async move {
                                                match get_comfy_job_status(url, job_id).await {
                                                    Ok(status) => {
                                                        let mut updated = old.clone();
                                                        updated["status"] = status.get("status").cloned().unwrap_or(serde_json::Value::String("running".into()));
                                                        if let Some(output) = status.get("output_url") { updated["outputUrl"] = output.clone(); }
                                                        updated["updatedAt"] = serde_json::Value::String(chrono::Utc::now().to_rfc3339());
                                                        match access.save("comfy_run",&updated).await {
                                                            Ok(()) => {
                                                                if let Some(item) = comfy_runs.write().iter_mut().find(|v|v.get("id").and_then(|x|x.as_str())==Some(run_id.as_str())) { *item=updated.clone(); }
                                                                if !video_id.is_empty() {
                                                                    if let Ok(Some(mut video)) = access.get("video",&video_id).await {
                                                                        let state = updated.get("status").and_then(|v|v.as_str()).unwrap_or("running");
                                                                        video["status"] = serde_json::Value::String(match state { "completed" => "ready", "failed" => "failed", _ => "generating" }.into());
                                                                        if let Some(output) = updated.get("outputUrl") { video["url"] = output.clone(); }
                                                                        if let Err(e) = access.save("video",&video).await {
                                                                            notice.set(format!("Job atualizado, mas falhou ao sincronizar histórico do vídeo: {e}"));
                                                                        } else if let Ok(parsed) = serde_json::from_value::<UiVideo>(video) {
                                                                            let mut all_videos = videos.write();
                                                                            if let Some(item) = all_videos.iter_mut().find(|v|v.id==video_id) { *item=parsed.clone(); } else { all_videos.push(parsed); }
                                                                        }
                                                                    }
                                                                }
                                                                comfy_result.set(format!("Job atualizado: {}", updated.get("status").and_then(|v|v.as_str()).unwrap_or("unknown")));
                                                            }
                                                            Err(e) => comfy_result.set(format!("Falha ao persistir status: {e}")),
                                                        }
                                                    }
                                                    Err(e) => comfy_result.set(format!("Falha ao consultar job: {e}")),
                                                }
                                            });
                                        }
                                    }, "Atualizar status" }
                                }
                            }
                        }
                    }
                    if *page.read()=="settings" {
                        PageHeading { title: "Configurações", subtitle: "Preferências e estado do runtime." }
                        div { class: "settings-grid",
                            SettingCard { title: "Armazenamento", description: "A versão original usa IndexedDB/Dexie. A migração Rust usa SQLite para Desktop.", detail: "SQLite · migração em andamento" }
                            SettingCard { title: "Segurança", description: "Credenciais devem ser armazenadas no cofre do sistema operacional.", detail: "Keyring ainda não integrado" }
                            SettingCard { title: "Runtime", description: "Interface Dioxus preparada para Web e Desktop.", detail: "Dioxus 0.6" }
                            SettingCard { title: "Geração", description: "Nenhuma tarefa é marcada como concluída sem confirmação do provedor.", detail: "Sem execuções simuladas" }
                        }
                    }
                }
            }
        }
        if !provider_modal.read().is_empty() {
            div { class: "modal-backdrop",
                div { class: "modal",
                    div { class: "modal-head", h2 { "Configurar provedor · {provider_modal}" }, button { class: "icon-button", onclick: move |_| provider_modal.set(String::new()), "×" } }
                    label { "Endpoint / Base URL", input { value: "{provider_endpoint}", oninput: move |e| provider_endpoint.set(e.value()), placeholder: "https://api.exemplo.com/v1" } }
                    label { "Modelo / Deployment", input { value: "{provider_model}", oninput: move |e| provider_model.set(e.value()), placeholder: "ID do modelo" } }
                    label { "Chave de API (opcional)", input { r#type: "password", value: "{provider_api_key}", oninput: move |e| provider_api_key.set(e.value()), placeholder: if provider_secret_configured.read().to_owned() { "Chave já guardada · informe apenas para substituir" } else { "Cole a chave do provedor" } } }
                    p { class: "chat-disclaimer", if provider_secret_configured.read().to_owned() { "Chave configurada no cofre seguro do sistema / servidor. O segredo nunca é lido de volta para a interface." } else { "A chave será gravada no cofre seguro do sistema operacional ou no cofre do servidor Web, nunca em SQLite ou localStorage." } }
                    div { class: "modal-actions",
                        if provider_secret_configured.read().to_owned() { button { class: "secondary-button", onclick: delete_provider_secret, "Remover chave" } }
                        button { class: "secondary-button", onclick: move |_| provider_modal.set(String::new()), "Cancelar" }
                        button { class: "primary-button", onclick: save_provider_config, "Salvar configuração" }
                    }
                }
            }
        }
        if let Some(character) = selected_character {
            div { class: "modal-backdrop",
                div { class: "modal character-viewer",
                    div { class: "modal-head", h2 { "Visualizador de personagem · {character.name}" }, button { class: "icon-button", onclick: move |_| view_character_id.set(String::new()), "×" } }
                    div { class: "character-viewer-stage",
                        if !character.reference_image.is_empty() { img { src: "{character.reference_image}", alt: "{character.name}" } } else { "Sem imagem de referência" }
                    }
                    strong { "Descrição e identidade visual" }
                    p { "{character.description}" }
                    strong { "Vídeos associados" }
                    p { "{character_video_titles}" }
                    strong { "Cenas associadas" }
                    p { "{character_scene_titles}" }
                }
            }
        }
        if !modal.read().is_empty() {
            div { class: "modal-backdrop",
                div { class: "modal",
                    div { class: "modal-head", h2 { {match modal.read().as_str() {"project"=>"Novo projeto","scene"=>"Nova cena","character"=>"Novo personagem","conversation"=>"Nova conversa","video"=>"Configurar vídeo",_=>"Novo item"}} }, button { class: "icon-button", onclick: move |_| modal.set(String::new()), "×" } }
                    if *modal.read()=="project" {
                        label { "Nome do projeto", input { value: "{project_title}", oninput: move |e| project_title.set(e.value()), placeholder: "Ex.: A Última Guerra" } }
                        label { "Gênero", select { value: "{project_genre}", onchange: move |e| project_genre.set(e.value()), for genre in ["Drama","Ficção científica","Fantasia","Terror","Ação","Documentário","Comédia","Suspense"] { option { value: "{genre}", "{genre}" } } } }
                        label { "Descrição / sinopse", textarea { rows: "4", value: "{project_description}", oninput: move |e| project_description.set(e.value()), placeholder: "Apresente o contexto e o objetivo do projeto." } }
                        div { class: "modal-actions", button { class: "secondary-button", onclick: move |_| modal.set(String::new()), "Cancelar" }, button { class: "primary-button", onclick: create_project, "Criar projeto" } }
                    } else {
                        label { "Nome", input { value: "{item_title}", oninput: move |e| item_title.set(e.value()), placeholder: "Título" } }
                        if *modal.read()=="scene" || *modal.read()=="character" {
                            label { "Descrição / resumo", textarea { rows: "4", value: "{item_description}", oninput: move |e| item_description.set(e.value()) } }
                        }
                        if *modal.read()=="scene" {
                            div { class: "character-picker",
                                strong { "Personagens desta cena" }
                                for character in project_characters.iter() {
                                    label {
                                        input { r#type: "checkbox", checked: selected_character_ids.read().contains(&character.id), onclick: { let id=character.id.clone(); move |_| {
                                            let mut ids=selected_character_ids.read().clone();
                                            if ids.contains(&id) { ids.retain(|x|x!=&id); } else { ids.push(id.clone()); }
                                            selected_character_ids.set(ids);
                                        }} }
                                        "{character.name}"
                                    }
                                }
                            }
                        }
                        if *modal.read()=="character" {
                            label { "Imagem de referência do personagem"
                                input { r#type: "file", accept: "image/*", onchange: upload_item_reference }
                            }
                            if !item_reference_image.read().is_empty() {
                                img { class: "modal-image-preview", src: "{item_reference_image}" }
                            }
                        }
                        if *modal.read()=="video" {
                            label { "Cena de origem (opcional)"
                                select { value: "{video_scene_id}", onchange: move |e| video_scene_id.set(e.value()),
                                    option { value: "", "Vídeo independente do projeto" }
                                    for scene in project_scenes.iter() { option { value: "{scene.id}", "{scene.title}" } }
                                }
                            }
                            label { "Resolução", select { value: "{resolution}", onchange: move |e| resolution.set(e.value()), for r in ["240p","480p","720p","1080p","1440p","4K"] { option { value: "{r}", "{r}" } } } }
                            label { "Qualidade", select { value: "{quality}", onchange: move |e| quality.set(e.value()), option { value: "low", "Baixa" } option { value: "standard", "Padrão" } option { value: "high", "Alta" } option { value: "ultra", "Ultra" } } }
                            label { "Duração", select { value: "{video_duration}", onchange: move |e| video_duration.set(e.value()), option { value: "5", "5 segundos" } option { value: "10", "10 segundos" } option { value: "15", "15 segundos" } option { value: "30", "30 segundos" } } }
                            label { "Quantidade de variantes", select { value: "{video_variants}", onchange: move |e| video_variants.set(e.value()), option { value: "1", "1 vídeo" } option { value: "2", "2 vídeos" } option { value: "3", "3 vídeos" } } }
                            label { "Áudio", select { value: "{video_audio}", onchange: move |e| video_audio.set(e.value()), option { value: "with-audio", "Com áudio" } option { value: "no-audio", "Sem áudio (mudo)" } } }
                            label { "Imagem de origem (opcional · imagem para vídeo)"
                                input { r#type: "file", accept: "image/*", onchange: upload_video_source }
                            }
                            if !video_source_image.read().is_empty() {
                                img { class: "modal-image-preview", src: "{video_source_image}" }
                            }
                            div { class: "character-picker",
                                strong { "Personagens que devem permanecer consistentes" }
                                for character in project_characters.iter() {
                                    label {
                                        input { r#type: "checkbox", checked: video_character_ids.read().contains(&character.id), onclick: { let id=character.id.clone(); move |_| {
                                            let mut ids=video_character_ids.read().clone();
                                            if ids.contains(&id) { ids.retain(|x|x!=&id); } else { ids.push(id.clone()); }
                                            video_character_ids.set(ids);
                                        }} }
                                        "{character.name}"
                                    }
                                }
                            }
                            p { class: "chat-disclaimer", "Esta configuração cria um rascunho. A geração e as variantes só serão executadas quando houver um provedor compatível configurado." }
                        }
                        div { class: "modal-actions", button { class: "secondary-button", onclick: move |_| modal.set(String::new()), "Cancelar" }, button { class: "primary-button", onclick: create_item, "Salvar" } }
                    }
                }
            }
        }
    }
}


fn persist_production_field(
    mut workspace: Signal<Option<WorkspaceService>>,
    mut production_settings: Signal<Vec<serde_json::Value>>,
    mut notice: Signal<String>,
    project_id: String,
    path: &'static str,
    value: serde_json::Value,
) {
    if project_id.is_empty() { return; }
    let Some(access) = workspace.read().clone() else {
        notice.set("Armazenamento indisponível.".into());
        return;
    };
    let mut record = production_settings.read().iter()
        .find(|v| v.get("projectId").and_then(|x|x.as_str()) == Some(project_id.as_str()))
        .cloned()
        .unwrap_or_else(|| serde_json::json!({
            "id":project_id,"projectId":project_id,"mode":"hybrid","budgetLimit":null,
            "maxParallel":2,"maxRetries":1,"fallbackProviderId":"","simultaneousProviderIds":[],
            "sceneProviderIds":{},"visualBible":{},
            "visualContinuity":{"visualMemoryEnabled":false,"sceneContinuityEnabled":false,
                "preserveFace":true,"preserveBodyAndWardrobe":true,"preserveLocations":true,
                "preserveLightingAndPalette":true,"preserveTemporalContinuity":true,"usePreviousSceneLastFrame":true},
            "enhancements":{"frameInterpolation":false,"interpolationTargetFps":30,
                "upscaling":false,"upscalingTarget":"1080p","qualityAudit":false,
                "auditDeformations":true,"auditCharacterConsistency":true,"auditCorruptedFrames":true,
                "auditFlicker":true,"auditAudio":true,"socialAspectRatios":["16:9"]},
            "updatedAt":chrono::Utc::now().to_rfc3339()
        }));
    if let Some((section,key)) = path.split_once('.') {
        if !record.get(section).is_some_and(|v|v.is_object()) { record[section] = serde_json::json!({}); }
        record[section][key] = value;
    } else {
        record[path] = value;
    }
    record["updatedAt"] = serde_json::Value::String(chrono::Utc::now().to_rfc3339());
    spawn(async move {
        match access.save("production_settings",&record).await {
            Ok(()) => {
                let mut all = production_settings.write();
                if let Some(existing) = all.iter_mut().find(|v|v.get("id").and_then(|x|x.as_str())==record.get("id").and_then(|x|x.as_str())) {
                    *existing=record.clone();
                } else {
                    all.push(record.clone());
                }
                notice.set("Configuração de produção salva.".into());
            }
            Err(e) => notice.set(format!("Falha ao salvar configuração de produção: {e}")),
        }
    });
}

#[component]
fn MediaAssetRow(asset: serde_json::Value) -> Element {
    let name = asset.get("fileName").and_then(|v|v.as_str()).unwrap_or("Arquivo");
    let mime = asset.get("mimeType").and_then(|v|v.as_str()).unwrap_or("application/octet-stream");
    let size = asset.get("sizeBytes").and_then(|v|v.as_u64()).unwrap_or(0);
    let data = asset.get("dataBase64").and_then(|v|v.as_str()).unwrap_or("");
    let url = format!("data:{mime};base64,{data}");
    rsx! {
        article { class: "video-row",
            div { class: "video-thumb", "▧" }
            div { strong { "{name}" }, small { "{mime} · {size} bytes" } }
            if !data.is_empty() { a { href: "{url}", target: "_blank", "Abrir arquivo" } }
        }
    }
}

#[component]
fn Stat(label: String, value: usize) -> Element {
    rsx! { div { class: "stat-card", span { "{label}" }, strong { "{value:02}" }, small { "neste estúdio" } } }
}
#[component]
fn EmptyState(title: String, action: String, onclick: EventHandler<MouseEvent>) -> Element {
    rsx! { div { class: "empty-state", div { class: "empty-icon", "🎬" }, h3 { "{title}" }, button { class: "primary-button", onclick: move |e| onclick.call(e), "+ {action}" } } }
}
#[component]
fn PageHeading(title: String, subtitle: String) -> Element {
    rsx! { div { class: "page-title", div { h1 { "{title}" }, p { "{subtitle}" } } } }
}
#[component]
fn WorkflowCard(title: String, description: String) -> Element {
    rsx! { div { class: "workflow-card", div { "✧" }, strong { "{title}" }, p { "{description}" } } }
}
#[component]
fn SummaryCard(title: String, detail: String, onclick: EventHandler<MouseEvent>) -> Element {
    rsx! { button { class: "summary-panel", onclick: move |e| onclick.call(e), strong { "{title}" }, span { "{detail}" }, "›" } }
}
#[component]
fn SettingCard(title: String, description: String, detail: String) -> Element {
    rsx! { div { class: "settings-card", div { class: "settings-icon", "◈" }, h3 { "{title}" }, p { "{description}" }, span { class: "setting-value", "{detail}" } } }
}

#[cfg(not(target_arch = "wasm32"))]
async fn diagnose_comfy(url: String) -> anyhow::Result<serde_json::Value> {
    let base = url.trim_end_matches('/');
    let client = reqwest::Client::new();
    let (system,nodes,queue) = tokio::try_join!(
        client.get(format!("{base}/system_stats")).send(),
        client.get(format!("{base}/object_info")).send(),
        client.get(format!("{base}/queue")).send()
    )?;
    let system: serde_json::Value = system.error_for_status()?.json().await?;
    let nodes: serde_json::Value = nodes.error_for_status()?.json().await?;
    let queue: serde_json::Value = queue.error_for_status()?.json().await?;
    let device_name = system.pointer("/devices/0/name").and_then(|v|v.as_str())
        .or_else(||system.pointer("/system/device_name").and_then(|v|v.as_str())).unwrap_or("Não informado");
    Ok(serde_json::json!({
        "device_name":device_name,
        "vram_total":system.pointer("/devices/0/vram_total").and_then(|v|v.as_u64()).unwrap_or(0),
        "node_count":nodes.as_object().map(|v|v.len()).unwrap_or(0),
        "queue_running":queue.get("queue_running").and_then(|v|v.as_array()).map(|v|v.len()).unwrap_or(0),
        "queue_pending":queue.get("queue_pending").and_then(|v|v.as_array()).map(|v|v.len()).unwrap_or(0)
    }))
}

#[cfg(target_arch = "wasm32")]
async fn diagnose_comfy(url: String) -> anyhow::Result<serde_json::Value> {
    let origin = web_sys::window().ok_or_else(||anyhow::anyhow!("Janela do navegador indisponível"))?.location().origin()
        .map_err(|_|anyhow::anyhow!("Origem Web indisponível"))?;
    let endpoint = format!("{origin}/api/comfy/diagnostics?base_url={}",urlencoding::encode(&url));
    let response = reqwest::Client::new().get(endpoint).send().await?;
    let status = response.status();
    let body: serde_json::Value = response.json().await?;
    if !status.is_success() { anyhow::bail!("Backend Web retornou HTTP {status} ao diagnosticar ComfyUI"); }
    Ok(body)
}

#[cfg(not(target_arch = "wasm32"))]
async fn get_comfy_job_status(url: String, job_id: String) -> anyhow::Result<serde_json::Value> {
    use crate::services::providers::{ComfyUiNodeMappings, ComfyUiProvider, VideoProvider};
    let provider = ComfyUiProvider::new(url, serde_json::json!({}), ComfyUiNodeMappings::default());
    let job = provider.status(&job_id).await?;
    Ok(serde_json::json!({"job_id":job.provider_job_id,"status":job.status,"output_url":job.output_url}))
}

#[cfg(target_arch = "wasm32")]
async fn get_comfy_job_status(url: String, job_id: String) -> anyhow::Result<serde_json::Value> {
    let origin = web_sys::window().ok_or_else(||anyhow::anyhow!("Janela do navegador indisponível"))?.location().origin()
        .map_err(|_|anyhow::anyhow!("Origem Web indisponível"))?;
    let endpoint = format!("{origin}/api/comfy/status/{}?base_url={}",urlencoding::encode(&job_id),urlencoding::encode(&url));
    let response = reqwest::Client::new().get(endpoint).send().await?;
    let status = response.status();
    let body: serde_json::Value = response.json().await?;
    if !status.is_success() { anyhow::bail!("Backend Web retornou HTTP {status}"); }
    Ok(body)
}

#[cfg(not(target_arch = "wasm32"))]
async fn submit_comfy_job(
    url: String, workflow: serde_json::Value, prompt: String, negative_prompt: String,
    seed: Option<u64>, width: u32, height: u32, frames: Option<u32>, image: String,
    prompt_node: String, prompt_input: String, negative_node: String, negative_input: String,
    seed_node: String, seed_input: String, frames_node: String, frames_input: String,
    image_node: String, image_input: String, width_node: String, width_input: String,
    height_node: String, height_input: String,
) -> anyhow::Result<(String, String)> {
    use crate::services::providers::{ComfyUiNodeMappings, ComfyUiProvider, NodeInput, ProviderRequest, VideoProvider};
    let mapping = |node: String, input: String| if node.trim().is_empty() { None } else { Some(NodeInput { node_id: node, input }) };
    let provider = ComfyUiProvider::new(url, workflow, ComfyUiNodeMappings {
        prompt: mapping(prompt_node, prompt_input),
        negative_prompt: mapping(negative_node, negative_input),
        seed: mapping(seed_node, seed_input),
        frames: mapping(frames_node, frames_input),
        image: mapping(image_node, image_input),
        width: mapping(width_node, width_input),
        height: mapping(height_node, height_input),
        ..Default::default()
    });
    let request = ProviderRequest {
        prompt, model: None,
        negative_prompt: if negative_prompt.trim().is_empty() { None } else { Some(negative_prompt) },
        seed,
        reference_images: if image.is_empty() { Vec::new() } else { vec![image] },
        width: Some(width), height: Some(height), frames,
    };
    let job = provider.submit(request).await?;
    Ok((job.provider_job_id, job.status))
}

#[cfg(target_arch = "wasm32")]
async fn submit_comfy_job(
    url: String, workflow: serde_json::Value, prompt: String, negative_prompt: String,
    seed: Option<u64>, width: u32, height: u32, frames: Option<u32>, image: String,
    prompt_node: String, prompt_input: String, negative_node: String, negative_input: String,
    seed_node: String, seed_input: String, frames_node: String, frames_input: String,
    image_node: String, image_input: String, width_node: String, width_input: String,
    height_node: String, height_input: String,
) -> anyhow::Result<(String, String)> {
    let origin = web_sys::window()
        .ok_or_else(|| anyhow::anyhow!("Janela do navegador indisponível"))?
        .location().origin()
        .map_err(|_| anyhow::anyhow!("Não foi possível identificar a origem da aplicação Web"))?;
    let endpoint = format!("{origin}/api/comfy/submit");
    let body = serde_json::json!({
        "base_url":url,"workflow":workflow,"prompt":prompt,"negative_prompt":if negative_prompt.trim().is_empty(){None}else{Some(negative_prompt)},
        "seed":seed,"width":width,"height":height,"frames":frames,
        "image":if image.is_empty() { serde_json::Value::Null } else { serde_json::Value::String(image) },
        "prompt_node":prompt_node,"prompt_input":prompt_input,
        "negative_node":negative_node,"negative_input":negative_input,
        "seed_node":seed_node,"seed_input":seed_input,
        "frames_node":frames_node,"frames_input":frames_input,
        "image_node":image_node,"image_input":image_input,
        "width_node":width_node,"width_input":width_input,
        "height_node":height_node,"height_input":height_input
    });
    let response = reqwest::Client::new().post(endpoint).json(&body).send().await
        .map_err(|e| anyhow::anyhow!("Falha ao chamar o backend Web: {e}"))?;
    let status = response.status();
    let payload: serde_json::Value = response.json().await
        .map_err(|e| anyhow::anyhow!("Resposta inválida do backend Web: {e}"))?;
    if !status.is_success() {
        anyhow::bail!("Backend Web recusou a execução (HTTP {status}): {}", payload.get("error").and_then(|v|v.as_str()).unwrap_or("verifique autenticação e conexão ComfyUI"));
    }
    let job_id = payload.get("job_id").and_then(|v|v.as_str())
        .ok_or_else(|| anyhow::anyhow!("Backend Web não retornou o identificador do job"))?;
    Ok((job_id.to_owned(), payload.get("status").and_then(|v|v.as_str()).unwrap_or("queued").to_owned()))
}
