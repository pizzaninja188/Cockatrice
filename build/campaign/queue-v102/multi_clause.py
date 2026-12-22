#!/usr/bin/env python3
"""Multi-clause core-shape scan for queue-v102.

`core_rider.py` groups on the *whole* core clause set, which only finds cards
that print exactly the same lines apart from integers. That misses the large
middle of the pool: two-clause cards whose first clause is a common typed
payload and whose second clause is a different but independently typed payload.

This scan groups ready cards with exactly 2..3 non-keyword clauses on the
multiset of their clause shapes, keeps only groups of 3+, and reports every
member's exact text plus the typed rider destinations so a reviewer can judge
whether the group is one family or several.

Read-only. Writes only under build/campaign/queue-v102.
"""
from __future__ import annotations

import collections
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from fullset_scan import (BULK, BULK_OLD, RULINGS, BULK_SHA, BULK_OLD_SHA,
                          RULINGS_SHA, KW_LINE, load, load_state, normalize_lines,
                          sha256, slugify, strict_line)
from core_rider import rider_dest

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

    groups: dict[tuple, list] = collections.defaultdict(list)
    ready = 0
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
        core = [x for x in lines if not KW_LINE.match(x.lower())]
        if not (2 <= len(core) <= 3):
            continue
        riders = [x for x in lines if KW_LINE.match(x.lower())]
        dests = [rider_dest(r) for r in riders]
        if any(d is None for d in dests):
            continue
        ready += 1
        key = tuple(sorted(strict_line(x) for x in core))
        groups[key].append((c, core, riders, dests))

    rows = sorted(((k, v) for k, v in groups.items() if len(v) >= 3),
                  key=lambda kv: (-len(kv[1]), kv[0]))

    with (OUT / 'multi_clause.txt').open('w', encoding='utf-8') as fh:
        fh.write(f'ready 2-3 clause {ready} | cohorts>=3 {len(rows)}\n\n')
        for key, members in rows:
            fh.write('=' * 108 + '\n')
            fh.write(f'{len(members)} | ' + ' || '.join(key)[:240] + '\n')
            for c, core, riders, dests in sorted(members, key=lambda m: m[0]['name']):
                fh.write(f"    {c['name']:<32} | {c['oracle_id']} | "
                         f"{c.get('mana_cost', ''):<14} | "
                         f"{c.get('type_line', '')[:30]:<30} | "
                         f"{c.get('power')}/{c.get('toughness')}\n")
                for x in core:
                    fh.write(f"        core  {x[:120]}\n")
                for r, d in zip(riders, dests):
                    fh.write(f"        rider {r:<28} -> {d}\n")
    print(f'ready 2-3 clause {ready} | cohorts>=3 {len(rows)}')
    print(f'wrote {OUT / "multi_clause.txt"}')


if __name__ == '__main__':
    main()
