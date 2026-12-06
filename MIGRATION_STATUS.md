# React → Rust migration status

This document distinguishes implemented persistence/UI flows from provider capabilities that are still unavailable.

## Implemented in the Rust UI

- Project creation with title, genre, description and project reference image.
- Scene creation with synopsis and character associations.
- Character creation with visual description and reference image, plus a project viewer showing linked scenes and videos.
- Conversation creation, persisted message history and conversation timestamps.
- Video drafts with scene, resolution, quality, duration, variants, audio mode, source image and character associations.
- Project media import with an 8 MB per-file limit.
- Production planner settings: production mode, budget limit, concurrency, retries, fallback/simultaneous provider IDs, visual bible, visual continuity and enhancement preferences.
- Provider endpoint/model metadata configuration with secrets stored in the Desktop OS keyring or the Web API host keyring. Secret API keys are never written to SQLite or browser storage.
- ComfyUI workflow JSON, node mappings for prompt/negative prompt/seed/frames/image/width/height, reference-image upload, project/scene association, real submission, diagnostics, job status refresh and video-history synchronization.

## Shared persistence

WorkspaceService is the application boundary used by both builds.

- Desktop uses SQLite through SqliteWorkspaceStore.
- Web uses HttpWorkspaceStore against the same-origin Rust API.
- The API supports password login, HttpOnly session cookies, CRUD records and ComfyUI submission/status/diagnostics.
- Persisted entity types include projects, scenes, characters, conversations, messages, videos, production settings, provider metadata, ComfyUI settings/runs and media assets.

## Capabilities not yet at React parity

- Provider secrets are stored through the platform keyring. The Web API host must have an available OS keyring/Secret Service; headless deployments without one cannot save provider keys.
- Provider execution adapters other than ComfyUI remain unavailable. OpenAI, Gemini, Claude, Veo, Kling, Runway, ElevenLabs, MiniMax and Hugging Face are not reported as connected.
- Automatic credit/balance queries are not implemented for those providers; the UI must not invent credit values.
- Chat history persists, but sending a message does not yet invoke a real LLM response.
- Frame interpolation, upscaling and quality audit preferences persist, but those post-processing pipelines are not implemented by this migration yet.
- Media is currently stored as Base64 JSON in SQLite (8 MB per file); production-scale media storage should move to a binary/object-storage adapter.
- The current ComfyUI job accepts one reference image per run; separate character-reference and previous-scene-frame image mappings are not yet ported.
- Existing React Dexie/IndexedDB data is not automatically imported into the Rust SQLite workspace.
- Full browser/Desktop manual interaction tests and provider-backed generation tests still require a running deployment with ComfyUI and credentials.

## CI

The GitHub Actions workflow checks the WASM target, the native Dioxus Desktop target, the headless API server and native tests. A passing compile check does not replace an end-to-end run against a live ComfyUI server.
