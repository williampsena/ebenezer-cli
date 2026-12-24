use crate::merge_yaml_files;
use serde_json::Value;
use std::{path::PathBuf, process::Command};
pub fn default_config() -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME").ok_or("HOME is not set")?;
    Ok(PathBuf::from(home).join(".config/qtile/config.yml"))
}
fn expand_home(path: PathBuf) -> Result<PathBuf, String> {
    let text = path.to_string_lossy();
    if text == "~" || text.starts_with("~/") {
        let home = std::env::var_os("HOME").ok_or("HOME is not set")?;
        let suffix = text.strip_prefix('~').unwrap();
        return Ok(PathBuf::from(home).join(suffix.trim_start_matches('/')));
    }
    Ok(path)
}
fn scalar_environment(config: &Value) -> Result<Vec<(String, String)>, String> {
    let Some(values) = config.get("environment") else {
        return Ok(Vec::new());
    };
    let map = values.as_object().ok_or("environment must be a mapping")?;
    map.iter()
        .map(|(key, value)| {
            let scalar = match value {
                Value::String(s) => s.clone(),
                Value::Number(n) => n.to_string(),
                Value::Bool(b) => b.to_string(),
                Value::Null | Value::Array(_) | Value::Object(_) => {
                    return Err(format!("environment value {key} must be scalar"))
                }
            };
            Ok((key.clone(), scalar))
        })
        .collect()
}

fn environment_for_command(command: &str, values: &[(String, String)]) -> Vec<(String, String)> {
    let bytes = command.as_bytes();
    let mut referenced = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'$' {
            index += 1;
            continue;
        }

        let start = index + 1;
        if bytes.get(start) == Some(&b'{') {
            if let Some(end_offset) = bytes[start + 1..].iter().position(|byte| *byte == b'}') {
                let end = start + 1 + end_offset;
                referenced.push(&command[start + 1..end]);
                index = end + 1;
                continue;
            }
        } else if bytes.get(start).is_some_and(u8::is_ascii_alphabetic)
            || bytes.get(start) == Some(&b'_')
        {
            let mut end = start + 1;
            while bytes
                .get(end)
                .is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
            {
                end += 1;
            }
            referenced.push(&command[start..end]);
            index = end;
            continue;
        }
        index += 1;
    }

    values
        .iter()
        .filter(|(key, _)| referenced.contains(&key.as_str()))
        .cloned()
        .collect()
}
pub fn run(config_paths: &[PathBuf]) -> Result<(), String> {
    let paths = if config_paths.is_empty() {
        vec![default_config()?]
    } else {
        config_paths.to_vec()
    };
    let paths = paths
        .into_iter()
        .map(expand_home)
        .collect::<Result<Vec<_>, _>>()?;
    let config = merge_yaml_files(&paths)?;
    let entries = config
        .get("startup")
        .ok_or("configuration has no startup mapping")?
        .as_object()
        .ok_or("startup must be a mapping")?;
    let env = scalar_environment(&config)?;
    let mut errors = Vec::new();
    for (name, command) in entries {
        let Some(command) = command.as_str() else {
            errors.push(format!("{name}: startup command must be a string"));
            continue;
        };
        if let Err(error) = Command::new("sh")
            .arg("-c")
            .arg(command)
            .envs(environment_for_command(command, &env))
            .spawn()
        {
            errors.push(format!("{name}: could not start command: {error}"));
        }
    }
    for error in &errors {
        eprintln!("startup: {error}");
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} startup command(s) could not be started",
            errors.len()
        ))
    }
}
