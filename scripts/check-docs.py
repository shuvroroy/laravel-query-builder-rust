#!/usr/bin/env python3
"""Check guide frontmatter and website-safe local documentation links."""
from pathlib import Path
import re

root = Path(__file__).resolve().parents[1]
docs = root / "docs"
pages = sorted(docs.rglob("*.md"))
for page in pages:
    text = page.read_text()
    assert text.startswith("---\n") and "\ntitle:" in text.split("---")[1], page
    for target in re.findall(r"\]\(([^)]+)\)", text):
        if ":" in target or target.startswith("#"):
            continue
        destination = (page.parent / target.split("#")[0]).resolve()
        assert destination.is_relative_to(docs), (
            f"Use a GitHub blob/main URL outside docs/: {page}: {target}"
        )
        assert destination.exists(), f"broken link: {page}: {target}"
print(f"Checked {len(pages)} guide pages and website-safe local links")
