#!/usr/bin/env bash
set -Eeuo pipefail

REPO="HouJia/cc-switch-cli"
BIN_NAME="cc-switch"
INSTALL_DIR="${CC_SWITCH_INSTALL_DIR:-$HOME/.local/bin}"
TARGET="${INSTALL_DIR}/${BIN_NAME}"
RELEASES_URL="https://github.com/${REPO}/releases"
FORCE_OVERWRITE="${CC_SWITCH_FORCE:-0}"
LINUX_LIBC="${CC_SWITCH_LINUX_LIBC:-auto}"
VERSION="${1:-${CC_SWITCH_VERSION:-latest}}"
[[ "${VERSION}" == "latest" || "${VERSION}" =~ ^jace-[0-9a-f]{40}$ ]] || { printf "Use latest or jace-<40-character commit SHA>.\n" >&2; exit 1; }

TMP_DIR=""
STAGED_FILES=()
ASSET_NAME=""

# ── helpers ──────────────────────────────────────────────────────────

info()  { printf '  \033[1;32minfo\033[0m: %s\n' "$*"; }
warn()  { printf '  \033[1;33mwarn\033[0m: %s\n' "$*" >&2; }
err()   { printf '  \033[1;31merror\033[0m: %s\n' "$*" >&2; }

cleanup() {
  local file
  for file in "${STAGED_FILES[@]+${STAGED_FILES[@]}}"; do [[ -n "$file" ]] && rm -f -- "$file"; done
  if [[ -n "${TMP_DIR}" && -d "${TMP_DIR}" ]]; then
    rm -rf "${TMP_DIR}"
  fi
}

on_error() {
  err "Installation failed (line ${1:-?})"
  err "If the problem persists, download manually: ${RELEASES_URL}"
}

need_cmd() {
  if ! command -v "$1" >/dev/null 2>&1; then
    err "Required command not found: $1"
    exit 1
  fi
}

installed_version() {
  local candidate="${1:-}"

  if [[ -z "${candidate}" || ! -x "${candidate}" ]]; then
    return 0
  fi

  "${candidate}" --version 2>/dev/null | head -n 1 || true
}

confirm_overwrite_if_needed() {
  local target_version reply

  if [[ -d "${TARGET}" ]]; then
    err "Installation target is a directory: ${TARGET}"; exit 1
  fi
  if [[ ! -e "${TARGET}" && ! -L "${TARGET}" ]]; then
    return 0
  fi

  target_version="$(installed_version "${TARGET}")"

  if [[ "${FORCE_OVERWRITE}" == "1" ]]; then
    warn "Existing installation detected at ${TARGET}${target_version:+ (${target_version})}; continuing because CC_SWITCH_FORCE=1"
    return 0
  fi

  if ! exec 3<> /dev/tty 2>/dev/null; then
    err "Existing installation detected at ${TARGET}${target_version:+ (${target_version})}."
    err "Nothing was overwritten. Re-run interactively to confirm the update, or set CC_SWITCH_FORCE=1 to allow overwrite."
    exit 1
  fi

  printf '  Existing installation detected at %s' "${TARGET}" >&3
  if [[ -n "${target_version}" ]]; then
    printf ' (%s)' "${target_version}" >&3
  fi
  printf '.\n\n  [U]pdate or [C]ancel? [U/c] ' >&3
  IFS= read -r reply <&3
  exec 3>&-

  case "${reply:-u}" in
    u|U|update|UPDATE|"")
      return 0
      ;;
    c|C|cancel|CANCEL)
      info "Installation canceled."
      exit 0
      ;;
    *)
      err "Unrecognized choice: ${reply}"
      err "Nothing was overwritten. Re-run and choose Update, or set CC_SWITCH_FORCE=1 to allow overwrite."
      exit 1
      ;;
  esac
}

