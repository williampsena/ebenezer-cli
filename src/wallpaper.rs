use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Backend {
    Wpaperd,
    Awww,
}
pub fn select_image(path: &Path) -> Result<PathBuf, String> {
    if path.is_file() {
        if supported_image(path) {
            return path
                .canonicalize()
                .map_err(|e| format!("{}: {e}", path.display()));
        }
        return Err(format!("unsupported image file: {}", path.display()));
    }
    if !path.is_dir() {
        return Err(format!("{} is not a file or directory", path.display()));
    }
    let mut images = fs::read_dir(path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_file() && supported_image(p))
        .collect::<Vec<_>>();
    images.sort();
    if images.is_empty() {
        return Err(format!("no supported image files in {}", path.display()));
    }
    let tick = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as usize;
    images[tick % images.len()]
        .canonicalize()
        .map_err(|e| format!("could not resolve wallpaper path: {e}"))
}
fn supported_image(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| {
            matches!(
                e.to_ascii_lowercase().as_str(),
                "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif" | "avif"
            )
        })
        .unwrap_or(false)
}
pub fn apply(path: &Path, backend: Backend) -> Result<(), String> {
    let image = select_image(path)?;
    let (program, action) = match backend {
        Backend::Wpaperd => ("wpaperctl", "set"),
        Backend::Awww => ("awww", "img"),
    };
    let mut last = String::new();
    for attempt in 0..10 {
        match Command::new(program).arg(action).arg(&image).status() {
            Ok(s) if s.success() => return Ok(()),
            Ok(s) => last = format!("{program} exited with {s}"),
            Err(e) => last = format!("could not run {program}: {e}"),
        }
        if attempt < 9 {
            thread::sleep(Duration::from_millis(250));
        }
    }
    Err(last)
}
pub fn random(path: &Path, backend: Backend, timeout: Option<u64>) -> Result<(), String> {
    if timeout == Some(0) {
        return Err("wallpaper timeout must be greater than zero minutes".into());
    }
    loop {
        apply(path, backend)?;
        let Some(minutes) = timeout else {
            return Ok(());
        };
        thread::sleep(Duration::from_secs(minutes.saturating_mul(60)));
    }
}
