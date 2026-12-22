#!/usr/bin/env python3
"""Keyword-pair cohort scan for queue-v105.

A creature whose entire printed text is a set of keywords is the simplest
authorable shape: each keyword is an independent typed entry, so the family's
stable typed shape is the keyword *set*. This scan groups ready cards that have
**no core (non-keyword) clause at all** on their sorted typed-keyword set, and
reports cohorts of 2+ so a reviewer can see what the pool actually offers.

Lines like "Flying, haste" are split on commas before keyword classification,
because Scryfall prints several keywords on one line.

Read-only. Writes only under build/campaign/queue-v105.
"""
from __future__ import annotations

import collections
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from fullset_scan import (BULK, BULK_OLD, RULINGS, BULK_SHA, BULK_OLD_SHA,
                          RULINGS_SHA, load, load_state, normalize_lines,
                          sha256, slugify, strict_line)
from core_rider import rider_dest

OUT = Path('/home/ubuntu/Cockatrice/build/campaign/queue-v105')


def keyword_parts(line: str) -> list[str]:
    return [p.strip() for p in line.split(',') if p.strip()]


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
    untyped = collections.Counter()
    skipped_clause = collections.Counter()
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
        keys, bad = [], False
        for line in lines:
            parts = keyword_parts(line)
            dests = [rider_dest(p) for p in parts]
            if all(d is not None for d in dests):
                keys.extend(p.strip().lower() for p in parts)
                continue
            # not a pure keyword line: must be an authored clause to be ready
            if strict_line(line) in impl_clause:
                bad = True  # has a core clause: not a vanilla-keyword card
                skipped_clause[strict_line(line)[:60]] += 2
                break
            for p, d in zip(parts, dests):
                if d is None:
                    untyped[p.strip().lower()[:44]] += 2
            bad = True
            break
        if bad or not keys:
            continue
        groups[tuple(sorted(keys))].append(c)

    rows = sorted(((k, v) for k, v in groups.items() if len(v) >= 2),
                  key=lambda kv: (-len(kv[1]), kv[0]))

    with (OUT / 'keyword_pairs.txt').open('w', encoding='utf-8') as fh:
        fh.write(f'pure-keyword cohorts>=2: {len(rows)}\n\n')
        for kws, members in rows:
            fh.write('=' * 100 + '\n')
            fh.write(f'{len(members)} | {", ".join(kws)}\n')
            for c in sorted(members, key=lambda m: m['name']):
                fh.write(f"    {c['name']:<32} | {c['oracle_id']} | "
                         f"{c.get('mana_cost', ''):<14} | "
                         f"{c.get('type_line', '')[:36]:<36} | "
                         f"{c.get('power')}/{c.get('toughness')}\n")
        fh.write('\n' + '=' * 100 + '\nUNTYPED KEYWORDS\n')
        for r, n in untyped.most_common(40):
            fh.write(f'{n:4} {r}\n')
    print(f'pure-keyword cohorts>=2: {len(rows)}')
    print(f'wrote {OUT / "keyword_pairs.txt"}')


if __name__ == '__main__':
    main()
