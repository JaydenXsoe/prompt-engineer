# Roadmap

## Phase 1 (MVP)
- Spec parsing (YAML/JSON) and validation.
- Prompt rendering (strict strategy) → system/assistant/user.
- Heuristic critique (scores + suggestions).
- ocodex adapter with basic `run` and output capture.
- CLI: design, critique, run, scaffold, print.

## Phase 2
- Iterative improvement loop with fix application.
- Additional template strategies (collab, terse, verbose).
- Scoring plugins and schema validation of outputs.
- Report JSON and metadata emission.

## Phase 3
- Advanced evaluation orchestration (batch cases, parallel runs, timeouts).
- Pluggable runners beyond ocodex.
- Templating DSL for user-defined prompt templates.
- Library API for embedding in other Rust apps.

