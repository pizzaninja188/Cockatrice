#!/usr/bin/env python3
"""Keyword-set cohort scan for queue-v108.

The v106 `fullset_scan.py` groups on the complete normalized clause set with keyword
parameters masked, but it treats a printed comma-joined keyword line ("Reach, trample",
"Defender, flying") as a single shape. Two cards that print the same keyword set in a
different printed layout therefore never share a group, and a cohort like
{Wither, Reach} can never form because one member prints it as two lines and another
as one.

This scan splits a comma-joined line *only* when every piece is itself an authored
keyword line, so "Defender, flying" becomes two keywords while an Oracle sentence that
happens to contain a comma stays intact. It then groups ready cards by the full printed
keyword set.

Read-only. Writes only under build/campaign/queue-v108.
"""
from __future__ import annotations

import collections
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from fullset_scan import (BULK, BULK_OLD, RULINGS, BULK_SHA, BULK_OLD_SHA,
                          RULINGS_SHA, KW_LINE, load, load_state, normalize_lines,
                          sha256, slugify, shape_line, strict_line)

OUT = Path('/home/ubuntu/Cockatrice/build/campaign/queue-v108')


def keyword_pieces(line: str) -> list[str]:
    """Split a printed keyword list into individual keyword lines.

    A comma-joined line is only split when every piece is itself a keyword line, so an
    Oracle sentence containing a comma is preserved.
    """
    parts = [p.strip() for p in line.split(',')]
    if len(parts) > 1 and all(KW_LINE.match(strict_line(p).lower()) for p in parts):
        return parts
    return [line]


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
        ready.append((c, lines))

    pure = []
    for c, lines in ready:
        pieces: list[str] = []
        for line in lines:
            pieces.extend(keyword_pieces(line))
        if all(KW_LINE.match(strict_line(p).lower()) for p in pieces):
            pure.append((c, tuple(sorted(shape_line(p) for p in pieces))))

    groups = collections.defaultdict(list)
    for c, key in pure:
        groups[key].append(c)

    with (OUT / 'keyword_sets.txt').open('w', encoding='utf-8') as fh:
        fh.write(f'ready {len(ready)} | pure-keyword cards {len(pure)} | distinct sets {len(groups)}\n\n')
        for key, members in sorted(groups.items(), key=lambda kv: (-len(kv[1]), kv[0])):
            fh.write('=' * 110 + '\n')
            fh.write(f'{len(members)} members | {" || ".join(key)}\n')
            for c in sorted(members, key=lambda m: m['name']):
                fh.write(f"  - {c['name']:<32} | {c['oracle_id']} | "
                         f"{c.get('mana_cost', ''):<16} | "
                         f"{c.get('type_line', '')[:34]:<34} | "
                         f"{c.get('power')}/{c.get('toughness')}\n")
    cohorts = sum(1 for k, v in groups.items() if len(v) >= 3)
    print(f'ready {len(ready)} | pure-keyword {len(pure)} | sets {len(groups)} | '
          f'sets at 3+: {cohorts} -> {OUT / "keyword_sets.txt"}')


if __name__ == '__main__':
    sys.exit(main())
