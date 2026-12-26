#!/usr/bin/env python3
"""Validate and publish Hashavatar workspace crates in dependency order."""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

import registry_sequence
import registry_transport

try:
    import tomllib
except ModuleNotFoundError:  # pragma: no cover - release host guard.
    print("Python 3.11+ is required because this script uses tomllib.", file=sys.stderr)
    raise


ROOT = Path(__file__).resolve().parents[1]
DEFAULT_PLAN = ROOT / "release-crates.toml"
CHANGE_KINDS = ("initial", "code", "bugfix", "dependency", "metadata", "unchanged")
SEMVER = re.compile(
    r"^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)"
    r"(?:-([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?"
    r"(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$"
)


def run(command: list[str], *, dry_run: bool) -> None:
    print(f"+ {' '.join(command)}", flush=True)
    if not dry_run:
        subprocess.run(command, cwd=ROOT, check=True)


def capture(command: list[str]) -> str:
    return subprocess.check_output(command, cwd=ROOT, text=True).strip()


def validate_version(version: object, *, field: str) -> str:
    if not isinstance(version, str) or SEMVER.fullmatch(version) is None:
        raise RuntimeError(f"{field} must be a complete SemVer version")
    return version


def is_prerelease(version: str) -> bool:
    match = SEMVER.fullmatch(version)
    if match is None:
        raise RuntimeError(f"invalid SemVer version: {version}")
    return match.group(4) is not None


def cargo_metadata() -> dict:
    return json.loads(capture(["cargo", "metadata", "--locked", "--format-version", "1", "--no-deps"]))


def workspace_packages(metadata: dict) -> dict[str, dict]:
    workspace_ids = set(metadata["workspace_members"])
    return {
        package["name"]: package
        for package in metadata["packages"]
        if package["id"] in workspace_ids
    }


def load_release_plan() -> dict:
    with DEFAULT_PLAN.open("rb") as handle:
        raw = tomllib.load(handle)
    release = raw.get("release", {})
    crates = raw.get("crates", {})
    version = validate_version(release.get("version"), field="release.version")
    order = release.get("publish_order")
    if not isinstance(order, list) or not order or not all(isinstance(item, str) for item in order):
        raise RuntimeError("release.publish_order must be a non-empty string list")
    if len(order) != len(set(order)):
        raise RuntimeError("release.publish_order contains duplicate package names")
    if not isinstance(crates, dict) or set(crates) != set(order):
        raise RuntimeError("release plan crates must exactly match release.publish_order")

    prerelease = is_prerelease(version)
    for package_name, entry in crates.items():
        validate_plan_entry(package_name, entry, prerelease=prerelease)
    return {"version": version, "publish_order": tuple(order), "crates": crates}


def validate_plan_entry(package_name: str, entry: object, *, prerelease: bool) -> None:
    if not isinstance(entry, dict):
        raise RuntimeError(f"{package_name} release entry must be a table")
    previous = validate_version(entry.get("previous_version"), field=f"{package_name}.previous_version")
    version = validate_version(entry.get("version"), field=f"{package_name}.version")
    change = entry.get("change")
    publish = entry.get("publish")
    reason = entry.get("reason")
    if change not in CHANGE_KINDS:
        raise RuntimeError(f"{package_name} has invalid change kind {change!r}")
    if not isinstance(publish, bool):
        raise RuntimeError(f"{package_name}.publish must be true or false")
    if not isinstance(reason, str) or not reason.strip():
        raise RuntimeError(f"{package_name}.reason must explain the release decision")

    if change == "initial" and previous != "0.0.0":
        raise RuntimeError(f"{package_name}: first publication must start at 0.0.0")
    if change != "unchanged" and tuple(map(int, SEMVER.fullmatch(version).groups()[:3])) < tuple(
        map(int, SEMVER.fullmatch(previous).groups()[:3])
    ):
        raise RuntimeError(f"{package_name}: cannot decrease a version")
    if change == "unchanged":
        if version != previous:
            raise RuntimeError(f"{package_name} is unchanged but its version changed")
        if publish:
            raise RuntimeError(f"{package_name} is unchanged but publish is true")
    elif version == previous:
        raise RuntimeError(f"{package_name} changed but its version did not")

    if prerelease and publish:
        raise RuntimeError(
            f"{package_name} enables crates.io publication for a prerelease; "
            "Hashavatar prereleases are commit-only milestones"
        )
    if not prerelease and change != "unchanged" and not publish:
        raise RuntimeError(f"{package_name} changed for a stable release but publish is false")


