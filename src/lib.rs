// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-xapp-python — Python application registry (script + interpreter launch).
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PythonAppError {
    EmptyName,
    EmptyScript,
    Duplicate(String),
    NotFound(String),
}

impl fmt::Display for PythonAppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "app name must not be empty"),
            Self::EmptyScript => write!(f, "script path must not be empty"),
            Self::Duplicate(n) => write!(f, "duplicate app: {n}"),
            Self::NotFound(n) => write!(f, "app not found: {n}"),
        }
    }
}

impl std::error::Error for PythonAppError {}

/// A registered Python application.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PythonApp {
    pub name: String,
    /// Path to the main script.
    pub script: String,
    /// Optional virtualenv directory (prepended to PATH at launch).
    pub venv: Option<String>,
    /// Interpreter override (defaults to python3).
    pub interpreter: Option<String>,
    /// Extra args passed to the script.
    pub args: Vec<String>,
}

impl PythonApp {
    pub fn new(name: impl Into<String>, script: impl Into<String>) -> Result<Self, PythonAppError> {
        let name = name.into();
        let script = script.into();
        if name.trim().is_empty() {
            return Err(PythonAppError::EmptyName);
        }
        if script.trim().is_empty() {
            return Err(PythonAppError::EmptyScript);
        }
        Ok(Self {
            name,
            script,
            venv: None,
            interpreter: None,
            args: Vec::new(),
        })
    }

    /// argv for launching: [python, script, args...]
    pub fn argv(&self) -> Vec<String> {
        let mut v = vec![self.interpreter.clone().unwrap_or_else(|| "python3".into())];
        v.push(self.script.clone());
        v.extend(self.args.iter().cloned());
        v
    }
}

/// Registry of Python apps.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct PythonAppRegistry {
    apps: BTreeMap<String, PythonApp>,
}

impl PythonAppRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, app: PythonApp) -> Result<(), PythonAppError> {
        if self.apps.contains_key(&app.name) {
            return Err(PythonAppError::Duplicate(app.name));
        }
        self.apps.insert(app.name.clone(), app);
        Ok(())
    }

    pub fn get(&self, name: &str) -> Result<&PythonApp, PythonAppError> {
        self.apps
            .get(name)
            .ok_or_else(|| PythonAppError::NotFound(name.to_string()))
    }

    pub fn get_mut(&mut self, name: &str) -> Result<&mut PythonApp, PythonAppError> {
        self.apps
            .get_mut(name)
            .ok_or_else(|| PythonAppError::NotFound(name.to_string()))
    }

    pub fn remove(&mut self, name: &str) -> Result<PythonApp, PythonAppError> {
        self.apps
            .remove(name)
            .ok_or_else(|| PythonAppError::NotFound(name.to_string()))
    }

    pub fn names(&self) -> Vec<&str> {
        self.apps.keys().map(String::as_str).collect()
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_get_aaa() {
        let mut r = PythonAppRegistry::new();
        r.add(PythonApp::new("tool", "/opt/tool/main.py").unwrap())
            .unwrap();
        assert_eq!(r.get("tool").unwrap().script, "/opt/tool/main.py");
    }

    #[test]
    fn test_empty_rejected_aaa() {
        assert_eq!(
            PythonApp::new("", "/x.py").unwrap_err(),
            PythonAppError::EmptyName
        );
        assert_eq!(
            PythonApp::new("a", "").unwrap_err(),
            PythonAppError::EmptyScript
        );
    }

    #[test]
    fn test_argv_default_interpreter_aaa() {
        let app = PythonApp::new("tool", "/x.py").unwrap();
        assert_eq!(app.argv(), vec!["python3", "/x.py"]);
    }

    #[test]
    fn test_argv_with_venv_and_args_aaa() {
        let mut app = PythonApp::new("tool", "/x.py").unwrap();
        app.interpreter = Some("/venv/bin/python".into());
        app.args = vec!["--verbose".into()];
        assert_eq!(app.argv(), vec!["/venv/bin/python", "/x.py", "--verbose"]);
    }

    #[test]
    fn test_json_roundtrip_aaa() {
        let mut r = PythonAppRegistry::new();
        r.add(PythonApp::new("t", "/t.py").unwrap()).unwrap();
        let back = PythonAppRegistry::from_json(&r.to_json().unwrap()).unwrap();
        assert_eq!(back.names(), vec!["t"]);
    }
}
