#!/usr/bin/env python3
"""Adds a package to the update source and signs it.

Usage: publish.py <package.deb> <checkout of the "packages" branch> <gpg home with the signing key>
Then commit and push that checkout. The signing key must never be in this repository.
"""
import gzip, hashlib, pathlib, shutil, subprocess, sys
from email.utils import formatdate

deb, repo, gpg = map(pathlib.Path, sys.argv[1:4])
suite = repo / "dists/stable"
binary = suite / "main/binary-amd64"
binary.mkdir(parents=True, exist_ok=True)
(repo / "pool").mkdir(exist_ok=True)
if (repo / "pool" / deb.name).exists():
    sys.exit(f"{deb.name} is already published. A new package needs a new version number.")
shutil.copy(deb, repo / "pool" / deb.name)

entries = []
for path in sorted((repo / "pool").glob("*.deb")):
    data = path.read_bytes()
    control = subprocess.run(["dpkg-deb", "--field", path], check=True, capture_output=True, text=True).stdout.strip()
    entries.append(f"{control}\nFilename: pool/{path.name}\nSize: {len(data)}\nSHA256: {hashlib.sha256(data).hexdigest()}\n")
text = "\n".join(entries).encode()

sums = []
for name, data in (("Packages", text), ("Packages.gz", gzip.compress(text, mtime=0))):
    digest = hashlib.sha256(data).hexdigest()
    (binary / name).write_bytes(data)
    # Named by content, so a download never mixes an old list with a new signature. Old ones may stay.
    by_hash = binary / "by-hash/SHA256" / digest
    by_hash.parent.mkdir(parents=True, exist_ok=True)
    by_hash.write_bytes(data)
    sums.append(f" {digest} {len(data)} main/binary-amd64/{name}")

(suite / "Release").write_text("\n".join([
    "Origin: Powertide", "Label: Powertide", "Suite: stable", "Codename: stable", f"Date: {formatdate(usegmt=True)}",
    "Architectures: amd64", "Components: main", "Acquire-By-Hash: yes", "SHA256:", *sums]) + "\n")
subprocess.run(["gpg", "--homedir", gpg, "--batch", "--yes", "--digest-algo", "SHA512", "--clearsign",
                "--output", suite / "InRelease", suite / "Release"], check=True)
print("Signed", ", ".join(p.name for p in sorted((repo / "pool").glob("*.deb"))))
