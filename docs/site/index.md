# Shoal

Shoal is an open-source animation toolkit. A person or a coding agent edits a text project, checks it from the command line, exports a playable file, and captures frames.

A project is a folder: `shoal.toml`, `scene/*.rml`, and `assets/`. The CLI binary is `shoal`. Create, verify, inspect, schema, export, and import run locally. They need no account and no network.

Start with the [tutorial](tutorial.md). Agents should read [llms.txt](llms.txt) and the markdown twin of each page.

v0.4.0 ships layout, data binding, audio, accessibility, and the `data-dump`, `semantics`, and `render-audio` commands. The Phase 4 loop dumps bound values, reads the accessibility tree, and writes a WAV.

```bash
shoal create demo
shoal verify demo --format=json
shoal export demo --output demo.riv
shoal screenshot demo --output demo.png
```

```bash
shoal data-dump fixtures/phase4-release-layout-data --artboard Main --instance Default --format=json
shoal semantics fixtures/semantics-focus --format=json
shoal render-audio fixtures/cli-audio --output tone.wav --animation tone
```

The pictures in [examples](examples.md) were written by the CLI. Contact sheets for `18-slide`, `19-pulse`, `20-bounce`, and `21-ease` are four frames each.
