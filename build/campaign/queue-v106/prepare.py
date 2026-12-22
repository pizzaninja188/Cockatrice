#!/usr/bin/env python3
"""Queue-v106 selection and revalidation.

Queue-v105 delivered 12 cards across three families (commit 32d7f046d, remote
32d7f046d92eba7f75c43d4d9333aaa513df0b99) and the run-110 handoff directs the
next session to expand from the current tree. This is a *new* expansion.

The v105 exact-shape scans were re-run unchanged (0 cohorts at 3+ except the
`protection from` group) and `pair_cores.py` was added: the v105 subset scan
seeded on single clauses, so any `keyword + typed rider` core collapsed to the
bare keyword. The pair scan counts every 2- and 3-clause subset and reports the
cores carried by 3+ ready cards, admitting at most two further lines per member.

Three families are selected from those cores. Every member composes only shipped
typed entries and every rider has a shipped analogue:

  01-flash-aura-lock    simple cohort 3-10   `enchant creature` + flash Aura + one shipped attached rider
  02-three-mode-charms  multi-clause 3-5     `modal_spell` with exactly three modes, one shipped effect each
  03-etb-counter-grow   simple cohort 3-10   ETB `+1/+1` counter on a target, plus one shipped keyword/static

Read-only against the repository; writes only under build/campaign/queue-v106.
"""
from __future__ import annotations

import gzip
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path('/home/ubuntu/Cockatrice')
BUILD = ROOT / 'build/campaign'
BULK = ROOT / 'oracle-cards.jsonl.gz'
BULK_OLD = Path('/tmp/scryfall-analysis/oracle-cards.jsonl.gz')
RULINGS = BUILD / 'source/rulings.jsonl.gz'
XML = BUILD / 'source/cards-validation.xml'
DATA = ROOT / 'tricerules/tricerules-cards/data'
MAPS = ROOT / 'tricerules/tricerules-cards/authoring/review-maps'
PARTIAL = ROOT / 'tricerules/tricerules-cards/authoring/partial-cards.tsv'
CHECKLIST = ROOT / 'tricerules/CARDS.md'
BLOCKED = BUILD / 'blocked.tsv'
EXCLUSIONS = BUILD / 'queue-exclusions.txt'
OUT = BUILD / 'queue-v106'

BULK_SHA = '1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6'
BULK_OLD_SHA = 'a9a2fd3b550cc5cff4cec9bbc82aaf5fb8e3f781b4b95a896a0d94c15dce7853'
RULINGS_SHA = '84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d'

FAMILIES = {
    # Shared entry: `enchant creature` + the printed Flash keyword on an Aura, exactly the
    # Feebleness/Greel's Caress/Dehydration shape. Riders are three different shipped attached
    # entries: the untap lock (Dehydration), the attack/block restriction plus activated-ability
    # prohibition (Petrify), and a signed +2/-2 P/T modifier (Feebleness / Slimebind).
    '01-flash-aura-lock': [
        ('Bonds of Quicksilver', '03ce87f1-cdda-4121-8c0a-988642053055'),
        ("Lawmage's Binding", '10f0e797-3887-4c2b-9cff-80f110b952e1'),
        ('Maggot Therapy', 'ab4887e6-f71b-462d-9243-9ebe54da98f4'),
    ],
    # Shared entry: a one-mode `modal_spell` with exactly three modes, each mode carrying exactly
    # one shipped effect and a target group only where the printed mode targets. The payloads are
    # the parameter: GainLife, CounterTargetSpell, PumpAll, Destroy(enchantment), ReturnToOwnersHand,
    # and a signed P/T pump. Band: multi-clause 3-5.
    '02-three-mode-charms': [
        ("Dromar's Charm", 'e9950393-8458-4132-9dc7-01246282a41a'),
        ('Grixis Charm', '387ae7be-1cb5-4ae8-bb63-edf4941945a9'),
        ("Umezawa's Charm", '7cfd7606-1dab-4627-ba42-37d6e375f9f1'),
        ('Light of Hope', '5b6f655b-1518-4ab1-8765-3f549819ef3b'),
    ],
    # Shared entry: the entry trigger `PutCounters(+1/+1, 1, Chosen(Creature))` (Bond Beetle,
    # Basri's Acolyte). Riders are one shipped entry each: the Changeling CDA, the printed Menace
    # keyword, the Pridemalkin counter-scoped trample anthem, and Duskwatch Hunter's
    # "can't be blocked by tokens" restriction (Kraul Whipcracker's `token: Some(true)` leaf).
    # Band: simple cohort 3-10. Dauntless Survivor is already shipped, so it is not admitted.
    '03-etb-counter-grow': [
        ('Duskshell Crawler', 'e54ad5a1-e79d-42db-a3e9-5caecae62c9f'),
        ('Guardian Gladewalker', '03a3f54e-9289-4d99-beab-bfa0988a050e'),
        ('Iron Bully', '7d78155c-c63f-48a3-86e5-12b80400d8de'),
        ('Duskwatch Hunter', '6283e5ca-9924-478b-89a5-36924accb9aa'),
    ],
}


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open('rb') as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b''):
            h.update(chunk)
    return h.hexdigest()


