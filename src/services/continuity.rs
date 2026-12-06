use anyhow::{bail, Result};
use crate::domain::models::{Character, Scene, VisualContinuitySettings};

/// Produces only the conditioning material explicitly enabled by the project.
/// No image is fabricated: paths/data URLs must originate from persisted assets.
pub fn build_visual_memory_context(
    settings: &VisualContinuitySettings,
    character: Option<&Character>,
) -> Result<Option<String>> {
    if !settings.visual_memory_enabled { return Ok(None); }
    let character = character.ok_or_else(|| anyhow::anyhow!(
        "Memória visual ativada: selecione um personagem para esta cena."
    ))?;
    if (settings.preserve_face || settings.preserve_body_and_wardrobe)
        && character.reference_image.as_deref().unwrap_or_default().is_empty()
    {
        bail!("Memória visual ativada: o personagem precisa de uma imagem de referência.");
    }
    let mut context = format!("Identidade visual de {}: {}", character.name, character.visual_identity);
    if settings.preserve_body_and_wardrobe {
        context.push_str("\nPreservar corpo, proporções e figurino da referência.");
    }
    if settings.preserve_face {
        context.push_str("\nPreservar identidade facial da referência.");
    }
    Ok(Some(context))
}

/// Resolves the prior scene frame only when scene continuity is enabled.
/// Missing frames are explicit errors rather than silently substituting a fake image.
pub fn previous_scene_frame<'a>(
    settings: &VisualContinuitySettings,
    previous_scene: Option<&'a Scene>,
) -> Result<Option<&'a str>> {
    if !settings.scene_continuity_enabled || !settings.use_previous_scene_last_frame {
        return Ok(None);
    }
    let previous = previous_scene.ok_or_else(|| anyhow::anyhow!(
        "A primeira cena não possui cena anterior para continuidade."
    ))?;
    let frame = previous.last_frame_image.as_deref()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| anyhow::anyhow!(
            "A cena anterior ainda não possui último frame capturado."
        ))?;
    Ok(Some(frame))
}
