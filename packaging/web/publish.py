#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 17:56:04.993035
Revised: 2026/12/23 18:23:04.954850

Put the built web release (target/web-site) on its site: the `pages` branch of the GitHub repository, as its only
commit, since a built site needs no history. GitHub Pages serves that branch at the address in DOMAIN.

Usage: python packaging/web/publish.py      (after packaging/web/build.py, from the release's tag)
"""

import logging
import re
import shutil
import subprocess
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SITE = ROOT / "target" / "web-site"
DOMAIN = "kartres.breren.com"
_log = logging.getLogger("packaging.web.publish")


def git(folder: Path, *arguments: str) -> str:
    """Run git in `folder`."""
    done = subprocess.run(["git", *arguments], cwd=folder, capture_output=True, text=True, check=False)
    if done.returncode:
        raise SystemExit(f"git {arguments[0]}: {done.stderr.strip()}")
    return done.stdout.strip()


def main() -> None:
    """Publish the site, if it is this version's."""
    version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
    page = (SITE / "index.html").read_text(encoding="utf-8")
    built = re.search(r'<meta name="kartres-version" content="([^"]+)">', page)
    if built is None or built.group(1) != version:
        raise SystemExit(f"{SITE} isn't version {version}: run packaging/web/build.py")
    remote = git(ROOT, "remote", "get-url", "github")
    with tempfile.TemporaryDirectory() as folder:
        work = Path(folder) / "site"
        shutil.copytree(SITE, work)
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
