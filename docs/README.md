# Prompt Engineer (Rust) — Documentation Index

- research.md — Project scope, needs, and requirements
- architecture.md — Components, data flow, and pipelines
- functionality.md — CLI, features, design primitives
- prompt_design_handbook.md — Practices and checklists
- ocodex_integration.md — Assumptions and adapter behavior
- model_integration.md — Runners (Ollama, ocodex, cloud placeholders) and cross-ref
- roadmap.md — Phased delivery plan
- examples/ — Example spec and ocodex cases
 - gigafactory_integration.md — How this integrates with ocodex‑labs orchestrator
 - role_cards.md — Role card format and job title scheme

Quick start:
1. Design: `prompt-engineer design -s templates/spec_example.yaml -o out/ --emit-meta`
2. Critique: `prompt-engineer critique --system out/system.txt --assistant out/assistant.txt --user out/user.txt`
3. Run (ocodex): `prompt-engineer run --prompt out/system.txt --input docs/examples/cases/case1.json`
4. Iterate: `prompt-engineer iterate -s templates/spec_example.yaml -n 2 --run-cases docs/examples/cases/`
5. Pre‑assessment: `prompt-engineer preassess --title "My Agent" --interactive`
6. Cross‑reference: `prompt-engineer crossref --prompt out/system.txt --input docs/examples/cases/case1.json --models "ollama:gpt-oss:20b,openai:gpt-5"`
7. Handoff (for orchestrator): `prompt-engineer handoff --spec templates/spec_example.yaml --out out/ --role Validator --project-id proj_123 --task-id task_456 --focus "Spec Compliance" --stdout`
8. API (stdin→stdout): `echo '{"action":"handoff","role":"Validator","spec":{...}}' | prompt-engineer api`
9. Critique to file + thresholds: `prompt-engineer critique --system out/system.txt --assistant out/assistant.txt --user out/user.txt --out out/critique.json --min-clarity 8 --min-safety 7`
10. Iterate with cross‑ref: `prompt-engineer iterate -s templates/spec_example.yaml -n 2 --run-cases docs/examples/cases/ --crossref-models "ollama:gpt-oss:20b,openai:gpt-5"` (reports in `iterate_reports/round-N/`)
