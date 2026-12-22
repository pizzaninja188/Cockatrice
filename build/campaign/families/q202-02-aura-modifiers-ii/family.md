# q202-02-aura-modifiers-ii (5 cards)

Queue-v202 family 2 (multi-clause composition, 5 cards). All five are Commander-legal normal
single-face Auras verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v202/families/q202-02-aura-modifiers-ii/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v202/revalidation.tsv` (5 PASS).
Pinned ruling counts: Cast into Darkness 0; Defensive Stance 0; Sinister Strength 0; Call to Serve
1; Tall as a Beanstalk 0.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Cast into Darkness | 4160e621-3f13-486b-af17-728ce85f7ea5 | Enchant creature / Enchanted creature gets -2/-0 and can't block. | `tricerules/tricerules-cards/data/cast_into_darkness.ron`; `authoring/review-maps/cast_into_darkness.json` |
| Defensive Stance | 19959b6d-eb8f-4273-94c8-65210e1998ab | Enchant creature / Enchanted creature gets -1/+1. | `tricerules/tricerules-cards/data/defensive_stance.ron`; `authoring/review-maps/defensive_stance.json` |
| Sinister Strength | deb499bd-71d4-4430-8a58-a31f5ab1b239 | Enchant creature / Enchanted creature gets +3/+1 and is black. | `tricerules/tricerules-cards/data/sinister_strength.ron`; `authoring/review-maps/sinister_strength.json` |
| Call to Serve | bb4be6b2-507c-4d7c-bea4-010670dce3da | Enchant nonblack creature / Enchanted creature gets +1/+2, has flying, and is an Angel in addition to its other types. | `tricerules/tricerules-cards/data/call_to_serve.ron`; `authoring/review-maps/call_to_serve.json` |
| Tall as a Beanstalk | b638c475-778c-4251-8dac-6a18c3394ae5 | Enchant creature / Enchanted creature gets +3/+3, has reach, and is a Giant in addition to its other types. | `tricerules/tricerules-cards/data/tall_as_a_beanstalk.ron`; `authoring/review-maps/tall_as_a_beanstalk.json` |

## Typed semantics and shipped analogues

- **Cast into Darkness** (`{1}{B}`): `AuraAttach()` and one `AttachedModifier` with
  `delta_power: -2`, `delta_toughness: 0`, `restriction: (cant_block: true)`.
- **Defensive Stance** (`{U}`): `AuraAttach()` and one `AttachedModifier` with `delta_power: -1`,
  `delta_toughness: 1`.
- **Sinister Strength** (`{1}{B}`): `AuraAttach()` and one `AttachedModifier` with
  `set_colors: Some([Black])`, `delta_power: 3`, `delta_toughness: 1`. "is black" sets the
  creature's color to black in layer 5; it does not say "in addition to its other colors", so
  `set_colors` replaces the colors.
- **Call to Serve** (`{1}{W}`): `AuraAttach(target: (kind: Creature, not_color: Black))`; one
  `AttachedModifier` with `add_types: (creature_types: ["Angel"])`, `delta_power: 1`,
  `delta_toughness: 2`, `keywords: [Flying]`.
- **Tall as a Beanstalk** (`{3}{G}`): `AuraAttach()`; one `AttachedModifier` with
  `add_types: (creature_types: ["Giant"])`, `delta_power: 3`, `delta_toughness: 3`,
  `keywords: [Reach]`.

Every definition reuses the reviewed AuraAttach + AttachedModifier shape from Crippling Blight /
Weakness / Demotion (P/T delta + combat restriction) and Dub / Flight (type addition + keyword
grant). CR 303.4 (Aura enchant and attachment), 105.1/105.2 (color and nonblack), 509.1b
(blocking restriction), 613.1d (layer 4 type addition), 613.1e (layer 5 color), 613.1f (layer 6
keyword), 613.4c (layer 7c P/T), 702.9a (flying), 702.17a-b (reach) and 704.5m (Aura on an
illegal/unattached permanent). No new typed contract, primitive or keyword was added.

## Pinned rulings disposition

- **Call to Serve (1)**: 2012-05-01 if the enchanted creature becomes black, Call to Serve is put
  into its owner's graveyard by state-based actions — exercised in the canary with Sinister
  Strength making the enchanted creature black: the Aura goes to its owner's graveyard, the
  creature keeps only Sinister Strength's +3/+1 and loses the Angel type and flying.
- Cast into Darkness, Defensive Stance, Sinister Strength and Tall as a Beanstalk have zero pinned
  rulings.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q202_batch_a.rs` (registered in
`tricerules-core/tests/scenario.rs`); registry module `tricerules/tricerules-cards/tests/q202_batch_a.rs`
(registered in `tricerules-cards/tests/suites/mechanic_registry.rs`).

