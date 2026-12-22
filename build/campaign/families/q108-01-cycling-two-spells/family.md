# queue-v108 family 01 — Cycling {2} spells

Three spells whose shared typed entry is the printed `Cycling {2}` hand-zone activated ability and
whose other printed clause is exactly one shipped spell payload.

## Delivery summary

| Item | Value |
|---|---|
| Family | 01-cycling-two-spells |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v108/` |
| Status | **frozen for review** — batch gate pending |

## Cards

| Card | Oracle ID | Cost | Type | Printed rules text |
|---|---|---|---|---|
| Beneath the Sands | `27547519-9474-49fa-80e7-e604d61cb3ca` | `{2}{G}` | Sorcery | Search your library for a basic land card, put it onto the battlefield tapped, then shuffle. / Cycling {2} |
| Floodwaters | `e89cce0e-4fd7-40fa-8a55-b07d72826956` | `{4}{U}{U}` | Sorcery | Return up to two target creatures to their owners' hands. / Cycling {2} |
| Greater Sandwurm | `d1dfed64-6e88-44c2-b479-9a2d072e4be7` | `{5}{G}{G}` | Creature — Wurm 7/7 | This creature can't be blocked by creatures with power 2 or less. / Cycling {2} |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v108/families/01-cycling-two-spells/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Beneath the Sands and Floodwaters
have **no pinned ruling**; each `rulings/<oracle_id>.jsonl` is empty, which was read from the pinned
file rather than assumed. Greater Sandwurm has one pinned 2020-04-17 ruling, dispositioned below.

## The stable typed shape

The shared entry is exactly the shipped hand-zone cycling ability:

```
source_zone: Hand
costs: [Mana("{2}"), DiscardSelf]
effect: [Draw(count: 1)]
```

which Barkhide Mauler, Orochi Leafcaller, Ridge Rannet, Sandbar Merfolk, Sandbar Serpent and Yoked
Plowbeast already ship, and whose three illegal paths are owned by the reviewed
`cycling_two_batch` regression. Each member adds one payload:

- **Beneath the Sands** — `SearchLibrary` with a `BasicLand` filter and
  `destination: Battlefield(tapped: true)`, the shape Explosive Vegetation and Rampant Growth ship.
- **Floodwaters** — `ReturnToOwnersHand(Chosen(Creature))` with a `min: 0, max: 2` group, the exact
  shape Waterwhirl and Into the Void ship.
- **Greater Sandwurm** — `SelfCombatRestriction(cant_be_blocked_by: [(kind: Creature, power:
  Some(AtMost(2)))])`, the shape Enraged Ceratok and Cavern Stomper ship, plus the printed 7/7 body.

Cycling is an **activated ability, not a `Keyword`**, in this engine. The registry test asserts the
`AbilitySourceZone::Hand` + `{2}` + `DiscardSelf` + `Draw(1)` shape for every member, and asserts
that no member lists a `Cycling` keyword; a card that put cycling in `keywords` would lose its
discard-and-draw cost.

## Copy from / differences / reused evidence / distinguishing tests / gaps

Copy from `barkhide_mauler` for the cycling ability, `explosive_vegetation` for the search payload,
`waterwhirl` for the two-target bounce, and `enraged_ceratok` for the blocking restriction.

Reused evidence: the queue-v105 `01-forestcycling` batch owns the cycling-is-an-ability ruling and the
three illegal paths (outside hand, wrong cost, no discard); the queue-v18 bounce cohort owns the
`min: 0` "up to" semantics; `blocked_by_power_two_batch` owns the power-bound blocking restriction.

| Card | Distinguishing tests |
|---|---|
| Beneath the Sands | `q108_beneath_the_sands_searches_a_basic_land_onto_the_battlefield_tapped` |
| Floodwaters | `q108_floodwaters_bounces_up_to_two_creatures_and_zero_is_legal` |
| Greater Sandwurm | `q108_greater_sandwurm_cannot_be_blocked_by_power_two_or_less`, `q108_greater_sandwurm_stays_blocked_after_the_blocker_shrinks` |
| all three | `q108_cycling_spells_cycle_for_two_discard_and_draw_one`, `..._reject_cycling_outside_the_hand`, `..._reject_cycling_without_the_printed_cost` |

Gaps: no new typed contract; no engine, protobuf, relay or client file changed. Greater Sandwurm's
pinned ruling is exercised; the two cards without rulings have nothing to disposition.

## Canaries and ordering

- Simplest: **Beneath the Sands** — a sorcery whose payload is the most-shipped search shape.
- Hardest: **Greater Sandwurm** — a static combat restriction whose legal-block persistence is the
  one card-specific ruling in the family.

## Intended red, then green

- **Red (rerun on the final test file):** with the three RON files removed,
  `cargo test -p tricerules-core --test scenario q108_batch_b` failed **6 of 7** scenarios with
  `MissingCard("beneath_the_sands")` / `MissingCard("floodwaters")`. Log:
  `build/verification-logs/20261207-203636-100-q108-red-family-01-cycling.log`.
  The seventh, `q108_cycling_spells_reject_cycling_without_the_printed_cost`, passes in the red state
  by construction: an unregistered card has no cycling ability at all, so the activation is rejected
  for a different reason. That is recorded rather than claimed as red evidence, and the case is
  covered positively by the green cycling test in the same file.
- **Green** after the RONs landed, on the final reviewed bytes:
  `build/verification-logs/20261207-203507-490-q108-r2-focused-scenarios.log` (19 scenarios across
  all three families, exit 0).

Probes run (each applied, observed red for the intended reason, restored byte-identically):

| Probe | Observed red |
|---|---|
| Greater Sandwurm `AtMost(2) → AtMost(0)` in the blocking restriction | `q108_greater_sandwurm_cannot_be_blocked_by_power_two_or_less` failed: the 2/2 was accepted as a blocker and `BlockersDeclared` arrived, proving the power bound is load-bearing |
| Beneath the Sands `BasicLand → Land` in the search filter | `q108_beneath_the_sands_searches_a_basic_land_onto_the_battlefield_tapped` failed at `the nonbasic land is not a legal search result`, proving the basic-land predicate is load-bearing |

Restored md5 matched the pre-probe files exactly (`2ffdac30…` for Greater Sandwurm; the Beneath the
Sands restore was re-verified by the full-suite green run below).

## Tests

- `tricerules-core/tests/scenario/q108_batch_b.rs` — seven scenarios.
- `tricerules-cards/tests/q108_batch.rs` — `q108_cycling_spells_map_definitions_and_share_the_printed_cycling_two`
  and `q108_cycling_spells_keep_their_own_payload_and_never_list_cycling_as_a_keyword`, plus the
  shared fingerprint guard.
- Focused runs (final formatted bytes): `build/verification-logs/20261207-203507-490-q108-r2-focused-scenarios.log`
  (19 scenarios, all three families) and `build/verification-logs/20261207-203507-496-q108-r2-registry.log`
  (7 tests), both exit 0. Clippy: `build/verification-logs/20261207-203409-377-q108-clippy-after-fixes.log`.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Beneath the Sands | 1, 2 | `/faces/0/spell_effect/0`; `/faces/0/activated_abilities/0` |
| Floodwaters | 1, 2 | `/faces/0/spell_effect/0` + `/faces/0/targeting`; `/faces/0/activated_abilities/0` |
| Greater Sandwurm | 1, 2 | `/faces/0/static_abilities/0`; `/faces/0/activated_abilities/0` |

No `Fallback` and no fragment selector. `q108_batch_fingerprints_match_the_pinned_oracle_text` pins
the normalized Oracle text.

## Fingerprints

All three were added by the single v108 refresh: **9 new fingerprint rows and 9 checklist flips**,
with no unrelated drift.

## Review and gate

- **Round 1** (frozen r1, SHA-256 `6efb9abd…f776`) returned **changes required** with two blocking
  findings, both fixed:
  - **B1 — the ruling fixture said "grows" and shrank, with no rules-level power change.** Fixed:
    the scenario is renamed `…_stays_blocked_after_the_blocker_shrinks`, the RON comment now quotes
    the ruling and states the direction, and the power change is a real
    `ContinuousEffectKind::Layer7bSetPt` to power 2 with an `effective_power == Some(2)` assertion,
    mirroring the reviewed `blocked_by_power_two_batch` fixture.
  - **B2 — "basic land" was never asserted.** Fixed: the registry test now matches
    `CardTypeFilter::BasicLand` exactly, and the scenario injects a nonbasic land (`Evolving Wilds`)
    and asserts it is not offered, then asserts the found card has the `Basic` supertype.
  - Also fixed from the round-1 evidence findings: the false red-log citation was replaced with the
    rerun `203636-100` log above; the "outside the hand" test now answers the pending search choice
    and asserts no resolution is pending before the cycling attempt; the wrong focused-log filename
    was corrected; the vacuous `!contains(Convoke)` assertion became `keywords.is_empty()`; and the
    `AtMost(2)` bound is asserted directly.
- **Round 2** (delta, SHA-256 `b0e76f72…`) returned **changes required** on one machine-checked
  defect the delta itself introduced: the B1 rename left
  `review-maps/greater_sandwurm.json` citing the old `…_grows` test name, which
  `scripts/check-card-evidence.ps1` rejects. Fixed: the map fixture now cites
  `…_stays_blocked_after_the_blocker_shrinks`, and the RON comment now states the shrink direction
  (it still said "pumps the blocker above the bound"). Re-ran the CardData check as the corrective
  evidence: `build/verification-logs/card-data-61c245ce-c03c-482b-b1df-81d6b2efa179/` — all four
  sub-checks plus `PASS canonical card data`, exit 0.
  - Round-2 nit accepted and fixed: the dead `answered_search` variable was removed.
  - Round-2 note on the red log, accepted as an evidence-wording nit (not re-reviewed): of the six
    failures in `203636-100`, three are literally `MissingCard` and three are the follow-on
    `Illegal("no such activated ability")` / helper `unwrap()` panics. The family record's
    "6 of 7 with `MissingCard`" was imprecise; the substantive claim — every scenario that needs the
    card fails without it — holds.
  - Accepted as non-blocking nits: `hand_before - 1 + 1` readability, the missing one-target
    Floodwaters case, the "Wurm" subtype assertion, and the `covers` wording on
    `q108_cycling_spells_keep_their_own_payload…` (a delta-evidence nit, not re-reviewed).

Batch gate: **pending**.
