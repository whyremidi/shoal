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
shoal screenshot demo --output fit-layout.png --width 200 --height 200 --fit layout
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

## Render timeline audio

An `AudioAsset` names an MP3, WAV, or FLAC file and may set `volume`. A clip is an `AudioAsset` whose bytes are the clipped range. Embedded export writes the clip bytes. Referenced export keeps a name the loader can open. `BlobAsset` stores a custom file the same way. `AudioEvent` names its sound with `asset`. `OpenUrlEvent` uses `url` and `target` (`blank` or `self`). A timeline fires audio with `KeyFrameCallback`.

`render-audio` mixes timeline and event audio and writes a PCM 16-bit WAV. It needs no audio device. Script audio is not mixed.

```bash
shoal render-audio demo --output demo.wav
shoal schema AudioAsset --format=json
```

## Import a playable file

```bash
shoal import demo.riv --project imported
```

`import` reads a `.riv` file back into a text project and keeps data the text format does not author yet.
