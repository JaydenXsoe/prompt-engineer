use serde::{Deserialize, Serialize};
use crate::types::AgentSpec;
use anyhow::Result;
use std::io::{self, Write};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreassessmentReport {
    pub title: String,
    pub objectives: Vec<String>,
    pub domain_knowledge: Vec<String>,
    pub required_datapoints: Vec<String>,
    pub constraints: Vec<String>,
    pub safety: Vec<String>,
    pub stakeholders: Vec<String>,
    pub success_metrics: Vec<String>,
    pub unknowns: Vec<String>,
    pub clarifying_questions: Vec<String>,
    pub suggested_tools: Vec<String>,
    pub user_inputs: Option<serde_json::Value>,
}

pub fn run_preassessment(title: &str, spec: Option<&AgentSpec>) -> PreassessmentReport {
    let mut objectives = vec![format!("Deliver on the overarching goal of '{}'.", title)];
    let mut constraints = vec!["Avoid hallucinations; state uncertainties.".into(), "Adhere to formatting and output schema.".into()];
    let mut safety = vec!["Exclude personal/sensitive data.".into(), "Respect domain-specific red lines.".into()];
    let mut domain_knowledge = vec!["Relevant domain guidelines and best practices.".into()];
    let mut required_datapoints = vec!["Explicit task description".into(), "Input formats and schemas".into(), "Tool availability and access".into(), "Constraints and policies".into(), "Evaluation criteria and success metrics".into()];
    let mut stakeholders = vec!["Prompt engineer", "Developer", "Reviewer"].into_iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let mut success_metrics = vec!["Meets output schema", "Passes test cases", "Minimal ambiguity", "Safety compliance"].into_iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let mut unknowns = vec!["Model target(s) and capabilities", "Latency and cost constraints", "Context window limits"].into_iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let mut clarifying_questions = vec![
        "What concrete inputs are guaranteed?",
        "Which tools/functions must be supported?",
        "What constraints/safety rules are mandatory?",
        "What output schema is required?",
        "What examples define correctness?",
    ].into_iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let mut suggested_tools = vec!["Schema validation", "Tool/function stubs", "Evaluation runner"].into_iter().map(|s| s.to_string()).collect::<Vec<_>>();

    if let Some(s) = spec {
        for g in &s.goals { objectives.push(g.clone()); }
        for c in &s.constraints { constraints.push(c.clone()); }
        if let Some(sa) = &s.safety { for r in &sa.rules { safety.push(r.clone()); } }
        for t in &s.tools { suggested_tools.push(format!("tool:{}", t.name)); }
        if let Some(out) = &s.output_schema { required_datapoints.push(format!("Output schema present: {:?}", out)); }
    }

    PreassessmentReport { title: title.to_string(), objectives, domain_knowledge, required_datapoints, constraints, safety, stakeholders, success_metrics, unknowns, clarifying_questions, suggested_tools, user_inputs: None }
}

pub fn interactive_collect(report: &PreassessmentReport) -> Result<serde_json::Value> {
    let mut map = serde_json::Map::new();
    println!("Pre-assessment interactive Q&A. Provide inputs or leave blank.");
    for q in &report.clarifying_questions {
        print!("{} ", q);
        io::stdout().flush()?;
        let mut buf = String::new();
        io::stdin().read_line(&mut buf)?;
        map.insert(q.clone(), serde_json::Value::String(buf.trim().to_string()));
    }
    Ok(serde_json::Value::Object(map))
}

pub fn read_answers(path: &std::path::Path) -> Result<serde_json::Value> {
    let s = std::fs::read_to_string(path)?;
    let v: serde_json::Value = serde_json::from_str(&s)?;
    Ok(v)
}

