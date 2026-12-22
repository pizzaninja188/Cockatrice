# Queue v103 selection

Expanded because queue-v102 is fully delivered (nine cards, one consolidated batch gate exit 0,
pushed at `b134c4e17`, remote `b134c4e1725aed05abae54293493b2de6f34520c`) and the run-102 handoff
directs the next session to expand from the current tree. Recomputed against the tree at
`ac6f7ed15`. The ten cards below total three families; nothing in this queue is delivered yet.

## What the v103 scans return

Every v102 scan was re-run unchanged against the current tree:

| Tool | Grouping axis | v103 result |
|---|---|---|
| `fullset_scan.py` | complete normalized clause set (parameters masked) | **1** group at 3+: `protection from`, 8 members, 6 of which name an unrepresentable quality |
| `core_rider.py` | core clause set + every rider typed | **0** cohorts at 3+ |
| `multi_clause.py` | multiset of 2–3 core clause shapes | **0** cohorts at 3+ |
| `param_payload.py` | single core payload, integers masked | **0** cohorts at 3+ |
| `keyword_pairs.py` | pure-keyword cards by keyword set | **8** pairs, all exactly 2 (below floor) |
| `subset_cohorts.py` | shared clause core + at most two independent lines | **44** cores |

`profile.py` puts the ready pool at 426 cards over 372 distinct shapes. Every selected family is
drawn from the 44 subset cores and admits only members whose every clause composes already-shipped
typed entries.

## Three families, 10 cards

| Family | Cards | Band | Stable typed shape | Shipped analogue |
|---|---|---:|---|---|
| 01-modal-one-or-both | 4 | multi-clause 3–5 | `modal_spell: (min_modes: 1, max_modes: 2)` with exactly two legacy single-effect modes and no cast-cost group | Perfect Intimidation (the modal shape), Tap/DamageTarget/PumpTarget/PutCounters/Exile single-mode payloads |
| 02-any-color-rocks | 3 | multi-clause 3–5 | `costs: [Mana("{2}")]` + `ProduceMana` five colors, no tap symbol, plus one rider | Prismite / Letter of Acceptance (the ability), Ichor Wellspring (ETB draw), Honored Heirloom (optional graveyard exile), Fervor (vigilance is a printed keyword) |
| 03-end-step-elementals | 3 | simple single-primitive 3–10 | `AtBeginningOfEndStep(player: AnyPlayer)` + `Sacrifice(subject: Source)`, plus printed keywords | Ball Lightning / Glitterfang (the trigger shape) |

`revalidation.tsv` records **10 cards, all clean.** Every one is Commander-legal, normal-layout,
single-face, uniquely named in the pinned bulk, present in
`build/campaign/source/cards-validation.xml`, absent from the live registry, review maps and
`partial-cards.tsv`, unchecked in `CARDS.md`, and absent from `blocked.tsv` and
`queue-exclusions.txt`. Identity is unchanged between the tree bulk and the campaign pin.

## Why each family is one family

**01-modal-one-or-both.** The shared entry is the exact `modal_spell` object: one or two chosen
modes, exactly two modes, each with one legacy `effects` list and one single-target group, and no
`cast_cost_groups`. That is the shape Perfect Intimidation, Karai's Technique and Rustler Rampage
ship. The payloads are four different shipped single-effect shapes (a symmetric pump, an asymmetric
pump, a tap, an any-target damage, and two type-filtered exiles), so the cohort is a composition
rather than a keyword list. Winterflame and Artful Takedown share the tap mode but differ in the
second payload, and Crush Contraband uses two distinct permanent-type filters; the registry test
pins those differences so a future collapse fails.

**02-any-color-rocks.** The shared entry is exactly one `costs: [Mana("{2}")]` + `ProduceMana` for
all five colors, the reviewed Prismite ability, which has no tap symbol and therefore no summoning
sickness interaction. The riders are a printed vigilance keyword, an enters draw, and an optional
single-card graveyard exile, which are three unrelated shipped typed entries. Grouping on the
normalized Oracle text alone would have merged these with the `{T}: Add one mana of any color` cycle
already delivered in queue-v21; the untapped cost is the distinguishing typed contract, and the
family record and test assert it.

