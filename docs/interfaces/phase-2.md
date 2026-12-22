# Phase 2 interfaces

These types are the Phase 2 contract. Phase 1 commands, JSON, project layout, and the starter scene stay the same. A Phase 1 project still verifies and exports to the same bytes.

## RML types

Drawing and structure: `Node`, `Group`, `Solo`, `Shape`, `Rectangle`, `Ellipse`, `Triangle`, `Polygon`, `Star`, `PointsPath`, `StraightVertex`, `CubicDetachedVertex`, `CubicAsymmetricVertex`, `Fill`, `Stroke`, `SolidColor`, `LinearGradient`, `RadialGradient`, `AngularGradient`, `GradientStop`, `PaintImage`, `ClippingShape`, `TrimPath`, `DashPath`, `Dash`, `Feather`, `GroupEffect`, `TargetEffect`, `DrawRules`, `DrawTarget`, `NestedArtboard`, `Image`, `NSlicer`, `Axis`.

`Fill` and `Stroke` accept `blendMode`, `isVisible`, and `additiveAmount`. Blend mode names are `inherit`, `srcOver`, `multiply`, `screen`, `overlay`, `darken`, `lighten`, `colorDodge`, `colorBurn`, `hardLight`, `softLight`, `difference`, `exclusion`, `hue`, `saturation`, `color`, `luminosity`, and `additive`. `TrimPath` `mode` is `sequential` or `synchronized`. A missing mode writes `sequential`, because the runtime rejects mode `0`. `GroupEffect` is a child of a `Fill` or `Stroke`. `TargetEffect` is a child of another paint and names that group with `target`.

`PaintImage` multiplies the paint it belongs to. When that `Fill` or `Stroke` has no `SolidColor` or gradient, export writes a white `SolidColor` so the image or artboard paint is visible. The player rasterizes an artboard paint source before it samples that paint.

Text: `Text`, `TextValueRun`, `TextStylePaint`, `TextModifierGroup`, `TextModifierRange`, `TextFollowPathModifier`, `TextInput`, `TextInputText`, `TextInputCursor`.

A `TextModifierGroup` with no `TextModifierRange` exports a range from 0 to 1, because follow path coverage stays zero without a range. `TextInput` needs a font. Export writes a `TextStylePaint`, `TextInputText`, and `TextInputCursor` when those children are omitted, using `font` and `fontSize` on the input or the project's only font. Text with `convert="shapes"` writes closed paths whose top sits on the text position.

Assets: `ImageAsset`, `FontAsset`, `FileAssetContents`. RML may also name an asset file with `asset` or `font`.

Animation for docs examples: `LinearAnimation`, `KeyedObject`, `KeyedProperty`, `KeyFrameDouble`. State machines, bones, and listeners are Phase 3.

`shoal schema <Type> --format=json` lists each type named above.

Unknown types and attributes stay warnings. They are not dropped silently.

## Name references

These attributes name another object. The compiler resolves the name to the artboard object id, or to the file asset index.

| Attribute | On | Resolves to |
| --- | --- | --- |
| `source` | `ClippingShape` | clipping shape or path |
| `active` | `Solo` | active child |
| `style` | `TextValueRun` | `TextStylePaint` |
| `font` | `TextStylePaint` | font asset file |
| `asset` | `Image`, `PaintImage` | image asset file |
| `artboard` | `NestedArtboard`, `PaintImage` | artboard name |
| `target` | `TextFollowPathModifier`, `DrawTarget`, `DrawRules`, `TargetEffect` | shape, drawable, draw target, or group effect |
| `placement` | `DrawTarget` | `before` or `after` the target drawable |

`DrawTarget` is a child of `DrawRules`. `DrawRules` `target` names the active `DrawTarget`.
| `object` | `KeyedObject` | animated object |
| `property` | `KeyedProperty` | property name such as `x`, `y`, `opacity`, `rotation` |

## Assets

Supported files in `assets/`: PNG, JPEG, WebP, SVG, PSD, TTF, OTF.

- Embedded export writes `FileAssetContents` bytes into the `.riv`.
- `embed="false"` on an `Image` or font style writes the asset without bytes. The player loads the file from the project directory, the directory beside the `.riv`, `assets/`, then `<name>.assets/`.
- SVG compiles to editable paths.
- PSD compiles to one image per layer.
- A hosted CDN uuid on import is preserved and reported. This stack does not fetch the CDN.

## `sheet`

```text
shoal sheet <project-or-riv> --output sheet.png [--animation name] [--frames 8] [--columns 4]
```

JSON `result`: `path`, `width`, `height`, `frames`, `times`, `animation`.

The sheet is a PNG grid. Capture uses the player host, deterministic mode, and seed 1 unless `--seed` is set.

## `drive`

```text
shoal drive <project-or-riv> --script drive.txt --output frame.png
```

Script lines:

```text
time <seconds>
pointer move <x> <y>
pointer down <x> <y>
pointer up <x> <y>
```

JSON `result`: `path`, `width`, `height`, `hit`, `hitName`, `time`.

Pointer events go to the default state machine when the file has one. `hit` is true when that pointer hits a drawable, even if the runtime added an empty state machine with no listeners. `hitName` is the drawable name. Time advance applies the named or first linear animation when one exists, and also advances the state machine. Keyboard, gamepad, touch, semantic actions, and data set stay in later phases. The player captures the manifest default artboard, not merely the first artboard in the file.

## Editor and `preview`

```text
shoal preview <project> [--port 4173]
shoal preview <project> --set <object> <attribute> <value> --save
```

The editor opens a text project or a `.riv`. It plays through `riv-player`, shows hierarchy and properties, and can change name, visibility, position, size, color, and text. `--set` writes the change back to the RML. Editor export uses the same compiler as `shoal export`.

The editor has no pen tool, graph editor, state-machine canvas, bone gizmos, or script IDE.

## Compatibility

- Phase 1 starter export bytes do not change.
- `screenshot` still captures the default artboard at the requested time.
- Exit codes stay 0, 1, 2, and 3.
