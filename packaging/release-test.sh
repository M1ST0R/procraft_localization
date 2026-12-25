#!/usr/bin/env bash
# Checks composite version naming, beta/stable channels and release notes.
# Run it from anywhere in a checkout: bash packaging/release-test.sh
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
v="$(sed -n 's/^procraft\.version=//p' "$HERE/../android/gradle.properties" | tr -d '\r' | head -n 1)"
out="$(mktemp)"
repo="$(mktemp -d)"
notes_tmp="$(mktemp -d)"
trap 'rm -rf "$out" "$repo" "$notes_tmp"' EXIT
failed=0
run_number=123
version_code=1000123

names() {
  : >"$out"
  GITHUB_REF_TYPE="$1" GITHUB_REF_NAME="$2" GITHUB_RUN_NUMBER="$run_number" "$BASH" "$HERE/release-name.sh" "$out" "${3:-}" >/dev/null
}
expect() {
  local what="$1"
  shift
  diff -u <(printf '%s\n' "$@") "$out" || {
    echo "FAIL $what: actual output is shown above"
    printf 'Expected lines (escaped):\n'
    printf '  %q\n' "$@"
    printf 'Actual lines (escaped):\n'
    while IFS= read -r line || [[ -n "$line" ]]; do printf '  %q\n' "$line"; done <"$out"
    failed=1
  }
}
good() {
  local what="$1" type="$2" name="$3" version="$4"
  shift 4
  if names "$type" "$name" "$version"; then expect "$what" "$@"; else echo "FAIL $what: refused"; failed=1; fi
}
bad() {
  local tag="$1"
  if names tag "$tag" ""; then
    echo "FAIL tag '$tag': accepted ($(tr '\n' ' ' <"$out"))"
    failed=1
  elif [ -s "$out" ]; then
    echo "FAIL tag '$tag': refused but wrote names"
    failed=1
  fi
}

[[ "$v" =~ ^[0-9]+\.[0-9]+\.[0-9]+_[0-9]+\.[0-9]+\.[0-9]+$ ]] || {
  echo "FAIL gradle.properties composite version is invalid: $v"
  exit 1
}
good "test build" branch main "$v" "$v" \
  "version=$v" "title=ProCraft Localized — $v (test build)" "prerelease=false" "nightly=false" "version_code=$version_code"
good "beta publication" tag "v$v-beta" "" \
  "version=$v-beta" "title=ProCraft Localized — v$v-beta" "prerelease=true" "nightly=false" "version_code=$version_code"
good "stable publication" tag "v$v" "" \
  "version=$v" "title=ProCraft Localized — v$v" "prerelease=false" "nightly=false" "version_code=$version_code"
for tag in "v$v-rc.1" "v$v-1" "v$v-beta.1" "v0.0.9" "v0.0.9_0.0.1x" "v$v "; do bad "$tag"; done

