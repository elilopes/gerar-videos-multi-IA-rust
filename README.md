# MultiAI Film Studio — Rust

Port independente do projeto [gerar-videos-multi-IA](https://github.com/elilopes/gerar-videos-multi-IA), com implementação Rust e interface Dioxus.

> **Estado da migração:** fundação e arquitetura documentadas. Este repositório não declara paridade funcional com o sistema React original até que cada módulo seja portado e validado.

## Objetivos

- Substituir React/TypeScript por Dioxus para Web e Desktop.
- Implementar serviços, integrações e processamento em Rust.
- Persistir projetos, conversas, personagens, cenas, vídeos e configurações em SQLite.
- Preservar memória visual e continuidade entre cenas como opções independentes por projeto.
- Manter integrações reais com provedores e ComfyUI, sem simular saldos, execuções ou arquivos gerados.

## Arquitetura de destino

| Área | Tecnologia |
|---|---|
| UI Web/Desktop | Dioxus |
| Runtime assíncrono | Tokio |
| API local | Axum |
| Persistência | SQLite + SQLx |
| HTTP | Reqwest |
| Segredos desktop | Keyring do sistema operacional |
| Serialização | Serde |
| Geração local | Adaptadores ComfyUI e provedores |

## Funcionalidades a portar

1. Projetos como raiz de conversas e mídias.
2. Personagens, referências visuais e bíblia visual.
3. Memória visual opcional por projeto.
4. Continuidade opcional entre cenas, usando o último frame da cena anterior.
5. Storyboard e orquestração multi-provedor.
6. Resoluções 240p, 480p, 720p, 1080p, 1440p e 4K e qualidades Baixa, Padrão, Alta e Ultra.
7. Cofre de credenciais, consultas oficiais de créditos e histórico de vídeos.
8. Workflows ComfyUI, uploads de imagens, polling e captura de frames.
9. Inicializadores de duplo clique para Windows, Linux e macOS.

## Requisitos

Rust stable e Cargo. Para Web, target `wasm32-unknown-unknown` e Dioxus CLI. Para Desktop, dependências nativas exigidas pelo Dioxus Desktop.

## Fonte de referência

O projeto React original permanece intacto em https://github.com/elilopes/gerar-videos-multi-IA. Este repositório é o destino Rust.
