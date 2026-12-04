# Self-review: scoped static security overview (not independently verified)

**Review date:** 2026-11-23
**Scope:** language-pack import/storage/activation/export paths, related Android manifest/FileProvider, CI permissions and community package isolation
**Assessment:** scoped static review. **No confirmed exploitable vulnerability** was found in the reviewed language-pack data path. This is not a full application or dependency audit.

## Executive summary

The `.procraft-lang` format is JSON translation data. The reviewed import paths do not evaluate translation values as scripts, load them as native libraries or register them as plugins. Import and validation are bounded and check metadata, IDs and placeholder parity.

A Desktop metadata-validation mismatch was identified and fixed: Desktop now enforces the metadata length limits defined by the schema and Android. The review also found that Windows MSI and Linux package identities initially matched upstream, risking replacement/conflicts when installing community editions beside upstream. Edition-specific product/package names, identifiers, install paths and portable naming were added. **Fresh builds and coexistence installation tests are still pending**; the fix is not considered fully verified until those tests pass.

No critical, high or medium exploitable vulnerability was confirmed within this scope. The conclusions apply only to reviewed files.

## Scope reviewed

- `desktop/src/language_packs.rs`: parsing, validation, storage, activation, import/export/share and manager UI.
- `desktop/src/translation.rs`: rendering-boundary lookup.
- `android/app/src/main/java/io/github/artcraftandroid/procraft/ui/LanguagePacks.kt`: parser, validation, storage, activation, import/export/share.
- `android/app/src/main/java/io/github/artcraftandroid/procraft/ui/Translation.kt`: translation lookup.
- `android/app/src/main/AndroidManifest.xml` and `android/app/src/main/res/xml/shared_files.xml`: backup and FileProvider configuration.
- `schemas/procraft-language-pack.schema.json`, shared catalog and sample pack.
- Android/Desktop build workflows and the community edition package scripts/WiX/Linux packaging files.

Threat cases considered: malformed/oversized/deep JSON, UTF-8/version errors, path traversal, excessive metadata or translation strings, placeholder mismatch, code execution through pack data, export/share exposure, installer identity collisions and workflow permission scope.

## Findings

### F-01 — Desktop metadata length validation did not fully match schema
**Severity:** Low (validation consistency/hardening) — **Fixed**

Desktop previously omitted or mismatched maximum lengths for `locale`, `app_version`, `catalog_version` and `base_locale`. It now validates locale ≤35 characters, app version ≤40, catalog version ≤80 and base locale ≤35. Regression assertions cover the limits.

### F-02 — No executable-content path found in language-pack import
**Severity:** Informational — **No issue found in reviewed path**

Packs deserialize into constrained data structures. Translation values are rendered as text; the importer does not evaluate scripts, load native libraries or register plugins. Desktop rejects unknown structure through Serde; Android checks allowed top-level fields.

This does not authenticate pack authors or protect against misleading/offensive translation text.

### F-03 — Pack IDs are validated before storage-path construction
**Severity:** Informational — **No issue found in reviewed path**

IDs are constrained to an allowed lowercase alphanumeric/dot/underscore/hyphen pattern and checked before filenames are constructed. Path-traversal-style IDs are rejected.

### F-04 — Import resource limits and placeholder validation
**Severity:** Informational — **Controls present**

Reviewed controls include a 5 MiB file limit, 20,000 string entries, source-key and value length limits, a 128 dynamic-template limit, Android JSON-depth validation and placeholder parity checks. These reduce resource-abuse risk but do not replace fuzzing/resource profiling.

### F-05 — Desktop pack writes are not atomic
**Severity:** Low (integrity/recovery hardening) — **Implemented; cross-platform runtime verification pending**

Desktop pack storage now writes to a `tempfile::NamedTempFile` in the same directory, flushes it with `sync_all`, then calls the crate's safe `persist()` API to replace the destination atomically on Windows and Unix. This avoids application-local unsafe FFI while preserving same-filesystem replacement. A failed write to the temporary file removes that temporary file and leaves the previous pack untouched. A regression test covers this failure path. Windows replacement behavior still requires a native Windows build/test before closing the finding as fully verified.

