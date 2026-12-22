#!/usr/bin/env python3
"""Pair/triple clause-core scan for queue-v108.

The v105 `subset_cohorts.py` seeded on single clauses and intersected over all
cards carrying that clause, so a seed like `flying` (54 cards) collapsed to
`{flying}` and could never surface a `flying + <typed rider>` core. The pool is
now at a point where the remaining coherent families are exactly such shared
two- or three-line typed entries.

This scan counts, for every ready card, all 2- and 3-element subsets of its
clause shapes, and reports the subsets carried by 3+ ready cards. Members may add
at most MAX_EXTRA further lines beyond the reported core, so a core plus an
independent shipped rider is admitted but an unrelated grab-bag is not.

Every clause is guaranteed authored (the ready gate requires it), so each member
is a composition of shipped pieces; semantic compatibility is still revalidated
per card by hand.

Read-only. Writes only under build/campaign/queue-v108.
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

OUT = Path('/home/ubuntu/Cockatrice/build/campaign/queue-v108')
MAX_EXTRA = 2
MIN_MEMBERS = 3
CORE_SIZES = (2, 3)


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

    # index clause -> members
    index: dict[str, set[int]] = collections.defaultdict(set)
    for i, (_c, shapes) in enumerate(ready):
        for s in shapes:
            index[s].add(i)

    cores: dict[frozenset, set[int]] = collections.defaultdict(set)
    for size in CORE_SIZES:
        for combo in itertools.combinations(sorted(index), size):
            members = index[combo[0]]
            for s in combo[1:]:
                members = members & index[s]
                if len(members) < MIN_MEMBERS:
                    break
            if len(members) < MIN_MEMBERS:
                continue
            core = frozenset(combo)
            keep = {i for i in members if len(ready[i][1] - core) <= MAX_EXTRA}
            if len(keep) >= MIN_MEMBERS:
                cores[core] = keep

    # drop a core when a strictly larger kept core covers the same members
    ordered = sorted(cores.items(), key=lambda kv: (-len(kv[1]), -len(kv[0]), sorted(kv[0])))
    final = []
    for core, members in ordered:
        dominated = False
        for other, omembers in final:
            if core < other and members <= omembers:
                dominated = True
                break
        if not dominated:
            final.append((core, members))

    OUT.mkdir(parents=True, exist_ok=True)
    with (OUT / 'pair_cores.txt').open('w', encoding='utf-8') as fh:
        fh.write(f'ready {len(ready)} | cores >= {MIN_MEMBERS}: {len(final)}\n\n')
        for core, members in final:
            fh.write('=' * 110 + '\n')
            fh.write(f'{len(members)} members | core ({len(core)}):\n')
            for s in sorted(core):
                fh.write(f'    * {s[:170]}\n')
            for i in sorted(members, key=lambda j: ready[j][0]['name']):
                c, shapes = ready[i]
                extra = sorted(shapes - core)
                fh.write(f"  - {c['name']:<34} | {c['oracle_id']} | "
                         f"{c.get('mana_cost', ''):<16} | "
                         f"{c.get('type_line', '')[:32]:<32} | "
                         f"{c.get('power')}/{c.get('toughness')}\n")
                for e in extra:
                    fh.write(f'        + {e[:150]}\n')
    print(f'ready {len(ready)} | cores {len(final)} -> {OUT / "pair_cores.txt"}')


if __name__ == '__main__':
    sys.exit(main())
