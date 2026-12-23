# Shoal

Shoal is an open-source animation toolkit. A person or a coding agent edits a text project, checks it from the command line, exports a playable file, and captures frames.

A project is a folder: `shoal.toml`, `scene/*.rml`, and `assets/`. The CLI binary is `shoal`. Create, verify, inspect, schema, export, and import run locally. They need no account and no network.

This tree is ready for the [v0.4.0](https://github.com/whyremidi/shoal/releases/tag/v0.4.0) Phase 4 release. The earlier [v0.3.0](https://github.com/whyremidi/shoal/releases/tag/v0.3.0) release stays available. Layout, data binding, audio, and accessibility described below ship in v0.4.0.

## What you can author

- Shapes, paths, fills, strokes, gradients, clips, trim, dash, blend modes, groups, text, text input, images, and nested artboards.
- Timelines with hold, linear, cubic, and elastic keys, work areas, nested animation, and keyed draw order.
- State machines, inputs, layers, transitions, conditions, blends, and listeners.
- Pointer, keyboard, and gamepad input through `drive`. A keyboard or gamepad listener needs `FocusData` on its target.
- Bones, skins, weights, meshes, joysticks, and constraints, including follow-path.
- Layout: row, column, grid, and stack containers, fixed, hug, and fill sizing, padding, gap, alignment, wrap, nested layout leaves, and scrolling. `screenshot --fit layout` resizes the artboard to the host viewport.
- Data binding: view models and instances, property types, binds, converters other than script converters, lists, property groups, and stateful nested artboards.
- Audio and events: MP3, WAV, and FLAC assets, clipped audio, blob files, and `Event`, `OpenUrlEvent`, and `AudioEvent` objects. `render-audio` writes a WAV with no audio device.
- Accessibility and focus: `SemanticData` roles and labels, `FocusData` traversal, focus actions, semantic listeners, and touch. `semantics` writes the accessibility tree. Reduced motion is a bound property the author reads.

Twenty-four visual examples live in [examples/](examples/README.md). Data-binding fixtures live in `fixtures/data-number-bind` and `fixtures/data-converters`. Accessibility and focus live in `fixtures/semantics-focus`.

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

`data-dump` prints the bound values for an artboard instance. In `fixtures/phase4-release-layout-data`, the default instance dumps `level` `160` and `label` `Shoal`. `drive` can `data set` a path or `data fire` a trigger. Later `time` lines see the new value.

```bash
shoal data-dump fixtures/phase4-release-layout-data --artboard Main --instance Default --format=json
```

The type and property contract is [docs/interfaces/phase-4.md](docs/interfaces/phase-4.md).

## Layout and scrolling

An artboard or a `LayoutComponent` is a layout container. It names a `LayoutComponentStyle` with `style`. `layoutType` is `row`, `column`, `grid`, or `stack`. Sizing uses `layoutWidthScaleType` and `layoutHeightScaleType`: `fixed`, `hug`, or `fill`. A shape, text, or image joins its parent layout with a `LayoutParticipant` child.

A scroll view clips its content and places a `ScrollConstraint` on the scrolling content. `interactive="true"` lets the view scroll.

`screenshot --fit layout` resizes the artboard to the screenshot size. `--width 200 --height 200 --fit layout` writes a 200 by 200 PNG.

```bash
shoal screenshot fixtures/phase4-release-layout-data --output fit-layout.png --width 200 --height 200 --fit layout
shoal schema LayoutComponent --format=json
shoal schema ScrollConstraint --format=json
```

## Audio and events

An `AudioAsset` names an MP3, WAV, or FLAC file and may set `volume`. A clip is an `AudioAsset` whose bytes are the clipped range. Embedded export writes the clip bytes. Referenced export keeps a name the loader can open. `BlobAsset` stores a custom file the same way. `AudioEvent` names its sound with `asset`. `OpenUrlEvent` uses `url` and `target` (`blank` or `self`). A timeline fires audio with `KeyFrameCallback`.

`render-audio` mixes timeline and event audio and writes a PCM 16-bit WAV. It needs no audio device. Script audio is not mixed.

```bash
shoal render-audio fixtures/cli-audio --output tone.wav --animation tone
shoal schema AudioAsset --format=json
```

Name `--animation` when the timeline fires the sound. Default sample rate is 48000.

## Accessibility and focus

`SemanticData` is a child of its target. It uses `role`, `label`, `value`, `hint`, `headingLevel`, trait flags, and state flags. A hidden node stays out of the tree. A semantic listener uses `ListenerInputTypeSemantic` and `SemanticInput` with `actionType` `tap`, `increase`, or `decrease`.

Phase 3 `FocusData` stays the attachment a keyboard or gamepad listener needs. Phase 4 authors `canFocus`, `canTouch`, `canTraverse`, and `edgeBehavior` (`parentScope`, `closedLoop`, or `stop`). `FocusActionTarget` names a target. `FocusActionTraversal` uses `traversalKind` `next`, `previous`, `up`, `down`, `left`, or `right`. `FocusActionClear` removes focus. `TransitionFocusCondition` tests whether a component holds focus.

`semantics` writes the accessibility tree as JSON. The node ids are the ids `drive` uses in `semantic tap`, `semantic increase`, `semantic decrease`, `semantic focus`, and `semantic clear`. `drive` also accepts `touch down`, `touch move`, `touch up`, and `touch cancel`.

Reduced motion is an ordinary bound property, commonly a boolean such as `prefersReducedMotion`. The runtime does not apply reduced motion on its own. In `fixtures/reduced-motion`, `data-dump` prints `prefersReducedMotion` `true`.

```bash
shoal semantics fixtures/semantics-focus --format=json
shoal schema SemanticData --format=json
shoal schema FocusData --format=json
shoal data-dump fixtures/reduced-motion --format=json
```

In `fixtures/semantics-focus`, `semantics` lists Play and Pause as buttons. The hidden Secret node stays out of the tree.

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
./target/release/shoal screenshot demo --output fit-layout.png --width 200 --height 200 --fit layout
./target/release/shoal import demo.riv --project imported
./target/release/shoal sheet demo --output sheet.png
./target/release/shoal drive demo --script drive.txt --output frame.png
./target/release/shoal data-dump fixtures/phase4-release-layout-data --artboard Main --instance Default --format=json
./target/release/shoal semantics fixtures/semantics-focus --format=json
./target/release/shoal render-audio fixtures/cli-audio --output tone.wav --animation tone
./target/release/shoal preview demo --set Color colorValue FF00AA00 --save
```

`screenshot` renders through the same player host used for playback. It needs an OpenGL ES context through EGL. `--fit layout` resizes the artboard to the host viewport. A clean `verify` does not prove the frame looks right. Look at the PNG.

`--format=json` writes one object on stdout. Exit codes: 0 success, 1 compile or verify error, 2 usage error, 3 test failure.

`import` reads a `.riv` file back into a text project and keeps data the text format does not author yet.

## Download

GitHub releases attach a Linux `shoal` binary with playback linked. [v0.4.0](https://github.com/whyremidi/shoal/releases/tag/v0.4.0) is the Phase 4 release. [v0.3.0](https://github.com/whyremidi/shoal/releases/tag/v0.3.0) stays available. [v0.1.0-alpha.2](https://github.com/whyremidi/shoal/releases/tag/v0.1.0-alpha.2) stays available. The machine still needs EGL and OpenGL libraries to screenshot. Create, verify, export, and import stay local and offline.

Layout, data binding, audio, accessibility, focus, `data-dump`, `semantics`, and `render-audio` ship in v0.4.0. They are not in the v0.3.0 tag.

## Not in this release

v0.4.0 does not add scripting or GPU completeness. Those stay later phases. Export is deterministic and does not insert a splash or watermark.

## Docs

- Agent loop: [AGENTS.md](AGENTS.md) and [llms.txt](llms.txt)
- Spec: [docs/spec.md](docs/spec.md)
- Phase 2: [docs/interfaces/phase-2.md](docs/interfaces/phase-2.md)
- Phase 3: [docs/interfaces/phase-3.md](docs/interfaces/phase-3.md)
- Phase 4 contract: [docs/interfaces/phase-4.md](docs/interfaces/phase-4.md)
- Examples: [examples/README.md](examples/README.md)

## License

Shoal source is under the MIT License. See [LICENSE](LICENSE). Code under `vendor/` keeps the license files stored with that code.
