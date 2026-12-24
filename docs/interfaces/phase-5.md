# Phase 5 interfaces

These types are the Phase 5 contract for scripting and GPU features. Phase 1 through Phase 4 commands, JSON, project layout, and the starter scene stay the same. A Phase 1 project still verifies and exports to the same bytes. Earlier fixtures still parse.

This issue freezes the contract. It does not compile AnimaScript, play GPU Canvas content, report the new diagnostics, or add the host flags, and it does not add `test` to the CLI. This stack does not forge a signature. It does not claim that official runtimes play newly authored unsigned Luau or shaders.

Type keys and property keys below come from the MIT generated headers. Tracks compile against those keys.

## `schema`

`shoal schema` keeps the Phase 1 JSON: `result.types` is an array of `{ "name", "type_key", "properties" }`. Each property is `{ "name", "key", "kind", "animatable", "bindable" }`. `--search`, `--animatable`, and `--bindable` keep working. An unknown name still returns an empty `types` array with exit 0.

Phase 5 adds the rows in this file. `Mesh` already has a row, and it stays unchanged. `Feather` is already authored in RML but has no row, and Phase 5 adds one. Every other exact-name lookup from an earlier phase returns what it returned before. A `--search` may also match new names.

## RML types

`ScriptAsset` is a root element beside artboards, the same way other assets are. A scripted object names its script, and its `ScriptInput*` children supply the script's inputs. An input's `name` is the input name the script declares.

`ScriptModuleAsset`, `TextAsset`, `ShaderAsset`, `FileAssetContents`, and `ScriptExport` are compiler or import records. RML does not author them.

`BitmapCache` and `LayerMask` are children of the component they apply to. `BitmapCache` uses `resolution` and `cacheFlags` (bit 0 enabled, bit 1 dither). `LayerMask` uses `source`, `maskFlags`, and `resolution`.

Unknown types and attributes stay warnings. They are not dropped silently. A project that names none of these types still verifies.

### Scripting

AnimaScript ships in a file as a `ScriptModuleAsset` (type key 1071) with `language` 1, holding a wasm module. `ScriptAsset` records name the scripts inside it by `folderPath/name`. `language` 0 is Luau compiled to wasm, which the pinned runtime refuses. A `ScriptAsset` is AnimaScript when it has no `FileAssetContents` of its own and the file carries a `language` 1 module. Every other `ScriptAsset` is Luau.

#### AnimaScript feasibility gate

The AnimaScript compiler, `rasc`, is not in the public runtime checkout. AnimaScript authoring ships only if a clean-room compiler passes every check:

1. It is built from public behavior and runtime tests, with no code from the closed Editor or CLI.
2. It writes a `ScriptModuleAsset` and `ScriptAsset` records that the pinned MIT runtime loads and runs.
3. Each protocol below that has a playback object has a fixture that runs in the player.
4. The same sources produce the same bytes.

The compiler track records pass or fail before any release note or help text claims compilation. If the gate fails, the release still plays existing AnimaScript when the runtime build includes the wasm VM, `verify` reports `script.compile_unsupported` for AnimaScript source, and the release does not claim it can compile scripts.

Playing AnimaScript needs a runtime built with `--scripting_vm=both`, which includes the wasm VM beside Luau. `scripts/build-runtime.sh` currently builds the Luau VM only, so the current build does not run AnimaScript modules.

A file that mixes AnimaScript and Luau must keep its Luau playing in a `--scripting_vm=both` build. Today's Luau-only build runs that Luau, so playback must not regress. The pinned runtime does not do this by itself: once a wasm module starts, `File::registerScripts` returns before it registers any Luau.

#### Protocols

`ScriptAsset` names its source file under `assets/` with `asset` and its protocol with `protocol`. `protocol` is a compiler hint and is not written to `.riv`.

| AnimaScript protocol | `protocol` | Playback object |
| --- | --- | --- |
| node | `node` | `ScriptedDrawable` |
| layout | `layout` | `ScriptedLayout` |
| converter | `converter` | `ScriptedDataConverter` |
| path effect | `pathEffect` | `ScriptedPathEffect` |
| transition condition | `transitionCondition` | `ScriptedTransitionCondition` |
| transition | `transition` | `ScriptedTransition` |
| listener action | `listenerAction` | `ScriptedListenerAction` |
| interpolator | `interpolator` | `ScriptedInterpolator` |
| blank | `blank` | none; a utility script with `isModule` true |
| test | `test` | none; run by `test` and left out of `export` |
| file format | `fileFormat` | none in the MIT headers |
| text file format | `textFileFormat` | none in the MIT headers |

