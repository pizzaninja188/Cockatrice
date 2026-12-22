# queue-v110 selection

Expanded because queue-v109 is fully delivered (thirteen cards, one consolidated batch gate exit 0,
product commit `5598321aa`, remote `5598321aa164cc70b228b7efc70fec091406020c`) and the run-114 handoff
directs the next session to expand from the current tree. Recomputed against the tree at `01a3d6732`.

## What the v110 scans return

All v109 scan tools were re-run unchanged against the current registry; only the output directory
changed. A new `ready_pool.py` reproduces the v109 ad-hoc ready pool from the same gate so membership
questions can be answered directly.

| Tool | Grouping axis | v110 result |
|---|---|---|
| `fullset_scan.py` | complete normalized clause set (keyword parameters masked) | **1** group at 3+: `protection from`, 8 members, all still unrepresentable |
| `subset_cohorts.py` | shared clause core + at most two independent lines | **27** cores |
| `pair_cores.py` | every 2- and 3-clause subset carried by 3+ cards | **1** core (`enchant creature` + `+X/+X`) |
| `profile.py` | shape and type-line buckets | ready pool **348**, 308 distinct shapes |
| `keyword_sets.py` | exact pure-keyword set after splitting comma-joined lines | 9 pure-keyword cards, 8 sets, **0** at 3+ |

The ready pool fell from 361 to 348 because v109 delivered thirteen cards.

## No exact-shape cohort remains

`fullset_scan` returns the same eight-card `protection from` group each queue has returned since v99,
and every member names a quality `ProtectionQuality` cannot express (`Vampires`, `Werewolves`,
`Zombies`, `Spirits`, `Arcane`, `Kavu`, `Elves`, `Goblins`, `monocolored`, `multicolored`, `red; banding`).
`keyword_sets.py` re-confirms no exact-keyword-set cohort exists at 3+. Every family in this queue is
therefore built on a typed composition rather than an exact text shape, as v106–v109 have been.

## Three families, 11 cards

| Family | Cards | Band | Stable typed shape | Shipped analogue |
|---|---|---:|---|---|
| 01-typecycling-riders | 4 | multi-clause 3–5 | one hand-zone `SearchLibrary` typecycling on a basic land subtype + exactly one rider | Generous Ent / Chartooth Cougar / Spectral Snatcher (cycling action); Drudge Skeletons (`{B}` regenerate) |
| 02-flashback-sorceries | 4 | multi-clause 3–5 | `flashback_cost` + exactly one shipped spell payload | Firebolt / Silent Departure / Bump in the Night (flashback); Bellowing Bruiser // Beat a Path (restriction); Deliberate (scry-draw); Tolarian Winds (hand exchange) |
| 03-defender-activations | 3 | simple 3–10 | printed `Defender` + exactly one shipped battlefield activation | Scarecrow Guide (once-per-turn any-color mana); Manifold Key (unblockable); Akki Drillmaster (tap-only haste grant) |

`revalidation.tsv` records **11 cards, all clean.** Every one is Commander-legal, normal-layout,
single-face, uniquely named in the pinned bulk, present in `build/campaign/source/cards-validation.xml`,
absent from the live registry, review maps and `partial-cards.tsv`, unchecked in `CARDS.md`, and absent
from `blocked.tsv` and `queue-exclusions.txt`.

## Why each family is one family

**01-typecycling-riders.** The shared entry is the exact hand-zone action (mana `{2}` plus discarding
this card, searching for one printed basic land subtype and revealing it). The four members cover four
different subtypes (`Plains`, `Island`, `Mountain`, `Swamp`), so the parameter is proven rather than
repeated, and each adds a different rider: vigilance, flying, haste and a `{B}` regenerate activation.
Twisted Abomination is also the family's ordering case: its regenerate is `activated_abilities[0]` and
the hand-zone cycling is `activated_abilities[1]`.

Rejected from this cohort: **Free Borg Revolutionaries** (basic landcycling is a different filter with no
subtype), and any card whose landcycling subtype is Forest (already delivered by q101-03).

**02-flashback-sorceries.** The shared entry is the face-level flashback alternative cost. The payloads
are deliberately three shapes: a `min: 0, max: 2` combat restriction (two cards), a scry-then-draw
Program, and a linked discard-all/draw-that-many Program. Keeping both restriction cards is deliberate;
they are distinct Oracle identities with distinct flashback costs and the same printed line.

Rejected from this cohort: **Devil's Play** (an X flashback cost is unauthored), and **Marshaling Cry**
(a third printed entry, cycling, makes it a different composition).

**03-defender-activations.** The shared entry is the printed `Defender` keyword, and each member owns
exactly one battlefield activation. The three activation shapes are deliberately different: a
once-per-turn any-color mana ability, a mana-plus-tap combat restriction, and a tap-only keyword grant.

Rejected from this cohort: **Thunder Wall** (Defender and flying plus a `{U}` self-pump — the keyword
count differs), and walls whose only further text is regenerate (owned by q85/q91).

## Cohorts considered and rejected

| Cohort | Size | Why not |
|---|---|---|
| `protection from <quality>` (fullset shape) | 8 | Every member names an unrepresentable quality; unchanged blocked cohort |
| `choose one —` | 11 | Bare mode frame; mode counts and payloads span damage, counter, bounce and pump |
| `cycling {2}` remainder | 3 | Drifting Djinn, Lay Claim and Marshaling Cry each need a different composition |
| `enchant creature` + `+X/+X` | 4 | Three distinct rider shapes and Grafted Identity is a control-change Aura |
| `trample, haste` | 3 | Lightning Serpent, Spark Elemental and Viashino Sandsprinter span three different end-step drawbacks |
| `devoid` | 3 | Slip Through Space, Turn Against and Vestige of Emrakul share only the keyword |
| `lifelink` | 3 | Baleful Ammit, Beloved Princess and Rhox Faithmender share only the keyword |
| `reach` | 3 | Gloomwidow, Haradrim Spearmaster and Silicate Surveyor share only the keyword |

## Verification shape for this batch

Eleven cards over three families is one batch. The batch gate is one consolidated
`run-final-gate.sh` run on the frozen, reviewed tree; each family record cites the same gate id. No
family introduces a new typed contract or a shared-test change, so the batch stays one gate.

## MTG applicability

Every card is Commander-legal. Relevant Comprehensive Rules: CR 702.29a-f (typecycling), 702.20
(vigilance), 702.9 (flying), 702.10a-b (haste), 701.19a-b (regenerate), 702.34a-d (flashback),
509.1b (blocking restrictions), 611.2a/514.2 (until-end-of-turn effects), 701.22a-b (scry), 121.1
(draw), 608.2b (stale targets), 608.2c (printed order), 702.3b (defender), 605.1a/605.3a-b (mana
abilities), 602.1/602.2 (activation), 701.26 (tap) and 611.2a (haste grants). Each is cited in the
card's RON comment and exercised by a named scenario.
