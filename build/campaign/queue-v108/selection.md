# Queue v108 selection

Expanded because queue-v107 is fully delivered (thirteen cards, one consolidated batch gate exit 0,
product commit `168ea1acb`, evidence `62f80917a`, remote `card-campaign`) and the run-112 handoff
directs the next session to expand from the current tree. Recomputed against the tree at `04192d695`.

## What the v108 scans return

All v107 scans were re-run unchanged against the current registry; only the output directory changed.

| Tool | Grouping axis | v108 result |
|---|---|---|
| `fullset_scan.py` | complete normalized clause set (parameters masked) | **1** group at 3+: `protection from`, 8 members, 6 unrepresentable |
| `subset_cohorts.py` | shared clause core + at most two independent lines | **29** cores |
| `pair_cores.py` | every 2- and 3-clause subset carried by 3+ cards | **1** core (`enchant creature` + `+X/+X`) |
| `profile.py` | shape and type-line buckets | ready pool **370**, 324 distinct shapes |

The ready pool fell from 383 to 370 because v107 delivered thirteen cards. Cores that v107 used are
gone from the scan: `cascade` fell 8 → 4 and `convoke` 9 → 4 (both now below the multi-clause band
after their delivered members left), and `wither` disappeared entirely.

## Three families, 9 cards

| Family | Cards | Band | Stable typed shape | Shipped analogue |
|---|---|---:|---|---|
| 01-cycling-two-spells | 3 | multi-clause 3–5 | printed `Cycling {2}` hand-zone ability + exactly one shipped spell payload | Barkhide Mauler / Rescind / Pursue Glory / Hampering Snare |
| 02-must-attack-creatures | 3 | simple cohort 3–10 | `must_attack_if_able: true` + exactly one shipped typed rider | Ashen Monstrosity / Frontline Rebel / Goblin Brigand |
| 03-indestructible-artifacts | 3 | simple cohort 3–10 | printed `Indestructible` keyword where every printed line is a keyword line | Darksteel Ingot / Silverbluff Bridge / Darksteel Myr |

`revalidation.tsv` records **9 cards, all clean.** Every one is Commander-legal, normal-layout,
single-face, uniquely named in the pinned bulk, present in `build/campaign/source/cards-validation.xml`,
absent from the live registry, review maps and `partial-cards.tsv`, unchecked in `CARDS.md`, and
absent from `blocked.tsv` and `queue-exclusions.txt`.

## Why each family is one family

**01-cycling-two-spells.** The shared entry is exactly the printed `Cycling {2}` hand-zone activated
ability that Barkhide Mauler, Orochi Leafcaller, Ridge Rannet, Sandbar Merfolk, Sandbar Serpent and
Yoked Plowbeast ship as `activated_abilities` with `source_zone: Hand`, `costs: [Mana("{2}"), DiscardSelf]`
and `effect: [Draw(count: 1)]`. Each member adds exactly one payload, and the three payloads are three
different `SpellEffectKind` shapes: a `SearchLibrary` basic-land-to-battlefield-tapped (Beneath the
Sands), a `ReturnToOwnersHand` two-target bounce (Floodwaters), and a
`SelfCombatRestriction(cant_be_blocked_by)` static plus cycling (Greater Sandwurm). This range is the
point: cycling composes with a search, a targeted spell and a static restriction rather than one
payload shape.

Rejected from this cohort: **Drifting Djinn** (upkeep sacrifice-unless-pay program plus flying — a
second typed composition rather than one payload), **Marshaling Cry** (team pump *and* vigilance grant
*and* flashback — three independent entries; flashback ships on Rally the Peasants, but the pair
pump+grant is a team-pump composition already owned by q97), and **Lay Claim** (an Aura, so its
`Cycling {2}` sits on an `Enchantment — Aura` face and `ControlsAttached` is a distinct static shape
— folds into the aura cohort below instead).

