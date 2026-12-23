#!/usr/bin/env python3
"""Build the static docs site from markdown."""

from pathlib import Path
import html
import re
import shutil

ROOT = Path(__file__).resolve().parents[1]
SITE = ROOT / "site"
SITE_SRC = ROOT / "docs" / "site"

PAGES = [
    ("index", "Shoal", "docs/site/index.md"),
    ("tutorial", "Tutorial", "docs/site/tutorial.md"),
    ("how-to", "How to", "docs/site/how-to.md"),
    ("reference", "Reference", "docs/site/reference.md"),
    ("explanation", "Explanation", "docs/site/explanation.md"),
    ("examples", "Examples", "docs/site/examples.md"),
]

MOTION = [
    ("18-slide", "examples/18-slide/sheet.png", "A circle slides across four CLI frames."),
    ("19-pulse", "examples/19-pulse/sheet.png", "A circle pulses through four CLI frames."),
    ("20-bounce", "examples/20-bounce/sheet.png", "A rounded square bounces through four CLI frames."),
    ("21-ease", "examples/21-ease/sheet.png", "A cubic ease moves a circle through four CLI frames."),
]

STILLS = [
    ("01-blue-square", "examples/01-blue-square/preview.png"),
    ("04-star", "examples/04-star/preview.png"),
    ("08-linear-gradient", "examples/08-linear-gradient/preview.png"),
    ("15-text", "examples/15-text/preview.png"),
    ("22-click", "examples/22-click/preview.png"),
    ("24-rig", "examples/24-rig/preview.png"),
]


def html_href(url: str) -> str:
    if url.endswith(".md") and not url.startswith("http"):
        return url[:-3] + ".html"
    return url


def inline(text: str) -> str:
    parts = []
    pattern = re.compile(r"(`[^`]+`)|(\[[^\]]+\]\([^)]+\))")
    pos = 0
    for match in pattern.finditer(text):
        parts.append(html.escape(text[pos : match.start()]))
        token = match.group(0)
        if token.startswith("`"):
            parts.append(f"<code>{html.escape(token[1:-1])}</code>")
        else:
            label = token[1 : token.find("]")]
            href = token[token.find("(") + 1 : -1]
            parts.append(
                f'<a href="{html.escape(html_href(href))}">{html.escape(label)}</a>'
            )
        pos = match.end()
    parts.append(html.escape(text[pos:]))
    return "".join(parts)


def image_html(line: str, gallery: bool = False) -> str:
    alt = line[2 : line.find("]")]
    src = line[line.find("(") + 1 : line.rfind(")")]
    if src.startswith("../examples/"):
        src = src[len("../") :]
    if src.endswith("sheet.png"):
        figure = (
            f'<figure class="reel reveal">'
            f'<div class="reel-window"><img alt="{html.escape(alt)}" src="{html.escape(src)}"></div>'
            f"<figcaption>{html.escape(alt)} · four CLI frames</figcaption>"
            f"</figure>"
        )
    else:
        figure = (
            f'<figure class="still reveal">'
            f'<img alt="{html.escape(alt)}" src="{html.escape(src)}">'
            f"<figcaption>{html.escape(alt)}</figcaption>"
            f"</figure>"
        )
    return figure


def md_to_html(text: str, gallery: bool = False) -> str:
    out = []
    in_code = False
    list_tag = None
    lines = text.splitlines()
    i = 0

    def close_list() -> None:
        nonlocal list_tag
        if list_tag:
            out.append(f"</{list_tag}>")
            list_tag = None

    while i < len(lines):
        line = lines[i]
        if line.startswith("```"):
            close_list()
            out.append("</code></pre>" if in_code else "<pre><code>")
            in_code = not in_code
            i += 1
            continue
        if in_code:
            out.append(html.escape(line))
            i += 1
            continue
        if line.startswith("|") and i + 1 < len(lines) and re.match(r"^\|?\s*-+", lines[i + 1]):
            close_list()
            rows = []
            while i < len(lines) and lines[i].startswith("|"):
                rows.append(lines[i])
                i += 1
            out.append(table(rows))
            continue
        if line.startswith("# "):
            close_list()
            out.append(f"<h1>{inline(line[2:])}</h1>")
        elif line.startswith("## "):
            close_list()
            out.append(f"<h2>{inline(line[3:])}</h2>")
        elif line.startswith("### "):
            close_list()
            out.append(f"<h3>{inline(line[4:])}</h3>")
        elif line.startswith("- "):
            if list_tag != "ul":
                close_list()
                out.append("<ul>")
                list_tag = "ul"
            out.append(f"<li>{inline(line[2:])}</li>")
        elif re.match(r"^\d+\.\s", line):
            if list_tag != "ol":
                close_list()
                out.append("<ol>")
                list_tag = "ol"
            out.append(f"<li>{inline(re.sub(r'^\d+\.\s', '', line))}</li>")
        elif line.startswith("!["):
            close_list()
            out.append(image_html(line, gallery=gallery))
        elif line.strip() == "":
            out.append("")
        else:
            close_list()
            out.append(f"<p>{inline(line)}</p>")
        i += 1
    close_list()
    if in_code:
        out.append("</code></pre>")
    return "\n".join(out)


