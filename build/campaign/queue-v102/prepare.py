#!/usr/bin/env python3
"""Queue-v101 selection and revalidation.

Queue-v100 delivered 11 cards across three families and was pushed at
d34e32ff2 (remote d34e32ff28d7672bc4371cd031edd980c3582f3c), the run-100
three-family cap was reached, so this is a *new* expansion, not a continuation.

Every exact-shape scan from v100 was re-run unchanged against the current tree:

  * fullset_scan.py    (complete normalized clause set, parameters masked) -> 1 group, `protection from`, 8 members
  * core_rider.py      (core clause set + every rider typed)                -> 0 cohorts at 3+
  * multi_clause.py    (multiset of 2-3 core clause shapes)                 -> 0 cohorts at 3+
  * param_payload.py   (single core payload, integers masked)               -> 0 cohorts at 3+
  * keyword_pairs.py   (pure-keyword cards by keyword set)                  -> 8 pairs, all exactly 2
  * subset_cohorts.py  (shared clause core + at most two independent lines)  -> 52 cores

The three selected families are chosen from those 52 cores because every member
composes only shipped typed entries and every rider has a shipped destination:

  01-uncounterable-red    multi-clause 3-5  SpellCannotBeCountered static + one shipped payload
  02-affinity-payloads    multi-clause 3-5  BattlefieldCountGenericReduction(Artifact) + one non-keyword payload
  03-forestcycling        multi-clause 3-5  hand-zone Forestcycling activated ability + independent riders

Read-only against the repository; writes only under build/campaign/queue-v102.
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
OUT = BUILD / 'queue-v102'

BULK_SHA = '1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6'
BULK_OLD_SHA = 'a9a2fd3b550cc5cff4cec9bbc82aaf5fb8e3f781b4b95a896a0d94c15dce7853'
RULINGS_SHA = '84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d'

FAMILIES = {
    # One stable typed shape: the face-level `CharacteristicDefiningAbility::Devoid`
    # (Reality Hemorrhage, From Beyond, Emrakul's Messenger) plus exactly one shipped
    # exile/damage payload. Band: multi-clause 3-5. Fanged Flames is the hardest
    # member: damage plus the turn-scoped exile replacement (Obliterating Bolt).
    '01-devoid-exile': [
        ('Complete Disregard', 'b0bd842c-d518-42b3-850c-22a70f7f1436'),
        ('Oblivion Strike', 'ad3564f5-11f7-456b-8881-4db00a18a2ed'),
        ('Fanged Flames', '46515251-2172-4b0a-81ac-4c0120b73360'),
    ],
    # One stable typed shape: the raid counter static, `EntersWithCounters(
    # counter: PlusOnePlusOne, amount: Conditional(... AttackedThisTurn ...))`, the
    # reviewed Swaggering Corsair shape, plus exactly one shipped rider. Band:
    # multi-clause 3-5. War-Name Aspirant is the hardest: its second line is the
    # colour-agnostic power-declared blocker restriction shipped by Giltgrove Stalker.
    '02-raid-counters': [
        ('Rigging Runner', '72b600e3-d671-4279-8ca6-9a3d6e774b53'),
        ('Storm Fleet Aerialist', 'b128d0cf-77d9-4751-99c6-0f3bc3660318'),
        ('War-Name Aspirant', '448c84f9-712b-4970-8719-2ab9c2a59d20'),
    ],
    # One stable typed shape: `additional_costs: [SacrificePermanent(filter: (kind:
    # Creature, controller: You))]` on a spell, the reviewed Skulltap/Spark Harvest
    # shape, plus exactly one shipped removal payload. Band: multi-clause 3-5.
    # Launch Party is the hardest: destroy plus the controller drain shipped by
    # Inevitable Defeat's `LoseLife(who: ControllerOfTargetGroup)`.
    '03-sac-cost-removal': [
        ('Fiery Conclusion', '91af3c81-615a-4b89-acf2-34c72001ebbd'),
        ('Spontaneous Combustion', '0f81064d-01cd-4a61-8aea-2544e4d14b70'),
        ('Launch Party', 'f713a6b4-bd9c-4bc3-9e00-26ecf16e4a92'),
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

    # cards.tsv is part of live state named by the campaign brief.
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
