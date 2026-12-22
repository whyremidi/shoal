use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_shoal"))
}

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "shoal-phase3-{label}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_project(dir: &PathBuf, rml: &str) -> PathBuf {
    let project = dir.join("proj");
    assert!(Command::new(bin())
        .args(["create", project.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    fs::write(project.join("scene/main.rml"), rml).unwrap();
    project
}

fn export_ok(project: &PathBuf, output: &PathBuf) {
    let export = Command::new(bin())
        .args([
            "export",
            project.to_str().unwrap(),
            "--output",
            output.to_str().unwrap(),
            "--format=json",
        ])
        .output()
        .unwrap();
    assert!(export.status.success(), "{}", String::from_utf8_lossy(&export.stderr));
    let json: serde_json::Value = serde_json::from_slice(&export.stdout).unwrap();
    assert_eq!(json["ok"], true);
}

const TIMELINE: &str = r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <CubicValueInterpolator name="ease" x1="0.42" y1="0" x2="0.58" y2="1"/>
    <ElasticInterpolator name="spring" easing="easeOut" amplitude="1" period="0.3"/>
    <Shape name="Dot" x="70" y="200">
      <Ellipse width="70" height="70"/>
      <Fill><SolidColor colorValue="FFFF5533"/></Fill>
    </Shape>
    <LinearAnimation name="slide" fps="60" duration="60" loop="oneshot" workStart="0" workEnd="60" enableWorkArea="true">
      <KeyedObject object="Dot">
        <KeyedProperty property="x">
          <KeyFrameDouble frame="0" value="70" interpolation="hold"/>
          <KeyFrameDouble frame="15" value="140" interpolation="linear"/>
          <KeyFrameDouble frame="30" value="220" interpolation="cubic" interpolator="ease"/>
          <KeyFrameDouble frame="60" value="330" interpolation="elastic" interpolator="spring"/>
        </KeyedProperty>
      </KeyedObject>
    </LinearAnimation>
  </Artboard>
</Rive>
"#;

const MACHINE: &str = r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400" defaultStateMachine="Main">
    <Shape name="Dot" x="80" y="200">
      <Ellipse width="120" height="120"/>
      <Fill><SolidColor colorValue="FF3366FF"/></Fill>
    </Shape>
    <LinearAnimation name="idle" fps="60" duration="30" loop="loop">
      <KeyedObject object="Dot">
        <KeyedProperty property="x">
          <KeyFrameDouble frame="0" value="80"/>
          <KeyFrameDouble frame="30" value="80"/>
        </KeyedProperty>
      </KeyedObject>
    </LinearAnimation>
    <LinearAnimation name="moved" fps="60" duration="30" loop="oneshot">
      <KeyedObject object="Dot">
        <KeyedProperty property="x">
          <KeyFrameDouble frame="0" value="80"/>
          <KeyFrameDouble frame="30" value="300"/>
        </KeyedProperty>
      </KeyedObject>
    </LinearAnimation>
    <StateMachine name="Main">
      <StateMachineBool name="pressed" value="false"/>
      <StateMachineLayer name="Layer">
        <EntryState name="Entry">
          <StateTransition to="Idle"/>
        </EntryState>
        <AnyState name="Any"/>
        <ExitState name="Exit"/>
        <AnimationState name="Idle" animation="idle">
          <StateTransition to="Moved">
            <TransitionBoolCondition input="pressed" value="true"/>
          </StateTransition>
        </AnimationState>
        <AnimationState name="Moved" animation="moved"/>
      </StateMachineLayer>
      <StateMachineListener target="Dot" listener="click">
        <ListenerBoolChange input="pressed" value="true"/>
      </StateMachineListener>
    </StateMachine>
  </Artboard>
</Rive>
"#;

const KEYS: &str = r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400" defaultStateMachine="Main">
    <Node name="Pad" x="200" y="200">
      <FocusData name="PadFocus" canFocus="true"/>
      <Shape name="Dot" x="0" y="0">
        <Ellipse width="120" height="120"/>
        <Fill><SolidColor colorValue="FF22AA66"/></Fill>
      </Shape>
    </Node>
    <LinearAnimation name="idle" fps="60" duration="20" loop="loop">
      <KeyedObject object="Dot">
        <KeyedProperty property="opacity">
          <KeyFrameDouble frame="0" value="1"/>
          <KeyFrameDouble frame="20" value="1"/>
        </KeyedProperty>
      </KeyedObject>
    </LinearAnimation>
    <LinearAnimation name="lit" fps="60" duration="20" loop="oneshot">
      <KeyedObject object="Pad">
        <KeyedProperty property="x">
          <KeyFrameDouble frame="0" value="200"/>
          <KeyFrameDouble frame="20" value="320"/>
        </KeyedProperty>
      </KeyedObject>
    </LinearAnimation>
    <StateMachine name="Main">
      <StateMachineBool name="lit" value="false"/>
      <StateMachineLayer name="Layer">
        <EntryState name="Entry"><StateTransition to="Idle"/></EntryState>
        <AnyState name="Any"/>
        <ExitState name="Exit"/>
        <AnimationState name="Idle" animation="idle">
          <StateTransition to="Lit">
            <TransitionBoolCondition input="lit" value="true"/>
          </StateTransition>
        </AnimationState>
        <AnimationState name="Lit" animation="lit"/>
      </StateMachineLayer>
      <StateMachineListener target="Pad" listener="keyboard" key="space" phase="down">
        <ListenerBoolChange input="lit" value="true"/>
      </StateMachineListener>
      <StateMachineListener target="Pad" listener="gamepad" kind="button" index="0" phase="down">
        <ListenerBoolChange input="lit" value="true"/>
      </StateMachineListener>
    </StateMachine>
  </Artboard>
</Rive>
"#;

const RIG: &str = r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <RootBone name="Root" x="120" y="200" length="80"/>
    <Bone name="Tip" length="60">
      <IKConstraint name="Reach" target="Goal" strength="1" parentBoneCount="2"/>
    </Bone>
    <Node name="Goal" x="260" y="160"/>
    <Shape name="SkinShape" x="120" y="200">
      <PointsPath name="SkinPath" isClosed="true">
        <Skin name="Body">
          <Tendon name="RootBind" bone="Root"/>
          <Tendon name="TipBind" bone="Tip"/>
        </Skin>
        <StraightVertex name="A" x="0" y="-20"><Weight weights="1" bones="0"/></StraightVertex>
        <StraightVertex name="B" x="80" y="0"><Weight weights="0.5,0.5" bones="0,1"/></StraightVertex>
        <StraightVertex name="C" x="0" y="20"><Weight weights="1" bones="1"/></StraightVertex>
      </PointsPath>
      <Fill><SolidColor colorValue="FFEE8833"/></Fill>
    </Shape>
  </Artboard>
</Rive>
"#;

#[test]
fn interpolation_timeline_exports() {
    let dir = temp_dir("timeline");
    let project = write_project(&dir, TIMELINE);
    let verify = Command::new(bin())
        .args(["verify", project.to_str().unwrap(), "--format=json"])
        .output()
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&verify.stdout).unwrap();
    assert_eq!(json["ok"], true, "{}", String::from_utf8_lossy(&verify.stdout));
    let warnings = json["diagnostics"].as_array().unwrap();
    assert!(warnings.iter().all(|item| item["severity"] != "warning"), "{warnings:?}");
    export_ok(&project, &dir.join("timeline.riv"));
    let schema = Command::new(bin())
        .args(["schema", "LinearAnimation", "--format=json"])
        .output()
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&schema.stdout).unwrap();
    let types = json["result"]["types"].as_array().unwrap();
    assert_eq!(types.len(), 1, "{types:?}");
    let props: Vec<&str> = types[0]["properties"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["name"].as_str().unwrap())
        .collect();
    assert!(props.contains(&"fps"));
    assert!(props.contains(&"workStart"));
}

