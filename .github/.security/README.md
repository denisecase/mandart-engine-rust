# CBOM and Post-Quantum Readiness

## Run

1. Run **CBOM Generation**.
2. Run **CBOM Generation Comparison**,
   supplying the generation run ID
   (blank selects latest completed run on `main`).
3. Run **Post-Quantum Readiness Assessment**
   with the same generation run ID.
   Reads original generator artifacts independently.

Each report retains the
generation plan, original documents, status and logs,
selected source-run metadata, report policy,
machine-readable results and SHA256SUMS.

Use **Re-run all jobs** rather than a partial rerun:
attempts are deliberately not mixed.
If artifacts expire, rerun generation.
Missing source plans prevent assessment.

## Local Checks

From repository root:

```powershell
uv run --no-project --python 3.15 python -m unittest discover -s .github/.security/tests -v
```

The Actions use runner's Python 3.11+ standard library,
like the SBOM scripts.
Scanner installation and execution are intended for Linux CI;
report functions are platform-independent.
For local fixtures use included unit tests.

## Candidate Tools

cargo-cbom 0.1.1: Cargo registry pin, locked install; requires Rust 1.86+.
See <https://docs.rs/crate/cargo-cbom/0.1.1/source/README.md>.

cdxgen 13.9.0: npm registry pin, Node 26; lifecycle scripts disabled.
See <https://github.com/cdxgen/cdxgen/releases/tag/v13.9.0> and
<https://github.com/cdxgen/cdxgen/blob/master/docs/CLI.md>.

Neither independent release hash/signature pinning nor
complete npm transitive lock has been established.
Still must verify provenance, analyzer availability and scanner behavior before adoption.
NEVER pass secrets or run against untrusted repositories.
Review logs and CBOMs for sensitive information before sharing.

Both generators are optional.
An Actions green check is not a readiness result.
Runtime use, external providers, build infrastructure,
target-specific features and cryptographic configuration need independent evidence.

Comparison is exact descriptor overlap, not
occurrence identity, recall or correctness.
It preserves document-local pointers and does not merge conflicting records.

Assessment policy is a deliberately limited name-based baseline
inspired by NIST IR 8547 (https://csrc.nist.gov/pubs/ir/8547/final),
not an exhaustive interpretation of standards.
Unrecognized names, certificates and protocols remain unknown;
classification of algorithm family does not establish implementation security or usage.
The report DOES NOT and NEVER certifies a system as ready.

The generator verifies JSON and the CycloneDX version header, not the full schema.
A follow-on validation step could use independently pinned 1.6/1.7 schemas.
Will test on controlled positive and negative source fixtures
before interpreting real results.

Synthetic tests exercise local report logic only.