_DIACRITICS = str.maketrans({
    'à': 'a', 'á': 'a', 'â': 'a', 'ã': 'a', 'ä': 'a', 'å': 'a', 'æ': 'ae',
    'ç': 'c', 'è': 'e', 'é': 'e', 'ê': 'e', 'ë': 'e',
    'ì': 'i', 'í': 'i', 'î': 'i', 'ï': 'i', 'ñ': 'n',
    'ò': 'o', 'ó': 'o', 'ô': 'o', 'õ': 'o', 'ö': 'o', 'ø': 'o',
    'ù': 'u', 'ú': 'u', 'û': 'u', 'ü': 'u', 'ý': 'y', 'ÿ': 'y', 'œ': 'oe',
})


def slugify(name: str) -> str:
    folded = name.lower().translate(_DIACRITICS).replace("'", '').replace('/', ' ')
    return '_'.join(folded.split())


def portable_file_stem(card_id: str) -> str:
    return re.sub(r'[" :?*<>|\\/]', '', card_id)


def ron_stem(name: str) -> str:
    return portable_file_stem(slugify(name))


def identity(card: dict) -> tuple:
    return (
        card.get('mana_cost', ''),
        card.get('type_line', ''),
        card.get('power'),
        card.get('toughness'),
        card.get('oracle_text', ''),
    )


