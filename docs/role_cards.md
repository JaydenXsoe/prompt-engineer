# Role Cards & Titles

This doc defines the role card format and job title scheme used by Prompt Engineer when delegating work to agentic workers in the ocodex‑labs gigafactory.

## Title Scheme
- Base: `{Role} — {Project Title}{Optional: " / " + Focus}`
- Optional seniority (by orchestrator policy): `Lead|Senior|Principal` prefix.
- Inputs:
  - Role: taxonomy value.
  - Project Title: from pre‑assessment `title` or spec `name`.
  - Focus: optional derived from goals/constraints (e.g., "Spec Compliance").

## Role Card (Human‑Readable)
- Job Title
- Mission/Purpose
- Inputs (name, type, description)
- Tools (name, purpose, args schema, when to use)
- Constraints/Policies
- Safety (rules, red lines)
- Style (tone, verbosity, formatting)
- Output Schema (JSON schema or bullets)
- Quality Checklist
- Examples (few‑shots)

## RoleAssignment (Machine‑Readable JSON)
Minimal JSON object used for orchestrator `assign` payloads (see `docs/gigafactory_integration.md`).

Fields:
- `version`: schema version string
- `project_id?`, `task_id?`: set by orchestrator, echoed by Prompt Engineer if provided
- `role_type`: one of `Planner|Extractor|Classifier|Generator|Validator|Router|ToolCaller|Summarizer`
- `job_title`: generated via Title Scheme
- `purpose`: concise description of the worker’s mission
- `spec`: `{inputs[], tools[], constraints[], safety{}, output_schema{}}`
- `artifacts`: paths or URIs to `system|assistant|user|meta`
- `provenance`: generator/version/strategy/with_tools/created_at

Example:
```
{
  "version":"1",
  "role_type":"Planner",
  "job_title":"Planner — Project Phoenix / Decomposition",
  "purpose":"Decompose the request into ordered sub‑tasks and dependencies",
  "spec":{
    "inputs":[{"name":"request","type":"string"}],
    "tools":[{"name":"task_splitter","args":[{"name":"text","type":"string","required":true}]}],
    "constraints":["No destructive actions","Ask clarifying questions if goals missing"],
    "safety":{"rules":["No secrets"],"red_lines":["No credentials"]},
    "output_schema":{"bullets":["Plan: steps","Dependencies: mapping","Risks: items"]}
  },
  "artifacts":{
    "system":"./out/system.txt","assistant":"./out/assistant.txt","user":"./out/user.txt","meta":"./out/meta.json"
  },
  "provenance":{"generator":"prompt-engineer@0.1.0","strategy":"Strict","with_tools":true}
}
```

