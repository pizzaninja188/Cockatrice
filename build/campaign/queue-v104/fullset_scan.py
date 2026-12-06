#!/usr/bin/env python3
"""Full-clause-set cohort scan for queue-v104.

The queue-v94 strict scan grouped on non-keyword "core" lines only and assumed
every printed keyword was supported because some shipped card printed it. That
is wrong for keywords the fork does not model (bushido, echo, infect, cycling
costs, bestow, ...). It is also wrong in the other direction: cycling, kicker,
equip and echo *are* authorable, but structurally (hand-zone activated ability,
cast_cost_groups, Equip effect, upkeep trigger), not as Keyword variants.

Rather than hand-maintaining a keyword whitelist, this scan groups on the
complete normalized clause set and requires every clause to match a clause on
some already-implemented card. A card carrying any clause nobody has authored
cannot appear in a cohort at all.

Keyword lines keep their keyword name but lose their parameter values
(`cycling {2}` and `cycling {b}` are one shape; `kicker {2}` and `kicker {1}{g}`
are one shape), so parameterized keyword families still form cohorts. Activated
cost heads keep every printed mana symbol, so different activation costs stay
separate.

Read-only. Writes only under build/campaign/queue-v104.
"""
from __future__ import annotations

import collections
import gzip
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path('/home/ubuntu/Cockatrice')
BUILD = ROOT / 'build/campaign'
OUT = BUILD / 'queue-v104'
BULK = ROOT / 'oracle-cards.jsonl.gz'
BULK_OLD = Path('/tmp/scryfall-analysis/oracle-cards.jsonl.gz')
RULINGS = BUILD / 'source/rulings.jsonl.gz'
DATA = ROOT / 'tricerules/tricerules-cards/data'
MAPS = ROOT / 'tricerules/tricerules-cards/authoring/review-maps'
XML = BUILD / 'source/cards-validation.xml'
BLOCKED = BUILD / 'blocked.tsv'
EXCLUSIONS = BUILD / 'queue-exclusions.txt'
CHECKLIST = ROOT / 'tricerules/CARDS.md'
PARTIAL = ROOT / 'tricerules/tricerules-cards/authoring/partial-cards.tsv'

BULK_SHA = '1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6'
BULK_OLD_SHA = 'a9a2fd3b550cc5cff4cec9bbc82aaf5fb8e3f781b4b95a896a0d94c15dce7853'
RULINGS_SHA = '84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d'

# Printed keyword lines whose rules text is fully carried by an authored clause
# shape the fork already ships. Membership means "this exact keyword line has an
# authored analogue somewhere in the registry", not "this keyword is a Keyword".
KW_LINE = re.compile(
    r'^(?:'
    r'flying|reach|vigilance|haste|lifelink|deathtouch|menace|trample|'
    r'first strike|double strike|indestructible|hexproof|shroud|defender|flash|'
    r'convoke|wither|intimidate|storm|cascade|partner|choose a background|'
    r'cycling \{.*\}|basic landcycling \{.*\}|typecycling \{.*\}|'
    r'kicker \{.*\}|multikicker \{.*\}|'
    r'equip \{.*\}|equip \[.*\] \{.*\}|'
    r'ward \{.*\}|'
    r'echo \{.*\}|'
    r'madness \{.*\}|'
    r'flashback \{.*\}|'
    r'buyback \{.*\}|'
    r'unearth \{.*\}|'
    r'dash \{.*\}|'
    r'morph \{.*\}|megamorph \{.*\}|'
    r'suspend #-\{.*\}|'
    r'fading #|vanishing #|'
    r'protection from .*|'
    r'prowess|exalted|bushido #|infect|devoid|bestow \{.*\}|spectacle \{.*\}|'
    r'foretell \{.*\}|surge \{.*\}|emerge \{.*\}|escape .*|disturb \{.*\}|'
    r'casualty #|prototype .*|reconfigure \{.*\}|blitz \{.*\}|bargain|'
    r'gift .*|offering .*|improvise|delve|freerunning \{.*\}|sneak \{.*\}|'
    r'toxic #|outlast \{.*\}|level up \{.*\}|scavenge \{.*\}|embalm \{.*\}|'
    r'eternalize \{.*\}|affinity for .*|horsemanship|fear|banding|changeling|'
    r'rampage #|fabricate #|devour #|renown #|amplify #|bloodthirst #|'
    r'soulbond|undying|persist|afterlife #|riot|adapt #|evolve|exploit|'
    r'myriad|melee|mentor|jump-start|overload \{.*\}|entwine \{.*\}|'
    r'awaken #-\{.*\}|escalate|strive \{.*\}|aftermath|split second|'
    r'training|enlist|read ahead|ripple #|dredge #|transmute \{.*\}|'
    r'transfigure \{.*\}|scry #|surveil #'
    r')$'
)


