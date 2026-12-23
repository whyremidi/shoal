# Tutorial: make a picture

This lesson uses the command line. You edit text, then look at the PNG.

## 1. Create a project

Create a project, check it, export a playable file, and capture a frame:

```bash
shoal create demo
shoal verify demo --format=json
shoal export demo --output demo.riv
shoal screenshot demo --output demo.png
```

The starter project is a blue square. A project folder holds `shoal.toml`, `scene/main.rml`, `assets/`, and `AGENTS.md`.

## 2. Change the color

Open `demo/scene/main.rml` and change `colorValue` to `FFFF5533`.

## 3. Screenshot again

```bash
shoal screenshot demo --output demo.png
```

The square should turn orange.

A clean verify does not prove the frame looks right. Look at the PNG. `screenshot` renders through the same player host used for playback. It needs an OpenGL ES context through EGL.

After that, `examples/21-ease` through `examples/24-rig` show a cubic timeline, a click, a key press, and a skinned rig. Layout, data binding, audio, and accessibility are in the [how-to](how-to.md) guides.

## 4. Phase 4 loop

v0.4.0 adds layout, data binding, audio, and accessibility. From the repository root, dump bound values, read the accessibility tree, and render audio:

```bash
shoal data-dump fixtures/phase4-release-layout-data --artboard Main --instance Default --format=json
shoal semantics fixtures/semantics-focus --format=json
shoal render-audio fixtures/cli-audio --output tone.wav --animation tone
```

The dump prints `level` `160` and `label` `Shoal`. The tree lists Play and Pause as buttons. The WAV is the timeline beep. How-to guides cover layout fit, data set, semantic drive, and audio.
