#!/bin/sh
set -eu
cd "$(dirname "$0")"
[ "$(uname)" = Darwin ] || { echo "macOS required" >&2; exit 1; }
./bundle.sh --release
swift packaging/macos/background.swift
uv run --no-project --python '>=3.11' --with dmgbuild==2.0.0 python packaging/macos/dmg.py
