#!/usr/bin/env bash
# Points Casks/jink.rb at a published release.
#   scripts/update-cask.sh 0.1.0                    download SHA256SUMS.txt from GitHub
#   scripts/update-cask.sh 0.1.0 path/SHA256SUMS.txt   use a local file
set -euo pipefail

version="${1:?usage: update-cask.sh <version> [SHA256SUMS.txt]}"
version="${version#v}"
cask="$(cd "$(dirname "$0")/.." && pwd)/Casks/jink.rb"

if [[ -n "${2:-}" ]]; then
  sums="$(cat "$2")"
else
  sums="$(curl -fsSL "https://github.com/dbarobin/jink/releases/download/v${version}/SHA256SUMS.txt")"
fi

sum_of() {
  local sum
  sum="$(awk -v f="$1" '$2 == f || $2 == "*" f { print $1 }' <<<"$sums")"
  [[ "$sum" =~ ^[0-9a-f]{64}$ ]] || { echo "no checksum for $1" >&2; exit 1; }
  echo "$sum"
}
arm="$(sum_of "Jink_${version}_aarch64.dmg")"
intel="$(sum_of "Jink_${version}_x64.dmg")"

V="$version" ARM="$arm" INTEL="$intel" perl -pi -e '
  s/^(  version ")[^"]*/$1$ENV{V}/;
  s/(arm:\s+")[0-9a-f]{64}/$1$ENV{ARM}/;
  s/(intel:\s+")[0-9a-f]{64}/$1$ENV{INTEL}/;
' "$cask"
echo "Casks/jink.rb now points at ${version}"
