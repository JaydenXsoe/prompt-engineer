# Integration with ocodex-orchestrator

This guide shows three ways to use Prompt Engineer from the orchestrator: Library (preferred), IPC (process), and File.

## 1) Library (Preferred)
Add dependency in `ocodex-orchestrator/Cargo.toml`:

```
prompt-engineer = { path = "../../../prompt-engineer" }
```

Code sketch:
```
use prompt_engineer::{types::AgentSpec, templates::Strategy, handoff};

let spec: AgentSpec = serde_json::from_value(spec_json)?;
let (artifacts, role_json) = handoff::handoff_in_memory(
    &spec,
    handoff::RoleType::Validator,
    Strategy::Strict,
    true,
    Some("proj_123"),
    Some("task_456"),
    Some("Spec Compliance"),
    None,
);
// Emit assign with role_json; provide artifacts.system_prompt etc. to worker
```

See `examples/orch_inproc.rs` in this repo.

PR helper
- A ready-to-apply patch is provided at `docs/patches/ocodex_orchestrator_pe_integration.diff` to add a small integration module and dependency in `ocodex-orchestrator`.
- Apply from the `ocodex-labs/ocodex/codex-rs/ocodex-orchestrator` repo root:

```
git apply ../../../../prompt-engineer/docs/patches/ocodex_orchestrator_pe_integration.diff
```

## 2) IPC (Process)
Send a JSON request on stdin to `prompt-engineer api` and parse JSON response from stdout.

```
let req = serde_json::json!({
  "action":"handoff","role":"Validator","projectId":"proj_123","taskId":"task_456",
  "focus":"Spec Compliance","style":"strict","withTools":true, "spec": spec_json
});
let mut child = std::process::Command::new("prompt-engineer")
  .arg("api").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
child.stdin.as_mut().unwrap().write_all(req.to_string().as_bytes())?;
let out = child.wait_with_output()?;
let resp: serde_json::Value = serde_json::from_slice(&out.stdout)?;
```

See `examples/orch_ipc.rs` and `docs/examples/api_handoff_request.json`.

## 3) File (Handoff)
Write artifacts and role.json to disk for the orchestrator to ingest.

```
prompt-engineer handoff \
  --spec spec.yaml \
  --out runs/task_456/roles/validator \
  --role Validator \
  --project-id proj_123 \
  --task-id task_456 \
  --focus "Spec Compliance" \
  --emit-meta
```

## Notes
- Role titles follow `{Role} — {Project Title}{Optional: " / " + Focus}`. Orchestrator may add seniority prefixes by policy.
- Library mode is fastest and avoids shelling; IPC mode is flexible for polyglot orchestrators; File mode is simplest to wire initially.
- See `docs/gigafactory_integration.md` and `docs/role_cards.md` for payload schema and title rules.
