# Queue v104 selection

Expanded because queue-v103 is fully delivered (ten cards, one consolidated batch gate exit 0,
pushed at `85a598ac3`, remote `1def96b8af0aed289d5f9c3f1497b87cec046370`) and the run-103 handoff
directs the next session to expand from the current tree. Recomputed against the tree at
`784bb6cbb`. The eleven cards below total three families; nothing in this queue is delivered yet.

## What the v104 scans return

Every v103 scan was re-run unchanged against the current tree:

| Tool | Grouping axis | v104 result |
|---|---|---|
| `fullset_scan.py` | complete normalized clause set (parameters masked) | **1** group at 3+: `protection from`, 8 members, 6 of which name an unrepresentable quality |
| `core_rider.py` | core clause set + every rider typed | **0** cohorts at 3+ |
| `multi_clause.py` | multiset of 2–3 core clause shapes | **0** cohorts at 3+ |
| `param_payload.py` | single core payload, integers masked | **0** cohorts at 3+ |
| `keyword_pairs.py` | pure-keyword cards by keyword set | **8** pairs, all exactly 2 (below floor) |
| `subset_cohorts.py` | shared clause core + at most two independent lines | **40** cores |

`profile.py` puts the ready pool at 416 cards over 363 distinct shapes. Every selected family is
drawn from the 40 subset cores and admits only members whose every clause composes already-shipped
typed entries.

## Three families, 11 cards

