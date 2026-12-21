# q206-02-talisman-cycle (5 cards)

Queue-v206 family 2 (multi-clause composition, 5 cards). All five are Commander-legal normal
single-face colorless `{2}` Artifacts verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v206/families/q206-02-talisman-cycle/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is
`build/campaign/queue-v206/revalidation.tsv` (5 PASS). Pinned ruling counts: all five 0.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Malachite Talisman | 0be4877d-72ff-4951-aa52-f4f816abc844 | Whenever a player casts a green spell, you may pay {3}. If you do, untap target permanent. | `tricerules/tricerules-cards/data/malachite_talisman.ron`; `authoring/review-maps/malachite_talisman.json` |
| Hematite Talisman | 586601dd-ac73-4451-848d-f21e64feb6a9 | Whenever a player casts a red spell, you may pay {3}. If you do, untap target permanent. | `tricerules/tricerules-cards/data/hematite_talisman.ron`; `authoring/review-maps/hematite_talisman.json` |
| Lapis Lazuli Talisman | 83447e57-06f7-4e7b-91d4-7b8f71ea0676 | Whenever a player casts a blue spell, you may pay {3}. If you do, untap target permanent. | `tricerules/tricerules-cards/data/lapis_lazuli_talisman.ron`; `authoring/review-maps/lapis_lazuli_talisman.json` |
| Onyx Talisman | d19a19ed-33f9-400d-9669-c393d7127652 | Whenever a player casts a black spell, you may pay {3}. If you do, untap target permanent. | `tricerules/tricerules-cards/data/onyx_talisman.ron`; `authoring/review-maps/onyx_talisman.json` |
| Nacre Talisman | f87aaed9-7f78-4f8b-8af5-44d4be1d6f30 | Whenever a player casts a white spell, you may pay {3}. If you do, untap target permanent. | `tricerules/tricerules-cards/data/nacre_talisman.ron`; `authoring/review-maps/nacre_talisman.json` |

## Typed semantics and shipped analogues

Each Talisman has one `WheneverPlayerCastsSpell(caster: AnyPlayer, filter: (is_color: Some(<color>)))`
trigger with a typed `CardProgram` and one `target` group (`min: 1, max: 1`, prompt "Choose target
permanent", `effect_indices: []`; `target_aliases` names `target_permanent` with filter
`(kind: AnyPermanent)`):

- Optional `Choose(choice: "pay_or_pass", chooser: Controller, optional: true)` with one paid
  branch `branch_id: "pay_three"`, `cost: ResolutionCost::Mana("{3}")`, body
  `Perform(Untap(subject: TargetAlias("target_permanent")))`; `otherwise: ()`.

Copied from Ivory Cup's optional `{1}` payment Program, Wurm's Tooth's any-player color cast
trigger, Vow to Erebor / Floodpits Drowner's targeted Program alias, and Clock of Omens / Voltaic
Key's untap target permanent shape. Target is announced as the trigger is put on the stack
(CR 115.1, 603.3d), before the optional payment decision at resolution (CR 118.12, 608.2d), even
when the player later declines. No new typed contract, primitive, keyword or vocabulary was added.
Both line 1 and branch presentation map printed Oracle line 1.

## Rulings disposition

