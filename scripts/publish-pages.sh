#!/usr/bin/env bash
# Publish an already built static distribution without uploading any sources
# or changing the checked-out branch. A normal fast-forward retains history.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
if [[ ! -s dist/index.html || ! -s dist/sw.js ]]; then
  echo 'Zuerst npm run build ausführen.' >&2
  exit 1
fi
repo=$(git remote get-url origin)
printf 'Ziel %s, Branch gh-pages\n' "$repo"
if [[ "${1:-}" != "--publish" ]]; then
  echo 'Veröffentlichen mit scripts/publish-pages.sh --publish'
  exit 1
fi
parent=()
if git ls-remote --exit-code --heads origin gh-pages >/dev/null; then
  git fetch --no-tags origin gh-pages
  parent=(-p "$(git rev-parse FETCH_HEAD)")
fi
dir=$(mktemp -d)
trap 'rm -f "$dir/index" "$dir/index.lock"; rmdir "$dir"' EXIT
export GIT_INDEX_FILE="$dir/index"
git --work-tree="$PWD/dist" read-tree --empty
git --work-tree="$PWD/dist" add --force --all -- .
empty=$(git hash-object -w --stdin </dev/null)
git update-index --add --cacheinfo "100644,$empty,.nojekyll"
tree=$(git write-tree)
git ls-tree "$tree" --name-only
build=$(git commit-tree "$tree" "${parent[@]}" -m "Publish Auenwacht from $(git rev-parse --short HEAD)")
git push origin "$build:refs/heads/gh-pages"
