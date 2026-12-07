#!/usr/bin/env python3
"""Profile the ready pool by shape and by type line.

The v98 scans group on exact clause shape, which yields 0 cohorts at 3+. This
diagnostic instead lists every ready card with its group sizes so adjacent
sub-3 groups become visible, and buckets ready cards by type line so land and
creature cycles can be found independently of exact text.

Read-only. Writes only under build/campaign/queue-v105.
"""
from __future__ import annotations

import collections
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from fullset_scan import (BULK, BULK_OLD, RULINGS, BULK_SHA, BULK_OLD_SHA,
                          RULINGS_SHA, KW_LINE, load, load_state, normalize_lines,
                          sha256, slugify, strict_line)

OUT = Path('/home/ubuntu/Cockatrice/build/campaign/queue-v105')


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

    shape_count = collections.Counter()
    for c, lines in ready:
        core = tuple(sorted(strict_line(x) for x in lines if not KW_LINE.match(x.lower())))
        shape_count[core] += 1

    with (OUT / 'profile.txt').open('w', encoding='utf-8') as fh:
        fh.write(f'ready {len(ready)}\n\n')
        fh.write('=== BY TYPE-LINE CLASS ===\n')
        buckets = collections.Counter()
        for c, lines in ready:
            tl = c.get('type_line', '')
            head = tl.split(' — ')[0]
            buckets[head] += 1
        for k, v in buckets.most_common():
            fh.write(f'{v:5} {k}\n')

        fh.write('\n=== BY SUPERTYPE/TYPE TOKEN ===\n')
        toks = collections.Counter()
        for c, lines in ready:
            for t in ('Land', 'Creature', 'Instant', 'Sorcery', 'Enchantment',
                      'Artifact', 'Planeswalker', 'Basic', 'Legendary'):
                if t in c.get('type_line', ''):
                    toks[t] += 1
        for k, v in toks.most_common():
            fh.write(f'{v:5} {k}\n')

        fh.write('\n=== READY SINGLES AND PAIRS, sorted by shape ===\n')
        groups = collections.defaultdict(list)
        for c, lines in ready:
            core = tuple(sorted(strict_line(x) for x in lines if not KW_LINE.match(x.lower())))
            groups[core].append(c)
        for core, members in sorted(groups.items(), key=lambda kv: (len(kv[1]), str(kv[0]))):
            if len(members) > 2:
                continue
            fh.write('-' * 100 + '\n')
            fh.write(f'{len(members)}x  ' + ' || '.join(core)[:220] + '\n')
            for c in sorted(members, key=lambda m: m['name']):
                fh.write(f"    {c['name']:<34} | {c['oracle_id']} | "
                         f"{c.get('mana_cost', ''):<14} | "
                         f"{c.get('type_line', '')[:38]}\n")
    print(f'ready {len(ready)} | distinct shapes {len(shape_count)}')
    print(f'wrote {OUT / "profile.txt"}')


if __name__ == '__main__':
    main()
