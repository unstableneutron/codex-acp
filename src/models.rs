use std::sync::LazyLock;

use codex_protocol::config_types::ReasoningEffort;

#[derive(Clone, Debug)]
pub struct ModelPreset {
    pub id: String,
    pub model: String,
    pub effort: Option<ReasoningEffort>,
    pub name: String,
    pub description: Option<String>,
}

impl ModelPreset {
    pub fn new(model: &str, effort: Option<ReasoningEffort>, description: Option<String>) -> Self {
        let id = encode_model_identifier(model, effort);
        Self {
            id,
            model: model.to_string(),
            effort,
            name: friendly_model_name(model, effort),
            description,
        }
    }
}

static MODEL_PRESETS: LazyLock<Vec<ModelPreset>> = LazyLock::new(|| {
    vec![
        // GPT-5
        ModelPreset::new(
            "gpt-5",
            Some(ReasoningEffort::Minimal),
            Some(
                "Fastest responses with limited reasoning; ideal for lightweight tasks."
                    .to_string(),
            ),
        ),
        ModelPreset::new(
            "gpt-5",
            Some(ReasoningEffort::Low),
            Some("Balances speed with some reasoning for straightforward queries.".to_string()),
        ),
        ModelPreset::new(
            "gpt-5",
            Some(ReasoningEffort::Medium),
            Some("Default balance of depth and latency for general tasks.".to_string()),
        ),
        ModelPreset::new(
            "gpt-5",
            Some(ReasoningEffort::High),
            Some("Maximum reasoning depth for complex or ambiguous problems.".to_string()),
        ),
        // GPT-5 Codex
        ModelPreset::new(
            "gpt-5-codex",
            Some(ReasoningEffort::Low),
            Some("Codex low effort for quick coding tasks.".to_string()),
        ),
        ModelPreset::new(
            "gpt-5-codex",
            Some(ReasoningEffort::Medium),
            Some("Codex medium effort for balanced coding workflows.".to_string()),
        ),
        ModelPreset::new(
            "gpt-5-codex",
            Some(ReasoningEffort::High),
            Some("Codex high effort for complex coding work.".to_string()),
        ),
    ]
});

pub fn builtin_model_presets() -> Vec<ModelPreset> {
    MODEL_PRESETS.to_vec()
}

pub fn encode_model_identifier(model: &str, effort: Option<ReasoningEffort>) -> String {
    format!("{}:{}", model, effort_slug(effort))
}

pub fn effort_slug(effort: Option<ReasoningEffort>) -> &'static str {
    match effort {
        Some(ReasoningEffort::Minimal) => "minimal",
        Some(ReasoningEffort::Low) => "low",
        Some(ReasoningEffort::Medium) => "medium",
        Some(ReasoningEffort::High) => "high",
        None => "auto",
    }
}

pub fn friendly_model_label(model: &str) -> String {
    match model {
        "gpt-5" => "GPT-5".to_string(),
        "gpt-5-codex" => "GPT-5 Codex".to_string(),
        _ => model.to_string(),
    }
}

pub fn effort_display(effort: Option<ReasoningEffort>) -> &'static str {
    match effort {
        Some(ReasoningEffort::Minimal) => "minimal reasoning effort",
        Some(ReasoningEffort::Low) => "low reasoning effort",
        Some(ReasoningEffort::Medium) => "medium reasoning effort",
        Some(ReasoningEffort::High) => "high reasoning effort",
        None => "automatic reasoning effort",
    }
}

pub fn friendly_model_name(model: &str, effort: Option<ReasoningEffort>) -> String {
    format!(
        "{} · {}",
        friendly_model_label(model),
        effort_display(effort)
    )
}

pub fn parse_effort_slug(raw: &str) -> Option<Option<ReasoningEffort>> {
    match raw {
        "minimal" => Some(Some(ReasoningEffort::Minimal)),
        "low" => Some(Some(ReasoningEffort::Low)),
        "medium" => Some(Some(ReasoningEffort::Medium)),
        "high" => Some(Some(ReasoningEffort::High)),
        "auto" => Some(None),
        _ => None,
    }
}

fn parse_hyphenated_id(id: &str) -> Option<(String, Option<ReasoningEffort>)> {
    // Accept formats like: gpt-5-low, gpt-5-medium, gpt-5-high, gpt-5-codex-low, etc.
    if let Some((prefix, effort_str)) = id.rsplit_once('-') {
        match effort_str {
            "minimal" => Some((prefix.to_string(), Some(ReasoningEffort::Minimal))),
            "low" => Some((prefix.to_string(), Some(ReasoningEffort::Low))),
            "medium" => Some((prefix.to_string(), Some(ReasoningEffort::Medium))),
            "high" => Some((prefix.to_string(), Some(ReasoningEffort::High))),
            _ => None,
        }
    } else {
        None
    }
}

pub fn parse_model_identifier(id: &str) -> Option<(String, Option<ReasoningEffort>)> {
    // Match a known preset first
    if let Some(preset) = MODEL_PRESETS.iter().find(|p| p.id == id) {
        return Some((preset.model.clone(), preset.effort));
    }

    // Accept canonical model:effort form
    if let Some((model, effort)) = id.split_once(':')
        && let Some(eff) = parse_effort_slug(effort)
    {
        return Some((model.to_string(), eff));
    }

    // Accept legacy hyphenated forms like gpt-5-codex-low
    if let Some(pair) = parse_hyphenated_id(id) {
        return Some(pair);
    }

    // Treat raw model slugs as "auto"
    Some((id.to_string(), None))
}