`serializedImplementedMethods` is the bit set of methods a protocol script implements. The compiler writes it from the bits in the runtime's `OptionalScriptedMethods`. When a file omits it, the runtime assumes bits 0 to 20.

Scripted objects read `ScriptInput*` values, receive pointer events, and use data binding through the paths Phase 4 defines.

#### `fetch` and `decodeFile`

Script `fetch` stays off until the host enables it with `enable_fetch`. `context:decodeFile` decodes bytes the script already holds, and a file it decodes plays under the same signature policy as the file that decoded it. Luau scripts get neither one unless the runtime is built with `--with_rive_scriptnet`, which the current build does not pass.

### Preserve-only Luau and shaders

Luau `ScriptAsset` records, `ShaderAsset` records, and their `FileAssetContents` are preserve-only. `import` keeps the content bytes and any signature, and `export` writes them back unchanged. Phase 5 adds no RML or CLI path that writes Luau bytecode, shader source, shader variants, or a signature.

A signature is `FileAssetContents.signature`, or the signed header inside the content. This stack does not write, strip, rewrite, or verify it, and does not report content as signed by Rive.

Preserve-only limits authoring, not playback. Unsigned Luau and shaders keep running in the local tools build as they do today. The runtime build keeps `--with_rive_tools`, and the player keeps calling `File::import` without `requireSignedScripts`.

### GPU

Playback keeps the Rive Renderer. Canvas2D-only playback is not complete.

| Feature | Records | Needs |
| --- | --- | --- |
| Bitmap cache | `BitmapCache` | Rive Renderer and GPU Canvas |
| Layer mask, alpha and luminance | `LayerMask` | Rive Renderer and GPU Canvas |
| Vector feather | `Feather` | Rive Renderer |
| Image mesh | `Mesh` on an `Image` | Rive Renderer |
| Component mesh | `Mesh` on a `NestedArtboard` | Rive Renderer and GPU Canvas |
| Component N-slice | `NSlicer` on a `NestedArtboard` | Rive Renderer and GPU Canvas |
| Artboard paint | `PaintImage` with `artboard` | Rive Renderer and GPU Canvas |
| Custom shader | `ShaderAsset` | GPU Canvas; see the signature diagnostics |
| 3D, camera, and light | scripts, `ShaderAsset`, `BlobAsset` | GPU Canvas |

The MIT headers have no 3D, camera, or light core type. Those are script and shader content that draws into a GPU Canvas, with model bytes carried in a `BlobAsset`. Scripts reach the GPU Canvas through `context:gpuCanvas()`.

The pinned runtime draws component meshes, component N-slices, and artboard paints by rasterizing the source artboard into an offscreen GPU canvas. Without one, a mesh or N-slice component draws undeformed, and the paint does not show its artboard.

The player turns GPU Canvas on for a file that has a `BitmapCache`, a `LayerMask`, a component mesh, a component N-slice, an artboard paint, or a `ShaderAsset`, or whose script asks for `context:gpuCanvas()`. The host flag `enable_gpu_canvas` can turn it off. When a file needs GPU Canvas and the flag is off, or the host has no GPU render context, the player reports `gpu.unavailable` and does not claim the frame is complete.

`riv-runtime` already compiles with `RIVE_CANVAS`, `RIVE_ORE`, and `ORE_BACKEND_GL`. Those defines are not evidence that GPU Canvas playback works. The GPU track proves each row above with a fixture.

## Host flags

The player host takes one set of flags, `HostFlags` in `riv-player`. A project sets them in `shoal.toml`. A `.riv` input uses the defaults.

| Flag | Manifest table | Default | Effect |
| --- | --- | --- | --- |
| `enable_gpu_canvas` | `[gpu]` | `true` | Allow GPU Canvas for files that need it |
| `enable_fetch` | `[scripts]` | `false` | Allow script `fetch` |

Both keys are optional. `create` and `import` keep writing the Phase 1 manifest.

`enable_unsigned_local` is the existing script host flag under `[scripts]`. The manifest parser reads it, and nothing enforces it. Phase 5 keeps it that way: it is not a `HostFlags` field, and unsigned Luau and shaders run whether it is `true` or `false`, for a project or a `.riv`.

With `enable_fetch` false, the host installs no network transport and turns fetch off on the wasm VM, so every request is denied.

A playback build never passes `--with_rive_test_signature`. That option trusts a public test key.

## Name references

