# Shoal

Shoal is an open-source animation toolkit. A person or a coding agent edits a text project, checks it from the command line, exports a playable file, and captures frames.

A project is a folder: `shoal.toml`, `scene/*.rml`, and `assets/`. The CLI binary is `shoal`. Create, verify, inspect, schema, export, and import run locally. They need no account and no network.

Start with the [tutorial](tutorial.md). Agents should read [llms.txt](llms.txt) and the markdown twin of each page.

Current `main` authors layout, data binding, and audio. The latest tagged release is v0.3.0. Layout, data binding, and audio are not in that tag.

```bash
shoal create demo
shoal verify demo --format=json
shoal export demo --output demo.riv
shoal screenshot demo --output demo.png
```

The pictures in [examples](examples.md) were written by the CLI. Contact sheets for `18-slide`, `19-pulse`, `20-bounce`, and `21-ease` are four frames each.
