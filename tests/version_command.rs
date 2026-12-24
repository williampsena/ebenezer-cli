use std::process::Command;

#[test]
fn version_command_prints_the_current_package_version() {
    let output = Command::new(env!("CARGO_BIN_EXE_ebenezer"))
        .arg("version")
        .output()
        .expect("run ebenezer version");

    assert!(
        output.status.success(),
        "version command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout).expect("version output is UTF-8"),
        format!("{}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn help_displays_scripture_before_clap_command_help() {
    let output = Command::new(env!("CARGO_BIN_EXE_ebenezer"))
        .arg("--help")
        .output()
        .expect("run ebenezer --help");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("help output is UTF-8");
    assert!(stdout.starts_with("Then Samuel took a stone, and set it between Mizpeh and Shen, and called the name of it Ebenezer, saying, Hitherto hath the LORD helped us. (1 Samuel 7:12, KJV)\n"));
    assert!(stdout.contains("Usage: ebenezer <COMMAND>"));
    assert!(stdout.contains("Commands:"));
    assert!(stdout.contains("Options:"));
}
