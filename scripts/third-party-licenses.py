#!/usr/bin/env python3
"""Regenerates the crate table in docs/third-party-licenses.md.

The table lists every crate the shipped binary links, with the license its
manifest declares. It is worked out from `cargo metadata`, once per release
target, so a crate that only one platform pulls in is listed with that platform:
the walk starts at the application's binary crate and follows normal
dependencies only, which leaves out what is used solely to build (build
dependencies) or to test (dev dependencies). The workspace's own crates are the
application itself and are left out as well.

Only the part of the file between the two marker comments is rewritten; the
prose around it, and the components that are not crates, are written by hand.

    python3 scripts/third-party-licenses.py          # rewrite the table
    python3 scripts/third-party-licenses.py --check  # exit 1 if it is stale

Needs nothing beyond Python 3 and cargo. Run it after Cargo.lock changes.
"""

import argparse
import json
import subprocess
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOC = ROOT / "docs" / "third-party-licenses.md"
START = "<!-- third-party-crates:start -->"
END = "<!-- third-party-crates:end -->"

# The six targets the release workflow builds, and the platform each counts as.
TARGETS = {
    "x86_64-unknown-linux-gnu": "Linux",
    "aarch64-unknown-linux-gnu": "Linux",
    "x86_64-pc-windows-msvc": "Windows",
    "aarch64-pc-windows-msvc": "Windows",
    "x86_64-apple-darwin": "macOS",
    "aarch64-apple-darwin": "macOS",
}
PLATFORMS = ["Linux", "Windows", "macOS"]


def metadata(target):
    """`cargo metadata` resolved for one target, as parsed JSON."""
    output = subprocess.run(
        [
            "cargo",
            "metadata",
            "--format-version",
            "1",
            "--locked",
            "--filter-platform",
            target,
        ],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    return json.loads(output)


def binary_root(meta):
    """Id of the workspace member that builds the application's executable."""
    members = set(meta["workspace_members"])
    roots = [
        package["id"]
        for package in meta["packages"]
        if package["id"] in members
        and any("bin" in target["kind"] for target in package["targets"])
    ]
    if len(roots) != 1:
        sys.exit(f"expected one binary crate in the workspace, found {len(roots)}")
    return roots[0]


def shipped(meta):
    """Ids of every package the binary links on this target."""
    nodes = {node["id"]: node for node in meta["resolve"]["nodes"]}
    seen, stack = set(), [binary_root(meta)]
    while stack:
        current = stack.pop()
        if current in seen:
            continue
        seen.add(current)
        for dep in nodes[current]["deps"]:
            # `kind` is null for a normal dependency, "build" or "dev" otherwise.
            if any(kind["kind"] is None for kind in dep["dep_kinds"]):
                stack.append(dep["pkg"])
    return seen - set(meta["workspace_members"])


def link(package):
    """Where a reader can find the crate and its license text."""
    if package.get("repository"):
        return package["repository"]
    source = package.get("source") or ""
    if source.startswith("registry+"):
        return f"https://crates.io/crates/{package['name']}"
    if source.startswith("git+"):
        # `git+https://host/repo?rev=…#commit`: the repository the crate came
        # from, which for a vendored crate is the repository vendoring it.
        return source[len("git+") :].split("?")[0].split("#")[0]
    return package.get("homepage") or ""


def license_of(package):
    """The declared license expression, in one spelling per meaning.

    The old `MIT/Apache-2.0` form becomes SPDX's `OR`, and the alternatives of
    a plain choice are sorted, so `MIT OR Apache-2.0` and `Apache-2.0 OR MIT`
    are counted as the one license they are. An expression with parentheses or
    an `AND` is left as written.
    """
    declared = package.get("license")
    if declared:
        expression = " ".join(declared.replace("/", " OR ").split())
        if "(" in expression or " AND " in expression:
            return expression
        return " OR ".join(sorted(expression.split(" OR ")))
    if package.get("license_file"):
        return "See the crate's license file"
    return "Not declared"


def table():
    """The generated Markdown, without the markers."""
    packages, where = {}, {}
    for target, platform in TARGETS.items():
        meta = metadata(target)
        by_id = {package["id"]: package for package in meta["packages"]}
        for package_id in shipped(meta):
            packages[package_id] = by_id[package_id]
            where.setdefault(package_id, set()).add(platform)

    rows = sorted(
        packages.values(),
        key=lambda package: (package["name"].lower(), package["version"]),
    )
    counts = Counter(license_of(package) for package in rows)

    lines = [
        f"{len(rows)} crates, by license:",
        "",
        "| License | Crates |",
        "| --- | ---: |",
    ]
    for license_name, count in sorted(counts.items(), key=lambda item: (-item[1], item[0])):
        lines.append(f"| {license_name} | {count} |")
    lines += [
        "",
        "| Crate | Version | License | Platforms |",
        "| --- | --- | --- | --- |",
    ]
    for package in rows:
        url = link(package)
        name = f"[{package['name']}]({url})" if url else package["name"]
        platforms = where[package["id"]]
        shown = (
            "all"
            if platforms == set(PLATFORMS)
            else ", ".join(p for p in PLATFORMS if p in platforms)
        )
        lines.append(f"| {name} | {package['version']} | {license_of(package)} | {shown} |")
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--check",
        action="store_true",
        help="only report whether the table is current",
    )
    args = parser.parse_args()

    text = DOC.read_text(encoding="utf-8")
    head, start, rest = text.partition(START)
    _, end, tail = rest.partition(END)
    if not start or not end:
        sys.exit(f"{DOC.relative_to(ROOT)} has no {START} … {END} block")

    updated = f"{head}{START}\n{table()}\n{END}{tail}"
    if args.check:
        if updated != text:
            sys.exit(f"{DOC.relative_to(ROOT)} is stale; run {Path(__file__).name}")
        return
    DOC.write_text(updated, encoding="utf-8")


if __name__ == "__main__":
    main()