def table(rows: list[str]) -> str:
    def cells(row: str) -> list[str]:
        return [cell.strip() for cell in row.strip().strip("|").split("|")]

    header = cells(rows[0])
    body = [cells(row) for row in rows[2:]]
    head = "".join(f"<th>{inline(cell)}</th>" for cell in header)
    body_html = []
    for row in body:
        body_html.append("<tr>" + "".join(f"<td>{inline(cell)}</td>" for cell in row) + "</tr>")
    return (
        '<div class="table-wrap"><table><thead><tr>'
        + head
        + "</tr></thead><tbody>"
        + "".join(body_html)
        + "</tbody></table></div>"
    )


def nav(current: str) -> str:
    links = []
    for slug, label, _ in PAGES:
        current_attr = ' aria-current="page"' if slug == current else ""
        links.append(f'<a href="{slug}.html"{current_attr}>{html.escape(label)}</a>')
    return "\n      ".join(links)


def rail(current: str) -> str:
    links = []
    for slug, label, _ in PAGES:
        current_attr = ' aria-current="page"' if slug == current else ""
        links.append(f'<a href="{slug}.html"{current_attr}>{html.escape(label)}</a>')
    return "\n        ".join(links)


def shell(title: str, body: str, markdown_name: str, current: str) -> str:
    return f"""<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{html.escape(title if title == "Shoal" else f"{title} · Shoal")}</title>
  <link rel="alternate" type="text/markdown" href="{html.escape(markdown_name)}">
  <link rel="describedby" href="llms.txt">
  <link rel="stylesheet" href="site.css">
</head>
<body>
  <a class="skip" href="#content">Skip to content</a>
  <header class="site-header">
    <a class="brand" href="index.html"><span class="brand-mark" aria-hidden="true"></span>Shoal</a>
    <nav class="site-nav" aria-label="Docs">
      {nav(current)}
    </nav>
  </header>
  {body}
  <footer class="site-footer">
    <div class="wrap">Shoal is an open-source animation toolkit. The markdown twin of this page is <a href="{html.escape(markdown_name)}">{html.escape(markdown_name)}</a>.</div>
  </footer>
  <script src="site.js"></script>
</body>
</html>
"""


def reel(name: str, src: str, caption: str, extra_class: str = "enter") -> str:
    return f"""<figure class="reel {extra_class}">
      <div class="reel-window"><img alt="{html.escape(name)}" src="{html.escape(src)}"></div>
      <figcaption>{html.escape(caption)}</figcaption>
    </figure>"""


