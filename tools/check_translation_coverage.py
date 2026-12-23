#!/usr/bin/env python3
"""Fail CI when the Russian dictionaries or the published pack drift apart."""

from __future__ import annotations

import json
import re
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CATALOG = ROOT / "assets/localization/ui-catalog.json"
ANDROID_CATALOG = ROOT / "android/app/src/main/assets/localization/ui-catalog.json"
RUST_DICTIONARY = ROOT / "desktop/src/translation.rs"
KOTLIN_DICTIONARY = ROOT / "android/app/src/main/java/io/github/artcraftandroid/procraft/ui/Translation.kt"
PACK = ROOT / "examples/ru-community.procraft-lang"
PREVIEW = ROOT / "examples/ru-community-preview.json"

RUST_PAIR = re.compile(
    r'^\s*("(?:\\.|[^"\\])*")\s*=>\s*("(?:\\.|[^"\\])*"|\{\s*"(?:\\.|[^"\\])*"\s*\}),?\s*$',
    re.MULTILINE,
)
