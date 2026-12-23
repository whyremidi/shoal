# Reference

## Commands

| Command | Result |
| --- | --- |
| `create` | Writes a project |
| `verify` | Compiles and writes nothing |
| `inspect` | Prints objects and problems |
| `schema` | Looks up a type |
| `export` | Writes a splash-free `.riv` |
| `screenshot` | Writes one PNG. `--fit layout` resizes the artboard to the screenshot size |
| `import` | Reads a `.riv` into a project |
| `sheet` | Writes a contact sheet |
| `drive` | Applies pointer, key, gamepad, touch, semantic action, data set, and time, then writes a PNG |
| `data-dump` | Writes bound view-model values. `--artboard`, `--instance`, and `--time` are optional |
| `semantics` | Writes the accessibility tree. `--artboard` and `--time` are optional |
| `render-audio` | Mixes timeline and event audio and writes a PCM 16-bit WAV. Needs no audio device. `--animation`, `--time`, `--duration`, and `--sample-rate` are optional. Default sample rate is 48000 |
| `preview` | Opens the editor, or `--set` writes a small edit |

`--format=json` prints one object with `ok`, `command`, `diagnostics`, and `result`.

Exit codes: 0 success, 1 error, 2 usage, 3 test failure.

`data-dump` result fields are `artboard`, `viewModel`, `instance`, `time`, and `values`. Each value has `path`, `type`, and `value`.

`semantics` result fields are `artboard`, `time`, `root`, and `nodes`. Hidden nodes stay out of the tree.

`render-audio` result fields are `path`, `sampleRate`, `channels`, `frames`, `duration`, and `peak`. Script audio is not mixed.

## Project

`shoal.toml`, `AGENTS.md`, `scene/`, `assets/`.

## Phase 4

v0.4.0 authors layout, data binding, audio, events, focus, and semantics. The contract is `docs/interfaces/phase-4.md`.

- Layout: `LayoutComponent`, row, column, grid, and stack, fixed, hug, and fill sizing, nested leaves, and scrolling.
- Data binding: view models, instances, binds, converters other than script converters, lists, and property groups.
- Audio and events: `AudioAsset`, `BlobAsset`, `Event`, `OpenUrlEvent`, and `AudioEvent`.
- Accessibility: `SemanticData`, semantic listeners, `FocusData` traversal, and focus actions.
