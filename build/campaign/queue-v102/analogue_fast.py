#!/usr/bin/env python3
"""Inverted-index analogue clustering for queue-v102.

Same axis as queue-v99's analogue_cluster.py — for every ready card find the
shipped card whose normalized clause-shape set has the highest Jaccard
similarity — but with an inverted index over clause shapes so only candidates
sharing at least one clause are scored. v99's all-pairs loop took >120 s on the
larger v100 pool.

Read-only. Writes only under build/campaign/queue-v102.
"""
from __future__ import annotations

import collections
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from fullset_scan import (BULK, BULK_OLD, RULINGS, BULK_SHA, BULK_OLD_SHA,
                          RULINGS_SHA, KW_LINE, load, load_state, normalize_lines,
                          sha256, slugify, strict_line, shape_line)

OUT = Path('/home/ubuntu/Cockatrice/build/campaign/queue-v102')
MIN_JACCARD = 0.5
MIN_GROUP = 3


def card_shapes(card: dict) -> frozenset[str]:
    return frozenset(strict_line(x) for x in normalize_lines(card))


def jaccard(a: frozenset[str], b: frozenset[str]) -> float:
    if not a or not b:
        return 0.0
    return len(a & b) / len(a | b)


def main() -> None:
    assert sha256(BULK) == BULK_SHA
    assert sha256(RULINGS) == RULINGS_SHA
    assert sha256(BULK_OLD) == BULK_OLD_SHA

    xml_names, registry, maps, blocked, excl, checklist, partial = load_state()
    by_name = load(BULK)
    cards = [c for g in by_name.values() for c in g]
    legal = [c for c in cards if c.get('legalities', {}).get('commander') == 'legal']
    impl = [c for c in legal if c['name'] in registry]
    impl_names = {c['name'] for c in impl}

    impl_shapes = {c['name']: card_shapes(c) for c in impl}
    impl_clause = collections.defaultdict(set)
    for c in impl:
        for x in normalize_lines(c):
            impl_clause[strict_line(x)].add(c['name'])
    index = collections.defaultdict(set)
    for name, ss in impl_shapes.items():
        for s in ss:
            index[s].add(name)

    ready = []
    for c in legal:
        if c['name'] in impl_names:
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

    impl_by_name = {c['name']: c for c in impl}
    best: dict[str, tuple[float, str]] = {}
    for c in ready:
        ss = card_shapes(c)
        cand: set[str] = set()
        for s in ss:
            cand |= index.get(s, set())
        scores = []
        for name in cand:
            j = jaccard(ss, impl_shapes[name])
            if j >= MIN_JACCARD:
                scores.append((j, name))
        scores.sort(key=lambda t: (-t[0], t[1]))
        best[c['name']] = scores[0] if scores else (0.0, '')

    groups = collections.defaultdict(list)
    for c in ready:
        score, ana = best[c['name']]
        groups[ana].append((c, score))

    rows = sorted(((k, v) for k, v in groups.items() if len(v) >= MIN_GROUP),
                  key=lambda kv: (-len(kv[1]), kv[0]))

    with (OUT / 'analogue_clusters.txt').open('w', encoding='utf-8') as fh:
        fh.write(f'ready {len(ready)} | closest-analogue clusters >=3: {len(rows)}\n'
                 f'(Jaccard >= {MIN_JACCARD} on the normalized clause-shape set)\n\n')
        for ana, members in rows:
            fh.write('=' * 112 + '\n')
            label = ana if ana else '(no analogue above threshold)'
            extra = ''
            if ana:
                a = impl_by_name[ana]
                extra = f" | {a.get('mana_cost','')} | {a.get('type_line','')}"
            fh.write(f'{len(members)} -> {label}{extra}\n')
            for c, score in sorted(members, key=lambda m: m[0]['name']):
                fh.write(f"    {c['name']:<34} | {c['oracle_id']} | "
                         f"{c.get('mana_cost', ''):<14} | "
                         f"{c.get('type_line', '')[:34]:<34} | j={score:.2f}\n")
                fh.write(f"        {(c.get('oracle_text') or '').replace(chr(10), ' / ')[:210]}\n")
    print(f'ready {len(ready)} | clusters {len(rows)} -> {OUT / "analogue_clusters.txt"}')


if __name__ == '__main__':
    sys.exit(main())