| Family | Cards | Band | Stable typed shape | Shipped analogue |
|---|---|---:|---|---|
| 01-pump-riders | 5 | multi-clause 3–5 | `costs: [Mana("{R}")]` + `PumpTarget(power: 1, toughness: 0, subject: Source)` | Sandstone Warrior (the pump), Honor Guard / Tower Drake (the off-colour pump), Hill Gigas (Mountaincycling), Nebula Dragon (ETB any-target damage), Hulking Cyclops (can't block) |
| 02-discard-additional | 3 | multi-clause 3–5 | `additional_costs: [DiscardCard]` + one shipped payload | Thrill of Possibility / Laughing Mad (the cost), Divination (draw two), Demon's Grasp (the -5/-5), Earth Rift / Resentful Revelation (flashback) |
| 03-etb-modal-choose-one | 3 | multi-clause 3–5 | triggered `modal: (min_modes: 1, max_modes: 1)` with two shipped payloads | Downwind Ambusher / Qutrub Forayer (the modal trigger), Trufflesnout (the self counter), Drill Too Deep (artifact destroy), Subtle Strike / Karai's Technique (the pumps) |

`revalidation.tsv` records **11 cards, all clean.** Every one is Commander-legal, normal-layout,
single-face, uniquely named in the pinned bulk, present in
`build/campaign/source/cards-validation.xml`, absent from the live registry, review maps and
`partial-cards.tsv`, unchecked in `CARDS.md`, and absent from `blocked.tsv` and
`queue-exclusions.txt`. Identity is unchanged between the tree bulk and the campaign pin.

## Why each family is one family

**01-pump-riders.** The shared entry is the exact reviewed Sandstone Warrior activated pump,
`costs: [Mana("{R}")]` + `PumpTarget(power: 1, toughness: 0, subject: Source)` — a source-only,
untargeted, until-end-of-turn pump. The riders are four unrelated shipped entries: a hand-zone
Mountaincycling ability (Hill Gigas), a source-only combat restriction (Hulking Cyclops), an ETB
any-target damage trigger (Nebula Dragon), and a second off-colour pump (Honor Guard, Tower Drake,
Killer Bees). Stone Kavu and Viashivan Dragon print *two* pumps with different printed costs; the
registry test pins both as separate abilities so a future single-parameter collapse fails.

**02-discard-additional.** The shared entry is exactly the reviewed Thrill of Possibility mandatory
`additional_costs: [DiscardCard]`, the flat cost that needs no announced receipt. The payloads are
three unrelated shipped entries: draw two (Divination), the -5/-5 shrink (Demon's Grasp), and draw
two plus a face-level `flashback_cost` (Earth Rift, Resentful Revelation). The two draw-two members
print identical cast text and differ only by flashback, so the registry test asserts they stay two
definitions. Grouping on normalized Oracle text alone would merge them.

**03-etb-modal-choose-one.** The shared entry is exactly one `WhenSelfEntersBattlefield` trigger with
`modal: Some((min_modes: 1, max_modes: 1, modes: [..]))`, the reviewed Downwind Ambusher shape. Each
mode owns one shipped single-effect payload: a self +1/+1 counter (Trufflesnout), artifact destroy
(Drill Too Deep), a targeted pump (Subtle Strike, Karai's Technique), or the turn-scoped
damaged-this-turn destroy (Downwind Ambusher itself). The three cards' second modes differ in type,
not just magnitude, so the registry test pins the distinguishing field per card.

## Cohorts considered and rejected

| Cohort | Size | Why not |
|---|---:|---|
| `protection from <quality>` | 8 | Still only 2 of 8 name a colour or card type `ProtectionQuality` can express. Top capability gap, unchanged since v99. |
| `flash` + rider (12 ready) | 12 | The shared entry is one keyword; the riders are unrelated. Keyword-list problem. |
| `flying` + rider (56 ready) | 56 | Same keyword-list problem; too broad to be one typed composition. |
| `{R}: +1/+0` pump with Mountaincycling (2) | 2 | Below the multi-clause floor of 3 once Chartooth Cougar is the only member that also prints the cycle. Kept inside 01 because the family's shared entry is the pump, not the cycle. |
| `discard a card` additional cost, four ready | 4 | `Mardu Outrider` prints only the cost and a vanilla body with no separate payload line; it would be a one-clause card in a composition band. Excluded, not blocked. |
| `enchant creature` + pump (4) | 4 | The riders are an ETB life gain, a control effect, madness, and a graveyard return. Two of those (`Grafted Identity`, `Senseless Rage`) add a cost or keyword that is not part of the shared shape, and the group would fragment. |
| `additional cost: sacrifice a creature` (3) | 3 | `Infernal Plunge` needs mana production in a spell body, which is a blocked shape (#521); `Demon of Catastrophes` is a vanilla body with no second line. |

## Family ordering and canaries

1. **01-pump-riders** — canary simplest Pygmy Pyrosaur (one pump plus the block restriction), canary
   hardest Tyrant of Kher Ridges (the ETB any-target damage beside the pump).
2. **02-discard-additional** — canary simplest Wild Guess (cost plus draw two), canary hardest
   Electric Revelation (the additional cost must be paid again on the flashback cast).
3. **03-etb-modal-choose-one** — canary simplest Tormentor Exarch (two targeted pumps), canary hardest
   Hooded Assassin (the turn-scoped damaged-this-turn predicate).

## Pinned sources

- Tree bulk `oracle-cards.jsonl.gz`, SHA-256
  `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6`.
- Campaign pin `/tmp/scryfall-analysis/oracle-cards.jsonl.gz`, SHA-256
  `a9a2fd3b550cc5cff4cec9bbc82aaf5fb8e3f781b4b95a896a0d94c15dce7853`.
- Pinned rulings `build/campaign/source/rulings.jsonl.gz`, SHA-256
  `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`, matching its own
  `.meta.json`.

**Hash discrepancy recorded a tenth time:** the campaign brief states the pinned rulings SHA-256 as
`3ee07dbf…`. No file in the tree has that hash; `build/campaign/source/rulings.jsonl.gz` hashes to
`84f4c793…`, which its own `.meta.json` records and every queue script since v95 asserts. The brief
forbids fetching or switching the pinned rulings, so the on-disk file is used and its hash asserted.

`prepare.py` asserts all three hashes, then asserts every selected card is identical on the identity
tuple (mana cost, type line, power, toughness, Oracle text) under both bulks. **All 11 pass.** No card
was fetched or re-pinned.
