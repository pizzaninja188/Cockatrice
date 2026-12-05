# queue-v97 family 02 — controller-wide one-shot pump with one printed rider

Five instants and sorceries whose payload is exactly "Creatures you control get +N/+M until end of
turn", each with a different printed rider.

## Delivery summary

| Item | Value |
|---|---|
| Family | 02-team-pump-riders |
| Cards | 5 |
| Band | multi-clause composition (3–5) |
| Status | frozen for independent review, then the batch gate |
| Queue | `build/campaign/queue-v97/` |

## Cards

| Card | Oracle ID | Cost | Type | Pump | Rider |
|---|---|---|---|---|---|
| Plated Onslaught | `1589d90d-411a-4e77-9771-51518b2b224b` | `{3}{W}{W}` | Instant | +2/+1 | Affinity for artifacts |
| Claws Out | `499d76c1-97ff-4006-922c-be1684a7754c` | `{3}{W}{W}` | Instant | +2/+2 | Affinity for Cats |
| Rally the Peasants | `3f0a0a15-613a-4864-9309-a340dc4cf94d` | `{2}{W}` | Instant | +2/+0 | Flashback `{2}{R}` |
| Violent Outburst | `c0f69063-9079-4e7a-98dc-c29da8171d33` | `{1}{R}{G}` | Instant | +1/+0 | Cascade |
| Overwhelm | `caeaad5e-2d68-481c-9a35-c2c3b345963d` | `{5}{G}{G}` | Sorcery | +3/+3 | Convoke |

## Source and rulings

Exact pinned source JSON under
`build/campaign/queue-v97/families/02-team-pump-riders/source/`, joined by Oracle ID. Pinned rulings:
0 / 1 / 7 / 9 / 6 comments respectively; each is cited in the RON header with the CR clause that
carries it and whether a test exercises it or it is N/A.

## The payload, and why it is one typed entry

`SpellEffectKind::PumpAll { filter, power, toughness }` with `filter.controller =
Some(CreatureScopeController::YouControl)` is the shipped mass one-shot pump. Inspired Charge and
Glorious Charge ship it at +2/+1 and +1/+1. The five members differ in the two printed values, which
are parameters of that one leaf, not in the leaf.

## The riders, and why each is already typed

| Rider | Typed destination | Shipped analogue |
|---|---|---|
| Affinity for artifacts | `SpellCostModifier::BattlefieldCountGenericReduction` over `permanent_types: [Artifact]` | Ethersworn Sphinx, Brine Giant, Myr Enforcer |
| Affinity for Cats | the same leaf over `required_subtypes: ["Cat"]` | Spire Golem (Islands), Angelic Observer (Citizens) |
| Flashback `{2}{R}` | `CardFace::flashback_cost` | Scorching Missile and the q18 flashback cohort |
| Cascade | `SpellKeyword::Cascade` | Ethersworn Sphinx, Kathari Remnant, Shardless Agent |
| Convoke | `Keyword::Convoke` | Appeal to Eirdu, Gather Courage, Arboretum Elemental |

Two of the five riders are `Keyword` variants, one is a `SpellKeyword` variant, one is a `CardFace`
field and one is a `SpellCostModifier`. That spread is deliberate: it is what makes the family a
genuine composition family rather than five identical cards.

## Differences from the analogues

No new primitive and no new parameter value. The only first for this cohort is that Plated Onslaught
is the first **instant or sorcery** to carry `permanent_types: [Artifact]` inside a **cost modifier**;
the ten other shipped cards with that predicate are all creatures or noncreature artifacts
(Ethersworn Sphinx, Myr Enforcer, Frogmite, Tooth of Chiss-Goria, Scale of Chiss-Goria, Qumulox,
Somber Hoverguard and the rest).
The leaf, its predicate and its controller scope are unchanged. `TargetMatchGenericReduction`
is a different leaf used by Dark Endurance and Luminous Rebuke, so the two affinity members use the
counted form, matching how the printed text counts a class rather than one target.

## Test evidence

`tricerules-core/tests/scenario/q97_batch_b.rs` — 9 tests:

| Test | What it proves |
|---|---|
| `..._canary_simplest_plated_onslaught_pumps_only_its_controllers_creatures` | canary: `{1}{W}{W}` after the two-artifact reduction, +2/+1 on the caster's creature, opponent's creature untouched |
| `..._canary_hardest_overwhelm_convokes_and_pumps_for_three` | canary: three creatures genuinely tapped for convoke, the remaining `{2}{G}{G}` paid exactly, +3/+3 only on the caster's creatures |
| `..._every_member_pumps_by_its_printed_values` | each member's distinct pump amount after its own rider is paid |
| `..._affinity_members_reduce_only_generic_mana_and_keep_their_mana_value` | the two white pips are never reduced, and the printed mana value stays 5 on the stack |
| `..._affinity_members_count_only_their_printed_class` | each affinity card counts only its own class: a displaced decoy of the other class is on the board and must not reduce the cost |
| `..._affinity_members_ignore_opponents_permanents` | two own + five opponent permanents of the same class reduce by exactly two |
| `..._rally_the_peasants_flashbacks_and_keeps_its_printed_mana_value` | printed `{2}{R}` flashback cost, mana value stays 3, exile on the way out, +2/+0 still applied |
| `..._violent_outburst_cascades_into_a_cheaper_spell` | the cascade trigger's identity, its source spell, and its `source_mana_value: 3` payload (the printed mana value); proven falsifiable by mutating the payload to `fact.mana_value + 1` |
| `..._leaves_opponent_zones_and_life_untouched` | privacy and scope for all five members: opponent hand, library, graveyard, exile and life unchanged |

`tricerules-cards/tests/q97_batch_b.rs` — 2 registry tests covering the five pump cards: identity,
printed cost and mana value, exactly one `PumpAll` with the printed deltas and the controller scope,
and then each member's rider asserted at its own typed path (artifact/cat predicate, flashback field,
`spell_keywords`, `keywords`).

## Mutation evidence

Three mutations were run and reverted:

1. Widening the pump to `PumpAll { power, toughness }` with no filter fails the scope canary.
2. Widening `permanent_types: [Artifact]` to the unfiltered permanent kind fails
   `..._affinity_members_count_only_their_printed_class`. **This mutation initially passed**, which
   is why that test was added: the four earlier affinity tests did not distinguish "counts artifacts"
   from "counts anything you control". The failure is a *rejected cast* — the widened predicate
   counts four permanents instead of two, so the generic demand drops two below what the exact gift
   covers.
3. Changing `source_mana_value` in the cascade payload from the printed value to the printed value
   plus one fails the cascade test on the payload assertion.
4. Removing `spell_keywords: [Cascade]` would leave the pump card with no cast trigger; the cascade
   test asserts the trigger identity, not merely its absence.

## Round-2 correction note

Round 2 caught that the `claws_out` header fix had never been written to the file and that the new
cascade "return to top" assertion was vacuous — it ran before cascade resolved, and a declined cascade
actually puts the exiled cards on the bottom in random order. Both are corrected in round 3: the
header now names the family's own tests, and the vacuous assertion is removed while the probative
payload assertion is kept. A stripped-comment diff of all five RONs against `snapshot-r1.tar` shows no
body change.

## Scope boundary

No shared test, no shared helper and no engine file changed. The two registration files gain one
module line each; `tricerules-core/tests/scenario.rs` also gains family 01 and 03's lines.
