<div align="center">

# 🎨 ProCraft Localized

**A community-maintained localization edition of ProCraft.**

A refined Russian translation, an in-app language manager, and portable community language packs — built on the upstream ProCraft project.

[![Latest release](https://img.shields.io/github/v/release/M1ST0R/procraft_localized?display_name=tag&label=release)](https://github.com/M1ST0R/procraft_localized/releases)
[![Pre-releases](https://img.shields.io/github/v/release/M1ST0R/procraft_localized?include_prereleases&label=beta)](https://github.com/M1ST0R/procraft_localized/releases)
[![Actions](https://img.shields.io/github/actions/workflow/status/M1ST0R/procraft_localized/ci.yml?label=CI)](https://github.com/M1ST0R/procraft_localized/actions)
[![License](https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-blue)](LICENSE-MIT)

[⬇️ Releases](https://github.com/M1ST0R/procraft_localized/releases) ·
[🧪 Test builds](https://github.com/M1ST0R/procraft_localized/actions) ·
[🌐 Community translations](community-translations/) ·
[📖 Language pack guide](docs/COMMUNITY_LANGUAGE_PACKS_GUIDE.md) ·
[🐛 Report a problem](https://github.com/M1ST0R/procraft_localized/issues)

</div>

---

## ✨ What is ProCraft Localized?

ProCraft Localized is a localization-focused edition of [ProCraft](https://github.com/bearcraft-studios/procraft). It keeps the upstream application while maintaining its own translation layer and tools for community-driven localization.

The goal is simple: **make translations easy to choose, improve, create, share, and update — without forcing users to use a modified language.**

### Main features

| Feature | What it does |
|---|---|
| 🇷🇺 **Refined Russian UI** | A project-maintained Russian translation, enabled when Russian is selected. |
| 🌍 **Language selection** | Choose the app language independently of the device language. English and other upstream languages remain available. |
| 🧰 **Language Manager** | Create, edit, import, and export translations inside the app. |
| 📦 **Community language packs** | Portable `.procraft-lang` files that can be shared and installed. |
| 🏠 **Community Hub** | Browse community translations and check for updates from the app. |
| ↩️ **English fallback** | Missing entries remain readable in English instead of becoming blank or broken. |

On Android and Desktop, the project-owned Russian overlay is the single source of truth; the upstream Russian core catalogs are not compiled for those targets. iPadOS temporarily retains its upstream catalog because it does not yet have the same native overlay. Other upstream languages remain unchanged.

## 📥 Downloads

Get published builds from **[GitHub Releases](https://github.com/M1ST0R/procraft_localized/releases)**.

| Platform | Package |
|---|---|
| Android | `arm64.apk` for most modern devices; `x86_64.apk` for Intel/AMD Chromebooks |
| Windows | `.msi` installer or portable `.zip` |
| Linux | `.AppImage`, `.deb`, or `.tar.gz` |
| iPadOS | Unsigned `.ipa` for sideloading, when attached to a release |

For experimental builds, open **[GitHub Actions](https://github.com/M1ST0R/procraft_localized/actions)**, select a successful workflow run, and download its artifacts. Test artifacts are not published as Releases.

## 🌐 How translations work

ProCraft Localized keeps the original English source text as the stable key. A translation changes only what is displayed in the interface.

1. **Select a language.** Choose Russian, English, or another available language in the app's language settings.
2. **Resolve the text.** The selected project translation or community pack is applied to the English source string. Android and Desktop use the project-owned Russian overlay; iPadOS currently uses the upstream Russian catalog.
3. **Use fallback when needed.** If a translation does not contain a string, the original English text is shown.
4. **Keep personal content intact.** Artwork names and user-created text are not translated just because they happen to be displayed in the app.

Russian is the project's maintained translation layer. Other upstream languages are kept available; selecting English or another language does not activate the Russian overlay.

### Community language packs

A language pack is a portable `.procraft-lang` file. It can be created or edited in the app, exported, shared, and imported on another supported device.

- Browse available packs through the in-app **Community Hub**.
- Import a pack from a file.
- Export your own translation and share it with the community.
- Missing strings use English fallback.
- Pack compatibility is checked against the source-string catalog.

Useful links:
- [Community pack catalogue](community-translations/index.json)
- [Example Russian pack](examples/ru-community.procraft-lang)
- [Example pack preview](examples/ru-community-preview.json)
- [Language pack format and workflow](docs/COMMUNITY_LANGUAGE_PACKS_GUIDE.md)

## 🧭 Project versions

This repository has its own development history. Its version must not be confused with the upstream ProCraft version.

The public version combines both components:

`<upstream-version>_<localized-version>`

For example, `0.0.9_0.0.1` means upstream ProCraft `0.0.9` plus ProCraft Localized `0.0.1`.

| Component | Meaning | Source |
|---|---|---|
| Upstream | Base ProCraft code version | Upstream release |
| Localized | Changes maintained in this repository | `Cargo.toml` |
| Combined | Public version used by this project | `android/gradle.properties` |

An upstream update does not reset or replace the localized component. For example, when upstream moves to `0.1.0`, this project can become `0.1.0_0.0.1`; the next localized update can then become `0.1.0_0.0.2`.

## ⚙️ Build and release workflow

The manual **Release** workflow separates testing from publication.

| Input | Choices | Result |
|---|---|---|
| **Mode** | `test` / `publish` | Test artifacts only, or a GitHub Release |
| **Version** | Combined version, e.g. `0.0.9_0.0.1` | Version of this exact source state |
| **Release type** | `beta` / `stable` | Used only when Mode is `publish` |

- **Test** builds packages and uploads workflow artifacts. It does not create a tag or Release.
- **Publish → Beta** creates a GitHub Pre-release.
- **Publish → Stable** creates a regular GitHub Release.

The workflow checks that the combined version matches the repository metadata before building. Releases are produced only from `main).

## 🤝 Contributing

Contributions are welcome — especially translation corrections, new language packs, and reproducible bug reports.

### Improve the Russian translation

1. Open an issue describing the incorrect or missing wording, or submit a pull request.
2. Include the English source string and the proposed Russian version.
3. Preserve placeholders such as `{0}` or `{name}`; they are filled by the application.
4. Keep terminology consistent with the rest of the interface.

### Add a community translation

1. Create or edit a translation in the app's Language Manager, or follow the [language pack guide](docs/COMMUNITY_LANGUAGE_PACKS_GUIDE.md).
2. Export it as `.procraft-lang`.
3. Test importing it again.
4. Share the pack through an issue or pull request so it can be reviewed for the Community Hub.

### Report a bug

When opening an [issue](https://github.com/M1ST0R/procraft_localized/issues), include:
- app version and platform;
- steps to reproduce the problem;
- expected and actual behaviour;
- screenshots or logs, if they help explain it.

Please do not include private artwork or personal data in public reports.

## 🗂️ Repository map

| Path | Purpose |
|---|---|
| `android/` | Android application and language settings |
| `desktop/` | Windows/Linux application and desktop translation layer |
| `crates/` | Shared Rust application components |
| `assets/localization/` | Source strings used by language packs |
| `community-translations/` | Published community pack catalogue |
| `examples/` | Example packs and readable previews |
| `docs/` | Project-specific guides and technical notes |
| `tools/` | Translation checks and maintenance utilities |
| `.github/workflows/` | CI, platform builds, and release automation |

## 🔗 Upstream project

ProCraft Localized is based on **[bearcraft-studios/procraft](https://github.com/bearcraft-studios/procraft)**. The upstream project provides the application and its core functionality; this repository maintains the localized experience, language-management features, and community translation workflow.

For upstream development, see the [original repository](https://github.com/bearcraft-studios/procraft). For localized builds and project changes, use this repository's [Releases](https://github.com/M1ST0R/procraft_localized/releases) and [Actions](https://github.com/M1ST0R/procraft_localized/actions).

## 📄 License

This project retains the upstream licensing terms: [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. Third-party assets and notices are documented in [NOTICE](NOTICE) and [ATTRIBUTION.md](ATTRIBUTION.md).