Earlier name references stay. Phase 5 adds:

| Attribute | On | Resolves to |
| --- | --- | --- |
| `script` | `ScriptedDrawable`, `ScriptedLayout`, `ScriptedDataConverter`, `ScriptedPathEffect`, `ScriptedListenerAction`, `ScriptedTransitionCondition`, `ScriptedTransition`, `ScriptedInterpolator` | `ScriptAsset` name, written as `scriptAssetId` |
| `asset` | `ScriptAsset` | AnimaScript source file |
| `artboard` | `ScriptInputArtboard` | artboard name |
| `component` | `ScriptInputComponent` | artboard object |
| `path` | `ScriptInputViewModelProperty` | view-model property path |
| `source` | `LayerMask` | artboard object |

## Schema rows

Each row is a `schema` type. `type_key` is the MIT type key. Bindable and animatable flags follow the generated headers: a property the runtime marks bindable is bindable, and a property the runtime marks interpolating is animatable.

| Type | type_key |
| --- | --- |
| `ScriptAsset` | 529 |
| `ScriptModuleAsset` | 1071 |
| `ShaderAsset` | 970 |
| `TextAsset` | 971 |
| `FileAssetContents` | 106 |
| `ScriptedDrawable` | 603 |
| `ScriptedLayout` | 637 |
| `ScriptedDataConverter` | 629 |
| `ScriptedPathEffect` | 640 |
| `ScriptedListenerAction` | 646 |
| `ScriptedTransitionCondition` | 647 |
| `ScriptedTransition` | 110 |
| `ScriptedInterpolator` | 972 |
| `ScriptInputNumber` | 611 |
| `ScriptInputString` | 627 |
| `ScriptInputBoolean` | 631 |
| `ScriptInputColor` | 626 |
| `ScriptInputTrigger` | 618 |
| `ScriptInputViewModelProperty` | 612 |
| `ScriptInputArtboard` | 621 |
| `ScriptInputBytes` | 195 |
| `ScriptInputComponent` | 199 |
| `ScriptInputVector` | 205 |
| `ScriptExport` | 198 |
| `BitmapCache` | 136 |
| `LayerMask` | 154 |
| `Feather` | 533 |
| `Mesh` | 109 |

`ScriptAsset` stays type key 529, `ShaderAsset` stays type key 970, and `FileAssetContents` stays type key 106. Those are the keys the format reader and the current diagnostics use.

Selected property keys tracks must emit:

| Type | Property | key | kind |
| --- | --- | --- | --- |
| `ScriptAsset` | `name` | 203 | string |
| `ScriptAsset` | `folderPath` | 926 | string |
| `ScriptAsset` | `generatorFunctionRef` | 893 | uint |
| `ScriptAsset` | `isModule` | 914 | bool |
| `ScriptAsset` | `serializedImplementedMethods` | 1022 | uint |
| `ScriptModuleAsset` | `name` | 203 | string |
| `ScriptModuleAsset` | `language` | 1087 | uint |
| `ShaderAsset` | `name` | 203 | string |
| `ShaderAsset` | `folderPath` | 926 | string |
| `TextAsset` | `folderPath` | 926 | string |
| `FileAssetContents` | `bytes` | 212 | bytes |
| `FileAssetContents` | `signature` | 911 | bytes |
| `ScriptedDrawable` | `scriptAssetId` | 848 | id |
| `ScriptedLayout` | `scriptAssetId` | 848 | id |
| `ScriptedTransition` | `scriptAssetId` | 848 | id |
| `ScriptedTransition` | `activeComponentId` | 273 | id |
| `ScriptedTransition` | `listSource` | 414 | id |
| `ScriptedDataConverter` | `scriptAssetId` | 892 | id |
| `ScriptedPathEffect` | `scriptAssetId` | 912 | id |
| `ScriptedListenerAction` | `scriptAssetId` | 930 | id |
| `ScriptedTransitionCondition` | `scriptAssetId` | 931 | id |
| `ScriptedInterpolator` | `scriptAssetId` | 1015 | id |
| `ScriptInputNumber` | `propertyValue` | 243 | float |
| `ScriptInputString` | `propertyValue` | 246 | string |
| `ScriptInputBoolean` | `propertyValue` | 245 | bool |
| `ScriptInputColor` | `propertyValue` | 836 | color |
| `ScriptInputTrigger` | `propertyValue` | 870 | uint |
| `ScriptInputViewModelProperty` | `dataBindPathIds` | 866 | bytes |
| `ScriptInputArtboard` | `artboardId` | 876 | id |
| `ScriptInputBytes` | `propertyValue` | 1135 | bytes |
| `ScriptInputComponent` | `componentId` | 1138 | id |
| `ScriptInputVector` | `x` | 1144 | float |
| `ScriptInputVector` | `y` | 1145 | float |
| `ScriptInputVector` | `z` | 1146 | float |
| `ScriptExport` | `bytes` | 1136 | bytes |
| `BitmapCache` | `resolution` | 417 | float |
| `BitmapCache` | `cacheFlags` | 418 | uint |
| `LayerMask` | `sourceId` | 459 | id |
| `LayerMask` | `maskFlags` | 460 | uint |
| `LayerMask` | `resolution` | 458 | float |
| `Feather` | `space` | 748 | uint |
| `Feather` | `strength` | 749 | float |
| `Feather` | `offsetX` | 750 | float |
| `Feather` | `offsetY` | 751 | float |
| `Feather` | `inner` | 752 | bool |
| `Mesh` | `triangles` | 223 | bytes |

