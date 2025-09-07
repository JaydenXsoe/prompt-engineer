# Examples

- `spec_example.yaml`: Base spec (see `templates/spec_example.yaml`).
- `cases/`: Example ocodex input cases for evaluation.

Usage snippets:
- Generate prompts: `prompt-engineer design -s templates/spec_example.yaml -o out/ --emit-meta`
- Critique prompts: `prompt-engineer critique --system out/system.txt --assistant out/assistant.txt --user out/user.txt`
- Run a case via ocodex: `prompt-engineer run --prompt out/system.txt --input docs/examples/cases/case1.json`
