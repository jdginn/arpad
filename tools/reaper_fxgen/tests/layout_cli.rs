use reaper_fxgen::layout::{self, Fx, Layout};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "arpad-fx-layout-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn run(&self, command: &str, source: &str, widgets: Option<usize>) -> Output {
        let source_path = self.0.join("source.yaml");
        fs::write(&source_path, source).unwrap();
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_fx_layout"));
        cmd.arg(command)
            .arg(source_path)
            .arg("--generated-dir")
            .arg(self.0.join("generated"))
            .arg("--custom-dir")
            .arg(self.0.join("custom"));
        if let Some(widgets) = widgets {
            cmd.arg("--widgets").arg(widgets.to_string());
        }
        cmd.output().unwrap()
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn cli_refreshes_generated_layouts_and_validates_custom_overrides() {
    let dir = TestDir::new();
    let source = include_str!("fixtures/layout_fx.yaml");
    let fx: Vec<Fx> = serde_yaml::from_str(source).unwrap();
    let initial = dir.run("generate", source, Some(16));
    assert!(
        initial.status.success(),
        "{}",
        String::from_utf8_lossy(&initial.stderr)
    );
    let path = dir
        .0
        .join("generated")
        .join(layout::filename(&fx[0].fx_name));
    let mut saved: Layout = serde_yaml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    saved.pages[0].assignments[0].name_override = Some("My edit".into());
    let edited = serde_yaml::to_string(&saved).unwrap();
    let custom_path = dir.0.join("custom").join(layout::filename(&fx[0].fx_name));
    fs::create_dir_all(custom_path.parent().unwrap()).unwrap();
    fs::write(&custom_path, &edited).unwrap();

    let changed = source.replace("step_size_normal: 1.0", "step_size_normal: 0.5");
    let regenerated = dir.run("generate", &changed, Some(24));
    assert!(
        regenerated.status.success(),
        "{}",
        String::from_utf8_lossy(&regenerated.stderr)
    );
    let diagnostics = String::from_utf8_lossy(&regenerated.stderr);
    assert!(diagnostics.contains("source parameters changed"));
    assert_eq!(fs::read_to_string(&custom_path).unwrap(), edited);
    let generated: Layout = serde_yaml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(generated.widget_count, 24);
    assert!(dir.run("validate", &changed, None).status.success());

    let invalid = changed.replacen("name: Makeup, index: 0", "name: Different, index: 0", 1);
    let validation = dir.run("validate", &invalid, None);
    assert!(!validation.status.success());
    assert!(String::from_utf8_lossy(&validation.stderr).contains("missing from source"));
    assert_eq!(fs::read_to_string(&custom_path).unwrap(), edited);
}

#[test]
fn cli_warns_for_removed_fx_and_rejects_duplicate_source_names() {
    let dir = TestDir::new();
    let source = include_str!("fixtures/layout_fx.yaml");
    assert!(dir.run("generate", source, Some(16)).status.success());
    let trimmed = "- fx_name: OnlyNewFx\n  params: []\n";
    let output = dir.run("generate", trimmed, Some(16));
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr)
        .contains("no corresponding FX in source; preserved"));
    let duplicate = "- fx_name: Same\n  params: []\n- fx_name: Same\n  params: []\n";
    let output = dir.run("generate", duplicate, Some(16));
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("duplicate FX name"));

    let colliding = "- fx_name: 'AU: Test'\n  params: []\n- fx_name: 'AU Test'\n  params: []\n";
    let output = dir.run("generate", colliding, Some(16));
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("same layout filename"));
}

#[test]
fn malformed_custom_layout_is_reported_without_replacement() {
    let dir = TestDir::new();
    let source = include_str!("fixtures/layout_fx.yaml");
    let fx: Vec<Fx> = serde_yaml::from_str(source).unwrap();
    assert!(dir.run("generate", source, Some(16)).status.success());
    let path = dir.0.join("custom").join(layout::filename(&fx[0].fx_name));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let malformed = "not a valid layout";
    fs::write(&path, malformed).unwrap();
    let result = dir.run("generate", source, Some(16));
    assert!(!result.status.success());
    let error = String::from_utf8_lossy(&result.stderr);
    assert!(
        error.contains("error: AU: MJUCjr")
            && error.contains("parsing layout")
            && error.contains(&path.display().to_string()),
        "{error}"
    );
    assert_eq!(fs::read_to_string(path).unwrap(), malformed);
}