def main() -> None:
    assert sha256(BULK) == BULK_SHA, 'tree bulk SHA mismatch'
    assert sha256(RULINGS) == RULINGS_SHA, 'pinned rulings SHA mismatch'
    assert BULK_OLD.exists(), 'older campaign pin missing'
    assert sha256(BULK_OLD) == BULK_OLD_SHA, 'older campaign pin SHA mismatch'

    xml = XML.read_text(encoding='utf-8', errors='replace')
    xml_names = {
        n.replace('&amp;', '&').replace('&quot;', '"').replace('&apos;', "'")
         .replace('&lt;', '<').replace('&gt;', '>')
        for n in re.findall(r'<name>(.*?)</name>', xml)
    }
    registry: dict[str, str] = {}
    for p in sorted(DATA.rglob('*.ron')):
        if 'tokens' in p.parts:
            continue
        t = p.read_text(encoding='utf-8')
        n = re.search(r'\bname:\s*"((?:[^"\\]|\\.)*)"', t)
        i = re.search(r'\bid:\s*"([^"]+)"', t)
        if n and i:
            registry[n.group(1).replace('\\"', '"')] = i.group(1)
    maps = {p.stem for p in MAPS.glob('*.json')}
    blocked: dict[str, str] = {}
    for line in BLOCKED.read_text(encoding='utf-8').splitlines()[1:]:
        if line.strip():
            parts = line.split('\t')
            blocked[parts[0]] = parts[1] if len(parts) > 1 else ''
    excl = {l.strip() for l in EXCLUSIONS.read_text(encoding='utf-8').splitlines()
            if l.strip() and not l.startswith('#')}
    checklist: dict[str, str] = {}
    for line in CHECKLIST.read_text(encoding='utf-8').splitlines():
        m = re.match(r'- \[(x| )\] (.+)$', line)
        if m:
            checklist[m.group(2).strip()] = m.group(1)
    partial = set()
    for line in PARTIAL.read_text(encoding='utf-8').splitlines():
        if line.strip() and not line.startswith('#'):
            partial.add(line.split('\t')[0])

    by_name: dict[str, list[dict]] = {}
    with gzip.open(BULK, 'rt', encoding='utf-8') as fh:
        for line in fh:
            card = json.loads(line)
            by_name.setdefault(card['name'], []).append(card)
    by_name_old: dict[str, list[dict]] = {}
    with gzip.open(BULK_OLD, 'rt', encoding='utf-8') as fh:
        for line in fh:
            card = json.loads(line)
            by_name_old.setdefault(card['name'], []).append(card)

    rulings: dict[str, list[dict]] = {}
    with gzip.open(RULINGS, 'rt', encoding='utf-8') as fh:
        for line in fh:
            row = json.loads(line)
            rulings.setdefault(row['oracle_id'], []).append(row)

    OUT.mkdir(parents=True, exist_ok=True)
    rows = []
    failures: list[str] = []

    for family, cards in FAMILIES.items():
        fdir = OUT / 'families' / family
        (fdir / 'source').mkdir(parents=True, exist_ok=True)
        (fdir / 'rulings').mkdir(parents=True, exist_ok=True)
        idx = []
        for name, oid in cards:
            problems = []
            group = by_name.get(name, [])
            if len(group) != 1:
                problems.append(f'bulk name count {len(group)}')
            card = group[0] if group else None
            if card and card['oracle_id'] != oid:
                problems.append(f"oracle id {card['oracle_id']} != {oid}")
            old = by_name_old.get(name, [])
            pin = False
            if not old:
                problems.append('missing from older pin')
            else:
                pin = identity(card) == identity(old[0])
                if not pin:
                    problems.append('identity drift between pins')
            if card:
                if card.get('legalities', {}).get('commander') != 'legal':
                    problems.append('not commander legal')
                if card.get('layout') != 'normal':
                    problems.append(f"layout {card.get('layout')}")
                if card.get('card_faces'):
                    problems.append('has card_faces')
                if name not in xml_names:
                    problems.append('absent from cards-validation.xml')
                if name in registry:
                    problems.append('already registered')
                if ron_stem(name) in maps:
                    problems.append('review map exists')
                if oid in blocked:
                    problems.append('in blocked.tsv')
                if slugify(name) in excl:
                    problems.append('in queue-exclusions.txt')
                if slugify(name) in partial:
                    problems.append('in partial-cards.tsv')
                if checklist.get(name) != ' ':
                    problems.append(f'CARDS.md state {checklist.get(name)!r}')
            if problems:
                failures.append(f'{family}/{name}: ' + '; '.join(problems))
                continue
            (fdir / 'source' / f'{oid}.json').write_text(
                json.dumps(card, indent=2, sort_keys=True, ensure_ascii=False) + '\n',
                encoding='utf-8')
            card_rulings = rulings.get(oid, [])
            with (fdir / 'rulings' / f'{oid}.jsonl').open('w', encoding='utf-8') as fh:
                for r in card_rulings:
                    fh.write(json.dumps(r, sort_keys=True, ensure_ascii=False) + '\n')
            idx.append((name, oid, card))
            rows.append({
                'family': family,
                'card': slugify(name),
                'oracle_id': oid,
                'name': name,
                'cost': card.get('mana_cost', ''),
                'type_line': card.get('type_line', ''),
                'pt': f"{card.get('power')}/{card.get('toughness')}",
                'layout': card.get('layout', ''),
                'commander': card.get('legalities', {}).get('commander', ''),
                'registry': name in registry,
                'map': ron_stem(name) in maps,
                'blocked': oid in blocked,
                'excluded': slugify(name) in excl,
                'cardsxml': name in xml_names,
                'partial': slugify(name) in partial,
                'checklist': checklist.get(name, ''),
                'pin_match': pin,
                'ruling_count': len(card_rulings),
                'keywords': ';'.join(card.get('keywords') or []),
                'card_file': f'data/{ron_stem(name)}.ron',
            })
        with (fdir / 'source-index.tsv').open('w', encoding='utf-8') as fh:
            fh.write('card\toracle_id\tcost\ttype_line\tpt\tkeywords\truling_count\n')
            for name, oid, card in idx:
                fh.write(f"{name}\t{oid}\t{card.get('mana_cost','')}\t"
                         f"{card.get('type_line','')}\t"
                         f"{card.get('power')}/{card.get('toughness')}\t"
                         f"{';'.join(card.get('keywords') or [])}\t"
                         f"{len(rulings.get(oid, []))}\n")

    with (OUT / 'cards.tsv').open('w', encoding='utf-8') as fh:
        fh.write('family\tname\toracle_id\tmana_cost\ttype_line\tpower_toughness\toracle_lines\n')
        for family, cards in FAMILIES.items():
            for name, oid in cards:
                card = by_name[name][0]
                fh.write(f"{family}\t{name}\t{oid}\t{card.get('mana_cost','')}\t"
                         f"{card.get('type_line','')}\t{card.get('power')}/{card.get('toughness')}\t"
                         f"{len((card.get('oracle_text') or '').splitlines())}\n")

    header = ['family', 'card', 'oracle_id', 'name', 'cost', 'type_line', 'pt', 'layout',
              'commander', 'registry', 'map', 'blocked', 'excluded', 'cardsxml',
              'partial', 'checklist', 'pin_match', 'ruling_count', 'keywords', 'card_file']
    with (OUT / 'revalidation.tsv').open('w', encoding='utf-8') as fh:
        fh.write('\t'.join(header) + '\n')
        for r in rows:
            fh.write('\t'.join(str(r[h]) for h in header) + '\n')

    if failures:
        print('REVALIDATION FAILURES:')
        for f in failures:
            print('  ' + f)
        sys.exit(1)
    print(f'revalidated {len(rows)} cards across {len(FAMILIES)} families: all clean')
    print(f'wrote {OUT / "revalidation.tsv"}')


if __name__ == '__main__':
    main()
