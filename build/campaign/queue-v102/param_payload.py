#!/usr/bin/env python3
"""Single-payload parameter-family scan for queue-v102.

`one_payload.py` (v97) grouped on the *exact* payload line with integers kept
literal, so "+3/+3" and "+2/+2" stayed apart. That is right for a payload whose
number is a value of a different effect, but wrong for a genuine parameter
family: one typed effect whose printed magnitude is a parameter.

This scan groups ready cards that have exactly one non-keyword clause, on that
clause with bare integers masked and every printed mana symbol kept literal, and
requires every keyword rider on every member to map to a typed destination.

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

    groups: dict[str, list] = collections.defaultdict(list)
    untyped = collections.Counter()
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
        if len(core) != 1:
            continue
        riders = [x for x in lines if KW_LINE.match(x.lower())]
        dests = [rider_dest(r) for r in riders]
        if any(d is None for d in dests):
            for r, d in zip(riders, dests):
                if d is None:
                    untyped[r.strip().lower()[:44]] += 1
            continue
        ready += 1
        groups[strict_line(core[0])].append((c, riders, dests))

    rows = sorted(((k, v) for k, v in groups.items() if len(v) >= 3),
                  key=lambda kv: (-len(kv[1]), kv[0]))

    with (OUT / 'param_payload.txt').open('w', encoding='utf-8') as fh:
        fh.write(f'ready single-payload {ready} | parameter cohorts>=3 {len(rows)}\n\n')
        for core, members in rows:
            fh.write('=' * 108 + '\n')
            fh.write(f'{len(members)} | {core[:260]}\n')
            for c, riders, dests in sorted(members, key=lambda m: m[0]['name']):
                txt = (c.get('oracle_text') or '').replace('\n', ' / ')
                fh.write(f"    {c['name']:<32} | {c['oracle_id']} | "
                         f"{c.get('mana_cost', ''):<14} | "
                         f"{c.get('type_line', '')[:30]:<30} | "
                         f"{c.get('power')}/{c.get('toughness')}\n")
                fh.write(f"        text  {txt[:190]}\n")
                for r, d in zip(riders, dests):
                    fh.write(f"        rider {r:<30} -> {d}\n")
        fh.write('\n' + '=' * 108 + '\nUNTYPED RIDERS BLOCKING MEMBERS\n')
        for r, n in untyped.most_common(60):
            fh.write(f'{n:4} {r}\n')
    print(f'ready single-payload {ready} | cohorts>=3 {len(rows)}')
    print(f'wrote {OUT / "param_payload.txt"}')


if __name__ == '__main__':
    main()
