#!/bin/sh
# install.sh — Installs the anycontext binary from GitHub releases.
#
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/urmzd/anycontext/main/install.sh | sh
#
# Environment variables:
#   ANYCONTEXT_VERSION     — version to install (e.g. "v1.2.0"); defaults to latest
#   ANYCONTEXT_INSTALL_DIR — installation directory; defaults to $HOME/.local/bin
#   ANYCONTEXT_SHA256      — expected SHA256 checksum of the binary (hex string); skips verification if unset
#
# The pre-rename AGENTSPEC_VERSION, AGENTSPEC_INSTALL_DIR and AGENTSPEC_SHA256
# still work when the new names are unset.

set -eu

REPO="urmzd/anycontext"
ANYCONTEXT_VERSION="${ANYCONTEXT_VERSION:-${AGENTSPEC_VERSION:-}}"
ANYCONTEXT_INSTALL_DIR="${ANYCONTEXT_INSTALL_DIR:-${AGENTSPEC_INSTALL_DIR:-}}"
ANYCONTEXT_SHA256="${ANYCONTEXT_SHA256:-${AGENTSPEC_SHA256:-}}"

# curl with optional auth — uses GH_TOKEN or GITHUB_TOKEN if set.
gh_curl() {
    token="${GH_TOKEN:-${GITHUB_TOKEN:-}}"
    if [ -n "$token" ]; then
        curl -fsSL -H "Authorization: token $token" "$@"
    else
        curl -fsSL "$@"
    fi
}

main() {
    os=$(uname -s)
    arch=$(uname -m)

    case "$os" in
        Linux)
            case "$arch" in
                x86_64)  target="x86_64-unknown-linux-musl" ;;
                aarch64) target="aarch64-unknown-linux-musl" ;;
                *)       err "Unsupported Linux architecture: $arch" ;;
            esac
            ;;
        Darwin)
            case "$arch" in
                x86_64)  target="x86_64-apple-darwin" ;;
                arm64)   target="aarch64-apple-darwin" ;;
                *)       err "Unsupported macOS architecture: $arch" ;;
            esac
            ;;
        MINGW*|MSYS*|CYGWIN*|Windows_NT)
            err "Windows is not supported by this installer. Download a binary from https://github.com/$REPO/releases/latest"
            ;;
        *)
            err "Unsupported operating system: $os"
            ;;
    esac

    if [ -n "${ANYCONTEXT_VERSION:-}" ]; then
        tag="$ANYCONTEXT_VERSION"
    else
        tag=$(gh_curl "https://api.github.com/repos/$REPO/releases/latest" \
            | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p')
        if [ -z "$tag" ]; then
            err "Failed to fetch latest release tag"
        fi
    fi

    artifact="anycontext-${target}"
    url="https://github.com/$REPO/releases/download/${tag}/${artifact}"

    install_dir="${ANYCONTEXT_INSTALL_DIR:-$HOME/.local/bin}"
    mkdir -p "$install_dir"

    echo "Downloading anycontext $tag for $target..."
    if ! gh_curl "$url" -o "$install_dir/anycontext"; then
        # Tags from before the rename only carry agentspec-<target>.
        legacy="https://github.com/$REPO/releases/download/${tag}/agentspec-${target}"
        gh_curl "$legacy" -o "$install_dir/anycontext" || err "Failed to download $url"
    fi

    if [ -n "${ANYCONTEXT_SHA256:-}" ]; then
        if command -v sha256sum >/dev/null 2>&1; then
            actual=$(sha256sum "$install_dir/anycontext" | awk '{print $1}')
        elif command -v shasum >/dev/null 2>&1; then
            actual=$(shasum -a 256 "$install_dir/anycontext" | awk '{print $1}')
        else
            err "sha256sum or shasum required for checksum verification"
        fi
        if [ "$actual" != "$ANYCONTEXT_SHA256" ]; then
            rm -f "$install_dir/anycontext"
            err "SHA256 mismatch: expected $ANYCONTEXT_SHA256, got $actual"
        fi
        echo "SHA256 verified: $actual"
    fi

    chmod +x "$install_dir/anycontext"

    echo "Installed anycontext to $install_dir/anycontext"

    # A pre-rename agentspec binary here would keep its own, separate config.
    # Point the old name at anycontext so scripts that still call it share one.
    if [ -e "$install_dir/agentspec" ] || [ -L "$install_dir/agentspec" ]; then
        ln -sf anycontext "$install_dir/agentspec"
        echo "Linked $install_dir/agentspec to anycontext"
    fi

    case ":$PATH:" in
        *":$install_dir:"*) ;;
        *) add_to_path "$install_dir" ;;
    esac
}

add_to_path() {
    install_dir="$1"

    case "$(basename "$SHELL")" in
        zsh)  profile="$HOME/.zshrc" ;;
        bash)
            if [ -f "$HOME/.bashrc" ]; then
                profile="$HOME/.bashrc"
            else
                profile="$HOME/.profile"
            fi
            ;;
        fish) profile="$HOME/.config/fish/config.fish" ;;
        *)    profile="$HOME/.profile" ;;
    esac

    if [ "$(basename "$SHELL")" = "fish" ]; then
        if ! grep -q "$install_dir" "$profile" 2>/dev/null; then
            mkdir -p "$(dirname "$profile")"
            echo "" >> "$profile"
            echo "# Added by anycontext installer" >> "$profile"
            echo "set -Ux fish_user_paths $install_dir \$fish_user_paths" >> "$profile"
            echo "Added $install_dir to $profile"
            echo "Restart your shell or run: source $profile"
        fi
    elif [ -n "$profile" ] && ! grep -q "$install_dir" "$profile" 2>/dev/null; then
        echo "" >> "$profile"
        echo "# Added by anycontext installer" >> "$profile"
        echo "export PATH=\"$install_dir:\$PATH\"" >> "$profile"
        echo "Added $install_dir to $profile"
        echo "Restart your shell or run: source $profile"
    fi
}

err() {
    echo "Error: $1" >&2
    exit 1
}

main
