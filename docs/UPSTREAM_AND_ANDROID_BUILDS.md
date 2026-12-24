# Building and updating ProCraft Community Language Packs

This repository maintains one edition on `main`: the Community Language Packs edition, with built-in English/Russian, the Language Manager, editor, custom `.procraft-lang` packs and Community Hub catalogue.

## Main branch — Community Language Packs

- [CI — translation, formatting, Clippy and tests](https://github.com/M1ST0R/procraft_localization/actions/workflows/ci.yml?query=branch%3Amain)
- [Android ARM64 APK](https://github.com/M1ST0R/procraft_localization/actions/workflows/android-apk.yml?query=branch%3Amain)
- [Windows and Linux Desktop packages](https://github.com/M1ST0R/procraft_localization/actions/workflows/desktop-build.yml?query=branch%3Amain)
- [iPadOS build and simulator checks](https://github.com/M1ST0R/procraft_localization/actions/workflows/ipad.yml?query=branch%3Amain)
- [Build and Release](https://github.com/M1ST0R/procraft_localization/actions/workflows/release.yml?query=branch%3Amain)
- [Weekly upstream update monitor](https://github.com/M1ST0R/procraft_localization/actions/workflows/upstream-monitor.yml)

The Android and Desktop workflows publish test artifacts, not GitHub Releases. Artifacts are retained for 30 days.

- Android: `ProCraft-LangPack-Android-arm64` (debug-signed test APK, package ID `io.github.artcraftandroid.procraft.ru.demo`).
- Windows: `ProCraft-LangPack-Windows-x64` (MSI and portable ZIP).
- Linux: `ProCraft-LangPack-Linux-x86_64` (AppImage, DEB and tar.gz).
- iPadOS: `ipados-unsigned-ipa` (unsigned IPA; cannot be installed as-is without signing).

The Android workflow reads `procraft.version` and `procraft.versionCode` from `android/gradle.properties`. For the current `0.0.9-beta` source version, the base code is `901`; the arm64 APK code is `9012`. The workflow verifies the APK's signature, package ID, version name, version code and SHA-256 checksum.

The iPad workflow runs automatically only when iOS/shared Rust/plugin/assets code changes, or when started manually. It does not publish releases.

## Release workflow

The [Build and Release workflow](https://github.com/M1ST0R/procraft_localization/actions/workflows/release.yml) has two manual modes:

- `test` builds installable test artifacts using the source version from `android/gradle.properties`. It creates no tag and no GitHub Release.
- `publish` runs from `main` and creates a numbered local release tag automatically. Enter a revision from `1` to `98` to choose it explicitly (it must be higher than all numbered tags already published), leave the field blank to select the next unused revision, or enter `stable` for the final stable tag. Reused or lower revisions are rejected before a tag is created.

### Version and tag format

The upstream version remains in `android/gradle.properties`. With the current source value `procraft.version=0.0.9-beta`, the local release series is:

| Release | Tag | SemVer status |
|---|---|---|
| First test release | `v0.0.9-1` | Pre-release |
| Second test release | `v0.0.9-2` | Pre-release |
| Later test releases | `v0.0.9-3` … `v0.0.9-98` | Pre-release |
| Final stable release | `v0.0.9` | Stable; GitHub Latest |

The revision number is part of the SemVer version, not GitHub's run number. Each new local release gets a higher Android `versionCode`, so installing `0.0.9-2` updates `0.0.9-1`. PR and `test` builds use the separate Android package ID `io.github.artcraftandroid.procraft.ru.demo` and are debug-signed; published releases use `io.github.artcraftandroid.procraft.ru` and the configured release key. They can be installed side by side. The current Android base codes are:

| App version | Android base `versionCode` | ARM64 APK code |
|---|---:|---:|
| `0.0.9-beta` (source/test) | 901 | 9012 |
| `0.0.9-1` | 902 | 9022 |
| `0.0.9-2` | 903 | 9032 |
| `0.0.9-98` | 999 | 9992 |
| `0.0.9` (stable) | 1000 | 10002 |

The ABI suffix is added to the base code by Gradle; x86_64 and legacy ARM APKs have their own ABI digit. The Release workflow calculates the version code from the tag and passes it into Gradle. The source `procraft.versionCode=901` remains the base code for the upstream `0.0.9-beta` test build. Local revisions start at 902, so none reuses the source beta's code; the stable release uses slot 100.

When the upstream version changes in `gradle.properties` (for example to `0.0.10-beta`), a new local series begins at `v0.0.10-1`. Do not reuse a number or move backward within one series. Revisions `1..98` are reserved for pre-releases; Android uses slots `2..99` for them (slot 1 remains the source beta), while `stable` selects `v<major>.<minor>.<patch>` and uses slot 100. A stable tag closes that series: publish the next release only after bumping the upstream source version.

A successful `publish` run validates the Android signing secrets, checks that the tag is unused, creates the tag on the selected commit and builds the packages in the same workflow run. Numeric releases produce a **Draft Pre-release**; `stable` produces a normal **Draft Release**. Review its assets and release notes, then publish the draft manually. Tags pushed directly are also supported.

The Android release requires these repository secrets:

- `PROCRAFT_KEYSTORE_BASE64`
- `PROCRAFT_KEYSTORE_PASSWORD`
- `PROCRAFT_KEY_ALIAS`
- `PROCRAFT_KEY_PASSWORD`

For tag-triggered releases and manual `publish` runs, macOS and iPadOS builds are optional and controlled by `RELEASE_MAC` and `RELEASE_IPAD`. Manual `test` runs build a separate iPad IPA for testers regardless of `RELEASE_IPAD`; its signed test artifact is never attached to a release. A missing optional platform build does not block the rest of the draft release.

## Upstream update monitoring

The official upstream repository is `bearcraft-studios/procraft` (the project moved from `artcraft-android/procraft`).

The scheduled workflow runs every Monday at 09:00 UTC. It checks:

- the latest published upstream release;
- the current upstream branch HEAD and commit date;
- commit subjects since the last reviewed baseline, with heuristic labels for potential bug fixes, security-related changes, performance and tests/CI;
- changed paths since the last reviewed baseline;
- which large areas changed: Android, iPad/iOS, Rust engine/core/GPU, Desktop, plugins, assets and tooling.

The report appears in the Actions run summary and as the `ProCraft-upstream-update-report` artifact. Potential fixes/security items are identified from commit-message keywords only; they are review candidates, not verified fixes or confirmed vulnerabilities. The GitHub Compare API returns at most 300 changed paths; when that cap is reached, the report marks its path/category breakdown as partial and links to the full upstream comparison. It is also possible to run the monitor manually from the Actions tab.

The baseline is stored in `.github/upstream.json`. As of 2026-12-24, it records `v0.0.8-beta`, reviewed on `2026-12-04`, at commit `b5486737a9fe26b6e50b361505b0e838bb05b307`. The newer upstream `v0.0.9-beta` release is intentionally still reported until the imported changes have passed review and CI; do not advance the baseline early.

**The monitor is report-only.** It does not merge upstream code, create branches, change the baseline, commit or push. A new upstream release or a series of unreleased commits is a review signal, not permission to import it automatically.

## Safe upstream integration

Do not replace the Community Language Packs edition with a fresh upstream checkout. Preserve community changes and merge an exact upstream release tag into `main` only.

The helper `tools/merge_upstream_release.sh` requires a clean working tree, checks the selected branch, validates the requested version tag, and fetches it from the official upstream. It stages a no-commit merge and leaves conflicts for manual resolution. It does not push, create branches, publish releases or update the monitoring baseline.

Run locally in PowerShell's Git Bash, WSL or another Bash environment from a clone of this repository.

**Community Language Packs — main**

```bash
git switch main
git pull --ff-only origin main
bash tools/merge_upstream_release.sh main vX.Y.Z
```

Replace `vX.Y.Z` with the exact upstream release tag selected for review.

Resolve conflicts manually. Keep upstream engine/brush/plugin behavior, then reapply localization changes in the existing wrappers. Preserve the Language Manager, catalogue, built-in English/Russian, local edit protection, backups, Hub validation and pack schemas.

Run the checks before committing:

```bash
python3 tools/check_translation_coverage.py
python3 tools/check_community_hub.py
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked -p procraft-desktop translation::tests
cargo test --locked -p procraft-desktop language_packs::tests
cargo test --locked -p procraft-core --lib project::signature_tests
```

Then run Android unit tests/lint and build Android, Windows and Linux packages in GitHub Actions. Update the shared Android/Desktop source catalog and `catalog_version` only after reviewing upstream UI strings. Revalidate every published pack and preserve the format-v1 contract unless its serialization actually changes.

Commit and push only after all checks pass:

```bash
git commit -m "Merge upstream vX.Y.Z"
git push origin main
```

After the integration passes all checks and is accepted, update `.github/upstream.json` to the actual upstream release tag and commit now included in `main`. Do not advance it merely because a merge was started.

After each upstream integration, smoke-test brush imports (including Krita), default brush loading, pressure/smoothing, dual/mixing brushes, brush sounds, export/import and plugin loading on Android and Desktop. The iPad workflow is a test artifact, not a published/signed app.
