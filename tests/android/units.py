#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 23:05:05.147886
Revised: 2026/12/23 23:05:05.147886

Run on an emulator the tests of the crates that touch the phone's system.

Rust's standard library lacks some things on Android, file locks among them, which no test on a computer can show.

Usage: uv run --no-project python tests/android/units.py emulator-5580
Needs ANDROID_HOME and NDK_HOME.
"""

import json
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TARGET, SYSTEM = "x86_64-linux-android", "windows-x86_64" if os.name == "nt" else "linux-x86_64"
CRATES = ("kartres-paths", "kartres-storage", "kartres-updater")
THERE = "/data/local/tmp/kartres-units"


def built() -> list[Path]:
    """The crates' test programs, for the emulator."""
    tools = Path(os.environ["NDK_HOME"]) / "toolchains/llvm/prebuilt" / SYSTEM / "bin"
    clang = tools / f"{TARGET}28-clang{'.cmd' if os.name == 'nt' else ''}"
    env = os.environ | {
        "CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER": str(clang),
        "CC_x86_64_linux_android": str(clang),
        "AR_x86_64_linux_android": str(tools / f"llvm-ar{'.exe' if os.name == 'nt' else ''}"),
    }
    packages = [part for crate in CRATES for part in ("-p", crate)]
    command = ["cargo", "test", "--no-run", "--target", TARGET, "--message-format", "json", *packages]
    told = subprocess.run(command, cwd=ROOT, env=env, stdout=subprocess.PIPE, text=True, encoding="utf-8", check=True)
    said = [json.loads(line) for line in told.stdout.splitlines() if line.startswith("{")]
    return [Path(m["executable"]) for m in said if m.get("executable") and m["profile"]["test"]]


def main() -> None:
    """Build the tests, run each program on the emulator, and fail when one does."""
    phone = sys.argv[1] if len(sys.argv) > 1 else ""
    if not phone.startswith("emulator-"):
        raise SystemExit("name an emulator: a real phone may be plugged in too")
    adb, failed = ["adb", "-s", phone], []
    subprocess.run([*adb, "shell", f"rm -rf {THERE}; mkdir -p {THERE}/tmp"], check=True)
    try:
        for program in built():
            subprocess.run([*adb, "push", str(program), f"{THERE}/tests"], check=True, stdout=subprocess.DEVNULL)
            run = f"cd {THERE} && chmod 755 tests && TMPDIR={THERE}/tmp HOME={THERE} ./tests"
            if subprocess.run([*adb, "shell", run], check=False).returncode:
                failed.append(program.name)
    finally:
        subprocess.run([*adb, "shell", f"rm -rf {THERE}"], check=False)
    if failed:
        raise SystemExit(f"failed on Android: {failed}")
    print("the tests pass on Android")


if __name__ == "__main__":
    main()
