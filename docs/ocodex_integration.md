# ocodex Integration

## Overview
This project uses `/usr/local/bin/ocodex` as an external runner to evaluate prompts on test cases. The adapter executes the binary as a subprocess, passing the prompt and inputs, and collects outputs for scoring.

## Assumed CLI Contract
- Path: `/usr/local/bin/ocodex`
- Example usage (assumed):
  - `ocodex run --prompt path/to/prompt.txt --input path/to/input.json`
  - `ocodex run --prompt path/to/prompt.txt --input path/to/input.json --backend ollama --model gpt-oss:20b`
  - Returns exit code 0 on success; writes model output to stdout; errors to stderr.

Path resolution order to locate `ocodex`:
1. `./ocodex/codex-rs/target/release/ocodex`
2. `./ocodex/codex-rs/target/debug/ocodex`
3. `./ocodex/codex-rs/ocodex`
4. `$OCODEX_BIN`
5. `/usr/local/bin/ocodex`
6. `ocodex` via PATH

The adapter is defensive:
- Allows custom args via passthrough flags and backend/model routing.
- Captures stdout/stderr for parsing.

## Failure Handling
- If ocodex is not present, commands fail with a clear message and hint to install.
- Non-zero exit codes are surfaced with stderr for debugging.
- Timeouts can be configured per run.

## Security & Safety
- Inputs are treated as untrusted; avoid shell interpolation; pass arguments directly.
- Logs redact large outputs when requested; configurable.
