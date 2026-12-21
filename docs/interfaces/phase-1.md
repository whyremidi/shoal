# Phase 1 interfaces

These types are the Phase 1 contract.

## Diagnostics

Every diagnostic has `severity`, `code`, `file`, `line`, `column`, and `message`.

## `.riv` header

Major 7, minor 6. Fingerprint `RIVE`. Unknown objects and properties stay on read and write.

## CLI JSON

```json
{ "ok": true, "command": "verify", "diagnostics": [], "result": {} }
```

Exit codes: 0 success, 1 compile or verify error, 2 usage error, 3 test failure.

## Project layout

`rive-stack.toml`, `AGENTS.md`, `scene/`, `assets/`. Import also writes `preserved/source.riv`.

## Player host

`riv-player` loads bytes, advances time, and writes a PNG. Unsafe FFI stays in `riv-runtime`.
