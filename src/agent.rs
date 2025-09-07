use anyhow::Result;
use crate::templates::{self, Strategy};
use crate::types::{AgentSpec, PromptArtifacts};
use crate::validate;
use serde_json::json;

pub fn render(spec: &AgentSpec, strategy: Strategy, with_tools: bool) -> Result<PromptArtifacts> {
    let mut art = templates::render(spec, strategy, with_tools);
    let val = validate::validate_spec(spec);
    // Merge validation into metadata
    let mut meta_obj = match art.metadata {
        serde_json::Value::Object(map) => map,
        _ => serde_json::Map::new(),
    };
    meta_obj.insert("validation".into(), json!(val));
    art.metadata = serde_json::Value::Object(meta_obj);
    Ok(art)
}
