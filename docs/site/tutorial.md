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

After that, `examples/21-ease` through `examples/24-rig` show a cubic timeline, a click, a key press, and a skinned rig. Layout, data binding, and audio are in the [how-to](how-to.md) guides.
