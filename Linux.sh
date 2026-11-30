#!/usr/bin/env bash
set -Eeuo pipefail

PROJECT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
PYTHON_BIN="${PYTHON_BIN:-python3}"

if ! command -v "${PYTHON_BIN}" >/dev/null 2>&1; then
  printf 'Error: %s not found. Install Python 3.10+ and try again.\n' "${PYTHON_BIN}" >&2
  exit 1
fi

exec "${PYTHON_BIN}" "${PROJECT_DIR}/tracker.py" "$@"
