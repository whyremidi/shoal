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
8. For layout, `shoal screenshot <project> --output fit-layout.png --width 200 --height 200 --fit layout`
9. For bound values, `shoal data-dump <project> --format=json`. `drive.txt` may use `data set <path> <value>` and `data fire <path>`.
10. For accessibility, `shoal semantics <project> --format=json`. `drive.txt` may use `touch down|move|up|cancel <id> <x> <y>` and `semantic tap|increase|decrease|focus <id>`.
11. For audio, `shoal render-audio <project> --output out.wav --animation <name>`

A clean verify does not prove the frame looks right. Keyboard and gamepad listeners need `FocusData` on the target. The Phase 3 contract is in the Shoal repository at `docs/interfaces/phase-3.md`. The Phase 4 contract is at `docs/interfaces/phase-4.md`. Layout, data binding, audio, focus, semantics, `data-dump`, `semantics`, and `render-audio` ship in v0.4.0.

## Commands

`create`, `verify`, `inspect`, `schema`, `export`, `screenshot`, `import`, `sheet`, `drive`, `data-dump`, `semantics`, `render-audio`, `preview`.

`--format=json` writes one object on stdout. Logs stay on stderr.

Exit codes: 0 success, 1 compile or verify error, 2 usage error, 3 test failure.

## Rules

- No account, splash, or network is required for a local build.
- Export is deterministic.
- This tool does not forge Rive signatures.
