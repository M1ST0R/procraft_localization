#!/usr/bin/env bash
# Resolve the app version, GitHub release title, prerelease/nightly flags and Android version code.
# The upstream version stays in android/gradle.properties (for example 0.0.9-beta). Community
# releases use a monotonically increasing numeric SemVer prerelease: v0.0.9-1, v0.0.9-2, ...
# Revisions 1..98 are available before the final stable v0.0.9 (version-code slot 99).
#
# Output keys: version, title, prerelease, nightly, version_code.
# Usage: packaging/release-name.sh <file> (GITHUB_REF_TYPE and GITHUB_REF_NAME as GitHub provides)
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${1:?usage: release-name.sh <file to append the names to>}"
fail() {
  echo "::error::$1"
  exit 1
}

listed="$(sed -n 's/^procraft\.version=//p' "$ROOT/android/gradle.properties" | tr -d '\r' | head -n 1)"
SEMVER='^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-[0-9A-Za-z-]+(\.[0-9A-Za-z-]+)*)?$'
printf '%s' "$listed" | grep -Eq "$SEMVER" ||
  fail "gradle.properties says procraft.version=$listed, not a version like 1.2.3 or 1.2.3-beta"
core="${listed%%-*}"

# Existing upstream-style nightlies remain supported for compatibility. New community nightlies
# can follow a numeric local revision: v0.0.9-2-nightly.20261224.1.
NIGHTLY_SUFFIX='-nightly\.[0-9]{4}(0[1-9]|1[0-2])(0[1-9]|[12][0-9]|3[01])\.[1-9][0-9]*'
LOCAL_TAG="^-([1-9]|[1-8][0-9]|9[0-8])($NIGHTLY_SUFFIX)?$"

version="$listed"
title="v$listed"
prerelease=false
nightly=false

if [ "${GITHUB_REF_TYPE:-}" = tag ]; then
  tag="${GITHUB_REF_NAME:-}"
  if [ "$tag" = "v$listed" ]; then
    # Keep accepting the exact upstream version tag already represented in gradle.properties.
    title="$tag"
    if [[ "$listed" == *-* ]]; then prerelease=true; fi
  elif [[ "$tag" == "v$core"* ]]; then
    rest="${tag#v$core}"
    if [ -z "$rest" ]; then
      # Final stable release follows prerelease slots 1..98 and occupies slot 99.
      version="$core"
      title="$tag"
    elif [[ "$rest" =~ $LOCAL_TAG ]]; then
      revision="${BASH_REMATCH[1]}"
      nightly_suffix="${BASH_REMATCH[2]}"
      version="$core-$revision$nightly_suffix"
      prerelease=true
      if [ -n "$nightly_suffix" ]; then
        title="ProCraft $tag (nightly)"
        nightly=true
      else
        title="$tag"
      fi
    elif [[ "$tag" == "v$listed"* ]]; then
      # Legacy nightlies use the entire upstream version, e.g. v0.0.9-beta-nightly.DATE.N.
      rest="${tag#v$listed}"
      if printf '%s' "$rest" | grep -Eq "^$NIGHTLY_SUFFIX$"; then
        version="$listed$rest"
        title="ProCraft $tag (nightly)"
        prerelease=true
        nightly=true
      else
        fail "the tag is $tag; use v$core-<revision> with a revision from 1 to 98 (or the exact upstream tag v$listed)"
      fi
    else
      fail "the tag is $tag; use v$core-<revision> with a revision from 1 to 98 (or the exact upstream tag v$listed)"
    fi
  else
    fail "the tag is $tag but android/gradle.properties says procraft.version=$listed (release base $core)"
  fi
fi

# Android versionCode: the upstream source prerelease retains its existing slot (0.0.9-beta = 901).
# Local numeric revisions start one slot higher, so -1 cannot reuse the source beta's code; stable is 100.
# This mirrors versionCodeOf() in android/app/build.gradle.kts.
code_version="$version"
if [[ "$code_version" == *-nightly.* ]]; then
  code_version="${code_version%-nightly.*}"
fi
CODE_SEMVER='^([0-9]+)\.([0-9]+)\.([0-9]+)(-([0-9A-Za-z-]+(\.[0-9A-Za-z-]+)*))?$'
[[ "$code_version" =~ $CODE_SEMVER ]] || fail "cannot calculate Android versionCode for $version"
major="${BASH_REMATCH[1]}"
minor="${BASH_REMATCH[2]}"
patch="${BASH_REMATCH[3]}"
pre_id="${BASH_REMATCH[4]#-}"
if [ -z "$pre_id" ]; then
  pre_number=100
elif [[ "$pre_id" =~ ^[0-9]+$ ]]; then
  # The upstream source beta keeps slot 1; v<core>-1 starts at slot 2.
  pre_number=$((10#$pre_id + 1))
  (( pre_number >= 2 && pre_number <= 99 )) ||
    fail "local release revision in $version must be from 1 to 98"
else
  last_id="${pre_id##*.}"
  if [[ "$last_id" =~ ^[0-9]+$ ]]; then
    pre_number="$last_id"
  else
    pre_number=1
  fi
  (( pre_number >= 1 && pre_number <= 99 )) ||
    fail "pre-release number in $version must be from 1 to 99"
fi
(( minor < 100 && patch < 100 && major <= 21474 )) ||
  fail "version $version cannot be represented by the Android versionCode scheme"
version_code=$(( ((major * 100 + minor) * 100 + patch) * 100 + pre_number ))
(( version_code <= 214748364 )) || fail "Android versionCode for $version is too large"

{
  echo "version=$version"
  echo "title=$title"
  echo "prerelease=$prerelease"
  echo "nightly=$nightly"
  echo "version_code=$version_code"
} >>"$OUT"