**03-end-step-elementals.** The shared entry is exactly one `AtBeginningOfEndStep(player: AnyPlayer)`
trigger with `Sacrifice(subject: Source)` and no intervening-if and no targeting, the Ball Lightning
shape. The only variation is the printed keyword list (haste; trample+haste; trample+lifelink+haste).
The family is a "one static entry replacement, one keyword, one activated mana ability, one simple
spell effect" simple cohort by mechanics, and the canaries prove the keywords are functional rather
than merely stored.

## Cohorts considered and rejected

| Cohort | Size | Why not |
|---|---:|---|
| `protection from <quality>` | 8 | Still only 2 of 8 name a colour or card type `ProtectionQuality` can express. Top capability gap, unchanged since v99. |
| `Choose one or both` (38 ready) | 38 | Admitting all of them would merge unrelated payloads and mode counts. The selected four are the only ones whose both modes are shipped single-effect payloads with no cast cost. `Saheli's Artistry`, `Settle Beyond Reality` and the graveyard-return pair need multi-card programs or tournament-only filters. |
| `{2}: Add one mana of any color` (5 ready) | 5 | `Urn of Godfire`'s rider is a `{6}, {T}, Sacrifice: Destroy target creature or enchantment`, whose activation cost differs from the shared ability and drops it out of the band's simple shape; `Stonework Packbeast`'s rider is a pure type-adding static whose printed line ("is also a Cleric, Rogue, Warrior, and Wizard") is a continuous type change, not a keyword. The three admitted members are the ones whose rider is a shipped destination. `Arcum's Astrolabe` was rejected because its printed cost is `{S}`, so its identity includes a snow mana symbol that no other member prints. |
| End-step sacrifice creatures (14 ready) | 14 | Most print an additional trigger or a reanimation clause (`Hell's Thunder` and `Hellspark Elemental` print unearth; `Blistering Firecat` prints morph; `Impetuous Devils` prints a must-block trigger; `Ichorid` prints a graveyard upkeep trigger). The three admitted are the ones whose entire non-land text is keywords plus the shared trigger. |
| `Flying` + rider (56) | 56 | The shared entry is one keyword; admitting it would be a keyword list, not a composition. |
| Cascade creatures | 8 | The shared entry is the `Cascade` spell keyword and the riders are unrelated; already covered as a rider by q41/q96/q97. |
| `Flash` + rider (13) | 13 | Flash is a keyword rider and the members' other lines are unrelated; keyword-list problem. |

## Family ordering and canaries

1. **01-modal-one-or-both** — canary simplest Subtle Strike (one mode pair, one target), hardest
   Crush Contraband (two distinct type filters plus the 2018-10-05 stale-target ruling).
2. **02-any-color-rocks** — canary simplest Energy Refractor (one rider, no body), hardest
   Crossroads Candleguide (optional graveyard exile target then the mana ability).
3. **03-end-step-elementals** — canary simplest Arc Runner (one keyword plus the trigger), hardest
   Spark Trooper (three keywords, each proven functional).

## Pinned sources

- Tree bulk `oracle-cards.jsonl.gz`, SHA-256
  `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6`.
- Campaign pin `/tmp/scryfall-analysis/oracle-cards.jsonl.gz`, SHA-256
  `a9a2fd3b550cc5cff4cec9bbc82aaf5fb8e3f781b4b95a896a0d94c15dce7853`.
- Pinned rulings `build/campaign/source/rulings.jsonl.gz`, SHA-256
  `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`, matching its own
  `.meta.json`.

**Hash discrepancy recorded a ninth time:** the campaign brief states the pinned rulings SHA-256 as
`3ee07dbf…`. No file in the tree has that hash; `build/campaign/source/rulings.jsonl.gz` hashes to
`84f4c793…`, which its own `.meta.json` records and every queue script since v95 asserts. The brief
forbids fetching or switching the pinned rulings, so the on-disk file is used and its hash asserted.

`prepare.py` asserts all three hashes, then asserts every selected card is identical on the identity
tuple (mana cost, type line, power, toughness, Oracle text) under both bulks. **All 10 pass.** No card
was fetched or re-pinned.
