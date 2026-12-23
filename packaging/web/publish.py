#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 17:56:04.993035
Revised: 2026/12/23 18:56:09.723964

Put the web release on its site, from the very zip that was released: the `pages` branch of the GitHub repository, as its only
commit, since a built site needs no history. GitHub Pages serves that branch at the address in DOMAIN.

Usage: python packaging/web/publish.py dist/kartres-X.Y.Z-web.zip

Once, before the first time: turn GitHub Pages on for that branch, with the domain (docs/development.md, "Releases").
"""

import logging
import re
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DOMAIN = "kartres.breren.com"
_log = logging.getLogger("packaging.web.publish")


def git(folder: Path, *arguments: str) -> str:
    """Run git in `folder`."""
    done = subprocess.run(["git", *arguments], cwd=folder, capture_output=True, text=True, check=False)
    if done.returncode:
        raise SystemExit(f"git {arguments[0]}: {done.stderr.strip()}")
    return done.stdout.strip()


def main() -> None:
    """Publish the zip named."""
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    remote = git(ROOT, "remote", "get-url", "github")
    with tempfile.TemporaryDirectory() as folder:
        work = Path(folder) / "site"
        with zipfile.ZipFile(sys.argv[1]) as release:
            release.extractall(work)
        page = (work / "index.html").read_text(encoding="utf-8")
        built = re.search(r'<meta name="kartres-version" content="([^"]+)">', page)
        if built is None:
            raise SystemExit(f"{sys.argv[1]} isn't a web release")
        version = built.group(1)
        (work / "CNAME").write_text(f"{DOMAIN}\n", encoding="utf-8")
        (work / ".nojekyll").touch()
        git(work, "init", "-q", "-b", "pages")
        git(work, "config", "core.autocrlf", "false")
        git(work, "add", "-A")
        git(work, "commit", "-q", "-m", f"[B] web {version}")
        git(work, "push", "-q", "-f", remote, "HEAD:pages")
    _log.info("web %s is on its way to https://%s", version, DOMAIN)


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(levelname)s %(name)s: %(message)s")
    main()
