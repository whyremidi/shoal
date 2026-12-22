# Changelog

## 0.3.0

Phase 3.

- Cubic, elastic, hold, and linear timeline keys, plus work area, nested animation, and keyed `length`, `drawableFlags`, and draw order.
- Import reports authored Phase 2 and Phase 3 types as authored. Draw rules write the active target and placement.
- State machines, inputs, layers, transitions, conditions, blends, listeners, and bool, number, trigger, align, and fire-event actions.
- Bones, skins, weights, meshes, joysticks, and IK, distance, transform, translation, scale, rotation, and follow-path constraints.
- `drive` sends keyboard and gamepad input. A file with a state machine advances that machine when `time` or `sheet` names no animation.
- Phase 1 starter export bytes and Phase 2 pointer `drive` stay the same.
- `schema` lists the Phase 2 and Phase 3 type names.

## 0.2.0

Phase 2.

- Drawing, text, assets, nested artboards, and a short linear timeline.
- `sheet`, pointer `drive`, and `preview`.
- Docs examples and the agent loop.

## 0.1.0-alpha.1

Phase 1 alpha.

- Rust `.riv` 7.6 reader and deterministic writer with unknown-data preservation.
- Text project parser for the starter artboard, rectangle, and solid fill.
- Agent CLI `create`, `verify`, `inspect`, `schema`, `export`, `screenshot`, and `import`.
- JSON diagnostics and exit codes 0, 1, and 2.
- Player host over the MIT runtime, with screenshot through that host when the runtime libraries are linked.
- Generated files play in the official MIT runtime goldens renderer.
