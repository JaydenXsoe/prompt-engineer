use prompt_engineer::types::PromptArtifacts;

#[test]
fn critique_detects_missing_sections() {
    let art = PromptArtifacts { system_prompt: "You are X".into(), assistant_policy: "Policy".into(), user_template: "User".into(), metadata: serde_json::json!({}) };
    let r = prompt_engineer::critique::critique(&art);
    assert!(!r.issues.is_empty());
}

