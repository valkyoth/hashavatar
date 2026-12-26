#!/usr/bin/env sh
set -eu

metadata="$(cargo metadata --no-deps --format-version 1)"
package_version() {
    package="$1"
    printf '%s' "$metadata" | python3 -c '
import json, sys
name = sys.argv[1]
data = json.load(sys.stdin)
print(next(package["version"] for package in data["packages"] if package["name"] == name))
' "$package"
}

facade_version="$(package_version hashavatar)"
toolchain_version="$(sed -n 's/^channel = "\([^"]*\)"/\1/p' rust-toolchain.toml | sed -n '1p')"

release_version="${facade_version%%-*}"
if [ "$release_version" != "2.0.0" ]; then
    echo "release metadata: expected the 2.0.0 release line" >&2
    exit 1
fi
scripts/release_crates.py --check
if [ "$toolchain_version" != "1.101.0" ]; then
    echo "release metadata: development toolchain must be 1.101.0" >&2
    exit 1
fi
if ! grep -q '^rust-version = "1.90"$' Cargo.toml; then
    echo "release metadata: workspace MSRV must remain Rust 1.90" >&2
    exit 1
fi
if ! grep -q '^resolver = "3"$' Cargo.toml; then
    echo "release metadata: workspace must use resolver 3" >&2
    exit 1
fi
if ! grep -q '^license = "MIT OR Apache-2.0"$' Cargo.toml; then
    echo "release metadata: workspace license must be MIT OR Apache-2.0" >&2
    exit 1
fi

for required_file in \
    CHANGELOG.md \
    Cargo.lock \
    Cargo.toml \
    LICENSE-APACHE \
    LICENSE-MIT \
    README.md \
    SECURITY.md \
    crates/hashavatar-core/Cargo.toml \
    crates/hashavatar-core/README.md \
    crates/hashavatar-formats/Cargo.toml \
    crates/hashavatar-formats/README.md \
    crates/hashavatar-heapless/Cargo.toml \
    crates/hashavatar-heapless/README.md \
    crates/hashavatar-schema/Cargo.toml \
    crates/hashavatar-schema/README.md \
    docs/SCHEMA_CONTRACT.md \
    docs/HEAPLESS_CONTRACT.md \
    deny.toml \
    docs/CONTRIBUTING.md \
    docs/CRATE_VERSION_MATRIX.md \
    docs/CURRENT_STATUS.md \
    docs/DEPENDENCIES.md \
    docs/KANI.md \
    docs/LAYERED_STYLE_CONTRACT.md \
    docs/MIGRATION_2.0.md \
    docs/PANIC_POLICY.md \
    docs/PIXEL_CONTRACT.md \
    docs/DIGEST_AND_DERIVATION_CONTRACT.md \
    docs/FAILURE_CONTRACT.md \
    docs/SVG_CONTRACT.md \
    docs/CANONICAL_EXECUTION.md \
    docs/CATALOG_CONTRACT.md \
    docs/PLAN_TOWARDS_2.0.md \
    docs/PROVENANCE.md \
    docs/README_POLICY.md \
    docs/RELEASE.md \
    docs/SECURITY_CONTROLS.md \
    docs/STABILITY.md \
    docs/THIRD_PARTY_NOTICES.md \
    docs/VERSIONING.md \
    release-crates.toml \
    docs/FORMAT_CONTRACT.md \
    crates/hashavatar-gpu/Cargo.toml \
    crates/hashavatar-gpu/README.md \
    docs/GPU_CONTRACT.md \
    docs/AVIF_ADMISSION.md \
    docs/VERIFICATION.md \
    release-notes/RELEASE_NOTES_2.0.0.md \
    rust-toolchain.toml \
    security/pentest/README.md
do
    test -s "$required_file"
done

if [ -e PENTEST.md ]; then
    echo "release metadata: root PENTEST.md is temporary and must be removed" >&2
    exit 1
fi
if ! grep -Fxq "## $release_version" CHANGELOG.md; then
    echo "release metadata: missing changelog for $release_version" >&2
    exit 1
fi
for readme in README.md crates/*/README.md; do
    if grep -Ei '((alpha|beta)[.0-9]|1\.3\.|path = "|source-only|prerelease)' "$readme"; then
        echo "release metadata: non-registry instructions in $readme" >&2
        exit 1
    fi
done

kani_source_count="$(grep -c '^#\[kani::proof\]$' crates/hashavatar-core/src/kani_proofs.rs)"
kani_documented_count="$(
    sed -n 's/^- Current admitted harness count: `\([0-9][0-9]*\)`\.$/\1/p' docs/KANI.md
)"
if [ "$kani_source_count" != "$kani_documented_count" ]; then
    echo "release metadata: Kani source and documented counts differ" >&2
    exit 1
fi

for script in \
    scripts/check_doc_links.sh \
    scripts/check_fuzz.sh \
    scripts/check_format_features.sh \
    scripts/check_gpu.sh \
    scripts/check_heapless.sh \
    scripts/check_schema.sh \
    scripts/check_kani.sh \
    scripts/checks.sh \
    scripts/generate-sbom.sh \
    scripts/reproducible_build_check.sh \
    scripts/stable_release_gate.sh \
    scripts/test-dependency-policy.sh \
    scripts/validate-dependencies.sh \
    scripts/validate-panic-policy.sh \
    scripts/validate-release-metadata.sh \
    scripts/validate-source-size.sh \
    scripts/validate-unsafe-boundary.sh
do
    if [ ! -x "$script" ] || [ "$(sed -n '1p' "$script")" != "#!/usr/bin/env sh" ]; then
        echo "release metadata: $script must be executable POSIX shell" >&2
        exit 1
    fi
done

for script in scripts/release_crates.py scripts/test_release_crates.py; do
    if [ ! -x "$script" ] || [ "$(sed -n '1p' "$script")" != "#!/usr/bin/env python3" ]; then
        echo "release metadata: $script must be executable Python" >&2
        exit 1
    fi
done

if ! grep -Fq 'expected_kani="Kani Rust Verifier 0.69.0 (cargo plugin)"' scripts/check_kani.sh \
    || ! grep -q 'expected_sbom="cargo-sbom 0.10.0"' scripts/generate-sbom.sh
then
    echo "release metadata: assurance tool pins changed" >&2
    exit 1
fi

facade_files="$(cargo package -p hashavatar --locked --allow-dirty --list)"
core_files="$(cargo package -p hashavatar-core --locked --allow-dirty --list)"
heapless_files="$(cargo package -p hashavatar-heapless --locked --allow-dirty --list)"
gpu_files="$(cargo package -p hashavatar-gpu --locked --allow-dirty --list)"
schema_files="$(cargo package -p hashavatar-schema --locked --allow-dirty --list)"
formats_files="$(cargo package -p hashavatar-formats --locked --allow-dirty --list)"
if printf '%s\n' "$facade_files" | grep -Eq '^(scripts|security|docs|release-notes|\.github)/'; then
    echo "release metadata: repository files in facade package" >&2
    exit 1
fi
for file in Cargo.toml README.md src/lib.rs LICENSE-MIT LICENSE-APACHE; do
    if ! printf '%s\n' "$facade_files" | grep -Fqx "$file"; then
        echo "release metadata: facade archive is missing $file" >&2
        exit 1
    fi
done
for file in Cargo.toml LICENSE-APACHE LICENSE-MIT README.md src/lib.rs src/cat.rs src/backend/v1.rs src/heapless.rs src/scene/storage.rs src/raster.rs src/scene.rs src/svg.rs; do
    if ! printf '%s\n' "$core_files" | grep -qx "$file"; then
        echo "release metadata: core archive is missing $file" >&2
        exit 1
    fi
done
for file in Cargo.toml LICENSE-APACHE LICENSE-MIT README.md src/lib.rs src/encode.rs src/format.rs; do
    if ! printf '%s\n' "$formats_files" | grep -qx "$file"; then
        echo "release metadata: formats archive is missing $file" >&2
        exit 1
    fi
done
for file in Cargo.toml LICENSE-APACHE LICENSE-MIT README.md src/lib.rs; do
    if ! printf '%s\n' "$heapless_files" | grep -Fqx "$file"; then
        echo "release metadata: heapless archive is missing $file" >&2
        exit 1
    fi
done
for file in Cargo.toml LICENSE-APACHE LICENSE-MIT README.md src/lib.rs src/wire.rs schema/request-v1.json schema/example-v1.json examples/service.rs; do
    if ! printf '%s\n' "$schema_files" | grep -Fqx "$file"; then
        echo "release metadata: schema archive is missing $file" >&2
        exit 1
    fi
done
for file in Cargo.toml LICENSE-APACHE LICENSE-MIT README.md src/lib.rs src/requirements.rs src/native.rs src/native/pack.rs src/native/render.wgsl src/native/submit.rs examples/render.rs THIRD_PARTY_NOTICES.md; do
    if ! printf '%s\n' "$gpu_files" | grep -Fqx "$file"; then
        echo "release metadata: GPU archive is missing $file" >&2
        exit 1
    fi
done
if printf '%s\n' "$gpu_files" "$schema_files" "$heapless_files" "$facade_files" "$core_files" "$formats_files" | grep -q '^fuzz/'; then
    echo "release metadata: fuzz files must not ship in crate archives" >&2
    exit 1
fi

echo "release metadata: ok"