def sha256(p: Path) -> str:
    h = hashlib.sha256()
    with p.open('rb') as f:
        for c in iter(lambda: f.read(1 << 20), b''):
            h.update(c)
    return h.hexdigest()


def slugify(n: str) -> str:
    return re.sub(r'[^a-z0-9]+', '_', n.lower().replace("'", '')).strip('_')


def remove_reminder(t: str) -> str:
    prev = None
    while prev != t:
        prev = t
        t = re.sub(r'\([^()]*\)', '', t)
    return t


def card_name_sub(card: dict) -> list[str]:
    names = [card['name']]
    for face in card.get('card_faces') or []:
        if face.get('name'):
            names.append(face['name'])
    return sorted(set(names), key=len, reverse=True)


def normalize_lines(card: dict) -> list[str]:
    texts = []
    if card.get('oracle_text'):
        texts.append(card['oracle_text'])
    for face in card.get('card_faces') or []:
        if face.get('oracle_text'):
            texts.append(face['oracle_text'])
    text = '\n'.join(texts)
    for n in card_name_sub(card):
        text = re.sub(r'(?i)(?<![A-Za-z])' + re.escape(n) + r'(?![A-Za-z])', '~', text)
    text = remove_reminder(text)
    out = []
    for line in text.splitlines():
        line = line.strip()
        if not line:
            continue
        line = (line.replace('\u2014', '-').replace('\u2013', '-')
                    .replace('\u2019', "'").replace('\u201c', '"')
                    .replace('\u201d', '"'))
        line = re.sub(r'\s+', ' ', line).strip()
        out.append(line)
    return out


def _protect(line: str):
    toks = re.findall(r'\{[^}]*\}', line)
    letters = 'abcdefghijklmnopqrstuvwxyz'
    assert len(toks) <= len(letters), f'too many mana symbols: {line}'
    tmp = line
    for i, t in enumerate(toks):
        tmp = tmp.replace(t, f'\x00{letters[i]}\x00', 1)
    return tmp, toks


def _restore(tmp: str, toks: list[str]) -> str:
    for i, t in enumerate(toks):
        tmp = tmp.replace(f'\x00{chr(97 + i)}\x00', t)
    return tmp


def strict_line(line: str) -> str:
    """Mask bare integers; keep every printed mana symbol literal."""
    tmp, toks = _protect(line)
    tmp = re.sub(r'(?<![A-Za-z0-9])\d+(?![A-Za-z0-9])', '#', tmp)
    return _restore(tmp, toks).lower()


def shape_line(line: str) -> str:
    """Mask integers *and* the mana inside a keyword's parameter.

    Two cards with `kicker {2}` and `kicker {1}{g}` share one shape, because the
    kicker fee is a parameter of the same typed cast-cost option. Non-keyword
    lines keep their literal costs so activation costs stay distinct.
    """
    s = line.strip()
    m = re.match(r'^([A-Za-z][A-Za-z \-]*?)\s*(?:\{|\[|$)', s)
    name = (m.group(1).strip().lower() if m else '')
    if KW_LINE.match(strict_line(s)):
        # keyword line: keep the name, collapse all parameters to `_`
        head = s
        for kw in ('basic landcycling', 'typecycling', 'landcycling',
                   'cycling', 'kicker', 'multikicker', 'equip', 'ward', 'echo',
                   'madness', 'flashback', 'buyback', 'unearth', 'dash', 'morph',
                   'megamorph', 'suspend', 'fading', 'vanishing', 'bestow',
                   'spectacle', 'foretell', 'surge', 'emerge', 'disturb',
                   'casualty', 'prototype', 'reconfigure', 'blitz', 'gift',
                   'offering', 'freerunning', 'sneak', 'toxic', 'outlast',
                   'level up', 'scavenge', 'embalm', 'eternalize',
                   'affinity for', 'rampage', 'fabricate', 'devour', 'renown',
                   'amplify', 'bloodthirst', 'afterlife', 'adapt', 'awaken',
                   'strive', 'overload', 'entwine', 'escalate', 'jump-start',
                   'ripple', 'dredge', 'transmute', 'transfigure', 'scry',
                   'surveil', 'protection from', 'bushido'):
            if head.lower().startswith(kw):
                head = head[:len(kw)]
                break
        return head.strip().lower()
    del name
    return strict_line(s)


