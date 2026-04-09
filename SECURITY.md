# Security Policy

## Supported versions

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |

## Reporting a vulnerability

**Do not** open a public issue for security vulnerabilities.

1. **Open** a [GitHub Security Advisory](https://docs.github.com/en/code-security/security-advisories) for this repository, or email the repository maintainers privately if that path is not available.
2. **Describe** the issue, steps to reproduce, and impact.
3. **Expect** acknowledgment within 48 hours and a fix timeline within 90 days for critical issues.

## Security practices

- **No telemetry** in the core library. No hidden network calls.
- **Deterministic** parsing and serialization. No provider/LLM calls in core.
- **Minimal dependencies** with regular updates via Dependabot.
- **Scope** — thru is local-only by design: no cloud sync or mandatory network in the primary path.

## Security advisories

Security advisories will be published via [GitHub Security Advisories](https://github.com/YOUR_ORG/thru/security/advisories) when applicable.
