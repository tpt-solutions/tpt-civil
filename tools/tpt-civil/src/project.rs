//! `civil project`: work with project files (`tpt-civil-project`, a JSON envelope around one app's
//! inputs).
//!
//!   civil project wrap INPUT.toml --app APP --title TEXT [--out FILE]   TOML input -> project file
//!   civil project check FILE                                            check the envelope
//!   civil project run FILE [app flags such as --format json --out FILE --as-of DATE]

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use tpt_civil_cli::{read_text, write_output};
use tpt_civil_project::Project;

use crate::sweep::app_exe;

/// Dispatch `civil project SUBCOMMAND ...`.
pub fn run(args: &[String]) -> Result<ExitCode, String> {
    match args.split_first() {
        Some((sub, rest)) if sub == "wrap" => wrap(rest),
        Some((sub, rest)) if sub == "check" => check(rest),
        Some((sub, rest)) if sub == "run" => run_project(rest),
        _ => Err("project needs wrap, check or run; see civil --help".into()),
    }
}

fn wrap(args: &[String]) -> Result<ExitCode, String> {
    let f = crate::flags(args, &["--app", "--title", "--out"], &[])?;
    let [input] = f.positional.as_slice() else {
        return Err("project wrap needs one INPUT.toml".into());
    };
    let app = f.value("--app").ok_or("project wrap needs --app APP")?;
    let title = f
        .value("--title")
        .ok_or("project wrap needs --title TEXT")?;
    let table: toml::Table =
        toml::from_str(&read_text(Path::new(input))?).map_err(|e| format!("{input}: {e}"))?;
    let inputs = match serde_json::to_value(&table).map_err(|e| e.to_string())? {
        serde_json::Value::Object(map) => map,
        _ => unreachable!("a TOML table is always an object"),
    };
    let project = Project::new(app, title, inputs).map_err(|e| e.to_string())?;
    let out = f.value("--out").map(PathBuf::from);
    if let Some(path) = &out {
        if path.exists() {
            return Err(format!(
                "{} already exists; choose another name",
                path.display()
            ));
        }
    }
    let text = project.to_json_string().map_err(|e| e.to_string())?;
    write_output(text.as_bytes(), out.as_deref())?;
    Ok(ExitCode::SUCCESS)
}

fn check(args: &[String]) -> Result<ExitCode, String> {
    let f = crate::flags(args, &[], &[])?;
    let [file] = f.positional.as_slice() else {
        return Err("project check needs one FILE".into());
    };
    match Project::from_json_str(&read_text(Path::new(file))?) {
        Ok(p) => {
            println!(
                "ok: {} project '{}' ({} input(s))",
                p.app,
                p.title,
                p.inputs.len()
            );
            Ok(ExitCode::SUCCESS)
        }
        Err(e) => {
            println!("error: {e}");
            Ok(ExitCode::from(1))
        }
    }
}

fn run_project(args: &[String]) -> Result<ExitCode, String> {
    let (file, passthrough) = args.split_first().ok_or("project run needs a FILE")?;
    let project =
        Project::from_json_str(&read_text(Path::new(file))?).map_err(|e| e.to_string())?;
    let table: toml::Table =
        serde_json::from_value(serde_json::Value::Object(project.inputs.clone()))
            .map_err(|e| format!("{file}: inputs cannot be written as TOML: {e}"))?;
    let exe = app_exe(&project.app)?;
    let tmp = std::env::temp_dir().join(format!("civil-project-{}.toml", std::process::id()));
    std::fs::write(&tmp, toml::to_string(&table).map_err(|e| e.to_string())?)
        .map_err(|e| format!("cannot write {}: {e}", tmp.display()))?;
    let status = Command::new(&exe)
        .arg("--input")
        .arg(&tmp)
        .args(passthrough)
        .status();
    let _ = std::fs::remove_file(&tmp);
    let status = status.map_err(|e| format!("cannot run {}: {e}", exe.display()))?;
    Ok(ExitCode::from(
        status.code().unwrap_or(2).clamp(0, 255) as u8
    ))
}
