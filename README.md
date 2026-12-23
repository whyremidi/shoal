# Shoal

Shoal is an open-source animation toolkit. A person or a coding agent edits a text project, checks it from the command line, exports a playable file, and captures frames.

A project is a folder: `shoal.toml`, `scene/*.rml`, and `assets/`. The CLI binary is `shoal`. Create, verify, inspect, schema, export, and import run locally. They need no account and no network.

The latest tagged release is [v0.3.0](https://github.com/whyremidi/shoal/releases/tag/v0.3.0). Current `main` also authors the data binding described below.

## What you can author

- Shapes, paths, fills, strokes, gradients, clips, trim, dash, blend modes, groups, text, text input, images, and nested artboards.
- Timelines with hold, linear, cubic, and elastic keys, work areas, nested animation, and keyed draw order.
- State machines, inputs, layers, transitions, conditions, blends, and listeners.
- Pointer, keyboard, and gamepad input through `drive`. A keyboard or gamepad listener needs `FocusData` on its target.
- Bones, skins, weights, meshes, joysticks, and constraints, including follow-path.
- Data binding: view models and instances, property types, binds, converters other than script converters, lists, property groups, and stateful nested artboards.

Twenty-four visual examples live in [examples/](examples/README.md). Data-binding fixtures live in `fixtures/data-number-bind` and `fixtures/data-converters`.

## Data binding

An artboard names a view model. A bind copies a view-model value onto a property while the file plays. Directions include `toTarget`, `toSource`, and `twoWay`. A global view model is shared instead of belonging to one artboard.

Converters include pad, trim, to-string, round, calculate, range map, interpolator, formula, to-number, boolean negate, number-to-list, list length, and trigger. A converter group runs its items in order. Script converters are rejected.

A number bind can change a drawn property at runtime. In `fixtures/data-number-bind`, the rectangle width stays `40` in the export and follows the bound value `320` during playback.

```bash
shoal verify fixtures/data-number-bind --format=json
shoal screenshot fixtures/data-number-bind --output /tmp/bind.png
shoal schema ViewModel --format=json
shoal schema Shape --bindable --format=json
```

The type and property contract is [docs/interfaces/phase-4.md](docs/interfaces/phase-4.md).

## Build

You need Rust 1.83 or newer and Clang. Playback and screenshots also need the native playback libraries. Those archives are Clang LTO bitcode, so the player host is compiled with `clang++`. On Ubuntu, CI installs `ninja-build`, `clang`, `llvm`, `uuid-dev`, `pkg-config`, X11 development packages, and EGL / OpenGL ES libraries.

```bash
# Format, project, and CLI without playback:
cargo build -p riv-cli --release

# Playback and screenshot: build the pinned playback libraries first
./scripts/build-runtime.sh
RIVE_STACK_RUNTIME_OUT=/tmp/rive-runtime/tests/out/release cargo build -p riv-cli --release
```

New projects use `shoal.toml`. A project that still has the older manifest name continues to load.

## Command loop

```bash
./target/release/shoal create demo
./target/release/shoal verify demo --format=json
./target/release/shoal inspect demo --format=json
./target/release/shoal schema Rectangle --format=json
./target/release/shoal export demo --output demo.riv
./target/release/shoal screenshot demo --output demo.png
./target/release/shoal import demo.riv --project imported
./target/release/shoal sheet demo --output sheet.png
./target/release/shoal drive demo --script drive.txt --output frame.png
./target/release/shoal preview demo --set Color colorValue FF00AA00 --save
```

`screenshot` renders through the same player host used for playback. It needs an OpenGL ES context through EGL. A clean `verify` does not prove the frame looks right. Look at the PNG.

`--format=json` writes one object on stdout. Exit codes: 0 success, 1 compile or verify error, 2 usage error, 3 test failure.

`import` reads a `.riv` file back into a text project and keeps data the text format does not author yet.

## Download

GitHub releases attach a Linux `shoal` binary with playback linked. [v0.3.0](https://github.com/whyremidi/shoal/releases/tag/v0.3.0) is the current tag. [v0.1.0-alpha.2](https://github.com/whyremidi/shoal/releases/tag/v0.1.0-alpha.2) stays available. The machine still needs EGL and OpenGL libraries to screenshot. Create, verify, export, and import stay local and offline.

Data binding is on `main` and is not in the v0.3.0 tag.

## Not on current main

Current `main` does not author layout containers, scrolling, audio clips, `data-dump`, `semantics`, or `render-audio`. Full focus traversal and semantics are also still later work. Export is deterministic and does not insert a splash or watermark.

## Docs

- Agent loop: [AGENTS.md](AGENTS.md) and [llms.txt](llms.txt)
- Spec: [docs/spec.md](docs/spec.md)
- Phase 2: [docs/interfaces/phase-2.md](docs/interfaces/phase-2.md)
- Phase 3: [docs/interfaces/phase-3.md](docs/interfaces/phase-3.md)
- Phase 4 contract: [docs/interfaces/phase-4.md](docs/interfaces/phase-4.md)
- Examples: [examples/README.md](examples/README.md)

## License

Shoal source is under the MIT License. See [LICENSE](LICENSE). Code under `vendor/` keeps the license files stored with that code.