linux_libc_mode() {
  case "${LINUX_LIBC}" in
    auto|AUTO|"")
      printf 'auto'
      ;;
    musl|MUSL)
      printf 'musl'
      ;;
    glibc|GLIBC|gnu|GNU)
      printf 'glibc'
      ;;
    *)
      err "Unsupported CC_SWITCH_LINUX_LIBC value: ${LINUX_LIBC}"
      err "Use one of: auto, musl, glibc"
      exit 1
      ;;
  esac
}

set_linux_asset() {
  local arch="$1"
  local mode
  mode="$(linux_libc_mode)"

  case "${arch}" in
    x86_64|amd64)
      case "${mode}" in
        auto|musl)
          ASSET_NAME="cc-switch-cli-linux-x64-musl.tar.gz"
          ;;
        glibc)
          ASSET_NAME="cc-switch-cli-linux-x64.tar.gz"
          ;;
      esac
      ;;
    aarch64|arm64)
      case "${mode}" in
        auto|musl)
          ASSET_NAME="cc-switch-cli-linux-arm64-musl.tar.gz"
          ;;
        glibc)
          ASSET_NAME="cc-switch-cli-linux-arm64.tar.gz"
          ;;
      esac
      ;;
    *)
      err "Unsupported Linux architecture: ${arch}"
      err "See available assets: ${RELEASES_URL}"
      exit 1
      ;;
  esac

  case "${mode}" in
    auto)
      info "Linux auto mode uses the static musl build and does not fall back to glibc."
      ;;
    musl)
      info "Using Linux musl build because CC_SWITCH_LINUX_LIBC=${LINUX_LIBC}."
      ;;
    glibc)
      info "Using Linux glibc build because CC_SWITCH_LINUX_LIBC=${LINUX_LIBC}."
      ;;
  esac
}

# ── platform detection ───────────────────────────────────────────────

detect_asset() {
  local os arch
  os="$(uname -s 2>/dev/null || true)"
  arch="$(uname -m 2>/dev/null || true)"
  ASSET_NAME=""

  case "${os}" in
    Darwin)
      case "${arch}" in
        arm64|aarch64) ASSET_NAME="cc-switch-cli-darwin-arm64.tar.gz" ;;
        x86_64|amd64) err "Jace releases require Apple Silicon. On an M-series Mac, run this installer in a native arm64 shell."; exit 1 ;;
        *) err "Unsupported macOS architecture: ${arch}"; exit 1 ;;
      esac
      ;;
    Linux)
      set_linux_asset "${arch}"
      ;;
    MINGW*|MSYS*|CYGWIN*|Windows_NT)
      err "This script does not support Windows."
      err "Jace publishes Apple Silicon and Linux binaries. For older releases see ${RELEASES_URL}"
      exit 1
      ;;
    *)
      err "Unsupported OS: ${os}"
      err "See available assets: ${RELEASES_URL}"
      exit 1
      ;;
  esac

}

# ── download & extract ───────────────────────────────────────────────

download_asset() {
  local url="$1"
  local dest="$2"

  if command -v curl >/dev/null 2>&1; then
    curl --fail --location --silent --show-error --output "${dest}" "${url}"
  elif command -v wget >/dev/null 2>&1; then
    wget --quiet --output-document="${dest}" "${url}"
  else
    err "Neither curl nor wget found. Please install one and retry."
    exit 1
  fi
}

resolve_version() {
  if [[ "${VERSION}" == "latest" ]]; then
    local redirect
    redirect="$(curl --fail --location --silent --show-error --output /dev/null --write-out '%{url_effective}' "${RELEASES_URL}/latest")"
    [[ "${redirect}" == "${RELEASES_URL}/tag/"* ]] || { err "Could not resolve a Jace release tag."; exit 1; }
    VERSION="${redirect##*/}"
  fi
  [[ "${VERSION}" =~ ^jace-[0-9a-f]{40}$ ]] || { err "Unexpected release tag: ${VERSION}"; exit 1; }
}

