use std::{fs, path::PathBuf, process::Command};
fn temp_dir(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("ebenezer-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).expect("create temp directory");
    path
}
#[test]
fn startup_runs_configured_commands_with_yaml_environment() {
    let root = temp_dir("startup-test");
    let output_file = root.join("value.txt");
    let config = root.join("config.yml");
    fs::write(&config,format!("environment:\n  output_file: '{}'\n  greeting: hello\nstartup:\n  first: 'printf \"%s\" \"$greeting\" > \"$output_file\" &'\n  second: 'true'\n",output_file.display())).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_ebenezer"))
        .args(["startup", "--config", config.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for _ in 0..50 {
        if output_file.exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(fs::read_to_string(output_file).unwrap(), "hello");
    let _ = fs::remove_dir_all(root);
}
#[test]
fn startup_reports_missing_config() {
    let root = temp_dir("startup-missing");
    let config = root.join("missing.yml");
    let output = Command::new(env!("CARGO_BIN_EXE_ebenezer"))
        .args(["startup", "--config", config.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("missing.yml"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn startup_does_not_export_unreferenced_yaml_environment_values() {
    let root = temp_dir("startup-environment");
    let output_file = root.join("environment.txt");
    let config = root.join("config.yml");
    fs::write(
        &config,
        format!(
            "environment:\n  output_file: '{}'\n  private_token: do-not-export\nstartup:\n  inspect: 'env > \"$output_file\" &'\n",
            output_file.display()
        ),
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_ebenezer"))
        .args(["startup", "--config", config.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for _ in 0..50 {
        if output_file.exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let environment = fs::read_to_string(output_file).unwrap();
    assert!(!environment.contains("private_token=do-not-export"));
    let _ = fs::remove_dir_all(root);
}
