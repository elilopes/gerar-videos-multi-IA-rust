use dioxus::prelude::*;

#[component]
pub fn App() -> Element {
    rsx! {
        main { class: "shell",
            header {
                h1 { "MultiAI Film Studio" }
                p { "Edição Rust — Web e Desktop" }
            }
            section { class: "notice",
                h2 { "Fundação Rust inicializada" }
                p { "A interface React será portada por módulos. As integrações ainda não migradas permanecem indisponíveis; nenhuma geração fictícia será apresentada." }
            }
            section {
                h2 { "Módulos da plataforma" }
                ul {
                    li { "Projetos e persistência SQLite" }
                    li { "Personagens e memória visual opcional" }
                    li { "Continuidade opcional entre cenas" }
                    li { "Provedores de geração e ComfyUI — em migração" }
                    li { "Histórico de vídeos e créditos — em migração" }
                }
            }
        }
    }
}