verify_asset() {
  local name="$1" expected actual
  expected="$(awk -v name="$name" '$2 == name || $2 == "*" name { print $1 }' "${TMP_DIR}/checksums.txt")"
  [[ "$expected" =~ ^[0-9a-f]{64}$ ]] || { err "Missing or invalid checksum for ${name}"; exit 1; }
  if command -v sha256sum >/dev/null 2>&1; then
    actual="$(sha256sum "${TMP_DIR}/${name}" | awk '{print $1}')"
  else
    need_cmd shasum
    actual="$(shasum -a 256 "${TMP_DIR}/${name}" | awk '{print $1}')"
  fi
  [[ "$expected" == "$actual" ]] || { err "SHA256 mismatch for ${name}. No binary was installed or replaced."; exit 1; }
}

download() {
  local base="${RELEASES_URL}/download/${VERSION}"
  info "Downloading ${ASSET_NAME} from ${VERSION}"
  download_asset "${base}/checksums.txt" "${TMP_DIR}/checksums.txt" || { err "Unable to download Jace checksums. No binary was installed or replaced."; exit 1; }
  download_asset "${base}/${ASSET_NAME}" "${TMP_DIR}/${ASSET_NAME}" || { err "Unable to download selected Jace release asset. No binary was installed or replaced."; exit 1; }
  verify_asset "$ASSET_NAME"
}

extract() {
  info "Extracting archive"
  LC_ALL=C tar -xzf "${TMP_DIR}/${ASSET_NAME}" -C "${TMP_DIR}"

  if [[ ! -f "${TMP_DIR}/${BIN_NAME}" ]]; then
    err "Binary '${BIN_NAME}' not found in archive."
    exit 1
  fi
}

# ── install ──────────────────────────────────────────────────────────

install_binary() {
  local staged_target
  mkdir -p "${INSTALL_DIR}"
  staged_target="$(mktemp "${INSTALL_DIR}/.cc-switch.XXXXXX")"
  STAGED_FILES+=("$staged_target")
  cp "${TMP_DIR}/${BIN_NAME}" "$staged_target"
  chmod 755 "$staged_target"
  if [[ -e "$TARGET" ]]; then
    cp -p "$TARGET" "${TARGET}.previous"
  fi
  mv -f "$staged_target" "$TARGET"
}

# Keep launchers next to their targets so native updates need no alias refresh.
install_short_command() {
  local short="$1" binary="$2" app="${3:-}" dest="$INSTALL_DIR/$1" staged
  if [[ -e "$dest" || -L "$dest" ]] || command -v "$short" >/dev/null 2>&1; then
    warn "Keeping existing command $short. Use $binary${app:+ -a $app} if needed."
    return 0
  fi
  staged="$(mktemp "$INSTALL_DIR/.cc-switch-short.XXXXXX")"
  STAGED_FILES+=("$staged")
  printf '#!/bin/sh\nexec "$(dirname "$0")/%s"%s "$@"\n' "$binary" "${app:+ -a $app}" > "$staged"
  chmod 755 "$staged"
  if ! ln "$staged" "$dest"; then
    warn "Could not create $dest. Use $binary${app:+ -a $app}."
  fi
}

check_path_shadow() {
  local resolved
  resolved="$(command -v "${BIN_NAME}" 2>/dev/null || true)"

  if [[ -n "${resolved}" && "${resolved}" != "${TARGET}" ]]; then
    warn "${BIN_NAME} currently resolves to ${resolved}, so ${TARGET} may be shadowed."
  fi
}

