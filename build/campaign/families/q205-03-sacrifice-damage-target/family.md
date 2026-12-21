# q205-03-sacrifice-damage-target (5 cards)

Queue-v205 family 3 (multi-clause composition, 5 cards). All five are Commander-legal normal
single-face cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f6256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v205/families/q205-03-sacrifice-damage-target/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is
`build/campaign/queue-v205/revalidation.tsv` (5 PASS). Pinned ruling counts: all five cards 0.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Blighted Gorge | c2cb0afd-781f-4cfa-b680-ed1edfa81868 | {T}: Add {C}. / {4}{R}, {T}, Sacrifice this land: It deals 2 damage to any target. | `tricerules/tricerules-cards/data/blighted_gorge.ron`; `authoring/review-maps/blighted_gorge.json` |
| Ember Hauler | 7d313958-49ca-4592-97c7-20f12c8468a8 | {1}, Sacrifice this creature: It deals 2 damage to any target. | `tricerules/tricerules-cards/data/ember_hauler.ron`; `authoring/review-maps/ember_hauler.json` |
| Fanatical Firebrand | d36e11f1-6ab3-4273-8114-a8fbbe21c1c3 | Haste / {T}, Sacrifice this creature: It deals 1 damage to any target. | `tricerules/tricerules-cards/data/fanatical_firebrand.ron`; `authoring/review-maps/fanatical_firebrand.json` |
| Pyrite Spellbomb | 2c10cae2-951a-4f4f-94e4-8713b58d07dd | {R}, Sacrifice this artifact: It deals 2 damage to any target. / {1}, Sacrifice this artifact: Draw a card. | `tricerules/tricerules-cards/data/pyrite_spellbomb.ron`; `authoring/review-maps/pyrite_spellbomb.json` |
| Scaldkin | 3fb2dbb3-e064-44bf-a8b6-10d58b1174d5 | Flying / {2}{R}, Sacrifice this creature: It deals 2 damage to any target. | `tricerules/tricerules-cards/data/scaldkin.ron`; `authoring/review-maps/scaldkin.json` |

## Typed semantics and shipped analogues

All five use the reviewed Seal of Fire / Mogg Fanatic self-sacrifice any-target damage shape:
`AbilityCost::SacrificeSelf` plus printed mana and/or tap cost, `DamageTarget(amount: N, target:
(kind: AnyTarget))` with one required 1..1 target group, prompt "Choose any target":

- **Blighted Gorge** Land: first ability `{T}: Add {C}` (Blasted Landscape mana ability); second
  ability costs `[Mana("{4}{R}"), Tap, SacrificeSelf]` and deals 2. Color identity red from the
  printed activation symbol.
