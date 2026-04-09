# Releasing

How to cut a thru release.

## Prerequisites

- Clean `main` branch
- All tests passing
- Changelog updated

## Steps

1. **Update version** in `Cargo.toml` (workspace and crates):
   ```bash
   # Bump version in crates/thru-core/Cargo.toml and crates/thru-cli/Cargo.toml
   ```

2. **Update CHANGELOG.md** — Move Unreleased items to new version section; add date.

3. **Commit and tag**:
   ```bash
   git add -A
   git commit -m "Release v0.1.0"
   git tag -s v0.1.0 -m "Release v0.1.0"
   git push origin main --tags
   ```

4. **Create GitHub release** — Copy changelog section; attach artifacts if built in CI.

5. **Publish to crates.io** (when ready):
   ```bash
   cargo publish -p thru-core
   cargo publish -p thru-cli
   ```

## Version policy

- **Semver** — Major for breaking changes; minor for features; patch for fixes
- **Rust MSRV** — Document in README; bump in minor releases if needed
- **Spec** — Spec version (`thru/1.0`) independent of crate version; document compatibility

## Checksums

If publishing binaries, publish SHA256 checksums with release artifacts.
