use serde_json::json;
use std::io::Write;

fn main() {
    let req = json!({
        "action":"handoff",
        "role":"Validator",
        "projectId":"proj_123",
        "taskId":"task_456",
        "focus":"Spec Compliance",
        "style":"strict",
        "withTools":true,
        "spec":{
            "name":"Payments API",
            "goals":["Validate responses"],
            "inputs":[],
            "tools":[],
            "constraints":[]
        }
    });

    let mut child = std::process::Command::new("prompt-engineer")
        .arg("api")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("spawn prompt-engineer");
    child.stdin.as_mut().unwrap().write_all(req.to_string().as_bytes()).unwrap();
    let out = child.wait_with_output().expect("run prompt-engineer");
    let s = String::from_utf8_lossy(&out.stdout);
    println!("{}", s);
}