# nightly-notes.sh, in a repository of its own: a release, a merged branch, two nightlies
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 GITHUB_REPOSITORY=owner/repo
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
unset GITHUB_SERVER_URL
U=https://github.com/owner/repo
git -C "$repo" init -q -b main
# each commit a second after the one before
n=0
d() {
  n=$((n + 1))
  export GIT_AUTHOR_DATE="@$((1765000000 + n)) +0000" GIT_COMMITTER_DATE="@$((1765000000 + n)) +0000"
}
c() { d && git -C "$repo" commit -q --allow-empty -m "$1"; }
c "feat: the first"
git -C "$repo" tag v1.0.0
c "fix: one (#3)"
git -C "$repo" switch -q -c side
c "fix: on a branch"
git -C "$repo" switch -q main
d && git -C "$repo" merge -q --no-ff -m "merge: the branch" side
git -C "$repo" tag v1.0.0-nightly.20261205.1
c "perf: two"
git -C "$repo" tag -a -m two v1.0.0-nightly.20261206.1
c "fix: three"
git -C "$repo" tag v1.0.1
c "fix: four"
git -C "$repo" tag v1.0.1-nightly.20261207.1
notes() { (cd "$repo" && "$BASH" "$HERE/nightly-notes.sh" "$@") >"$out" || { echo "FAIL notes $*: exit $?"; failed=1; }; }
# about <commit>: the lines every nightly's notes open with, what a nightly is and its commit
about() {
  local full
  full="$(git -C "$repo" rev-parse "$1^{commit}")"
  printf '%s\n' "These are in-development builds between releases, to test fixes and features that might be implemented for major releases; feedback is welcome. Source: [${full:0:7}]($U/commit/$full)" "" "Nightly builds are (not stable)."
}
# expect_notes <what> <the previous tag> <this tag> [<the commit, else this tag>]: the opening
# lines, then the line linking the two tags
expect_notes() {
  local want
  want="$(about "${4:-$3}")"$'\n\n'"A full list of changes from the previous release ($2) is available through the [Git commit log between the releases]($U/compare/$2...$3)."
  diff <(printf '%s\n' "$want") "$out" >/dev/null || { echo "FAIL notes $1:"; diff <(printf '%s\n' "$want") "$out"; failed=1; }
}
notes v1.0.0-nightly.20261205.1
expect_notes "after a release" v1.0.0 v1.0.0-nightly.20261205.1
notes v1.0.0-nightly.20261206.1
expect_notes "after a nightly" v1.0.0-nightly.20261205.1 v1.0.0-nightly.20261206.1
notes v1.0.0-nightly.20261206.2 main~3
expect_notes "on the same commit as the one before" v1.0.0-nightly.20261205.1 v1.0.0-nightly.20261206.2 main~3
notes v1.0.1-nightly.20261207.1
expect_notes "after a release that followed nightlies" v1.0.1 v1.0.1-nightly.20261207.1
notes v1.0.1-nightly.20261207.2 main
expect_notes "not yet tagged, after a nightly" v1.0.1-nightly.20261207.1 v1.0.1-nightly.20261207.2 main
notes v1.0.0
diff <(about v1.0.0) "$out" >/dev/null || { echo "FAIL notes with no release before: $(cat "$out")"; failed=1; }
GITHUB_SERVER_URL=https://example.com notes v1.0.0-nightly.20261205.1
grep -qF "(https://example.com/owner/repo/compare/v1.0.0...v1.0.0-nightly.20261205.1)." "$out" ||
  { echo "FAIL notes on another server: $(cat "$out")"; failed=1; }

# Render the structured release template and verify every generated download/checksum link.
mkdir -p "$notes_tmp/dist"
: >"$notes_tmp/dist/procraft-localized-0.0.9_0.0.1-beta-windows-x64.msi"
: >"$notes_tmp/dist/procraft-localized-0.0.9_0.0.1-beta-windows-x64-portable.zip"
: >"$notes_tmp/dist/procraft-localized-0.0.9_0.0.1-beta-linux-x86_64.AppImage"
: >"$notes_tmp/dist/procraft-localized-0.0.9_0.0.1-beta-android-arm64.apk"
: >"$notes_tmp/dist/SHA256SUMS.txt"
printf '%s\n' "## What's Changed" "- Test change (#1)" >"$notes_tmp/changelog.md"
python3 "$HERE/create-release-notes.py" \
  --version v0.0.9_0.0.1-beta \
  --repo-url https://github.com/owner/repo \
  --dist "$notes_tmp/dist" \
  --changelog "$notes_tmp/changelog.md" \
  --channel beta \
  --output "$notes_tmp/notes.md" || failed=1
for expected in \
  "# ProCraft Localized — v0.0.9_0.0.1-beta" \
  "Language Pack Manager" \
  "Japanese packs" \
  "Beta / pre-release" \
  "Test change (#1)" \
  "procraft-localized-0.0.9_0.0.1-beta-windows-x64.msi" \
  "procraft-localized-0.0.9_0.0.1-beta-linux-x86_64.AppImage" \
  "procraft-localized-0.0.9_0.0.1-beta-android-arm64.apk" \
  "releases/download/v0.0.9_0.0.1-beta/SHA256SUMS.txt"; do
  grep -Fq "$expected" "$notes_tmp/notes.md" || {
    echo "FAIL release notes template: missing '$expected'"
    failed=1
  }
done

if [ "$failed" = 0 ]; then echo "release-name.sh: all names right, every bad tag refused; nightly-notes.sh: notes right"; fi
exit "$failed"
