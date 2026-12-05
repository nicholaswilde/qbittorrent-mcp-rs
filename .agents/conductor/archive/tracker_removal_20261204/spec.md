# Tracker Removal Request Formatting

## Problem

The MCP tool documents pipe-separated hashes and newline-separated tracker URLs, but the client posts `hashes` to an endpoint requiring singular `hash` and forwards URL newlines unchanged. Route-only success mocks do not detect the invalid form.

## Requirements

- Keep the public MCP `hashes` and `urls` inputs unchanged.
- POST once per torrent using `hash`, retaining compatibility with older qBittorrent APIs that accept only one torrent ID here.
- Convert LF/CRLF or pipe-separated URL input to the API's pipe-separated list; ignore empty elements without re-encoding URL contents.
- Reject empty hash/URL lists before sending requests.
- Propagate HTTP errors and stop before later torrents; earlier successful removals are not rolled back.
- Add regression tests against actual captured HTTP forms, including encoding, multiple hashes, empty inputs and first/later failures.
- No dependency/version changes, unrelated endpoint fixes or runtime deployment.

## Acceptance

The new Wiremock regression target and the complete project checks pass, with changed-method coverage measured. Tests use isolated local mock servers, not a production qBittorrent instance.
