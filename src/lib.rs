use core::ffi::c_char;
pub mod config;
pub mod startup;
pub mod wallpaper;
pub use config::{ebenezer_config_merge_yaml, ebenezer_string_free, merge_yaml_files};
/// Current version from the Cargo package metadata.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
static VERSION_C: &[u8] = concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes();
/// Return the current version as a NUL-terminated string for C callers.
///
/// The returned pointer refers to static storage and must not be freed.
#[unsafe(no_mangle)]
pub extern "C" fn ebenezer_core_version() -> *const c_char {
    VERSION_C.as_ptr().cast()
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CStr;
    #[test]
    fn exported_version_matches_the_package_version() {
        let version = unsafe { CStr::from_ptr(ebenezer_core_version()) };
        assert_eq!(version.to_str().expect("version is UTF-8"), VERSION);
    }
}
