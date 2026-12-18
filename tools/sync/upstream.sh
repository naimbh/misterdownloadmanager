#!/usr/bin/env bash
# Merge the original Mister Download Manager (anefzaoui/misterdownloadmanager) into this fork.
#
#   tools/sync/upstream.sh            merge into the current branch (CI runs it on main)
#
# What it merges: the original's newest release, when it isn't merged here yet; else the
# original's main. A release merged here is released by this fork too, as the original's version,
# or one patch above this fork's own when the fork has released that version or a later one
# itself (its own fixes between the original's releases: 0.6.1 here, then the original's 0.6.1
# comes out as 0.6.2). The version line of Cargo.toml and Cargo.lock is settled that way too, and
# on a merge of the original's main it keeps this fork's.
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

ver() { python3 tools/release/version.py; }
# Whether version $1 is later than $2 (both X.Y.Z).
later() { [ "$1" != "$2" ] && [ "$(printf '%s\n%s\n' "$1" "$2" | sort -V | tail -1)" = "$1" ]; }
ours_ver="$(ver)"
# Sets the version in Cargo.toml's [workspace.package] and the workspace's own crates in
# Cargo.lock (those without a source), with no Cargo: the runner has no crates index.
set_ver() {
  python3 - "$1" <<'PY'
import re, sys
new = sys.argv[1]
t = open("Cargo.toml").read()
t = re.sub(r'(?ms)(^\[workspace\.package\]\s*$.*?^version\s*=\s*")[^"]*(")', rf"\g<1>{new}\2", t, count=1)
open("Cargo.toml", "w").write(t)
blocks = open("Cargo.lock").read().split("\n\n")
for k, b in enumerate(blocks):
    if b.startswith("[[package]]") and "\nsource = " not in b:
        blocks[k] = re.sub(r'(?m)^version = "[^"]*"', f'version = "{new}"', b, count=1)
open("Cargo.lock", "w").write("\n\n".join(blocks))
PY
}

# The original's newest release, and whether it is merged here.
release=""
upstream_ver=""
latest="$(gh release view --repo "$UPSTREAM_REPO" --json tagName --jq .tagName 2>/dev/null || true)"
target="$(git rev-parse upstream/main)"
if [ -n "$latest" ]; then
  git fetch --quiet --no-tags upstream "refs/tags/$latest:refs/upstream-tags/$latest"
  tagged="$(git rev-parse "refs/upstream-tags/$latest^{commit}")"
  if ! git merge-base --is-ancestor "$tagged" HEAD; then
    target="$tagged"
    upstream_ver="${latest#v}"
    if later "$upstream_ver" "$ours_ver"; then
      release="v$upstream_ver"
    else
      release="v$(python3 -c 'import sys; a, b, c = sys.argv[1].split("."); print(f"{a}.{b}.{int(c) + 1}")' "$ours_ver")"
    fi
  elif [ "$ours_ver" = "${latest#v}" ] && [ -z "$(git ls-remote --tags origin "refs/tags/$latest")" ]; then
    # Merged by hand, at its version, and not released here yet: it gets its tag here.
    summary "The original’s $latest is already merged; it gets its tag here."
    out target "$tagged"
    out release "$latest"
    out changed false
    exit 0
  fi
fi
out target "$target"
out release "$release"

if git merge-base --is-ancestor "$target" HEAD; then
  summary "Nothing new from the original."
  out changed false
  exit 0
fi

what="the original’s main"
[ -n "$release" ] && what="the original’s $latest"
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
  # Cargo.toml and Cargo.lock: when this fork changed only their version lines, the original's
  # copy (the version is set below); any other change of the fork's there stops the merge.
  base="$(git merge-base HEAD "$target")"
  for f in Cargo.toml Cargo.lock; do
    if git diff --name-only --diff-filter=U | grep -qx "$f" &&
      ! git diff "$base" HEAD -- "$f" | grep '^[-+]' | grep -v '^[-+][-+]' | grep -qv '^[-+]version = '; then
      git checkout --theirs -- "$f" && git add -- "$f"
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

# The version: the release's (see the top), or this fork's on a merge of the original's main.
want="$ours_ver"
[ -n "$release" ] && want="${release#v}"
if [ "$(ver)" != "$want" ]; then
  set_ver "$want"
fi
# The modern interface's texts and the original's new ones, in one catalog.
python3 tools/i18n/extract.py >/dev/null
if ! git diff --quiet -- i18n/en.tsv Cargo.toml Cargo.lock; then
  git add i18n/en.tsv Cargo.toml Cargo.lock
  git commit --quiet --amend --no-edit
fi

summary "Merged $what (\`${target:0:8}\`)."
out changed true
