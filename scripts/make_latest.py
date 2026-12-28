# -*- coding: utf-8 -*-
"""Generates latest.json + SHA256SUMS.txt for the GitHub Releases of the main avgD repository.

Usage:
  python scripts/make_latest.py --version 1.0.1 --tag v1.0.1 --artifacts-dir dist/artifacts \
      --notes-file dist/notes.md --out-dir dist
"""
import argparse, hashlib, io, json, os
from datetime import datetime, timezone

REPO = "vsevolodanhelis/avgD"


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--version", required=True)
    ap.add_argument("--tag", default="")
    ap.add_argument("--artifacts-dir", required=True)
    ap.add_argument("--notes-file", default="")
    ap.add_argument("--out-dir", required=True)
    ap.add_argument("--repo", default=REPO)
    args = ap.parse_args()
    version = args.version.lstrip("vV")
    tag = args.tag or ("v" + version)
    adir = args.artifacts_dir
    assets = {}
    files = {
        "setup": "AvgD-%s-setup.exe" % version,
        "msi": "AvgD-%s.msi" % version,
        "portable": "AvgD-%s-portable.zip" % version,
    }
    sums = []
    for kind, name in files.items():
        path = os.path.join(adir, name)
        if not os.path.isfile(path):
            print("missing artifact (skipped):", path)
            continue
        digest = sha256(path)
        size = os.path.getsize(path)
        assets[kind] = {
            "name": name,
            "url": "https://github.com/%s/releases/download/%s/%s" % (args.repo, tag, name),
            "sha256": digest,
            "size": size,
        }
        sums.append("%s  %s" % (digest, name))
    if not assets:
        raise SystemExit("no artifacts found in %s" % adir)
    notes = ""
    if args.notes_file and os.path.isfile(args.notes_file):
        notes = io.open(args.notes_file, encoding="utf-8").read().strip()
    manifest = {
        "schema": 1,
        "version": version,
        "tag": tag,
        "published_at": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "notes": notes,
        "html_url": "https://github.com/%s/releases/tag/%s" % (args.repo, tag),
        "assets": assets,
    }
    os.makedirs(args.out_dir, exist_ok=True)
    latest_path = os.path.join(args.out_dir, "latest.json")
    with io.open(latest_path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(manifest, f, ensure_ascii=False, indent=2)
        f.write("\n")
    sums_path = os.path.join(args.out_dir, "SHA256SUMS.txt")
    with io.open(sums_path, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(sums) + "\n")
    print("wrote", latest_path)
    for s in sums:
        print("  ", s)


if __name__ == "__main__":
    main()
