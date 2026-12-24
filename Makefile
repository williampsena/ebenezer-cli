.PHONY: build run test test-python-compatibility install clean

QTILE_CONFIG_DIR ?= ../dotfiles/qtile

build:
	cargo build --release

run:
	cargo run -- version

test:
	cargo test

test-python-compatibility: build
	python3 scripts/test_python_compatibility.py \
		"$(QTILE_CONFIG_DIR)/colors.default.yml" \
		"$(QTILE_CONFIG_DIR)/config.default.yml"

install: build
	install -Dm755 target/release/ebenezer "$(HOME)/.local/bin/ebenezer"

clean:
	cargo clean
