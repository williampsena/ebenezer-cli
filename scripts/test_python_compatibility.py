#!/usr/bin/env python3
"""Check that Python can call Ebenezer's YAML merge C ABI."""

import argparse
import ctypes
import json
import sys
from pathlib import Path


DEFAULT_LIBRARY = (
    Path(__file__).resolve().parents[1] / "target" / "release" / "libebenezer_core.so"
)


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description=(
            "Load one or more YAML files through libebenezer_core and verify "
            "the merged result is a JSON object readable by Python."
        )
    )
    parser.add_argument(
        "--library",
        type=Path,
        default=DEFAULT_LIBRARY,
        help=f"shared library to load (default: {DEFAULT_LIBRARY})",
    )
    parser.add_argument(
        "yaml_files",
        metavar="YAML_FILE",
        nargs="+",
        type=Path,
        help="YAML files to merge, in order",
    )
    return parser.parse_args()


def check_compatibility(library_path: Path, yaml_files: list[Path]) -> dict:
    if not library_path.is_file():
        raise FileNotFoundError(
            f"shared library not found: {library_path}\n"
            "Build it first with `cargo build --release`."
        )

    for yaml_file in yaml_files:
        if not yaml_file.is_file():
            raise FileNotFoundError(f"YAML file not found: {yaml_file}")

    library = ctypes.CDLL(str(library_path.resolve()))

    merge_yaml = library.ebenezer_config_merge_yaml
    merge_yaml.argtypes = [ctypes.POINTER(ctypes.c_char_p), ctypes.c_size_t]
    merge_yaml.restype = ctypes.c_void_p

    last_error = library.ebenezer_last_error
    last_error.argtypes = []
    last_error.restype = ctypes.c_char_p

    free_string = library.ebenezer_string_free
    free_string.argtypes = [ctypes.c_void_p]
    free_string.restype = None

    encoded_paths = [str(path.expanduser().resolve()).encode("utf-8") for path in yaml_files]
    paths = (ctypes.c_char_p * len(encoded_paths))(*encoded_paths)

    result = merge_yaml(paths, len(encoded_paths))
    if not result:
        error = last_error()
        message = error.decode("utf-8", errors="replace") if error else "unknown library error"
        raise RuntimeError(f"YAML merge failed: {message}")

    try:
        decoded = ctypes.string_at(result).decode("utf-8")
        config = json.loads(decoded)
    finally:
        free_string(result)

    if not isinstance(config, dict):
        raise TypeError(
            f"expected the library to return a JSON object, got {type(config).__name__}"
        )

    return config


def main() -> int:
    args = parse_args()
    try:
        config = check_compatibility(args.library, args.yaml_files)
    except (OSError, AttributeError, RuntimeError, TypeError, UnicodeDecodeError, json.JSONDecodeError) as error:
        print(f"Compatibility check failed: {error}", file=sys.stderr)
        return 1

    print(
        "Python compatibility check passed: "
        f"merged {len(args.yaml_files)} YAML file(s) into a dict "
        f"with {len(config)} top-level key(s)."
    )
    print("Top-level keys: " + ", ".join(sorted(config)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
