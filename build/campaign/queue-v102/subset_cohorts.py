#!/usr/bin/env python3
"""Subset-aware cohort scan for queue-v102.

The exact-shape scans (fullset, core_rider, multi_clause, param_payload) all
require identical clause-shape sets, and the pool now has no cohort at 3+.
But the campaign's family definition is "a stable typed shape plus independent
typed riders": v97/v98/v99 families all grouped on a shared entry and admitted
members whose other lines differ.

This scan therefore finds, for every pair of ready cards, the largest clause
subset they share, then groups cards by that shared core and reports cores with
3+ members. Each shared core and every differing line must itself be an authored
clause (the ready gate already guarantees that), so every member is a
composition of shipped pieces.

Read-only. Writes only under build/campaign/queue-v102.
"""
from __future__ import annotations

import collections
import itertools
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from fullset_scan import (BULK, BULK_OLD, RULINGS, BULK_SHA, BULK_OLD_SHA,
                          RULINGS_SHA, KW_LINE, load, load_state, normalize_lines,
                          sha256, slugify, strict_line)

OUT = Path('/home/ubuntu/Cockatrice/build/campaign/queue-v102')
MAX_EXTRA = 2  # members may add at most this many lines beyond the shared core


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
        shapes = frozenset(strict_line(x) for x in lines)
        ready.append((c, shapes))

    # candidate cores: every clause shape that appears in 3+ ready cards
    freq = collections.Counter()
    for _c, shapes in ready:
        for s in shapes:
            freq[s] += 1
    seeds = [s for s, n in freq.items() if n >= 3]

    rows = []
    for seed in seeds:
        members = [(c, sh) for c, sh in ready if seed in sh]
        # refine: choose the intersection core with the most members
        core = frozenset.intersection(*[sh for _c, sh in members])
        keep = [(c, sh) for c, sh in members if len(sh - core) <= MAX_EXTRA]
        if len(keep) < 3:
            continue
        rows.append((core, keep))

    rows.sort(key=lambda kv: (-len(kv[1]), sorted(kv[0])))
    seen = set()
    with (OUT / 'subset_cohorts.txt').open('w', encoding='utf-8') as fh:
        fh.write(f'ready {len(ready)} | seeded subset cores >=3: {len(rows)}\n\n')
        for core, members in rows:
            key = tuple(sorted(core))
            if key in seen:
                continue
            seen.add(key)
            fh.write('=' * 110 + '\n')
            fh.write(f'{len(members)} members | shared core ({len(core)}):\n')
            for s in sorted(core):
                fh.write(f'    * {s[:170]}\n')
            for c, sh in sorted(members, key=lambda m: m[0]['name']):
                extra = sorted(sh - core)
                fh.write(f"  - {c['name']:<32} | {c['oracle_id']} | "
                         f"{c.get('mana_cost', ''):<14} | "
                         f"{c.get('type_line', '')[:30]:<30} | "
                         f"{c.get('power')}/{c.get('toughness')}\n")
                for e in extra:
                    fh.write(f'        + {e[:150]}\n')
    print(f'ready {len(ready)} | cohorts {len(seen)} -> {OUT / "subset_cohorts.txt"}')


if __name__ == '__main__':
    sys.exit(main())