- `q202_canary_auras_simplest_defensive_stance_changes_stats`: exact `{U}` cast, -1/+1, unchanged
  color/types/keywords, bystander and opponent exclusions, attachment.
- `q202_canary_auras_hardest_call_to_serve_grants_angel_flying_and_nonblack_restriction`:
  exact `{1}{W}` cast, +1/+2, flying, Angel type in addition to Bear, nonblack restriction rejects
  a black creature without mana spend, colorless artifact creature is legal, and the pinned
  2012-05-01 SBA ruling with Sinister Strength.
- `q202_aura_modifiers_ii_each_card_applies_printed_stats_keywords_types_and_restrictions`:
  table-driven execution of all five actual cards; exact payment, printed P/T, keyword grants,
  color setting/restoration, type additions, can't-block annotation, bystander/opponent
  exclusions, and exile removal of every modifier.
- `q202_aura_modifiers_ii_reject_illegal_targets_and_fizzle_stale_targets`: all five reject a
  noncreature land target without mana spend, Call to Serve also rejects a black creature, and
  all five fizzle into their owner's graveyard when the target is gone at resolution.
- `q202_aura_modifiers_ii_cast_costs_and_underfunded_rejections`: all five exact casts and
  underfunded cast rejections with no mana spent, nothing on the stack and the card retained in
  hand.
- `q202_aura_modifiers_ii_can_enchant_opponent_creatures_and_apply_combat_restrictions`: all five
  enchant an opponent's nonblack creature; Cast into Darkness blocks blocking while allowing
  attacking; Sinister Strength's layer-5 color change makes Doom Blade reject the creature;
  Tall as a Beanstalk's reach lets the enchanted ground creature block a flyer.
- Registry `q202_batch_identity_matches_the_pinned_bulk`,
  `q202_cards_fingerprint_match_pinned_oracle_text`, and
  `q202_aura_modifiers_ii_match_printed_shapes` assert exact identities, costs, types,
  `AuraAttach` target filters, attached deltas/keywords/color/type/restriction fields and
  presentation lines.

Manual/GUI acceptance: **N/A** (shared engine surfaces only; no new interactive, networking,
privacy or physical-identity path).

## Evidence and delivery

- Red canary `build/campaign/queue-v202/evidence/20261221-034348-q202-red-canaries.log`
  (exit 101; all six canaries failed with `MissingCard` before RON admission).
- Green canary `build/campaign/queue-v202/evidence/20261221-034437-q202-green-canaries.log`
  (exit 0, 6/6).
- Final preparation batch summary
  `build/campaign/queue-v202/evidence/20261221-040321-q202-prepare.log` (exit 0: formatting,
  canonical IDs, conformance, all 31 focused exact tests, authoring lint, 20 direct-RON maps with
  executable references, idempotent Refresh and refreshed checklist validation).
- Metadata Refresh during preparation added the 20 batch fingerprint rows and 20 checklist flips
  (7312 -> 7332), no unrelated drift.

## Review and batch gate

- Round 1 frozen bundle SHA-256
  `e1b376d96c67da9939e065fd5e597df6916d1383732768e4d3d20969533cd0d1`: **approved for reviewed
  semantics**, no blocking defects, no missing required evidence, no non-blocking nits.
- Combined final batch gate on the unchanged committed product tree `b2659035652dd5d4f9cbd4cfb61e662b932de3c9` via
  `build/campaign/run-final-gate.sh`: passing gate
  `verify-545c733e-19c5-41cf-8915-ebed77b74906` PASS exit 0
  (`build/campaign/queue-v202/evidence/20261221-042110-q202-gate-batch-v202.log`, summary
  `build/verification-logs/verify-545c733e-19c5-41cf-8915-ebed77b74906/summary.json`). Git diff
  check, Card Data Check and dependency boundary, every package format check, all-target Clippy
  and the full Rust suite passed: **14,792 passed / 0 failed / 1 ignored across 21 suites**. The
  combined gate covers `q202-01-subtype-anthem-lords-ii`, `q202-02-aura-modifiers-ii` and
  `q202-03-snow-activated-cohort` (20 cards). Product commit `b26590356` was pushed to
  `origin/card-campaign`; `git ls-remote` verified remote SHA
  `b2659035652dd5d4f9cbd4cfb61e662b932de3c9`. Manual/GUI acceptance: **N/A** (shared engine
  surfaces only; no new interactive, networking, privacy or physical-identity path).
