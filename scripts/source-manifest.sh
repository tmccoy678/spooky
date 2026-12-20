#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

find . -type f \
  -not -path './.git/*' \
  -not -path './target/*' \
  -not -path './dist/*' \
  -not -name 'MANIFEST.sha256' \
  -print0 \
  | sort -z \
  | xargs -0 shasum -a 256

