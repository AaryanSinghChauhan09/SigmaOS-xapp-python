//! sigmaos-xapp-python — Python application registry CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_xapp_python::PythonAppRegistry`.
//! Persists to `$XDG_STATE_HOME/sigmaos/python-apps.json`.

use sigmaos_xapp_python::{PythonApp, PythonAppRegistry};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{exit, Command};

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/python-apps.json")
}

fn load() -> PythonAppRegistry {
    let path = state_path();
    if path.exists() {
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(r) = PythonAppRegistry::from_json(&text) {
                return r;
            }
        }
    }
    PythonAppRegistry::new()
}

fn save(r: &PythonAppRegistry) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    fs::write(&path, r.to_json().map_err(|e| e.to_string())?)
        .map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-xapp-python <command> [args]");
    eprintln!("commands:");
    eprintln!("  add <name> <script> [--venv <dir>] [--python <interp>] [--arg <arg>]...");
    eprintln!("  remove <name>");
    eprintln!("  list");
    eprintln!("  get <name>");
    eprintln!("  launch <name> [extra args...]");
    eprintln!("  path");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "add" => {
                if args.len() < 3 {
                    return Err("usage: sigmaos-xapp-python add <name> <script> [options]".into());
                }
                let mut app = PythonApp::new(&args[1], &args[2]).map_err(|e| e.to_string())?;
                let mut i = 3;
                while i < args.len() {
                    match args[i].as_str() {
                        "--venv" if i + 1 < args.len() => {
                            app.venv = Some(args[i + 1].clone());
                            i += 2;
                        }
                        "--python" if i + 1 < args.len() => {
                            app.interpreter = Some(args[i + 1].clone());
                            i += 2;
                        }
                        "--arg" if i + 1 < args.len() => {
                            app.args.push(args[i + 1].clone());
                            i += 2;
                        }
                        other => return Err(format!("unknown flag: {other}")),
                    }
                }
                let mut r = load();
                r.add(app).map_err(|e| e.to_string())?;
                save(&r)?;
                println!("app '{}' added", args[1]);
            }
            "remove" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-xapp-python remove <name>".into());
                }
                let mut r = load();
                r.remove(&args[1]).map_err(|e| e.to_string())?;
                save(&r)?;
                println!("app '{}' removed", args[1]);
            }
            "list" => {
                for n in load().names() {
                    println!("{n}");
                }
            }
            "get" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-xapp-python get <name>".into());
                }
                let a = load().get(&args[1]).map_err(|e| e.to_string())?.clone();
                println!("name: {}", a.name);
                println!("script: {}", a.script);
                println!("venv: {}", a.venv.as_deref().unwrap_or("(none)"));
                println!(
                    "interpreter: {}",
                    a.interpreter.as_deref().unwrap_or("python3")
                );
                println!("args: {}", a.args.join(" "));
            }
            "launch" => {
                if args.len() < 2 {
                    return Err("usage: sigmaos-xapp-python launch <name> [extra args...]".into());
                }
                let mut a = load().get(&args[1]).map_err(|e| e.to_string())?.clone();
                a.args.extend(args[2..].iter().cloned());
                let argv = a.argv();
                let mut cmd = Command::new(&argv[0]);
                cmd.args(&argv[1..]);
                if let Some(v) = &a.venv {
                    let bin = format!("{v}/bin");
                    let path = env::var("PATH").unwrap_or_default();
                    cmd.env("PATH", format!("{bin}:{path}"));
                }
                let status = cmd.status().map_err(|e| format!("launch failed: {e}"))?;
                exit(status.code().unwrap_or(1));
            }
            "path" => println!("{}", state_path().display()),
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-xapp-python: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
