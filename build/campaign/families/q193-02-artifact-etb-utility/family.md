# q193-02-artifact-etb-utility (3 cards)

Queue-v193 family 2 (multi-clause composition, 3 cards). All cards are Commander-legal normal
single-face cards verified against the pinned bulk and rulings hashes in the queue selection.
Exact snapshots: `build/campaign/queue-v193/families/q193-02-artifact-etb-utility/source/` and
`rulings/` (all empty: no pinned card rulings). Revalidation: `revalidation.tsv` (3 PASS).

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Meteorite | 0c3c3bcc-d485-4a01-92fe-8bf29c0fc926 | When this artifact enters, it deals 2 damage to any target. / {T}: Add one mana of any color. | `tricerules/tricerules-cards/data/meteorite.ron`; `.../review-maps/meteorite.json` |
| Hierophant's Chalice | 52732f93-b951-43c3-bb02-c254996606e5 | When this artifact enters, target opponent loses 1 life and you gain 1 life. / {T}: Add {C}. | `.../data/hierophants_chalice.ron`; `.../review-maps/hierophants_chalice.json` |
| Pendulum of Patterns | 992075d5-f413-4896-b75e-7bb2d589c50e | When this artifact enters, you gain 3 life. / {5}, {T}, Sacrifice this artifact: Draw a card. | `.../data/pendulum_of_patterns.ron`; `.../review-maps/pendulum_of_patterns.json` |

## Typed semantics and shipped analogues

- Meteorite maps one `WhenSelfEntersBattlefield` trigger with
  `DamageTarget(amount: 2, target: (kind: AnyTarget))` and one `{T}` `ProduceMana` with exactly
  five single-mana options W/U/B/R/G (no colorless). Shipped analogues: Sparkmage Apprentice /
  Lion Heart any-target entry damage; Mana Geode / Letter of Acceptance five-color tap mana.
  CR 603.6a, 115.1, 120.3, 608.2b, 602.1/602.2, 701.26, 605.1a/605.3b, 106.1a. The pinned bulk
  also contains a non-game `layout: token` record named Meteorite; by the presentation source
  contract (`is_non_game_layout`) it does not create a same-name presentation ambiguity. The
  implemented card uses the normal Commander-legal record.
- Hierophant's Chalice maps one `WhenSelfEntersBattlefield` trigger with
  `DrainTarget(amount: 1, target: (kind: OpponentPlayer))` and a singleton opponent target group
  (Dakmor Ghoul / Skymarch Bloodletter analogue), and one `{T}` `ProduceMana` with a single
  `c: 1` option. CR 603.6a, 115.1, 119.3, 608.2c, 602.1/602.2, 701.26, 605.1a/605.3b, 106.1.
