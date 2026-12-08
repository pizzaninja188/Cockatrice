# Queue v109 selection

Expanded because queue-v108 is fully delivered (nine cards, one consolidated batch gate exit 0,
product commit `26bf61d3e`, evidence `6d92cb48`, remote `f482d0a3`) and the run-113 handoff directs
the next session to expand from the current tree. Recomputed against the tree at `651190064`.

## What the v109 scans return

All v108 scan tools were re-run unchanged against the current registry; only the output directory
changed.

| Tool | Grouping axis | v109 result |
|---|---|---|
| `fullset_scan.py` | complete normalized clause set (keyword parameters masked) | **1** group at 3+: `protection from`, 8 members, 6 unrepresentable |
| `subset_cohorts.py` | shared clause core + at most two independent lines | **27** cores |
| `pair_cores.py` | every 2- and 3-clause subset carried by 3+ cards | **1** core (`enchant creature` + `+X/+X`) |
| `profile.py` | shape and type-line buckets | ready pool **361**, 318 distinct shapes |
| `keyword_sets.py` | exact pure-keyword set after splitting comma-joined lines | 11 pure-keyword cards, 10 sets, **0** at 3+ |

The ready pool fell from 370 to 361 because v108 delivered nine cards.

## The `protection from` group is now usable

`fullset_scan` returns the same eight-card `protection from` group each queue has returned since
v99. The v108 handoff called this the "top capability ask" because only two of the eight name a
quality `ProtectionQuality` can express. **That is still true for the eight.**

What changed: this queue does *not* group on `fullset_scan`'s single-clause shape. Family 01 groups
on the typed `protections` field plus exactly one shipped rider, which admits cards whose *whole*
text is `protection from <quality>` **and** one other typed entry. The blocked rows in
`blocked.tsv` for `protection from <quality>` name four qualities the model cannot express
(`Vampires`, `Werewolves`, `Zombies`, `Spirits`, `Arcane`, `Kavu`, `Elves`, `Goblins`, `monocolored`,
`multicolored`); those stay blocked and are not re-attempted. The four members selected here name
either a **color** (`Color(Green)`, `Color(White)`) or the **card type** `Artifact`
(`CardType(Artifact)`), both of which are typed and shipped.

## Three families, 13 cards

| Family | Cards | Band | Stable typed shape | Shipped analogue |
|---|---|---:|---|---|
| 01-protection-riders | 4 | multi-clause 3–5 | one expressible `ProtectionQuality` + exactly one shipped rider (`Flash`, `Reach`, or `Evasion::Landwalk`) | Tel-Jilad Chosen / Nacatl Savage (card type), Black Knight / Cerulean Wyvern (color), Bog Wraith / Anaconda (landwalk), Cudgel Troll frame |
| 02-etb-token-riders | 5 | simple cohort 3–10 | exactly one `WhenSelfEntersBattlefield` trigger whose whole effect is one `CreateTokens` of a registered token, plus at most one printed keyword | Aviation Pioneer / Beetleback Chief (single entry-token trigger), Dragon Trainer (dragon token), Clarion Cathars (human token) |
| 03-during-your-turn | 4 | multi-clause 3–5 | `ConditionalSelfModifier(condition: ActivePlayer(players: Controller))` + exactly one shipped rider shape | Daggersail Aeronaut (granted flying), Hardy Veteran (P/T delta), Fresh-Faced Recruit (granted first strike), Samite Herbalist / Chrome Companion (becomes-tapped life), Arrogant Wurm (madness), Bellows Lizard (self pump) |

`revalidation.tsv` records **13 cards, all clean.** Every one is Commander-legal, normal-layout,
single-face, uniquely named in the pinned bulk, present in `build/campaign/source/cards-validation.xml`,
absent from the live registry, review maps and `partial-cards.tsv`, unchecked in `CARDS.md`, and
absent from `blocked.tsv` and `queue-exclusions.txt`.

## Why each family is one family

**01-protection-riders.** The shared entry is the typed `protections` field carrying exactly one
quality the model can express, and each member adds exactly one shipped rider. The four riders are
deliberately three different shapes: a printed keyword (`Flash` on Needlebug, `Reach` on Tel-Jilad
Archers) and a printed `Evasion::Landwalk` with two different subtypes (Forest on Woodlot Crawler,
Mountain on Mountain Yeti). Color and card-type qualities are both represented, so the family
proves both `ProtectionQuality` variants rather than one variant four times.

