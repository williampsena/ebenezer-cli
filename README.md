# Ebenezer

Ebenezer is being rebuilt incrementally in Rust. This branch is the minimal Rust starter; the existing Go implementation remains available on `main` for reference.

## Build

```sh
cargo build --release
```

The release build produces `target/release/ebenezer` and
`target/release/libebenezer_core.so`. The shared library exports
`ebenezer_core_version()` for C callers.

## Use

```sh
ebenezer version
```

The command prints the package version from `Cargo.toml`.

## Wayland wallpaper

`wpaperd` is the default backend and keeps its transitions. Start its daemon
from the desktop startup configuration, then select or rotate wallpapers:

```sh
wpaperd -d
ebenezer wallpaper set ~/Pictures/Wallpapers/Active
ebenezer wallpaper random ~/Pictures/Wallpapers/Active --timeout 30
```

`awww` is also supported. Start `awww-daemon` and pass `--backend awww`:

```sh
awww-daemon
ebenezer wallpaper set ~/Pictures/Wallpapers/Active --backend awww
ebenezer wallpaper random ~/Pictures/Wallpapers/Active --timeout 30 --backend awww
```

The `set` command accepts an image or a directory and chooses one supported
image from a directory. `random` chooses an image immediately; with
`--timeout`, it continues choosing at that interval in minutes.

## Qtile startup

The Qtile Wayland config launches the startup runner asynchronously:

```python
@hook.subscribe.startup_once
def start_ebenezer_services():
    subprocess.Popen([
        "ebenezer", "startup", "--config",
        str(Path.home() / ".config/qtile/config.yml"),
    ])
```

`ebenezer startup` launches each string under the YAML `startup` mapping with
the user's inherited environment and only the referenced scalar values from
the YAML `environment` mapping. Multiple config files can be merged in order
with repeated `--config` options. Keep the wallpaper daemon entry before the
wallpaper rotation entry; the dotfiles config uses `wpaperd -d` by default.

## Development

```sh
cargo run -- version
cargo test
```


## Load and merge Qtile YAML from Python

The shared library reads YAML files in order. Nested mappings are merged
recursively; later values replace earlier scalar values and lists. It returns
the merged config as JSON, which Python can decode with its standard library.

    import ctypes
    import json
    from pathlib import Path

    lib = ctypes.CDLL("/usr/lib/libebenezer_core.so")
    lib.ebenezer_config_merge_yaml.argtypes = [
        ctypes.POINTER(ctypes.c_char_p),
        ctypes.c_size_t,
    ]
    lib.ebenezer_config_merge_yaml.restype = ctypes.c_void_p
    lib.ebenezer_last_error.restype = ctypes.c_char_p
    lib.ebenezer_string_free.argtypes = [ctypes.c_void_p]
    lib.ebenezer_string_free.restype = None

    files = [
        Path.home() / ".config/qtile/colors.yml",
        Path.home() / ".config/qtile/config.yml",
    ]
    paths = (ctypes.c_char_p * len(files))(
        *(str(path).encode() for path in files)
    )

    result = lib.ebenezer_config_merge_yaml(paths, len(paths))
    if not result:
        message = lib.ebenezer_last_error().decode()
        raise RuntimeError(message)

    try:
        config = json.loads(ctypes.string_at(result))
    finally:
        lib.ebenezer_string_free(result)

The file order matters: the second file overrides matching values from the
first while unrelated keys are retained.
