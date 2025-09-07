use crate::{templates, types::{AgentSpec, PromptArtifacts}};
use serde_json::Value as JsonValue;
use std::path::Path;
use time::OffsetDateTime;

#[derive(Copy, Clone, Debug)]
pub enum RoleType { Planner, Extractor, Classifier, Generator, Validator, Router, ToolCaller, Summarizer }

pub fn make_job_title(role: RoleType, project: &str, focus: Option<&str>) -> String {
    let role_str = match role {
        RoleType::Planner => "Planner",
        RoleType::Extractor => "Extractor",
        RoleType::Classifier => "Classifier",
        RoleType::Generator => "Generator",
        RoleType::Validator => "Validator",
        RoleType::Router => "Router",
        RoleType::ToolCaller => "Tool-Caller",
        RoleType::Summarizer => "Summarizer",
    };
    match focus {
        Some(f) if !f.is_empty() => format!("{} — {} / {}", role_str, project, f),
        _ => format!("{} — {}", role_str, project),
    }
}

pub fn build_role_assignment_value(
    spec: &AgentSpec,
    _artifacts: &PromptArtifacts,
    out_dir: &Path,
    role: RoleType,
    job_title: &str,
    project_id: Option<&str>,
    task_id: Option<&str>,
    strategy: templates::Strategy,
    with_tools: bool,
) -> JsonValue {
    let inputs: Vec<JsonValue> = spec.inputs.iter().map(|i| serde_json::json!({
        "name": i.name,
        "type": i.r#type,
        "description": i.description,
    })).collect();
    let tools: Vec<JsonValue> = spec.tools.iter().map(|t| serde_json::json!({
        "name": t.name,
        "purpose": t.purpose,
        "args": t.args.iter().map(|a| serde_json::json!({
            "name": a.name,
            "type": a.r#type,
            "description": a.description,
            "required": a.required,
        })).collect::<Vec<_>>()
    })).collect();
    let output_schema = match &spec.output_schema {
        Some(crate::types::OutputSchema::JsonSchema { json_schema }) => serde_json::json!({"json_schema": json_schema}),
        Some(crate::types::OutputSchema::Bullets { bullets }) => serde_json::json!({"bullets": bullets}),
        None => JsonValue::Null,
    };
    let safety = match &spec.safety {
        Some(s) => serde_json::json!({"rules": s.rules, "red_lines": s.red_lines}),
        None => serde_json::json!({"rules": [], "red_lines": []}),
    };
    let created_at = OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339).unwrap_or_else(|_| "".into());
    let generator = format!("prompt-engineer@{}", env!("CARGO_PKG_VERSION"));
    let strat = format!("{:?}", strategy);
    let role_type = match role {
        RoleType::Planner => "Planner",
        RoleType::Extractor => "Extractor",
        RoleType::Classifier => "Classifier",
        RoleType::Generator => "Generator",
        RoleType::Validator => "Validator",
        RoleType::Router => "Router",
        RoleType::ToolCaller => "ToolCaller",
        RoleType::Summarizer => "Summarizer",
    };
    serde_json::json!({
        "version": "1",
        "project_id": project_id,
        "task_id": task_id,
        "role_type": role_type,
        "job_title": job_title,
        "purpose": spec.description.as_deref().unwrap_or_else(|| spec.goals.get(0).map(|s| s.as_str()).unwrap_or("")),
        "spec": {
            "inputs": inputs,
            "tools": tools,
            "constraints": spec.constraints,
            "safety": safety,
            "output_schema": output_schema,
        },
        "artifacts": {
            "system": out_dir.join("system.txt").to_string_lossy(),
            "assistant": out_dir.join("assistant.txt").to_string_lossy(),
            "user": out_dir.join("user.txt").to_string_lossy(),
            "meta": out_dir.join("meta.json").to_string_lossy(),
        },
        "provenance": {
            "generator": generator,
            "strategy": strat,
            "with_tools": with_tools,
            "created_at": created_at,
        }
    })
}

pub fn handoff_in_memory(
    spec: &AgentSpec,
    role: RoleType,
    strategy: templates::Strategy,
    with_tools: bool,
    project_id: Option<&str>,
    task_id: Option<&str>,
    focus: Option<&str>,
    job_title_override: Option<&str>,
) -> (PromptArtifacts, JsonValue) {
    let artifacts = crate::agent::render(spec, strategy, with_tools).expect("render should not fail");
    let title = job_title_override
        .map(|s| s.to_string())
        .unwrap_or_else(|| make_job_title(role, &spec.name, focus));
    // Use "." for artifact paths to keep relative references symbolic when not writing files.
    let role_json = build_role_assignment_value(
        spec,
        &artifacts,
        std::path::Path::new("."),
        role,
        &title,
        project_id,
        task_id,
        strategy,
        with_tools,
    );
    (artifacts, role_json)
}
