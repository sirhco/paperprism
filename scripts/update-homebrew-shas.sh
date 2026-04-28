#!/usr/bin/env bash
# Refresh sha256 placeholders in installers/homebrew/paperprism.rb for a given release.
#
# Usage: scripts/update-homebrew-shas.sh v0.1.0
set -euo pipefail

if [[ $# -ne 1 ]]; then
    echo "Usage: $0 <tag, e.g. v0.1.0>" >&2
    exit 1
fi

TAG="$1"
VERSION="${TAG#v}"
REPO="chrisolson/paperprism"
FORMULA="installers/homebrew/paperprism.rb"

if [[ ! -f "$FORMULA" ]]; then
    echo "formula not found at $FORMULA" >&2
    exit 1
fi

declare -A TARGETS=(
    [aarch64-apple-darwin]=AARCH64_DARWIN
    [x86_64-apple-darwin]=X86_64_DARWIN
    [aarch64-unknown-linux-musl]=AARCH64_LINUX
    [x86_64-unknown-linux-musl]=X86_64_LINUX
)

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

for target in "${!TARGETS[@]}"; do
    placeholder="REPLACE_WITH_${TARGETS[$target]}_SHA"
    archive="paperprism-${target}.tar.gz"
    url="https://github.com/${REPO}/releases/download/${TAG}/${archive}"
    echo "fetching $url"
    curl --fail --location --silent -o "$tmp/$archive" "$url"
    sha=$(shasum -a 256 "$tmp/$archive" | awk '{print $1}')
    echo "  ${target} sha256=${sha}"
    sed -i.bak "s/${placeholder}/${sha}/g" "$FORMULA"
done

sed -i.bak "s/version \".*\"/version \"${VERSION}\"/" "$FORMULA"
rm -f "${FORMULA}.bak"

echo "done. review: git diff $FORMULA"
