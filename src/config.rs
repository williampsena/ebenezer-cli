use serde_json::{Map, Value};
use std::{
    cell::RefCell,
    ffi::{c_char, CStr, CString},
    fs,
    panic::{catch_unwind, AssertUnwindSafe},
    path::{Path, PathBuf},
    ptr, slice,
};

thread_local! {
    static LAST_ERROR: RefCell<CString> = RefCell::new(CString::new("").expect("empty string has no NUL"));
}

/// Read YAML files in order, recursively merging mappings and replacing other values.
/// Later files override earlier files. The merged root must be a YAML mapping.
pub fn merge_yaml_files<P: AsRef<Path>>(paths: &[P]) -> Result<Value, String> {
    if paths.is_empty() {
        return Err("at least one YAML file is required".to_owned());
    }

    let mut merged = Value::Object(Map::new());
    for path in paths {
        let path = path.as_ref();
        let contents =
            fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
        let value: Value = yaml_serde::from_str(&contents)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        if !value.is_object() {
            return Err(format!("{}: YAML root must be a mapping", path.display()));
        }
        merge_values(&mut merged, value);
    }

    Ok(merged)
}

fn merge_values(base: &mut Value, override_value: Value) {
    match (base, override_value) {
        (Value::Object(base), Value::Object(overrides)) => {
            for (key, value) in overrides {
                match base.get_mut(&key) {
                    Some(existing) => merge_values(existing, value),
                    None => {
                        base.insert(key, value);
                    }
                }
            }
        }
        (base, override_value) => *base = override_value,
    }
}

fn set_last_error(message: &str) {
    let message = message.replace('\0', "\\0");
    let error = CString::new(message).expect("NUL bytes were escaped");
    LAST_ERROR.with(|last_error| *last_error.borrow_mut() = error);
}

/// Merge YAML files and return the JSON object as an owned C string.
///
/// The paths pointer must address path_count valid, NUL-terminated UTF-8 paths.
/// Free a successful result with ebenezer_string_free. On failure, returns
/// null; ebenezer_last_error provides the error for the current thread.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ebenezer_config_merge_yaml(
    paths: *const *const c_char,
    path_count: usize,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        if path_count == 0 {
            return Err("at least one YAML file is required".to_owned());
        }
        if paths.is_null() {
            return Err("paths pointer is null".to_owned());
        }

        // SAFETY: The caller promises paths addresses an array of path_count pointers.
        let paths = unsafe { slice::from_raw_parts(paths, path_count) };
        let mut decoded_paths = Vec::with_capacity(path_count);
        for path in paths {
            if path.is_null() {
                return Err("a YAML path pointer is null".to_owned());
            }
            // SAFETY: The caller promises each pointer is NUL-terminated and readable.
            let path = unsafe { CStr::from_ptr(*path) }
                .to_str()
                .map_err(|error| format!("YAML paths must be UTF-8: {error}"))?;
            decoded_paths.push(PathBuf::from(path));
        }

        let value = merge_yaml_files(&decoded_paths)?;
        let json = serde_json::to_string(&value)
            .map_err(|error| format!("could not encode merged configuration as JSON: {error}"))?;
        CString::new(json)
            .map(CString::into_raw)
            .map_err(|error| format!("JSON output contains a NUL byte: {error}"))
    }));

    match result {
        Ok(Ok(json)) => {
            set_last_error("");
            json
        }
        Ok(Err(error)) => {
            set_last_error(&error);
            ptr::null_mut()
        }
        Err(_) => {
            set_last_error("unexpected error while merging YAML files");
            ptr::null_mut()
        }
    }
}

/// Get the last error from a configuration call on this thread. The pointer is
/// valid until the next configuration call on the same thread.
#[unsafe(no_mangle)]
pub extern "C" fn ebenezer_last_error() -> *const c_char {
    LAST_ERROR.with(|last_error| last_error.borrow().as_ptr())
}

/// Free a JSON string returned by ebenezer_config_merge_yaml.
///
/// # Safety
/// json must be null or a pointer returned by ebenezer_config_merge_yaml that
/// has not already been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ebenezer_string_free(json: *mut c_char) {
    if !json.is_null() {
        // SAFETY: The caller contract requires this pointer to come from CString::into_raw.
        drop(unsafe { CString::from_raw(json) });
    }
}
