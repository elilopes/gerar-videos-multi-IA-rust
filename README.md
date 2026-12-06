# MultiAI Film Studio — Rust

Port independente do projeto [gerar-videos-multi-IA](https://github.com/elilopes/gerar-videos-multi-IA), com implementação Rust e interface Dioxus.

> **Estado da migração:** a fundação de domínio e persistência está criada. O adaptador ComfyUI agora envia workflows pelo endpoint `/prompt` e consulta jobs em `/history/{prompt_id}`. Ainda não há paridade funcional completa com o sistema React original.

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
- Adaptador ComfyUI nativo: envio de workflow API, mapeamento configurável de nós para prompt/imagem/dimensões, leitura de `prompt_id`, polling do histórico e extração do primeiro arquivo de saída retornado pelo servidor.
- Testes unitários do catálogo e da transformação de workflow.

### Limitações atuais do adaptador ComfyUI

- A imagem de referência precisa estar previamente disponível para o workflow/servidor ComfyUI; o upload multipart ainda não foi portado.
- Captura automática do último frame de vídeos, encadeamento de cenas e mapeamento de áudio ainda não foram concluídos.
- A URL de saída representa o primeiro arquivo retornado no histórico; a biblioteca de mídia e download persistente ainda precisam ser integrados.
- Os demais provedores listados no catálogo não estão conectados. Nenhum saldo de crédito é inventado ou exibido como real.

## Funcionalidades ainda a portar

1. Interface completa do estúdio e navegação entre projetos, conversas e mídias.
2. Personagens, referências visuais e bíblia visual na interface.
3. Storyboard e orquestração multi-provedor.
4. Resoluções 240p, 480p, 720p, 1080p, 1440p e 4K e qualidades Baixa, Padrão, Alta e Ultra na geração.
5. Cofre de credenciais, consultas oficiais de créditos e histórico de vídeos por projeto.
6. Upload de imagens para ComfyUI, captura de frames, continuidade automática e pipeline de produção.
7. Inicializadores de duplo clique para Windows, Linux e macOS.

## Requisitos

Rust stable e Cargo. Para Web, target `wasm32-unknown-unknown`. Para Desktop, dependências nativas exigidas pelo Dioxus Desktop.

## Fonte de referência

O projeto React original permanece intacto em https://github.com/elilopes/gerar-videos-multi-IA. Este repositório é o destino Rust.