def homepage() -> str:
    motion = "\n    ".join(
        reel(name, src, f"{name} · {caption}", extra_class="reveal")
        for name, src, caption in MOTION
    )
    stills = "\n    ".join(
        f'<figure class="still reveal"><img alt="{html.escape(name)}" src="{html.escape(src)}"><figcaption>{html.escape(name)}</figcaption></figure>'
        for name, src in STILLS
    )
    body = f"""
  <main id="content">
    <section class="wrap hero">
      <div>
        <p class="kicker enter">Open-source animation toolkit</p>
        <h1 class="enter">Edit text. Check it. Watch the frame.</h1>
        <p class="lede enter">Shoal is an open-source animation toolkit. A person or a coding agent edits a text project, checks it from the command line, exports a playable file, and captures frames.</p>
        <p class="lede enter">A project is a folder: <code>shoal.toml</code>, <code>scene/*.rml</code>, and <code>assets/</code>. The CLI binary is <code>shoal</code>. Create, verify, inspect, schema, export, and import run locally.</p>
        <div class="hero-actions enter">
          <a class="button button-primary" href="tutorial.html">Start the tutorial</a>
          <a class="button button-secondary" href="examples.html">See CLI frames</a>
        </div>
      </div>
      <div class="stage enter">
        {reel("18-slide", "examples/18-slide/sheet.png", "18-slide · contact sheet written by shoal sheet")}
      </div>
    </section>

    <section class="wrap section">
      <div class="section-head">
        <div>
          <p class="kicker">Motion from the CLI</p>
          <h2>Four contact sheets, played as frames</h2>
        </div>
        <p>Each sheet is 1600 by 400 pixels: four 400 by 400 frames written by <code>shoal sheet</code>. The page crops that sheet and steps through the frames.</p>
      </div>
      <div class="motion-grid">
    {motion}
      </div>
    </section>

    <section class="wrap section">
      <div class="section-head">
        <div>
          <p class="kicker">Current main</p>
          <h2>Layout, data binding, audio, and the CLI</h2>
        </div>
        <p>The latest tagged release is v0.3.0. Layout, data binding, and audio are on <code>main</code> and are not in that tag.</p>
      </div>
      <div class="feature-grid">
        <article class="feature reveal"><h3>Layout</h3><p>Row, column, grid, and stack containers, with fixed, hug, and fill sizing, plus scrolling. <code>screenshot --fit layout</code> resizes the artboard to the host viewport.</p></article>
        <article class="feature reveal"><h3>Data binding</h3><p>View models, binds, and converters other than script converters. A number bind can change a drawn property while the file plays.</p></article>
        <article class="feature reveal"><h3>Audio</h3><p>MP3, WAV, and FLAC assets, clipped audio, and events. <code>render-audio</code> writes a WAV with no audio device.</p></article>
        <article class="feature reveal"><h3>CLI</h3><p><code>create</code>, <code>verify</code>, <code>inspect</code>, <code>schema</code>, <code>export</code>, <code>screenshot</code>, <code>import</code>, <code>sheet</code>, <code>drive</code>, <code>preview</code>, and <code>render-audio</code>.</p></article>
      </div>
    </section>

    <section class="wrap section">
      <div class="section-head">
        <div>
          <p class="kicker">Pictures</p>
          <h2>Frames the CLI already wrote</h2>
        </div>
        <p>These stills come from the example projects. A clean verify does not prove the frame looks right. Look at the PNG.</p>
      </div>
      <div class="still-grid">
    {stills}
      </div>
    </section>

    <section class="wrap section">
      <div class="section-head">
        <div>
          <p class="kicker">Command loop</p>
          <h2>Create, check, export, capture</h2>
        </div>
      </div>
      <pre class="loop"><code>shoal create demo
shoal verify demo --format=json
shoal export demo --output demo.riv
shoal screenshot demo --output demo.png</code></pre>
      <p class="lede">Agents should read <a href="llms.txt">llms.txt</a> and the markdown twin of each page. Current <code>main</code> does not add <code>data-dump</code> or <code>semantics</code>.</p>
    </section>
  </main>
"""
    return shell("Shoal", body, "index.md", "index")


def examples_page(markdown_html: str) -> str:
    # Keep the example write-up, then present the pictures as a gallery.
    intro = []
    cards = []
    current = None
    for line in markdown_html.splitlines():
        if line.startswith("<h2>"):
            if current:
                cards.append(current)
            current = [line]
        elif current is not None:
            current.append(line)
        else:
            intro.append(line)
    if current:
        cards.append(current)
    rendered = []
    for card in cards:
        rendered.append('<article class="example reveal">\n' + "\n".join(card) + "\n</article>")
    body = f"""
  <main id="content" class="wrap">
    <div class="doc">
      <aside class="doc-rail">
        <p>Docs</p>
        {rail("examples")}
      </aside>
      <div class="prose">
        {"".join(intro)}
      </div>
    </div>
    <div class="example-grid">
      {"".join(rendered)}
    </div>
  </main>
"""
    return shell("Examples", body, "examples.md", "examples")


def doc_page(slug: str, title: str, markdown_html: str) -> str:
    body = f"""
  <main id="content" class="wrap doc">
    <aside class="doc-rail">
      <p>Docs</p>
      {rail(slug)}
    </aside>
    <article class="prose">
      {markdown_html}
    </article>
  </main>
"""
    return shell(title, body, f"{slug}.md", slug)


def main() -> None:
    if SITE.exists():
        shutil.rmtree(SITE)
    SITE.mkdir()
    shutil.copy(SITE_SRC / "site.css", SITE / "site.css")
    shutil.copy(SITE_SRC / "site.js", SITE / "site.js")
    llms = [
        "# Shoal",
        "",
        "> Open-source animation toolkit. Edit a text project, check it from the CLI, export a playable file, and capture frames.",
        "",
    ]
    for slug, title, source in PAGES:
        text = (ROOT / source).read_text().replace("../examples/", "examples/")
        (SITE / f"{slug}.md").write_text(text)
        rendered = md_to_html(text, gallery=(slug == "examples"))
        if slug == "index":
            html_page = homepage()
        elif slug == "examples":
            html_page = examples_page(rendered)
        else:
            html_page = doc_page(slug, title, rendered)
        (SITE / f"{slug}.html").write_text(html_page)
        llms.append(f"- [{title}]({slug}.md)")
    examples = ROOT / "examples"
    if examples.exists():
        shutil.copytree(examples, SITE / "examples", dirs_exist_ok=True)
    (SITE / "llms.txt").write_text("\n".join(llms) + "\n")
    (SITE / ".nojekyll").write_text("")


if __name__ == "__main__":
    main()