#[test]
fn validation_diagnostics_identify_the_layout_file() {
    let dir = TestDir::new();
    let source = include_str!("fixtures/layout_fx.yaml");
    let effects: Vec<Fx> = serde_yaml::from_str(source).unwrap();
    assert!(dir.run("generate", source, Some(16)).status.success());
    let path = dir
        .0
        .join("custom")
        .join(layout::filename(&effects[0].fx_name));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut layout = layout::generate(&effects[0], 16).unwrap().0;
    layout.pages[0].assignments[0].param = "Unknown".into();
    fs::write(&path, serde_yaml::to_string(&layout).unwrap()).unwrap();
    let result = dir.run("validate", source, None);
    let error = String::from_utf8_lossy(&result.stderr);
    assert!(!result.status.success());
    assert!(
        error.contains("validating layout")
            && error.contains(&path.display().to_string())
            && error.contains("Unknown"),
        "{error}"
    );
}

#[test]
fn generate_allow_list_uses_fx_generator_name_matching_and_preserves_excluded_layouts() {
    let dir = TestDir::new();
    let source = r#"
- fx_name: "AU: Shared (Cockos)"
  params: []
- fx_name: "VST3: Shared (Cockos)"
  params: []
- fx_name: "AU: Other (Unknown Developer)"
  params: []
- fx_name: "AU: Excluded"
  params: []
"#;
    let source_path = dir.0.join("source.yaml");
    let allow_path = dir.0.join("allow.txt");
    fs::write(&source_path, source).unwrap();
    fs::write(
        &allow_path,
        "# Plugin names\n\n VST: Shared (Cockos) \nAU: Other (Unknown Developer)\n",
    )
    .unwrap();
    let excluded = layout::filename("AU: Excluded");
    fs::create_dir(dir.0.join("custom")).unwrap();
    let excluded_custom = dir.0.join("custom").join(&excluded);
    fs::write(&excluded_custom, "not a valid layout").unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_fx_layout"))
        .arg("generate")
        .arg(&source_path)
        .arg("--generated-dir")
        .arg(dir.0.join("generated"))
        .arg("--custom-dir")
        .arg(dir.0.join("custom"))
        .arg("-a")
        .arg(&allow_path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for name in [
        "AU: Shared (Cockos)",
        "VST3: Shared (Cockos)",
        "AU: Other (Unknown Developer)",
    ] {
        assert!(
            dir.0
                .join("generated")
                .join(layout::filename(name))
                .is_file(),
            "{name}"
        );
    }
    assert!(!dir.0.join("generated").join(&excluded).exists());
    assert_eq!(
        fs::read_to_string(excluded_custom).unwrap(),
        "not a valid layout"
    );
    assert!(!String::from_utf8_lossy(&output.stderr).contains("no corresponding FX in source"));
    assert!(!dir.run("validate", source, None).status.success());

    let existing = dir
        .0
        .join("generated")
        .join(layout::filename("AU: Shared (Cockos)"));
    let before = fs::read_to_string(&existing).unwrap();
    fs::write(&allow_path, "# no FX selected\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_fx_layout"))
        .arg("generate")
        .arg(&source_path)
        .arg("--generated-dir")
        .arg(dir.0.join("generated"))
        .arg("--custom-dir")
        .arg(dir.0.join("custom"))
        .arg("--allow-list")
        .arg(&allow_path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(fs::read_to_string(existing).unwrap(), before);
}

#[test]
fn generate_fails_on_unreadable_allow_list_before_writing() {
    let dir = TestDir::new();
    let source = dir.0.join("source.yaml");
    fs::write(&source, include_str!("fixtures/layout_fx.yaml")).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_fx_layout"))
        .arg("generate")
        .arg(&source)
        .arg("--generated-dir")
        .arg(dir.0.join("generated"))
        .arg("--custom-dir")
        .arg(dir.0.join("custom"))
        .arg("--allow-list")
        .arg(dir.0.join("missing-list.txt"))
        .output()
        .unwrap();
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(
        error.contains("reading allow-list") && error.contains("missing-list.txt"),
        "{error}"
    );
    assert!(!dir.0.join("generated").exists());
}

#[test]
fn generate_rejects_filename_collision_with_excluded_fx() {
    let dir = TestDir::new();
    let source = dir.0.join("source.yaml");
    let allow = dir.0.join("allow.txt");
    fs::write(
        &source,
        "- fx_name: 'AU: Alpha-Beta'\n  params: []\n- fx_name: 'AU: Alpha Beta'\n  params: []\n",
    )
    .unwrap();
    fs::write(&allow, "Alpha-Beta\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_fx_layout"))
        .arg("generate")
        .arg(&source)
        .arg("--generated-dir")
        .arg(dir.0.join("generated"))
        .arg("--custom-dir")
        .arg(dir.0.join("custom"))
        .arg("--allow-list")
        .arg(&allow)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("same layout filename"));
    assert!(!dir.0.join("generated").exists());
}
