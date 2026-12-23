# Documentation site

This stack publishes its docs on GitHub Pages. The site is the human and agent front door: tutorials, how-to guides, reference, explanation, the CLI, and visual examples.

## Why this shape

Open-source docs work best when each page answers one kind of need. [Diátaxis](https://diataxis.fr/) is that split:

- Tutorials teach the loop by doing it.
- How-to guides finish one job.
- Reference states the commands, RML, JSON, and exit codes.
- Explanation covers why the text project is the source of truth, and what this stack will not do.

Agents need the same facts in a form they can fetch without reading a designed page. The site therefore also ships:

- [`/llms.txt`](https://llmstxt.org/), an index of the markdown pages.
- A markdown twin of every page.
- [`AGENTS.md`](https://agents.md/) in the repository and in every created project, with the verify, inspect, export, screenshot, and sheet loop.
- Exact commands, expected JSON fields, and the PNG each example produces.

A page that only looks right in a browser is not enough. A clean `verify` does not prove the frame looks right, so every example shows the picture.

## What the site hosts

- The product spec and phase interfaces.
- Install and build steps.
- The agent loop for Claude, Codex, and other coding agents.
- At least 20 examples. Each example is a text project an agent can recreate, plus the screenshot or contact sheet that export produced.
- Examples cover drawing, text, images, short timelines, a click state machine, keyboard drive, and a skinned IK rig.

## Publishing

The generator is `scripts/build-docs-site.py`. It writes `site/` from the markdown in `docs/` and `examples/`. Each HTML page uses the shared stylesheet and script in `docs/site/`. The markdown twin of every page stays available for agents. The homepage plays contact sheets the CLI already wrote.

`.github/workflows/pages.yml` builds that folder and deploys it to GitHub Pages when a Pages site exists. If the site is missing, the workflow tries to enable GitHub Actions publishing. The default workflow token usually cannot create the site, so an administrator enables Pages at `https://github.com/whyremidi/shoal/settings/pages` with source GitHub Actions.

The repository is private today. GitHub Pages for a private repository needs a plan that allows it, or the repository has to be public. Until Pages can publish, `site/` is still the site, the workflow artifact is the built pages, and the Pages workflow still succeeds after the build.

The public URL, when Pages is enabled, is `https://whyremidi.github.io/shoal/`.

## Out of scope

- Copying the closed Rive editor docs or presenting this stack as official Rive.
- A docs framework that hides the markdown agents fetch.
