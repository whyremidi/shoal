# Explanation

Shoal is an open-source animation toolkit. A person or a coding agent edits a text project, checks it from the command line, exports a playable file, and captures frames.

The text project is the source of truth. The `.riv` file is the playable file `export` writes and `import` reads. Agents edit text because the commands can verify, inspect, export, and photograph the result. A clean `verify` does not prove the frame looks right. The PNG does.

Create, verify, inspect, schema, export, and import run locally. They need no account and no network. `screenshot`, `sheet`, `drive`, and `render-audio` use the player host. Screenshots need an OpenGL ES context through EGL. `render-audio` writes a WAV with no audio device.

Docs for people follow Diátaxis: a tutorial, how-to guides, reference, and this explanation. Docs for agents are the same pages as markdown, listed in `llms.txt`, plus `AGENTS.md`.

Current `main` authors timelines, state machines, listeners, bones, constraints, layout, data binding, audio, and events. `drive` can click a listener, press a key, or press a gamepad button, then the PNG shows the result. `screenshot --fit layout` resizes the artboard to the host viewport. A bind can change a drawn property while the file plays.

The latest tagged release is v0.3.0. Layout, data binding, and audio are on `main` and are not in that tag. Current `main` does not add `data-dump` or `semantics`. Full focus traversal and semantics are still later work.

Export is deterministic. It does not insert a splash or watermark.
