# Open Rive stack specification

This specification is the implementation contract for an unrestricted open-source stack that authors, exports, and plays current Rive-compatible files. It follows the project plan. Command names and JSON fields below are this stack’s own contract.

This document freezes scope. It does not implement the CLI, player, or editor.

## Goal

Build an unrestricted open-source stack that lets a person, Claude, or Codex author, export, and play current Rive-compatible files with no payment, no splash screen, and no file or feature cap.

The main surface is a **CLI**. Claude and Codex edit a text project, run commands, and read JSON. A **minimal editor** only previews the result and applies small edits. A **player** loads the exported `.riv`.

“Complete” means the text format and CLI can author, and the player can play, every current Rive authoring and playback feature in the completeness matrix, and the exported file has no Rive splash and no tool-imposed animation limit. It does not mean cloning Rive’s hosted collaboration, CDN, Libraries, signing service, or full visual Editor.

## Non-goals

- Copying, decompiling, or rehosting Rive’s closed Editor or CLI binaries or source.
- Reproducing Rive’s private `.rev` backup format.
- Operating Rive’s account, publish, hosting, or signing servers.
- Forging Rive script or shader signatures.
- Matching Rive’s paid collaboration, Libraries, embed hosting, cloud renderer, or built-in AI Agent.
- Shipping a new animation format that official Rive runtimes cannot play, unless a later decision explicitly drops `.riv` compatibility.
- Building a full Rive-style visual editor: pen and freehand drawing tools, graph editor, state-machine graph canvas, rigging gizmos, or layout drawing tools.
- Writing the application backend in TypeScript, or in C++ beyond the MIT runtime library and a thin FFI.
- Implementing the stack in Rattle, or adopting andrewframes as the player. Those projects are not a Rive authoring or playback stack.
- Treating OpenRive, Zuri, Glaxnimate, Lottie, Synfig, or andrewframes as the finished product.

## Legal constraints

- **Do not copy Rive’s closed Editor or CLI.** Those products are not in the public `rive-app` org. The Homebrew CLI package is a vendor binary. Implement from public docs, the public `.riv` format, public RML documentation, and MIT runtime source. Command names and JSON fields in this spec are this stack’s own contract. They are modeled on publicly documented agent workflows, not copied from the closed CLI.
- **MIT runtime and public format spec are usable.** Official runtimes are MIT and may be used, modified, and redistributed with the license notice. The `.riv` format page documents the header, table of contents, object stream, and core keys. Generated runtime headers in `rive-app/rive-runtime` are part of that MIT tree.
- **Public defs are incomplete.** The runtime generator expects JSON core defs at `dev/defs/`, and that directory is not in the public runtime checkout. Derive type and property keys from the public format docs and the MIT generated headers. Do not take defs from a closed Editor tree.
- **No splash.** Free Rive Editor export and Free CLI publish add a Rive splash or watermark. This stack writes ordinary `.riv` files with no splash object, no watermark flag, and no Rive branding object.
- **No forged signatures.** Luau scripts and WGSL shaders run on official runtimes only with a Rive signature created on Rive’s servers. This stack cannot mint that signature. AnimaScript needs no signature today. Preserve signed assets already in a file. Do not strip or rewrite a signature in a way that pretends the file was published by Rive.
- **Trademark.** Do not present the product as official Rive. Say it reads and writes `.riv` files that Rive runtimes can play.
- **Existing MIT code.** OpenRive is MIT and may be studied. Its TypeScript packages are not the application backend of this stack. Reuse of its ideas is optional. Its current gaps still have to be closed.
- **License mix.** Do not combine this stack with GPL tools such as Glaxnimate.

## Architecture

Application code is Rust: format core, text project, CLI, diagnostics, player host, and minimal editor. There is no TypeScript application backend and no C++ application backend.

### Playback exception: Rust host over the MIT C++ runtime

Playback is the exception. A pure-Rust player cannot meet the completeness bar.

- Official `rive-rs` is unmaintained C++ FFI.
- Fuchsia `rive_rs` is a pure-Rust player pinned to format 7.0 and missing text, layout, view models, scripting, and audio.
- Community Rust options are incomplete players, bindings, or a different format.
- Current files are format 7.6, and several features need the Rive Renderer.

The player therefore links the MIT C++ `rive-runtime` and Rive Renderer behind a thin Rust FFI. That C++ code is a playback library. The CLI, writer, diagnostics, and editor host stay Rust. Unsafe FFI stays in one crate. A later pure-Rust player can replace the C++ runtime only after it passes the same completeness matrix.

