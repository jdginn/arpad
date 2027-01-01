use reaper_fxgen::layout::{self, Accel, Fx, Layout, Ring};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "arpad-fx-widget-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        fs::create_dir(&path).unwrap();
        let source = include_str!("fixtures/layout_fx.yaml");
        fs::write(path.join("source.yaml"), source).unwrap();
        fs::create_dir(path.join("layouts")).unwrap();
        for fx in serde_yaml::from_str::<Vec<Fx>>(source).unwrap() {
            let (layout, _) = layout::generate(&fx, 4).unwrap();
            fs::write(
                path.join("layouts").join(layout::filename(&fx.fx_name)),
                serde_yaml::to_string(&layout).unwrap(),
            )
            .unwrap();
        }
        Self(path)
    }

    fn run(&self) -> Output {
        Command::new(env!("CARGO_BIN_EXE_reaper_fxgen"))
            .arg(self.0.join("source.yaml"))
            .arg("--widget-output-dir")
            .arg(self.0.join("widgets"))
            .arg("--layout-generated-dir")
            .arg(self.0.join("layouts"))
            .arg("--layout-custom-dir")
            .arg(self.0.join("custom-layouts"))
            .output()
            .unwrap()
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn format_rust(source: &str) -> String {
    let mut process = Command::new("rustfmt")
        .args(["--emit", "stdout"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    process
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let output = process.wait_with_output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn generated_widgets_match_compiled_fixture() {
    let dir = TestDir::new();
    let filename = layout::filename("AU: MJUCjr (Klanghelm)");
    let mut custom: Layout =
        serde_yaml::from_str(&fs::read_to_string(dir.0.join("layouts").join(&filename)).unwrap())
            .unwrap();
    custom.pages[0].assignments[0].name_override = Some("My gain".into());
    custom.pages[0].assignments[0].ring = Some(Ring::FromCenter);
    custom.pages[0].assignments[0].accel = Some(Accel::Center);
    custom.widget_count = 6;
    for assignment in &mut custom.pages[0].assignments {
        if assignment.widget == 4 {
            assignment.widget = 6;
        } else if assignment.widget > 1 {
            assignment.widget += 1;
        }
    }
    fs::create_dir(dir.0.join("custom-layouts")).unwrap();
    fs::write(
        dir.0.join("custom-layouts").join(&filename),
        serde_yaml::to_string(&custom).unwrap(),
    )
    .unwrap();
    let output = dir.run();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let widget = fs::read_to_string(dir.0.join("widgets/generated/mju_cjr.rs")).unwrap();
    assert_eq!(
        widget,
        format_rust(include_str!(
            "../../../tests/fixtures/widget_codegen/widgets.rs"
        ))
    );
    let multipage = fs::read_to_string(dir.0.join("widgets/generated/tdr_molotok.rs")).unwrap();
    assert!(multipage.contains("pub const PAGE_COUNT: usize = 4;"));
    let registry = fs::read_to_string(dir.0.join("widgets/mod.rs")).unwrap();
    assert!(registry.contains("\"AU: MJUCjr (Klanghelm)\" => mju_cjr::create_page(page)"));

    let output = Command::new(env!("CARGO_BIN_EXE_reaper_fxgen"))
        .arg(dir.0.join("source.yaml"))
        .arg("--out-dir")
        .arg(dir.0.join("fx"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let fx = fs::read_to_string(dir.0.join("fx/generated/mju_cjr.rs")).unwrap();
    assert_eq!(
        fx,
        format_rust(include_str!("../../../tests/fixtures/widget_codegen/fx.rs"))
    );
}

#[test]
fn default_directories_and_custom_params_are_preserved() {
    let dir = TestDir::new();
    let source = dir.0.join("source.yaml");
    let params = dir.0.join("src/fx/params");
    fs::create_dir_all(params.join("custom")).unwrap();
    let custom = params.join("custom/mju_cjr.rs");
    fs::write(&custom, "// custom parameter module\n").unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_reaper_fxgen"))
        .current_dir(&dir.0)
        .arg(&source)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(params.join("generated/mju_cjr.rs").is_file());
    assert_eq!(
        fs::read_to_string(&custom).unwrap(),
        "// custom parameter module\n"
    );
    let registry = fs::read_to_string(params.join("mod.rs")).unwrap();
    assert!(registry.contains("#[path = \"custom/mju_cjr.rs\"]"));
    assert!(registry.contains("#[path = \"generated/tdr_molotok.rs\"]"));

    let mut regenerate = Command::new(env!("CARGO_BIN_EXE_reaper_fxgen"))
        .current_dir(&dir.0)
        .arg(&source)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    regenerate.stdin.take().unwrap().write_all(b"y\n").unwrap();
    let output = regenerate.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read_to_string(&custom).unwrap(),
        "// custom parameter module\n"
    );

    let output = Command::new(env!("CARGO_BIN_EXE_fx_layout"))
        .current_dir(&dir.0)
        .arg("generate")
        .arg(&source)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(dir.0.join("src/fx/layouts/generated").is_dir());
    let output = Command::new(env!("CARGO_BIN_EXE_reaper_fxgen"))
        .current_dir(&dir.0)
        .arg(&source)
        .arg("--widgets")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(dir.0.join("src/fx/widgets/generated/mju_cjr.rs").is_file());
}

#[cfg(unix)]
#[test]
fn parameter_generation_rejects_symlinked_generated_directory() {
    use std::os::unix::fs::symlink;
    let dir = TestDir::new();
    let params = dir.0.join("params");
    let custom = params.join("custom");
    fs::create_dir_all(&custom).unwrap();
    fs::write(custom.join("keep.rs"), "preserve").unwrap();
    symlink(&custom, params.join("generated")).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_reaper_fxgen"))
        .arg(dir.0.join("source.yaml"))
        .arg("--out-dir")
        .arg(&params)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("not a regular directory"));
    assert_eq!(
        fs::read_to_string(custom.join("keep.rs")).unwrap(),
        "preserve"
    );
}

#[test]
fn empty_page_generates_only_skips() {
    let dir = TestDir::new();
    let filename = layout::filename("AU: MJUCjr (Klanghelm)");
    let source = "- fx_name: 'AU: MJUCjr (Klanghelm)'\n  params:\n    - { name: Makeup, index: 0, min: 0.0, max: 1.0 }\n";
    fs::write(dir.0.join("source.yaml"), source).unwrap();
    let fx: Vec<Fx> = serde_yaml::from_str(source).unwrap();
    let (generated, _) = layout::generate(&fx[0], 4).unwrap();
    fs::write(
        dir.0.join("layouts").join(&filename),
        serde_yaml::to_string(&generated).unwrap(),
    )
    .unwrap();
    let mut custom = generated;
    custom.pages[0].assignments.clear();
    fs::create_dir(dir.0.join("custom-layouts")).unwrap();
    fs::write(
        dir.0.join("custom-layouts").join(&filename),
        serde_yaml::to_string(&custom).unwrap(),
    )
    .unwrap();
    let output = dir.run();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let generated = fs::read_to_string(dir.0.join("widgets/generated/mju_cjr.rs")).unwrap();
    assert_eq!(
        generated.matches("bank.skip();").count(),
        custom.widget_count
    );
    assert!(!generated.contains("EmptyWidget"));
    assert!(!generated.contains("bank.push("));
}

#[test]
fn custom_layout_and_rust_override_defaults_without_being_overwritten() {
    let dir = TestDir::new();
    let fx_name = "AU: MJUCjr (Klanghelm)";
    let filename = layout::filename(fx_name);
    let mut custom: Layout =
        serde_yaml::from_str(&fs::read_to_string(dir.0.join("layouts").join(&filename)).unwrap())
            .unwrap();
    custom.pages[0].assignments[0].name_override = Some("My gain".into());
    custom.pages[0].assignments[0].ring = Some(Ring::FromCenter);
    custom.pages[0].assignments[0].accel = Some(Accel::Center);
    fs::create_dir(dir.0.join("custom-layouts")).unwrap();
    fs::write(
        dir.0.join("custom-layouts").join(&filename),
        serde_yaml::to_string(&custom).unwrap(),
    )
    .unwrap();
    fs::create_dir_all(dir.0.join("widgets/custom")).unwrap();
    let custom_rust = dir.0.join("widgets/custom/mju_cjr.rs");
    fs::write(&custom_rust, "// handwritten").unwrap();

    let output = dir.run();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let generated = fs::read_to_string(dir.0.join("widgets/generated/mju_cjr.rs")).unwrap();
    assert!(generated.contains(".line1_normal(\"My gain\")"));
    assert!(generated.contains("accel: center_normalized"));
    assert!(generated.contains("mode: FromCenter, normalized: true"));
    assert_eq!(fs::read_to_string(&custom_rust).unwrap(), "// handwritten");
    let registry = fs::read_to_string(dir.0.join("widgets/mod.rs")).unwrap();
    assert!(registry.contains("#[path = \"custom/mju_cjr.rs\"]"));

    custom.pages[0].assignments[0].param = "missing".into();
    fs::write(
        dir.0.join("custom-layouts").join(&filename),
        serde_yaml::to_string(&custom).unwrap(),
    )
    .unwrap();
    let output = dir.run();
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(
        error.contains("generating widget banks")
            && error.contains("validating layout")
            && error.contains(fx_name)
            && error.contains("missing from source"),
        "{error}"
    );
    assert_eq!(fs::read_to_string(&custom_rust).unwrap(), "// handwritten");
    assert_eq!(
        fs::read_to_string(dir.0.join("widgets/generated/mju_cjr.rs")).unwrap(),
        generated
    );
}

#[test]
fn module_name_collisions_fail_before_writing_widgets() {
    let dir = TestDir::new();
    let source = r#"
- fx_name: "JS: Alpha-Beta"
  params: []
- fx_name: "JS: Alpha Beta"
  params: []
"#;
    fs::write(dir.0.join("source.yaml"), source).unwrap();
    let effects: Vec<Fx> = serde_yaml::from_str(source).unwrap();
    let (layout, _) = layout::generate(&effects[0], 4).unwrap();
    fs::write(
        dir.0
            .join("layouts")
            .join(layout::filename(&effects[0].fx_name)),
        serde_yaml::to_string(&layout).unwrap(),
    )
    .unwrap();
    let output = dir.run();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("duplicate FX module name"));
    assert!(!dir.0.join("widgets/mod.rs").exists());
}

#[test]
fn cli_reports_source_allow_list_and_processing_failures() {
    let dir = TestDir::new();
    let source = dir.0.join("source.yaml");
    let mut command = Command::new(env!("CARGO_BIN_EXE_reaper_fxgen"));
    let output = command.arg(dir.0.join("missing.yaml")).output().unwrap();
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(
        error.contains("reading FX source") && error.contains("missing.yaml"),
        "{error}"
    );
    assert!(!error.contains("panicked"));

    fs::write(&source, "- fx_name: broken\n  params: [").unwrap();
    let output = dir.run();
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(
        error.contains("parsing FX source") && error.contains("source.yaml"),
        "{error}"
    );

    fs::write(&source, include_str!("fixtures/layout_fx.yaml")).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_reaper_fxgen"))
        .arg(&source)
        .arg("--allow-list")
        .arg(dir.0.join("missing-list.txt"))
        .arg("--out-dir")
        .arg(dir.0.join("fx"))
        .output()
        .unwrap();
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(
        error.contains("reading allow-list") && error.contains("missing-list.txt"),
        "{error}"
    );
    assert!(!dir.0.join("fx").exists());

    fs::write(
        &source,
        "- fx_name: 'AU: Example'\n  params: []\n- fx_name: 'AUi: Example'\n  params: []\n",
    )
    .unwrap();
    let output = dir.run();
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(
        error.contains("processing FX source")
            && error.contains("AU: Example")
            && error.contains("AUi: Example"),
        "{error}"
    );
    assert!(!error.contains("panicked"));
}

#[cfg(unix)]
#[test]
fn cli_captures_rustfmt_errors_with_fx_and_output_context() {
    use std::os::unix::fs::PermissionsExt;

    let dir = TestDir::new();
    let tools = dir.0.join("tools");
    fs::create_dir(&tools).unwrap();
    let rustfmt = tools.join("rustfmt");
    fs::write(
        &rustfmt,
        "#!/bin/sh\ncat >/dev/null\nprintf 'formatter detail\\n' >&2\nexit 42\n",
    )
    .unwrap();
    fs::set_permissions(&rustfmt, fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:/usr/bin:/bin", tools.display());
    let output = Command::new(env!("CARGO_BIN_EXE_reaper_fxgen"))
        .arg(dir.0.join("source.yaml"))
        .arg("--out-dir")
        .arg(dir.0.join("fx"))
        .env("PATH", path)
        .output()
        .unwrap();
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(
        error.contains("generating FX module") && error.contains("formatting FX"),
        "{error}"
    );
    assert!(
        error.contains("fx/") && error.contains("formatter detail") && error.contains("42"),
        "{error}"
    );
    assert!(!error.contains("panicked"));

    fs::write(dir.0.join("source.yaml"), "[]\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_reaper_fxgen"))
        .arg(dir.0.join("source.yaml"))
        .arg("--widget-output-dir")
        .arg(dir.0.join("widgets"))
        .arg("--layout-generated-dir")
        .arg(dir.0.join("layouts"))
        .arg("--layout-custom-dir")
        .arg(dir.0.join("custom-layouts"))
        .env("PATH", format!("{}:/usr/bin:/bin", tools.display()))
        .output()
        .unwrap();
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(
        error.contains("formatting widget registry")
            && error.contains("widgets/mod.rs")
            && error.contains("formatter detail"),
        "{error}"
    );
}

#[test]
fn cli_reports_output_directory_failure() {
    let dir = TestDir::new();
    let target = dir.0.join("not-a-directory");
    fs::write(&target, "file").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_reaper_fxgen"))
        .arg(dir.0.join("source.yaml"))
        .arg("--out-dir")
        .arg(target.join("fx"))
        .output()
        .unwrap();
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(
        error.contains("inspecting") && error.contains("not-a-directory"),
        "{error}"
    );
}
