# MultiAI Film Studio — Rust

Port independente do projeto [gerar-videos-multi-IA](https://github.com/elilopes/gerar-videos-multi-IA), com implementação Rust e interface Dioxus.

> **Estado da migração:** a interface Dioxus inicial já cobre as principais áreas do estúdio e o adaptador ComfyUI aceita upload multipart de imagens de referência. A paridade funcional completa com o sistema React original ainda não foi atingida.

## Objetivos

- Substituir React/TypeScript por Dioxus para Web e Desktop.
- Implementar serviços, integrações e processamento em Rust.
- Persistir projetos, conversas, personagens, cenas, vídeos e configurações em SQLite.
- Preservar memória visual e continuidade entre cenas como opções independentes por projeto.
- Manter integrações reais com provedores e ComfyUI, sem simular saldos, execuções ou arquivos gerados.

## Arquitetura

| Área | Tecnologia |
|---|---|
| UI Web/Desktop | Dioxus |
| Runtime assíncrono | Tokio |
| API local | Axum |
| Persistência | SQLite + SQLx |
| HTTP | Reqwest |
| Serialização | Serde |
| Geração local | Adaptadores de provedores e ComfyUI |

## Migração já realizada

- Modelos de domínio para projetos, personagens, cenas e configurações de continuidade.
- Persistência SQLite e migration inicial.
- Memória visual e continuidade entre cenas com validações explícitas.
- Catálogo de provedores migrado de `src/lib/providers.ts`; serviços sem adaptador real continuam marcados como `planned`.
- Adaptador ComfyUI nativo: upload multipart em `/upload/image`, envio de workflow API em `/prompt`, mapeamento configurável de nós para prompt/imagem/dimensões, leitura de `prompt_id`, polling do histórico e extração do primeiro arquivo de saída retornado pelo servidor.
- Primeira portabilidade da interface React para Dioxus: navegação do estúdio, visão geral, projetos, storyboard, personagens, conversas, vídeos, provedores, configurações e tela de integração ComfyUI.
- CSS original do estúdio copiado para `assets/styles.css` e aplicado à interface Dioxus.
- Testes unitários do catálogo e da transformação de workflow.

### Limitações atuais do adaptador ComfyUI

- O envio de referência multipart aceita Data URL base64 e arquivos locais selecionados na interface Desktop; limite de 8 MB por imagem. A imagem é enviada antes do workflow e o nome retornado pelo ComfyUI é injetado no nó configurado.
- Captura automática do último frame de vídeos, encadeamento de cenas e mapeamento de áudio ainda não foram concluídos.
- A URL de saída representa o primeiro arquivo retornado no histórico; a biblioteca de mídia e download persistente ainda precisam ser integrados.
- Os demais provedores listados no catálogo não estão conectados. Nenhum saldo de crédito é inventado ou exibido como real.

## Funcionalidades ainda a portar

1. Persistência SQLite integrada a todos os formulários e telas Dioxus; a interface atual ainda mantém os novos registros em estado de sessão.
2. Paridade de todos os componentes e fluxos do React, incluindo configurações avançadas, modais e visualizadores.
3. Personagens, referências visuais e bíblia visual persistidas na interface.
4. Storyboard e orquestração multi-provedor.
5. Resoluções 240p, 480p, 720p, 1080p, 1440p e 4K e qualidades Baixa, Padrão, Alta e Ultra na geração.
6. Cofre de credenciais, consultas oficiais de créditos e histórico de vídeos por projeto.
7. Captura automática de frames, continuidade automática e pipeline de produção.
8. Inicializadores de duplo clique para Windows, Linux e macOS.

## Requisitos

Rust stable e Cargo. Para Web, target `wasm32-unknown-unknown`. Para Desktop, dependências nativas exigidas pelo Dioxus Desktop.

## Fonte de referência

O projeto React original permanece intacto em https://github.com/elilopes/gerar-videos-multi-IA. Este repositório é o destino Rust.


## Shared Desktop and Web workspace access

The Dioxus UI uses one application service contract for both targets:

- Desktop: \`SqliteWorkspaceStore\` writes to the local SQLite database.
- Web: \`HttpWorkspaceStore\` sends same-origin requests to the Rust workspace API.
- \`WorkspaceService\` applies the same entity allowlist and record validation before either adapter is called.

### Run the Web API

Set a private session signing value (at least 32 characters) and a workspace login password (at least 12 characters). Use HTTPS in production.

Linux/macOS:

\`\`\`bash
export MULTIAI_API_SESSION="$(openssl rand -hex 32)"
export MULTIAI_LOGIN_PASSWORD="replace-with-a-long-unique-password"
export MULTIAI_API_ADDRESS="0.0.0.0:8787"
export DATABASE_URL="sqlite://multiai-film-studio.db"
cargo run --no-default-features --features desktop --bin workspace_api
\`\`\`

PowerShell:

\`\`\`powershell
$env:MULTIAI_API_SESSION = [Convert]::ToHexString([Security.Cryptography.RandomNumberGenerator]::GetBytes(32))
$env:MULTIAI_LOGIN_PASSWORD = "replace-with-a-long-unique-password"
$env:MULTIAI_API_ADDRESS = "0.0.0.0:8787"
$env:DATABASE_URL = "sqlite://multiai-film-studio.db"
cargo run --no-default-features --bin workspace_api
\`\`\`

The Web client signs in at \`/api/session\`. The API sets an \`HttpOnly\`, \`SameSite=Strict\`, \`Secure\` session cookie. For local HTTP-only development, set \`MULTIAI_COOKIE_SECURE=false\`; never use that setting on a public deployment. Put the API behind a TLS reverse proxy and restrict access to the API port.

The Web ComfyUI workflow endpoints (\`/api/comfy/submit\` and \`/api/comfy/status/:job_id\`) execute from the Rust backend, avoiding browser CORS restrictions and preventing ComfyUI credentials from being compiled into WebAssembly. The configured ComfyUI URL must be reachable from the API host.

### Persistence scope

Projects, scenes, characters, conversations, messages, videos, media records, production settings, ComfyUI settings and ComfyUI run history use the shared workspace repository. Media uploads currently have an 8 MB per-file limit and are stored as Base64 JSON records; a dedicated binary/object-storage adapter remains a follow-up before large media libraries are recommended.
