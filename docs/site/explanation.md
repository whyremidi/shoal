# Explanation

Shoal is an open-source animation toolkit. A person or a coding agent edits a text project, checks it from the command line, exports a playable file, and captures frames.

The text project is the source of truth. The `.riv` file is the playable file `export` writes and `import` reads. Agents edit text because the commands can verify, inspect, export, and photograph the result. A clean `verify` does not prove the frame looks right. The PNG does.

Create, verify, inspect, schema, export, and import run locally. They need no account and no network. `screenshot`, `sheet`, `drive`, `data-dump`, `semantics`, and `render-audio` use the player host. Screenshots need an OpenGL ES context through EGL. `render-audio` writes a WAV with no audio device.

Docs for people follow Diátaxis: a tutorial, how-to guides, reference, and this explanation. Docs for agents are the same pages as markdown, listed in `llms.txt`, plus `AGENTS.md`.

Phase 3 authors timelines, state machines, listeners, bones, and constraints. `drive` can click a listener, press a key, or press a gamepad button, then the PNG shows the result.

v0.4.0 ships Phase 4. An artboard can lay out children, bind a view model, play audio, and expose semantics. `screenshot --fit layout` resizes the artboard to the host viewport. `data-dump` prints bound values. `semantics` prints the accessibility tree. `render-audio` writes a WAV with no audio device. `drive` can send touch, a semantic action, or a data set. Reduced motion is a bound property the author reads. The runtime does not apply it on its own.

This stack does not copy the closed Rive editor, insert a splash, or forge signatures. v0.4.0 does not add scripting or GPU completeness. Export is deterministic.
