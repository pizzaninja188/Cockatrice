# Queue v105 selection

Expanded because queue-v104 is fully delivered (eleven cards, one consolidated batch gate exit 0,
pushed at `a6f19d7e9`, remote `a6f19d7e99dbcf9c82841b50ff58f4edefaf75d0`) and the run-109 handoff
directs the next session to expand from the current tree. Recomputed against the tree at
`b99bfb8ee`. The twelve cards below total three families; nothing in this queue is delivered yet.

## What the v105 scans return

Every v104 scan was re-run unchanged against the current tree (only the output directory changed):

| Tool | Grouping axis | v105 result |
|---|---|---|
| `fullset_scan.py` | complete normalized clause set (parameters masked) | **1** group at 3+: `protection from`, 8 members, 6 of which name an unrepresentable quality |
| `core_rider.py` | core clause set + every rider typed | **0** cohorts at 3+ |
| `multi_clause.py` | multiset of 2–3 core clause shapes | **0** cohorts at 3+ |
| `param_payload.py` | single core payload, integers masked | **0** cohorts at 3+ |
| `keyword_pairs.py` | pure-keyword cards by keyword set | **8** pairs, all exactly 2 (below floor) |
| `subset_cohorts.py` | shared clause core + at most two independent lines | **37** cores |

`profile.py` puts the ready pool at 405 cards over 353 distinct shapes. Every selected family is
drawn from the 37 subset cores and admits only members whose every clause composes already-shipped
typed entries.

## Three families, 12 cards

| Family | Cards | Band | Stable typed shape | Shipped analogue |
|---|---|---:|---|---|
| 01-modal-restricted-destroy | 3 | multi-clause 3–5 | `modal_spell(min_modes: 1, max_modes: 1, modes: [restricted-creature Destroy, permanent-type Destroy])` | Plummet / Tangletrap / Demystify / Valorous Stance |
| 02-colorless-land-riders | 4 | simple cohort 3–10 | `costs: [Tap]` + `effect: [ProduceMana(options: [(c: 1)])]` on a `Land` face | Saltcrusted Steppe, Talisman of Progress |
| 03-payload-then-draw | 5 | multi-clause 3–5 | one shipped targeting payload effect at index 0 plus `Draw(count: 1)` at index 1 | Eject (return + draw), Divination (draw) |

`revalidation.tsv` records **12 cards, all clean.** Every one is Commander-legal, normal-layout,
single-face, uniquely named in the pinned bulk, present in
`build/campaign/source/cards-validation.xml`, absent from the live registry, review maps and
`partial-cards.tsv`, unchecked in `CARDS.md`, and absent from `blocked.tsv` and
`queue-exclusions.txt`. Identity is unchanged between the tree bulk and the campaign pin.

## Why each family is one family

**01-modal-restricted-destroy.** The shared entry is exactly the one-mode `modal_spell` shape
Reckless Air Strike and Tangletrap ship, with mode 1 always `Destroy(subject: Chosen((kind:
Creature, <one printed characteristic filter>)))` and mode 2 always `Destroy(subject:
Chosen((kind: AnyPermanent, permanent_types: [<one printed type>])))`. Grouping on normalized text
alone would merge these into the 14-member `choose one` core; the family is narrower because the
*mode shape* is fixed. The filters are the distinguishing parameter: a keyword (`Flying`) on two
members and a numeric toughness bound on the third, and the type is `Enchantment` on two and
`Artifact` on one. `Command Decision` prints a draw-rider second mode and is a different mode shape,
so it is left in the pool rather than merged.

**02-colorless-land-riders.** The shared entry is exactly the reviewed `costs: [Tap]` +
`ProduceMana(options: [(c: 1)])` colorless mana ability from Saltcrusted Steppe and Talisman of
Progress. Every rider is a separate shipped entry in a different zone or with a different cost:
sacrifice-for-any-color (Abandoned Outpost's second ability), hand-zone cycling (Lay Waste / Yoked
Plowbeast), and `{T}, Tap an untapped creature you control` for any color (Loam Dryad / Saruli
Caretaker / Springleaf Drum) printed twice. The two tap-a-creature members print byte-identical
abilities and are kept as two definitions; the registry test asserts both exist rather than
collapsing them. Archaeological Dig is included even though it is the only member with no
enters-tapped line, because the family's shared entry is the mana ability, not the entry
replacement.

