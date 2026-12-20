use clap::{Parser, Subcommand};
use reaper_fxgen::layout::{self, Diagnostics, Fx, Layout};
use std::collections::{HashMap, HashSet};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(about = "Generate and validate editable FX widget layouts")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create layouts for FX that do not already have one.
    Generate {
        source: PathBuf,
        #[arg(long)]
        layout_dir: PathBuf,
        #[arg(long, default_value_t = 16)]
        widgets: usize,
    },
    /// Check existing layouts against the source FX dump.
    Validate {
        source: PathBuf,
        #[arg(long)]
        layout_dir: PathBuf,
    },
}

fn report(fx: &str, diagnostics: Diagnostics) -> bool {
    for warning in diagnostics.warnings {
        eprintln!("warning: {fx}: {warning}");
    }
    for error in &diagnostics.errors {
        eprintln!("error: {fx}: {error}");
    }
    diagnostics.errors.is_empty()
}

fn read_source(path: &Path) -> Result<Vec<Fx>, String> {
    let data = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let effects: Vec<Fx> =
        serde_yaml::from_str(&data).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut names = HashSet::new();
    let mut files = HashMap::new();
    for fx in &effects {
        if !names.insert(&fx.fx_name) {
            return Err(format!("duplicate FX name {:?}", fx.fx_name));
        }
        if let Some(other) = files.insert(layout::filename(&fx.fx_name), &fx.fx_name) {
            return Err(format!(
                "FX names {other:?} and {:?} produce the same layout filename",
                fx.fx_name
            ));
        }
    }
    Ok(effects)
}

fn read_layout(path: &Path) -> Result<Layout, String> {
    let data = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    serde_yaml::from_str(&data).map_err(|error| format!("{}: {error}", path.display()))
}

fn write_new(path: &Path, layout: &Layout) -> Result<(), String> {
    let data = serde_yaml::to_string(layout).map_err(|error| error.to_string())?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    if let Err(error) = file.write_all(data.as_bytes()) {
        return Err(format!(
            "{}: write failed: {error}; the newly created file may be incomplete",
            path.display()
        ));
    }
    Ok(())
}

fn run(source: &Path, directory: &Path, widgets: Option<usize>) -> Result<bool, String> {
    let effects = read_source(source)?;
    if let Some(count) = widgets {
        if count < 2 {
            return Err("widget count must be at least 2".into());
        }
        fs::create_dir_all(directory)
            .map_err(|error| format!("{}: {error}", directory.display()))?;
    } else if !directory.is_dir() {
        return Err(format!("{} is not a layout directory", directory.display()));
    }
    let mut ok = true;
    let expected: HashSet<_> = effects
        .iter()
        .map(|fx| layout::filename(&fx.fx_name))
        .collect();
    for entry in
        fs::read_dir(directory).map_err(|error| format!("{}: {error}", directory.display()))?
    {
        let entry = entry.map_err(|error| error.to_string())?;
        if let Some(name) = entry.file_name().to_str() {
            if name.starts_with("fx_") && name.ends_with(".yaml") && !expected.contains(name) {
                eprintln!(
                    "warning: {}: no corresponding FX in source; preserved",
                    entry.path().display()
                );
            }
        }
    }
    for fx in effects {
        let path = directory.join(layout::filename(&fx.fx_name));
        match fs::symlink_metadata(&path) {
            Ok(_) => match read_layout(&path) {
                Ok(existing) => {
                    if let Some(count) = widgets {
                        if existing.widget_count != count {
                            eprintln!("warning: {}: existing layout uses {} widgets, requested {count}; preserved", fx.fx_name, existing.widget_count);
                        }
                    }
                    ok &= report(&fx.fx_name, layout::validate(&existing, &fx));
                }
                Err(error) => {
                    eprintln!("error: {}: {error}", fx.fx_name);
                    ok = false;
                }
            },
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                if let Some(count) = widgets {
                    match layout::generate(&fx, count) {
                        Ok((generated, diagnostics)) => {
                            let mut checked = layout::validate(&generated, &fx);
                            checked.warnings.extend(diagnostics.warnings);
                            checked.errors.extend(diagnostics.errors);
                            checked.warnings.sort();
                            checked.warnings.dedup();
                            if report(&fx.fx_name, checked) {
                                match write_new(&path, &generated) {
                                    Ok(()) => {
                                        println!("created {} ({})", path.display(), fx.fx_name)
                                    }
                                    Err(error) => {
                                        eprintln!("error: {}: {error}", fx.fx_name);
                                        ok = false;
                                    }
                                }
                            } else {
                                ok = false;
                            }
                        }
                        Err(diagnostics) => {
                            report(&fx.fx_name, diagnostics);
                            ok = false;
                        }
                    }
                } else {
                    eprintln!(
                        "error: {}: layout {} is missing",
                        fx.fx_name,
                        path.display()
                    );
                    ok = false;
                }
            }
            Err(error) => {
                eprintln!("error: {}: {}: {error}", fx.fx_name, path.display());
                ok = false;
            }
        }
    }
    Ok(ok)
}

fn main() {
    let result = match Cli::parse().command {
        Command::Generate {
            source,
            layout_dir,
            widgets,
        } => run(&source, &layout_dir, Some(widgets)),
        Command::Validate { source, layout_dir } => run(&source, &layout_dir, None),
    };
    match result {
        Ok(true) => {}
        Ok(false) => std::process::exit(1),
        Err(error) => {
            eprintln!("error: {error}");
            std::process::exit(1);
        }
    }
}
