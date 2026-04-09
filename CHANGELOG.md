# Changelog

All notable changes to thru are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Initial release
- Infrastructure-quality docs: ENGINEERING_STANDARDS, CODE_OF_CONDUCT, RELEASING, ROADMAP
- Build and development section in README
- Test vector documentation (fixtures/README.md)
- Golden test for render output (minimal-with-atom.claude.golden)
- Fuzz target for JSON parsing (fuzz/fuzz_targets/fuzz_parse_json.rs)
- Comprehensive doc comments on public API (types, modules, functions)
- rust-version = "1.70" in workspace
- thru-core: manifest, atoms, objects, validation, delta apply, profiles, pack (CBOR), signatures
- thru-cli: init, extract, validate, render, pack
- JSON schemas for manifest and object
- Test vectors (valid/invalid fixtures)
- Property tests (proptest)
- Criterion benchmarks
- Unknown object kinds and atom types preserved
- Documentation: SPEC, ARCHITECTURE, IMPLEMENTER_GUIDE, THREAT_MODEL, CONTRIBUTING, SECURITY, GOVERNANCE

### Security

- No telemetry or network calls in core
- Threat model documented

## [0.1.0] - TBD

First stable release.

---

Categories: Added, Changed, Deprecated, Removed, Fixed, Security
