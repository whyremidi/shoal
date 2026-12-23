# How to

## Capture motion

Author a `LinearAnimation`, then:

```bash
shoal sheet demo --output sheet.png --animation slide --frames 4 --columns 4
```

## Change one color

```bash
shoal preview demo --set Color colorValue FF00AA00 --save
```

## Drive a pointer

```bash
shoal drive demo --script drive.txt --output frame.png
```

`drive.txt` lines are `time`, `pointer move`, `pointer down`, and `pointer up`. A click listener fires on pointer up.

## Drive a key or a gamepad

```text
key down space
time 0.3
```

```text
gamepad connect 0
gamepad button 0 0 down
time 0.3
```

The listener target needs `FocusData`. When `--animation` is omitted and the file has a state machine, `time` advances that machine.

## Fit a layout to the viewport

An artboard or a `LayoutComponent` is a layout container. It names a `LayoutComponentStyle` with `style`. `layoutType` is `row`, `column`, `grid`, or `stack`. Sizing uses `layoutWidthScaleType` and `layoutHeightScaleType`: `fixed`, `hug`, or `fill`. A shape, text, or image joins its parent layout with a `LayoutParticipant` child.

A scroll view clips its content and places a `ScrollConstraint` on the scrolling content. `interactive="true"` lets the view scroll.

Resize the artboard to the screenshot size:

```bash
shoal screenshot fixtures/phase4-release-layout-data --output fit-layout.png --width 200 --height 200 --fit layout
shoal schema LayoutComponent --format=json
shoal schema ScrollConstraint --format=json
```

`--width 200 --height 200 --fit layout` writes a 200 by 200 PNG.

## Bind a view-model value

An artboard names a view model. A bind copies a view-model value onto a property while the file plays. Directions include `toTarget`, `toSource`, and `twoWay`. A global view model is shared instead of belonging to one artboard.

Converters include pad, trim, to-string, round, calculate, range map, interpolator, formula, to-number, boolean negate, number-to-list, list length, and trigger. A converter group runs its items in order. Script converters are rejected.

In `fixtures/data-number-bind`, the rectangle width stays `40` in the export and follows the bound value `320` during playback.

```bash
shoal verify fixtures/data-number-bind --format=json
shoal screenshot fixtures/data-number-bind --output /tmp/bind.png
shoal schema ViewModel --format=json
shoal schema Shape --bindable --format=json
```

Look at the PNG. The bound rectangle should be wider than the authored `40`.

## Dump bound values

```bash
shoal data-dump fixtures/phase4-release-layout-data --artboard Main --instance Default --format=json
```

That dump prints `level` `160` and `label` `Shoal`. `drive` can change a live value on `fixtures/cli-data-dump`:

```text
data set speed 320
time 0
```

The bound bar is wider in that capture. `data fire` fires a trigger.

## Read the accessibility tree

`SemanticData` names a role and a label on its target. `FocusData` can set `canFocus`, `canTouch`, `canTraverse`, and `edgeBehavior`.

```bash
shoal semantics fixtures/semantics-focus --format=json
```

Play and Pause appear as buttons. A hidden node stays out of the tree. Use a listed node id in `drive`:

```text
semantic tap 1
time 0.1
```

`semantic focus` requests focus. `semantic clear` clears it. Touch lines are `touch down`, `touch move`, `touch up`, and `touch cancel`.

## Render timeline audio

An `AudioAsset` names an MP3, WAV, or FLAC file and may set `volume`. A clip is an `AudioAsset` whose bytes are the clipped range. Embedded export writes the clip bytes. Referenced export keeps a name the loader can open. `BlobAsset` stores a custom file the same way. `AudioEvent` names its sound with `asset`. `OpenUrlEvent` uses `url` and `target` (`blank` or `self`). A timeline fires audio with `KeyFrameCallback`.

`render-audio` mixes timeline and event audio and writes a PCM 16-bit WAV. It needs no audio device. Script audio is not mixed.

```bash
shoal render-audio fixtures/cli-audio --output tone.wav --animation tone
shoal schema AudioAsset --format=json
```

Name `--animation` when the timeline fires the sound.

## Import a playable file

```bash
shoal import demo.riv --project imported
```

`import` reads a `.riv` file back into a text project and keeps data the text format does not author yet.
