# Reference

## Commands

| Command | Result |
| --- | --- |
| `create` | Writes a project: `shoal.toml`, `scene/main.rml`, `assets/`, and `AGENTS.md` |
| `verify` | Compiles the text project and writes nothing |
| `inspect` | Prints objects and problems. A `.riv` path prints the objects in that file |
| `schema` | Looks up a type. `--search`, `--animatable`, and `--bindable` filter the rows |
| `export` | Writes a splash-free `.riv` file. The same project writes the same bytes |
| `screenshot` | Writes one PNG. `--time`, `--width`, `--height`, `--seed`, and `--fit` are optional. `--fit layout` resizes the artboard to the screenshot size |
| `import` | Reads a `.riv` file into a project and keeps data the text format does not author yet |
| `sheet` | Writes a contact sheet. `--animation`, `--frames`, `--columns`, and `--seed` are optional |
| `drive` | Applies pointer, key, gamepad, touch, semantic action, data set, and time, then writes a PNG |
| `data-dump` | Writes bound view-model values. `--artboard`, `--instance`, and `--time` are optional |
| `semantics` | Writes the accessibility tree. `--artboard` and `--time` are optional |
| `render-audio` | Mixes timeline and event audio and writes a PCM 16-bit WAV. Needs no audio device. `--animation`, `--time`, `--duration`, and `--sample-rate` are optional. Default sample rate is 48000 |
| `preview` | Opens the editor, or `--set` writes a small edit. `--save` keeps that edit |

`--format=json` prints one object with `ok`, `command`, `diagnostics`, and `result`. Logs stay on stderr.

Exit codes: 0 success, 1 compile or verify error, 2 usage error, 3 test failure.

`screenshot`, `sheet`, `drive`, `preview`, `data-dump`, `semantics`, and `render-audio` need the playback libraries. Create, verify, export, and import stay local and offline.

`data-dump` result fields are `artboard`, `viewModel`, `instance`, `time`, and `values`. Each value has `path`, `type`, and `value`.

`semantics` result fields are `artboard`, `time`, `root`, and `nodes`. Hidden nodes stay out of the tree.

`render-audio` result fields are `path`, `sampleRate`, `channels`, `frames`, `duration`, and `peak`. Script audio is not mixed.

## Project

`shoal.toml`, `AGENTS.md`, `scene/*.rml`, `assets/`. New projects use `shoal.toml`. A project that still has the older manifest name continues to load.

`export` writes a `.riv` playable file. `import` reads that file back into a text project.

## What you can author

- Shapes, paths, fills, strokes, gradients, clips, trim, dash, blend modes, groups, text, text input, images, and nested artboards.
- Timelines with hold, linear, cubic, and elastic keys, work areas, nested animation, and keyed draw order.
- State machines, inputs, layers, transitions, conditions, blends, and listeners.
- Pointer, keyboard, and gamepad input through `drive`. A keyboard or gamepad listener needs `FocusData` on its target.
- Bones, skins, weights, meshes, joysticks, and constraints, including follow-path.
- Layout: row, column, grid, and stack containers, fixed, hug, and fill sizing, padding, gap, alignment, wrap, nested layout leaves, and scrolling.
- Data binding: view models and instances, property types, binds, converters other than script converters, lists, property groups, and stateful nested artboards.
- Audio and events: MP3, WAV, and FLAC assets, clipped audio, blob files, and `Event`, `OpenUrlEvent`, and `AudioEvent` objects.
- Accessibility: `SemanticData`, semantic listeners, `FocusData` traversal, focus actions, and touch.

The type and property contract for layout, data binding, audio, focus, and semantics is `docs/interfaces/phase-4.md` in the repository.