def load_state():
    xml = XML.read_text(encoding='utf-8', errors='replace')
    xml_names = {
        n.replace('&amp;', '&').replace('&quot;', '"').replace('&apos;', "'")
         .replace('&lt;', '<').replace('&gt;', '>')
        for n in re.findall(r'<name>(.*?)</name>', xml)
    }
    registry = {}
    for p in sorted(DATA.rglob('*.ron')):
        if 'tokens' in p.parts:
            continue
        t = p.read_text(encoding='utf-8')
        n = re.search(r'\bname:\s*"((?:[^"\\]|\\.)*)"', t)
        i = re.search(r'\bid:\s*"([^"]+)"', t)
        if n and i:
            registry[n.group(1).replace('\\"', '"')] = i.group(1)
    maps = {p.stem for p in MAPS.glob('*.json')}
    blocked = {}
    for line in BLOCKED.read_text(encoding='utf-8').splitlines()[1:]:
        if line.strip():
            parts = line.split('\t')
            blocked[parts[0]] = parts[1] if len(parts) > 1 else ''
    excl = {l.strip() for l in EXCLUSIONS.read_text(encoding='utf-8').splitlines()
            if l.strip() and not l.startswith('#')}
    checklist = {}
    for line in CHECKLIST.read_text(encoding='utf-8').splitlines():
        m = re.match(r'- \[(x| )\] (.+)$', line)
        if m:
            checklist[m.group(2).strip()] = m.group(1)
    partial = set()
    for line in PARTIAL.read_text(encoding='utf-8').splitlines():
        if line.strip() and not line.startswith('#'):
            partial.add(line.split('\t')[0])
    return xml_names, registry, maps, blocked, excl, checklist, partial


def load(path: Path):
    by = collections.defaultdict(list)
    with gzip.open(path, 'rt', encoding='utf-8') as f:
        for line in f:
            c = json.loads(line)
            by[c['name']].append(c)
    return by


def main() -> int:
    assert sha256(BULK) == BULK_SHA
    assert sha256(RULINGS) == RULINGS_SHA
    assert sha256(BULK_OLD) == BULK_OLD_SHA

    xml_names, registry, maps, blocked, excl, checklist, partial = load_state()
    by_name = load(BULK)

    ambiguous = {n for n, g in by_name.items()
                 if len(g) > 1
                 and len({tuple(map(shape_line, normalize_lines(x))) for x in g}) > 1}

    cards = [c for g in by_name.values() for c in g]
    legal = [c for c in cards if c.get('legalities', {}).get('commander') == 'legal']
    impl = {c['name'] for c in legal if c['name'] in registry}

    impl_clause = collections.defaultdict(set)
    for c in legal:
        if c['name'] not in impl:
            continue
        for x in normalize_lines(c):
            impl_clause[shape_line(x)].add(c['name'])

    ready, needs_new = [], collections.Counter()
    for c in legal:
        if c['name'] in impl:
            continue
        if c.get('layout') != 'normal' or c.get('card_faces'):
            continue
        if c['oracle_id'] in blocked or slugify(c['name']) in excl:
            continue
        if c['name'] in ambiguous or c['name'] not in xml_names:
            continue
        if slugify(c['name']) in partial or checklist.get(c['name']) != ' ':
            continue
        shapes = [shape_line(x) for x in normalize_lines(c)]
        missing = [s for s in shapes if s not in impl_clause]
        if missing:
            for m in missing:
                needs_new[m] += 1
            continue
        ready.append((c, tuple(sorted(shapes))))

    groups = collections.defaultdict(list)
    for c, shapes in ready:
        groups[shapes].append(c)

    rows = sorted(((k, v) for k, v in groups.items() if len(v) >= 3),
                  key=lambda kv: (-len(kv[1]), kv[0]))

    # Merge groups that differ only in a parameterized keyword magnitude.
    merged = collections.defaultdict(list)
    for shapes, cs in rows:
        key = tuple(sorted(s for s in shapes))
        merged[key].extend(cs)

    OUT.mkdir(parents=True, exist_ok=True)
    with (OUT / 'fullset-groups.txt').open('w', encoding='utf-8') as fh:
        fh.write(f'ready {len(ready)} | groups>=3 {len(rows)}\n')
        for shapes, cs in rows:
            fh.write('=' * 100 + '\n')
            fh.write(f'{len(cs)} clauses={len(shapes)}\n')
            for s in shapes:
                fh.write(f'    * {s[:170]}\n')
            for c in cs:
                fh.write(f"    - {c['name']:<30} | {c['oracle_id']} | "
                         f"{c.get('mana_cost',''):<12} | {c.get('type_line','')[:34]:<34} | "
                         f"{c.get('power')}/{c.get('toughness')} | "
                         f"kw={';'.join(c.get('keywords') or [])[:60]}\n")
    print(f'ready {len(ready)} | groups>=3 {len(rows)}')
    print(f'wrote {OUT / "fullset-groups.txt"}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
