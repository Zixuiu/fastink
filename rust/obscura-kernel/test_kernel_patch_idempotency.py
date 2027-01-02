#!/usr/bin/env python3
"""Self-test: kernel_patch.py must be idempotent on an already-patched tree.

Copies an upstream Obscura source tree into a temp directory, runs
kernel_patch.py twice, and checks that:

  1. the first run succeeds;
  2. the second run also succeeds (exit code 0);
  3. the second run is a no-op: every file keeps the same sha256;
  4. the second run reports no new `patched ...` / `installed ...` / `FAIL` lines.

Only the Python patch layer is exercised — nothing is compiled, so this is safe
to run on the permanent machine.

Usage:
    python3 rust/obscura-kernel/test_kernel_patch_idempotency.py [--src DIR]

Without --src the script clones the upstream repository at a pinned commit
(override with --ref). With --src it copies that local checkout instead.
"""

import argparse
import hashlib
import os
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
PATCHER = os.path.join(HERE, "kernel_patch.py")
UPSTREAM_URL = "https://github.com/h4ckf0r0day/obscura.git"
UPSTREAM_REF = "5bafa46a8b52a0f55f7bc8b6fc79463decd2dfdd"
SKIP_DIRS = {".git", "target", "node_modules"}


def tree_hashes(root):
    digests = {}
    for base, dirs, files in os.walk(root):
        dirs[:] = [d for d in dirs if d not in SKIP_DIRS]
        for name in files:
            path = os.path.join(base, name)
            rel = os.path.relpath(path, root)
            h = hashlib.sha256()
            with open(path, "rb") as fh:
                for chunk in iter(lambda: fh.read(1 << 20), b""):
                    h.update(chunk)
            digests[rel] = h.hexdigest()
    return digests


def copy_source(src, dst):
    shutil.copytree(src, dst, ignore=shutil.ignore_patterns(*SKIP_DIRS))


def run_patch(root):
    proc = subprocess.run(
        [sys.executable, PATCHER, root],
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )
    return proc.returncode, proc.stdout


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--src", help="local upstream Obscura checkout to copy")
    parser.add_argument("--ref", default=UPSTREAM_REF, help="upstream commit to clone")
    parser.add_argument("--keep", action="store_true", help="keep the temp directory")
    args = parser.parse_args()

    workdir = tempfile.mkdtemp(prefix="kernel-patch-idempotency-")
    try:
        src = args.src
        if not src:
            src = os.path.join(workdir, "upstream")
            clone = subprocess.run(
                ["git", "clone", "-q", UPSTREAM_URL, src],
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
                text=True,
            )
            if clone.returncode != 0:
                print("FAIL upstream clone:", clone.stdout.strip())
                return 1
            checkout = subprocess.run(
                ["git", "-C", src, "checkout", "-q", args.ref],
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
                text=True,
            )
            if checkout.returncode != 0:
                print(f"FAIL checkout {args.ref}:", checkout.stdout.strip())
                return 1

        tree = os.path.join(workdir, "obscura")
        copy_source(src, tree)

        rc1, out1 = run_patch(tree)
        if rc1 != 0:
            print("FAIL first run exit code", rc1)
            print(out1[-4000:])
            return 1
        print(f"PASS first run (patched files: {sum(1 for l in out1.splitlines() if l.startswith('patched '))})")

        before = tree_hashes(tree)
        rc2, out2 = run_patch(tree)
        if rc2 != 0:
            print("FAIL second run exit code", rc2)
            print(out2[-4000:])
            return 1
        after = tree_hashes(tree)

        if before != after:
            changed = sorted(k for k in set(before) | set(after) if before.get(k) != after.get(k))
            print("FAIL second run changed files:")
            for rel in changed[:20]:
                print("  -", rel)
            return 1

        stray = [
            line for line in out2.splitlines()
            if line.strip()
            and not line.startswith("already patched")
            and line.strip() != "done"
        ]
        if stray:
            print("FAIL second run was not a no-op:")
            for line in stray[:20]:
                print("  -", line)
            return 1

        print(f"PASS second run is a no-op ({len(before)} files unchanged)")
        print("PASS kernel_patch idempotency")
        return 0
    finally:
        if args.keep:
            print("kept:", workdir)
        else:
            shutil.rmtree(workdir, ignore_errors=True)


if __name__ == "__main__":
    sys.exit(main())
