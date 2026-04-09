# thru Examples

Reference assets for task-memory workflows and profile configuration.

## Included

| Path | Purpose |
|------|---------|
| [repo-context-switching](repo-context-switching/) | Switch a coding task across Cursor, Claude, ChatGPT |
| [coding-workflow](coding-workflow/) | End-to-end coding task memory flow |
| [debugging-workflow](debugging-workflow/) | End-to-end debugging and review flow |
| [research-workflow](research-workflow/) | End-to-end research memory flow |
| [profiles/coding.toml](profiles/coding.toml) | Default coding-oriented config bundle |
| [profiles/research.toml](profiles/research.toml) | Research-oriented thresholds and rendering style |
| [profiles/planning.toml](profiles/planning.toml) | Planning-oriented render/output behavior |
| [simple-handoff](simple-handoff/) | Legacy handoff example assets |
| [coding-session](coding-session/) | Legacy coding session example assets |
| [research-session](research-session/) | Legacy research example assets |

## Use a profile example

```bash
thru init oauth-flow --profile coding
mkdir -p .thru/profiles
cp examples/profiles/coding.toml .thru/profiles/coding.toml
thru render --target claude
```
