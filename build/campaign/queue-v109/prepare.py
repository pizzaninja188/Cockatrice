#!/usr/bin/env python3
"""Queue-v109 selection and revalidation.

Queue-v108 delivered 9 cards across three families (product commit 26bf61d3e, evidence
6d92cb48, remote card-campaign) and the run-113 handoff directs this session to expand a new
queue. This is a *new* expansion off the current tree (queue-v108 exhausted).

The v108 scan set is re-run unchanged under queue-v109 and the ready pool is re-derived
(361 cards, 27 subset cores, 1 pair core). Three families are selected from that pool:

  01-protection-riders   multi-clause 3-5   printed protection quality + one shipped rider
  02-etb-token-riders    simple 3-10        single ETB create-token trigger + at most one keyword
  03-during-your-turn    multi-clause 3-5   ConditionalSelfModifier(ActivePlayer(Controller)) + rider

Read-only against the repository; writes only under build/campaign/queue-v109.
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
OUT = BUILD / 'queue-v109'

BULK_SHA = '1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6'
BULK_OLD_SHA = 'a9a2fd3b550cc5cff4cec9bbc82aaf5fb8e3f781b4b95a896a0d94c15dce7853'
RULINGS_SHA = '84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d'

FAMILIES = {
    # Shared entry: exactly one printed protection line that `ProtectionQuality` can express
    # (a color or a card type), plus exactly one shipped typed rider. Needlebug (Flash) and
    # Tel-Jilad Archers (Reach) carry the shipped `CardType(Artifact)` quality of Tel-Jilad
    # Chosen / Nacatl Savage; Woodlot Crawler (Forestwalk) and Mountain Yeti (Mountainwalk)
    # pair a shipped color protection (Black Knight / Abbey Gargoyles shape) with a shipped
    # `Evasion::Landwalk` (Anaconda / Bull Hippo shape). Band: multi-clause 3-5.
    '01-protection-riders': [
        ('Needlebug', '2d5fba80-c84f-4f84-84e4-9c797ac244fc'),
        ('Tel-Jilad Archers', '939203ec-3de4-44d8-932e-63a32e5f2d47'),
        ('Woodlot Crawler', 'e5b11e43-fc7c-4cea-a44a-8af3f124e29e'),
        ('Mountain Yeti', '375ea10b-da68-4c66-b3eb-f5113c09ea4b'),
    ],
    # Shared entry: exactly one `WhenSelfEntersBattlefield` trigger whose whole effect is one
    # `CreateTokens`, plus at most one printed keyword line. The token payloads are four
    # already-registered tokens (Soldier, Human, Thopter, Dragon); Aviation Pioneer, Beetleback
    # Chief and Dragon Trainer ship the same single-trigger entry-token shape. Band: simple 3-10.
    '02-etb-token-riders': [
        ('Wakandan Shield Guard', 'a9268e61-2697-46ff-b219-4f2be646cbe4'),
        ('Attended Knight', 'b3eb8f65-5eba-42a9-a1b4-4f37b14d03d9'),
        ('Voice of the Provinces', '81b15ed1-7069-4f8b-96b9-f6d67298afef'),
        ('Aspiring Aeronaut', 'b2e31c0f-8914-4a18-bc05-44efb7e0f18c'),
        ('Broodmate Dragon', '86529f12-6f0f-4b0d-96f1-785474f6763a'),
    ],
    # Shared entry: the shipped `ConditionalSelfModifier(condition: ActivePlayer(players:
    # Controller))` shape Daggersail Aeronaut ships, plus exactly one shipped typed rider: none
    # (Hookblade Veteran), a `WheneverSelfBecomesTapped` life-gain trigger (Shuttle Ace), a printed
    # pump activation (Skilled Battlecarver) or the printed Madness static (Skophos Reaver).
    # Band: multi-clause 3-5.
    '03-during-your-turn': [
        ('Hookblade Veteran', 'bad2385b-6981-46fa-a012-d3992c3bc118'),
        ('Shuttle Ace', '4b5b0864-7ddd-497d-a7d6-a31c49bb9c7b'),
        ('Skilled Battlecarver', '4fc7c7a0-bfff-4833-a0d0-a38dc29e9dfb'),
        ('Skophos Reaver', '4bc0bdd5-32da-46df-b624-29a709efc676'),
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
