# Queue v102 selection

Expanded because queue-v101 is fully delivered (12 cards, one batch gate exit 0, pushed at
`64653ee25`, remote `64653ee25929c0183c872fcf23acd1162b4290a7`) and master merged the campaign at
`79c2ef62b`. Recomputed against the current tree at `97a7744ed`. The nine cards below are authored,
reviewed once, and awaiting the consolidated batch gate; nothing in this queue is delivered yet.

## What the v102 scans return

Every v101 scan was re-run unchanged against the current tree:

| Tool | Grouping axis | v102 result |
|---|---|---|
| `fullset_scan.py` | complete normalized clause set (parameters masked) | **1** group at 3+: `protection from`, 8 members, 6 of which name an unrepresentable quality |
| `core_rider.py` | core clause set + every rider typed | **0** cohorts at 3+ |
| `multi_clause.py` | multiset of 2–3 core clause shapes | **0** cohorts at 3+ |
| `param_payload.py` | single core payload, integers masked | **0** cohorts at 3+ |
| `keyword_pairs.py` | pure-keyword cards by keyword set | **8** pairs, all exactly 2 (below floor) |
| `subset_cohorts.py` | shared clause core + at most two independent lines | **46** cores |

`profile.py` shows the ready pool at 435 cards occupying 380 distinct clause-shape sets. Every
selected family is drawn from the 46 subset cores and admits only members whose every clause composes
already-shipped typed entries.

## Three families, 9 cards

| Family | Cards | Band | Stable typed shape | Shipped analogue |
|---|---|---:|---|---|
| 01-devoid-exile | 3 | multi-clause 3–5 | face-level `CharacteristicDefiningAbility::Devoid` + one shipped exile/damage payload | Reality Hemorrhage (Devoid), Reaver Ambush / Taken by Nightmares (exile), Obliterating Bolt (damage + turn-scoped exile) |
| 02-raid-counters | 3 | multi-clause 3–5 | `EntersWithCounters(+1/+1, Conditional(ForPlayers(Controller, Any, AttackedThisTurn)))` + one shipped rider | Swaggering Corsair (the raid static), Giltgrove Stalker (the power-declared blocker restriction) |
| 03-sac-cost-removal | 3 | multi-clause 3–5 | `additional_costs: [SacrificePermanent(creature you control)]` + one shipped removal payload | Collateral Damage (the cost), Dakmor Plague (DamageAll), Certain Death / Hideous End (Destroy + controller drain) |

`revalidation.tsv` records **9 cards, all clean.** Every one is Commander-legal, normal-layout,
single-face, uniquely named in both pins, present in `build/campaign/source/cards-validation.xml`,
absent from the live registry, review maps and `partial-cards.tsv`, unchecked in `CARDS.md`, and
absent from `blocked.tsv` and `queue-exclusions.txt`.

## Why each family is one family

**01-devoid-exile.** The shared entry is the reviewed face-level `Devoid` CDA that Reality Hemorrhage,
From Beyond and Emrakul's Messenger ship, plus exactly one exile/damage payload. The payloads are
three distinct typed shapes: a filtered exile (`power AtMost 3`), an unfiltered exile, and
damage-plus-turn-scoped-exile. Grouping on the normalized Oracle text alone would have split off the
damage member; the typed CDA is what makes this one stable shape. The pinned 2024-06-07
"would die this turn for any reason" ruling is the semantic core of the hardest member, and the
family scenario destroys the damaged creature with a second spell to prove it.

**02-raid-counters.** The shared entry is the reviewed raid counter static
`EntersWithCounters(counter: PlusOnePlusOne, amount: Conditional(ForPlayers(Relative(Controller), Any,
AttackedThisTurn), 1, 0))` — the same typed shape Swaggering Corsair ships. The riders are a printed
first-strike keyword, a printed flying keyword, and a power-declared blocker restriction, so the
cohort is a composition rather than a keyword list. The two pinned 2024-11-08 raid rulings (the
turn-wide memory, and "cares only that you attacked") are both directly asserted.

