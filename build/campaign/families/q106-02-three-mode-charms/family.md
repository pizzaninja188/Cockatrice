# queue-v106 family 02 — three-mode charms

Four modal instants whose shared typed entry is the one-mode `modal_spell` frame with exactly three
modes, each mode carrying exactly one shipped effect and a target group only where its printed
bullet targets.

## Delivery summary

| Item | Value |
|---|---|
| Family | 02-three-mode-charms |
| Cards | 4 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v106/` |
| Batch gate | **`verify-4aecb64d-e6eb-46f4-85f1-e318bd551000` PASS (exit 0)** — one consolidated queue-v106 gate on the frozen final tree, covering all three families (11 cards), with `-Side Rust -CardData -CardsXml build/campaign/source/cards-validation.xml` |
| Reviewed product | r2 reviewed bytes, product digest `5f5c4870…`; post-nit final bytes, product digest `24621bff3d5dadcb7ab1a13d2b3f26db63d04a9aa4d51c839eb0383a48d5a909`, manifest `6c02282f…` |
| Status | **verified** — independent review approved, batch gate exit 0, cards `d9057f836` and evidence `9e7d997ce`, pushed to `origin/card-campaign` at `9e7d997ce4769b4d99b2a930260d6461835c8788` |

## Cards

| Card | Oracle ID | Cost | Type | Mode 1 | Mode 2 | Mode 3 |
|---|---|---|---|---|---|---|
| Dromar's Charm | `e9950393-8458-4132-9dc7-01246282a41a` | `{W}{U}{B}` | Instant | Gain 5 life | Counter target spell | Target creature gets -2/-2 |
| Grixis Charm | `387ae7be-1cb5-4ae8-bb63-edf4941945a9` | `{U}{B}{R}` | Instant | Return target permanent to its owner's hand | Target creature gets -4/-4 | Creatures you control get +2/+0 |
| Umezawa's Charm | `7cfd7606-1dab-4627-ba42-37d6e375f9f1` | `{1}{B}` | Instant | Target creature gets +2/+2 | Target creature gets -1/-1 | Gain 2 life |
| Light of Hope | `5b6f655b-1518-4ab1-8765-3f549819ef3b` | `{W}` | Instant | Gain 4 life | Destroy target enchantment | Put a +1/+1 counter on target creature |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v106/families/02-three-mode-charms/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Pinned ruling counts: Dromar's 0,
Grixis 3, Umezawa's 0, Light of Hope 0.

Every pinned ruling is dispositioned:

- **Grixis Charm, 2008-10-01 (a)** — while on the stack only the chosen mode's text applies and the
  other modes are treated as though they don't exist, so their targets are not chosen.
  → EXERCISED by `q106_three_mode_charms_canary_grixis_charm_only_the_chosen_mode_resolves`, which
  chooses the bounce mode and requires that the targeted shrink and the untargeted team pump both
  produce no effect.
- **Grixis Charm, 2008-10-01 (b)** — a mode is choosable only if legal targets can be chosen for it;
  if no mode is choosable, the spell can't be cast.
  → EXERCISED by `q106_three_mode_charms_light_of_hope_destroys_only_an_enchantment`, which rejects
  a wrong-type target for a targeted mode at cast time, and by the untargeted-mode canary (a mode
  with no target group needs no target). The "no mode choosable at all" half cannot arise on this
  card because mode 3 is untargeted and therefore always selectable.
- **Grixis Charm, 2008-10-01 (c)** — a copy has the same mode as the original.
  → N/A: no admitted card in this batch creates a copy of a modal spell. The engine's copy path
  preserves selected modes as existing tested behaviour.

Dromar's Charm, Umezawa's Charm and Light of Hope have no pinned ruling; those absences were read
from the pinned rulings file rather than assumed.

## The stable typed shape

One `modal_spell` with `min_modes: 1, max_modes: 1` and exactly three `ModeDef` entries. Each mode
carries exactly one `SpellEffectKind` and, when its printed bullet says "target", exactly one
`TargetingDef` group naming effect index 0. This is the Quandrix Charm / Cryptic Command /
Silverquill Charm frame with the mode *count* fixed at three.

- `GainLife` is the shipped Silverquill Charm / Absorb leaf.
- `CounterTargetSpell(spell_filter: ())` is Quandrix Charm's hard-counter sibling; the exact
  hard-counter shape with no payment is Counterspell's and Cryptic Command's mode 1.
- `ReturnToOwnersHand(kind: AnyPermanent)` is Cryptic Command's bounce mode.
- `PumpTarget` is the shipped single-target P/T leaf, here carrying four different printed
  magnitudes across the cohort (+2/+2, -1/-1, -2/-2, -4/-4).
- `PumpAll(controller: YouControl)` is Thorin's Last Stand / Rydia's Return.
- `Destroy(kind: AnyPermanent, permanent_types: [Enchantment])` is Demystify / Quandrix Charm mode 2.
- `PutCounters(+1/+1, 1, Chosen(Creature))` is Gavony Silversmith's count-1 placement shape;
  Silverquill Charm's mode 1 is the count-2 sibling.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Dromar's Charm | Quandrix Charm counter mode; Silverquill Charm `GainLife`; Valorous Stance-style pump | Three modes, one of them a hard counter with no payment | `q106_three_mode_charms_canary_dromars_charm_counters_a_real_spell`, `q106_three_mode_charms_each_pump_mode_uses_its_printed_numbers` |
| Grixis Charm | Cryptic Command bounce; Thorin's Last Stand team pump | Bounce plus shrink plus team pump in one frame | `q106_three_mode_charms_canary_grixis_charm_only_the_chosen_mode_resolves`, `q106_three_mode_charms_a_stale_sole_target_fizzles_the_whole_spell` |
| Umezawa's Charm | shipped `PumpTarget` and `GainLife` leaves | Opposite-signed pump modes at different magnitudes | `q106_three_mode_charms_each_pump_mode_uses_its_printed_numbers`, `q106_three_mode_charms_each_gain_life_mode_is_the_printed_amount` |
| Light of Hope | Demystify destroy; Silverquill Charm counter mode | Smallest cost, untargeted life mode plus two targeted modes | `q106_three_mode_charms_canary_light_of_hope_needs_no_target_for_its_life_mode`, `q106_three_mode_charms_light_of_hope_counter_mode_places_one_counter` |

Reused evidence: the Quandrix Charm modal review, the Cryptic Command bounce review, the Silverquill
Charm counter/life review, and the Thorin's Last Stand team-pump review. Each new card still executes
its own actual-card scenario.

Gaps: no new typed contract; no engine, protobuf, relay or client file changed. Reused rather than
re-asserted: mode selectability at the legal-action offer surface comes from the existing
modal-spell regressions. Card-specific negative targeting is asserted for Light of Hope's
enchantment destroy only; the creature-targeted pump and counter modes rely on the exact
`Chosen((kind: Creature))` subject assertions in
`q106_charms_carry_their_printed_numbers` rather than a per-mode runtime rejection test.

## Canaries and ordering

- Simplest: **Light of Hope** — the smallest cost, and a mode with no target group proves an empty
  target list is legal (Dromar and Umezawa also print an untargeted life mode).
- Hardest: **Grixis Charm** — three distinct payloads, so an unchosen mode leaking is visible in
  three separate observables; and its sole-target stale path is the batch's CR 608.2b case.

## Intended red, then green

- The Grixis canary was red first with the card absent from the registry (`MissingCard`), then green
  once the RON landed.
- Probe (applied, observed red, restored byte-identically, md5 compared): replacing Dromar's counter
  mode effect with `GainLife(amount: 1)` makes the Dromar canary fail with
  `this action takes no targets`, which is the counter target group disappearing.
- The Dromar canary was strengthened after review: it now requires the Shock target to still be on
  the battlefield, so a wrongly resolved Shock (which would kill the 2/2) fails the test. Before
  that change the graveyard count alone would have passed either way.

## Tests

- `tricerules-core/tests/scenario/q106_batch_a.rs` — family 02 owns eight of the file's twenty-one
  scenarios: three canaries,
  the printed-magnitude pump matrix, the printed life-gain matrix, the enchantment-only destroy, the
  single-counter mode, and the stale-sole-target fizzle. The fizzle scenario asserts the engine's own
  `fizzles (no legal targets)` log entry, because a bounce target that has already left the
  battlefield is otherwise unobservable; a probe that renames the log match makes that scenario fail.
- `tricerules-cards/tests/q106_batch.rs` — family 02 owns three dedicated tests
  (`q106_charms_map_definitions_and_print_the_modal_frame`,
  `q106_charms_have_exactly_three_printed_modes`, `q106_charms_carry_their_printed_numbers`) plus the
  presentation and fingerprint guards.
- Focused run: `cargo test -p tricerules-core --test scenario q106_batch_a` (20 tests, all three
  families) and `cargo test -p tricerules-cards --test mechanic_registry q106` (10 tests), both
  green — `build/verification-logs/20261207-034423-927-q106-focused-scenario.log` (21 passed) and
  `build/verification-logs/20261207-034517-107-q106-focused-registry.log` (10 passed).

## Presentation

- The "Choose one —" banner is not itself a typed effect node; the three printed bullets map to
  `/faces/0/modal_spell/modes/0..2` with Oracle lines `[2]`, `[3]`, `[4]`.
- `q106_charms_have_exactly_three_printed_modes` pins the target-group presence per mode, so a mode
  that wrongly gained or lost a target group fails.

## Fingerprints

All four cards were added by the single v106 refresh. No unrelated fingerprint drift.

## Review

- Round 1 dispatched on the frozen r1 bundle (manifest `432aaa2c…`). Round-1 blocking findings
  were fixed.
- Round 2 dispatched on the frozen r2 bundle (manifest `b4342a3f…`, product `5f5c4870…`) as a delta
  review and returned **approve** with no blocking defects. Remaining findings were evidence-only
  and were accepted as nits.
