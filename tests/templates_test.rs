use prompt_engineer::types::{AgentSpec, InputField, ToolSpec, ToolArg, OutputSchema, ExamplePair, Style, Safety};

fn sample_spec() -> AgentSpec {
    AgentSpec {
        name: "Test Agent".into(),
        description: Some("desc".into()),
        goals: vec!["g1".into(), "g2".into()],
        inputs: vec![InputField { name: "a".into(), r#type: Some("string".into()), description: Some("A".into())}],
        tools: vec![ToolSpec { name: "t1".into(), purpose: "p".into(), args: vec![ToolArg { name: "x".into(), r#type: "string".into(), description: None, required: true }], examples: vec![] }],
        constraints: vec!["c1".into()],
        style: Some(Style{ tone: Some("professional".into()), verbosity: None, formatting: None }),
        safety: Some(Safety{ rules: vec!["sr".into()], red_lines: vec!["rl".into()] }),
        eval: None,
        output_schema: Some(OutputSchema::Bullets { bullets: vec!["b1".into()] }),
        examples: vec![ExamplePair { input: "i".into(), output: "o".into() }],
    }
}

#[test]
fn render_contains_sections() {
    let spec = sample_spec();
    let arts = prompt_engineer::templates::render(&spec, prompt_engineer::templates::Strategy::Strict, true);
    assert!(arts.system_prompt.contains("Goals:"));
    assert!(arts.system_prompt.contains("Tools:"));
    assert!(arts.assistant_policy.contains("Quality Checklist"));
    assert!(arts.user_template.contains("Output Format:"));
}

#[test]
fn user_template_has_quality_gates() {
    let spec = sample_spec();
    let arts = prompt_engineer::templates::render(&spec, prompt_engineer::templates::Strategy::Strict, false);
    assert!(arts.user_template.contains("Quality Gates:"));
}
