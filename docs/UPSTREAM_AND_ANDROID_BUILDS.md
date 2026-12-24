# Building and updating the ProCraft community editions

This repository has two branches with different purposes:

- `main` — Community Language Packs edition: built-in English/Russian, the Language Manager, editor, custom `.procraft-lang` packs and Community Hub catalogue.
- `russian` — Russian Edition: a Russian-only UI build without the Language Manager, Community Hub or pack editor.

Keep the branches separate. Never copy one branch over the other. The supported branch set is exactly `main` and `russian`.

## Main branch — Community Language Packs

- [CI — translation, formatting, Clippy and tests](https://github.com/M1ST0R/procraft_localization/actions/workflows/ci.yml?query=branch%3Amain)
- [Android ARM64 APK](https://github.com/M1ST0R/procraft_localization/actions/workflows/android-apk.yml?query=branch%3Amain)
- [Windows and Linux Desktop packages](https://github.com/M1ST0R/procraft_localization/actions/workflows/desktop-build.yml?query=branch%3Amain)
- [iPadOS build and simulator checks](https://github.com/M1ST0R/procraft_localization/actions/workflows/ipad.yml?query=branch%3Amain)
- [Weekly upstream update monitor](https://github.com/M1ST0R/procraft_localization/actions/workflows/upstream-monitor.yml)

The Android and Desktop workflows publish test artifacts, not GitHub Releases. Artifacts are retained for 30 days.

- Android: `ProCraft-LangPack-Android-arm64` (debug-signed test APK, package ID `io.github.artcraftandroid.procraft.ru.demo`).
- Windows: `ProCraft-LangPack-Windows-x64` (MSI and portable ZIP).
- Linux: `ProCraft-LangPack-Linux-x86_64` (AppImage, DEB and tar.gz).
- iPadOS: `ipados-unsigned-ipa` (unsigned IPA; cannot be installed as-is without signing).

The Android workflow reads `procraft.version` and `procraft.versionCode` from `android/gradle.properties`. For the current `0.0.9-beta` source version, the base code is `901`; the arm64 APK code is `9012`. The workflow verifies the APK's signature, package ID, version name, version code and SHA-256 checksum.

The iPad workflow runs automatically only when iOS/shared Rust/plugin/assets code changes, or when started manually. It does not publish releases.

## Russian branch — Russian Edition

- [CI](https://github.com/M1ST0R/procraft_localization/actions/workflows/ci.yml?query=branch%3Arussian)
- [Android ARM64 APK](https://github.com/M1ST0R/procraft_localization/actions/workflows/android-apk.yml?query=branch%3Arussian)
- [Windows and Linux Desktop packages](https://github.com/M1ST0R/procraft_localization/actions/workflows/desktop-build.yml?query=branch%3Arussian)

Artifacts are retained for 30 days.

- Android package ID: `io.github.artcraftandroid.procraft.ru`.
- Windows artifact: `ProCraft-RU-Windows-x64`.
- Linux artifact: `ProCraft-RU-Linux-x86_64`.

The Russian branch uses release signing secrets only for trusted owner-triggered pushes/manual runs. Pull requests and other builds use a temporary debug key. A debug-signed APK may not update an installation signed with a different certificate.

Secrets, if release signing is configured:

- `PROCRAFT_KEYSTORE_BASE64`
- `PROCRAFT_KEYSTORE_PASSWORD`
- `PROCRAFT_KEY_ALIAS`
- `PROCRAFT_KEY_PASSWORD`

Keep the keystore and passwords in secure offline backups. Losing the key prevents updating installs signed with that key.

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

Do not replace either community branch with a fresh upstream checkout. Preserve community changes and merge an exact upstream release tag into each maintained branch separately. Never merge `main` into `russian` or vice versa.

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

**Russian Edition — russian**

Repeat the procedure from a clean `russian` checkout, using the same reviewed upstream tag:

```bash
git switch russian
git pull --ff-only origin russian
bash tools/merge_upstream_release.sh russian vX.Y.Z
```

Preserve the Russian-only build and its dictionary; do not copy the Community Language Packs demo, manager, Hub or editor into this edition. Run Russian CI, Android APK and Desktop packaging before committing and pushing.

After each upstream integration, smoke-test brush imports (including Krita), default brush loading, pressure/smoothing, dual/mixing brushes, brush sounds, export/import and plugin loading on Android and Desktop. The iPad workflow is a test artifact, not a published/signed app.
