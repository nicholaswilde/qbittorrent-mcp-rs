# File-Priority Endpoint Correction

## Phase 1: API route and priority safety [checkpoint: c7af145]

- [x] Reuse fail-first captured-HTTP regressions, then correct only the client endpoint.
- [x] Align old mocks/API reference and preserve form fields, HTTP errors and public interfaces.
- [x] Resolve unchecked MCP priority narrowing with fail-first dispatch tests and checked conversion before HTTP.
- [x] Rerun formatting, strict Clippy, the full CI-profile suite and measured scoped coverage after the review fix; record actual results.
- [x] Review the whole change/documentation, complete local-only manual verification and obtain user checkpoint confirmation.
- [x] Commit the verified change/checkpoint and attach its local verification note.

## Verification

Focused targets: `cargo test --locked --test client_file_priority_test --test mcp_file_priority_test`. Client tests exercise real outgoing HTTP: exact method/path/MIME/request count, complete decoded form pairs, `id=0|1`, priorities 0/1, and HTTP 403/500 error propagation. MCP dispatch tests must reject i64 overflow/wrapping values before any HTTP request and preserve exact form transmission for documented priorities 0/1/6/7.

Full checks: `task test:ci`, or its documented Cargo equivalents: `cargo fmt -- --check`, `cargo clippy --locked -- -D warnings`, `cargo test --locked --profile ci`, and `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`.

Keep `QBIT_HOST` and other production settings unset; CI opt-in guards leave optional real-instance/Docker integration unexecuted. No live file-priority changes or deployment are required.

## Results

- The two new tests compiled and failed against the original route: captured `setFilePrio` requests missed the correct-route fixture, returning HTTP 404.
- After the one-line route fix, all 15 initial focused tests passed.
- Fresh whole-change review found one Important unchecked MCP priority-narrowing issue and no Critical or Minor issues. The user approved checked conversion rather than accepting the risk. A new MCP-dispatch regression first failed because input `4294967296` emitted HTTP with `priority=0`; documented-priority cases passed in the same RED run.
- After checked conversion, all four focused client/MCP tests passed: nine out-of-range cases failed explicitly with zero outgoing requests, while documented priorities 0/1/6/7 retained exact form values. The local-only manual fixture command also passed all four tests.
- All four post-fix CI-equivalent commands passed; the full suite reported 118 passes and zero failures across 31 result targets. Optional real-instance/Docker checks returned early under their opt-in guards and were not exercised.
- Targeted LLVM coverage measured 21/22 executable regions (95.45%, 8 calls) in the client async body and 33/37 (89.19%, 13 calls) in the MCP handler async body. These are method-scoped measurements, not whole-module or whole-project coverage.
- The accepted Important finding is resolved by the single fail-first fix pass. No Critical/Important findings remain unresolved and no Minor findings were deferred.
- The user confirmed the local-only verification checkpoint and two-commit plan before committing. Checkpoint `c7af145` was created with an auditable local verification note attached. Publication is a separate step. No live file-priority change or runtime deployment is claimed.
