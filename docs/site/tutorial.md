# Tutorial: make a picture

This lesson uses the command line. You edit text, then look at the PNG.

```bash
rive-stack create demo
rive-stack verify demo --format=json
rive-stack export demo --output demo.riv
rive-stack screenshot demo --output demo.png
```

The starter project is a blue square. Open `demo/scene/main.rml` and change `colorValue` to `FFFF5533`. Screenshot again. The square should turn orange.

A clean verify does not prove the frame looks right. The screenshot does.
