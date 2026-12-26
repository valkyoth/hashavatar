#!/usr/bin/env python3
"""Verify the six Cargo archives as isolated downstream dependencies."""
import json
from pathlib import Path
import re
import subprocess
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
PLAN = tomllib.loads((ROOT / "release-crates.toml").read_text())
NAMES = PLAN["release"]["publish_order"]
VERSION = PLAN["release"]["version"]


def cargo(directory, *args, check=True):
    return subprocess.run(["cargo", *args], cwd=directory, check=check, text=True,
                          capture_output=not check)


def verify(directory):
    cargo(ROOT, "package", "--offline", "--locked", "--allow-dirty", "--workspace", "--target-dir", str(directory.relative_to(ROOT)))
    paths = {name: directory / "package" / f"{name}-{VERSION}" for name in NAMES}
    for name, path in paths.items():
        local = ROOT if name == "hashavatar" else ROOT / "crates" / name
        readme = (path / "README.md").read_bytes()
        if readme != (local / "README.md").read_bytes():
            raise SystemExit(f"README mismatch for {name}")
        for snippet in re.findall(r"```toml\n(.*?)```", readme.decode(), re.S):
            for dep, value in tomllib.loads(snippet).get("dependencies", {}).items():
                req = value if isinstance(value, str) else value["version"]
                if dep not in paths or req != VERSION.split("-")[0]:
                    raise SystemExit(f"Stale {name} example: {dep} {req}")

    # Cargo verified and unpacked these archives in the fresh target directory.
    consumer = directory / "consumer"
    consumer.mkdir()
    manifest = consumer / "Cargo.toml"
    source = consumer / "main.rs"
    patch = "\n[patch.crates-io]\n" + "".join(
        f"{name} = {{ path = {json.dumps(str(path))} }}\n" for name, path in paths.items()
    )

    def configure(deps):
        manifest.write_text('[workspace]\n[package]\nname="consumer"\nversion="0.0.0"\nedition="2024"\n'
                            '[[bin]]\nname="consumer"\npath="main.rs"\n[dependencies]\n'
                            + deps + patch)

    def rejected(code, diagnostic):
        source.write_text(code)
        result = cargo(consumer, "check", "--locked", "--offline", check=False)
        if result.returncode == 0 or diagnostic not in result.stderr:
            raise SystemExit(f"Expected {diagnostic}: {result.stderr}")

    configure(f'hashavatar = {{ version = "={VERSION}", default-features = false }}\n')
    source.write_text('fn main() { let _ = hashavatar::AvatarStyle::default(); }')
    cargo(consumer, "check", "--offline")
    rejected("use hashavatar::formats; fn main() {}", "E0432")
    rejected("fn main(){ let _ = hashavatar::AvatarIdentity::new(b\"x\").unwrap().digest; }",
             "E0616")

    configure("".join(f'{name} = "={VERSION}"\n' if name != "hashavatar-schema"
                      else f'{name} = {{version="={VERSION}", features=["serde"]}}\n'
                      for name in NAMES))
    source.write_bytes((ROOT / "scripts/fixtures/consumer.rs").read_bytes())
    cargo(consumer, "run", "--release", "--offline")
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--offline", "--format-version", "1"], cwd=consumer
    ))
    for name, path in paths.items():
        actual = [Path(p["manifest_path"]).parent for p in metadata["packages"] if p["name"] == name]
        if actual != [path.resolve()]:
            raise SystemExit(f"Unexpected or duplicate versions of {name}: {actual}")
    rejected("use hashavatar_core::scene; fn main() {}", "E0603")
    rejected("fn main(){ let mut w = hashavatar_heapless::Workspace::new();"
             "let r = hashavatar::AvatarRequest::new(64,64,0,b\"x\",Default::default()).unwrap();"
             "let first = w.prepare(&r).unwrap(); let _ = w.prepare(&r); drop(first); }", "E0499")
    print("Archive consumers, version unification and compile-fail checks: OK")


if __name__ == "__main__":
    (ROOT / "target").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=ROOT / "target", prefix="hashavatar-packaged-") as work:
        verify(Path(work))
