# Agent notes

This repository is the unofficial Open Rive stack. It is not official Rive.

## Loop

1. Edit a text project: `rive-stack.toml`, `scene/*.rml`, and `assets/`.
2. `rive-stack verify <project> --format=json`
3. `rive-stack inspect <project> --format=json`
4. `rive-stack export <project> --output out.riv`
5. `rive-stack screenshot <project> --output out.png`
6. For motion, `rive-stack sheet <project> --output sheet.png --animation <name>`
7. For a pointer, `rive-stack drive <project> --script drive.txt --output frame.png --format=json` and read `result.hit` and `result.hitName`.
8. `rive-stack schema Ellipse --format=json` lists a Phase 2 type.

A clean verify does not prove the frame looks right. Look at the PNG.

## Commands

`create`, `verify`, `inspect`, `schema`, `export`, `screenshot`, `import`, `sheet`, `drive`, `preview`.

`--format=json` writes one object on stdout. Exit codes: 0 success, 1 compile or verify error, 2 usage error, 3 test failure.

## Docs

- Spec: `docs/spec.md`
- Phase 2 contract: `docs/interfaces/phase-2.md`
- Docs site contract: `docs/docs-site.md`
- Examples: `examples/`

## Rules

- Do not copy the closed Rive editor or CLI.
- Do not insert a splash, watermark, or Rive branding.
- Do not forge signatures.
- Export is deterministic.
- State machines, bones, and listeners are Phase 3. Phase 2 can author drawing, text, assets, and a short linear timeline for docs examples.
