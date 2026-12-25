# ProCraft Localized — builds and upstream integration

ProCraft Localized is the maintained localization edition of [upstream ProCraft](https://github.com/bearcraft-studios/procraft). The repository keeps one maintained branch: `main`. It includes upstream application code, a project-owned Russian translation layer, the Language Manager, Community Hub, and portable `.procraft-lang` community packs. The upstream Russian catalogs are not compiled for Android and Desktop, avoiding two competing Russian translators. iPadOS temporarily retains its upstream Russian catalog until a native overlay is added; other upstream languages remain available. Community packs are separate additions.

## Build workflows

- [CI](https://github.com/M1ST0R/procraft_localized/actions/workflows/ci.yml) — translation checks, formatting, Clippy and tests.
- [Android APK](https://github.com/M1ST0R/procraft_localized/actions/workflows/android-apk.yml) — debug-signed test APK.
- [Desktop builds](https://github.com/M1ST0R/procraft_localized/actions/workflows/desktop-build.yml) — Windows and Linux test packages.
- [iPadOS](https://github.com/M1ST0R/procraft_localized/actions/workflows/ipad.yml) — unsigned IPA and simulator checks.
- [Build and Release](https://github.com/M1ST0R/procraft_localized/actions/workflows/release.yml) — manual test builds or publications.
- [Upstream monitor](https://github.com/M1ST0R/procraft_localized/actions/workflows/upstream-monitor.yml) — report-only upstream tracking.

Android and Desktop workflows publish Actions artifacts, not GitHub Releases. The Android test package uses the separate demo application ID and debug signing. Desktop test packages use a separate package identity and display `ProCraft Localized (Test)`, so they do not replace a published installation. Published releases use the stable application/package identities and configured Android signing key. Existing stable identifiers are intentionally preserved so users can update installations made from earlier releases.

## Versioning

Every ProCraft Localized version has two explicit components:

`<upstream-version>_<localized-version>`

Example: `0.0.9_0.0.1`

- `0.0.9` is the version of the upstream ProCraft codebase included in the build.
- `0.0.1` is the independent ProCraft Localized release version.
- When upstream moves to `0.1.0`, our next version becomes `0.1.0_0.0.1` (or a newer localized version), never plain `0.1.0`.
- The localized component advances when this repository makes a release of its own. It does not reset merely because upstream releases a new version.

`android/gradle.properties` stores the combined app version. Its upstream component must match the imported upstream code; its localized component must match `[workspace.package].version` in `Cargo.toml`. Before a new localized release, bump the workspace version (and refresh `Cargo.lock` if Cargo requires it), then set the combined value in `android/gradle.properties`. The workflow rejects mismatched components.

The Git tag and package version use the same combined value:

| Release type | Example tag | GitHub Release |
|---|---|---|
| Beta | `v0.0.9_0.0.1-beta` | Pre-release |
| Stable | `v0.0.9_0.0.1` | Normal release |

The `-beta` suffix is the publication channel, not a third version component. The stable release uses the same combined version without the suffix. A tag is unique, so publish a new localized version before creating another release in the same channel.

## Manual Build and Release workflow

The workflow inputs appear in this order:

1. **Mode** — `test` or `publish`.
2. **Version** — combined upstream and localized version, for example `0.0.9_0.0.1`.
3. **Release type** — `beta` or `stable`; used only when Mode is `publish`.

A `test` run builds installable test artifacts and does not create a tag or GitHub Release. A `publish` run must be started from `main`; it builds all required packages first, then creates the tag and publishes the Release automatically. The Beta channel adds `-beta` to the tag and marks the GitHub Release as a pre-release. Stable creates the tag without the suffix and publishes a normal release. A direct push of a correctly formatted version tag follows the same build-and-publish path.

The workflow run number plus a reserved offset of 1,000,000 is used as the monotonically increasing Android version-code base. The offset keeps new releases above the earlier version-code series; Gradle adds an ABI digit. Windows MSI metadata uses a separate three-part numeric version derived from the run number to stay within Windows Installer limits. This keeps Android update ordering independent of the two human-readable version components. Windows MSI metadata uses a numeric version derived from the workflow run number; Debian packages use a Debian-compatible version containing both upstream and localized components. Package filenames and the in-app version display retain the full combined version.

Published Android releases require these repository secrets:

- `PROCRAFT_KEYSTORE_BASE64`
- `PROCRAFT_KEYSTORE_PASSWORD`
- `PROCRAFT_KEY_ALIAS`
- `PROCRAFT_KEY_PASSWORD`

macOS and iPadOS release builds are optional and controlled by `RELEASE_MAC` and `RELEASE_IPAD`. They do not block the required Android and Desktop packages.

## Upstream update monitoring

The official upstream repository is `bearcraft-studios/procraft`. The scheduled monitor reports:

- latest published upstream release and current `main` HEAD;
- commits and changed paths since the reviewed baseline;
- areas affected: Android, iPadOS, Rust engine/core/GPU, Desktop, plugins, assets and tooling.

The report appears in the Actions summary and as an artifact. Keyword-based labels are review hints, not verified fixes or confirmed vulnerabilities. The monitor is report-only: it does not merge code, create branches, update the baseline, commit or push.

The reviewed baseline is stored in `.github/upstream.json`. Advance it only after the imported upstream changes have been reviewed, tested and accepted.

## Safe upstream integration

Merge official upstream release tags into `main` only. Do not replace the localized edition with a fresh upstream checkout: preserve the language layer, Language Manager, Community Hub, local-edit protection, pack validation and `.procraft-lang` format.

The helper `tools/merge_upstream_release.sh` requires a clean checkout of `main`, fetches the exact upstream tag, and stages a no-commit merge. It does not push, create branches, resolve conflicts automatically, publish releases or advance the monitoring baseline.

```bash
git switch main
git pull --ff-only origin main
bash tools/merge_upstream_release.sh main vX.Y.Z
```

Resolve conflicts manually and review the complete diff. Then run:

```bash
python3 tools/check_translation_coverage.py
python3 tools/check_community_hub.py
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked -p procraft-desktop translation::tests
cargo test --locked -p procraft-desktop language_packs::tests
cargo test --locked -p procraft-core --lib project::signature_tests
```

Also run Android unit tests/lint and build Android, Windows and Linux packages in Actions. Review upstream UI strings before updating translation catalogs. Smoke-test brush imports (including Krita), default brush loading, pressure/smoothing, export/import and plugin loading on Android and Desktop.

After all checks pass:

```bash
git commit -m "Merge upstream vX.Y.Z"
git push origin main
```

Only then update `.github/upstream.json` to the exact upstream tag and commit now included in `main`.
