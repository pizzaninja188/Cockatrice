#!/usr/bin/env python3
"""For each clause of the named cards, print the already-implemented cards that carry it.

This is the analogue search the authoring workflow starts from: it answers "which
shipped card already authors this exact clause shape" for one candidate card at a
time, so a family can be grouped on a shared typed entry plus shipped riders.

Usage: python3 analogues.py "Card Name" ["Card Name" ...]
Read-only. Writes nothing.
"""
from __future__ import annotations

import collections
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from fullset_scan import (BULK, BULK_OLD, RULINGS, BULK_SHA, BULK_OLD_SHA,
                          RULINGS_SHA, load, load_state, normalize_lines,
                          sha256, slugify, strict_line)


def main() -> int:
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

    for name in sys.argv[1:]:
        group = by_name.get(name, [])
        if len(group) != 1:
            print(f'{name}: bulk name count {len(group)}')
            continue
        c = group[0]
        print('=' * 100)
        print(f"{c['name']} | {c['oracle_id']} | {c.get('mana_cost','')} | "
              f"{c.get('type_line','')} | {c.get('power')}/{c.get('toughness')} | "
              f"keywords={c.get('keywords')}")
        for line in normalize_lines(c):
            key = strict_line(line)
            writers = sorted(impl_clause.get(key, ()))
            status = 'AUTHORED' if writers else 'UNAUTHORED'
            print(f"  [{status}] {line}")
            if writers:
                shown = ', '.join(writers[:8])
                more = '' if len(writers) <= 8 else f' (+{len(writers) - 8} more)'
                print(f"      <- {shown}{more}")
    return 0


if __name__ == '__main__':
    sys.exit(main())