**03-payload-then-draw.** The shared entry is a two-effect printed order: a shipped targeting
payload at effect index 0 and the shipped `Draw(count: 1)` at index 1, with the targeting group
naming only effect 0. Eject ships exactly this composition with `ReturnToOwnersHand` + `Draw`. The
payloads are five different shipped effects (target-player lifegain, graveyard creature return,
nonland permanent return, artifact-or-enchantment exile, up-to-two graveyard return), so the family
is the composition and the stale-target rule, not a keyword list. The two pinned rulings
(Leave in the Dust 2017-02-09, True Love's Kiss 2019-10-04) both state that an illegal sole target
means the whole spell does not resolve, so the draw is skipped; that is the family's hardest
semantic path and the reason the members belong together.

## Cohorts considered and rejected

| Cohort | Size | Why not |
|---|---:|---|
| `protection from <quality>` | 8 | Still only 2 of 8 name a colour or card type `ProtectionQuality` can express. Top capability gap, unchanged since v99. |
| `flying` + rider (54 ready) | 54 | The shared entry is one keyword; the riders are unrelated. Keyword-list problem. |
| `enchant creature` + rider (22) | 22 | Shared entry is the Aura attach; riders span control magic, madness, flash, shroud and graveyard return. Two members add an additional cost or a keyword outside the shared shape. |
| `draw a card.` + rider (15) | 15 | Too broad on its own — the draw line is the shared entry for unrelated spells. The selected 03 family is the narrower one that additionally shares a targeting payload at index 0 and the stale-target draw suppression. |
| `choose one -` (14) | 14 | The bare modal frame is not a typed composition; mode shapes differ across all 14. The selected 01 family fixes the mode shape. |
| `{t}: add {c}.` (7) | 7 | Two members are nonland permanents whose mana ability is a rider on a creature or artifact body. The selected 02 family is the four `Land` members only, plus Blasted Landscape's cycling. |
| `cycling {2}` (7) | 7 | Blasted Landscape is the only member whose other printed ability is a mana ability; the rest are spells or bodies. Folded into 02 as a rider instead. |
| `first strike` / `wither` / `deathtouch` / `menace` cohorts | 3–6 each | Keyword-list problem: the shared entry is one keyword and every rider is unrelated. |

## Family ordering and canaries

1. **01-modal-restricted-destroy** — canary simplest Crushing Canopy (flying creature or
   enchantment), canary hardest Destroy Evil (the toughness filter is rechecked at resolution and
   the other mode must still resolve when one target goes stale).
2. **02-colorless-land-riders** — canary simplest Blasted Landscape (colorless mana plus cycling),
   canary hardest Holdout Settlement (tap an untapped creature you control as part of the cost, plus
   the pinned ruling that the tapped creature need not have been controlled since the turn began).
3. **03-payload-then-draw** — canary simplest Healing Hands (target player gains 4 life, then draw),
   canary hardest True Love's Kiss (exile artifact or enchantment, then draw, and the pinned ruling
   that a stale target suppresses the draw).

## Pinned sources

- Tree bulk `oracle-cards.jsonl.gz`, SHA-256
  `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6`.
- Campaign pin `/tmp/scryfall-analysis/oracle-cards.jsonl.gz`, SHA-256
  `a9a2fd3b550cc5cff4cec9bbc82aaf5fb8e3f781b4b95a896a0d94c15dce7853`.
- Pinned rulings `build/campaign/source/rulings.jsonl.gz`, SHA-256
  `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`, matching its own
  `.meta.json`.

**Hash discrepancy recorded an eleventh time:** the campaign brief states the pinned rulings SHA-256
as `3ee07dbf…`. No file in the tree has that hash; `build/campaign/source/rulings.jsonl.gz` hashes to
`84f4c793…`, which its own `.meta.json` records and every queue script since v95 asserts. The brief
forbids fetching or switching the pinned rulings, so the on-disk file is used and its hash asserted.

`prepare.py` asserts all three hashes, then asserts every selected card is identical on the identity
tuple (mana cost, type line, power, toughness, Oracle text) under both bulks. **All 12 pass.** No
card was fetched or re-pinned.
