---
title: CI, Taskfile and hooks
applyTo: ".github/workflows/**,Taskfile.dist.yaml,**/Taskfile.dist.yaml,prek.toml,scripts/**"
summary: Keep task ci, ci.yml and prek hooks in sync; pinned, least-privilege workflows.
---

# CI, Taskfile and hooks stay in sync

- The `ci` task in `Taskfile.dist.yaml` mirrors the jobs in `.github/workflows/ci.yml`,
  including the extra `wasm`, `no-std`, `npm` and `fuzz` jobs (`task check:wasm`,
  `task check:no-std`, `task test:npm`, `task fuzz:build`). A change to one side must make
  the same change to the other.
- Fuzz tasks live in `crates/synthie/fuzz/Taskfile.dist.yaml`, included as `fuzz:`. The fuzz
  crate is its own cargo workspace, so `cargo fmt --all` and workspace clippy do not cover it.
- Local hooks in `prek.toml` call Taskfile tasks. They must not duplicate commands.
- Every `uses:` is pinned to a full 40-character commit SHA, with a `# vX.Y.Z` comment. Reject
  tag or branch refs.
- Workflows set `permissions: {}` at the top, and each job sets the least privilege it
  needs. Every `actions/checkout` sets `persist-credentials: false`.
- No `pull_request_target`. No `${{ github.event.* }}` or other untrusted expressions
  directly in `run:`. Pass them through `env:`.
- Build caches (`Swatinem/rust-cache`) are written only on `main` and never used by jobs
  that publish. `release.yml` builds the npm package without a cache.
- Do not rename `release.yml` (npm trusted publishing is bound to it) or
  `publish-crates-io.yml` and its `crates-io` environment (crates.io trusted publishing).
- Linux jobs that build `cpal` install `libasound2-dev` first.
- `scripts/check-branch.sh` is the single definition of allowed branch names. It is used by
  the Taskfile, the hook and the CI `branch` job.
- New jobs that should gate merges must also be added to the branch ruleset. Mention that in
  the PR.
