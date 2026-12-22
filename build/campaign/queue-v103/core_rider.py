#!/usr/bin/env python3
"""Core-shape + typed-rider cohort scan for queue-v103.

Queue-v97's `shape_family.py` grouped on (core shapes, sorted rider keys) and
reported 0 cohorts at 3+. That is too strict in one direction: it requires every
member of a cohort to print the *same set* of keyword riders. A rider is an
independent typed entry, so "one payload + flying" and "one payload + prowess"
are still one family - provided each rider has a shipped typed destination.

This scan therefore:
  * groups on the **core** clause shapes only (keyword lines removed, integers
    masked), and
  * then splits each group by whether *every* rider maps to a typed destination
    in the fork's current model, using a curated table whose every entry names a
    shipped card that carries it.

A rider outside the table makes that member ineligible for a typed cohort; the
rider is counted so a reviewer can see what is being left on the table.

Read-only. Writes only under build/campaign/queue-v103.
"""
from __future__ import annotations

import collections
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from fullset_scan import (BULK, BULK_OLD, RULINGS, BULK_SHA, BULK_OLD_SHA,
                          RULINGS_SHA, KW_LINE, load, load_state, normalize_lines,
                          shape_line, sha256, slugify)

OUT = Path('/home/ubuntu/Cockatrice/build/campaign/queue-v103')

# Rider -> shipped card that carries the same typed destination. Every entry was
# checked against data/*.ron; a rider is only here when the fork models it.
TYPED_RIDERS = {
    'flying': 'Keyword::Flying (Serra Angel)',
    'reach': 'Keyword::Reach (Giant Spider)',
    'vigilance': 'Keyword::Vigilance (Serra Angel)',
    'haste': 'Keyword::Haste (Raging Goblin)',
    'lifelink': 'Keyword::Lifelink (Vampire Nighthawk)',
    'deathtouch': 'Keyword::Deathtouch (Vampire Nighthawk)',
    'menace': 'Keyword::Menace (Gorehorn Minotaurs)',
    'trample': 'Keyword::Trample (Craw Wurm)',
    'first strike': 'Keyword::FirstStrike (White Knight)',
    'double strike': 'Keyword::DoubleStrike (Fencing Ace)',
    'indestructible': 'Keyword::Indestructible (Darksteel Myr)',
    'hexproof': 'Keyword::Hexproof (Sylvan Caryatid)',
    'shroud': 'Keyword::Shroud (Troll Ascetic)',
    'defender': 'Keyword::Defender (Wall of Frost)',
    'flash': 'Keyword::Flash (Ambush Viper)',
    'convoke': 'Keyword::Convoke (Overwhelm)',
    'wither': 'Keyword::Wither (Sickle Ripper)',
    'intimidate': 'Keyword::Intimidate (Boggart Brute)',
    'devoid': 'CharacteristicDefiningAbility::Devoid (Reality Hemorrhage)',
    'banding': None,  # untyped: Knights of Thorn is the only ready carrier
}