**02-must-attack-creatures.** The shared entry is exactly the shipped `must_attack_if_able: true`
characteristic (CR 508.1d), which Ashen Monstrosity, Frontline Rebel, Goblin Brigand, Bloodrock
Cyclops, Berserkers of Blood Ridge, Crazed Goblin, Flameborn Hellion, Juggernaut, Rubblebelt Recluse
and Tattermunge Maniac already carry, with the whole `attack_each_combat_batch` and
`attack_haste_batch` regressions behind it. The three members add one rider each:
**Deathbellow Raider** a `Regenerate` activated ability (Cudgel Troll / Clay Statue), **Impetuous
Sunchaser** the printed `Flying, haste` keyword pair on one printed line (Oona's Gatewarden's
comma-joined-line shape from v107, plus Ashen Monstrosity's haste), and **Kuldotha Ringleader** the
shipped battle-cry attack trigger (Accorder Paladin / Goblin Wardriver / Loxodon Partisan).

Rejected: **Red Herring** is the same printed shape, but its `{2}, Sacrifice this creature: Draw a
card` rider plus haste is a benign composition — however, the bulk has *two* cards named
"Red Herring" (a `not_legal` noncreature Fish and this one, oracle `f0ee45b5…`) and the queue scans
flag that name as ambiguous, so it cannot be admitted without a name-ambiguity decision this campaign
does not own. Left out rather than forced.

**03-indestructible-artifacts.** The delivered shared entry is the printed `Indestructible` keyword
where **every** printed line is a keyword line. Darksteel Ingot (`keywords: [Indestructible]` plus one
mana ability) and Silverbluff Bridge (plus enters-tapped and a mana ability) ship the keyword;
Darksteel Myr ships the artifact-creature body shape. The three members are **Darksteel Relic** (the
pure keyword-only `{0}` artifact), **Darksteel Gargoyle** (`Flying` + `Indestructible`) and
**Darksteel Sentinel** (`Flash` + `Vigilance` + `Indestructible`).

This shape was **redefined during authoring.** The initial plan was "noncreature, non-Equipment
artifact + one artifact rider", with Golden Egg and Spare Supplies as members. Neither prints
`Indestructible` at all; the focused green test caught that (`golden_egg prints Indestructible`), both
were dropped, and the family was rebuilt around the real shared entry — which admits the two
keyword-only Darksteel creatures and keeps the cohort coherent.

Rejected: **Arcum's Astrolabe** is a Snow artifact whose `{S}` cost is shipped (Chilling Shade,
Rimebound Dead) but whose `Snow` supertype plus `{S}` cast cost on a non-land artifact is a
presentation/shape question outside this family's stable shape — left for a later queue.
**Darksteel Ingot**, **Darksteel Axe**, **Darksteel Forge**, **Darksteel Myr** and **Nutrient Block**
are already registered.

## Cohorts considered and rejected

| Cohort | Size | Why not |
|---|---|---|
| `protection from <quality>` | 8 | Still only 2 of 8 name a color or card type `ProtectionQuality` can express. Top capability gap, unchanged since v99. |
| `flying` + rider | 54 | The shared entry is one keyword; the riders are unrelated. Keyword-list problem, unchanged. |
| bare `choose one —` | 11 | Bare mode frame; mode counts and payloads span damage, counter, bounce and pump. Not a typed composition. |
| `devoid` | 3 | Devoid is modeled, but Turn Against and Slip Through Space share no second typed entry with Vestige of Emrakul. |
| `indestructible` (creatures) | 3 | Superseded: the keyword-line shape (every printed line a keyword line) is what family 03 groups on, which admits Relic, Gargoyle and Sentinel together. |
| `prowess` | 4 | Every member's rider is a different activated or triggered ability; no shared second entry. |
| `menace` / `reach` / `deathtouch` | 4–5 | Same problem: the shared entry is one keyword and the riders are unrelated. |
| exact keyword set at 3+ | 0 | `keyword_sets.py` re-confirms no exact-keyword-set cohort exists after comma-joined lines are split. |
| `cycling {2}` lands | 0 | The land members were delivered in v105; only spells and one Aura remain. |

## Verification shape for this batch

Nine cards over three families is one batch. The batch gate is one consolidated
`run-final-gate.sh` run on the frozen, reviewed tree; each family record cites the same gate id. No
family introduces a new typed contract or a shared-test change, so the batch stays one gate.
