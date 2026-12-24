use ebenezer_core::{ebenezer_config_merge_yaml, ebenezer_string_free};
use std::ffi::{CStr, CString};
use std::fs;

#[test]
fn merges_yaml_files_in_order_and_returns_json() {
    let directory =
        std::env::temp_dir().join(format!("ebenezer-yaml-merge-{}", std::process::id()));
    fs::create_dir_all(&directory).expect("create temporary config directory");
    let defaults = directory.join("defaults.yml");
    let overrides = directory.join("overrides.yml");
    fs::write(
        &defaults,
        "environment:\n  terminal: alacritty\n  browser: firefox\n  wallpaper_timeout: 30\ngroups:\n  terminal: term\n  editors: editor\n",
    )
    .expect("write defaults");
    fs::write(
        &overrides,
        "environment:\n  terminal: kitty\n  wallpaper_dir: /wallpapers\ngroups:\n  terminal: term-new\n  files: files\nkeybindings:\n  - name: Reload\n",
    )
    .expect("write overrides");

    let paths = [
        CString::new(defaults.to_string_lossy().as_bytes()).expect("defaults path is valid"),
        CString::new(overrides.to_string_lossy().as_bytes()).expect("overrides path is valid"),
    ];
    let path_pointers = paths.each_ref().map(|path| path.as_ptr());
    let json_pointer =
        unsafe { ebenezer_config_merge_yaml(path_pointers.as_ptr(), path_pointers.len()) };
    assert!(!json_pointer.is_null(), "merge failed");

    let json = unsafe { CStr::from_ptr(json_pointer) }
        .to_str()
        .expect("result is UTF-8 JSON")
        .to_owned();
    unsafe { ebenezer_string_free(json_pointer) };

    assert_eq!(
        json,
        r#"{"environment":{"browser":"firefox","terminal":"kitty","wallpaper_dir":"/wallpapers","wallpaper_timeout":30},"groups":{"editors":"editor","files":"files","terminal":"term-new"},"keybindings":[{"name":"Reload"}]}"#
    );

    fs::remove_dir_all(directory).expect("remove temporary config directory");
}
