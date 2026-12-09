#!/usr/bin/env python3
"""Emit the queue-v110 ready pool and answer membership queries.

The v109 `ready-pool.txt` was produced by an ad-hoc helper that was not checked in.
This reproduces it from the same ready gate `fullset_scan.py` uses, so membership
questions about candidate cards are answered by the same predicate the scans use.

Usage:
  python3 ready_pool.py                 # write ready-pool.txt
  python3 ready_pool.py Name [Name..]   # print membership plus source text

Read-only against the repository; writes only under build/campaign/queue-v110.
"""
from __future__ import annotations

import collections
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from fullset_scan import (BULK, BULK_OLD, RULINGS, BULK_SHA, BULK_OLD_SHA,
                          RULINGS_SHA, KW_LINE, load, load_state, normalize_lines,
                          sha256, slugify, strict_line, shape_line)

OUT = Path('/home/ubuntu/Cockatrice/build/campaign/queue-v110')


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

    ambiguous = {n for n, g in by_name.items()
                 if len(g) > 1
                 and len({tuple(strict_line(y) for y in normalize_lines(x)) for x in g}) > 1}

    ready, reasons = [], {}
    for c in legal:
        if c['name'] in impl:
            continue
        if c.get('layout') != 'normal' or c.get('card_faces'):
            reasons[c['name']] = f"layout {c.get('layout')}"
            continue
        if c['oracle_id'] in blocked or slugify(c['name']) in excl:
            reasons[c['name']] = 'blocked/excluded'
            continue
        if c['name'] in ambiguous or c['name'] not in xml_names:
            reasons[c['name']] = 'ambiguous/cards.xml'
            continue
        if slugify(c['name']) in partial or checklist.get(c['name']) != ' ':
            reasons[c['name']] = f"partial/checklist {checklist.get(c['name'])!r}"
            continue
        lines = normalize_lines(c)
        if not lines:
            reasons[c['name']] = 'empty text'
            continue
        missing = [x for x in lines if strict_line(x) not in impl_clause]
        if missing:
            reasons[c['name']] = 'unauthored: ' + ' || '.join(missing)
            continue
        ready.append((c, lines))

    if len(sys.argv) > 1:
        wanted = set(sys.argv[1:])
        for c, lines in ready:
            if wanted and c['name'] not in wanted:
                continue
            print('=' * 90)
            print(f"{c['name']} | {c['oracle_id']} | {c.get('mana_cost','')} | "
                  f"{c.get('type_line','')} | {c.get('power')}/{c.get('toughness')}")
            for line in lines:
                print('   ' + line)
            print(f"   keywords={c.get('keywords')}")
            wanted.discard(c['name'])
        for name in sorted(wanted):
            print(f"NOT READY: {name}: {reasons.get(name, 'not found or not legal')}")
        return 0

    with (OUT / 'ready-pool.txt').open('w', encoding='utf-8') as fh:
        for c in sorted((r[0] for r in ready), key=lambda m: m['name']):
            lines = next(lines for card, lines in ready if card is c)
            core = [strict_line(x) for x in lines if not KW_LINE.match(x.lower())]
            fh.write(f"{c['name']} | {c['oracle_id']} | {c.get('mana_cost','')} | "
                     f"{c.get('type_line','')} | "
                     f"{' / '.join(core) if core else '(keywords only)'}\n")
    print(f'ready {len(ready)} | wrote {OUT / "ready-pool.txt"}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
