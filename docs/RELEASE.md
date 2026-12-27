# Releasing Hashavatar 2.0.0

All six packages follow **one version**. The [release plan](../release-crates.toml)
is authoritative for that version, upload decisions and dependency order.
The publisher requires Python 3.11 or newer. Use the pinned Rust toolchain.

## Before approval

Use a named implementation commit, not a tag or registry upload. Test the
website against that checkout and confirm GitHub CI, default CodeQL and
external review on the same revision. Repeat any affected checks after edits.
Do not commit temporary review input.

```sh
scripts/release_crates.py --check
scripts/release_crates.py --dry-run
scripts/release_crates.py --status
scripts/release_crates.py --prepare-only
```

- `--check` validates the workspace, shared version and dependency order.
- `--dry-run` prints the plan; it does not contact the registry or run Cargo publish.
- `--status` checks registry versions and ownership without uploading. This is
  not an archive checksum comparison.
- `--prepare-only` runs local gates and packages the clean workspace offline.
  Fetch locked dependencies first. Only preparation and plan display accept
  `--skip-checks`; real publishing cannot bypass verification.

## Stable promotion

1. After approval, set every manifest, internal dependency requirement,
   fuzz dependency and release-plan version to `2.0.0`. Refresh both lockfiles.
   Set all six release-plan entries to `publish = true`. The companions are
   first publications (`initial`); the facade is an update (`code`).
2. Review [notes](../release-notes/RELEASE_NOTES_2.0.0.md), README examples,
   licenses and the [crate matrix](CRATE_VERSION_MATRIX.md). Commit, repeat
   [verification](VERIFICATION.md) including extended tests, and run
   `scripts/stable_release_gate.sh release`. Rebuild archives and SBOMs for
   this version. Never carry checksums across a version change.
3. Confirm downstream tests, independent review and GitHub results on the
   promoted revision. Record the permanent PASS evidence using the
   [report format](../security/pentest/README.md) in the
   [consolidated report](../security/pentest/v2.0.0.md), preserving its
   checkpoint history. Its reviewed range must end at the full
   reviewed SHA. The publisher accepts HEAD or its immediate parent when
   the only subsequent change is that report. Check CI again.
4. Only with explicit release approval, create a signed annotated `v2.0.0`
   tag at clean HEAD. Verify the tag and push it. Configure Cargo registry
   credentials separately. Run the following from the signed checkout:

```sh
scripts/release_crates.py --version 2.0.0 --status
scripts/release_crates.py --version 2.0.0 --require-tag
```

Confirm by entering the exact version. `--yes` skips only that prompt.
The script refuses nonstable versions, dirty trees, missing evidence,
unverified tags and inconsistent plans. CI and downstream approval remain
operator responsibilities.

## Upload and recovery

Order: `hashavatar-core`, `hashavatar-formats`, `hashavatar-heapless`,
`hashavatar-schema`, `hashavatar-gpu`, then `hashavatar`. Check registry
owners against the facade owners. Run a Cargo publish dry run for each
new upload after its dependencies are indexed. Compare the registry
checksum with a fresh local archive before proceeding.

After each first publication, the full set of users and teams must match
the owners of `hashavatar`. A mismatch stops the sequence. The new crate
is already published. Reconcile its owners on crates.io, confirm the match
with `--status`, then rerun from the same signed checkout. The script
verifies the existing archive instead of uploading it again.

Allow at least 120 seconds between uploads and 660 seconds between new
package registrations. Only explicit rate limits trigger bounded upload
retries. On an interruption, inspect `--status` and rerun from the same
signed checkout. Already published versions must match local checksums.
`--start-at hashavatar-schema`, for example, cannot skip a missing predecessor.
Stop and investigate any ownership, yanking or checksum discrepancy.
After completion, test installation from the registry without path overrides.