Rejected from this cohort: **Elite Inquisitor** (`Protection from Vampires, from Werewolves, and
from Zombies` — three qualities the model cannot express), **Enemy of the Guildpact**
(`multicolored`), **Guardian of the Guildpact** (`monocolored`), **Kitsune Riftwalker**
(`Spirits and Arcane`), **Knights of Thorn** (`red; banding` — banding is not a modeled keyword),
**Kor Firewalker** (its second line is a red-spell cast trigger, a different typed composition and
already owned by the q80 keyword block), **Midnight Duelist**, **Nath's Buffoon**,
**Shoreline Raider**, **Warren-Scourge Elf** (protected-subtype qualities the model cannot
express).

**02-etb-token-riders.** The shared entry is exactly one `WhenSelfEntersBattlefield` trigger whose
whole effect is a single `CreateTokens` of a token that already exists in the registry, with at most
one printed keyword line. The five members cover four distinct token definitions
(`soldier_w_1_1`, `human_w_1_1`, `thopter_c_1_1_flying`, `dragon_r_4_4_flying`) and three distinct
keyword riders (none, `First strike`, `Flying`), so the family exercises the trigger shape rather
than one token.

Rejected from this cohort: **Jewel Thief**, **Prosperous Innkeeper**, **Prosperous Pirates**,
**Gilded Pinions**, **Daily Bugle Newspaper** and **Sudden Breakthrough** all create Treasure, but
each has a second trigger, a second activated ability, an Equipment frame, or is a spell rather than
a creature — a different and already-owned composition. Treasure is also only one token shape, so
grouping them would collapse the family to one payload.

**03-during-your-turn.** The shared entry is the exact `ConditionalSelfModifier` form Daggersail
Aeronaut ships: `condition: ActivePlayer(players: Controller)` with a layer-6 keyword grant or a
layer-7c delta. The four riders are four different shapes: nothing else (Hookblade Veteran), a
`WheneverSelfBecomesTapped` life-gain trigger (Shuttle Ace), a printed self-pump activation
(Skilled Battlecarver), and the printed `Madness` static (Skophos Reaver). The registry test asserts
that distribution, so a future change that collapsed the family into "four cards with a keyword"
would fail.

Rejected from this cohort: **Hardy Veteran**, **Sporeback Wolf**, **Wildwood Geist**,
**Fresh-Faced Recruit** are already registered. **Daggersail Aeronaut** and **Gearsmith Guardian**
are the shipped analogues, already registered.

## Cohorts considered and rejected

| Cohort | Size | Why not |
|---|---|---|
| `protection from <quality>` (fullset shape) | 8 | Still only 2 of 8 name an expressible quality; the other six are re-confirmed blocked, not re-attempted |
| `flying` + rider | 53 | The shared entry is one keyword; the riders are unrelated. Keyword-list problem, unchanged |
| `enchant creature` + `+X/+X` | 4 | Three distinct rider shapes (ETB life, madness, graveyard return); `Grafted Identity` is a control-change Aura already owned by the aura cohort, and the band would be a 2-card remnant without it |
| bare `choose one —` | 11 | Bare mode frame; mode counts and payloads span damage, counter, bounce and pump. Not a typed composition |
| `cache`/`cycling {2}` remainder | 3 | Each needs a program, a control-change Aura, or a third clause (recorded in the v108 handoff as deferred) |
| `landwalk` alone | 40 | The shared entry is one evasion line with no rider; the v101/v108 landwalk cohorts already own that shape |
| exact keyword set at 3+ | 0 | `keyword_sets.py` re-confirms no exact-keyword-set cohort exists after comma-joined lines are split |
| snow `{S}` on a nonland artifact | 2 | Arcum's Astrolabe and Icehide Golem are the only two; below the simple band |

## Verification shape for this batch

Thirteen cards over three families is one batch. The batch gate is one consolidated
`run-final-gate.sh` run on the frozen, reviewed tree; each family record cites the same gate id. No
family introduces a new typed contract or a shared-test change, so the batch stays one gate.

## MTG applicability

Every card is Commander-legal. Relevant Comprehensive Rules: CR 702.16b-f (protection's five
effects), 702.14a-c (landwalk), 702.8a (flash), 702.17 (reach), 603.6a (entry triggers), 111.1
(tokens), 611.3/613.1f (continuously reevaluated conditions), 613.4c (layer 7c), 702.7 (first
strike), 702.9 (flying), 702.35a-d (madness), 603.2/119.3 (becomes-tapped life gain) and 602.1/602.2
with 611.2a (the printed pump activation). Each is cited in the card's RON comment and exercised by
a named scenario.
