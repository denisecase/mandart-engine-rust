# Changelog

<!-- markdownlint-disable MD024 -->

All notable changes to this project will be documented in this file.

The format is based on **[Keep a Changelog](https://keepachangelog.com/en/1.1.0/)**
and this project adheres to **[Semantic Versioning](https://semver.org/spec/v2.0.0.html)**.

---

## [Unreleased]

### Added

- CLI integration tests covering preview generation, exit codes,
  source preservation, supported interior color representations,
  overwrite protection, resource limits, and batch processing.
- Direct regression test for exclusive preview file creation.
- Security policy and private vulnerability reporting guidance.
- Dependabot monitoring for Cargo workspace dependencies.
- SBOM generation and comparison workflows and scripts.

### Changed

- Remove generated output files and operating system metadata
  from Git tracking.
- Remove duplicate Markdown lint configuration.

---

## [0.4.0] - 2026-11-30

### Added

- Native CLI preview generation from individual MandArt picture
  definitions.
- Aspect-ratio-preserving PNG previews with configurable dimensions
  and Lanczos3 downsampling.
- Preview generation resource safeguards and overwrite protection.
- Regression tests for preview dimensions and image preservation.
- Native CLI `--version` reporting for provenance records.

### Fixed

- Support both object-based and array-based MandArt interior color
  representations when loading picture definitions.
  In 129, the mandColor key is absent.
  In 3, the mandColor key is an object, with keys id, num, r, g, b and color, with color holding red, green, blue.
  In 4, the mandColor key is an array of three integers, all [0, 0, 0].
- Accepted zero color spacing and negative iteration offsets during preview
  validation so contributed definitions are not rejected.

---

## [0.3.0] - 2026-11-30

### Fixed

- Corrected mathematical coordinate and rotation conventions to match
  the original Swift MandArt implementation.

### Changed

- Synchronized workspace package versions.
- Clarified the historical rotation convention in ROTATION.md.

---

## [0.2.0] - 2026-11-28

### Added

- Native regression tests for empty and inconsistent color palettes.
- Geometry cache verification covering all ten mathematical shape parameters.
- Test-only instrumentation to count actual geometry computations.
- 28 WebAssembly tests verifying geometry computation, cache reuse,
  cache invalidation, and recoloring behavior.
- Verification that invalid palettes do not initiate mathematical computation.
- 17 deterministic fixtures for cross-target numerical agreement.
- Native reference image generator using the existing core computational pipeline.
- Reference image validation for dimensions, RGBA component counts,
  row-major representation, and opacity.
- Reproducible native RGBA reference results for subsequent WASM comparison.
- Apache License 2.0 for software source code and distributions.
- Copyright and attribution notices preserving the original MandArt heritage.
- Machine-readable software citation metadata using CITATION.cff.
- Package-specific README files for mandart-core, mandart-cli, and mandart-wasm.
- Cargo package metadata supporting independent crate distribution.
- Explicit Cargo package inclusion rules.
- Registry-compatible internal dependency version declarations.
- Reusable pre-release workflow with native reference artifact generation.
- Dedicated crates.io and Rust-to-WASM npm publication workflows.
- OIDC Trusted Publishing configuration in publication workflows.
- npm distribution packaging with explicit content and version verification.
- SHA-256 verification of npm publication artifacts.
- Reusable npm distribution packaging and verification script
  for local development and automated publication.

### Changed

- Simplified palette index wrapping using modulo arithmetic.
- Renamed the native CLI executable from main to mandart-cli.
- Distinguished software licensing from copyright retained
  for original MandArt artwork and artistic picture definitions.
- Expanded repository documentation for Rust, native CLI,
  JavaScript, and WebAssembly consumers.
- Separated GitHub Release publication from registry publication.
- Restricted elevated workflow permissions to registry publication jobs.

### Fixed

- Prevented an infinite loop when coloring with an empty palette.
- Preserved interior colors and image dimensions when native coloring
  encounters an invalid palette.
- Rejected empty and inconsistent palettes at the WASM image generation boundary.
- Corrected nested shell script invocation for cross-platform compatibility.
- Excluded unintended generated images from published Cargo packages.
- Replaced substring-based GitHub Pages hostname detection
  with exact hostname matching.

---

## [0.1.0] - 2026-11-28

### Added

- Initial Rust computational engine for MandArt fractal art.
- Cargo workspace with shared core, native CLI, and WebAssembly crates.
- Rust 2024 edition and locked workspace dependencies.
- Mandelbrot and generalized fractal calculations with configurable powers.
- Fractional iteration calculations with configurable magnification,
  center coordinates, rotation, and escape radius.
- Configurable color palettes, color spacing, and interior colors.
- Shared picture definition parsing for existing `.mandart` files.
- Row-major grid representation and reconstruction.
- CSV serialization and deserialization of iteration and color grids.
- PNG image generation and WebAssembly-compatible RGBA output.
- Precision-preserving iteration grid caching for responsive recoloring.
- Documented computational architecture and mathematical rotation conventions.
- Native integration and documentation tests.
- WebAssembly API and grid cache integration tests.
- Repeatable development, dependency auditing, verification, and release scripts.
- Strict formatting and Clippy verification.
- GitHub Actions workflows for pre-release verification, link checking,
  SBOM generation, and release publication.

---

## Notes on Versioning and Releases

- We use **SemVer**:
  - **MAJOR** - breaking changes
  - **MINOR** - backward-compatible additions
  - **PATCH** - fixes, documentation, tooling
- Before 1.0.0, public APIs may change between minor releases.
- Package versions are declared in Cargo manifests.
- Git tags identify the corresponding source releases.
- Tag `vX.Y.Z` to initiate registry publication.
- GitHub Releases are created for major and minor releases (`vX.Y.0`).
- Published registry versions MUST NOT be overwritten or reused.

## Distribution

The MandArt Rust workspace provides three package distributions.

| Package                    | Registry  | Publication Workflow     |
| -------------------------- | --------- | ------------------------ |
| `mandart-core`             | crates.io | `release-rust-cargo.yml` |
| `mandart-cli`              | crates.io | `release-rust-cargo.yml` |
| `@denisecase/mandart-wasm` | npm       | `release-rust-npm.yml`   |

The workspace root package and the Rust WebAssembly wrapper
are not independently published to crates.io.

The standard `release-on-tag.yml` workflow handles GitHub Releases.

## Initial Registry Publication (One-Time Setup)

Complete this procedure before relying on automated
registry publication through Trusted Publishing (OIDC).

### Task 1. Configure GitHub environments

No publication secrets are required for Trusted Publishing.
Open repository **Settings / Environments**.
Create two environments:

- `crates-io`
- `npm`

### Task 2. Configure crates.io authentication

Create an account at <https://crates.io/>.
Verify package name availability.
Run in **Git Bash**:

```bash
cargo search mandart-core --limit 10
cargo search mandart-cli --limit 10
```

Create an API token at <https://crates.io/settings/tokens>.

| Setting            | Value                     |
| ------------------ | ------------------------- |
| Name               | `mandart-initial-publish` |
| Scope              | `publish-new`             |
| Crate restrictions | None                      |

Never commit or share the API token.
Copy to clipboard on creation.
Then in VS Code Git Bash terminal, run this and paste it:

```bash
cargo login
```

### Task 3. Publish the core library

Complete release preparation, computational verification,
and dependency license review before publishing.

```bash
cargo package --locked --list -p mandart-core
cargo publish --locked -p mandart-core --dry-run
cargo publish --locked -p mandart-core
cargo info mandart-core@0.2.0
```

### Task 4. Publish the native CLI

We had to publish the core library before we can publish the dependent CLI.

```bash
cargo package --locked --list -p mandart-cli
cargo publish --locked -p mandart-cli --dry-run
cargo publish --locked -p mandart-cli
cargo info mandart-cli@0.2.0
```

### Task 5. Configure crates.io Trusted Publishing

Configure a Trusted Publisher for each crate:

- <https://crates.io/crates/mandart-core/settings>
- <https://crates.io/crates/mandart-cli/settings>

| Setting           | Value                    |
| ----------------- | ------------------------ |
| Repository owner  | `denisecase`             |
| Repository name   | `mandart-engine-rust`    |
| Workflow filename | `release-rust-cargo.yml` |
| Environment name  | `crates-io`              |

After configuring both crates, revoke the initial API token
at <https://crates.io/settings/tokens>.

```bash
cargo logout
```

### Task 6. Configure npm authentication

Create an account at <https://www.npmjs.com/>.

Enable two-factor authentication and securely save recovery codes.

Run in **PowerShell**:

```pwsh
npm login --auth-type=web
npm whoami
npm view @denisecase/mandart-wasm
```

OBS: An HTTP 404 is expected if the package does not yet exist.

### Task 7. Publish the WebAssembly package

Run in **Git Bash**:

```bash
./6_package_npm.sh

npm publish ./dist-npm/denisecase-mandart-wasm-0.2.0.tgz \
    --access public --ignore-scripts --dry-run

npm publish ./dist-npm/denisecase-mandart-wasm-0.2.0.tgz \
    --access public --ignore-scripts

npm view @denisecase/mandart-wasm@0.2.0 --prefer-online
```

Complete interactive authentication when requested.

### Task 8. Configure npm Trusted Publishing

Open the package settings at:

<https://www.npmjs.com/package/@denisecase/mandart-wasm/access>

Configure a GitHub Actions Trusted Publisher.

| Setting              | Value                  |
| -------------------- | ---------------------- |
| Organization or user | `denisecase`           |
| Repository           | `mandart-engine-rust`  |
| Workflow filename    | `release-rust-npm.yml` |
| Environment name     | `npm`                  |
| Allowed operation    | `npm publish`          |

### Task 9. Create the initial GitHub Release

The initial registry versions were published manually.

Prevent duplicate publication attempts by temporarily disabling
the following workflows in GitHub Actions:

- `release-rust-cargo.yml`
- `release-rust-npm.yml`

Keep `release-on-tag.yml` enabled.

```bash
git status --short
git tag v0.4.0 -m "0.4.0"
git push origin v0.4.0
```

Verify the GitHub Release.
Re-enable both registry publication workflows.

Subsequent releases use the standard Release Procedure
with automated OIDC publication.

### Task 10. Verify registry distributions

- <https://crates.io/crates/mandart-core>
- <https://crates.io/crates/mandart-cli>
- <https://docs.rs/mandart-core>
- <https://www.npmjs.com/package/@denisecase/mandart-wasm>
- <https://github.com/denisecase/mandart-engine-rust/releases>

Never reuse published package versions.
Verify automated Trusted Publishing during the next release.

## Release Procedure

Follow these steps when creating a new release.

### Task 0. Configure and update development tools (As Needed)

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

rustup show active-toolchain
rustc --version
cargo --version
wasm-pack --version
```

Update and inspect GitHub Actions workflows.

```bash
uvx gha-tools autoupdate --pin=all --write .github/workflows
uvx zizmor@latest .github/ --fix=all
```

### Task 1. Update release metadata

1. Update `CITATION.cff`: version and release date.
2. Update `CHANGELOG.md`: move from unreleased, add entry, update links
3. Update version in `mandart-core/Cargo.toml`.
4. Update version and core version in `mandart-cli/Cargo.toml`.
5. Update version and core version in `mandart-wasm/Cargo.toml`.
6. Update version and core version in `Cargo.toml`.

All four workspace package versions MUST agree.

Synchronize licensing, attribution, and citation files
for the independently distributed Cargo crates.

Run in **Git Bash**:

```bash
for crate in mandart-core mandart-cli; do
    cp LICENSE "$crate/"
    cp NOTICE "$crate/"
    cp CITATION.cff "$crate/"
done

uvx cffconvert --validate
npx markdownlint-cli2 --fix
```

### Task 2. Prepare for Release

Run in **Git Bash**:

```bash
./sit.sh

# OR

cargo check --workspace
cargo fmt --all
./3_build_and_test.sh

cargo update
./2_install_deps.sh

cargo fmt --all
cargo clippy --locked --workspace --all-targets -- -D warnings

./5_release_wasm.sh
./4_run.sh

cargo run --locked --release --example generate_reference_images
```

### Task 3. Inspect package contents

```bash
cargo package --locked --list -p mandart-core --allow-dirty
cargo package --locked --list -p mandart-cli --allow-dirty

cat public/pkg/package.json

./6_package_npm.sh
```

Verify that version and license match the intended release.
Review third-party dependency licenses and satisfy applicable
distribution and attribution requirements before publication.

### Task 4. Commit, push, and verify

```shell
git add -A
git commit -m "Prepare X.Y.Z"
git push -u origin main
```

Verify pre-release action runs successfully on
[GitHub](https://github.com/denisecase/mandart-engine-rust/actions).
Then, verify the committed core package:

```bash
cargo package --locked -p mandart-core
cargo publish --locked -p mandart-core --dry-run
```

Verify the committed CLI package when its required core
dependency version is available from crates.io:

```bash
cargo package --locked -p mandart-cli
cargo publish --locked -p mandart-cli --dry-run
```

### Task 5. Verify registry publication readiness

For established packages, verify that Trusted Publishing
is configured for each registry.

| Registry  | Workflow                 | GitHub Environment |
| --------- | ------------------------ | ------------------ |
| crates.io | `release-rust-cargo.yml` | `crates-io`        |
| npm       | `release-rust-npm.yml`   | `npm`              |

Configure Trusted Publishing independently for each
published Cargo crate and the npm package.

Verify actual Cargo package contents and the prepared
npm package tarball.

Verify package installation and documented usage examples.

Verify the intended package version has not already
been published.

For initial registry publication, complete the one-time
registry registration and publication procedure before relying
on automated OIDC publication.

### Task 6. Tag and publish

After successful verification and registry readiness:

```shell
git tag vX.Y.Z -m "X.Y.Z"
git push origin vX.Y.Z
```

Verify publication workflows on GitHub.
Verify published packages at:

- <https://crates.io/>
- <https://www.npmjs.com/>
- <https://github.com/denisecase/mandart-engine-rust/releases>

If issues with npm:

```bash
# Authenticate
npm login --auth-type=web
npm whoami

# Verify the distribution
npm publish ./dist-npm/denisecase-mandart-wasm-0.4.0.tgz \
    --access public --ignore-scripts --dry-run

# Publish
npm publish ./dist-npm/denisecase-mandart-wasm-0.4.0.tgz \
    --access public --ignore-scripts

# Verify published
npm view @denisecase/mandart-wasm@0.4.0 --prefer-online
```

## Only As Needed (delete a tag)

Only delete unpublished development tags.
Never delete or reuse tags corresponding to published registry versions.

```shell
git tag -d vX.Y.Z
git push origin :refs/tags/vX.Y.Z
```

## Links

[Unreleased]: https://github.com/denisecase/mandart-engine-rust/compare/v0.4.0...HEAD
[0.4.0]: https://github.com/denisecase/mandart-engine-rust/releases/tag/v0.4.0
[0.3.0]: https://github.com/denisecase/mandart-engine-rust/releases/tag/v0.3.0
[0.2.0]: https://github.com/denisecase/mandart-engine-rust/releases/tag/v0.2.0
[0.1.0]: https://github.com/denisecase/mandart-engine-rust/releases/tag/v0.1.0

<!-- markdownlint-enable MD024 -->