No pinned rulings (all five `rulings/<oracle_id>.jsonl` empty in the pinned rulings snapshot).
Behavior follows CR 601.2a/603.1/603.2 (any player's cast trigger), 105.2 (color), 115.1/601.2c
(target announcement), 118.12 (optional mana payment), 701.26 (untap) and 608.2b (stale target
fizzle before resolution).

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q206_batch_a.rs` (registered in
`tricerules-core/tests/scenario.rs`); registry module `tricerules/tricerules-cards/tests/q206_batch_a.rs`
(registered in `tricerules-cards/tests/suites/mechanic_registry.rs`).

- `q206_canary_talisman_simplest_nacre_talisman_pays_three_to_untap_target`: white spell triggers,
  target tapped land chosen, optional branch offers pay {3}, exactly {3} is paid, target untaps,
  Talisman stays on the battlefield.
- `q206_canary_talisman_hardest_malachite_talisman_any_player_cast_and_untap_creature`: green
  spell + targeted permanent alias, payment and untap; the green spell resolves after the trigger.
- `q206_talisman_cards_trigger_any_caster_color_pay_untap_and_decline`: for all five Talismans:
  controller's matching cast pays and untaps; declining pays nothing and leaves the target tapped;
  an opponent's matching cast triggers and the Talisman controller (not the caster) chooses the
  target and pays; wrong color does not trigger and spends no extra mana.
- `q206_talisman_cards_stale_target_fizzles_and_underfunded_payment_is_atomic`: for all five, a
  target that leaves before resolution makes the trigger fizzle before any offer/payment (no mana
  charged, Talisman remains); selecting the pay branch without {3} rejects the mana payment
  atomically with no untap and no mana spent.
- `q206_talisman_targets_any_permanent_including_opponents_and_untapped_targets`: untaps an
  opponent-controlled tapped land while control is unchanged, and pays on an already-untapped
  target without error.
- Registry `q206_batch_identity_matches_the_pinned_bulk`,
  `q206_cards_fingerprint_match_pinned_oracle_text` and
  `q206_talisman_cards_match_printed_shapes` assert identity, cost, colors/color identity, cast
  trigger filter and caster, target group/alias, optional `Choose`, exact `{3}` cost, `Untap`
  target alias, mandatory trigger fields and refreshed fingerprints.

Manual/GUI acceptance: **N/A** (shared engine surfaces only; no interactive, networking, privacy or
physical-identity path).

## MTG applicability

All five cards are Commander-legal and fully represented by existing typed primitives. Applicable
CR: 601.2a/603.1/603.2, 105.2, 115.1, 603.3d, 601.2c, 118.12, 608.2d, 608.2b, 701.26. No printed
clause is deferred.

## Evidence

- Red canaries `build/campaign/queue-v206/evidence/red-canaries.log` (exit 101; all six canaries
  failed before RON admission).
- Green canaries `build/campaign/queue-v206/evidence/green-canaries.log` (exit 0, 6/6).
- Focused scenario `build/campaign/queue-v206/evidence/scenario-tests.log` (exit 0, 14/14) and
  focused registry `build/campaign/queue-v206/evidence/registry-tests.log` (exit 0, 5/5).
- Map evidence `build/campaign/queue-v206/evidence/map-evidence-check.log` (exit 0, 13 maps and
  executable test references).
- Preparation `build/campaign/queue-v206/evidence/prepare.log` (exit 0: formatting, canonical IDs,
  conformance, all 19 exact focused tests, authoring Clippy lint, 13 direct-RON maps with
  executable references, idempotent Refresh and refreshed checklist validation; logs under
  `build/verification-logs/prepare-card-batch-04902ddd-7844-4310-a450-3996c42ab4ea/`).
- Metadata Refresh added 13 fingerprint rows and 13 checklist flips (7373 -> 7386), no unrelated
  drift (`build/campaign/queue-v206/evidence/refresh-metadata.log`).

## Review

- Round 1 frozen bundle SHA-256
  `a12e7ad51551bf47b9789e09f9b66fe62579ab932f5e26942a9a0e7329dd7b02`: **approved for reviewed
  semantics**, no blocking defects, no missing evidence, no optional nits. Pending full
  Rust/CardData final gate is a delivery requirement, not a semantic defect.

## Batch gate and delivery

Full batch gate on committed final tree `4cb0f9dcb1b272529a674a9c43c08e446063b899` (product commit)
via `build/campaign/run-final-gate.sh`: passing gate
`verify-682c68b0-a9eb-4e0a-aeca-0160d68e0968` PASS exit 0
(`build/campaign/queue-v206/evidence/20261221-172917-q206-gate-batch-v206.log`, summary
`build/verification-logs/verify-682c68b0-a9eb-4e0a-aeca-0160d68e0968/summary.json`): Git diff
check, CardData Check and dependency boundary, every package format check, all-target Clippy and
the full Rust suite passed: **14,892 passed / 0 failed / 1 ignored across 21 suites**. The full
combined batch gate covers all three queue-v206 families:
`q206-01-staff-magus-cycle`, `q206-02-talisman-cycle` and
`q206-03-land-count-auras` (13 cards). The product commit was pushed to
`origin/card-campaign`; `git ls-remote` verified remote SHA
`4cb0f9dcb1b272529a674a9c43c08e446063b899`. Manual/GUI acceptance: **N/A**.