```
text project (agent source of truth)
        |
        v
  Rust format core ---- parse, validate, schema, .riv 7.6 reader/writer
        |
        +---- CLI: create, verify, inspect, schema, export, screenshot, sheet, drive
        |
        +---- Minimal editor: preview, select, small property edits
        |
        +---- Rust player host ---- FFI ---- MIT C++ runtime + Rive Renderer
```

The CLI renderer, the minimal editor preview, and the embeddable player use the same host, so a screenshot matches playback.

### Workspace ownership

These crate and directory names are frozen before parallel implementation starts. A later phase may add modules inside a crate. It may not move ownership without a spec change.

| Path | Owns |
| --- | --- |
| `crates/riv-format` | `.riv` 7.6 reader and writer, unknown-data preservation, index spaces, deterministic object order |
| `crates/riv-project` | Text project parser, manifest, schema lookup, diagnostics, editable document, stable ids, import preservation |
| `crates/riv-runtime` | The only unsafe FFI crate. Thin C ABI over MIT `rive-runtime` and Rive Renderer |
| `crates/riv-player` | Safe Rust host API: load, play, pause, seek, input, data binding, events, screenshot, signature diagnostics |
| `crates/riv-cli` | Agent CLI, JSON stdout contract, `AGENTS.md` scaffold, deterministic export and capture commands |
| `crates/riv-editor` | Minimal preview editor. No visual authoring tools |
| `vendor/rive-runtime` | Pinned MIT C++ runtime and renderer sources, with license notice |
| `testdata/` | Public runtime fixtures, golden exports, and screenshot seeds |
| `docs/` | Spec, agent contract, and later incompatibility notes |

### Format core

- Read and write `.riv` major 7, minor 6.
- Keep unknown objects and properties so newer files round-trip.
- Resolve the index spaces: components, animations, states, inputs, assets, artboards.
- Own the editable document: stable ids, asset bytes, and editor-only view state that is not written to `.riv`.
- Parse the text project and report diagnostics with file, line, column, code, and message.
- Import an existing `.riv`, preserve what the text format cannot yet author, and say so.

### Player

- Rust host API: load, play, pause, seek, pointer, key, gamepad, data-binding get/set, events, screenshot.
- Link MIT `rive-runtime` with scripting, audio, text, layout, and the Rive Renderer enabled.
- Turn on GPU Canvas where 3D, shaders, layer masks, or bitmap cache need it.
- Report when a file contains Luau or shaders that official runtimes will not run without a valid Rive signature.
- This player may run unsigned Luau or shaders only in a local tools build, and it must say that official product runtimes will refuse them. It must not claim a Rive signature.

### File format strategy

- **Runtime file:** `.riv` format 7.6, compatible with current official runtimes.
- **Editable project:** a folder of text, assets, and the manifest. `.riv` is the ship format.
- **Text interchange:** RML fragments as documented by Rive, plus documented extensions only when a current feature is missing from that public description.
- **Import:** open existing `.riv` files, preserve unknown objects, and report features the text format cannot yet author.
- **`.rev`:** not supported. Ask for a `.riv` export.
- **Versioning:** when Rive bumps the minor format, update the writer and keep reading older 7.x files.
- **Splash:** never insert a splash artboard, watermark flag, or Rive branding object on export.
- **Assets:** embedded and referenced assets are in scope. Hosted Rive CDN assets are preserved on import and reported. This stack does not operate Rive’s CDN.
- **Scripts:** write AnimaScript modules if a clean-room compiler can be built from public behavior and runtime tests. Keep Luau and shader bytes intact on import. Do not claim official runtimes will play newly authored unsigned Luau or shaders.

## Agent CLI contract

The CLI is the product Claude and Codex use. A new project writes `AGENTS.md` that describes the text format, the commands, and the check loop. The agent does not need the editor.

Binary name: `rive-stack`. Do not name the binary `rive`.

### Commands

