# Agent notes for this unofficial project

This folder is a text project for `rive-stack`. It is not official Rive.

## Layout

- `rive-stack.toml` names the default artboard.
- `scene/` holds RML fragments.
- `assets/` holds local assets.
- `preserved/source.riv` appears after `import` and keeps unknown objects.

## Loop

1. Edit the text project.
2. `rive-stack verify <project> --format=json`
3. `rive-stack inspect <project> --format=json`
4. `rive-stack export <project> --output out.riv`
5. `rive-stack screenshot <project> --output out.png`
6. `rive-stack sheet <project> --output sheet.png --animation slide`

A clean verify does not prove the frame looks right.

## Commands

`create`, `verify`, `inspect`, `schema`, `export`, `screenshot`, `import`, `sheet`, `drive`, `preview`.

`--format=json` writes one object on stdout. Logs stay on stderr.

Exit codes: 0 success, 1 compile or verify error, 2 usage error, 3 test failure.

## Rules

- No account, splash, or network is required for a local build.
- Export is deterministic.
- This tool does not forge Rive signatures.
