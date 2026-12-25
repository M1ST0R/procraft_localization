#!/usr/bin/env python3
"""Render ProCraft Localized release notes from the checked-in template and built packages."""

from __future__ import annotations

import argparse
import re
from pathlib import Path
from urllib.parse import quote


def package_label(name: str) -> tuple[str, str]:
    lower = name.lower()
    if lower.endswith(".apk"):
        if "pocket" in lower:
            return "🤖 Android · Pocket", name
        return "🤖 Android", name
    if "windows" in lower or "win" in lower:
        return "🪟 Windows", name
    if "linux" in lower:
        return "🐧 Linux", name
    if "macos" in lower or "darwin" in lower:
        return "🍎 macOS", name
    if lower.endswith(".ipa"):
        return "📱 iPadOS", name
    return "📦 Other files", name


def render_downloads(dist: Path, release_url: str) -> str:
    files = sorted(
        p for p in dist.iterdir()
        if p.is_file() and p.name != "SHA256SUMS.txt"
    )
    if not files:
        raise ValueError(f"No release packages found in {dist}")

    groups: dict[str, list[str]] = {}
    for path in files:
        label, description = package_label(path.name)
        url = f"{release_url.rstrip('/')}/{quote(path.name, safe='-._')}"
        groups.setdefault(label, []).append(f"- [{path.name}]({url})")

    lines: list[str] = []
    order = ["🪟 Windows", "🐧 Linux", "🍎 macOS", "🤖 Android", "🤖 Android · Pocket", "📱 iPadOS", "📦 Other files"]
    for label in order:
        if label in groups:
            lines.append(f"**{label}**")
            lines.extend(groups[label])
            lines.append("")
    return "\n".join(lines).strip()


def render(template: str, version: str, changelog: str, downloads: str, checksums_url: str, release_channel: str) -> str:
    if not re.fullmatch(r"v\d+\.\d+\.\d+_\d+\.\d+\.\d+(?:-beta)?", version):
        raise ValueError(f"Invalid release tag: {version}")
    if not changelog.strip():
        changelog = "_No GitHub-generated changelog entries were returned for this release._"
    replacements = {
        "{{VERSION}}": version,
        "{{CHANGELOG}}": changelog.strip(),
        "{{DOWNLOADS}}": downloads,
        "{{CHECKSUMS_URL}}": checksums_url,
        "{{RELEASE_CHANNEL}}": release_channel,
    }
    for key, value in replacements.items():
        template = template.replace(key, value)
    if "{{" in template or "}}" in template:
        raise ValueError("Unresolved placeholder remains in release template")
    return template.rstrip() + "\n"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version", required=True, help="Release tag, e.g. v0.0.9_0.0.1-beta")
    parser.add_argument("--repo-url", required=True, help="Repository URL")
    parser.add_argument("--dist", type=Path, default=Path("dist"))
    parser.add_argument("--template", type=Path, default=Path("docs/releases/TEMPLATE.md"))
    parser.add_argument("--changelog", type=Path, required=True)
    parser.add_argument("--channel", choices=("beta", "stable"), required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()

    release_url = f"{args.repo_url.rstrip('/')}/releases/download/{args.version}"
    notes = render(
        args.template.read_text(encoding="utf-8"),
        args.version,
        args.changelog.read_text(encoding="utf-8"),
        render_downloads(args.dist, release_url),
        f"{release_url}/SHA256SUMS.txt",
        "Beta / pre-release" if args.channel == "beta" else "Stable release",
    )
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(notes, encoding="utf-8")
    print(f"Rendered release notes: {args.output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
