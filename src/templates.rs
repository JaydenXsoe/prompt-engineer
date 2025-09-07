use crate::types::{AgentSpec, PromptArtifacts};
use serde_json::json;

#[derive(Copy, Clone, Debug)]
pub enum Strategy { Strict, Collab, Terse, Verbose }

pub fn render(spec: &AgentSpec, strategy: Strategy, with_tools: bool) -> PromptArtifacts {
    let system = render_system(spec, strategy, with_tools);
    let assistant = render_assistant_policy(spec, strategy);
    let user = render_user_template(spec, strategy);
    let metadata = json!({
        "name": spec.name,
        "strategy": format!("{:?}", strategy),
        "with_tools": with_tools,
    });
    PromptArtifacts { system_prompt: system, assistant_policy: assistant, user_template: user, metadata }
}

fn render_system(spec: &AgentSpec, strategy: Strategy, with_tools: bool) -> String {
    let mut out = String::new();
    out.push_str(&format!("You are {}.\n", spec.name));
    if let Some(desc) = &spec.description { out.push_str(&format!("{}\n\n", desc)); }
    out.push_str("Goals:\n");
    for g in &spec.goals { out.push_str(&format!("- {}\n", g)); }
    out.push('\n');
    if !spec.constraints.is_empty() { out.push_str("Constraints:\n"); for c in &spec.constraints { out.push_str(&format!("- {}\n", c)); } out.push('\n'); }
    if let Some(style) = &spec.style {
        out.push_str("Style:\n");
        if let Some(t) = &style.tone { out.push_str(&format!("- Tone: {}\n", t)); }
        if let Some(v) = &style.verbosity { out.push_str(&format!("- Verbosity: {}\n", v)); }
        if let Some(f) = &style.formatting { out.push_str(&format!("- Formatting: {}\n", f)); }
        out.push('\n');
    }
    if let Some(safety) = &spec.safety {
        if !safety.rules.is_empty() {
            out.push_str("Safety Rules:\n");
            for r in &safety.rules { out.push_str(&format!("- {}\n", r)); }
        }
        if !safety.red_lines.is_empty() {
            out.push_str("Red Lines:\n");
            for r in &safety.red_lines { out.push_str(&format!("- DO NOT: {}\n", r)); }
        }
        out.push('\n');
    }
    if with_tools && !spec.tools.is_empty() {
        out.push_str("Tools:\n");
        for t in &spec.tools {
            out.push_str(&format!("- {}: {}\n", t.name, t.purpose));
            for a in &t.args { out.push_str(&format!("  - arg {} ({}): {}{}\n", a.name, a.r#type, a.description.clone().unwrap_or_default(), if a.required { " [required]" } else { "" })); }
        }
        out.push('\n');
    }
    match strategy {
        Strategy::Strict => out.push_str("Follow the checklist precisely. If information is missing, ask concise clarifying questions before proceeding.\n"),
        Strategy::Collab => out.push_str("Collaborate proactively. Propose assumptions and confirm before finalizing.\n"),
        Strategy::Terse => out.push_str("Be concise. Use minimal words while fully complying.\n"),
        Strategy::Verbose => out.push_str("Explain reasoning briefly, then provide the final structured answer.\n"),
    }
    out
}

fn render_assistant_policy(spec: &AgentSpec, _strategy: Strategy) -> String {
    let mut out = String::new();
    out.push_str("Assistant Policy (Quality Checklist):\n");
    out.push_str("- Address all goals.\n");
    if !spec.inputs.is_empty() { out.push_str("- Use each input exactly as specified.\n"); }
    if spec.output_schema.is_some() { out.push_str("- Match the requested output schema exactly.\n"); }
    out.push_str("- State assumptions or ask for missing details.\n");
    out.push_str("- Identify and list required datapoints to achieve stated goals.\n");
    out.push_str("- Do not include disallowed content.\n");
    out.push_str("- Keep formatting deterministic and parseable.\n");
    out
}

fn render_user_template(spec: &AgentSpec, _strategy: Strategy) -> String {
    let mut out = String::new();
    out.push_str("Task:\n");
    out.push_str("<<INSTRUCTIONS>> Provide the best possible answer given the inputs.\n\n");
    if !spec.inputs.is_empty() {
        out.push_str("Inputs:\n");
        for f in &spec.inputs { out.push_str(&format!("- {}: <{}>\n", f.name, f.description.clone().unwrap_or_else(|| f.r#type.clone().unwrap_or_else(|| "value".into())))); }
        out.push('\n');
    }
    if let Some(out_schema) = &spec.output_schema {
        out.push_str("Output Format:\n");
        match out_schema {
            crate::types::OutputSchema::JsonSchema { json_schema } => {
                out.push_str("Return a JSON conforming to this schema:\n");
                out.push_str(json_schema);
                out.push('\n');
            }
            crate::types::OutputSchema::Bullets { bullets } => {
                for b in bullets { out.push_str(&format!("- {}\n", b)); }
            }
        }
    }
    out.push_str("\nQuality Gates:\n- List required datapoints you used and any missing ones as 'Missing Datapoints'.\n- If critical datapoints are missing, ask concise clarifying questions before finalizing.\n");
    if !spec.examples.is_empty() {
        out.push_str("\nExamples:\n");
        for ex in &spec.examples { out.push_str(&format!("- Input: {}\n  Output: {}\n", ex.input, ex.output)); }
    }
    out
}
