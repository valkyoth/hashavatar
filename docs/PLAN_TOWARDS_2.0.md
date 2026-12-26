# Hashavatar 2.0.0 Release Plan

## Scope

One final stabilization checkpoint precedes the stable release. Do not
add new artwork, providers, features or architectural changes during this
checkpoint. Earlier planning is retained in the [archive](archive/PLAN_TOWARDS_2.0.md).

## Stabilization

- Freeze the [public API](api/), dependency direction, defaults, catalog,
  namespace, schema, asset keys, CPU pixels, SVG and layout decisions.
- Verify isolated Cargo feature profiles and public type interoperability.
  Compile examples against the six packaged crates, not only workspace paths.
- Verify caller storage and normal, failed and interrupted output contracts.
  Run the [catalog matrix](CATALOG_CONTRACT.md#verification), codec round
  trips, cross-target fingerprints and [native comparisons](GPU_CONTRACT.md).
- Record deployment limits, migration steps and performance measurements.
  Review the [security controls](SECURITY_CONTROLS.md), dependencies, notices,
  proof results, archive reproducibility and SBOMs.
- Confirm website integration, default GitHub CodeQL, CI and independent
  review of the exact implementation commit. Resolve any blockers before
  promotion. Verify any corrective change again.

## Stable Release

All six crates move together. Follow the [release procedure](RELEASE.md)
to set the stable versions, regenerate final archives, test those archives,
verify evidence and publish dependencies before their consumers.
A development commit is not a publication approval. Do not reuse package
checksums across a version change.

Deferred: new subjects, intentional artwork revisions, JPEG XL, arbitrary
scene authoring and third-party plugin execution.