| Command | Does | First usable release |
| --- | --- | --- |
| `create` | Scaffold a project: manifest, starter scene, assets folder, `AGENTS.md` | Phase 1 |
| `verify` | Parse and compile the project. Write nothing. Exit non-zero on errors | Phase 1 |
| `inspect` | Print the resolved scene and `problems` | Phase 1 |
| `schema` | Look up a type, searchable name, animatable properties, or bindable properties | Phase 1 |
| `export` | Write a splash-free `.riv`. Same inputs produce the same bytes | Phase 1 |
| `screenshot` | Render one frame to PNG, optionally after a driven sequence | Phase 1 |
| `import` | Read a `.riv` into the text project, preserving unknown data | Phase 1 |
| `preview` | Open the minimal editor on the project | Phase 2 |
| `sheet` | Render a contact sheet of frames across a timeline or state machine | Phase 2 |
| `drive` | Apply pointer, touch, key, gamepad, semantic action, data set, and time advance, then capture | Phase 2 for pointer and time; later phases add the remaining input kinds |
| `data-dump` | Write bound view-model values as JSON | Phase 4 |
| `semantics` | Write the accessibility tree as JSON | Phase 4 |
| `render-audio` | Write script or timeline audio as WAV, with no audio device | Phase 4 |
| `test` | Run test scripts when scripting is present | Phase 5 |

Phase 1 `drive` is not required. Phase 1 `screenshot` captures the default artboard at a documented time, default 0.

### Agent rules

- Text project is the source of truth. Split files are allowed. Ids are stable.
- `--format=json` prints one JSON object on stdout. Logs stay on stderr.
- Every diagnostic has `severity`, `code`, `file`, `line`, `column`, and `message`.
- Exit codes: `0` success, `1` compile or verify error, `2` usage error, `3` test failure.
- `export` is deterministic: stable object order, stable ids, no timestamps, no random asset names.
- `screenshot` and `sheet` use the runtime deterministic mode and a fixed seed when the file uses randomness.
- No account, no publish quota, no splash, no network requirement for local build.
- A clean `verify` does not prove the frame looks right. The agent loop is verify, inspect, screenshot or sheet.

### JSON envelope

`--format=json` writes exactly one object:

```json
{
  "ok": true,
  "command": "verify",
  "diagnostics": [],
  "result": {}
}
```

`ok` is false when the command fails. `diagnostics` is always an array. `result` holds command-specific data. Human text output is allowed when `--format=json` is absent. Logs never mix into stdout JSON.

### Text format

- Use publicly documented RML as the scene language, because agents already have a public description of it and official runtimes play the compiled `.riv`.
- A project manifest names the default artboard, assets, and script settings.
- Unknown RML is a warning or an error, never a silent drop.
- The format must be able to express every authoring row in the matrix. If public RML docs omit a type, add it from the MIT generated headers and document the addition.
- Phase 1’s starter scene is a valid artboard with size, origin, and a solid fill shape, so export and screenshot have a visible result. Later phases add authoring rows without changing the Phase 1 file layout.

### Project layout

```
project/
  rive-stack.toml    # manifest: default artboard, assets, script settings
  AGENTS.md          # agent loop, written by create
  scene/             # RML and split scene files
  assets/            # images, fonts, audio, blobs
```

`rive-stack.toml` is this stack’s manifest. It is not a Rive file.

## Minimal editor

The editor is a preview and a small-edit tool. It is not a Rive-style visual editor. It ships in Phase 2, after files can be written, validated, and played.

It can:

- Open a text project or a `.riv`.
- Play the default artboard and state machine through the same player.
- Show the hierarchy and the current property values.
- Change a small set of values: name, visibility, position, size, color, text string, and a bound data value.
- Write those edits back to the text project.
- Export the same splash-free `.riv` the CLI writes.

It does not include a pen tool, freehand tools, graph editor, state-machine graph, bone gizmos, layout drawing, or a script IDE. Those authoring tasks stay in the text project.

## Completeness matrix

Authoring means the text format and CLI can create and edit the feature. Playback means the player plays a file that uses it. The minimal editor is not required to author these features visually.

