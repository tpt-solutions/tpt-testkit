#!/usr/bin/env python3
"""Keeps Unicode suite manifests in step with upstream releases.

Usage:
    bump_suite.py latest
        Prints the newest Unicode version published under https://www.unicode.org/Public/.
    bump_suite.py bump <manifest.json> <version> [--dry-run]
        Moves a manifest to <version>. Each file URL that names the old version is rewritten,
        every file is downloaded over HTTPS, and its SHA-256 is recorded. The manifest is written
        only after every download succeeds, so a failed run leaves the file as it was.

--dry-run prints the new URLs and downloads nothing.

Only Unicode manifests can be bumped this way. The ICC registry does not version its directory
listing, so those manifests are edited by hand.
"""

import argparse
import hashlib
import json
import os
import pathlib
import re
import sys
import urllib.request

PUBLIC_INDEX = "https://www.unicode.org/Public/"
TIMEOUT_SECONDS = 300


def fetch(url: str) -> bytes:
    if not url.startswith("https://"):
        raise ValueError(f"refusing to fetch non-HTTPS url {url}")
    with urllib.request.urlopen(url, timeout=TIMEOUT_SECONDS) as response:
        return response.read()


def latest_unicode_version() -> str:
    listing = fetch(PUBLIC_INDEX).decode("utf-8", errors="replace")
    versions = re.findall(r'href="(\d+\.\d+\.\d+)/"', listing)
    if not versions:
        raise RuntimeError(f"no version directories found at {PUBLIC_INDEX}")
    return max(versions, key=lambda v: tuple(int(part) for part in v.split(".")))


def bump(manifest_path: pathlib.Path, new_version: str, dry_run: bool) -> int:
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    old_version = manifest["version"]
    name = manifest["name"]
    if old_version == new_version:
        print(f"{name} is already at {new_version}")
        return 0
    for entry in manifest["files"]:
        # Only the path segment is replaced, so the rest of the URL is left alone.
        entry["url"] = entry["url"].replace(f"/{old_version}/", f"/{new_version}/")
        if f"/{new_version}/" not in entry["url"]:
            raise RuntimeError(f"{entry['path']}: URL does not contain version {old_version}")
    if dry_run:
        for entry in manifest["files"]:
            print(f"{name} {entry['path']}: {entry['url']}")
        return 0
    for entry in manifest["files"]:
        data = fetch(entry["url"])
        entry["sha256"] = hashlib.sha256(data).hexdigest()
        print(f"{name} {entry['path']}: {len(data)} bytes, sha256 {entry['sha256']}")
    manifest["version"] = new_version
    text = json.dumps(manifest, indent=2, ensure_ascii=False) + "\n"
    tmp = manifest_path.with_suffix(manifest_path.suffix + ".tmp")
    tmp.write_text(text, encoding="utf-8")
    os.replace(tmp, manifest_path)
    print(f"{name}: {old_version} -> {new_version}")
    return 0


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("latest")
    bump_cmd = commands.add_parser("bump")
    bump_cmd.add_argument("manifest", type=pathlib.Path)
    bump_cmd.add_argument("version")
    bump_cmd.add_argument("--dry-run", action="store_true")
    args = parser.parse_args(argv)
    if args.command == "latest":
        print(latest_unicode_version())
        return 0
    return bump(args.manifest, args.version, args.dry_run)


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except (OSError, ValueError, RuntimeError, KeyError) as error:
        print(f"error: {error}", file=sys.stderr)
        sys.exit(2)
