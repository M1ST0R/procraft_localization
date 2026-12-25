#!/usr/bin/env bash
# Resolve ProCraft Localized's combined upstream/fork version, release title, channel and Android code.
# Public version: <upstream-version>_<localized-version>, e.g. 0.0.9_0.0.1.
# Beta tags append -beta; stable tags do not. GitHub run_number supplies a monotonic Android code.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${1:?usage: release-name.sh <output-file> [version]}"
REQUESTED_VERSION="${2:-}"
fail() { echo "::error::$1"; exit 1; }

VERSION_RE='^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)_(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-beta)?$'
listed="$(sed -n 's/^procraft\.version=//p' "$ROOT/android/gradle.properties" | tr -d '\r' | head -n 1)"
[[ "$listed" =~ $VERSION_RE ]] || fail "gradle.properties procraft.version=$listed must use <upstream>_<localized>, e.g. 0.0.9_0.0.1"
local_listed="$(sed -n 's/^version = "\([^"]*\)"/\1/p' "$ROOT/Cargo.toml" | head -n 1)"
[[ -n "$local_listed" && "${listed#*_}" == "$local_listed" ]] ||
  fail "Cargo.toml workspace version ($local_listed) must match the localized component in procraft.version ($listed)"

version=""
title=""
prerelease=false
nightly=false

if [[ "${GITHUB_REF_TYPE:-}" == tag ]]; then
  tag="${GITHUB_REF_NAME:-}"
  [[ "$tag" == v* ]] || fail "release tag must start with v"
  version="${tag#v}"
  [[ "$version" =~ $VERSION_RE ]] || fail "tag $tag must be v<upstream>_<localized>[-beta]"
  version_base="${version%-beta}"
  [[ "$version_base" == "$listed" ]] || fail "tag $tag does not match source version $listed in android/gradle.properties"
  if [[ "$version" == *-beta ]]; then prerelease=true; fi
  title="ProCraft Localized — $tag"
elif [[ -n "$REQUESTED_VERSION" ]]; then
  version="$REQUESTED_VERSION"
  [[ "$version" =~ $VERSION_RE ]] || fail "version '$version' must look like 0.0.9_0.0.1"
  [[ "$version" == "$listed" ]] || fail "requested version $version does not match android/gradle.properties ($listed)"
  title="ProCraft Localized — $version (test build)"
else
  version="$listed"
  title="ProCraft Localized — $version (test build)"
fi

run_number="${GITHUB_RUN_NUMBER:-}"
if [[ -n "$run_number" && "$run_number" =~ ^[1-9][0-9]*$ ]]; then
  version_code=$((1000000 + run_number))
else
  version_code="$(sed -n 's/^procraft\.versionCode=//p' "$ROOT/android/gradle.properties" | tr -d '\r' | head -n 1)"
  [[ "$version_code" =~ ^[1-9][0-9]*$ ]] || fail "no valid Android version code: set GITHUB_RUN_NUMBER or procraft.versionCode"
fi

{
  echo "version=$version"
  echo "title=$title"
  echo "prerelease=$prerelease"
  echo "nightly=$nightly"
  echo "version_code=$version_code"
} >>"$OUT"
