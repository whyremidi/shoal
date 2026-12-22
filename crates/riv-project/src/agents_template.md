# Agent notes for this unofficial project

This folder is a text project for `shoal`. It is not official Rive.

## Layout

- `shoal.toml` names the default artboard.
- `scene/` holds RML fragments.
- `assets/` holds local assets.
- `preserved/source.riv` appears after `import` and keeps unknown objects.

## Loop

1. Edit the text project.
2. `shoal verify <project> --format=json`
3. `shoal inspect <project> --format=json`
4. `shoal export <project> --output out.riv`
5. `shoal screenshot <project> --output out.png`
6. `shoal sheet <project> --output sheet.png --animation slide`
7. For input, `shoal drive <project> --script drive.txt --output frame.png --format=json`

A clean verify does not prove the frame looks right. Keyboard and gamepad listeners need `FocusData` on the target. The Phase 3 contract is in the Shoal repository at `docs/interfaces/phase-3.md`.

## Commands

`create`, `verify`, `inspect`, `schema`, `export`, `screenshot`, `import`, `sheet`, `drive`, `preview`.

`--format=json` writes one object on stdout. Logs stay on stderr.

Exit codes: 0 success, 1 compile or verify error, 2 usage error, 3 test failure.

## Rules

- No account, splash, or network is required for a local build.
- Export is deterministic.
- This tool does not forge Rive signatures.
