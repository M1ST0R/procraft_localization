#!/usr/bin/env bash
set -euo pipefail

TARGET_BRANCH="${1:-}"
RELEASE_TAG="${2:-}"
UPSTREAM_URL="https://github.com/bearcraft-studios/procraft.git"

usage() {
  echo "Usage: $0 main <upstream-release-tag>" >&2
  echo "Example: $0 main v0.0.9-beta" >&2
  echo "Run from a clean checkout of the selected branch." >&2
}

if [[ "$TARGET_BRANCH" != "main" ]] || [[ -z "$RELEASE_TAG" ]]; then
  usage
  exit 2
fi

if [[ ! "$RELEASE_TAG" =~ ^v[0-9]+\.[0-9]+\.[0-9]+([.-][0-9A-Za-z.-]+)?$ ]]; then
  echo "Refusing: '$RELEASE_TAG' does not look like a version tag." >&2
  exit 2
fi

CURRENT_BRANCH="$(git branch --show-current)"
if [[ "$CURRENT_BRANCH" != "$TARGET_BRANCH" ]]; then
  echo "Refusing: current branch is '$CURRENT_BRANCH'; switch to '$TARGET_BRANCH' first." >&2
  exit 2
fi

if [[ -n "$(git status --porcelain)" ]]; then
  echo "Refusing: working tree must be clean before merging upstream." >&2
  exit 2
fi

if git remote get-url upstream >/dev/null 2>&1; then
  REMOTE_URL="$(git remote get-url upstream)"
  case "$REMOTE_URL" in
    *github.com/bearcraft-studios/procraft*|*github.com/artcraft-android/procraft*)
      # The upstream project moved from artcraft-android to bearcraft-studios.
      git remote set-url upstream "$UPSTREAM_URL"
      ;;
    *)
      echo "Refusing: 'upstream' points to '$REMOTE_URL', not the official ProCraft repository." >&2
      exit 2
      ;;
  esac
else
  git remote add upstream "$UPSTREAM_URL"
fi

echo "Fetching official release tag $RELEASE_TAG from $UPSTREAM_URL..."
git fetch upstream "refs/tags/$RELEASE_TAG:refs/tags/$RELEASE_TAG"
UPSTREAM_COMMIT="$(git rev-parse "$RELEASE_TAG^{commit}")"

if git merge-base --is-ancestor "$UPSTREAM_COMMIT" HEAD; then
  echo "The selected branch already contains $RELEASE_TAG ($UPSTREAM_COMMIT)."
  exit 0
fi

echo "Merging $RELEASE_TAG ($UPSTREAM_COMMIT) into $TARGET_BRANCH without committing yet."
echo "Conflicts, if any, must be resolved manually to preserve localization changes."
set +e
git merge --no-ff --no-commit "$UPSTREAM_COMMIT"
MERGE_STATUS=$?
set -e

if [[ "$MERGE_STATUS" -ne 0 ]] && ! git rev-parse -q --verify MERGE_HEAD >/dev/null; then
  echo "Merge could not be started (exit code $MERGE_STATUS)." >&2
  exit "$MERGE_STATUS"
fi

if [[ "$MERGE_STATUS" -ne 0 ]]; then
  echo "Merge stopped with conflicts. Resolve them; do not discard either side wholesale."
else
  echo "Merge staged successfully. Review the staged diff before committing."
fi

cat <<'EOF'

The merge is staged on main and NOT committed. Review the complete diff and resolve conflicts manually.

Common checks:
  cargo fmt --all -- --check
  cargo clippy --locked --workspace --all-targets -- -D warnings
  cargo test --locked -p procraft-desktop translation::tests
  cargo test --locked -p procraft-desktop language_packs::tests
  cargo test --locked -p procraft-core --lib project::signature_tests

On main, run the localization and community-pack checks:
  python3 tools/check_translation_coverage.py
  python3 tools/check_community_hub.py

Then run Android unit tests/lint and build Android + Windows/Linux packages in GitHub Actions.
On russian, verify the Russian-only UI, package ID and signing behavior; do not copy the Lang Pack
manager, Community Hub or editor from main.

After all checks pass, commit locally. The script does NOT push, force-update refs, create branches,
resolve conflicts automatically, publish releases, or advance the monitoring baseline. Update
.github/upstream.json only after the upstream integration has been reviewed and accepted.
EOF
