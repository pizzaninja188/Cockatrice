#!/usr/bin/env python3
"""Freeze the queue-v110 review bundle: copy every reviewed path and record its SHA-256.

The bundle is the exact byte set an independent reviewer inspects. The manifest records one row per
path plus the recipe, so `review-bundle-r1` can be reproduced and hash-verified.

Usage: python3 freeze_bundle.py <bundle-name>
Read-only against the repository; writes only under build/campaign/queue-v110/review/<bundle-name>.
"""
from __future__ import annotations

import hashlib
import shutil
import sys
from pathlib import Path

ROOT = Path('/home/ubuntu/Cockatrice')
OUT = ROOT / 'build/campaign/queue-v110/review'

PATHS = [
    # definitions
    'tricerules/tricerules-cards/data/noble_templar.ron',
    'tricerules/tricerules-cards/data/shoreline_ranger.ron',
    'tricerules/tricerules-cards/data/furnace_host_charger.ron',
    'tricerules/tricerules-cards/data/twisted_abomination.ron',
    'tricerules/tricerules-cards/data/abandon_the_post.ron',
    'tricerules/tricerules-cards/data/nightbirds_clutches.ron',
    'tricerules/tricerules-cards/data/scour_all_possibilities.ron',
    'tricerules/tricerules-cards/data/shattered_perception.ron',
    'tricerules/tricerules-cards/data/shire_scarecrow.ron',
    'tricerules/tricerules-cards/data/suspicious_bookcase.ron',
    'tricerules/tricerules-cards/data/battle_rampart.ron',
    # review maps
    'tricerules/tricerules-cards/authoring/review-maps/noble_templar.json',
    'tricerules/tricerules-cards/authoring/review-maps/shoreline_ranger.json',
    'tricerules/tricerules-cards/authoring/review-maps/furnace_host_charger.json',
    'tricerules/tricerules-cards/authoring/review-maps/twisted_abomination.json',
    'tricerules/tricerules-cards/authoring/review-maps/abandon_the_post.json',
    'tricerules/tricerules-cards/authoring/review-maps/nightbirds_clutches.json',
    'tricerules/tricerules-cards/authoring/review-maps/scour_all_possibilities.json',
    'tricerules/tricerules-cards/authoring/review-maps/shattered_perception.json',
    'tricerules/tricerules-cards/authoring/review-maps/shire_scarecrow.json',
    'tricerules/tricerules-cards/authoring/review-maps/suspicious_bookcase.json',
    'tricerules/tricerules-cards/authoring/review-maps/battle_rampart.json',
    # scenario tests
    'tricerules/tricerules-core/tests/scenario/q110_batch_a.rs',
    'tricerules/tricerules-core/tests/scenario/q110_batch_b.rs',
    'tricerules/tricerules-core/tests/scenario/q110_batch_c.rs',
    'tricerules/tricerules-core/tests/scenario.rs',
    # registry tests and suite registration
    'tricerules/tricerules-cards/tests/q110_batch_a.rs',
    'tricerules/tricerules-cards/tests/q110_batch_b.rs',
    'tricerules/tricerules-cards/tests/q110_batch_c.rs',
    'tricerules/tricerules-cards/tests/suites/mechanic_registry.rs',
    # refreshed metadata
    'tricerules/tricerules-cards/presentation/oracle_fingerprints.tsv',
    'tricerules/CARDS.md',
    # selection record
    'build/campaign/queue-v110/cards.tsv',
    'build/campaign/queue-v110/revalidation.tsv',
]


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> int:
    name = sys.argv[1]
    dest = OUT / name
    if dest.exists():
        shutil.rmtree(dest)
    dest.mkdir(parents=True)
    rows = []
    for rel in PATHS:
        src = ROOT / rel
        if not src.is_file():
            print(f'MISSING: {rel}')
            return 1
        target = dest / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(src, target)
        rows.append((rel, sha256(src), src.stat().st_size))
    manifest = dest / 'manifest.tsv'
    manifest.write_text(
        '# queue-v110 frozen review bundle\n'
        '# recipe: python3 build/campaign/queue-v110/freeze_bundle.py ' + name + '\n'
        'path\tsha256\tbytes\n'
        + ''.join(f'{rel}\t{sha}\t{size}\n' for rel, sha, size in rows),
        encoding='utf-8')
    # Bundle identity: SHA-256 over the manifest's sorted rows.
    bundle = hashlib.sha256(
        ''.join(f'{rel}\t{sha}\n' for rel, sha, _ in sorted(rows)).encode()).hexdigest()
    print(f'bundle {name}: {bundle}')
    print(f'paths {len(rows)} -> {dest}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