# Parameterized keyword lines -> typed destination, keyed by head.
TYPED_PARAM_HEADS = {
    'cycling': 'hand-zone activated ability (Monstrous Carabid)',
    'basic landcycling': 'hand-zone activated ability',
    'kicker': 'cast_cost_groups (Gatekeeper of Malakir)',
    'multikicker': 'cast_cost_groups',
    'equip': 'Equip effect (Bonesplitter)',
    'madness': 'StaticAbilityDef::Madness (Arrogant Wurm)',
    'flashback': 'static flashback (Galvanic Iteration)',
    'affinity for': 'cost_modifiers (Ethersworn Sphinx)',
    'echo': 'upkeep sacrifice trigger (Chupacabra Echo)',
    'dash': 'cast + haste + end-step return (Lightning Berserker)',
    'unearth': 'static unearth',
    'morph': 'face-down cast',
    'megamorph': 'face-down cast',
    'surge': 'cast_cost_groups (Savage Surge)',
    'improvise': 'cost_modifiers (Improvised Armor)',
    'delve': 'cost_modifiers',
    'myriad': 'attack trigger (Herald of the Host)',
    'enlist': 'attack trigger (Enlisted Wurm)',
    'split second': None,
    'buyback': None,
    'foretell': None,
    'freerunning': None,
    'jump-start': None,
    'prowess': 'WheneverPlayerCastsSpell + PumpTarget (Nimble-Blade Khenra)',
    'exalted': None,
    'undying': None,
    'infect': None,
    'evolve': None,
    'horsemanship': None,
    'fear': None,
    'changeling': 'CharacteristicDefiningAbility (q96 cohort)',
    'read ahead': None,
    'partner': None,
    'choose a background': None,
    'storm': 'spell_keywords (Storm)',
    'cascade': 'spell_keywords (Enlisted Wurm)',
    'protection from': 'ProtectionQuality (Color/CardType only)',
}


def rider_dest(line: str) -> str | None:
    low = line.strip().lower()
    if low in TYPED_RIDERS:
        return TYPED_RIDERS[low]
    if low.startswith('protection from '):
        q = low[len('protection from '):].strip()
        parts = [p.strip() for p in q.replace(' and from ', ' and ').split(' and ')]
        for p in parts:
            if p not in ('white', 'blue', 'black', 'red', 'green'):
                return None
        return 'ProtectionQuality::Color'
    for head, dest in TYPED_PARAM_HEADS.items():
        if low.startswith(head + ' ') or low == head:
            return dest
    return None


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
            impl_clause[shape_line(x)].add(c['name'])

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
        shapes = [shape_line(x) for x in lines]
        if any(s not in impl_clause for s in shapes):
            continue
        core = [shape_line(x) for x in lines if not KW_LINE.match(x.lower())]
        riders = [x for x in lines if KW_LINE.match(x.lower())]
        if not core:
            continue
        ready.append((c, tuple(core), riders))

    groups: dict[tuple, list] = collections.defaultdict(list)
    for c, core, riders in ready:
        groups[core].append((c, riders))

    rows = []
    untyped = collections.Counter()
    for core, members in groups.items():
        typed = []
        for c, riders in members:
            dests = [rider_dest(r) for r in riders]
            if any(d is None for d in dests):
                for r, d in zip(riders, dests):
                    if d is None:
                        untyped[r.strip().lower()[:44]] += 1
                continue
            typed.append((c, riders, dests))
        if len(typed) >= 3:
            rows.append((core, typed))
    rows.sort(key=lambda kv: (-len(kv[1]), str(kv[0])))

    with (OUT / 'core_rider.txt').open('w', encoding='utf-8') as fh:
        fh.write(f'ready {len(ready)} | core-shape cohorts with typed riders >=3: {len(rows)}\n\n')
        for core, members in rows:
            fh.write('=' * 108 + '\n')
            fh.write(f'{len(members)} | ' + ' || '.join(core)[:230] + '\n')
            for c, riders, dests in sorted(members, key=lambda m: m[0]['name']):
                fh.write(f"    {c['name']:<32} | {c['oracle_id']} | "
                         f"{c.get('mana_cost', ''):<14} | "
                         f"{c.get('type_line', '')[:34]:<34} | "
                         f"{c.get('power')}/{c.get('toughness')}\n")
                if riders:
                    for r, d in zip(riders, dests):
                        fh.write(f"        rider {r:<34} -> {d}\n")
        fh.write('\n' + '=' * 108 + '\nUNTYPED RIDERS BLOCKING MEMBERS\n')
        for r, n in untyped.most_common(60):
            fh.write(f'{n:4} {r}\n')
    print(f'ready {len(ready)} | cohorts>=3 {len(rows)}')
    print(f'wrote {OUT / "core_rider.txt"}')


if __name__ == '__main__':
    main()
