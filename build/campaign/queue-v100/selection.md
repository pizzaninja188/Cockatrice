# Queue v100 selection

Expanded because queue-v99 is fully delivered (13 cards, one consolidated gate exit 0, pushed at
`257b5754d`, remote `257b5754d5e69f50a6b36ecb4f6e08f6fc465a51`).

## What the v99 scans now return

Every exact-shape axis was re-run unchanged against the current tree:

| Tool | Grouping axis | v100 result |
|---|---|---|
| `fullset_scan.py` | complete normalized clause set (parameters masked) | **1** group at 3+: `protection from`, 8 members, 6 of which name an unrepresentable quality |
| `core_rider.py` | core clause set + every rider typed | **0** cohorts at 3+ |
| `multi_clause.py` | multiset of 2–3 core clause shapes | **0** cohorts at 3+ |
| `param_payload.py` | single core payload, integers masked | **0** cohorts at 3+ |
| `keyword_pairs.py` | pure-keyword cards by keyword set | **8** pairs, all exactly 2 (below floor) |
| `analogue_fast.py` (new) | closest shipped analogue by Jaccard ≥ 0.5 | 21 clusters, adjudicated |

`profile.py` shows 455 ready cards occupying 396 distinct clause-shape sets.

## The new axis: seeded subset cohorts

`subset_cohorts.py` (new) takes every clause shape carried by 3+ ready cards, intersects the
carriers' shape sets to get the shared core, and keeps the members that add at most two lines beyond
it. That is the campaign's family definition — a stable typed shape plus independent typed riders —
and it finds 54 cores. The three selected are the ones whose every member composes only shipped
typed entries and whose riders each have a shipped destination.

## Three families, 11 cards

| Family | Cards | Band | Stable typed shape | Shipped analogue |
|---|---:|---|---|---|
| 01-convoke-spells | 5 | multi-clause 3–5 | `keywords: [Convoke]` + one payload | Overwhelm, Gather Courage, Stoke the Flames |
| 02-tutor-sorceries | 3 | multi-clause 3–5 | `SearchLibrary(filter: None, destination: Hand)` + rider | Demonic Tutor, Mystical Tutor |
| 03-destroy-creature-or-planeswalker | 3 | multi-clause 3–5 | `Destroy(Chosen(Creature \| Planeswalker))` + announced cost | Dreadbore, Deadly Derision |

See `revalidation.tsv`: **11 cards, all clean.** Every one is Commander-legal, normal-layout,
single-face, uniquely named in both pins, present in `build/campaign/source/cards-validation.xml`,
absent from the live registry, review maps and `partial-cards.tsv`, unchecked in `CARDS.md`, and
absent from `blocked.tsv` and `queue-exclusions.txt`.

## Why each family is one family

**01-convoke-spells.** Convoke is a real `Keyword` variant the payment engine reads from the face.
The payload is a per-card parameter, not a shared clause, so this is deliberately **not** split by
payload colour: the band's "multi-clause composition" is exactly "one shared entry plus independent
typed riders". All five payloads ship already (Draw, Destroy, GainLife, PreventAllCombatDamageTurn,
disjunctive Destroy), so no member introduces a new contract.

**02-tutor-sorceries.** The unrestricted tutor is one typed shape (`filter: None`, destination hand,
shuffle) that Demonic Tutor and Mystical Tutor ship. The riders are nothing, printed cycling, and a
mandatory sacrifice — three independent typed entries. Three cards is inside the 3–5 band.

**03-destroy-creature-or-planeswalker.** Both the payload and the announced-cost vocabulary ship.
The family parameter is the announced-cost shape, and both printed orders of the mana/sacrifice pair
are represented — the exact distinction a normalized-Oracle-text grouping would collapse, which is
why the band instruction "do not merge different activation costs merely because normalization
collapses their symbols" applies here in the announced-cost form.

## Cohorts considered and rejected

| Cohort | Size | Why not |
|---|---:|---|
| `protection from <quality>` | 8 | Only 2 of 8 name a colour or card type `ProtectionQuality` can express; the other 6 need a subtype leaf or a colour-count leaf. Still the top capability gap. Unchanged from v99. |
| `Creatures you control have haste` (Samut, Fires of Yavimaya, Emblem of the Warmind) | 3 | Samut is a creature, the other two are enchantments; Emblem is an Aura with an `enchant` line that has no authored analogue in the registry, so it is not a clean three-member composition. |
| `Wither` (Boggart Ram-Gang, Juvenile Gloomwidow, Oona's Gatewarden, Rustrazor Butcher) | 4 | Every rider ships, but the shared entry alone is a single keyword; the cohort is a keyword list rather than a multi-clause composition, and the band's "simple single-primitive" slot is for 3–10 cards of ONE primitive — this qualifies only if the riders are ignored. Held rather than forced. |
| `Trample, haste` + end-step sacrifice/return | 4 | Lightning Serpent needs an `{X}` entry-counter clause that none of the others print; the shared core is two keywords, and the members' riders differ in kind (sacrifice vs return vs cycling). |
| `Enchanted creature gets +N/+N` auras | 4 | Grafted Identity and Yavimaya's Embrace are `ControlEnchanted` cards whose `enchant creature` line has no authored analogue; the cohort is not clean. |
| `Flashback` cohort | 3+ | Abandon the Post and Nightbird's Clutches share text, but Electric Revelation's discard-draw payload is unrelated; the shared entry is the flashback cost, which is a keyword-line parameter rather than a typed shape with a common payload. |
| `Forestcycling` triad | 3 | Elvish Aberration, Timberland Ancient and Wirewood Guardian differ in every other line; the shared entry is one keyword and each rider is independent, so it is the same "keyword list" problem as Wither. |

## Family ordering and canaries

1. **01-convoke-spells** — canary Meeting of Minds (no target, one amount), hardest Sundering Vitae
   (disjunctive filter where neither branch is a creature).
2. **02-tutor-sorceries** — canary Diabolic Tutor (no rider), hardest Razaketh's Rite (second zone,
   second typed entry).
3. **03-destroy-creature-or-planeswalker** — canary Powerstone Fracture (one announced option),
   hardest Spark Harvest (two alternatives, the only pinned ruling, coloured surcharge).

## Pinned sources

- Tree bulk `oracle-cards.jsonl.gz`, SHA-256
  `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6`.
- Campaign pin `/tmp/scryfall-analysis/oracle-cards.jsonl.gz`, SHA-256
  `a9a2fd3b550cc5cff4cec9bbc82aaf5fb8e3f781b4b95a896a0d94c15dce7853`.
- Pinned rulings `build/campaign/source/rulings.jsonl.gz`, SHA-256
  `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`, matching its own
  `.meta.json`.

**Discrepancy recorded a sixth time:** the campaign brief states the pinned rulings SHA-256 as
`3ee07dbf…`. No file in the tree has that hash; `build/campaign/source/rulings.jsonl.gz` hashes to
`84f4c793…`, which its own `.meta.json` records and every queue script since v95 asserts. The brief
forbids fetching or switching the pinned rulings, so the on-disk file is used and its hash asserted.

`prepare.py` asserts all three hashes, then asserts every selected card is identical on the identity
tuple (mana cost, type line, power, toughness, Oracle text) under both bulks. **All 11 pass.** No
card was fetched or re-pinned.