#[test]
fn state_machine_and_rig_export() {
    let dir = temp_dir("machine");
    let project = write_project(&dir, MACHINE);
    export_ok(&project, &dir.join("machine.riv"));
    let inspect = Command::new(bin())
        .args(["inspect", project.to_str().unwrap(), "--format=json"])
        .output()
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&inspect.stdout).unwrap();
    let types: Vec<u64> = json["result"]["objects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|object| object["type_key"].as_u64().unwrap())
        .collect();
    assert!(types.contains(&53));
    assert!(types.contains(&61));
    assert!(types.contains(&654));

    let rig = write_project(&dir.join("rigdir"), RIG);
    export_ok(&rig, &dir.join("rig.riv"));
    let inspect = Command::new(bin())
        .args(["inspect", rig.to_str().unwrap(), "--format=json"])
        .output()
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&inspect.stdout).unwrap();
    let types: Vec<u64> = json["result"]["objects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|object| object["type_key"].as_u64().unwrap())
        .collect();
    assert!(types.contains(&41));
    assert!(types.contains(&43));
    assert!(types.contains(&81));
}

#[test]
fn playback_pointer_keyboard_and_sheet() {
    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping playback: MIT runtime is not linked");
        return;
    }
    let dir = temp_dir("play");
    let project = write_project(&dir, MACHINE);
    let before = dir.join("before.png");
    let after = dir.join("after.png");
    assert!(Command::new(bin())
        .args(["screenshot", project.to_str().unwrap(), "--output", before.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    let script = dir.join("drive.txt");
    fs::write(&script, "pointer down 80 200\npointer up 80 200\ntime 0.4\n").unwrap();
    let drive = Command::new(bin())
        .args([
            "drive",
            project.to_str().unwrap(),
            "--script",
            script.to_str().unwrap(),
            "--output",
            after.to_str().unwrap(),
            "--format=json",
        ])
        .output()
        .unwrap();
    assert!(drive.status.success(), "{}", String::from_utf8_lossy(&drive.stderr));
    assert_ne!(fs::read(&before).unwrap(), fs::read(&after).unwrap());

    let keys = write_project(&dir.join("keys"), KEYS);
    let key_before = dir.join("key-before.png");
    let key_after = dir.join("key-after.png");
    assert!(Command::new(bin())
        .args(["screenshot", keys.to_str().unwrap(), "--output", key_before.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    fs::write(&script, "key down space\ntime 0.3\n").unwrap();
    let key_drive = Command::new(bin())
        .args([
            "drive",
            keys.to_str().unwrap(),
            "--script",
            script.to_str().unwrap(),
            "--output",
            key_after.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(key_drive.status.success(), "{}", String::from_utf8_lossy(&key_drive.stderr));
    assert_ne!(fs::read(&key_before).unwrap(), fs::read(&key_after).unwrap());

    fs::write(&script, "gamepad connect 0\ngamepad button 0 0 down\ntime 0.3\n").unwrap();
    let pad_after = dir.join("pad-after.png");
    let pad = Command::new(bin())
        .args([
            "drive",
            keys.to_str().unwrap(),
            "--script",
            script.to_str().unwrap(),
            "--output",
            pad_after.to_str().unwrap(),
        ])
        .status()
        .unwrap();
    assert!(pad.success());
    assert_ne!(fs::read(&key_before).unwrap(), fs::read(&pad_after).unwrap());

    let timeline = write_project(&dir.join("sheet"), TIMELINE);
    let sheet = dir.join("sheet.png");
    assert!(Command::new(bin())
        .args([
            "sheet",
            timeline.to_str().unwrap(),
            "--output",
            sheet.to_str().unwrap(),
            "--animation",
            "slide",
            "--frames",
            "4",
            "--columns",
            "4",
        ])
        .status()
        .unwrap()
        .success());
    assert!(sheet_columns_differ(&sheet, 4), "timeline sheet frames stayed the same");
    let machine_sheet = dir.join("machine-sheet.png");
    assert!(Command::new(bin())
        .args([
            "sheet",
            project.to_str().unwrap(),
            "--output",
            machine_sheet.to_str().unwrap(),
            "--frames",
            "3",
            "--columns",
            "3",
        ])
        .status()
        .unwrap()
        .success());

    let rig = write_project(&dir.join("rigplay"), RIG);
    let rig_png = dir.join("rig.png");
    assert!(Command::new(bin())
        .args(["screenshot", rig.to_str().unwrap(), "--output", rig_png.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    assert!(fs::metadata(&rig_png).unwrap().len() > 100);
}

const DRAW_ORDER: &str = r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <Shape name="Back" x="200" y="200">
      <Rectangle width="180" height="180"/>
      <Fill><SolidColor colorValue="FF3366FF"/></Fill>
      <DrawRules name="Order" target="OnTop">
        <DrawTarget name="Behind" target="Front" placement="before"/>
        <DrawTarget name="OnTop" target="Front" placement="after"/>
      </DrawRules>
    </Shape>
    <Shape name="Front" x="200" y="200">
      <Rectangle width="180" height="180"/>
      <Fill><SolidColor colorValue="FFFF5533"/></Fill>
    </Shape>
    <LinearAnimation name="swap" fps="60" duration="30" loop="oneshot">
      <KeyedObject object="Order">
        <KeyedProperty property="drawTargetId">
          <KeyFrameId frame="0" value="Behind"/>
          <KeyFrameId frame="30" value="OnTop"/>
        </KeyedProperty>
      </KeyedObject>
    </LinearAnimation>
  </Artboard>
</Rive>
"#;

#[test]
fn draw_order_exports_and_import_keeps_authored_types() {
    let dir = temp_dir("order");
    let project = write_project(&dir, DRAW_ORDER);
    let verify = Command::new(bin())
        .args(["verify", project.to_str().unwrap(), "--format=json"])
        .output()
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&verify.stdout).unwrap();
    assert_eq!(json["ok"], true, "{}", String::from_utf8_lossy(&verify.stdout));
    let warnings = json["diagnostics"].as_array().unwrap();
    assert!(warnings.iter().all(|item| item["severity"] != "warning"), "{warnings:?}");
    let riv = dir.join("order.riv");
    export_ok(&project, &riv);
    let inspect = Command::new(bin())
        .args(["inspect", project.to_str().unwrap(), "--format=json"])
        .output()
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&inspect.stdout).unwrap();
    let types: Vec<u64> = json["result"]["objects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|object| object["type_key"].as_u64().unwrap())
        .collect();
    assert!(types.contains(&48));
    assert!(types.contains(&49));
    assert!(types.contains(&50));
    let schema = Command::new(bin())
        .args(["schema", "BlendState1DInput", "--format=json"])
        .output()
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&schema.stdout).unwrap();
    assert_eq!(json["result"]["types"][0]["type_key"], 76);

    let machine = write_project(&dir.join("machine"), MACHINE);
    let machine_riv = dir.join("machine.riv");
    export_ok(&machine, &machine_riv);
    let imported = dir.join("imported");
    let import = Command::new(bin())
        .args(["import", machine_riv.to_str().unwrap(), "--project", imported.to_str().unwrap(), "--format=json"])
        .output()
        .unwrap();
    assert!(import.status.success(), "{}", String::from_utf8_lossy(&import.stderr));
    let report: serde_json::Value = serde_json::from_slice(&import.stdout).unwrap();
    let diagnostics = report["diagnostics"].as_array().cloned().unwrap_or_default();
    assert!(
        diagnostics.iter().all(|item| {
            let message = item["message"].as_str().unwrap_or("");
            !message.contains("StateMachine") && !message.contains("Listener")
        }),
        "{diagnostics:?}"
    );
    let reexport = dir.join("reexport.riv");
    export_ok(&imported, &reexport);
    assert_eq!(fs::read(&machine_riv).unwrap(), fs::read(&reexport).unwrap());
}

#[test]
fn keyed_draw_order_changes_the_played_frame() {
    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping playback: MIT runtime is not linked");
        return;
    }
    let dir = temp_dir("order-play");
    let project = write_project(&dir, DRAW_ORDER);
    let script = dir.join("drive.txt");
    let before = dir.join("before.png");
    let after = dir.join("after.png");
    fs::write(&script, "time 0\n").unwrap();
    assert!(Command::new(bin())
        .args([
            "drive",
            project.to_str().unwrap(),
            "--script",
            script.to_str().unwrap(),
            "--animation",
            "swap",
            "--output",
            before.to_str().unwrap(),
        ])
        .status()
        .unwrap()
        .success());
    fs::write(&script, "time 0.5\n").unwrap();
    assert!(Command::new(bin())
        .args([
            "drive",
            project.to_str().unwrap(),
            "--script",
            script.to_str().unwrap(),
            "--animation",
            "swap",
            "--output",
            after.to_str().unwrap(),
        ])
        .status()
        .unwrap()
        .success());
    assert_ne!(fs::read(&before).unwrap(), fs::read(&after).unwrap());
}

fn sheet_columns_differ(path: &std::path::Path, columns: u32) -> bool {
    let bytes = fs::read(path).unwrap();
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).unwrap();
    let width = info.width;
    let height = info.height;
    let stride = (width * 4) as usize;
    let col_w = width / columns;
    let mut hashes = Vec::new();
    for index in 0..columns {
        let mut column = Vec::new();
        for y in 0..height {
            let start = y as usize * stride + (index * col_w * 4) as usize;
            let end = start + (col_w * 4) as usize;
            column.extend_from_slice(&buf[start..end]);
        }
        hashes.push(column);
    }
    hashes.windows(2).any(|pair| pair[0] != pair[1])
}
