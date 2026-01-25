# Contributing to pdf2svg-rs

First off, thanks for taking the time to contribute!

The following is a set of guidelines for contributing to `pdf2svg-rs`. These are mostly guidelines, not rules. Use your best judgment, and feel free to propose changes to this document in a pull request.

## Code of Conduct

This project adheres to a standard [Code of Conduct](https://www.contributor-covenant.org/). By participating, you are expected to uphold this code.

## How Can I Contribute?

### Reporting Bugs

This section guides you through submitting a bug report for `pdf2svg-rs`. Following these guidelines helps maintainers and the community understand your report, reproduce the behavior, and find related reports.

-   **Use a clear and descriptive title** for the issue to identify the problem.
-   **Describe the exact steps to reproduce the problem** in as many details as possible.
-   **Provide specific examples** to demonstrate the steps. Include links to files or GitHub projects, or copy/pasteable snippets, which you use in those examples.
-   **Describe the behavior you observed after following the steps** and point out what exactly is the problem with that behavior.
-   **Explain which behavior you expected to see instead and why.**

### Suggesting Enhancements

This section guides you through submitting an enhancement suggestion for `pdf2svg-rs`, including completely new features and minor improvements to existing functionality.

-   **Use a clear and descriptive title** for the issue to identify the suggestion.
-   **Provide a step-by-step description of the suggested enhancement** in as many details as possible.
-   **Explain why this enhancement would be useful** to most `pdf2svg-rs` users.

### Pull Requests

1.  Fork the repo and create your branch from `main`.
2.  If you've added code that should be tested, add tests.
3.  If you've changed APIs, update the documentation.
4.  Ensure the test suite passes.
5.  Make sure your code lints.
6.  Issue that pull request!

## Style Guide

-   **Rustfmt**: We use `rustfmt` for code formatting. Please run `cargo fmt` before submitting.
-   **Clippy**: We use `clippy` for linting. Please run `cargo clippy` and address any warnings.
-   **Commit Messages**: Write clear, concise commit messages.

## Development Setup

1.  Ensure you have `cargo` and `rustc` installed.
2.  Install system dependencies (Cairo, Poppler).
3.  Clone the repo: `git clone https://github.com/ajsb85/pdf2svg_rust.git`
4.  Build: `cargo build`
5.  Test: `cargo test`

Thank you for your contributions!
