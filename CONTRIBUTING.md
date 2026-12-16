# Contributing to img-src Rust SDK

Thank you for your interest in contributing!

This crate was first generated from the img-src OpenAPI specification and is
now maintained by hand. Change the source directly; there is no generator step.

## How to Contribute

### Bug Reports

Open an issue with:

- A clear and descriptive title
- Steps to reproduce the issue
- Expected and actual behavior
- SDK version, Rust version, and OS
- Relevant code snippets or error messages

### Feature Requests and API Changes

Open an issue in this repository describing the use case. That includes
endpoints or parameters the SDK does not cover yet.

### Pull Requests

Pull requests target `main` and follow `.github/PULL_REQUEST_TEMPLATE.md`.
A change to a request or response should come with a test in
`tests/apis_test.rs` that checks the request the SDK sends and parses a
response shaped like the API's.

## Development

The crate needs Rust 1.85 or newer.

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo build
cargo test
```

`cargo test` also compiles the README examples. The live API test in
`tests/integration_test.rs` is ignored by default; see CLAUDE.md for how to run it.

## Code of Conduct

Please read our [Code of Conduct](CODE_OF_CONDUCT.md) before contributing.

## Questions?

Feel free to open an issue or reach out at <support@img-src.io>.
