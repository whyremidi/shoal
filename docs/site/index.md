# Shoal

Unofficial tools for `.riv` files. This is not official Rive.

Start with the [tutorial](tutorial.md). Agents should read [llms.txt](llms.txt) and the markdown twin of each page.

v0.4.0 ships layout, data binding, audio, accessibility, and the `data-dump`, `semantics`, and `render-audio` commands. The Phase 4 loop dumps bound values, reads the accessibility tree, and writes a WAV.

```bash
shoal data-dump fixtures/phase4-release-layout-data --artboard Main --instance Default --format=json
shoal semantics fixtures/semantics-focus --format=json
shoal render-audio fixtures/cli-audio --output tone.wav --animation tone
```

The pictures in [examples](examples.md) were written by the CLI.