check_path() {
  case ":${PATH}:" in
    *":${INSTALL_DIR}:"*) return 0 ;;
  esac

  local shell_name profile cmd quoted
  shell_name="$(basename "${SHELL:-bash}")"
  printf -v quoted '%q' "${INSTALL_DIR}"
  cmd="export PATH=${quoted}:\$PATH"
  case "$shell_name" in
    zsh) profile="$HOME/.zshrc" ;;
    bash) if [[ "$(uname -s)" == Darwin ]]; then profile="$HOME/.bash_profile"; else profile="$HOME/.bashrc"; fi ;;
    *) warn "${INSTALL_DIR} is not in PATH. Add it to your shell configuration."; return 0 ;;
  esac

  if [[ -L "$profile" || ( -e "$profile" && ! -f "$profile" ) ]]; then
    warn "Shell profile is managed separately: $profile. Run: $cmd"
    return 0
  fi
  if [[ -f "$profile" ]] && grep -Fxq "$cmd" "$profile"; then
    info "PATH is already configured in $profile. Open a new terminal."
    return 0
  fi
  if [[ -f "$profile" ]]; then
    local backup
    if ! backup="$(mktemp "$profile.jace-backup.XXXXXX")" || ! cp -p "$profile" "$backup"; then
      warn "Unable to back up $profile. Run: $cmd"; return 0
    fi
  fi
  if printf '\n# CC Switch CLI Jace\n%s\n' "$cmd" >> "$profile"; then
    info "Added ${INSTALL_DIR} to $profile. Open a new terminal to use cc-switch."
  else
    warn "Unable to update $profile. Run: $cmd"
  fi
}

detect_current_shell_name() {
  local shell_name
  shell_name="$(basename "${SHELL:-}")"

  if [[ -n "${shell_name}" ]]; then
    printf '%s' "${shell_name}"
  fi
}

print_completions_hint() {
  local shell_name="$1"

  case "${shell_name}" in
    bash|zsh)
      printf '  Optional: run \033[1m%s completions install --activate\033[0m to install and activate shell completions.\n' "${BIN_NAME}"
      printf '  Conservative path: \033[1m%s completions install\033[0m\n' "${BIN_NAME}"
      ;;
    "")
      printf '  Optional: run \033[1m%s completions install --activate\033[0m for managed bash/zsh completions, or use \033[1m%s completions <shell>\033[0m for raw generation.\n' "${BIN_NAME}" "${BIN_NAME}"
      ;;
    *)
      printf '  Managed completion install currently supports bash and zsh.\n'
      printf '  For %s, use the raw generator path: \033[1m%s completions %s\033[0m\n' "${shell_name}" "${BIN_NAME}" "${shell_name}"
      ;;
  esac
}

# ── main ─────────────────────────────────────────────────────────────

main() {
  trap cleanup EXIT
  trap 'on_error "${LINENO}"' ERR

  need_cmd uname
  need_cmd tar
  need_cmd mktemp
  need_cmd curl

  detect_asset
  confirm_overwrite_if_needed
  TARGET="${INSTALL_DIR}/cc-switch-migrate" confirm_overwrite_if_needed

  TMP_DIR="$(mktemp -d "${TMPDIR:-/tmp}/cc-switch-install.XXXXXX")"

  resolve_version
  download
  extract
  chmod 755 "${TMP_DIR}/${BIN_NAME}"
  if ! "${TMP_DIR}/${BIN_NAME}" --version | grep -Fq "(Jace fork)"; then
    err "Downloaded binary is missing the Jace version marker. No binary was installed or replaced."; exit 1
  fi
  chmod 755 "${TMP_DIR}/cc-switch-migrate"
  "${TMP_DIR}/cc-switch-migrate" --version | grep -Fq cc-switch-migrate
  BIN_NAME=cc-switch-migrate TARGET="${INSTALL_DIR}/cc-switch-migrate" install_binary
  install_binary
  info "Installed cc-switch-migrate. Run cc-switch-migrate --help for two-way transfers."

  info "Installed ${BIN_NAME} from ${VERSION} to ${TARGET}"
  info "Jace defaults to ~/.cc-switch-cli. To copy App data, run cc-switch config import-app before first launch."
  info "Run cc-switch update to upgrade Jace."
  install_short_command ccs cc-switch
  install_short_command ccsm cc-switch-migrate
  install_short_command ccscc cc-switch claude
  install_short_command ccscx cc-switch codex
  install_short_command ccsag cc-switch agy
  check_path_shadow
  check_path
  local shell_name
  shell_name="$(detect_current_shell_name)"
  if [[ -n "${shell_name}" ]]; then
    info "Detected shell: ${shell_name}"
  fi
  print_completions_hint "${shell_name}"
  printf '  Run \033[1m%s --version\033[0m to verify.\n\n' "${BIN_NAME}"
}

main "$@"
