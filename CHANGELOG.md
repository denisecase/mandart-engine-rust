# Changelog

<!-- markdownlint-disable MD024 -->

All notable changes to this project will be documented in this file.

The format is based on **[Keep a Changelog](https://keepachangelog.com/en/1.1.0/)**
and this project adheres to **[Semantic Versioning](https://semver.org/spec/v2.0.0.html)**.

---

## [Unreleased]

---

## [0.1.0] - 2026-11-28

### Added

---

## Notes on Versioning and Releases

- We use **SemVer**:
  - **MAJOR** - breaking changes
  - **MINOR** - backward-compatible additions
  - **PATCH** - fixes, documentation, tooling
- Versions are driven by git tags.
- Tag `vX.Y.Z` to release.

## Release Procedure

Follow these steps when creating a new release.

### Task 1. Update release metadata

1. Update `CHANGELOG.md`: move from unreleased, add entry, update links
2. Update version in `Cargo.toml`.
3. Update version in `mandart-cli/Cargo.toml`.
4. Update version in `mandart-core/Cargo.toml`.
5. Update version in `mandart-wasm/Cargo.toml`.

### Task 2. Validate

Install or update Node.js as needed.
Run in **PowerShell**:

```pwsh
nvm list
nvm list available
nvm install 24.22.3
nvm use 24.22.3
node --version
npm --version
```

Run in **Windows Git Bash**:

```bash
node --version
node -p "process.versions.uv"
which node
where.exe node

cargo generate-lockfile
./2_install_deps.sh

cargo fmt --all
cargo clippy --fix --allow-dirty

./3_build_and_test.sh
./4_run.sh
./5_release_wasm.sh
```

### Task 3. Commit, push, tag

```shell
git add -A
git commit -m "Prepare X.Y.Z"
git push -u origin main
```

Verify actions run on GitHub. After success:

```shell
git tag vX.Y.Z -m "X.Y.Z"
git push origin vX.Y.Z
```

## Only As Needed (delete a tag)

```shell
git tag -d vX.Z.Y
git push origin :refs/tags/vX.Z.Y
```

## Links

[Unreleased]: https://github.com/denisecase/mandart-engine-rust/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/denisecase/mandart-engine-rust/releases/tag/v0.1.0

<!-- markdownlint-enable MD024 -->