def verify_workspace(packages: dict[str, dict], plan: dict) -> None:
    order = plan["publish_order"]
    if set(packages) != set(order):
        raise RuntimeError(
            "release plan is not in sync with workspace packages: "
            f"workspace={tuple(sorted(packages))}, plan={tuple(sorted(order))}"
        )

    if "version" in plan and any(
        entry["version"] != plan["version"] for entry in plan["crates"].values()
    ):
        raise RuntimeError("all Hashavatar crates must share the release version")
    positions = {name: index for index, name in enumerate(order)}
    for name in order:
        package = packages[name]
        expected = plan["crates"][name]["version"]
        if package["version"] != expected:
            raise RuntimeError(f"{name} is version {package['version']}, expected {expected}")
        if package.get("publish") == [] and plan["crates"][name]["publish"]:
            raise RuntimeError(f"{name} is marked publish = false in Cargo metadata")

        for dependency in package["dependencies"]:
            dependency_name = dependency["name"]
            if dependency_name not in positions:
                continue
            if "req" in dependency and dependency["req"].lstrip("^=") != plan["crates"][dependency_name]["version"]:
                raise RuntimeError(f"{name}: inconsistent version of {dependency_name}")
            if dependency.get("kind") != "dev" and positions[dependency_name] >= positions[name]:
                raise RuntimeError(
                    f"publish order places dependency {dependency_name} after {name}"
                )


def require_clean_tree() -> None:
    status = capture(["git", "status", "--porcelain"])
    if status:
        raise RuntimeError(f"refusing release operation from a dirty worktree:\n{status}")


def verify_no_scratch_pentest() -> None:
    if (ROOT / "PENTEST.md").exists():
        raise RuntimeError("root PENTEST.md is temporary input and must be removed")


def verify_pentest_report(version: str) -> None:
    validate_version(version, field="report version")
    report = ROOT / "security" / "pentest" / f"v{version}.md"
    if not report.is_file():
        raise RuntimeError(f"missing permanent pentest report: {report.relative_to(ROOT)}")
    content = report.read_text(encoding="utf-8")
    for field in (
        "Status: PASS",
        "Reviewed-Range: ",
        "Reviewed-Commit: ",
        "Tester: ",
        "Scope: ",
        "Date: ",
    ):
        if not any(line.startswith(field) for line in content.splitlines()):
            raise RuntimeError(f"{report.relative_to(ROOT)} is missing {field.strip()}")

    headers = dict(line.split(": ", 1) for line in content.split("\n\n", 1)[0].splitlines() if ": " in line)
    reviewed = headers.get("Reviewed-Commit", "")
    if headers.get("Status") != "PASS" or not re.fullmatch("[0-9a-f]{40}", reviewed):
        raise RuntimeError("expected PASS and a complete reviewed commit")
    if not headers.get("Reviewed-Range", "").endswith(".." + reviewed):
        raise RuntimeError("review range does not end at the reviewed commit")
    if reviewed != capture(["git", "rev-parse", "HEAD"]):
        changes = capture(["git", "diff", "--name-only", reviewed, "HEAD"]).splitlines()
        if reviewed != capture(["git", "rev-parse", "HEAD^"]) or changes != [report.relative_to(ROOT).as_posix()]:
            raise RuntimeError("only a report-only commit may follow the reviewed commit")


def verify_tag_at_head(version: str) -> None:
    tag = f"v{version}"
    head = capture(["git", "rev-parse", "HEAD"])
    result = subprocess.run(
        ["git", "rev-parse", "-q", "--verify", f"refs/tags/{tag}^{{commit}}"],
        cwd=ROOT,
        check=False,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
        text=True,
    )
    if result.returncode != 0:
        raise RuntimeError(f"release tag {tag} does not exist")
    tagged = result.stdout.strip()
    if tagged != head:
        raise RuntimeError(f"HEAD {head} is not the commit tagged by {tag} ({tagged})")

    run(["git", "verify-tag", f"refs/tags/{tag}"], dry_run=False)


