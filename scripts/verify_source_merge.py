#!/usr/bin/env python3
"""Static checks for the source merger baseline. Not a substitute for build/audio tests."""
from pathlib import Path
import re
import tomllib
root = Path(__file__).resolve().parents[1]
required = ['Cargo.toml','Cargo.lock','LICENSE','HANDOFF.md',
    'crates/os-app/src/app.rs','crates/os-app/src/main.rs','crates/os-engine/Cargo.toml']
for rel in required:
    assert (root/rel).is_file(), f'Missing {rel}'
a = (root/'crates/os-app/src/app.rs').read_text(encoding='utf-8')
m = (root/'crates/os-app/src/main.rs').read_text(encoding='utf-8')
assert 'Updates are disabled in this Skell Studio development fork.' in a
assert '    updates::start();' not in [line for line in m.splitlines() if not line.lstrip().startswith('//')]
assert not (root/'.github/workflows/release.yml').exists()
print('Static source structure/updater checks passed (not a build or audio test).')

# Active checkout hygiene. Historical records, notices and legacy missing-plugin
# state must remain recoverable, but never compile or ship retired Plasma again.
for rel in (
    'plugins/ml-plasma',
    'crates/os-app/assets/plugin-picker/ml-plasma.png',
    '.github/workflows/import-baseline.yml',
    '.github/workflows/skellification-v2.yml',
    '.github/workflows/skellification-v3.yml',
    '.github/workflows/skell-navigation.yml',
):
    assert not (root / rel).exists(), f'Retired path unexpectedly restored: {rel}'
workspace = tomllib.loads((root / 'Cargo.toml').read_text(encoding='utf-8'))
app = tomllib.loads((root / 'crates/os-app/Cargo.toml').read_text(encoding='utf-8'))
lock = tomllib.loads((root / 'Cargo.lock').read_text(encoding='utf-8'))
assert 'plugins/ml-plasma' not in workspace['workspace']['members']
assert 'ml-plasma' not in app['dependencies']
assert all(p['name'] != 'ml-plasma' for p in lock['package'])
assert 'ML_PLASMA_BUNDLE_' not in (root / 'packaging/workflow/builders.py').read_text(encoding='utf-8')
assert 'alt="The ML Plasma stock synth' not in (root / 'packaging/download-page.html').read_text(encoding='utf-8')
for workflow in (root / '.github/workflows').glob('*.y*ml'):
    text = workflow.read_text(encoding='utf-8')
    assert not re.search(r'(?im)^\s*git\s+push\s+[^\r\n]*\bHEAD:(?:refs/heads/)?main\b', text), f'Workflow rewrites main: {workflow.name}'
print('Repository hygiene checks passed (retirement and no legacy direct main pushes).')
