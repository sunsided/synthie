---
title: Documentation
applyTo: "**/*.md,docs/**"
summary: Absolute URLs, valid and current mermaid, doctested README code blocks.
---

# Documentation

- README files are rendered on crates.io, docs.rs and npmjs.com. Every link to a repo file
  and every image uses an absolute URL (`https://github.com/sunsided/synthie/...`,
  `https://raw.githubusercontent.com/...`). Only in-page anchors may be relative
  (`task lint:readme`).
- Mermaid diagrams (```` ```mermaid ````) must be valid (`task lint:mermaid` renders them)
  and must match the code. Flag diagrams that the change makes stale. Keep each diagram under
  about 15 nodes.
- `crates/synthie/README.md` runs as doctests. Rust blocks must compile; use `rust,no_run`
  for code that opens an audio device and `rust,ignore` only with a stated reason. Tag every
  other block with its language.
- Keep the feature-flag table in `crates/synthie/README.md` in step with `[features]` in its
  `Cargo.toml`, and the key and MIDI mappings in the root README in step with `synth-tui`.
- Keep badges, the License section and the MSRV statement consistent with `Cargo.toml`.
- `docs/plans/` and `docs/specs/` are design history; do not rewrite them to match later code.
