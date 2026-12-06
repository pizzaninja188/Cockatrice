#!/usr/bin/env python3
"""Freeze the queue-v104 batch product bytes for independent read-only review.

Writes a manifest of path + sha256 for every product file in scope plus the pinned source
digests, and a tar snapshot so a reviewed bundle stays recoverable after a fix.

Each review round gets its own manifest and snapshot, so regenerating after a fix never destroys the
bytes a reviewer actually read.
"""
from __future__ import annotations

import hashlib
import json
import sys
import tarfile
from pathlib import Path

ROOT = Path('/home/ubuntu/Cockatrice')
QUEUE = ROOT / 'build/campaign/queue-v104'
REVIEW = QUEUE / 'review'
BULK = ROOT / 'oracle-cards.jsonl.gz'
BULK_OLD = Path('/tmp/scryfall-analysis/oracle-cards.jsonl.gz')
RULINGS = ROOT / 'build/campaign/source/rulings.jsonl.gz'

FAMILIES = {
    '01-pump-riders': [
        'stone_kavu', 'pygmy_pyrosaur', 'chartooth_cougar',
        'tyrant_of_kher_ridges', 'viashivan_dragon',
    ],
    '02-discard-additional': [
        'wild_guess', 'waste_away', 'electric_revelation',
    ],
    '03-etb-modal-choose-one': [
        'tormentor_exarch', 'defiant_ogre', 'hooded_assassin',
    ],
}

FAMILY_RECORDS = [
    'build/campaign/families/q104-01-pump-riders/family.md',
    'build/campaign/families/q104-02-discard-additional/family.md',
    'build/campaign/families/q104-03-etb-modal-choose-one/family.md',
    'build/campaign/queue-v104/selection.md',
    'build/campaign/queue-v104/revalidation.tsv',
    'build/campaign/queue-v104/cards.tsv',
    'build/campaign/queue-v104/review-brief.md',
]

EVIDENCE_PATHS = [
    'build/campaign/blocked.tsv',
    'build/campaign/status.tsv',
]

SHARED_PATHS = [
    'tricerules/tricerules-cards/tests/q104_batch_a.rs',
    'tricerules/tricerules-cards/tests/q104_batch_bc.rs',
    'tricerules/tricerules-core/tests/scenario/q104_batch_a.rs',
    'tricerules/tricerules-core/tests/scenario/q104_batch_b.rs',
    'tricerules/tricerules-core/tests/scenario/q104_batch_c.rs',
    'tricerules/tricerules-core/tests/scenario.rs',
    'tricerules/tricerules-cards/tests/suites/mechanic_registry.rs',
    'tricerules/CARDS.md',
    'tricerules/tricerules-cards/presentation/oracle_fingerprints.tsv',
]

MAP_DIR = 'tricerules/tricerules-cards/authoring/review-maps'

# Product paths are the bytes the gate and the reviewers actually judge. Record paths are evidence
# about them, and a record cannot cite its own commit SHA without changing after that commit, so the
# two are hashed separately: the product digest is the stable invariant.
PRODUCT_PREFIXES = (
    'tricerules/tricerules-cards/data/',
    'tricerules/tricerules-core/tests/',
    'tricerules/tricerules-cards/tests/',
    'tricerules/tricerules-cards/presentation/',
    'tricerules/tricerules-cards/authoring/review-maps/',
    'tricerules/CARDS.md',
)


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open('rb') as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b''):
            h.update(chunk)
    return h.hexdigest()


def main() -> int:
    round_name = sys.argv[1] if len(sys.argv) > 1 else 'r1'
    assert round_name in ('r1', 'r2', 'r3'), round_name
    REVIEW.mkdir(parents=True, exist_ok=True)

    paths: list[Path] = []
    for cards in FAMILIES.values():
        for card in cards:
            paths.append(ROOT / 'tricerules/tricerules-cards/data' / f'{card}.ron')
            paths.append(ROOT / MAP_DIR / f'{card}.json')
    paths.extend(ROOT / p for p in FAMILY_RECORDS)
    paths.extend(ROOT / p for p in EVIDENCE_PATHS)
    paths.extend(ROOT / p for p in SHARED_PATHS)
    for family in FAMILIES:
        fam = QUEUE / 'families' / family
        paths.append(fam / 'source-index.tsv')
        paths.extend(sorted((fam / 'source').glob('*.json')))
        paths.extend(sorted((fam / 'rulings').glob('*.jsonl')))

    seen: set[Path] = set()
    entries = []
    missing = []
    for path in paths:
        if path in seen:
            continue
        seen.add(path)
        if not path.is_file():
            missing.append(str(path))
            continue
        entries.append({
            'path': str(path.relative_to(ROOT)),
            'sha256': sha256(path),
            'bytes': path.stat().st_size,
        })
    if missing:
        print('MISSING:')
        for path in missing:
            print(' -', path)
        return 1

    entries.sort(key=lambda entry: entry['path'])

    snapshot_path = REVIEW / f'snapshot-{round_name}.tar'
    with tarfile.open(snapshot_path, 'w') as tar:
        for entry in entries:
            tar.add(ROOT / entry['path'], arcname=entry['path'])

    product = [e for e in entries if e['path'].startswith(PRODUCT_PREFIXES)]
    record = [e for e in entries if not e['path'].startswith(PRODUCT_PREFIXES)]
    product_digest = hashlib.sha256(
        '\n'.join(f"{e['path']} {e['sha256']}" for e in product).encode()
    ).hexdigest()

    manifest = {
        'queue': 'queue-v104',
        'product_paths': [e['path'] for e in product],
        'product_digest': product_digest,
        'record_paths': [e['path'] for e in record],
        'round': round_name,
        'families': FAMILIES,
        'snapshot': {
            'path': str(snapshot_path.relative_to(ROOT)),
            'sha256': sha256(snapshot_path),
            'bytes': snapshot_path.stat().st_size,
        },
        'pinned_bulk': {'path': 'oracle-cards.jsonl.gz', 'sha256': sha256(BULK)},
        'pinned_bulk_campaign': {
            'path': str(BULK_OLD),
            'sha256': sha256(BULK_OLD) if BULK_OLD.exists() else None,
        },
        'pinned_rulings': {
            'path': 'build/campaign/source/rulings.jsonl.gz',
            'sha256': sha256(RULINGS),
        },
        'entries': entries,
    }
    text = json.dumps(manifest, indent=2) + '\n'
    manifest_path = REVIEW / f'manifest-{round_name}.json'
    manifest_path.write_text(text, encoding='utf-8')
    digest = hashlib.sha256(text.encode('utf-8')).hexdigest()
    (REVIEW / f'manifest-{round_name}.sha256').write_text(digest + '\n', encoding='utf-8')
    print(f'froze {round_name}: {len(entries)} entries; manifest sha256 {digest}')
    print(f'snapshot: {snapshot_path.relative_to(ROOT)} '
          f'sha256 {manifest["snapshot"]["sha256"]}')
    print(f'product: {len(product)} files, digest {product_digest}')
    print(f'record:  {len(record)} files (may cite their own commit SHA)')
    return 0


if __name__ == '__main__':
    sys.exit(main())
