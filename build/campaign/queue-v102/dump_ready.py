#!/usr/bin/env python3
"""Dump the ready pool (all clauses have a shipped analogue) with full text.

Read-only. Writes only under build/campaign/queue-v102.
"""
from __future__ import annotations

import collections
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from fullset_scan import (BULK, BULK_OLD, RULINGS, BULK_SHA, BULK_OLD_SHA,
                          RULINGS_SHA, load, load_state, normalize_lines,
                          sha256, slugify, strict_line)

OUT = Path('/home/ubuntu/Cockatrice/build/campaign/queue-v102')


def main() -> None:
    assert sha256(BULK) == BULK_SHA
    assert sha256(RULINGS) == RULINGS_SHA
    assert sha256(BULK_OLD) == BULK_OLD_SHA
    xml_names, registry, maps, blocked, excl, checklist, partial = load_state()
    by_name = load(BULK)
    cards = [c for g in by_name.values() for c in g]
    legal = [c for c in cards if c.get('legalities', {}).get('commander') == 'legal']
    impl = {c['name'] for c in legal if c['name'] in registry}
    impl_clause = collections.defaultdict(set)
    for c in legal:
        if c['name'] not in impl:
            continue
        for x in normalize_lines(c):
            impl_clause[strict_line(x)].add(c['name'])

    ready = []
    for c in legal:
        if c['name'] in impl:
            continue
        if c.get('layout') != 'normal' or c.get('card_faces'):
            continue
        if c['oracle_id'] in blocked or slugify(c['name']) in excl:
            continue
        if c['name'] not in xml_names:
            continue
        if slugify(c['name']) in partial or checklist.get(c['name']) != ' ':
            continue
        lines = normalize_lines(c)
        if not lines:
            continue
        if any(strict_line(x) not in impl_clause for x in lines):
            continue
        ready.append(c)

    ready.sort(key=lambda c: (c.get('type_line', '').split(' — ')[0], c['name']))
    with (OUT / 'ready-pool.txt').open('w', encoding='utf-8') as fh:
        fh.write(f'ready {len(ready)}\n')
        for c in ready:
            fh.write(f"\n### {c['name']} | {c['oracle_id']} | {c.get('mana_cost','')} | "
                     f"{c.get('type_line','')} | {c.get('power')}/{c.get('toughness')}\n")
            for ln in (c.get('oracle_text') or '').splitlines():
                fh.write(f"    {ln}\n")
    print(f'ready {len(ready)} -> {OUT / "ready-pool.txt"}')


if __name__ == '__main__':
    sys.exit(main())