`ScriptInput*` and `ScriptExport` rows also keep the component `name` 4.

## Diagnostics

Every diagnostic keeps the object `{ "severity", "code", "file", "line", "column", "message" }`. For a `.riv`, `file` is its path and `line` and `column` are 1.

These codes are shared by all Phase 5 tracks:

| Code | Severity | Reported by | Meaning |
| --- | --- | --- | --- |
| `signature.required` | warning | `import` | The file holds Luau or shader content that needs a Rive signature |
| `signature.luau` | warning | `verify`, `inspect`, player host | The file holds Luau |
| `signature.shader` | warning | `verify`, `inspect`, player host | The file holds shaders |
| `script.compile_unsupported` | error | `verify`, `inspect`, `export`, `test` | AnimaScript source is present and this release has no compiler |
| `script.unavailable` | error from `test`, otherwise warning | `test`, player host | The runtime build has no VM for a script |
| `gpu.unavailable` | warning | player host | The file needs GPU Canvas and the host cannot provide it |

Official product runtimes refuse unsigned Luau or shaders. `verify` and `inspect` say so with `signature.luau` or `signature.shader`, and the message says that this stack does not forge or claim a Rive signature. They report the code whenever that content is present, because this stack does not verify signatures. AnimaScript needs no signature, so a `ScriptModuleAsset` and the AnimaScript `ScriptAsset` records that use it get neither code.

The signature codes are warnings. Whether a signature is missing, invalid, or present, they never stop playback, `export`, or `test`, and they do not make `verify` fail. `inspect` lists them in `diagnostics` and `result.problems`, for a project or a `.riv`. The `signatures` array in `screenshot` JSON keeps its `{ "code", "message" }` rows.

## `test`

```text
shoal test <project-or-riv>
```

The command compiles the project, runs every `test` protocol script on the player's script VM under the host flags, and reports each case. `export` leaves test scripts out, so a `.riv` input normally has none. `--format=json` uses the Phase 1 envelope. `command` is `test`.

```json
{
  "ok": false,
  "command": "test",
  "diagnostics": [],
  "result": {
    "passed": 1,
    "failed": 1,
    "tests": [
      { "name": "math/adds", "ok": true, "message": "" },
      { "name": "math/subtracts", "ok": false, "message": "expected 1, got 2" }
    ]
  }
}
```

`name` is the script name and the case name joined with `/`. Rows follow script file order and then case order. `passed` plus `failed` is the number of rows. `message` is empty for a passing case. The output carries no timings, so the same inputs print the same JSON.

| Result | `ok` | Exit |
| --- | --- | --- |
| Every case passes, or there are no test scripts | true | 0 |
| Any case fails | false | exit code 3 |
| Compile error or missing script support | false | 1 |
| Usage error | false | 2 |

Missing script support exits with a diagnostic: `script.compile_unsupported` when the release cannot compile the test source, or `script.unavailable` when the runtime build cannot run it. `result` then has `passed` 0, `failed` 0, and an empty `tests` array.

## Compatibility

- Phase 1 starter export bytes do not change.
- Phase 1 through Phase 4 fixtures still parse, verify, and export.
- Earlier commands keep their JSON fields and exit codes. Exit codes stay 0, 1, 2, and 3.
- Import and export keep unknown data, Luau, shaders, and signatures.
- Unsigned Luau and shaders keep playing as they do today.
- Export stays deterministic and splash-free.
- This stack is not official Rive. It reads and writes `.riv` files that current runtimes can play.