- Pendulum of Patterns maps one `WhenSelfEntersBattlefield` `GainLife(amount: 3)` trigger (Akoum
  Refuge analogue) and one activated ability `[Mana("{5}"), Tap, SacrificeSelf]` with
  `Draw(count: 1)` (Brass Secretary / Letter of Acceptance analogue). CR 603.6a, 119.3,
  602.1/602.2, 118.3, 701.26, 701.21a, 121.1, 400.7.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q193_batch_a.rs`:

- `q193_canary_artifact_simplest_pendulum_of_patterns`: casts `{2}`, gains exactly 3 life on
  entry (23/20), then pays `{5}`, `{T}`, sacrifices itself to draw the known top card.
- `q193_canary_artifact_hardest_meteorite`: casts `{5}`, chooses opponent for the entry trigger
  (2 damage -> 18), taps for green mana, and rejects tapped reuse.
- `q193_artifact_cards_cast_with_exact_characteristics_and_entry_triggers`: all three cast for
  exact colorless costs as noncreature Artifact with no body/keywords; each entry trigger
  resolves its exact printed effect; a later Sol Ring entry does not retrigger and leaves life
  unchanged.
- `q193_meteorite_deals_exact_any_target_damage_and_fizzles_stale_targets`: exact 2 damage to
  either player (including controller) or a creature (5/5 survives, bystander untouched);
  empty/artifact/land targets rejected while trigger stays pending; stale target fizzles with
  no player/bystander damage; foreign trigger-target chooser rejected.
- `q193_hierophants_chalice_drains_target_opponent_and_keeps_colorless_mana`: empty/self/
  permanent trigger targets rejected with pending preserved; foreign chooser rejected; target
  opponent loses 1 and controller gains 1; `{T}` adds exactly one colorless mana and tapped
  reuse is rejected.
- `q193_artifact_mana_and_activation_costs_reject_illegal_actions_atomically`: Meteorite offers
  exactly the five one-mana colors (tested one per option) with no sixth option, rejects
  tapped-source reuse, and rejects a foreign player with priority and ample mana for every
  option while preserving pool/zone/tap state; Hierophant's Chalice rejects tapped-source and a
  separate foreign-player activation; Pendulum rejects underfunded, tapped-source and foreign
  activation without sacrificing itself, drawing, or changing hand/library state.
- Shared underfunded-cast matrix in `q193_supply_drop_cost_rejections_and_underfunded_casts`.

Registry module: `q193_batch_identity_matches_the_pinned_bulk`,
`q193_artifact_etb_utility_shapes`, `q193_cards_fingerprint_match_pinned_oracle_text`.

## Rulings / acceptance

No pinned card rulings exist for these three Oracle IDs. All rules surfaces reuse existing
engine entry-trigger/target/mana-ability/life/damage/sacrifice behavior. No new GUI or
physical-identity path. Manual/GUI acceptance: **N/A**.

## Review and delivery

Round 1 reviewer bundle SHA-256
`fdca8563b21ee5602cc530a694b5f2ca1a15e3d4fa2c957d52aa111f8bbae88f`:
**CHANGES REQUIRED** for missing foreign-control rejection evidence for the three artifact
activated abilities. Fixed by adding independent foreign-player activation attempts with
priority, ample mana and an untapped P0 source for Meteorite (all five options), Hierophant's
Chalice (fresh engine) and Pendulum of Patterns, with pool/zone/tap/hand/library/graveyard/stack
preservation assertions; also added a tapped Meteorite rejection. Updated maps/record and reran
rustfmt, all 24 focused tests, preparation/lint/review-map/refresh checks and `git diff --check`
(exit 0). Delta review round 2 covers these changes and affected evidence.

Round 2 delta review of the first fix bundle returned **CHANGES REQUIRED** because the
scripted test replacement had not actually landed in the frozen file (only comments changed).
The actual test assertions were then inserted (verified by grep and by focused green), and
preparation/review-map/lint/refresh/focused tests rerun green. Because that delta finding
requires a change to test expectations (adding the missing foreign-control scenario
assertions), the campaign's explicit exception permits a third delta review round; its bundle
is `round3-delta-review-bundle-q193-02-artifact-etb-utility`.

Round 3 exceptional delta review of
`round3-delta-review-bundle-q193-02-artifact-etb-utility` SHA-256
`b948304cda4d68876bc1e70c07560c19b597eec174e9e2a2d97121fa2e17f30c`:
**APPROVED for reviewed semantics**, no blocking defects and no missing required delta evidence.
Reviewer verified round-1/2/3 hashes, confirmed the executable foreign-control assertions are
present for all three artifact activated abilities (untapped source, foreign priority/mana,
state preservation) and that prior round-1 semantics remain valid. Optional non-blocking nit
(P0 library snapshot in Pendulum foreign block) accepted/deferred with no change.

## Final gate and delivery

Combined full batch gate on unchanged committed tree
`9f04c0ce43cd4d7a764e3a9296bc380f625def9f` via `build/campaign/run-final-gate.sh`:

- Passing combined gate `verify-10e9b7c0-25fe-43b0-9dc8-ad5d0d09400b` PASS exit 0:
  `build/campaign/queue-v193/evidence/gate-batch-v193.log` / `.exit`, summary
  `build/verification-logs/verify-10e9b7c0-25fe-43b0-9dc8-ad5d0d09400b/summary.json`.
  Verification environment, Git diff check, Card Data Check and dependency boundary, every
  package format check, all-target Clippy and full Rust suite passed: **14,564 passed / 0 failed
  / 1 ignored across 21 suites** (14,540 q192 baseline plus 24 new q193 tests: 19 scenario, 5
  registry). Batch covers q193-01-graveyard-return-activations,
  q193-02-artifact-etb-utility and q193-03-flash-artifact-utility (9 cards). Pushed to
  `origin/card-campaign`; `git ls-remote` verified remote SHA
  `9f04c0ce43cd4d7a764e3a9296bc380f625def9f`.
