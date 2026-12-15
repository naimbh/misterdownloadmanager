#!/usr/bin/env bash
# Merge the original Mister Download Manager (anefzaoui/misterdownloadmanager) into this fork.
#
#   tools/sync/upstream.sh            merge into the current branch (CI runs it on main)
#
# What it merges: the original's newest release, when this fork doesn't have a release of that
# version yet (so the fork's release is exactly that version plus the modern interface); else the
# original's main.
#
# Files that clash on every sync are settled here: CHANGELOG.md and ROADMAP.md take the original's
# copy, README.md keeps this fork's, and i18n/en.tsv is made again from the code
# (tools/i18n/extract.py). Any other clash stops the merge, lists the files and exits 2, leaving
# the branch as it was.
#
# Writes key=value lines to $GITHUB_OUTPUT when set: changed (true/false), release (a tag or empty),
# target (the commit merged).
set -euo pipefail

UPSTREAM_URL="${UPSTREAM_URL:-https://github.com/anefzaoui/misterdownloadmanager.git}"
UPSTREAM_REPO="${UPSTREAM_REPO:-anefzaoui/misterdownloadmanager}"
SETTLED=(CHANGELOG.md ROADMAP.md)
KEPT=(README.md)

out() { echo "$1=$2"; if [ -n "${GITHUB_OUTPUT:-}" ]; then echo "$1=$2" >>"$GITHUB_OUTPUT"; fi; }
summary() { if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then echo "$1" >>"$GITHUB_STEP_SUMMARY"; fi; }

git remote get-url upstream >/dev/null 2>&1 || git remote add upstream "$UPSTREAM_URL"
# The original's tags would clash with this fork's own tags of the same names, so none are fetched.
git fetch --quiet --no-tags upstream main

# The original's newest release, and whether this fork has released that version.
release=""
latest="$(gh release view --repo "$UPSTREAM_REPO" --json tagName --jq .tagName 2>/dev/null || true)"
if [ -n "$latest" ] && [ -z "$(git ls-remote --tags origin "refs/tags/$latest")" ]; then
  git fetch --quiet --no-tags upstream "refs/tags/$latest:refs/upstream-tags/$latest"
  release="$latest"
  target="$(git rev-parse "refs/upstream-tags/$latest^{commit}")"
else
  target="$(git rev-parse upstream/main)"
fi
out target "$target"
out release "$release"

if git merge-base --is-ancestor "$target" HEAD; then
  # Already here (merged by hand, say): a release of it still needs its tag here.
  if [ -n "$release" ]; then
    summary "The original’s $release is already merged; it gets its tag here."
  else
    summary "Nothing new from the original."
  fi
  out changed false
  exit 0
fi

what="the original’s main"
[ -n "$release" ] && what="the original’s $release"
if ! git merge --no-ff --no-edit -m "Merge $what (${target:0:8})" "$target" >/dev/null 2>&1; then
  for f in "${SETTLED[@]}"; do
    if git diff --name-only --diff-filter=U | grep -qx "$f"; then
      git checkout --theirs -- "$f" && git add -- "$f"
    fi
  done
  for f in "${KEPT[@]}"; do
    if git diff --name-only --diff-filter=U | grep -qx "$f"; then
      git checkout --ours -- "$f" && git add -- "$f"
    fi
  done
  if git diff --name-only --diff-filter=U | grep -qx "i18n/en.tsv"; then
    git checkout --ours -- i18n/en.tsv && git add -- i18n/en.tsv # made again below
  fi
  left="$(git diff --name-only --diff-filter=U)"
  if [ -n "$left" ]; then
    git merge --abort
    echo "These files clash with $what and need a hand:" >&2
    echo "$left" | sed 's/^/  /' >&2
    summary "### $what needs a hand"
    summary ""
    summary "These files changed in both, in the same places:"
    summary ""
    summary "$(echo "$left" | sed 's/^/- `/; s/$/`/')"
    summary ""
    summary "Merge it on your computer (\`git fetch upstream && git merge upstream/main\`), fix these files, and push to main."
    exit 2
  fi
  git commit --quiet --no-edit
fi

# The modern interface's texts and the original's new ones, in one catalog.
python3 tools/i18n/extract.py >/dev/null
if ! git diff --quiet -- i18n/en.tsv; then
  git add i18n/en.tsv
  git commit --quiet --amend --no-edit
fi

summary "Merged $what (\`${target:0:8}\`)."
out changed true