### F-06 — Community desktop installers originally shared upstream package identities
**Severity:** High (installation isolation/compatibility; not a code-execution vulnerability) — **Fix implemented, verification pending**

The original Windows MSI UpgradeCode/install path and Linux package/application identity matched upstream ProCraft. This could cause a community install to replace/conflict with upstream or the other community edition.

Fixes now in the branch packaging code:
- Windows: separate ProductName, UpgradeCode, component GUID, registry key/install path and portable ZIP name for official, LangPack and Russian editions.
- Linux: separate package name, binary name, desktop-entry/app ID, icon names and AppImage/tar/deb basenames.
- Desktop workflows pass `EDITION=langpack` on `main` and `EDITION=ru` on `russian`.
- A `bash -n` packaging-script check was added.

Fresh Windows/Linux builds and install/upgrade/coexistence tests are still required before this finding can be closed as verified.

### F-07 — Android release signing secrets were not restricted to trusted events
**Severity:** High (credential exposure risk) — **Fixed**

The previous Russian APK workflow configured the release keystore and passed signing secrets to an unconditional build step. This was unnecessarily broad and could expose the signing material to same-repository pull-request or other untrusted workflow executions.

The workflow now exposes the keystore and passwords only when all conditions match: the ref is `russian`, the actor is the repository owner, and the event is a push or manual workflow dispatch. Pull requests and all other triggers use a debug-signed APK step with no signing secrets. The keystore file is removed in an `always()` cleanup step.

This fix reduces workflow credential exposure. Repository-level secret settings and rulesets were not independently inspected.

## Platform notes

### Android
- Strict UTF-8 decoding rejects malformed sequences.
- `format_version` must be integer 1; floating-point `1.0` is rejected.
- Pack writes use Android `AtomicFile`.
- Manifest has `allowBackup=false`.
- Language-pack sharing FileProvider is not exported and grants URI permissions.
- FileProvider configuration is scoped to cache exports.

### Desktop
- Bounded reading; invalid UTF-8 is rejected when converted to Rust String.
- `deny_unknown_fields` and integer format-version typing reject unsupported structure.
- Pack IDs are validated before constructing paths.
- Non-atomic pack writes remain a low-priority integrity hardening item.

### GitHub Actions
- Reviewed workflows request `contents: read`.
- Android signing secrets are restricted to owner-triggered `push` and `workflow_dispatch` events on `russian`. Pull requests and all other triggers use a debug-signed APK and do not receive signing secrets. This restriction was applied after review of the previous unconditional signing step.
- All third-party Actions used by the three workflows are pinned to full 40-character commit SHAs; the previous mutable action/toolchain references have been removed.
- Workflow permissions are limited to `contents: read`, and checkout uses `persist-credentials: false`.
- Repository-level branch protection, rulesets, collaborator permissions and secret settings were not available for review.

## Community Hub download URL compatibility

The catalogue currently stores a raw URL under the mutable `main` branch. This is required by the existing client validation: Desktop's `HUB_RAW_PREFIX` and Android's `COMMUNITY_HUB_RAW_PREFIX` accept the current `main/community-translations/` path. Replacing the URL with a commit-specific path now would cause these clients to reject the catalogue entry, so the current URL and schema version are intentionally unchanged.

Both clients already recompute the downloaded package's SHA-256 and compare it with the catalogue entry. The existing `tools/check_community_hub.py` also computes SHA-256 for each repository package and compares it with the index. This checks package-byte integrity against the catalogue; it does not make the mutable catalogue or branch reference immutable.

**Recommended compatible next step:** update both Rust and Kotlin validators in a released client version to accept either the current `main` path or a raw URL whose path contains an exact 40-character Git commit SHA. Keep the existing SHA-256 field and the current v1 metadata shape. Update `tools/check_community_hub.py` in the same change to validate the pinned commit path and the package digest. Switch catalogue entries to commit-specific URLs only after the supported clients understand that form; do not publish such URLs while older clients still enforce the current prefix.

## Verification

