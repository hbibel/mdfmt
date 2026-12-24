# DOC-01 Dollar Math Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Format ordinary dollar prose and Markdown around protected formulas.

**Architecture:** Keep the existing diagnostic views. Enable native math
flow in the formatting parse and supplement it with protected inline ranges.
Use these ranges during gap selection and candidate validation.

**Tech Stack:** Rust 1.99 via mise, existing markdown 1.0.0, Cargo.

**Spec:** [DOC-01](../specs/2026-12-24-dollar-math-design.md)

## Global Constraints

- Preserve original math bytes and inline links, rule and directive controls,
  configuration, and second-pass idempotence. No new dependencies or options.
- Keep the separate colon, HTML and container checks and batch validation.
- Do not use recovered diagnostic ranges to grant edit permission.

## Review Focus

- A price before a formula must leave its opening delimiter available.
- Odd and even escapes must be distinguished in UTF-8 input.
- An unclosed quoted fence must release prose outside the quote.
- A new line start before `$$` must not consume following content.
- A fake executable fence inside math must never reach an external process.

### Task 1: Inline boundaries

Files: `src/parse.rs`, `src/parse/math.rs` (new).
Interface: `math::protect(source: &Source, parsed: &mut ParsedDocument)`
adds positioned protected inline regions using native paragraph ownership.

- [ ] Add parser tests `inline_dollars` and `literal_dollars` asserting
  exact source slices, including these cases and code, comments and links:

  ```rust
  assert_eq!(spans("Pay $5 for $x + y$"), ["$x + y$"]);
  assert_eq!(spans("Pay $5 for $ x + y $"), ["$ x + y $"]);
  assert_eq!(spans(r"é \$5 and \\$x + y$"), ["$x + y$"]);
  assert!(spans("US$20 to US$30 and $HOME or $PATH").is_empty());
  ```

- [ ] Run `mise exec -- cargo test --lib parse::math`; expect missing spans.
- [ ] Implement `protect` using a scan per paragraph. Exclude opaque
  descendants, index runs by length and apply the spec's priority rules.
  Keep inline protection independent of the diagnostic parse.
- [ ] Rerun the parser tests and require pass. Commit the parser and tests.

### Task 2: Formatting and validation

Files: `src/parse.rs`, `src/reflow.rs`, `src/reflow/layout.rs`,
`src/pipeline.rs`, `src/lib.rs`, `tests/reflow.rs`, `tests/md012.rs`,
`tests/code_formatters.rs`. Consume Task 1's ranges. Keep `parse(&Source)
-> Result<ParsedDocument, String>` as the formatting entry point.

- [ ] Extend the existing two-pass reflow tests. Split the old math and
  directive regression. Assert the following and exercise multiline spans,
  directives, matched and unclosed fences, and adjacent safe paragraphs:

  ```rust
  check("Pay $20 to $30.", "Pay $20\nto $30.", 8);
  check("Pay $5 for $x + y$", "Pay $5 for\n$x + y$", 10);
  check("> $$\n> x\n\nalpha beta", "> $$\n> x\n\nalpha\nbeta", 6);
  check("alpha $$ info\n\nbeta gamma", "alpha $$ info\n\nbeta gamma", 5);
  ```

- [ ] Add MD012 and external formatter tests: preserve internal blank lines
  and fake fences while fixing excess blanks and formatting a real fence
  outside math. Check diagnostics with `fix: false`.
- [ ] Run `mise exec -- cargo test --locked --test reflow --test md012 --test code_formatters --no-fail-fast`;
  confirm the old guard blocks the expected changes.
- [ ] Enable native block math for formatting. Retain the old parser for
  diagnostic input. Remove the dollar branch in `has_unmodeled_syntax`.
  Skip gaps intersecting protected math; ensure specialized edits and
  external code selection respect ownership. Compare protected source and
  structure after reparsing, including newly exposed flow openers.
- [ ] Rerun the three suites and require pass. Commit the integration.

### Task 3: Evidence and review

- [ ] Run `mise exec -- cargo test --locked`, `mise exec -- cargo fmt --check`,
  `mise exec -- cargo clippy --locked --all-targets -- -D warnings` and
  `git diff --check`; require success and review the branch diff.
- [ ] Record the decision, tests and commit in
  `docs/compatibility/formatting-restrictions.md`. Update `README.md` and
  `docs/compatibility/md013.md` with the revised scope. Commit documentation.
