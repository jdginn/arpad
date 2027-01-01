use clap::{Parser, Subcommand};
use reaper_fxgen::fx_name::{read_allow_list, split_fx_name};
use reaper_fxgen::layout::{self, Diagnostics, Fx, Layout};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(about = "Generate and validate editable FX widget layouts")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Refresh generated layouts and validate generated and custom layouts.
    Generate {
        source: PathBuf,
        /// File listing FX base names to generate, one per line.
        #[arg(short, long)]
        allow_list: Option<PathBuf>,
        #[arg(long, default_value = "src/fx/layouts/generated")]
        generated_dir: PathBuf,
        #[arg(long, default_value = "src/fx/layouts/custom")]
        custom_dir: PathBuf,
        #[arg(long, default_value_t = 16)]
        widgets: usize,
    },
    /// Check generated and custom layouts against the source FX dump.
    Validate {
        source: PathBuf,
        #[arg(long, default_value = "src/fx/layouts/generated")]
        generated_dir: PathBuf,
        #[arg(long, default_value = "src/fx/layouts/custom")]
        custom_dir: PathBuf,
    },
}

fn report(fx: &str, context: &str, diagnostics: Diagnostics) -> bool {
    for warning in diagnostics.warnings {
        eprintln!("warning: {fx}: {context}: {warning}");
    }
    for error in &diagnostics.errors {
        eprintln!("error: {fx}: {context}: {error}");
    }
    diagnostics.errors.is_empty()
}

fn read_source(
    path: &Path,
    allow_names: Option<&HashSet<String>>,
) -> Result<(Vec<Fx>, HashSet<String>), String> {
    let data = fs::read_to_string(path)
        .map_err(|error| format!("reading FX source {}: {error}", path.display()))?;
    let mut effects: Vec<Fx> = serde_yaml::from_str(&data)
        .map_err(|error| format!("parsing FX source {}: {error}", path.display()))?;
    let mut names = HashSet::new();
    let mut files = HashMap::new();
    for fx in &effects {
        if !names.insert(&fx.fx_name) {
            return Err(format!(
                "validating FX source {}: duplicate FX name {:?}",
                path.display(),
                fx.fx_name
            ));
        }
        if let Some(other) = files.insert(layout::filename(&fx.fx_name), &fx.fx_name) {
            return Err(format!(
                "validating FX source {}: FX names {other:?} and {:?} produce the same layout filename {:?}",
                path.display(),
                fx.fx_name,
                layout::filename(&fx.fx_name)
            ));
        }
    }
    let known_files = files.into_keys().collect();
    if let Some(allow_names) = allow_names {
        effects.retain(|fx| allow_names.contains(&split_fx_name(&fx.fx_name).0));
    }
    for fx in &effects {
        let mut param_names = HashSet::new();
        for param in &fx.params {
            if !param_names.insert(&param.name) {
                return Err(format!(
                    "validating FX source {}: {}: duplicate parameter name {:?}",
                    path.display(),
                    fx.fx_name,
                    param.name
                ));
            }
        }
    }
    Ok((effects, known_files))
}

fn read_layout(path: &Path) -> Result<Layout, String> {
    let data = fs::read_to_string(path)
        .map_err(|error| format!("reading layout {}: {error}", path.display()))?;
    serde_yaml::from_str(&data)
        .map_err(|error| format!("parsing layout {}: {error}", path.display()))
}

fn write_generated(path: &Path, layout: &Layout) -> Result<(), String> {
    let data = serde_yaml::to_string(layout)
        .map_err(|error| format!("serializing layout {}: {error}", path.display()))?;
    match fs::symlink_metadata(path) {
        Ok(metadata) if !metadata.file_type().is_file() => {
            return Err(format!(
                "{} is not a regular file; refusing to replace it",
                path.display()
            ));
        }
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!(
                "checking layout output {}: {error}",
                path.display()
            ))
        }
    }
    fs::write(path, data).map_err(|error| format!("writing layout {}: {error}", path.display()))
}

