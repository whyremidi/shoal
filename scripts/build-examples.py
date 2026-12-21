#!/usr/bin/env python3
"""Write the 20 example projects. Screenshots are produced separately by the CLI."""

from pathlib import Path

ROOT = Path(__file__).resolve().parents[1] / "examples"

EXAMPLES = {
    "01-blue-square": """<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <Shape name="Box" x="200" y="200">
      <Rectangle width="160" height="160"/>
      <Fill><SolidColor colorValue="FF3366FF"/></Fill>
    </Shape>
  </Artboard>
</Rive>
""",
    "02-circle": """<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <Shape name="Dot" x="200" y="200">
      <Ellipse width="180" height="180"/>
      <Fill><SolidColor colorValue="FFFF5533"/></Fill>
    </Shape>
  </Artboard>
</Rive>
""",
    "03-triangle": """<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <Shape name="Tri" x="200" y="210">
      <Triangle width="200" height="180"/>
      <Fill><SolidColor colorValue="FF22AA66"/></Fill>
    </Shape>
  </Artboard>
</Rive>
""",
    "04-star": """<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <Shape name="Star" x="200" y="200">
      <Star width="220" height="220" points="5" innerRadius="0.45"/>
      <Fill><SolidColor colorValue="FFFFCC33"/></Fill>
    </Shape>
  </Artboard>
</Rive>
""",
    "05-polygon": """<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <Shape name="Hex" x="200" y="200">
      <Polygon width="200" height="200" points="6"/>
      <Fill><SolidColor colorValue="FF7A5CFF"/></Fill>
    </Shape>
  </Artboard>
</Rive>
""",
    "06-rounded-rect": """<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <Shape name="Card" x="200" y="200">
      <Rectangle width="240" height="140" cornerRadius="28"/>
      <Fill><SolidColor colorValue="FF1F8A70"/></Fill>
    </Shape>
  </Artboard>
</Rive>
""",
    "07-stroke": """<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <Shape name="Ring" x="200" y="200">
      <Ellipse width="180" height="180"/>
      <Stroke thickness="16" cap="round"><SolidColor colorValue="FFFF8844"/></Stroke>
    </Shape>
  </Artboard>
</Rive>
""",
    "08-linear-gradient": """<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <Shape name="Bar" x="200" y="200">
      <Rectangle width="260" height="120"/>
      <Fill>
        <LinearGradient startX="-130" startY="0" endX="130" endY="0">
          <GradientStop colorValue="FF3366FF" position="0"/>
          <GradientStop colorValue="FFFFCC00" position="1"/>
        </LinearGradient>
      </Fill>
    </Shape>
  </Artboard>
</Rive>
""",
    "09-radial-gradient": """<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <Shape name="Glow" x="200" y="200">
      <Ellipse width="220" height="220"/>
      <Fill>
        <RadialGradient startX="0" startY="0" endX="110" endY="0">
          <GradientStop colorValue="FFFFFFFF" position="0"/>
          <GradientStop colorValue="FF3366FF" position="1"/>
        </RadialGradient>
      </Fill>
    </Shape>
  </Artboard>
</Rive>
""",
    "10-path": """<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <Shape name="Arrow" x="80" y="80">
      <PointsPath isClosed="true">
        <StraightVertex x="0" y="80"/>
        <StraightVertex x="140" y="80"/>
        <StraightVertex x="140" y="20"/>
        <StraightVertex x="240" y="120"/>
        <StraightVertex x="140" y="220"/>
        <StraightVertex x="140" y="160"/>
        <StraightVertex x="0" y="160"/>
      </PointsPath>
      <Fill><SolidColor colorValue="FFEF476F"/></Fill>
    </Shape>
  </Artboard>
</Rive>
""",
    "11-group": """<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <Group name="Pair" x="40" y="40">
      <Shape name="Left" x="80" y="160">
        <Rectangle width="100" height="100"/>
        <Fill><SolidColor colorValue="FF3366FF"/></Fill>
      </Shape>
      <Shape name="Right" x="220" y="160">
        <Ellipse width="100" height="100"/>
        <Fill><SolidColor colorValue="FFFF5533"/></Fill>
      </Shape>
    </Group>
  </Artboard>
</Rive>
""",
    "12-solo": """<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <Solo name="Choice" active="Shown">
      <Shape name="Hidden" x="200" y="200">
        <Rectangle width="160" height="160"/>
        <Fill><SolidColor colorValue="FF333333"/></Fill>
      </Shape>
      <Shape name="Shown" x="200" y="200">
        <Ellipse width="160" height="160"/>
        <Fill><SolidColor colorValue="FF00A6A6"/></Fill>
      </Shape>
    </Solo>
  </Artboard>
</Rive>
""",
    "13-clip": """<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <Shape name="Mask" x="200" y="200">
      <Ellipse width="180" height="180"/>
      <Fill><SolidColor colorValue="00000000"/></Fill>
    </Shape>
    <Shape name="Picture" x="200" y="200">
      <Rectangle width="260" height="160"/>
      <Fill><SolidColor colorValue="FFFF5533"/></Fill>
      <ClippingShape source="Mask"/>
    </Shape>
  </Artboard>
</Rive>
""",
    "14-dash": """<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <Shape name="Path" x="200" y="200">
      <Rectangle width="240" height="140"/>
      <Stroke thickness="10">
        <SolidColor colorValue="FFFFFFFF"/>
        <DashPath>
          <Dash length="24"/>
          <Dash length="16"/>
        </DashPath>
      </Stroke>
    </Shape>
  </Artboard>
</Rive>
""",
    "15-text": """<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="200">
    <Text name="Title" x="24" y="48" width="352" height="80">
      <TextValueRun text="Hello" style="Body"/>
      <TextStylePaint name="Body" font="Inter.ttf" fontSize="56">
        <Fill><SolidColor colorValue="FFFFFFFF"/></Fill>
      </TextStylePaint>
    </Text>
  </Artboard>
</Rive>
""",
    "16-image": """<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <Image name="Badge" x="120" y="120" asset="badge.png"/>
  </Artboard>
</Rive>
""",
    "17-nested": """<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <NestedArtboard name="One" x="80" y="140" artboard="Badge"/>
    <NestedArtboard name="Two" x="220" y="140" artboard="Badge"/>
  </Artboard>
  <Artboard name="Badge" width="120" height="120">
    <Shape name="Dot" x="60" y="60">
      <Ellipse width="80" height="80"/>
      <Fill><SolidColor colorValue="FFFFCC33"/></Fill>
    </Shape>
  </Artboard>
</Rive>
""",
    "18-slide": """<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <Shape name="Dot" x="70" y="200">
      <Ellipse width="70" height="70"/>
      <Fill><SolidColor colorValue="FFFF5533"/></Fill>
    </Shape>
    <LinearAnimation name="slide" fps="60" duration="60" loop="loop">
      <KeyedObject object="Dot">
        <KeyedProperty property="x">
          <KeyFrameDouble frame="0" value="70"/>
          <KeyFrameDouble frame="60" value="330"/>
        </KeyedProperty>
      </KeyedObject>
    </LinearAnimation>
  </Artboard>
</Rive>
""",
    "19-pulse": """<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <Shape name="Dot" x="200" y="200" opacity="1">
      <Ellipse width="160" height="160"/>
      <Fill><SolidColor colorValue="FF3366FF"/></Fill>
    </Shape>
    <LinearAnimation name="pulse" fps="60" duration="60" loop="pingpong">
      <KeyedObject object="Dot">
        <KeyedProperty property="opacity">
          <KeyFrameDouble frame="0" value="1"/>
          <KeyFrameDouble frame="60" value="0.2"/>
        </KeyedProperty>
      </KeyedObject>
    </LinearAnimation>
  </Artboard>
</Rive>
""",
    "20-bounce": """<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <Shape name="Box" x="200" y="80">
      <Rectangle width="90" height="90" cornerRadius="16"/>
      <Fill><SolidColor colorValue="FF7A5CFF"/></Fill>
    </Shape>
    <LinearAnimation name="bounce" fps="60" duration="60" loop="loop">
      <KeyedObject object="Box">
        <KeyedProperty property="y">
          <KeyFrameDouble frame="0" value="80"/>
          <KeyFrameDouble frame="30" value="300"/>
          <KeyFrameDouble frame="60" value="80"/>
        </KeyedProperty>
      </KeyedObject>
    </LinearAnimation>
  </Artboard>
</Rive>
""",
}


def main() -> None:
    ROOT.mkdir(parents=True, exist_ok=True)
    lines = ["# Examples", "", "Each folder is a text project. Rebuild the picture with the commands in that folder's README.", ""]
    for name, rml in EXAMPLES.items():
        folder = ROOT / name
        (folder / "scene").mkdir(parents=True, exist_ok=True)
        (folder / "assets").mkdir(exist_ok=True)
        (folder / "rive-stack.toml").write_text('default_artboard = "Main"\nassets = []\n')
        (folder / "scene" / "main.rml").write_text(rml)
        animation = "slide" if name == "18-slide" else "pulse" if name == "19-pulse" else "bounce" if name == "20-bounce" else ""
        command = (
            f"rive-stack sheet examples/{name} --output examples/{name}/sheet.png --animation {animation} --frames 4 --columns 4"
            if animation
            else f"rive-stack screenshot examples/{name} --output examples/{name}/preview.png"
        )
        (folder / "README.md").write_text(
            f"# {name}\n\n```bash\nrive-stack verify examples/{name} --format=json\n{command}\n```\n"
        )
        lines.append(f"- [{name}]({name}/README.md)")
    (ROOT / "README.md").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
