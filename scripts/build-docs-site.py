#!/usr/bin/env python3
"""Build the static docs site from markdown."""

from pathlib import Path
import html
import shutil

ROOT = Path(__file__).resolve().parents[1]
SITE = ROOT / "site"

PAGES = [
    ("index", "Open Rive stack", "docs/site/index.md"),
    ("tutorial", "Tutorial", "docs/site/tutorial.md"),
    ("how-to", "How to", "docs/site/how-to.md"),
    ("reference", "Reference", "docs/site/reference.md"),
    ("explanation", "Explanation", "docs/site/explanation.md"),
    ("examples", "Examples", "docs/site/examples.md"),
]


def md_to_html(text: str) -> str:
    out = []
    in_code = False
    for line in text.splitlines():
        if line.startswith("```"):
            out.append("</code></pre>" if in_code else "<pre><code>")
            in_code = not in_code
            continue
        if in_code:
            out.append(html.escape(line))
            continue
        if line.startswith("# "):
            out.append(f"<h1>{html.escape(line[2:])}</h1>")
        elif line.startswith("## "):
            out.append(f"<h2>{html.escape(line[3:])}</h2>")
        elif line.startswith("- "):
            out.append(f"<li>{inline(line[2:])}</li>")
        elif line.startswith("!["):
            out.append(image(line))
        elif line.strip() == "":
            out.append("")
        else:
            out.append(f"<p>{inline(line)}</p>")
    return "\n".join(out)


def inline(text: str) -> str:
    escaped = html.escape(text)
    return escaped


def image(line: str) -> str:
    # ![alt](src)
    alt = line[2:line.find("]")]
    src = line[line.find("(") + 1 : line.rfind(")")]
    if src.startswith("../examples/"):
        src = src[len("../"):]
    return f'<figure><img alt="{html.escape(alt)}" src="{html.escape(src)}"><figcaption>{html.escape(alt)}</figcaption></figure>'


def page(title: str, body: str, markdown_name: str) -> str:
    nav = " ".join(f'<a href="{slug}.html">{html.escape(label)}</a>' for slug, label, _ in PAGES)
    return f"""<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>{html.escape(title)}</title>
  <link rel="alternate" type="text/markdown" href="{html.escape(markdown_name)}">
  <link rel="describedby" href="llms.txt">
  <style>
    body {{ font: 16px/1.5 sans-serif; max-width: 880px; margin: 2rem auto; padding: 0 1rem; }}
    nav a {{ margin-right: 0.8rem; }}
    img {{ max-width: 100%; background: #1d1d1d; }}
    pre {{ overflow: auto; background: #f4f4f4; padding: 0.8rem; }}
  </style>
</head>
<body>
  <nav>{nav}</nav>
  {body}
</body>
</html>
"""


def main() -> None:
    if SITE.exists():
        shutil.rmtree(SITE)
    SITE.mkdir()
    llms = ["# Open Rive stack", "", "> Unofficial docs for authoring and playing .riv files.", ""]
    for slug, title, source in PAGES:
        text = (ROOT / source).read_text().replace("../examples/", "examples/")
        (SITE / f"{slug}.md").write_text(text)
        (SITE / f"{slug}.html").write_text(page(title, md_to_html(text), f"{slug}.md"))
        llms.append(f"- [{title}]({slug}.md)")
    examples = ROOT / "examples"
    if examples.exists():
        shutil.copytree(examples, SITE / "examples", dirs_exist_ok=True)
    (SITE / "llms.txt").write_text("\n".join(llms) + "\n")
    (SITE / ".nojekyll").write_text("")


if __name__ == "__main__":
    main()
