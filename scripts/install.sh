#!/usr/bin/env sh
set -eu

REPO="Sinfinal/kadro"
VERSION="${KADRO_VERSION:-latest}"
INSTALL_DIR="${KADRO_INSTALL_DIR:-$HOME/.local/bin}"

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Linux)
    case "$ARCH" in
      x86_64|amd64) ARCHIVE="kadro-linux-x86_64.tar.gz" ;;
      *) echo "Unsupported Linux architecture: $ARCH (build from source: cargo install --git https://github.com/$REPO kadro-cli)" >&2; exit 1 ;;
    esac
    ;;
  Darwin)
    case "$ARCH" in
      arm64|aarch64) ARCHIVE="kadro-macos-arm64.tar.gz" ;;
      x86_64|amd64)  ARCHIVE="kadro-macos-x86_64.tar.gz" ;;
      *) echo "Unsupported macOS architecture: $ARCH" >&2; exit 1 ;;
    esac
    ;;
  *)
    echo "Unsupported OS: $OS (on Windows, use scripts/install.ps1)" >&2
    exit 1
    ;;
esac

if [ "$VERSION" = "latest" ]; then
  BASE_URL="https://github.com/$REPO/releases/latest/download"
else
  BASE_URL="https://github.com/$REPO/releases/download/$VERSION"
fi

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

echo "Downloading Kadro ($ARCHIVE) from $BASE_URL..."
curl -fsSL "$BASE_URL/$ARCHIVE" -o "$TMP_DIR/$ARCHIVE"

if curl -fsSL "$BASE_URL/SHA256SUMS.txt" -o "$TMP_DIR/SHA256SUMS.txt" 2>/dev/null; then
  EXPECTED="$(grep " $ARCHIVE\$" "$TMP_DIR/SHA256SUMS.txt" | awk '{print $1}' || true)"
  if [ -n "$EXPECTED" ]; then
    if command -v sha256sum >/dev/null 2>&1; then
      ACTUAL="$(sha256sum "$TMP_DIR/$ARCHIVE" | awk '{print $1}')"
    elif command -v shasum >/dev/null 2>&1; then
      ACTUAL="$(shasum -a 256 "$TMP_DIR/$ARCHIVE" | awk '{print $1}')"
    else
      ACTUAL=""
    fi
    if [ -n "$ACTUAL" ] && [ "$ACTUAL" != "$EXPECTED" ]; then
      echo "SHA256 checksum mismatch! Expected $EXPECTED, got $ACTUAL" >&2
      exit 1
    fi
    [ -n "$ACTUAL" ] && echo "Verified SHA256 checksum."
  fi
fi

mkdir -p "$INSTALL_DIR"
tar -xzf "$TMP_DIR/$ARCHIVE" -C "$TMP_DIR"
mv "$TMP_DIR/kadro" "$INSTALL_DIR/kadro"
chmod +x "$INSTALL_DIR/kadro"

echo "Installed Kadro to $INSTALL_DIR/kadro"
"$INSTALL_DIR/kadro" --version
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *) echo "Add to PATH: export PATH=\"$INSTALL_DIR:\$PATH\"" ;;
esac
