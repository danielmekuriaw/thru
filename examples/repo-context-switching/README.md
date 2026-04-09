# Repo Context Switching Example

Demonstrates the **repo-centered portability** use case: set up `thru` once in a repo, work across Cursor / Claude / ChatGPT, and export portable reasoning memory when switching tools.

## Flow

```bash
thru init oauth-flow --profile coding
thru add goal "Implement OAuth PKCE flow for public clients"

# Use Cursor / Claude / ChatGPT externally...
# When you get a useful response, ingest it:
thru paste cursor
# or
thru paste claude
# or
thru ingest response.txt --source gpt

# When switching to another tool, export what changed:
thru export --delta
# Paste the output into the next tool.
```

## Sample responses

| File | Simulated source |
|------|------------------|
| [sample-cursor-response.txt](sample-cursor-response.txt) | Cursor chat output |
| [sample-claude-response.txt](sample-claude-response.txt) | Claude response |

## Expected outputs

After ingesting the sample responses and running export:

- [expected-export.txt](expected-export.txt) — Full handoff export
- [expected-export-delta.txt](expected-export-delta.txt) — Delta export (what changed since last handoff)
- [expected-reasoning.txt](expected-reasoning.txt) — Reasoning graph

## Run the example

```bash
cd /path/to/your/repo
thru init oauth-flow --profile coding
thru add goal "Implement OAuth PKCE flow for public clients"
thru ingest examples/repo-context-switching/sample-cursor-response.txt --source cursor
thru ingest examples/repo-context-switching/sample-claude-response.txt --source claude
thru export
thru export --delta
thru reasoning
```

## Commands

| Command | Purpose |
|---------|---------|
| `thru export` | Full portable context |
| `thru export --delta` | Only what changed (recommended when switching tools) |
| `thru export --delta --copy` | Copy to clipboard (macOS) |
| `thru export --delta --json` | Machine-readable delta |