**03-sac-cost-removal.** The shared entry is exactly one mandatory additional sacrifice of a creature
you control — the reviewed `additional_costs` shape from Collateral Damage, Village Rites and
Altar's Reap — plus one removal payload: targeted creature damage, an untargeted creature sweep, and
destroy-plus-controller-drain. The band's "do not merge different activation costs" caution is
respected because the only varying parameter is the *payload*, not a cost: all three print the
identical sacrifice line, and the test asserts that identity.

## Cohorts considered and rejected

| Cohort | Size | Why not |
|---|---:|---|
| `protection from <quality>` | 8 | Only 2 of 8 name a colour or card type `ProtectionQuality` can express. Top capability gap, unchanged since v99. |
| `Choose one —` modal spells | 14 | Members differ in mode count, mode types, and several modes need unimplemented leaves (e.g. Consult the Necrosages' target-player discard-draw pair). Not one stable typed shape. |
| `Flying` + rider (57 members) | 57 | The shared entry is one keyword; admitting it would be a keyword list, not a composition. |
| Cascade creatures (Bloodbraid Elf, Boarding Party, Heralds of Tzeentch) | 8 | The shared entry is the `Cascade` spell keyword, and the riders are unrelated; this is the keyword-list problem, and the delivered q41/q96/q97 cohorts already cover cascade as a rider. |
| `{T}: Add {C}` + rider (Archaeological Dig, Blasted Landscape, …) | 7 | The shared mana ability is one primitive and the riders are unrelated lands/artifacts; also splits a land cycle across types. |
| `as an additional cost … sacrifice a creature` (Demon of Catastrophes, Infernal Plunge, Launch Party, …) | 6 | Deliberately split: this family admits only the three whose payload is removal. `Infernal Plunge` would need `ProduceMana` in a spell body (blocked shape), and `Demon of Catastrophes` is a creature with a `{2}{B}{B}` body whose only non-keyword line is the cost, so it has no removal payload to compose with. The rest were rejected individually rather than admitting a partial card. |
| `Flash` + rider (13 members) | 13 | Flash is a keyword rider, and the members' other lines are unrelated instants/auras; keyword-list problem. |

## Family ordering and canaries

1. **01-devoid-exile** — canary Complete Disregard (one target, one filter, the shared CDA), hardest
   Fanged Flames (two entries on one group, plus the turn-scoped replacement).
2. **02-raid-counters** — canary Rigging Runner (shared static plus one keyword), hardest War-Name
   Aspirant (two statics, one of them a power-declared combat restriction).
3. **03-sac-cost-removal** — canary Fiery Conclusion (shared cost plus one targeted damage), hardest
   Launch Party (shared cost plus destroy and controller drain).

## Pinned sources

- Tree bulk `oracle-cards.jsonl.gz`, SHA-256
  `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6`.
- Campaign pin `/tmp/scryfall-analysis/oracle-cards.jsonl.gz`, SHA-256
  `a9a2fd3b550cc5cff4cec9bbc82aaf5fb8e3f781b4b95a896a0d94c15dce7853`.
- Pinned rulings `build/campaign/source/rulings.jsonl.gz`, SHA-256
  `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`, matching its own
  `.meta.json`.

**Hash discrepancy recorded an eighth time:** the campaign brief states the pinned rulings SHA-256 as
`3ee07dbf…`. No file in the tree has that hash; `build/campaign/source/rulings.jsonl.gz` hashes to
`84f4c793…`, which its own `.meta.json` records and every queue script since v95 asserts. The brief
forbids fetching or switching the pinned rulings, so the on-disk file is used and its hash asserted.

`prepare.py` asserts all three hashes, then asserts every selected card is identical on the identity
tuple (mana cost, type line, power, toughness, Oracle text) under both bulks. **All 9 pass.** No card
was fetched or re-pinned.
