use crate::{agent, handoff, templates, types::AgentSpec};
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiRequest {
    pub action: String,
    #[serde(default)]
    pub spec: Option<serde_json::Value>,
    #[serde(default)]
    pub spec_text: Option<String>,
    #[serde(default)]
    pub spec_path: Option<String>,
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub project_id: Option<String>,
    #[serde(default)]
    pub task_id: Option<String>,
    #[serde(default)]
    pub focus: Option<String>,
    #[serde(default)]
    pub job_title: Option<String>,
    #[serde(default)]
    pub style: Option<String>,
    #[serde(default)]
    pub with_tools: Option<bool>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artifacts: Option<serde_json::Value>,
}

pub fn handle_api_request(s: &str) -> serde_json::Value {
    match serde_json::from_str::<ApiRequest>(s) {
        Ok(req) => match req.action.as_str() {
            "handoff" => api_handoff(req),
            "design" => api_design(req),
            "critique" => api_critique(req),
            "preassess" => api_preassess(req),
            other => serde_json::to_value(ApiResponse { ok: false, error: Some(format!("unsupported action: {}", other)), role: None, artifacts: None }).unwrap(),
        },
        Err(e) => serde_json::to_value(ApiResponse { ok: false, error: Some(format!("invalid json: {}", e)), role: None, artifacts: None }).unwrap(),
    }
}

fn parse_style(s: Option<&str>) -> templates::Strategy {
    match s.unwrap_or("strict").to_ascii_lowercase().as_str() {
        "strict" => templates::Strategy::Strict,
        "collab" | "collaborative" => templates::Strategy::Collab,
        "terse" => templates::Strategy::Terse,
        "verbose" => templates::Strategy::Verbose,
        _ => templates::Strategy::Strict,
    }
}

fn parse_role(s: Option<&str>) -> Option<handoff::RoleType> {
    let r = s?.to_ascii_lowercase();
    let rt = match r.as_str() {
        "planner" => handoff::RoleType::Planner,
        "extractor" => handoff::RoleType::Extractor,
        "classifier" => handoff::RoleType::Classifier,
        "generator" => handoff::RoleType::Generator,
        "validator" => handoff::RoleType::Validator,
        "router" => handoff::RoleType::Router,
        "toolcaller" | "tool-caller" | "tool_caller" => handoff::RoleType::ToolCaller,
        "summarizer" => handoff::RoleType::Summarizer,
        _ => return None,
    };
    Some(rt)
}

fn parse_spec_from_req(req: &ApiRequest) -> Result<AgentSpec> {
    if let Some(v) = &req.spec { return Ok(serde_json::from_value(v.clone())?); }
    if let Some(text) = &req.spec_text {
        let trimmed = text.trim_start();
        if trimmed.starts_with('{') || trimmed.starts_with('[') { Ok(serde_json::from_str(trimmed)?) } else { Ok(serde_yaml::from_str(trimmed)?) }
    } else if let Some(path) = &req.spec_path { 
        let s = std::fs::read_to_string(path)?;
        if path.ends_with(".json") { Ok(serde_json::from_str(&s)?) } else { Ok(serde_yaml::from_str(&s)?) }
    } else {
        Err(anyhow!("missing spec/specText/specPath"))
    }
}

fn api_handoff(req: ApiRequest) -> serde_json::Value {
    let role = match parse_role(req.role.as_deref()) { Some(r) => r, None => return serde_json::to_value(ApiResponse { ok: false, error: Some("missing or invalid role".into()), role: None, artifacts: None }).unwrap() };
    let with_tools = req.with_tools.unwrap_or(true);
    let strategy = parse_style(req.style.as_deref());
    match parse_spec_from_req(&req).and_then(|spec| {
        let artifacts = agent::render(&spec, strategy, with_tools)?;
        let title = req.job_title.unwrap_or_else(|| handoff::make_job_title(role, &spec.name, req.focus.as_deref()));
        let role_json = handoff::build_role_assignment_value(&spec, &artifacts, std::path::Path::new("."), role, &title, req.project_id.as_deref(), req.task_id.as_deref(), strategy, with_tools);
        let artifacts_json = serde_json::json!({
            "system": artifacts.system_prompt,
            "assistant": artifacts.assistant_policy,
            "user": artifacts.user_template,
            "meta": artifacts.metadata,
        });
        Ok(serde_json::to_value(ApiResponse { ok: true, error: None, role: Some(role_json), artifacts: Some(artifacts_json) }).unwrap())
    }) {
        Ok(v) => v,
        Err(e) => serde_json::to_value(ApiResponse { ok: false, error: Some(e.to_string()), role: None, artifacts: None }).unwrap(),
    }
}

fn api_design(req: ApiRequest) -> serde_json::Value {
    let with_tools = req.with_tools.unwrap_or(true);
    let strategy = parse_style(req.style.as_deref());
    match parse_spec_from_req(&req).and_then(|spec| {
        let artifacts = crate::agent::render(&spec, strategy, with_tools)?;
        let artifacts_json = serde_json::json!({
            "system": artifacts.system_prompt,
            "assistant": artifacts.assistant_policy,
            "user": artifacts.user_template,
            "meta": artifacts.metadata,
        });
        Ok(serde_json::to_value(ApiResponse { ok: true, error: None, role: None, artifacts: Some(artifacts_json) }).unwrap())
    }) {
        Ok(v) => v,
        Err(e) => serde_json::to_value(ApiResponse { ok: false, error: Some(e.to_string()), role: None, artifacts: None }).unwrap(),
    }
}

fn api_critique(req: ApiRequest) -> serde_json::Value {
    // Expect artifacts in req.spec as an object with system/assistant/user
    let v = match req.spec {
        Some(v) => v,
        None => return serde_json::json!({"ok": false, "error": "missing spec with artifacts"}),
    };
    let sys = v.get("system").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let asst = v.get("assistant").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let usr = v.get("user").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let arts = crate::types::PromptArtifacts { system_prompt: sys, assistant_policy: asst, user_template: usr, metadata: serde_json::json!({"source":"api"}) };
    let report = crate::critique::critique(&arts);
    serde_json::json!({"ok": true, "report": report})
}

fn api_preassess(req: ApiRequest) -> serde_json::Value {
    let title = match req.spec_text.or_else(|| req.spec_path.clone()) {
        Some(s) => s, None => "Untitled Agent".to_string()
    };
    // If req.spec contains an AgentSpec, pass it through; else None
    let spec: Option<AgentSpec> = req.spec.and_then(|v| serde_json::from_value(v).ok());
    let report = crate::preassess::run_preassessment(&title, spec.as_ref());
    serde_json::json!({"ok": true, "report": report})
}