fn validate_directory(
    effects: &[Fx],
    known_files: &HashSet<String>,
    directory: &Path,
    required: bool,
) -> Result<bool, String> {
    match fs::metadata(directory) {
        Ok(metadata) if metadata.is_dir() => {}
        Err(error) if !required && error.kind() == io::ErrorKind::NotFound => return Ok(true),
        Ok(_) => {
            return Err(format!(
                "validating layouts: {} is not a layout directory",
                directory.display()
            ))
        }
        Err(error) => {
            return Err(format!(
                "inspecting layout directory {}: {error}",
                directory.display()
            ))
        }
    }
    for entry in fs::read_dir(directory)
        .map_err(|error| format!("listing layout directory {}: {error}", directory.display()))?
    {
        let entry = entry.map_err(|error| {
            format!(
                "reading entry in layout directory {}: {error}",
                directory.display()
            )
        })?;
        if let Some(name) = entry.file_name().to_str() {
            if name.starts_with("fx_") && name.ends_with(".yaml") && !known_files.contains(name) {
                eprintln!(
                    "warning: {}: no corresponding FX in source; preserved",
                    entry.path().display()
                );
            }
        }
    }

    let mut ok = true;
    for fx in effects {
        let path = directory.join(layout::filename(&fx.fx_name));
        match fs::symlink_metadata(&path) {
            Ok(_) => match read_layout(&path) {
                Ok(existing) => {
                    ok &= report(
                        &fx.fx_name,
                        &format!("validating layout {}", path.display()),
                        layout::validate(&existing, fx),
                    )
                }
                Err(error) => {
                    eprintln!("error: {}: {error}", fx.fx_name);
                    ok = false;
                }
            },
            Err(error) if error.kind() == io::ErrorKind::NotFound && !required => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                eprintln!(
                    "error: {}: validating layout: {} is missing",
                    fx.fx_name,
                    path.display()
                );
                ok = false;
            }
            Err(error) => {
                eprintln!(
                    "error: {}: inspecting layout {}: {error}",
                    fx.fx_name,
                    path.display()
                );
                ok = false;
            }
        }
    }
    Ok(ok)
}

fn same_directory(first: &Path, second: &Path) -> Result<bool, String> {
    fn resolve(path: &Path) -> Result<PathBuf, String> {
        match fs::canonicalize(path) {
            Ok(resolved) => Ok(resolved),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(path.to_path_buf()),
            Err(error) => Err(format!(
                "resolving layout directory {}: {error}",
                path.display()
            )),
        }
    }
    Ok(resolve(first)? == resolve(second)?)
}

fn run(
    source: &Path,
    generated_dir: &Path,
    custom_dir: &Path,
    widgets: Option<usize>,
    allow_list: Option<&Path>,
) -> Result<bool, String> {
    let allow_names = allow_list.map(read_allow_list).transpose()?;
    let (effects, known_files) = read_source(source, allow_names.as_ref())?;
    if let Some(count) = widgets {
        if count < 2 {
            return Err(format!(
                "generating layouts: widget count must be at least 2 (got {count})"
            ));
        }
        fs::create_dir_all(generated_dir).map_err(|error| {
            format!(
                "creating generated layout directory {}: {error}",
                generated_dir.display()
            )
        })?;
    }
    if same_directory(generated_dir, custom_dir)? {
        return Err(format!(
            "checking layout directories: generated {} and custom {} must be different",
            generated_dir.display(),
            custom_dir.display()
        ));
    }
    let mut generation_ok = true;
    if let Some(count) = widgets {
        for fx in &effects {
            match layout::generate(fx, count) {
                Ok((generated, diagnostics)) => {
                    let mut checked = layout::validate(&generated, fx);
                    checked.warnings.extend(diagnostics.warnings);
                    checked.errors.extend(diagnostics.errors);
                    checked.warnings.sort();
                    checked.warnings.dedup();
                    let path = generated_dir.join(layout::filename(&fx.fx_name));
                    if report(
                        &fx.fx_name,
                        &format!("generating layout {}", path.display()),
                        checked,
                    ) {
                        match write_generated(&path, &generated) {
                            Ok(()) => println!("generated {} ({})", path.display(), fx.fx_name),
                            Err(error) => {
                                eprintln!("error: {}: {error}", fx.fx_name);
                                generation_ok = false;
                            }
                        }
                    } else {
                        generation_ok = false;
                    }
                }
                Err(diagnostics) => {
                    report(&fx.fx_name, "generating layout", diagnostics);
                    generation_ok = false;
                }
            }
        }
    }
    let generated_ok = validate_directory(&effects, &known_files, generated_dir, true)?;
    let custom_ok = validate_directory(&effects, &known_files, custom_dir, false)?;
    Ok(generation_ok && generated_ok && custom_ok)
}

fn main() {
    let result = match Cli::parse().command {
        Command::Generate {
            source,
            allow_list,
            generated_dir,
            custom_dir,
            widgets,
        } => run(
            &source,
            &generated_dir,
            &custom_dir,
            Some(widgets),
            allow_list.as_deref(),
        ),
        Command::Validate {
            source,
            generated_dir,
            custom_dir,
        } => run(&source, &generated_dir, &custom_dir, None, None),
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
