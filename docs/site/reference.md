# Reference

## Commands

| Command | Result |
| --- | --- |
| `create` | Writes a project |
| `verify` | Compiles and writes nothing |
| `inspect` | Prints objects and problems |
| `schema` | Looks up a type |
| `export` | Writes a splash-free `.riv` |
| `screenshot` | Writes one PNG |
| `import` | Reads a `.riv` into a project |
| `sheet` | Writes a contact sheet |
| `drive` | Applies pointer, key, gamepad, and time, then writes a PNG |
| `preview` | Opens the editor, or `--set` writes a small edit |

`--format=json` prints one object with `ok`, `command`, `diagnostics`, and `result`.

Exit codes: 0 success, 1 error, 2 usage, 3 test failure.

## Project

`shoal.toml`, `AGENTS.md`, `scene/`, `assets/`.
