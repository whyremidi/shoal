# Agent notes

This repository is Shoal. It authors and plays `.riv` files. It is not official Rive.

## Loop

1. Edit a text project: `shoal.toml`, `scene/*.rml`, and `assets/`.
2. `shoal verify <project> --format=json`
3. `shoal inspect <project> --format=json`
4. `shoal export <project> --output out.riv`
5. `shoal screenshot <project> --output out.png`
6. For motion, `shoal sheet <project> --output sheet.png --animation <name>`
7. For a pointer, `shoal drive <project> --script drive.txt --output frame.png --format=json` and read `result.hit` and `result.hitName`.
8. For keys, `drive.txt` may use `key down|up <name>` and `gamepad connect|button|axis|disconnect`. A keyboard or gamepad listener needs `FocusData` on its target.
9. `shoal schema StateMachine --format=json` lists a Phase 3 type. The Phase 3 contract is `docs/interfaces/phase-3.md`.
10. For layout, `shoal screenshot <project> --output fit-layout.png --width 200 --height 200 --fit layout`.
11. For bound values, `shoal data-dump <project> --artboard <name> --instance <name> --format=json`. `drive.txt` may use `data set <path> <value>` and `data fire <path>`.
12. For accessibility, `shoal semantics <project> --format=json`. `drive.txt` may use `touch down|move|up|cancel` and `semantic tap|increase|decrease|focus|clear`.
13. For audio, `shoal render-audio <project> --output out.wav --animation <name>`.
14. The Phase 4 contract is `docs/interfaces/phase-4.md`.

A clean verify does not prove the frame looks right. Look at the PNG.

## Commands

`create`, `verify`, `inspect`, `schema`, `export`, `screenshot`, `import`, `sheet`, `drive`, `data-dump`, `semantics`, `render-audio`, `preview`.

`--format=json` writes one object on stdout. Exit codes: 0 success, 1 compile or verify error, 2 usage error, 3 test failure.

## Docs

- Spec: `docs/spec.md`
- Phase 2 contract: `docs/interfaces/phase-2.md`
- Phase 3 contract: `docs/interfaces/phase-3.md`
- Phase 4 contract: `docs/interfaces/phase-4.md`
- Docs site contract: `docs/docs-site.md`
- Examples: `examples/`

## Rules

- Do not copy the closed Rive editor or CLI.
- Do not insert a splash, watermark, or Rive branding.
- Do not forge signatures.
- Export is deterministic.
- Phase 3 authors timelines with cubic and elastic keys, state machines, listeners, bones, meshes, joysticks, and constraints.
- Phase 4 authors layout, data binding, audio, events, focus, and semantics. `data-dump`, `semantics`, and `render-audio` ship in v0.4.0. Scripting and GPU completeness stay later phases.
