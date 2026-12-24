# Supply-chain hardening — GitHub Actions and build tools

**Last updated:** 2026-12-24  
**Applies to:** `main` (Community Language Packs; six workflows).

This document records the current supply-chain controls for the maintained Community Language Packs edition.

## GitHub Actions pinned to immutable commit SHAs

Every external GitHub Action referenced by the six workflows on `main` is pinned to a full 40-character commit SHA. The comment after the SHA is a human-readable release label; GitHub resolves the SHA, not the label.

- `actions/checkout` — `3d3c42e5aac5ba805825da76410c181273ba90b1` (v7.0.1)
- `actions/setup-java` — `d1374f8ac74474200d16ef8ecee22c7ae7a51880` (v6.3.0)
- `actions/upload-artifact` — `cf430e030ddbb5b0abf93d22962f4752f3646cd9` (v7.0.2)
- `actions/download-artifact` — `9000827ccba6bdab643e8b6fd33ac0654aef8333` (v8.0.2)
- `gradle/actions/setup-gradle` — `8da46b539cd8fe6ab27ca75128919a18d757604c` (v6.4.1)
- `Swatinem/rust-cache` — `d1527c8f67ef9af357290475d4af4b0fab8f12e0` (v2.9.3)
- `dtolnay/rust-toolchain` — `df2a88e9fe4098bad09cb42c3dec7187f15861fc` (pinned upstream commit, 2026-11-15)

Keep these immutable pins in every workflow on `main`. Do not replace them with mutable `@vN`, `@main` or `@master` references.

## GitHub Actions workflow validation

The CI workflow runs `actionlint 1.7.12` against all workflow files in `.github/workflows/`. It downloads the versioned Linux x86_64 release over HTTPS and verifies the archive before execution.

- Release: https://github.com/rhysd/actionlint/releases/tag/v1.7.12
- Asset: `actionlint_1.7.12_linux_amd64.tar.gz`
- SHA-256: `8aca8db96f1b94770f1b0d72b6dddcb1ebb8123cb3712530b08cc387b349a3d8`

This catches invalid workflow syntax and expression errors before they are merged. Keep the version and checksum together when updating the validator.

## Build tool versions and lockfiles

- Rust toolchain: `1.99.0`.
- Android NDK: `29.0.14206865`.
- Java: Eclipse Temurin 17. The major version and distribution are selected, but the patch-level JDK build is supplied by the upstream distribution.
- `cargo-ndk`: exact version `4.1.2`, installed with `--locked`.
- Gradle distribution: `9.5.1`, with `distributionSha256Sum` recorded in `android/gradle/wrapper/gradle-wrapper.properties`.
- WiX Toolset and UI/Util extensions: exact version `5.0.2`.
- nfpm: exact version `2.49.0` for Linux x86_64 and aarch64, downloaded from versioned releases and checked against the published SHA-256 digests.
- AppImage packer: `appimagetool 1.9.1`, downloaded from a versioned release and SHA-256 verified.
- AppImage runtime: `20251108`, downloaded separately and SHA-256 verified before use.
- Windows DirectX Shader Compiler: `v1.9.2609`; the archive SHA-256 is pinned in `packaging/windows/package.ps1`.

Cargo build/test operations use `--locked`; `cargo-ndk` is installed with `--locked`. Keep `Cargo.lock` committed and review dependency changes before updating it.

## Verified downloaded artifacts

**nfpm 2.49.0 — Linux x86_64 and aarch64**

- x86_64 asset: `nfpm_2.49.0_Linux_x86_64.tar.gz`
- x86_64 SHA-256: `2afaa5ffb5e3493402e31e7c67a5a1fb42133e3f66fc315ca0051934125561c7`
- aarch64 asset: `nfpm_2.49.0_Linux_arm64.tar.gz`
- aarch64 SHA-256: `d4eee71839e92c68cbd3b101640bad32d2856fc551acae0635be9118e48c9d9c`
- Upstream release: https://github.com/goreleaser/nfpm/releases/tag/v2.49.0

The GitHub release metadata marks nfpm v2.49.0 immutable and publishes the digests for these exact assets. The release and desktop workflows download the architecture-specific asset and verify its SHA-256 before extracting or executing it.

