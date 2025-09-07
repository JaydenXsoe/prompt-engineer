# API Mode Usage

Use the JSON API for direct orchestrator ↔ prompt-engineer communication without writing to disk.

- Request format: see `docs/examples/api_handoff_request.json`.
- Run:

```
cat docs/examples/api_handoff_request.json | prompt-engineer api > /tmp/pe_api_response.json
```

- Response fields:
- `ok`: boolean
- `role`: Role Assignment JSON (see `docs/gigafactory_integration.md`)
- `artifacts`: inline `system|assistant|user|meta`

To use YAML spec inline, set `specText` instead of `spec` and include the YAML string.
