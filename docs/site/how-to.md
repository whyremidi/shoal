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

An artboard or a `LayoutComponent` is a layout container. It names a `LayoutComponentStyle` with `style`. `layoutType` is `row`, `column`, `grid`, or `stack`. A shape, text, or image joins its parent layout with a `LayoutParticipant` child.

```bash
shoal screenshot fixtures/phase4-release-layout-data --output fit-layout.png --width 200 --height 200 --fit layout
shoal schema LayoutComponent --format=json
```

`--width 200 --height 200 --fit layout` writes a 200 by 200 PNG.

## Dump bound values

An artboard names a view model. A bind copies a view-model value onto a property while the file plays.

```bash
shoal data-dump fixtures/phase4-release-layout-data --artboard Main --instance Default --format=json
```

That dump prints `level` `160` and `label` `Shoal`. `drive` can change a live value on `fixtures/cli-data-dump`:

```text
data set speed 320
time 0
```

The bound bar is wider in that capture. `data fire` fires a trigger. Script converters are rejected.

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

`render-audio` mixes timeline and event audio and writes a PCM 16-bit WAV. It needs no audio device. Script audio is not mixed.

```bash
shoal render-audio fixtures/cli-audio --output tone.wav --animation tone
```

Name `--animation` when the timeline fires the sound.
