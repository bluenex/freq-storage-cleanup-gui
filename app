#!/bin/sh
# Build (if needed) and run the release binary.
set -e
cd "$(dirname "$0")"
if [ "$(uname)" != "Darwin" ]; then
    echo "The GUI is macOS-only. Run ./cli instead." >&2
    exit 1
fi
PATH="/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin:$PATH"
cargo build --release --quiet --bin freq-storage-cleanup
exec ./target/release/freq-storage-cleanup "$@"
