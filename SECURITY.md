# Security Policy

## Supported Versions

Security fixes are provided for the latest released version of
MandArt Engine Rust.

Users should keep their installations and dependencies current.

## Reporting a Vulnerability

Report suspected security vulnerabilities privately through
[GitHub Security Advisories](https://github.com/denisecase/mandart-engine-rust/security/advisories).

Please include:

- Affected package and version.
- Description of the vulnerability.
- Steps to reproduce the issue.
- Potential impact.
- Suggested mitigation, if known.

Do not disclose sensitive vulnerability details in public issues
before coordinated disclosure.

## Dependency Security

This project uses:

- Cargo.lock for reproducible dependency resolution.
- Dependabot for automated dependency update proposals.
- cargo-audit for known dependency vulnerabilities.
- SBOM generation for software supply-chain transparency.
- GitHub Actions pinned to full commit SHAs.

## Scope

This policy covers the mandart-core, mandart-cli, and mandart-wasm
packages distributed through crates.io and npm.

Report ordinary bugs and feature requests through GitHub Issues.
