#!/usr/bin/env python3
"""Query the pinned bulk for named cards: exact identity, registry status, rulings.

Usage: python3 q.py "Name One" "Name Two" ...
Read-only; prints to stdout only.
"""
from __future__ import annotations

import collections
import gzip
import json
import re
import sys
from pathlib import Path

ROOT = Path('/home/ubuntu/Cockatrice')
BULK = ROOT / 'oracle-cards.jsonl.gz'
RULINGS = ROOT / 'build/campaign/source/rulings.jsonl.gz'
DATA = ROOT / 'tricerules/tricerules-cards/data'


def main() -> None:
    by = collections.defaultdict(list)
    with gzip.open(BULK, 'rt', encoding='utf-8') as f:
        for line in f:
            c = json.loads(line)
            by[c['name']].append(c)
    rulings = collections.defaultdict(list)
    with gzip.open(RULINGS, 'rt', encoding='utf-8') as f:
        for line in f:
            r = json.loads(line)
            rulings[r.get('oracle_id')].append(r)
    reg = {}
    for p in sorted(DATA.rglob('*.ron')):
        if 'tokens' in p.parts:
            continue
        t = p.read_text(encoding='utf-8')
        n = re.search(r'\bname:\s*"((?:[^"\\]|\\.)*)"', t)
        if n:
            reg[n.group(1).replace('\\"', '"')] = str(p.relative_to(ROOT))
    for name in sys.argv[1:]:
        cs = by.get(name) or []
        if not cs:
            print(f'## {name}: NOT FOUND')
            continue
        for c in cs:
            print(f"## {c['name']}  [{c['oracle_id']}]  reg={name in reg}")
            print(f"   cost={c.get('mana_cost','')}  type={c.get('type_line','')}  "
                  f"p/t={c.get('power')}/{c.get('toughness')}  layout={c.get('layout')}")
            print(f"   cmd={c.get('legalities',{}).get('commander')}  keywords={c.get('keywords')}")
            for ln in (c.get('oracle_text') or '').splitlines():
                print(f"   | {ln}")
            for r in rulings.get(c['oracle_id'], []):
                print(f"   ruling {r.get('published_at')}: {r.get('comment')}")
        if name in reg:
            print(f"   REGFILE {reg[name]}")


if __name__ == '__main__':
    main()
