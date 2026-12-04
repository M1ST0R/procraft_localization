#!/usr/bin/env python3
"""Report upstream ProCraft changes since the last manually reviewed release baseline.

This script is intentionally read-only: it does not merge, commit, push, create branches,
or advance the baseline. The baseline is changed only after a human-reviewed integration.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path
from typing import Any
from urllib.error import HTTPError, URLError
from urllib.parse import quote
from urllib.request import Request, urlopen

ROOT = Path(__file__).resolve().parents[1]
CONFIG_PATH = ROOT / ".github" / "upstream.json"
API_ROOT = "https://api.github.com"
USER_AGENT = "procraft-localization-upstream-monitor"


class GitHubApiError(RuntimeError):
    """Raised when an upstream API response cannot be trusted."""


def api_get(url: str) -> tuple[dict[str, Any], str | None]:
    headers = {
        "Accept": "application/vnd.github+json",
        "X-GitHub-Api-Version": "2022-11-28",
        "User-Agent": USER_AGENT,
    }
    token = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN")
    if token:
        headers["Authorization"] = f"Bearer {token}"

    request = Request(url, headers=headers)
    try:
        with urlopen(request, timeout=30) as response:
            payload = json.loads(response.read().decode("utf-8"))
            return payload, response.headers.get("Link")
    except HTTPError as exc:
        body = exc.read().decode("utf-8", errors="replace")
        raise GitHubApiError(f"GitHub API returned HTTP {exc.code}: {body[:500]}") from exc
    except (URLError, TimeoutError, json.JSONDecodeError) as exc:
        raise GitHubApiError(f"Could not read a valid GitHub API response: {exc}") from exc


def next_link(link_header: str | None) -> str | None:
    if not link_header:
        return None
    for part in link_header.split(","):
        match = re.match(r'\s*<([^>]+)>;\s*rel="next"', part)
        if match:
            return match.group(1)
    return None


def category_for_path(path: str) -> str:
    if path.startswith(".github/"):
        return "GitHub Actions and repository config"
    if path.startswith("android/"):
        return "Android"
    if path.startswith("ios/"):
        return "iPad / iOS"
    if path.startswith("crates/"):
        return "Rust engine, core and GPU"
    if path.startswith("desktop/"):
        return "Desktop"
    if path.startswith("plugins/"):
        return "Plugins"
    if path.startswith("assets/"):
        return "Assets"
    if path.startswith("tools/"):
        return "Development tools"
    return "Root / other"


def load_config() -> dict[str, Any]:
    try:
        config = json.loads(CONFIG_PATH.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise GitHubApiError(f"Cannot load {CONFIG_PATH.relative_to(ROOT)}: {exc}") from exc

    required = ("repository", "branch", "baseline_tag", "baseline_commit")
    missing = [key for key in required if not config.get(key)]
    if missing:
        raise GitHubApiError(f"Missing upstream config fields: {', '.join(missing)}")
    if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", config["repository"]):
        raise GitHubApiError("Invalid upstream repository name in .github/upstream.json")
    if not re.fullmatch(r"[0-9a-f]{40}", config["baseline_commit"]):
        raise GitHubApiError("baseline_commit must be a full 40-character commit SHA")
    return config


def classify_commit(message: str) -> str:
    subject = message.splitlines()[0].lower() if message else ""
    if re.search(r"\b(security|vulnerabilit|cve-|exploit|injection)\b", subject):
        return "security candidate"
    if re.search(r"\b(fix|fixes|fixed|bug|bugfix|hotfix|regression|crash|panic|leak|deadlock)\b", subject):
        return "potential fix"
    if re.search(r"\b(perf|performance|optimi[sz]|faster|slowdown)\b", subject):
        return "performance"
    if re.search(r"\b(test|tests|testing|ci|workflow)\b", subject):
        return "tests / CI"
    return "other"


def build_report(
    config: dict[str, Any],
    head: dict[str, Any],
    release: dict[str, Any] | None,
    comparison: dict[str, Any],
    files: list[dict[str, Any]],
    commits: list[dict[str, Any]],
) -> tuple[str, bool, int]:
    baseline_tag = config["baseline_tag"]
    latest_tag = release.get("tag_name", "none") if release else "none"
    head_sha = head["sha"]
    head_commit = head.get("commit", {})
    head_message = head_commit.get("message", "").splitlines()[0]
    head_date = (
        head_commit.get("committer", {}).get("date")
        or head_commit.get("author", {}).get("date")
        or "unknown"
    )
    status = comparison.get("status", "unknown")
    ahead_by = int(comparison.get("ahead_by") or 0)
    behind_by = int(comparison.get("behind_by") or 0)
    total_commits = int(comparison.get("total_commits") or 0)

    update_available = total_commits > 0 or latest_tag != baseline_tag
    commit_rows = []
    for item in commits:
        details = item.get("commit", {})
        message = details.get("message", "")
        subject = message.splitlines()[0] if message else "(empty commit message)"
        commit_rows.append({
            "sha": item.get("sha", ""),
            "subject": subject,
            "category": classify_commit(message),
            "date": details.get("committer", {}).get("date")
            or details.get("author", {}).get("date")
            or "unknown",
        })
    potential_fixes = [item for item in commit_rows if item["category"] in {"potential fix", "security candidate"}]
    commit_categories = Counter(item["category"] for item in commit_rows)
    categories = Counter(category_for_path(item.get("filename", "")) for item in files)
    sorted_categories = sorted(categories.items(), key=lambda item: (-item[1], item[0]))

    report = [
        "# ProCraft upstream update report",
        "",
        f"- Checked at: {datetime.now(timezone.utc).isoformat(timespec='seconds')}",
        f"- Upstream: https://github.com/{config['repository']}",
        f"- Tracked branch: `{config['branch']}`",
        f"- Reviewed baseline: `{baseline_tag}` / `{config['baseline_commit']}`",
        f"- Latest published release: `{latest_tag}`",
        f"- Current upstream HEAD: `{head_sha}`",
        f"- HEAD date: {head_date}",
        f"- HEAD commit: {head_message}",
        "",
    ]

    if status == "identical" and total_commits == 0 and latest_tag == baseline_tag:
        report.extend(["## Status", "", "No upstream changes since the reviewed baseline.", ""])
    elif status == "diverged" or behind_by > 0:
        report.extend([
            "## Status",
            "",
            "**Manual investigation required:** upstream and the stored baseline no longer form a simple forward-only history.",
            f"- Compare status: `{status}`",
            f"- Baseline-only commits: {behind_by}",
            "",
        ])
    else:
        report.extend([
            "## Status",
            "",
            f"**Updates available:** {total_commits} commit(s) ahead of the reviewed baseline.",
            "- The latest published release tag is the same as the baseline." if latest_tag == baseline_tag else f"- A newer release tag exists: `{latest_tag}`.",
            "- No code was merged or changed by this check.",
            "",
        ])

    report.extend([
        "## Change volume",
        "",
        f"- Commits ahead: {ahead_by}",
        f"- Commit entries returned by GitHub compare: {len(commit_rows)}",
        f"- Changed paths returned by GitHub compare: {len(files)}",
        "",
    ])
    if len(commit_rows) < ahead_by:
        report.extend([
            f"**Commit coverage warning:** GitHub returned {len(commit_rows)} of {ahead_by} ahead commits in the comparison response.",
            "",
        ])
    report.extend([
        "## Potential fixes and noteworthy commits",
        "",
        "Classification is based only on commit-message keywords; this is a review hint, not proof that a defect is fixed or a security issue is present.",
        "",
    ])
    if potential_fixes:
        for item in potential_fixes[:50]:
            short_sha = item["sha"][:7]
            url = f"https://github.com/{config['repository']}/commit/{item['sha']}"
            report.append(f"- **{item['category']}** [{short_sha}]({url}) — {item['subject']}")
        if len(potential_fixes) > 50:
            report.append(f"- ... and {len(potential_fixes) - 50} more potential fix/security commit(s).")
    else:
        report.append("- No commit subjects matched the fix/security keywords.")
    if commit_categories:
        report.extend(["", "Commit message categories:"])
        report.extend(f"- {name}: {count}" for name, count in sorted(commit_categories.items()))
    report.extend([
        "",
        "## Areas represented in returned paths",
        "",
    ])
    if len(files) >= 300:
        report.extend([
            "**Coverage warning:** GitHub Compare API returned its 300-file limit. The complete number of changed files is unknown from this response; area counts below describe only the returned subset.",
            "",
        ])
    report.extend([
        "## Areas represented in returned paths",
        "",
    ])
    if sorted_categories:
        report.extend(f"- {name}: {count} file(s)" for name, count in sorted_categories)
    else:
        report.append("- No changed files.")
    report.extend(["", "## Changed paths", ""])

    for item in sorted(files, key=lambda value: value.get("filename", ""))[:100]:
        filename = item.get("filename", "(unknown)")
        state = item.get("status", "modified")
        additions = int(item.get("additions") or 0)
        deletions = int(item.get("deletions") or 0)
        report.append(f"- `{filename}` — {state}, +{additions}/-{deletions}")
    if len(files) > 100:
        report.append(f"- ... and {len(files) - 100} more returned path(s). See the compare link; the API may cap the full file list at 300.")
    if not files:
        report.append("- No changed paths were returned.")

    compare_url = (
        f"https://github.com/{config['repository']}/compare/"
        f"{quote(config['baseline_commit'], safe='')}...{quote(head_sha, safe='')}"
    )
    report.extend([
        "",
        "## Review",
        "",
        f"- [Open upstream comparison]({compare_url})",
        "- Review source and localization conflicts manually.",
        "- Integrate into `main` first; test it before handling `russian` separately.",
        "- Advance `.github/upstream.json` only after the integration has passed review and CI.",
        "",
    ])
    return "\n".join(report), update_available, len(potential_fixes)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--report", default="upstream-update-report.md", help="Path for the Markdown report")
    parser.add_argument("--github-output", default=os.environ.get("GITHUB_OUTPUT"), help="GitHub Actions output file")
    parser.add_argument("--summary", default=os.environ.get("GITHUB_STEP_SUMMARY"), help="GitHub Actions step summary file")
    args = parser.parse_args()

    try:
        config = load_config()
        repository = config["repository"]
        branch = quote(config["branch"], safe="")
        baseline = quote(config["baseline_commit"], safe="")
        head, _ = api_get(f"{API_ROOT}/repos/{repository}/commits/{branch}")

        release: dict[str, Any] | None
        try:
            release, _ = api_get(f"{API_ROOT}/repos/{repository}/releases/latest")
        except GitHubApiError as exc:
            if "HTTP 404" in str(exc):
                release = None
            else:
                raise

        compare_url = f"{API_ROOT}/repos/{repository}/compare/{baseline}...{quote(head['sha'], safe='')}?per_page=100"
        comparison, links = api_get(compare_url)
        changed_files = list(comparison.get("files") or [])
        changed_commits = list(comparison.get("commits") or [])
        while (url := next_link(links)) is not None:
            page, links = api_get(url)
            changed_files.extend(page.get("files") or [])
            changed_commits.extend(page.get("commits") or [])
        # Defensive de-duplication in case a GitHub API page repeats entries.
        commits_by_sha = {
            item["sha"]: item
            for item in changed_commits
            if item.get("sha")
        }
        changed_commits = list(commits_by_sha.values())
        # Defensive de-duplication in case a GitHub API page repeats file entries.
        files_by_path = {
            item["filename"]: item
            for item in changed_files
            if item.get("filename")
        }
        changed_files = list(files_by_path.values())

        if comparison.get("status") == "diverged" or int(comparison.get("behind_by") or 0) > 0:
            # Keep the report, but make the monitor red: it must not mislabel a diverged baseline
            # as a normal update stream.
            pass

        report, update_available, potential_fixes = build_report(
            config, head, release, comparison, changed_files, changed_commits
        )
        output_path = Path(args.report)
        if not output_path.is_absolute():
            output_path = Path.cwd() / output_path
        output_path.parent.mkdir(parents=True, exist_ok=True)
        output_path.write_text(report, encoding="utf-8", newline="\n")

        if args.summary:
            with Path(args.summary).open("a", encoding="utf-8") as stream:
                stream.write(report + "\n")

        if args.github_output:
            with Path(args.github_output).open("a", encoding="utf-8") as stream:
                stream.write(f"updates_available={'true' if update_available else 'false'}\n")
                stream.write(f"upstream_head={head['sha']}\n")
                stream.write(f"upstream_ahead={int(comparison.get('ahead_by') or 0)}\n")
                stream.write(f"potential_fixes={potential_fixes}\n")

        print(report)
        if comparison.get("status") == "diverged" or int(comparison.get("behind_by") or 0) > 0:
            print("ERROR: upstream baseline history diverged; manual recovery is required.", file=sys.stderr)
            return 2
        return 0
    except (GitHubApiError, KeyError, TypeError, ValueError) as exc:
        print(f"Upstream monitor failed: {exc}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
