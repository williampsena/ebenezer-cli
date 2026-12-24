use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf, process::Command};
fn temp_dir(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("ebenezer-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).expect("create temp directory");
    path
}
fn test_backend(program: &str, action: &str, backend: &str) {
    let root = temp_dir(backend);
    let bin = root.join("bin");
    fs::create_dir(&bin).unwrap();
    let record = root.join("args.txt");
    let executable = bin.join(program);
    fs::write(
        &executable,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}'\n",
            record.display()
        ),
    )
    .unwrap();
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
    let image = root.join("image with spaces.jpg");
    fs::write(&image, "image").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_ebenezer"))
        .args([
            "wallpaper",
            "set",
            image.to_str().unwrap(),
            "--backend",
            backend,
        ])
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read_to_string(record).unwrap(),
        format!("{action}\n{}\n", image.display())
    );
    let _ = fs::remove_dir_all(root);
}
#[test]
fn set_uses_selected_wpaperd_backend_without_interpreting_path() {
    test_backend("wpaperctl", "set", "wpaperd")
}
#[test]
fn set_uses_awww_when_selected() {
    test_backend("awww", "img", "awww")
}
#[test]
fn set_rejects_a_directory_with_no_supported_images() {
    let root = temp_dir("empty-wallpapers");
    let output = Command::new(env!("CARGO_BIN_EXE_ebenezer"))
        .args(["wallpaper", "set", root.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("no supported image files"));
    let _ = fs::remove_dir_all(root);
}
