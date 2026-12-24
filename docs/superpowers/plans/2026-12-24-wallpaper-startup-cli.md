# Wallpaper and Startup CLI Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Add Wayland wallpaper commands and a non-blocking Qtile integration for launching configured startup commands.

**Architecture:** Keep CLI orchestration in the existing Clap binary and reuse the YAML parser. Wallpaper commands accept `--backend wpaperd|awww`, defaulting to wpaperd; both use their installed Wayland CLI after the chosen daemon is started by the YAML `startup` map. `wallpaper random` selects from a directory and applies a new image at the configured interval, preserving each backend's transitions. `startup` reads `startup` and the referenced values from `environment` in one or more YAML files and launches each entry with the user shell. Qtile calls the installed CLI with `subprocess.Popen`, keeping process execution outside the Qtile event loop and avoiding a Python extension ABI.

**Tech Stack:** Rust 2021, existing Clap/serde_json/yaml_serde dependencies, `std::process`, system `wpaperd`/`wpaperctl` or `awww`/`awww-daemon` executables, Python standard library for the Qtile hook.

**Spec:** `../../private-specs/ebenezer/specs/002-ebenezer-rust-core.md`; current local behavior evidence: `qtile/config.yml`, `qtile-ebenezer/ebenezer/core/startup.py`.

## Global Constraints

- Wayland is the only supported Qtile backend; Hyprland/Qtile compatibility is via external Wayland tools.
- Do not add Rust or Python dependencies for these commands.
- Keep compositor-independent wallpaper logic in Rust; delegate actual rendering and transitions to `wpaperd` or `awww`.
- Python must not block Qtile's main event loop or load the Rust library directly.
- Startup command failures are reported per entry and do not prevent later entries from launching.
- Do not rewrite or remove unrelated dirty files in the repository.

## Review Focus

- Missing/unreadable config, absent `startup`, and malformed startup values must return clear errors; test in startup parser/CLI task.
- Shell command substitution must expose YAML `environment` values and retain inherited environment; test with a temporary executable that records its environment.
- Empty wallpaper directories and unsupported files must return clear errors; test selection logic.
- `awww` missing or returning failure must surface a useful error; test with a fake executable on `PATH`.
- A Qtile hook must return without waiting for startup children; inspect the Python integration and keep it to `Popen`.

---

### Task 1: Wayland wallpaper command

**Files:**
- Create: `src/wallpaper.rs`
- Modify: `src/main.rs`
- Modify: `src/lib.rs`
- Create: `tests/wallpaper_command.rs`

**Interfaces:**
- CLI: `ebenezer wallpaper set <PATH> [--backend wpaperd|awww]`; `ebenezer wallpaper random <DIRECTORY> [--timeout MINUTES] [--backend wpaperd|awww]`.
- `set` accepts one image file or selects one image from a directory. `random` applies a new random image immediately and repeats at the given interval when supplied.
- Backend defaults to `wpaperd`; wpaperd uses `wpaperctl set <absolute-image-path>`, and awww uses `awww img <absolute-image-path>`.
- The matching daemon is launched separately from the YAML startup map (`wpaperd -d` or `awww-daemon`). Retry backend application briefly at startup to cover daemon readiness.
- Image extensions: png, jpg, jpeg, webp, bmp, gif, avif (case-insensitive).
- Do not shell-interpolate wallpaper paths.

- [ ] Add failing tests for file selection, directory selection, empty directory, unsupported files, and backend invocation via a temporary fake `awww`.
- [ ] Run the focused test and verify it fails because the command/module is missing.
- [ ] Implement selection and invocation in `src/wallpaper.rs`; wire Clap subcommands.
- [ ] Run focused and full `cargo test`; verify the CLI help exposes wallpaper subcommands.

### Task 2: YAML startup runner

**Files:**
- Create: `src/startup.rs`
- Modify: `src/main.rs`
- Modify: `src/lib.rs`
- Create: `tests/startup_command.rs`

**Interfaces:**
- CLI: `ebenezer startup [--config PATH ...]`; default config is `~/.config/qtile/config.yml`. Multiple files merge in argument order using `merge_yaml_files`.
- Each string in the merged `startup` mapping launches as `sh -c <command>` with inherited process environment plus scalar values from the merged `environment` mapping.
- Launch every command without waiting for its lifetime; wait only for the short shell startup attempt, collect spawn/status errors, print them with the entry name, continue, and exit nonzero if one or more entries fail.
- Resolve a leading `~` in config paths; preserve the current `&` shell syntax.

- [ ] Add failing tests for configured commands receiving environment values, continuing after one invalid command, missing config, and malformed startup entries.
- [ ] Run the focused tests and verify they fail for missing startup behavior.
- [ ] Implement startup parsing/launch and wire Clap.
- [ ] Run focused/full `cargo test` and verify `ebenezer startup --help`.

### Task 3: Qtile invocation and documentation

**Files:**
- Modify: `qtile/config_wayland.py` (dotfiles repository)
- Modify: `README.md`

**Interfaces:**
- The Qtile `startup_once` hook starts `ebenezer startup --config ~/.config/qtile/config.yml` via `subprocess.Popen` and returns immediately.
- Keep the Rust executable as the only startup runner; no direct Python YAML parsing or C ABI startup function.
- Update `qtile/config.yml` to start `wpaperd -d` and use `--backend wpaperd` for its wallpaper command; document the equivalent awww daemon and flag for switching backends.
- Document both optional system dependencies and show the CLI commands and hook invocation.

- [ ] Add/update a small Python-level check only if the existing repository has an appropriate test mechanism; otherwise validate syntax with `python3 -m py_compile`.
- [ ] Run the Python check and the Rust full test suite.
- [ ] Review final diff to confirm no other files or dependencies changed.
