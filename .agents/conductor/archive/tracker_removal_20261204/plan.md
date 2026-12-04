# Tracker Removal Request Formatting

## Phase 1: Legacy-compatible removal and regression coverage [checkpoint: 74e21a6]

- [x] Write failing captured-HTTP regressions, then correct the client form key and separators with one scoped request per hash.
- [x] Verify empty-input guards, error propagation and stopping after a later failure; preserve public MCP inputs and unrelated endpoints.
- [x] Run formatting, strict Clippy, the full test suite and coverage; record actual results.
- [x] Review affected documentation and the whole change, complete local-only manual verification and obtain the user checkpoint.
- [x] Commit the verified change/checkpoint and record its verification note.

Checkpoint `74e21a6` contains the fix and regression tests. An auditable local git note records the automated checks, local-only manual steps, and explicit user confirmation.

## Verification

New target: `cargo test --test client_tracker_removal_test`. It checks real outgoing HTTP method/path/content type and complete decoded form pairs, including query-string characters, LF/CRLF, pre-piped URLs and per-hash requests. Empty inputs issue no requests. First/later HTTP failures remain errors and stop subsequent requests.

## Results

- All four CI-equivalent commands passed; full suite reported 114 passes and zero failures. Optional real-instance and Docker integration checks were not exercised under their documented opt-in guards.
- The five new HTTP regression tests passed after genuine fail-first assertions against the old implementation. The request-contract table includes literal plus, ampersand and percent escapes.
- Targeted LLVM coverage: 46/47 executable regions in the changed async method (97.87%); this is not a whole-module coverage claim.
- Independent whole-change review found no critical/important issues. Its nonblocking percent-fixture suggestion was added and final checks rerun.
- No production instance tests or runtime deployment performed. The user confirmed the local-only verification checkpoint and authorized committing and opening the upstream PR.

Full checks: `task test:ci`, or its documented Cargo equivalents (`cargo fmt -- --check`, `cargo clippy -- -D warnings`, `cargo test --profile ci`, and `cargo clippy --workspace --all-targets --all-features -- -D warnings`). Use the existing llvm-cov tooling for coverage. Keep `QBIT_HOST` unset for production-safe local checks; new tests only contact their own loopback mock servers.
