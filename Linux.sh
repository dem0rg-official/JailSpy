#!/usr/bin/env bash
set -Eeuo pipefail

PROJECT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
DEPS_STAMP="${XDG_CONFIG_HOME:-$HOME/.config}/jailspy/.deps-checked"

FORCE_DEPS=0
INFO_ONLY=0
FORWARD_ARGS=()
for arg in "$@"; do
  case "${arg}" in
    --install-deps)
      FORCE_DEPS=1
      ;;
    --version|--help|-h|--diagnose)
      INFO_ONLY=1
      FORWARD_ARGS+=("${arg}")
      ;;
    *)
      FORWARD_ARGS+=("${arg}")
      ;;
  esac
done

check_python() {
  local bin="$1"
  command -v "${bin}" >/dev/null 2>&1 || return 1
  "${bin}" -c 'import sys, curses; raise SystemExit(0 if sys.version_info >= (3, 10) else 1)' >/dev/null 2>&1
}

find_python() {
  local candidates=()
  if [[ -n "${PYTHON_BIN:-}" ]]; then
    candidates+=("${PYTHON_BIN}")
  fi
  candidates+=(python3 python3.14 python3.13 python3.12 python3.11 python3.10)
  for bin in "${candidates[@]}"; do
    if check_python "${bin}"; then
      printf '%s\n' "${bin}"
      return 0
    fi
  done
  return 1
}

install_pkg() {
  local pkg_pacman="$1"
  local pkg_apt="$2"
  local pkg_dnf="$3"
  local pkg_zypper="$4"
  local pkg_apk="$5"

  if command -v pacman >/dev/null 2>&1; then
    sudo pacman -S --needed --noconfirm "${pkg_pacman}"
  elif command -v apt-get >/dev/null 2>&1; then
    sudo apt-get update && sudo apt-get install -y "${pkg_apt}"
  elif command -v dnf >/dev/null 2>&1; then
    sudo dnf install -y "${pkg_dnf}"
  elif command -v zypper >/dev/null 2>&1; then
    sudo zypper install -y "${pkg_zypper}"
  elif command -v apk >/dev/null 2>&1; then
    sudo apk add "${pkg_apk}"
  else
    return 1
  fi
}

ask_yes() {
  local prompt="$1"
  local answer=""
  read -r -p "${prompt} [Y/n] " answer || return 1
  [[ -z "${answer}" || "${answer}" =~ ^[YyДд] ]]
}

PYTHON_EXEC=""
if ! PYTHON_EXEC="$(find_python)"; then
  printf 'Python 3.10+ (with curses) was not found.\n' >&2
  if [[ -t 0 ]] && ask_yes "Install Python 3 automatically?"; then
    install_pkg python python3 python3 python3 python3 || true
    PYTHON_EXEC="$(find_python || true)"
  fi
  if [[ -z "${PYTHON_EXEC}" ]]; then
    printf 'Error: Python 3.10+ not found. Install Python 3.10+ and try again.\n' >&2
    exit 1
  fi
fi

# First-run check for Sober (optional for viewing, required for auto-join on Linux).
if [[ "${INFO_ONLY}" -eq 0 && ( "${FORCE_DEPS}" -eq 1 || ! -f "${DEPS_STAMP}" ) ]]; then
  has_sober=0
  if command -v flatpak >/dev/null 2>&1 && flatpak info org.vinegarhq.Sober >/dev/null 2>&1; then
    has_sober=1
  fi

  if [[ "${has_sober}" -eq 0 && -t 0 ]]; then
    printf 'Sober (org.vinegarhq.Sober) is not installed. It is needed for auto-join on Linux.\n'
    if ask_yes "Install Sober via Flatpak now?"; then
      if ! command -v flatpak >/dev/null 2>&1; then
        printf 'Installing flatpak...\n'
        install_pkg flatpak flatpak flatpak flatpak flatpak || {
          printf 'Warning: could not install flatpak automatically. Continuing without Sober.\n' >&2
        }
      fi
      if command -v flatpak >/dev/null 2>&1; then
        flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo || true
        flatpak install --user -y flathub org.vinegarhq.Sober || {
          printf 'Warning: could not install Sober automatically. Continuing without it.\n' >&2
        }
      fi
    fi
  fi

  mkdir -p "$(dirname -- "${DEPS_STAMP}")"
  : > "${DEPS_STAMP}"
fi

exec "${PYTHON_EXEC}" "${PROJECT_DIR}/tracker.py" ${FORWARD_ARGS[@]+"${FORWARD_ARGS[@]}"}
