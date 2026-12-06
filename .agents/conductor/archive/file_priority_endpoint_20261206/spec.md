# File-Priority Endpoint Correction

## Problem

`QBitClient::set_file_priority` POSTs to the nonexistent `/api/v2/torrents/setFilePrio` route. qBittorrent exposes `/api/v2/torrents/filePrio`, with form fields `hash`, `id` and `priority`.

## Scope

- Correct the client route without changing its public signature, form serialization or HTTP error propagation.
- Align the two existing route-specific mocks and archived API reference.
- Add real outgoing HTTP regressions checking POST/path, form MIME type, one request and the complete decoded form pairs for a pipe-separated file-ID value and priorities 0/1.
- Verify HTTP 403/500 remain errors rather than reported success.
- Reject MCP integer priorities outside the signed 32-bit range before HTTP instead of silently narrowing them into different priorities. Preserve documented priorities 0/1/6/7 and leave in-range backend validation unchanged.
- Preserve the public client signature, MCP tool/schema, versions and dependencies. No enum/schema redesign or unrelated endpoint changes.

## Verification

Observe route tests fail against the original endpoint, then pass after the minimal correction. For the review-discovered narrowing defect, reproduce a wrapped-priority HTTP request through MCP dispatch before fixing the cast; then require an explicit failure and zero outgoing requests for overflowing values. Verify exact form transmission for documented priorities 0/1/6/7.

Run formatting, strict Clippy, the CI-profile suite and all-target/all-feature strict Clippy after the fix; measure coverage with an explicit scope. Review the whole patch and affected documentation before publication; resolve accepted review findings with fail-first regressions.

Tests use isolated loopback mock servers. Keep production environment variables unset. Do not perform live priority mutations, optional production-instance integration, installation or deployment as part of this track.