- **Ember Hauler** `{R}{R}` 2/2 Goblin: `{1}, SacrificeSelf` deals 2.
- **Fanatical Firebrand** `{R}` 1/1 Goblin Pirate with printed `Haste`: `Tap, SacrificeSelf`
  deals 1 (Mogg Fanatic's exact tap-sacrifice shape).
- **Pyrite Spellbomb** `{1}` Artifact: `{R}, SacrificeSelf` deals 2; second ability `{1},
  SacrificeSelf` resolves `Draw(count: 1)`.
- **Scaldkin** `{3}{U}` 2/2 Elemental with printed `Flying`: `{2}{R}, SacrificeSelf` deals 2;
  color identity {U, R} from the printed blue card plus red activation symbol.

CR 602.1/602.2 (activated abilities and printed costs), 118.3/701.21a (mana, tap and sacrifice as
costs), 115.1/115.4 (any target: creature, player, planeswalker or battle), 120.3 (damage), 608.2b
(stale-target fizzle), 605.1a/605.3b (colorless mana ability), 702.9a (flying), 702.10a (haste) and
903.4 (Commander color identity). No new typed contract, primitive or keyword was added.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q205_batch_a.rs`; registry module
`tricerules/tricerules-cards/tests/q205_batch_a.rs`.

- `q205_canary_sacrifice_damage_simplest_ember_hauler_deals_two_and_sacrifices`: exact `{R}{R}`
  cast, 2/2 body, exact `{1}` + sacrifice cost with source in graveyard immediately, opponent to
  18, own life unchanged.
- `q205_canary_sacrifice_damage_hardest_blighted_gorge_mana_and_sacrifice`: land played without
  mana, `{T}: Add {C}` adds colorless and taps without stack, then `{4}{R}, {T}, Sacrifice` deals
  2 and sacrifices the land to its owner's graveyard.
- `q205_sacrifice_damage_cards_cast_costs_bodies_and_keywords`: exact cast/land costs, bodies,
  Haste on Fanatical Firebrand, Flying on Scaldkin, artifact noncreature on Pyrite Spellbomb;
  underfunded casts rejected atomically.
- `q205_sacrifice_damage_cards_deal_printed_damage_to_player_or_creature_and_sacrifice`: every
  card sacrificed as cost, exact mana spent, printed 1 or 2 damage to opponent player, own player,
  and opponent creature (2 damage lethal to a 2/2; 1 damage marked on a 2/2); plus a stale-target
  subcase per card where Unsummon returns the target in response, confirming the source remains
  sacrificed, the target takes no damage in its new zone, and both players' life totals stay 20.
- `q205_sacrifice_damage_cards_reject_underfunded_tapped_empty_illegal_and_foreign_activations`:
  empty target, noncreature artifact target, underfunded cost (including generic shortfall with
  red already present for Blighted Gorge and Scaldkin), full-quantity wrong-color pools (Blighted
  Gorge `{4}+{W}`, Pyrite ping `{W}`, Scaldkin `{U}{U}{U}`), foreign-controller activation after
  priority pass, and tapped source for {T} cost all rejected atomically without cost payment,
  damage, sacrifice, stack entry or life change.
- `q205_pyrite_spellbomb_draw_ability_and_blighted_gorge_mana_ability`: Pyrite's second `{1}` +
  sacrifice ability draws one card and rejects underfunded activation; Blighted Gorge's `{T}`
  mana ability taps/adds colorless, rejects tapped reuse, and rejects noncontroller activation.
- Registry `q205_batch_identity_matches_the_pinned_bulk`,
  `q205_cards_fingerprint_match_pinned_oracle_text` and
  `q205_sacrifice_damage_cards_match_printed_shapes` assert identity, costs, bodies/keywords,
  colors/color identity, every activated cost/effect/targeting group and the Pyrite draw ability.

Manual/GUI acceptance: **N/A** (shared engine surfaces only; no interactive, networking, privacy or
physical-identity path).

## MTG applicability

All five cards are Commander-legal and fully represented. CR 602.1/602.2, 118.3/701.21a,
115.1/115.4, 120.3, 608.2b, 605.1a/605.3b, 702.9a, 702.10a and 903.4 apply as listed; no ruling,
simplification or unsupported clause remains.

## Evidence

- Red canaries `build/campaign/queue-v205/evidence/20261221-132808-797-q205-red-canaries.log`
  (exit 101).
- Green canaries `build/campaign/queue-v205/evidence/20261221-134402-268-q205-green-canaries.log`
  (exit 0, 6/6).
- Focused scenario `build/campaign/queue-v205/evidence/20261221-135729-750-q205-scenario-tests.log`
  (exit 0, 22/22) and focused registry
  `build/campaign/queue-v205/evidence/20261221-141248-938-q205-registry-tests.log` (exit 0, 5/5).
- Delta focused scenario `build/campaign/queue-v205/evidence/20261221-144535-080-q205-delta-sacrifice-tests.log`
  (exit 0, 3/3 after review evidence fixes).
- Final preparation `build/campaign/queue-v205/evidence/20261221-144626-q205-prepare.log`
  (exit 0: formatting, canonical IDs, conformance, all 27 exact focused tests, authoring lint,
  14 direct-RON maps with executable references, idempotent Refresh and checklist validation;
  logs under `build/verification-logs/prepare-card-batch-96a37b77-6025-49b3-86b3-d3ce0c5c237e/`).
- Metadata Refresh added 14 fingerprint rows and 14 checklist flips (7359 -> 7373), no unrelated
  drift.

## Review

- Round 1 frozen bundle SHA-256
  `53e42c2420e6792cf1e56972464472ab333b8269aa8039afc9f20f75165438e6`: **changes required
  (evidence-only)**. The five RON definitions, maps, registry identity/shape assertions,
  fingerprints and presentation were found correct. Blocking evidence gaps: no stale-target
  scenario where the chosen target leaves before resolution while the source remains sacrificed;
  and the underfunded/wrong-color rejection tests did not include a full-quantity wrong-color pool
  to isolate the printed color requirement for Blighted Gorge, Pyrite Spellbomb ping and Scaldkin.
  Fixed by extending the existing damage test with a stale-target subcase (Unsummon in response;
  target hand, zero damage; source graveyard; both life totals unchanged) and the rejection test
  with full-quantity wrong-color pools plus color-preserving generic-shortfall pools, updated this
  family record and refreshed evidence. No RON, map, registry shape or fingerprint semantics
  changed.
- Round 2 delta bundle SHA-256
  `101efccb67909e29305cbc39f6ea612e2ede13630cc1fb222559adb6a9f9d0ac`: **approved for reviewed
  semantics**, no blocking defects, no missing evidence; both evidence gaps closed. Accepted
  non-blocking nit without another review: the stale-target subcase asserts the target is in
  `Zone::Hand` with P1 ownership rather than additionally asserting P1's hand list.

## Batch gate and delivery

Full batch gate on committed final tree `ec96af1d0af5ee74adf95cd603d301d0fdda946d` (product commit)
via `build/campaign/run-final-gate.sh`: passing gate
`verify-567bf7d8-1d05-4693-a78b-cc0c6ccdaea9` PASS exit 0
(`build/campaign/queue-v205/evidence/20261221-145356-q205-gate-batch-v205.log`, summary
`build/verification-logs/verify-567bf7d8-1d05-4693-a78b-cc0c6ccdaea9/summary.json`): Git diff
check, CardData Check and dependency boundary, every package format check, all-target Clippy and
the full Rust suite passed: **14,873 passed / 0 failed / 1 ignored across 21 suites**. The full
combined batch gate covers all three queue-v205 families:
`q205-01-omen-enchantments`, `q205-02-mass-flying-damage` and
`q205-03-sacrifice-damage-target` (14 cards). The product commit was pushed to
`origin/card-campaign`; `git ls-remote` verified remote SHA
`ec96af1d0af5ee74adf95cd603d301d0fdda946d`. Manual/GUI acceptance: **N/A**.
