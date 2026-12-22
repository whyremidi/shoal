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
