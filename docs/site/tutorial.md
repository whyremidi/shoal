# Tutorial: make a picture

This lesson uses the command line. You edit text, then look at the PNG.

```bash
shoal create demo
shoal verify demo --format=json
shoal export demo --output demo.riv
shoal screenshot demo --output demo.png
```

The starter project is a blue square. Open `demo/scene/main.rml` and change `colorValue` to `FFFF5533`. Screenshot again. The square should turn orange.

A clean verify does not prove the frame looks right. The screenshot does.

After that, `examples/21-ease` through `examples/24-rig` show a cubic timeline, a click, a key press, and a skinned rig.

## Phase 4 loop

v0.4.0 adds layout, data binding, audio, and accessibility. From the repository root, dump bound values, read the accessibility tree, and render audio:

```bash
shoal data-dump fixtures/phase4-release-layout-data --artboard Main --instance Default --format=json
shoal semantics fixtures/semantics-focus --format=json
shoal render-audio fixtures/cli-audio --output tone.wav --animation tone
```

The dump prints `level` `160` and `label` `Shoal`. The tree lists Play and Pause as buttons. The WAV is the timeline beep. How-to guides cover layout fit, data set, semantic drive, and audio.