Sources: [feature support](https://rive.app/docs/feature-support), [docs index](https://rive.app/docs/llms.txt), [assets](https://rive.app/docs/editor/fundamentals/assets-overview), [layouts](https://rive.app/docs/editor/layouts/layouts-overview), [state machines](https://rive.app/docs/editor/state-machine/state-machine), [data binding properties](https://rive.app/docs/editor/data-binding/property-types), [converters](https://rive.app/docs/editor/data-binding/converters), [renderer](https://rive.app/docs/runtimes/choose-a-renderer/overview), [scripting security](https://rive.app/docs/scripting/security), [runtime format version](https://github.com/rive-app/rive-runtime/blob/main/include/rive/file.hpp).

### Drawing and structure

| Feature | Author | Play | Notes | Phase |
| --- | --- | --- | --- | --- |
| Artboards, size, origin, default state machine | Yes | Yes | Phase 1 authors a static artboard. Default state machine authoring is Phase 3 | 1 / 3 |
| Components and instances | Yes | Yes | | 2 |
| Bitmap cache on components | Yes | Yes | Needs GPU renderer | 5 |
| Groups, solos, origin | Yes | Yes | | 2 |
| Draw order, including keyed draw order | Yes | Yes | Static draw order in Phase 2. Keyed draw order in Phase 3 | 2 / 3 |
| Shapes, paths, parametric shapes | Yes | Yes | Phase 1 includes a solid parametric rectangle in the starter scene | 1 / 2 |
| Fills, strokes, caps, joins, fill rules, blend modes | Yes | Yes | Phase 1 includes solid fill | 1 / 2 |
| Inner and outer strokes | Yes | Yes | | 2 |
| Solid color, linear, radial, and angular gradients | Yes | Yes | Solid color in Phase 1 | 1 / 2 |
| Image paint and artboard paint | Yes | Yes | | 2 |
| Additive blending | Yes | Yes | | 2 |
| Trim, dash, effect groups | Yes | Yes | | 2 |
| Clipping and inverse clipping | Yes | Yes | | 2 |
| Layer masks, alpha and luminance | Yes | Yes | Rive Renderer | 2 play, 5 GPU completeness |
| Vector feathering | Yes | Yes | Rive Renderer | 2 play, 5 GPU completeness |
| Meshes on images and components | Yes | Yes | Component mesh needs renderer path | 3 |
| N-slice on images, vectors, and components | Yes | Yes | | 2 |
| Nested artboards and collapsed nested artboards | Yes | Yes | Format 7.6 deferral | 2 |
| Joysticks | Yes | Yes | | 3 |

### Text

| Feature | Author | Play | Notes | Phase |
| --- | --- | --- | --- | --- |
| Text, runs, styles, fonts | Yes | Yes | | 2 |
| Text modifiers | Yes | Yes | | 2 |
| Text follow path | Yes | Yes | | 2 |
| Text input | Yes | Yes | | 2 |
| Right-to-left text and layouts | Yes | Yes | Layout interaction is Phase 4 | 2 / 4 |
| Fallback fonts and text language | Yes | Yes | Host supplies fallback policy | 2 |
| Convert text to shapes | Yes | Yes | Authoring conversion writes paths | 2 |

### Assets

| Feature | Author | Play | Notes | Phase |
| --- | --- | --- | --- | --- |
| JPEG, PNG, WebP, with filter and wrap | Yes | Yes | | 2 |
| PSD import to layers | Yes | Yes | | 2 |
| SVG import to editable vectors | Yes | Yes | | 2 |
| TTF and OTF fonts | Yes | Yes | | 2 |
| MP3, WAV, FLAC, and audio clips | Yes | Yes | | 4 |
| Blob assets, including custom files and 3D model blobs | Yes | Yes | Scripts read blob bytes | 4, 3D playback in 5 |
| Embedded and referenced export | Yes | Yes | | 2 |
| Hosted CDN assets | Preserve | Report | Voyager hosting is out of scope | 1 preserve, later report |
| Out-of-band asset loading | Yes | Yes | Host supplies referenced assets | 2 |
| Lottie import | Optional | No | Official import is Enterprise-only. Not required for `.riv` completeness | optional |
| Flash `.fla` / XFL import | Optional | No | Convenience import, not a runtime feature | optional |

### Animation and state machines

| Feature | Author | Play | Notes | Phase |
| --- | --- | --- | --- | --- |
| Timelines, duration, fps, loop, work area, speed | Yes | Yes | | 3 |
| Keys, hold, linear, cubic, elastic interpolation | Yes | Yes | | 3 |
| Nested animations | Yes | Yes | | 3 |
| State machines, layers, entry, any, exit | Yes | Yes | | 3 |
| Animation states and blend states | Yes | Yes | | 3 |
| Transitions, conditions, exit time, duration | Yes | Yes | | 3 |
| Listeners: pointer, keyboard, gamepad, view model, event | Yes | Yes | View-model listeners complete in Phase 4 | 3 / 4 |
| Actions: view-model change, align target, focus, report event, scripted action | Yes | Yes | Scripted actions follow Phase 5 | 3 / 4 / 5 |
| Legacy state-machine inputs | Preserve | Yes | New work uses data binding | 1 preserve, 3 play |
| Events, including open URL and audio events | Yes | Yes | Runtime event listening is deprecated; still preserve and play | 4 |
| Focus traversal | Yes | Yes | | 4 |
| Gamepad | Yes | Yes | | 3 |

### Rigging

| Feature | Author | Play | Notes | Phase |
| --- | --- | --- | --- | --- |
| Bones and skinning | Yes | Yes | | 3 |
| IK constraint | Yes | Yes | | 3 |
| Distance, transform, translation, scale, rotation constraints | Yes | Yes | | 3 |
| Follow-path constraint | Yes | Yes | | 3 |
| Scroll constraint | Yes | Yes | | 4 |
| Constraint strength and order | Yes | Yes | | 3 |

### Layout

| Feature | Author | Play | Notes | Phase |
| --- | --- | --- | --- | --- |
| Layout containers, row, column, grid, stack | Yes | Yes | | 4 |
| Fixed, hug, fill, absolute and relative children | Yes | Yes | | 4 |
| Padding, gap, alignment, wrap | Yes | Yes | | 4 |
| Component leaf and layout sizing | Yes | Yes | | 4 |
| Scrolling | Yes | Yes | | 4 |
| Layout animation | Yes | Yes | | 4 |
| Fit mode layout at runtime | Yes | Yes | | 4 |

### Data binding

| Feature | Author | Play | Notes | Phase |
| --- | --- | --- | --- | --- |
| View models and instances | Yes | Yes | | 4 |
| Properties: number, string, boolean, color, trigger, enum | Yes | Yes | | 4 |
| Properties: image, font, blob, artboard, nested view model, list | Yes | Yes | | 4 |
| Binds, including two-way and target-to-source | Yes | Yes | | 4 |
| Global view models | Yes | Yes | | 4 |
| Property groups | Yes | Yes | | 4 |
| Stateful components | Yes | Yes | | 4 |
| Converters: pad, trim, to string, trailing zeros, string template | Yes | Yes | | 4 |
| Converters: round, calculate, range map, interpolator, formula, to number | Yes | Yes | | 4 |
| Converters: toggle, number to list, list to length, color interpolator | Yes | Yes | | 4 |
| Converter groups and script converters | Yes | Yes | Script converters follow the scripting rules | 4 / 5 |
| Data binding lists, images, artboards, and fonts | Yes | Yes | | 4 |

### Accessibility and input

| Feature | Author | Play | Notes | Phase |
| --- | --- | --- | --- | --- |
| Semantics | Yes | Yes | | 4 |
| Reduced motion via a bound property | Yes | Yes | Runtime does not apply this automatically | 4 |
| Pointer, touch, keyboard | Yes | Yes | CLI `drive` simulates these | 2 pointer and time, 3 keyboard, 4 touch |
| Deprecated nested text setters | Preserve | Yes | New work binds a string to a text run | 1 preserve |

### Scripting and GPU

| Feature | Author | Play | Notes | Phase |
| --- | --- | --- | --- | --- |
| AnimaScript protocols: node, layout, converter, path effect, transition condition, transition, listener action, blank, test, file format, text file format | Yes, if clean-room compiler is feasible | Yes | Unsigned today | 5 |
| Script inputs, custom properties, pointer events, data binding | Yes | Yes | | 5 |
| Luau scripts | Preserve | Conditional | Official runtimes need a Rive signature. This stack does not forge one | 1 preserve, 5 diagnostics |
| WGSL shaders and shader targets | Preserve source or compiled variants | Conditional | Official runtimes need a Rive signature | 1 preserve, 5 diagnostics |
| GPU Canvas, 3D, cameras, lights, shaders | Yes | Yes | Rive Renderer and GPU Canvas | 5 |
| Script fetch and `decodeFile` | Yes | Yes | Fetch stays off until the host enables it | 5 |
| Script tests | Yes | Yes | CLI `test` | 5 |

### Export and playback host

| Feature | Author | Play | Notes | Phase |
| --- | --- | --- | --- | --- |
| Splash-free `.riv` 7.6 | Yes | Yes | No watermark | 1 |
| Unlimited local files and exports | Yes | Yes | No monthly cap | 1 |
| Deterministic export and deterministic playback | Yes | Yes | Required for agent screenshots | 1 |
| File caching / deferred decode | No | Yes | Runtime host option | 6 if still missing |
| Rive account, Libraries, cloud renderer, `.rev` | No | No | Out of the completeness bar | never |

## Phase definitions

Each phase ends in a tagged release a user can download or build and run. Later phases add features and keep the previous release’s commands, project layout, JSON fields, and exported files working. A Phase 1 project still verifies, exports, and plays after Phase 6.

Shared interfaces for a phase land first. Parallel tracks start only after that interface issue is closed. A phase release issue closes the phase.

### Phase 1 — Format core, player host, and agent CLI

Usable on its own. No editor required.

Release contents:

- Frozen matrix, C++ playback exception, and legal rules in this spec.
- Rust `.riv` 7.6 read/write with corpus round-trip against public runtime test files.
- Playback of those files through the Rust host and MIT runtime, with the Rive Renderer.
- CLI `create`, `verify`, `inspect`, `schema`, `export`, `screenshot`, and `import`.
- JSON output, diagnostic objects, exit codes, and `AGENTS.md`.
- Starter scene: artboard plus a solid fill shape.

Done when a generated file plays in an official runtime, an official test file round-trips without losing unknown data, two exports of the same project are byte-identical, and `screenshot` writes a PNG through the same player host.

Phase 1 plays imported files that use later features when the MIT runtime can play them. It does not yet author those features. Import preserves unknown objects and reports them.

### Phase 2 — Drawing, text, assets, and minimal preview

Adds authoring for the drawing, text, and asset rows that Phase 1 does not cover. Ships the minimal editor. CLI `sheet` and `drive` work for pointer and time. `preview` opens the editor. Phase 1 commands keep working.

The Phase 2 contract is [interfaces/phase-2.md](interfaces/phase-2.md). Docs examples may author a short linear timeline so a contact sheet can show motion. State machines, listeners, bones, and rigs stay Phase 3.

## Documentation

The docs site is specified in [docs-site.md](docs-site.md). Human pages follow Diátaxis: tutorials, how-to guides, reference, and explanation. Agent pages are the same facts as markdown, indexed by `llms.txt`, with `AGENTS.md` describing the command loop. Every example shows the screenshot or contact sheet the CLI wrote.

### Phase 3 — Animation, state machines, and rigging

Timelines, state machines, listeners, actions, bones, meshes, joysticks, keyed draw order, and constraints are authorable in text and playable. `drive` gains keyboard and gamepad. Phase 1 and Phase 2 projects still export and play.

### Phase 4 — Layout, data, audio, and accessibility

Layouts, scrolling, full data binding, converters, lists, events, audio, focus, and semantics. CLI `data-dump`, `semantics`, and `render-audio` ship. `drive` gains touch, semantic action, and data set.

### Phase 5 — Scripting and GPU features

AnimaScript authoring if a clean-room compiler is feasible. If it is not feasible, the release still plays existing AnimaScript when the runtime build includes the VM, and it does not claim it can compile new scripts. GPU Canvas and renderer-only draw features work in the player. Luau and shader diagnostics say when official runtimes will refuse unsigned content. CLI `test` ships when script tests exist.

### Phase 6 — Parity release

Close remaining matrix gaps. Publish Rust source, license, builds, and a written incompatibility list. Released tools have no payment, splash, file cap, or animation-feature lock.

## Parallel work rules

- One interface issue per phase defines the types, files, and fixtures that tracks share.
- Tracks own disjoint crates or modules named in their issues.
- A track may read another track’s public API after the interface issue lands. It may not edit another track’s owned files.
- Integration belongs to the phase release issue, which starts after the phase tracks close.
- Issues are not assigned to people. Labels name the phase and the track.

## Risks

- **Format drift.** Rive can add minor-version objects. The writer must track runtime headers and keep unknown data.
- **Missing public defs.** Core JSON defs are not in the public runtime tree. Key numbers must come from MIT generated headers and the public spec, then be checked against real files.
- **Signing.** Official-runtime playback of newly authored Luau and shaders depends on Rive’s private key. This player can still play its own files and must say which policy it uses.
- **AnimaScript compiler.** `rasc` is not in the public runtime checkout. A clean-room compiler may slip. Until it exists, the stack can still play AnimaScript modules already in a `.riv` if the runtime build includes the Wasm VM.
- **Renderer scope.** Canvas2D-only playback is not complete. The player keeps the Rive Renderer.
- **C++ playback dependency.** The completeness bar currently requires the MIT C++ runtime.
- **FFI boundary.** Unsafe FFI stays in `crates/riv-runtime`.
- **Agent false confidence.** A clean `verify` does not prove the frame looks right.
- **OS signing.** Unsigned desktop builds trigger Gatekeeper or SmartScreen. That is separate from Rive’s splash, and should be documented.
