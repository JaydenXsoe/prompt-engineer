use prompt_engineer::{handoff, templates::Strategy, types::AgentSpec};

fn main() {
    // Minimal AgentSpec (JSON) parsed into struct
    let spec_json = serde_json::json!({
        "name":"Payments API",
        "description":"Validate responses against schema and constraints",
        "goals":["Validate OpenAPI compliance","Flag safety issues"],
        "inputs":[{"name":"api_response","type":"json","description":"raw response"}],
        "tools":[],
        "constraints":["No PII"],
        "output_schema":{"bullets":["Result: pass|fail","Errors: list","Notes: optional"]}
    });
    let spec: AgentSpec = serde_json::from_value(spec_json).expect("valid spec");

    // Library-first handoff: returns artifacts + role assignment JSON without writing files
    let (artifacts, role_json) = handoff::handoff_in_memory(
        &spec,
        handoff::RoleType::Validator,
        Strategy::Strict,
        true,                   // with_tools
        Some("proj_123"),       // project_id
        Some("task_456"),       // task_id
        Some("Spec Compliance"),// focus
        None,                   // job title override
    );

    // Use in your orchestrator: emit assign event with role_json; pass artifacts to worker
    println!("role: {}", serde_json::to_string_pretty(&role_json).unwrap());
    println!("system:\n{}", artifacts.system_prompt);
}

