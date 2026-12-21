#!/usr/bin/env bash
# Run the isolated Scene transaction tests against a checkout with the patch applied.
# Desktop dialogs, models and the GPU are deliberately not exercised by this test.
set -euo pipefail
source_dir="$(cd "${1:?supply an absolute or relative Koharu checkout path}" && pwd)"
fixture_dir="$(cd "$(dirname "$0")" && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/src"
cp "$fixture_dir/scene-test.rs" "$tmp/src/lib.rs"
cp "$source_dir"/crates/koharu-pipeline/src/stages/translate/lettering_{ink,regions,workspace,fiducials,markerless}.rs "$tmp/src/"
python3 - "$tmp/src/lettering_workspace.rs" "$source_dir" "$tmp/Cargo.toml" <<'PY'
import json, sys
from pathlib import Path
p=Path(sys.argv[1])
s=p.read_text()
a='let raw = koharu_renderer::Renderer::get()\n        .decoded(background.file, || Ok(session.file(&background.file)?))?;'
assert s.count(a)==1
s=s.replace(a,'let raw = image::load_from_memory(&session.file(&background.file)?)?;')
import re
s,n=re.subn(r'fn live_frame_without\(session: &Session, page: PageId, ignored: &\[LayerId\]\) -> Result<RgbaImage> \{.*?\n\}',
  'fn live_frame_without(session: &Session, page: PageId, _ignored: &[LayerId]) -> Result<RgbaImage> { lettering_workspace_base(session,page) }',
  s,flags=re.S)
assert n==1
p.write_text(s)
Path(sys.argv[3]).write_text('''[package]
name="koharu_workspace_qa"
version="0.1.0"
edition="2024"
[dependencies]
anyhow="1"
image = { version = "=0.25.10", default-features = false, features=["png"] }
serde = { version = "1", features=["derive"] }
serde_json="1"
kurbo="0.13"
tempfile="3"
koharu-scene = { path = ''' + json.dumps(str(Path(sys.argv[2])/'crates/koharu-scene')) + ' }\n')
PY
cargo test --manifest-path "$tmp/Cargo.toml"