def publish_plan(plan: dict) -> tuple[str, ...]:
    return tuple(
        name for name in plan["publish_order"] if plan["crates"][name]["publish"]
    )


def run_preflight(*, stable: bool, dry_run: bool) -> None:
    mode = "release" if stable else "check"
    run(["scripts/stable_release_gate.sh", mode], dry_run=dry_run)


def publish_checked(package: str, plan: dict) -> str:
    # As in base64-ng, dry-run each dependent after its predecessors are indexed.
    require_clean_tree()
    verify_tag_at_head(plan["version"])
    command = ["cargo", "publish", "--locked", "--registry", "crates-io", "-p", package]
    run(command + ["--dry-run"], dry_run=False)
    checksum = registry_sequence.package_checksum(package, plan["crates"][package]["version"])
    require_clean_tree()
    verify_tag_at_head(plan["version"])
    registry_transport.upload(command, ROOT)
    return checksum


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Validate or publish Hashavatar workspace crates in dependency order."
    )
    parser.add_argument("--version", dest="expected_version", metavar="VERSION",
                        help="require the release plan to match this version")
    parser.add_argument("--start-at", default=None)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="validate workspace and release plan offline")
    mode.add_argument("--status", action="store_true", help="check registry owners and versions without uploading")
    mode.add_argument("--prepare-only", action="store_true", help="test and package all crates locally")
    mode.add_argument("--dry-run", action="store_true", help="print the ordered release without uploading")
    parser.add_argument("--skip-checks", action="store_true")
    parser.add_argument("--require-tag", action="store_true")
    parser.add_argument("--yes", action="store_true")
    args = parser.parse_args()

    if args.skip_checks and not (args.prepare_only or args.dry_run):
        parser.error("--skip-checks is only allowed in non-publishing mode")
    if args.start_at and (args.prepare_only or args.check):
        parser.error("--start-at applies only to the release sequence")
    plan = load_release_plan()
    version = plan["version"]
    if args.expected_version is not None and args.expected_version != version:
        raise RuntimeError(
            f"--version {args.expected_version} does not match release plan {version}"
        )
    packages = workspace_packages(cargo_metadata())
    verify_workspace(packages, plan)
    verify_no_scratch_pentest()

    if args.check:
        print(f"release plan {version}: workspace versions and order are valid")
        return 0

    order = plan["publish_order"]
    selected = publish_plan(plan)
    steps = selected or order
    if args.start_at:
        if args.start_at not in steps:
            raise RuntimeError(f"unknown package for --start-at: {args.start_at}")
        steps = steps[steps.index(args.start_at):]
    if args.status:
        registry_sequence.sequence(plan, selected or order, steps, None, status=True)
        return 0
    if args.dry_run:
        for name in order:
            action = "verify existing" if name not in steps else "publish" if name in selected else "prepare only"
            print(f"[dry-run] {action}: {name} {version}")
        return 0

    prerelease = is_prerelease(version)
    if not args.prepare_only:
        if prerelease or not selected:
            raise RuntimeError("publication disabled for this release plan")
        if not args.require_tag:
            raise RuntimeError("stable publication requires explicit --require-tag")
        verify_pentest_report(version)
        verify_tag_at_head(version)
    require_clean_tree()
    if not args.skip_checks:
        run_preflight(stable=not prerelease, dry_run=False)
    run(["cargo", "package", "--workspace", "--offline", "--locked"], dry_run=False)
    if args.prepare_only:
        print("Release preparation completed; nothing was uploaded.")
        return 0

    require_clean_tree()
    print("Publish sequence:", ", ".join(steps))
    if not args.yes and input("Type the stable release version to publish: ") != version:
        raise RuntimeError("version confirmation did not match")
    registry_sequence.sequence(plan, selected, steps, lambda name: publish_checked(name, plan))
    print("Stable crates.io publish sequence completed.")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (RuntimeError, ValueError, OSError, subprocess.CalledProcessError) as error:
        print(f"release error: {error}", file=sys.stderr)
        raise SystemExit(1) from error
