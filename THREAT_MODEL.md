# Threat Model

This document describes security considerations for the thru implementation.

## Scope

- State file parsing (JSON)
- Candidate harvesting from model responses
- Provider API calls (HTTP)
- API key management
- Local workspace (.thru/) integrity

## Trust assumptions

- **Local-first**: All state lives on disk in .thru/. No mandatory remote services.
- **Provider responses may be adversarial**: Model responses are untrusted input for harvesting.
- **API keys are user-managed**: thru reads keys from environment variables, never stores them.
- **No secrets in core**: thru-core and thru-store handle no API keys or credentials.

## Threat categories

### 1. Malicious model responses

| Threat | Mitigation |
|--------|-------------|
| Response designed to inject misleading state items | Confidence scoring filters low-quality candidates; manual pin/drop for correction |
| Response designed to overwrite existing decisions | Promotion requires high confidence threshold; duplicates are deduplicated |
| Extremely large response causing memory issues | Consumer responsibility; responses are stored as individual files |
| Response containing executable content | Responses are stored as plain text; never executed |

### 2. API key exposure

| Threat | Mitigation |
|--------|-------------|
| API keys stored in .thru/ directory | Keys are NEVER stored; read from environment variables only |
| API keys logged to console | Keys are not printed; only response text and token counts shown |
| API keys leaked in response records | Response records contain provider name, not API key |

### 3. Local state tampering

| Threat | Mitigation |
|--------|-------------|
| state.json manually edited to inject items | Operations log provides audit trail; state can be reconstructed from log |
| ops.log truncated or corrupted | Append-only design; corruption detectable by incomplete lines |
| candidates.jsonl manipulated | Provenance tracking links candidates to source responses |
| .thru/ directory accessible to other users | Standard file permissions; user responsibility |

### 4. Provider API risks

| Threat | Mitigation |
|--------|-------------|
| Man-in-the-middle on API calls | All provider APIs use HTTPS |
| Provider returns unexpected format | Structured parsing with explicit error handling |
| Provider rate limiting / billing abuse | User responsibility; thru makes one request per `thru ask` |
| Provider data retention of task state | Task frame is sent as system prompt; user should review provider privacy policy |

### 5. Harvesting manipulation

| Threat | Mitigation |
|--------|-------------|
| Cue words gamed to force high-confidence candidates | Confidence scoring uses multiple signals; manual review via `thru candidates` |
| Reinforcement gaming (same text repeated) | Similarity check uses word overlap threshold |
| Candidate explosion (many low-quality items) | Minimum confidence threshold for storage; expiration for old low-confidence items |

## Out of scope

- Authentication and authorization for .thru/ directory
- Encryption at rest (user responsibility)
- Provider-side data retention policies
- Network security beyond HTTPS for API calls
- Secure deletion of response records

## Recommendations for users

1. **Protect your API keys** -- Use environment variables, not config files
2. **Review candidates** -- Use `thru candidates` to inspect before pinning
3. **Audit operations** -- Use `thru log` to review state changes
4. **Secure .thru/** -- Apply appropriate file permissions for sensitive projects
5. **Review provider policies** -- Task state is sent to providers; understand their data handling