Use the current workflow pages; older runs may be cancelled or may predate the package-identity fix:

- [main CI](https://github.com/M1ST0R/procraft_localization/actions/workflows/ci.yml?query=branch%3Amain)
- [main Android APK](https://github.com/M1ST0R/procraft_localization/actions/workflows/android-apk.yml?query=branch%3Amain)
- [main Desktop builds](https://github.com/M1ST0R/procraft_localization/actions/workflows/desktop-build.yml?query=branch%3Amain)
- [russian CI](https://github.com/M1ST0R/procraft_localization/actions/workflows/ci.yml?query=branch%3Arussian)
- [russian Android APK](https://github.com/M1ST0R/procraft_localization/actions/workflows/android-apk.yml?query=branch%3Arussian)
- [russian Desktop builds](https://github.com/M1ST0R/procraft_localization/actions/workflows/desktop-build.yml?query=branch%3Arussian)

Do not mark the package-identity fix verified until fresh Desktop builds succeed and manual install/upgrade/coexistence tests are completed.

## Supply-chain hardening

The related build workflows now pin third-party Actions to full commit SHAs. Tool installations are version-specific: nfpm 2.49.0, appimagetool 1.9.1 and AppImage runtime 20251108 are downloaded from versioned releases and SHA-256 verified; the Windows DXC archive is also hash-verified. The Linux AppImage tools are downloaded over HTTPS/TLS 1.2. Desktop artifacts include SHA-256 manifests. The Gradle distribution has a pinned SHA-256 in the wrapper properties. Details and exact digests are recorded in [SUPPLY_CHAIN.md](../SUPPLY_CHAIN.md).

The standalone Gradle wrapper-validation job was removed after it failed to discover the nested Android wrapper JAR. The pinned `gradle/actions/setup-gradle` step performs wrapper validation automatically, and the Android job continues to execute the checked-in `android/gradlew` wrapper. The redundant job no longer causes a false CI failure.

## Follow-up

1. Add atomic replacement for Desktop language-pack writes.
2. Add fuzz/property-based parser and placeholder tests, including Android/Desktop acceptance parity.
3. Run a separate dependency/supply-chain audit and review third-party workflow actions.
4. Verify branch protection, trusted workflow access and signing-secret permissions with repository administration access.
5. Consider stable message IDs; format v1 English source keys can become stale when upstream wording changes.
6. Complete packaging tests: install each community MSI/DEB without replacing upstream; install both community editions together; verify upgrades and uninstall independently.

## Manual verification required from the repository owner

The following checks require native runners, installed packages or repository-administration access and must remain open until actually completed:

- **Windows:** run the Desktop Rust tests on a native Windows runner; verify atomic replacement of an existing language-pack file and preservation of the old file on write failure; build fresh Windows MSI and portable ZIP packages.
- **Linux:** run the Desktop Rust tests and a fresh Linux packaging build; install and upgrade the DEB/AppImage/tarball packages on a clean system.
- **Edition coexistence:** on clean Windows and Linux test systems, install upstream ProCraft, the `main` Language Packs edition and the `russian` edition together; verify each upgrade and uninstall affects only its own installation.
- **Android/Desktop parity:** run the Kotlin `LanguagePacksTest` suite and the Desktop language-pack tests after the latest shared validation changes; add and run fuzz/property tests before claiming parser parity.
- **GitHub administration:** inspect branch protection/rulesets, required status checks, collaborator permissions and signing-secret access in repository settings. These settings cannot be inferred from source files or workflow YAML.
- **Fresh builds:** inspect successful Windows/Linux packaging runs from the current commit; old artifacts or earlier workflow runs do not verify the current packaging changes.

Until these checks are completed, keep F-06 build/manual verification, fresh builds, fuzz/property tests and branch-protection checks pending. The F-05 code path has a regression test, but native Windows replacement still needs runtime verification.

## Limitations

This is a scoped static review, not a penetration test, full app audit, dependency audit, runtime exploit exercise, fuzzing campaign or independent multi-reviewer review. No organization-level settings were inspected. No claims are made about unreviewed application code or dependencies.
