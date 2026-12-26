#!/usr/bin/env python3
"""Self-tests for the Hashavatar workspace release policy."""

from __future__ import annotations

import importlib.util
from unittest.mock import patch, call
import subprocess
import io
from contextlib import redirect_stdout, redirect_stderr
import registry_sequence as sequence
import registry_transport as transport
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts" / "release_crates.py"


def load_module():
    spec = importlib.util.spec_from_file_location("release_crates", SCRIPT)
    if spec is None or spec.loader is None:
        raise RuntimeError("could not load release_crates.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


release_crates = load_module()


def assert_fails(expected: str, function, *args, **kwargs) -> None:
    try:
        function(*args, **kwargs)
    except RuntimeError as error:
        if expected not in str(error):
            raise AssertionError(f"expected {expected!r} in {error!r}") from error
        return
    raise AssertionError("expected RuntimeError")


def entry(*, previous: str, version: str, change: str, publish: bool) -> dict:
    return {
        "previous_version": previous,
        "version": version,
        "change": change,
        "publish": publish,
        "reason": "test fixture",
    }


def package(name: str, version: str, dependencies: tuple[str, ...] = ()) -> dict:
    return {
        "name": name,
        "version": version,
        "publish": None,
        "dependencies": [{"name": dependency, "kind": None} for dependency in dependencies],
    }


def test_prerelease_detection() -> None:
    assert not release_crates.is_prerelease("2.0.0")
    assert release_crates.is_prerelease("2.0.0-alpha.1")
    assert release_crates.is_prerelease("2.0.0-rc.2")


def test_prerelease_publication_is_rejected() -> None:
    candidate = entry(
        previous="1.3.0", version="2.0.0-alpha.1", change="code", publish=True
    )
    assert_fails(
        "commit-only",
        release_crates.validate_plan_entry,
        "hashavatar",
        candidate,
        prerelease=True,
    )


def test_prerelease_changed_crate_can_remain_unpublished() -> None:
    candidate = entry(
        previous="1.3.0", version="2.0.0-alpha.1", change="code", publish=False
    )
    release_crates.validate_plan_entry(
        "hashavatar", candidate, prerelease=True
    )


def test_stable_changed_crate_must_be_published() -> None:
    candidate = entry(
        previous="2.0.0-rc.2", version="2.0.0", change="code", publish=False
    )
    assert_fails(
        "stable release",
        release_crates.validate_plan_entry,
        "hashavatar",
        candidate,
        prerelease=False,
    )


def test_unchanged_crate_cannot_be_published() -> None:
    candidate = entry(
        previous="0.1.0", version="0.1.0", change="unchanged", publish=True
    )
    assert_fails(
        "unchanged but publish is true",
        release_crates.validate_plan_entry,
        "hashavatar-core",
        candidate,
        prerelease=False,
    )


def test_dependency_order_is_enforced() -> None:
    packages = {
        "hashavatar": package("hashavatar", "2.0.0", ("hashavatar-core",)),
        "hashavatar-core": package("hashavatar-core", "1.0.0"),
    }
    plan = {
        "publish_order": ("hashavatar", "hashavatar-core"),
        "crates": {
            "hashavatar": {"version": "2.0.0", "publish": True},
            "hashavatar-core": {"version": "1.0.0", "publish": True},
        },
    }
    assert_fails(
        "dependency hashavatar-core after hashavatar",
        release_crates.verify_workspace,
        packages,
        plan,
    )


def test_current_release_plan_matches_workspace() -> None:
    plan = release_crates.load_release_plan()
    packages = release_crates.workspace_packages(release_crates.cargo_metadata())
    release_crates.verify_workspace(packages, plan)


def test_lockstep() -> None:
    plan = release_crates.load_release_plan()
    plan["crates"]["hashavatar-core"]["version"] = "2.0.9"
    packages = release_crates.workspace_packages(release_crates.cargo_metadata())
    assert_fails("share the release version", release_crates.verify_workspace, packages, plan)


def test_wrong_owner_and_yanked_versions_block_upload() -> None:
    row = {"crate": "hashavatar", "num": "2.0.0", "yanked": False}
    for yanked, owner in ((False, 99), (True, 1)):
        row["yanked"] = yanked
        with patch.object(sequence.registry, "owners", return_value={("user", owner)}):
            try:
                sequence.registry.confirmed("hashavatar", "2.0.0", {("user", 1)}, {"version": row})
            except ValueError:
                continue
            raise AssertionError("untrusted or yanked entry accepted")


def test_first_publication_requires_all_owners_before_continuing() -> None:
    first, second = "hashavatar-core", "hashavatar-formats"
    order = [first, second]
    version = "2.0.0"
    plan = {"crates": {name: {"change": "initial", "version": version} for name in order}}
    trusted = {("user", 1), ("team", 2)}
    owners = {"hashavatar": trusted, first: {("user", 1)}, second: trusted}
    published = []

    def lookup(path):
        for name in published:
            if path == f"{name}/{version}":
                return {"version": {"crate": name, "num": version, "yanked": False,
                                    "created_at": "2020-01-01T00:00:00Z"}}
        return None

    def upload(name):
        published.append(name)
        return name + "-checksum"

    with patch.object(sequence.registry, "lookup", side_effect=lookup), \
         patch.object(sequence.registry, "owners", side_effect=owners.__getitem__), \
         patch.object(sequence, "package_checksum", return_value=first + "-checksum") as checksum, \
         patch.object(transport, "wait_index") as wait, patch.object(transport.Pace, "wait"):
        for steps in (order, [second]):
            try:
                sequence.sequence(plan, order, steps, upload)
            except ValueError as exc:
                assert first in str(exc) and "owner" in str(exc)
            else:
                raise AssertionError("continued with incomplete companion ownership")
            assert published == [first]

        owners[first] = trusted
        sequence.sequence(plan, order, [second], upload)
        assert published == order
        checksum.assert_called_once_with(first, version)
        assert wait.call_args_list == [
            call(name, version, expected=name + "-checksum") for name in (first, first, second)
        ]


def test_resume_cannot_skip_a_missing_package() -> None:
    plan = release_crates.load_release_plan()
    order = plan["publish_order"]
    with patch.object(sequence.registry, "owners", return_value={("user", 1)}), \
         patch.object(sequence.registry, "inspect", return_value=None):
        try:
            sequence.reconcile(plan, order, order[1:])
        except ValueError as exc:
            assert "skip missing" in str(exc)
            return
        raise AssertionError("skipped unpublished dependency")


def test_resume_verifies_existing_and_new_checksums() -> None:
    plan = release_crates.load_release_plan()
    order = plan["publish_order"]
    existing = {n: {"created_at": "2020-01-01T00:00:00Z"} for n in order[:-1]}
    with patch.object(sequence, "reconcile", return_value=(set(), existing)), \
         patch.object(sequence.registry, "inspect", return_value=None), \
         patch.object(sequence, "package_checksum", return_value="previous"), \
         patch.object(transport, "wait_index") as wait:
        published = []
        def upload(name):
            published.append(name)
            return "new"
        sequence.sequence(plan, order, order[-1:], upload)
        assert published == ["hashavatar"]
        assert wait.call_args_list == [
            call(n, plan["version"], expected="previous" if n in existing else "new")
            for n in order
        ]


def test_index_rejects_mismatch_and_yank() -> None:
    for row in ('"cksum":"wrong","yanked":false', '"cksum":"ok","yanked":true'):
        data = '{"name":"hashavatar","vers":"2.0.0",' + row + '}'
        with patch.object(transport, "read", side_effect=lambda url, parse: parse([data])):
            try:
                transport.wait_index("hashavatar", "2.0.0", expected="ok")
            except ValueError:
                continue
            raise AssertionError("unexpected registry archive accepted")


def test_ambiguous_upload_is_not_retried() -> None:
    result = subprocess.CompletedProcess(["cargo"], 1, stderr="timeout after upload")
    with patch.object(transport.subprocess, "run", return_value=result) as invoke:
        try:
            transport.upload(["cargo"], ROOT)
        except subprocess.CalledProcessError:
            invoke.assert_called_once()
            return
        raise AssertionError("ambiguous response accepted")


def test_stable_upload_checks_tag_and_archive() -> None:
    plan = {"version": "2.0.0", "crates": {"hashavatar": {"version": "2.0.0"}}}
    command = ["cargo", "publish", "--locked", "--registry", "crates-io", "-p", "hashavatar"]
    events = []
    with patch.object(release_crates, "require_clean_tree", side_effect=lambda: events.append("clean")), \
         patch.object(release_crates, "verify_tag_at_head", side_effect=events.append), \
         patch.object(release_crates, "run", side_effect=lambda args, dry_run: events.append((args, dry_run))), \
         patch.object(sequence, "package_checksum", return_value="new") as checksum, \
         patch.object(transport, "upload", side_effect=lambda args, cwd: events.append((args, cwd))):
        assert release_crates.publish_checked("hashavatar", plan) == "new"
        checksum.assert_called_once_with("hashavatar", "2.0.0")
    assert events == ["clean", "2.0.0", (command + ["--dry-run"], False),
                      "clean", "2.0.0", (command, ROOT)]


def test_rate_limit_rechecks_registry_before_retry() -> None:
    plan = release_crates.load_release_plan()
    name = "hashavatar"
    row = {"created_at": "2020-01-01T00:00:00Z"}
    with patch.object(sequence, "reconcile", return_value=(set(), {})), \
         patch.object(sequence.registry, "inspect", side_effect=[None, row]), \
         patch.object(transport, "delay") as delay, \
         patch.object(sequence, "verify_existing") as verify, \
         patch.object(release_crates, "publish_checked", side_effect=transport.UploadLimited("300")) as publish:
        sequence.sequence(plan, [name], [name], publish)
        delay.assert_called_with(300, "hashavatar: crates.io rejected upload (429)")
        publish.assert_called_once_with(name)
        verify.assert_called_once_with(name, plan["version"])


def test_version_mismatch_stops_before_subprocesses() -> None:
    with patch("sys.argv", ["release_crates.py", "--version", "0.0.0", "--require-tag"]), \
         patch.object(subprocess, "run") as invoke:
        assert_fails("does not match release plan", release_crates.main)
        invoke.assert_not_called()


def test_tag_verification_uses_plan_with_or_without_version_check() -> None:
    plan = release_crates.load_release_plan()
    plan["version"] = "2.0.0"
    packages = []
    for name, entry in plan["crates"].items():
        entry.update(version="2.0.0", publish=True)
        packages.append(dict(package(name, "2.0.0"), id=name))
    metadata = {"workspace_members": plan["publish_order"], "packages": packages}
    for options in ([], ["--version", "2.0.0"]):
        with patch("sys.argv", ["release_crates.py", "--require-tag", *options]), \
             patch.object(release_crates, "load_release_plan", return_value=plan), \
             patch.object(release_crates, "cargo_metadata", return_value=metadata), \
             patch.object(release_crates, "verify_pentest_report") as report, \
             patch.object(release_crates, "capture", return_value="abc"), \
             patch.object(subprocess, "run", return_value=subprocess.CompletedProcess([], 0, "abc")), \
             patch.object(release_crates, "run", side_effect=RuntimeError("stop at tag")) as run:
            assert_fails("stop at tag", release_crates.main)
            report.assert_called_once_with("2.0.0")
            run.assert_called_once_with(["git", "verify-tag", "refs/tags/v2.0.0"], dry_run=False)


def test_candidate_never_publishes() -> None:
    if not release_crates.is_prerelease(release_crates.load_release_plan()["version"]):
        return
    with patch("sys.argv", ["release_crates.py", "--yes", "--require-tag"]), \
         patch.object(transport, "upload") as upload:
        assert_fails("publication disabled", release_crates.main)
        upload.assert_not_called()


def main() -> int:
    tests = sorted(
        (
            (name, value)
            for name, value in globals().items()
            if name.startswith("test_") and callable(value)
        ),
        key=lambda item: item[0],
    )
    for _, test in tests:
        with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()):
            test()
    print(f"release script tests: {len(tests)} passed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
