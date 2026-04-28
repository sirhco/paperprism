#!/usr/bin/env bash
# Refresh the windows sha256 placeholder in chocolateyinstall.ps1 for a given release.
#
# Usage: scripts/update-chocolatey-sha.sh v0.1.0
set -euo pipefail

if [[ $# -ne 1 ]]; then
    echo "Usage: $0 <tag, e.g. v0.1.0>" >&2
    exit 1
fi

TAG="$1"
VERSION="${TAG#v}"
REPO="chrisolson/paperprism"
PS1="installers/chocolatey/tools/chocolateyinstall.ps1"
NUSPEC="installers/chocolatey/paperprism.nuspec"

archive="paperprism-x86_64-pc-windows-msvc.zip"
url="https://github.com/${REPO}/releases/download/${TAG}/${archive}"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

echo "fetching $url"
curl --fail --location --silent -o "$tmp/$archive" "$url"
sha=$(shasum -a 256 "$tmp/$archive" | awk '{print $1}')
echo "  windows sha256=${sha}"

sed -i.bak "s/REPLACE_WITH_X86_64_WINDOWS_SHA/${sha}/g" "$PS1"
sed -i.bak "s/\\\$packageVersion = '.*'/\$packageVersion = '${VERSION}'/" "$PS1"
sed -i.bak "s|<version>.*</version>|<version>${VERSION}</version>|" "$NUSPEC"

rm -f "${PS1}.bak" "${NUSPEC}.bak"
echo "done. review: git diff $PS1 $NUSPEC"