**AppImage tool and runtime**

- `appimagetool 1.9.1` x86_64: `ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0`
- `appimagetool 1.9.1` aarch64: `f0837e7448a0c1e4e650a93bb3e85802546e60654ef287576f46c71c126a9158`
- `type2-runtime 20251108` x86_64: `2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d`
- `type2-runtime 20251108` aarch64: `00cbdfcf917cc6c0ff6d3347d59e0ca1f7f45a6df1a428a0d6d8a78664d87444`

Upstream release pages:

- https://github.com/AppImage/appimagetool/releases/tag/1.9.1
- https://github.com/AppImage/type2-runtime/releases/tag/20251108

Both binaries are downloaded from versioned URLs, verified on every run (including cache hits), and supplied explicitly to appimagetool. The workflow does not use the mutable `continuous` release. Downloads require HTTPS/TLS 1.2.

**Windows DirectX Shader Compiler**

The Windows packaging script pins DXC `v1.9.2609`, verifies the downloaded ZIP using its recorded SHA-256 before extracting it, and checks the machine architecture of the DLLs.

## Workflow permissions and credentials

- All six workflows on `main` request `contents: read` at the top level. The Release workflow grants `contents: write` only to the `create-tag` job for a validated manual publish and to the GitHub Release job for creating the draft.
- Every checkout step in the six workflows on `main` sets `persist-credentials: false`.
- Android release-keystore secrets are validated only for actual tag/publish runs and are not passed to PR or test-build APKs. APK release signing and macOS notarization secrets are enabled only when `publish` is true.
- The separate manual test-mode iPadOS signing step may receive `IOS_*` secrets only to sign the short-retention tester IPA; this artifact is never attached to a GitHub Release.
- Android APK and Desktop build workflows cancel superseded branch runs. iPad and Release cancel only superseded pull-request validations; tag and manual Release runs are not cancelled. CI and the upstream monitor do not cancel in-progress runs. Apple-target Clippy is opt-in via the repository Actions variable `CI_APPLE_CLIPPY=true`; macOS package builds remain separately opt-in via `RELEASE_MAC=true`.
- Android APK, Desktop, iPad and upstream-monitor test artifacts use 30-day retention where configured. The Release workflow creates `SHA256SUMS.txt` and a Draft GitHub Release for tag pushes or manual `publish` runs; manual `test` runs leave workflow artifacts and create no tag or release.
## Gradle Wrapper validation

The Android workflows use `gradle/actions/setup-gradle`. Since Gradle Actions v4, `setup-gradle` performs Gradle Wrapper validation automatically, so the separate standalone wrapper-validation job was removed. The Android build still executes the checked-in wrapper from `android/gradlew`; the distribution URL and SHA-256 are pinned in its wrapper properties.

See the official Gradle documentation: https://docs.gradle.org/current/userguide/github-actions.html

## What is not fully reproducible yet

The build is hardened against mutable Action tags and unverified downloaded packaging binaries, but it is not bit-for-bit reproducible:

- GitHub-hosted runner images (`ubuntu-24.04`, `ubuntu-22.04`, `windows-2025`) are maintained by GitHub and change over time.
- Temurin 17 is selected by major version rather than an immutable JDK archive digest.
- Ubuntu package repositories are updated during the Linux build; the installed `desktop-file-utils` version is controlled by the runner's package repository.
- Android SDK command-line tools come from the hosted runner image; the NDK version itself is pinned.
- Checksums detect corruption or unexpected binary changes, but the checksum manifest is part of the same Actions artifact. There is not yet a separate signed provenance attestation for each uploaded artifact.

These are recorded limitations, not claims of a fully hermetic or reproducible build.

## Maintenance checklist

1. Resolve each intended GitHub Action release tag to its full commit SHA and review the upstream source before updating it.
2. Update the action pin consistently in every workflow on `main` that uses it.
3. For downloaded tools, update the version, exact URL and SHA-256 together.
4. Verify hashes against the upstream release metadata before committing.
5. Keep mutable `master`, `main`, `latest` and `continuous` references out of executable build inputs.
6. Run CI, Android APK, Desktop, iPad and Release workflows on `main` after changing build tooling.
7. Never expose Android signing secrets to pull-request builds or untrusted actors.
