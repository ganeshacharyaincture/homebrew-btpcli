#!/usr/bin/env bash
set -euo pipefail

# Build macOS release binaries and print SHA256 hashes for the Homebrew formula.
#
# Usage:
#   ./scripts/release.sh 0.1.0
#
# What it does:
#   1. Builds release binaries for arm64 and x86_64 (macOS universal)
#   2. Creates .tar.gz archives
#   3. Creates a source tarball for the --build-from-source path
#   4. Prints all SHA256 hashes for the formula

VERSION="${1:?Usage: $0 <version> (e.g. 0.1.0)}"
PROJECT_ROOT="$(cd "$(dirname "$0")/.." && pwd)"

echo "=== Building btpcli v${VERSION} for macOS ==="

# Build for each architecture
for arch in aarch64-apple-darwin x86_64-apple-darwin; do
    echo "--- Building for ${arch} ---"
    cargo build --release --target "${arch}"

    tar_name="btpcli-${VERSION}-${arch}.tar.gz"
    tar czf "${tar_name}" -C "target/${arch}/release" btpcli
    echo "  Created ${tar_name}"
done

# Source tarball (for brew install --build-from-source)
echo "--- Creating source tarball ---"
git_tag="v${VERSION}"
if ! git rev-parse "${git_tag}" >/dev/null 2>&1; then
    echo "  No git tag ${git_tag} found — skipping source tarball."
else
    src_tar="btpcli-${VERSION}.tar.gz"
    git archive --format=tar.gz --prefix="btpcli-${VERSION}/" -o "${src_tar}" "${git_tag}"
    echo "  Created ${src_tar}"
fi

echo ""
echo "=== SHA256 hashes for Homebrew formula ==="
echo ""

for f in btpcli-${VERSION}-*.tar.gz; do
    sha=$(shasum -a 256 "$f" | awk '{print $1}')
    echo "${sha}  ${f}"
done

echo ""
echo "Copy the arm64 hash into Formula/btpcli.rb bottle block."
echo "Upload the .tar.gz files to your GitHub release."
