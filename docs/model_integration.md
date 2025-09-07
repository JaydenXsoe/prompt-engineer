# Model Integration & Cross-Reference

## Execution Model
- ocodex is the base agent for all agentic processes.
- All targets (Ollama/local and cloud) are selected via ocodex flags `--backend <name> --model <id>`.
- This project does not call other SDKs directly; it only executes ocodex.

All runners implement a unified `Runner` trait:
- `backend()` → string id
- `model()` → model id
- `run(prompt, input)` → returns stdout/stderr/status

## Cross-Reference
- Use `crossref --models "ollama:gpt-oss:20b,ollama:mistral,openai:gpt-5"` to execute via ocodex across multiple targets.
- Aggregates per-model outputs and computes a simple consensus hint (e.g., shared JSON keys).
- Outputs JSON with `results` and `summary`.

## Configuration
- ocodex is required. Resolution order:
  1. `./ocodex/codex-rs/target/release/ocodex`
  2. `./ocodex/codex-rs/target/debug/ocodex`
  3. `./ocodex/codex-rs/ocodex`
  4. `$OCODEX_BIN`
  5. `/usr/local/bin/ocodex`
  6. `ocodex` on PATH
- If ocodex delegates to local or cloud models, ensure ocodex is configured accordingly.
