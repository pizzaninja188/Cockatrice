#!/usr/bin/env python3
"""Read-only analogue probe for candidate queue-v105 families.

For each candidate card, print every normalized clause with up to three
implemented cards that print the same clause shape. Writes nothing.
"""
from __future__ import annotations

import collections
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from fullset_scan import (BULK, BULK_OLD, RULINGS, BULK_SHA, BULK_OLD_SHA,
                          RULINGS_SHA, load, load_state, normalize_lines,
                          sha256, slugify, strict_line)

CANDIDATES = [
    # modal shrink
    "Auntie's Sentence", "Dromar's Charm", "Grixis Charm", "Umezawa's Charm",
    # draw riders
    "Healing Hands", "Recover", "Leave in the Dust", "True Love's Kiss",
    "Urborg Uprising", "Tranquil Path",
    # modal destroy
    "Crushing Canopy", "Crushing Vines", "Destroy Evil", "Command Decision",
    "Defend the Campus", "Fortify", "Light of Hope", "Professor's Warning",
    # lands
    "Archaeological Dig", "Holdout Settlement", "Survivors' Encampment",
    "Blasted Landscape",
]


def main() -> None:
    assert sha256(BULK) == BULK_SHA
    assert sha256(RULINGS) == RULINGS_SHA
    assert sha256(BULK_OLD) == BULK_OLD_SHA
    xml_names, registry, maps, blocked, excl, checklist, partial = load_state()
    by_name = load(BULK)
    cards = [c for g in by_name.values() for c in g]
    legal = [c for c in cards if c.get('legalities', {}).get('commander') == 'legal']
    impl = {c['name']: c for c in legal if c['name'] in registry}
    impl_clause = collections.defaultdict(list)
    for c in legal:
        if c['name'] not in impl:
            continue
        for x in normalize_lines(c):
            impl_clause[strict_line(x)].append(c['name'])

    for name in CANDIDATES:
        group = by_name.get(name) or []
        if not group:
            print(f'!! {name}: not found')
            continue
        c = group[0]
        print('=' * 100)
        print(f'{name} | {c["oracle_id"]} | {c.get("mana_cost")} | {c.get("type_line")} | '
              f'layout={c.get("layout")} | commander={c.get("legalities", {}).get("commander")}')
        print('  oracle:', (c.get('oracle_text') or '').replace('\n', ' || '))
        for x in normalize_lines(c):
            hits = [h for h in impl_clause.get(strict_line(x), []) if h != name]
            print(f'  * {x}')
            print(f'      analogues: {hits[:4]}')


if __name__ == '__main__':
    main()
