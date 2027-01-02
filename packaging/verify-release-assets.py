import argparse
import hashlib
import json
import os
import re
import subprocess
from pathlib import Path


def release_checksums(tag):
    repository = os.environ.get("GH_REPO", "")
    if not re.fullmatch(r"[\w.-]+/[\w.-]+", repository):
        raise SystemExit("GH_REPO must identify the release repository")
    if not re.fullmatch(r"v\d+\.\d+\.\d+", tag):
        raise SystemExit("Invalid release tag")
    response = subprocess.run(
        ["gh", "api", f"repos/{repository}/releases/tags/{tag}"],
        check=True,
        capture_output=True,
        text=True,
    )
    release = json.loads(response.stdout)
    return {
        asset["name"]: asset["digest"][7:]
        for asset in release["assets"]
        if re.fullmatch(r"sha256:[a-f0-9]{64}", asset.get("digest") or "")
    }


def file_checksums(directory):
    entries = {}
    for line in (directory / "SHA256SUMS.txt").read_text(encoding="utf-8").splitlines():
        digest, name = line.split(maxsplit=1)
        entries[name.lstrip("*")] = digest.lower()
    return entries


def verify(directory, entries, names):
    for name in names:
        if Path(name).name != name or name not in entries:
            raise SystemExit(f"Missing checksum for {name}")
        digest = hashlib.sha256()
        with (directory / name).open("rb") as source:
            for chunk in iter(lambda: source.read(1024 * 1024), b""):
                digest.update(chunk)
        if digest.hexdigest() != entries[name]:
            raise SystemExit(f"Checksum mismatch for {name}")
        print(f"Verified {name}")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--release")
    parser.add_argument("directory", type=Path)
    parser.add_argument("names", nargs="+")
    args = parser.parse_args()
    entries = release_checksums(args.release) if args.release else file_checksums(args.directory)
    verify(args.directory, entries, args.names)


if __name__ == "__main__":
    main()
