# Queue v106 selection

Expanded because queue-v105 is fully delivered (twelve cards, one consolidated batch gate exit 0,
pushed at `32d7f046d`, remote `32d7f046d92eba7f75c43d4d9333aaa513df0b99`) and the run-110 handoff
directs the next session to expand from the current tree. Recomputed against the tree at
`b99bfb8ee`..`c25ee0b8a`. The eleven cards below total three families; none is delivered yet.

## What the v106 scans return

Every v105 exact-shape scan was re-run unchanged (only the output directory changed), and one new
axis was added because the exact scans are exhausted:

| Tool | Grouping axis | v106 result |
|---|---|---|
| `fullset_scan.py` | complete normalized clause set (parameters masked) | **1** group at 3+: `protection from`, 8 members, 6 of which name an unrepresentable quality |
| `core_rider.py` | core clause set + every rider typed | **0** cohorts at 3+ |
| `multi_clause.py` | multiset of 2–3 core clause shapes | **0** cohorts at 3+ |
| `param_payload.py` | single core payload, integers masked | **0** cohorts at 3+ |
| `keyword_pairs.py` | pure-keyword cards by keyword set | **8** pairs, all exactly 2 (below floor) |
| `subset_cohorts.py` | shared clause core + at most two independent lines | **37** cores |
| `pair_cores.py` **(new)** | every 2- and 3-clause subset carried by 3+ cards | **5** cores |

`profile.py` puts the ready pool at 393 cards. The new `pair_cores.py` exists because
`subset_cohorts.py` seeds on a *single* clause and then intersects over every card carrying it: a
seed like `flying` collapses to `{flying}` across 54 cards and can never surface a
`<keyword> + <typed rider>` core. Counting 2- and 3-clause subsets directly finds those narrow
cohorts. It returned five cores; three of them (`choose one` + `-X/-X`, `enchant creature` +
`+X/+X`, `choose one` + `team pump`) are bare-frame overlaps already rejected in v105, and the
remaining two (`choose one` + `gain life`, `enchant creature` + `flash`) are the seeds for two of the
three selected families.

## Three families, 11 cards

| Family | Cards | Band | Stable typed shape | Shipped analogue |
|---|---|---:|---|---|
| 01-flash-aura-lock | 3 | simple cohort 3–10 | `enchant creature` Aura with printed `Flash` + one shipped `AttachedModifier` rider | Feebleness / Greel's Caress / Dehydration / Petrify |
| 02-three-mode-charms | 4 | multi-clause 3–5 | one-mode `modal_spell` with exactly three modes, one shipped effect each | Quandrix Charm / Cryptic Command / Silverquill Charm |
| 03-etb-counter-grow | 4 | simple cohort 3–10 | ETB trigger `PutCounters(+1/+1, 1, Chosen(Creature))` + one shipped keyword/static | Bond Beetle / Basri's Acolyte / Pridemalkin |

`revalidation.tsv` records **11 cards, all clean.** Every one is Commander-legal, normal-layout,
single-face, uniquely named in the pinned bulk, present in `build/campaign/source/cards-validation.xml`,
absent from the live registry, review maps and `partial-cards.tsv`, unchecked in `CARDS.md`, and
absent from `blocked.tsv` and `queue-exclusions.txt`. Identity is unchanged between the tree bulk
and the campaign pin.

## Why each family is one family

**01-flash-aura-lock.** The shared entry is exactly the `enchant creature` + printed `Flash` Aura
that Feebleness, Greel's Caress, Dehydration and Petrify ship, with one shipped attached rider as
the differing line. The riders are three different reviewed `AttachedModifier` entries: the untap
lock (Dehydration / Paralyzing Grasp), the attack/block restriction plus the activation prohibition
(Petrify), and a signed `+2/-2` P/T modifier (Feebleness / Slimebind). Grouping on the bare
`enchant creature` core would merge 22 cards whose riders span control magic, madness, shroud and
graveyard return; the pair core is narrow enough to be one shape. Maggot Therapy's negative
toughness delta is the family's hardest path (a 1/1 dies to state-based actions), not an extra
mechanic.

**02-three-mode-charms.** The shared entry is exactly the one-mode `modal_spell` frame Cryptic
Command, Quandrix Charm and Silverquill Charm ship, with exactly three modes and exactly one shipped
effect per mode; the mode payloads and their printed magnitudes are the parameters. The 14-member
bare `choose one` core is not a typed composition (mode counts are 2 and 3 and payloads span damage,
counter, bounce, pump and graveyard return); this family fixes the mode *count* at three and admits
only the four members whose every mode maps to a shipped single effect. `Fortify` is excluded
because its two modes are both team pumps and its printed frame is a different shape.

**03-etb-counter-grow.** The shared entry is exactly the entry-trigger
`PutCounters(PlusOnePlusOne, 1, Chosen(Creature))` that Bond Beetle, Basri's Acolyte, Ironshell
Beetle and Dauntless Survivor ship. The riders are one shipped entry each: the Changeling CDA, the
printed Menace keyword, the Pridemalkin counter-scoped trample anthem, and Duskwatch Hunter's
`can't be blocked by tokens` restriction (the `token: Some(true)` leaf Kraul Whipcracker uses).
Four other pool members print the same trigger but were rejected: Dominion Supervisor's
"creatures you control with counters on them have trample" is a `requires_any_counter` anthem with
no shipped consumer; Dueling Coach's activated counter-spreader, Kinsbaile Courier's Encore,
Obsessive Skinner's delirium trigger, Sage of the Fang's Renew and Tenured Inkcaster's attack
trigger each need an unshipped typed entry. Dauntless Survivor is already shipped and so is not
admitted. The remaining four are one coherent cohort.

## Cohorts considered and rejected

| Cohort | Size | Why not |
|---|---:|---|
| `protection from <quality>` | 8 | Still only 2 of 8 name a colour or card type `ProtectionQuality` can express. Top capability gap, unchanged since v99. |
| `choose one` + `-X/-X` (pair core) | 4 | Dromar's Charm, Grixis Charm and Umezawa's Charm fit, but the fourth (Auntie's Sentence) prints a hand-reveal/discard mode with no shipped "choose a nonland permanent card from it" instruction, so the core is not one complete shape. The three that fit are admitted under the three-mode family instead, which is the actual shared property. |
| `enchant creature` + `+X/+X` (pair core) | 4 | Divine Favor (ETB life), Grafted Identity (sacrifice plus control magic), Senseless Rage (madness) and Vineweft (graveyard return) share no second typed entry; the pair core is only the Aura frame plus a P/T line. |
| `flying` + rider (54 ready) | 54 | The shared entry is one keyword; the riders are unrelated. Keyword-list problem. |
| `cycling {2}` | 7 | Three members are not lands (Drifting Djinn, Floodwaters, Lay Claim), and the land members were delivered in v105. |
| `indestructible` / `first strike` / `lifelink` keywords | 3 each | Pure-keyword cohorts already exhausted by the v53/v54 keyword families; every member carries a different rider with no shared second entry. |

## Verification shape for this batch

Eleven cards over three families is one batch. The batch gate is one consolidated
`run-final-gate.sh` run on the frozen, reviewed tree; each family record cites the same gate id.
