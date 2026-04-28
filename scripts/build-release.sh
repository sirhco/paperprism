#!/usr/bin/env bash
# Local cross-build verification. Builds release binaries for the host triple
# (or a target passed as $1) and stages them in dist/.
#
# Usage:
#   scripts/build-release.sh                          # native target
#   scripts/build-release.sh aarch64-apple-darwin     # explicit
set -euo pipefail

TARGET="${1:-$(rustc -vV | awk '/host:/ {print $2}')}"
ARCHIVE_NAME="paperprism-${TARGET}"

ext=""
case "$TARGET" in
    *windows*) ext=".exe" ;;
esac

echo "==> building paperprism, paperprism-mcp, paperprism-studio for ${TARGET}"
if [[ "$TARGET" == *"linux-musl"* ]] && ! rustup target list --installed | grep -q "$TARGET"; then
    echo "    target $TARGET not installed; consider: rustup target add $TARGET"
fi

if [[ "$TARGET" == *"linux-musl"* ]] && command -v cargo-zigbuild >/dev/null; then
    cargo zigbuild --release --target "$TARGET" \
        -p paperprism-cli -p paperprism-mcp -p paperprism-studio
else
    cargo build --release --target "$TARGET" \
        -p paperprism-cli -p paperprism-mcp -p paperprism-studio
fi

mkdir -p "dist/${ARCHIVE_NAME}"
for bin in paperprism paperprism-mcp paperprism-studio; do
    cp "target/${TARGET}/release/${bin}${ext}" "dist/${ARCHIVE_NAME}/"
done
cp README.md LICENSE "dist/${ARCHIVE_NAME}/"

# Ad-hoc codesign on macOS so Gatekeeper doesn't complain on first launch.
if [[ "$TARGET" == *"apple-darwin" ]]; then
    for bin in paperprism paperprism-mcp paperprism-studio; do
        codesign --sign - --force --options runtime "dist/${ARCHIVE_NAME}/${bin}"
    done
fi

case "$TARGET" in
    *windows*)
        (cd dist && zip -qr "${ARCHIVE_NAME}.zip" "${ARCHIVE_NAME}")
        out="dist/${ARCHIVE_NAME}.zip"
        ;;
    *)
        (cd dist && tar -czf "${ARCHIVE_NAME}.tar.gz" "${ARCHIVE_NAME}")
        out="dist/${ARCHIVE_NAME}.tar.gz"
        ;;
esac

shasum -a 256 "$out" | tee "$out.sha256"
echo "==> done: $out"
