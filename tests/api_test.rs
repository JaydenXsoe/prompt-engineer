use prompt_engineer::api::handle_api_request;

#[test]
fn api_handoff_minimal_spec_ok() {
    let req = serde_json::json!({
        "action": "handoff",
        "role": "Validator",
        "spec": {
            "name": "Test Project",
            "goals": ["Validate outputs"],
            "inputs": [],
            "tools": [],
            "constraints": []
        },
        "focus": "Spec Compliance"
    });
    let res_v = handle_api_request(&req.to_string());
    let ok = res_v.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
    assert!(ok, "api should return ok");
    let role_title = res_v.get("role").and_then(|r| r.get("job_title")).and_then(|t| t.as_str()).unwrap_or("");
    assert!(role_title.contains("Validator — Test Project"));
    let sys = res_v.get("artifacts").and_then(|a| a.get("system")).and_then(|t| t.as_str()).unwrap_or("");
    assert!(sys.contains("You are Test Project"));
}

#[test]
fn api_design_and_critique_ok() {
    // design
    let spec = serde_json::json!({"name":"Doc Agent","goals":["Summarize"],"inputs":[],"tools":[],"constraints":[]});
    let design_req = serde_json::json!({"action":"design","spec": spec});
    let design_res = handle_api_request(&design_req.to_string());
    assert!(design_res.get("ok").and_then(|v| v.as_bool()).unwrap_or(false));
    let sys = design_res.get("artifacts").and_then(|a| a.get("system")).and_then(|t| t.as_str()).unwrap_or("");
    assert!(sys.contains("You are Doc Agent"));

    // critique minimal artifacts
    let crit_req = serde_json::json!({"action":"critique","spec": {"system": sys, "assistant": "Assistant Policy", "user": "User"}});
    let crit_res = handle_api_request(&crit_req.to_string());
    assert!(crit_res.get("ok").and_then(|v| v.as_bool()).unwrap_or(false));
    assert!(crit_res.get("report").is_some());
}
