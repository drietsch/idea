#!/usr/bin/env python3
"""Verify and install a versioned IDEA Grafeo seed without retraining.

No third-party packages, network calls, database modifications or overwrites.
Usage: python3 restore.py MANIFEST.json NEW_DATA_DIRECTORY
"""
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import shutil
import stat
import sys
import tempfile
import zipfile


def digest(path):
    h = hashlib.sha256()
    with Path(path).open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def validate_file(path, spec):
    if path.stat().st_size != spec["bytes"] or digest(path) != spec["sha256"]:
        raise ValueError(f"Bad size or SHA-256: {path.name}")


def safe_name(name):
    p = PurePosixPath(name)
    if not name or p.is_absolute() or "\\" in name or any(x in (".", "..") for x in p.parts):
        raise ValueError(f"Unsafe manifest path: {name}")
    if p.as_posix() != name:
        raise ValueError(f"Noncanonical manifest path: {name}")
    return p


def local_file(parent, name):
    p = safe_name(name)
    if len(p.parts) != 1:
        raise ValueError("Archive part filenames must be local basenames")
    return parent / name


def restore(manifest_path, destination):
    manifest_path = Path(manifest_path).resolve()
    destination = Path(destination).absolute()
    if destination.exists() or destination.is_symlink():
        raise FileExistsError(f"Refusing to overwrite: {destination}")
    if not destination.parent.is_dir():
        raise FileNotFoundError("Destination parent directory must exist")
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    if manifest["schema"] != "idea-public-grafeo-snapshot-v1":
        raise ValueError("Unknown snapshot format")
    specs = {}
    for spec in manifest["files"]:
        name = spec["path"]
        safe_name(name)
        if name in specs:
            raise ValueError("Duplicate manifest path")
        specs[name] = spec
    archive_spec = manifest["archive"]
    archive = local_file(manifest_path.parent, archive_spec["file"])
    with tempfile.TemporaryDirectory(prefix=".idea-restore-", dir=destination.parent) as tmp:
        tmp = Path(tmp)
        if not archive.is_file():
            parts = archive_spec.get("parts")
            if not parts:
                raise FileNotFoundError(f"Missing archive: {archive.name}")
            archive = tmp / archive.name
            with archive.open("xb") as out:
                for part in parts:
                    source = local_file(manifest_path.parent, part["file"])
                    validate_file(source, part)
                    with source.open("rb") as f:
                        shutil.copyfileobj(f, out)
        validate_file(archive, archive_spec)
        data = tmp / "extracted"
        data.mkdir()
        with zipfile.ZipFile(archive) as z:
            seen = set()
            for item in z.infolist():
                name = item.filename
                p = safe_name(name)
                mode = item.external_attr >> 16
                if item.is_dir() or stat.S_ISLNK(mode) or name in seen or name not in specs:
                    raise ValueError("Unexpected, duplicate or non-file member: " + name)
                if item.file_size != specs[name]["bytes"]:
                    raise ValueError("Archive size differs from manifest: " + name)
                output = data.joinpath(*p.parts)
                output.parent.mkdir(parents=True, exist_ok=True)
                with z.open(item) as f, output.open("xb") as out:
                    shutil.copyfileobj(f, out)
                validate_file(output, specs[name])
                seen.add(name)
            if seen != set(specs):
                raise ValueError("Archive inventory mismatch")
        if destination.exists() or destination.is_symlink():
            raise FileExistsError("Destination appeared during restore")
        os.rename(data, destination)
    print(f"Restored {len(specs)} verified files into {destination}")
    print(f"IDEA graph: {destination / 'idea.grafeo'}")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    restore(sys.argv[1], sys.argv[2])
