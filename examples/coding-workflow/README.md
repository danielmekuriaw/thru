# Coding Workflow Example

Goal: maintain memory while switching between coding-focused AI tools.

## Flow

```bash
thru init oauth-flow --profile coding
thru add goal "Implement OAuth PKCE login"
thru add constraint "No plaintext secrets in client code"

thru handoff --target generic > /tmp/handoff.txt
# paste into model/tool, copy response

pbpaste | thru ingest --source claude
thru continue
thru candidates
thru pin <candidate-id>
```

## Expected outcome

- decisions and risks harvested from model responses
- next-step continuity across Claude/Cursor/GPT
- reusable handoff with minimal repetition
