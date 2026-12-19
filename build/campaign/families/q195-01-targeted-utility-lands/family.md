# q195-01-targeted-utility-lands (3 cards)

Queue-v195 family 1 (multi-clause composition, 3 cards). All cards are Commander-legal normal
single-face cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source snapshots:
`build/campaign/queue-v195/families/q195-01-targeted-utility-lands/source/<oracle_id>.json`
and rulings snapshots under `.../rulings/<oracle_id>.jsonl`. Revalidation record:
`build/campaign/queue-v195/revalidation.tsv` (3 PASS).

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Rogue's Passage | f29dc596-2121-4421-8463-15f6c2e8b9b3 | {T}: Add {C}. / {4}, {T}: Target creature can't be blocked this turn. | `tricerules/tricerules-cards/data/rogues_passage.ron`; `authoring/review-maps/rogues_passage.json` |
| Smoldering Spires | cfa3288d-e521-4a13-bcb3-7950a94e1746 | This land enters tapped. / When this land enters, target creature can't block this turn. / {T}: Add {R}. | `.../data/smoldering_spires.ron`; `.../review-maps/smoldering_spires.json` |
| Sunscorched Desert | 256b8c23-589e-429d-9e6e-433d55079eb4 | When this land enters, it deals 1 damage to target player or planeswalker. / {T}: Add {C}. | `.../data/sunscorched_desert.ron`; `.../review-maps/sunscorched_desert.json` |

## Typed semantics and shipped analogues

- Rogue's Passage maps two `ProduceMana`/combat abilities: `{T}` -> one colorless mana
  (Teetering Peaks/Sol Ring land mana shape) and `{4}`, Tap -> `ApplyCombatRestriction(scope:
  Chosen(Creature), restriction: cant_be_blocked: true)` with one target group (Sonic
  Screwdriver's unblockable activation, exact `{4}` printed cost). CR 605.1a/605.3b, 602.1/602.2,
  118.3, 701.26, 509.1b, 611.2a/514.2.
- Smoldering Spires maps `EntersTapped(Self_)`, a mandatory `WhenSelfEntersBattlefield` trigger
  with `ApplyCombatRestriction(scope: Chosen(Creature), restriction: cant_block: true)` and a
  `{T}` -> red mana ability (Crossway Vampire/Goblin Shortcutter ETB restriction plus Teetering
  Peaks land structure). CR 614.1c/614.12, 603.6a, 509.1b, 611.2a/514.2, 605.1a/605.3b, 106.1.
- Sunscorched Desert maps `types: ["Land", "Desert"]`, a mandatory
  `WhenSelfEntersBattlefield` trigger with `DamageTarget(amount: 1, target: any_of[AnyPlayer,
  AnyPermanent(Planeswalker)])` and `{T}` -> `{C}` (Goblin Fireslinger's player-or-planeswalker
  target plus Teetering Peaks's land mana ability). CR 603.6a, 115.1, 120.3, 605.1a/605.3b,
  106.1a.
- Pinned ruling dispositions:
  - Rogue's Passage 2018-12-07 (activating after a creature became blocked does not unblock
    it): tested by activating the second ability after a blocker is declared and asserting the
    existing block remains in combat state (`q195_rogues_passage_restriction_expires_fizzles_after_block_and_rejects_bad_activation`).
  - Sunscorched Desert 2017-04-18 (Desert has no special meaning or intrinsic mana ability):
    `types` carries `Desert`; the only mana ability is the explicitly printed `{T}: Add {C}`,
    tested by play/tap and exact land characteristics assertions.
  - No other pinned rulings.

No new typed contract, primitive, keyword or presentation shape was added.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q195_batch_a.rs`, harness registration
`tricerules/tricerules-core/tests/scenario.rs`:

- `q195_canary_lands_simplest_sunscorched_desert`: plays Sunscorched Desert untapped, resolves
  its entry trigger for exactly 1 damage to the opponent, then taps for exactly `{C}` with no
  stack use.
- `q195_canary_lands_hardest_rogues_passage`: plays Rogue's Passage, pays exact `{4}` plus tap
  to make a target creature unblockable, and proves an illegal block is rejected.
- `q195_land_cards_cast_or_play_with_exact_characteristics_and_mana`: all three lands' printed
  types, colorless/red identities, entry tapped states and exact `{C}`/`{R}`/`{C}` mana outputs.
- `q195_sunscorched_desert_targets_player_or_planeswalker_and_fizzles_stale_target`: player
  damage, planeswalker loyalty loss, creature target rejection, trigger preservation after
  illegal target, and stale planeswalker fizzle with no player damage.
- `q195_smoldering_spires_enters_tapped_and_restricts_the_chosen_creature`: enters tapped, ETB
  target gets `Can't block`, restricted creature rejected as blocker while another blocker stays
  legal, and restriction expires at cleanup.
- `q195_smoldering_spires_has_no_trigger_without_a_creature_and_fizzles_stale_target`: missing
  legal target skips the trigger; stale target fizzles.
- `q195_rogues_passage_restriction_expires_fizzles_after_block_and_rejects_bad_activation`:
  cleanup expiry, stale target fizzle, post-block activation preserving the declared block
  (2018-12-07 ruling), exact underfunded/tapped/foreign atomic rejections.
- `q195_land_cards_source_left_scope_and_mana_rejections`: all three lands' source-left
  resolution (Rogue's Passage restriction, Smoldering Spires restriction, Sunscorched Desert
  player damage and planeswalker loyalty loss), Rogue's Passage empty/player/noncreature target
  rejection, Smoldering Spires illegal-target rejection while waiting plus own-creature target
  legality, and tapped/foreign mana-ability rejections for all three lands.

Registry module `tricerules/tricerules-cards/tests/q195_batch_a.rs` registered in
`tests/suites/mechanic_registry.rs`: `q195_batch_identity_matches_the_pinned_bulk`,
`q195_land_shapes`, `q195_cards_fingerprint_match_pinned_oracle_text`.
Total batch focused tests: 23 scenario + 5 registry = 28 (family contribution: 8 scenario + 3
registry, with shared batch identity/underfunded tests).

Focused evidence: red canary
`build/campaign/queue-v195/evidence/20261218-184926-246-q195-red-canary.log` (exit 101, six
canaries rejected with missing card data before RON admission); green canary
`build/campaign/queue-v195/evidence/20261218-185845-576-q195-green-canary.log` (exit 0);
post-fix scenario run
`build/campaign/queue-v195/evidence/20261218-190131-809-q195-scenario-tests.log` (exit 0, 22/22);
post-refresh registry `build/campaign/queue-v195/evidence/20261218-191426-272-q195-registry-tests.log`
(exit 0, 5/5); post-review-fix scenario
`build/campaign/queue-v195/evidence/20261218-194929-023-q195-scenario-tests-post-review-fix.log`
(exit 0, 23/23); post-review-fix registry
`build/campaign/queue-v195/evidence/20261218-195641-582-q195-registry-tests-post-review-fix.log`
(exit 0, 5/5); preparation
`build/verification-logs/prepare-card-batch-903a226b-0a79-4f12-aad1-8d74d8f6ab43` and
`build/verification-logs/card-evidence-5a5f17d8-5e72-44df-a2f9-8313285a6d57` (exit 0; all 28
focused tests, format, canonical IDs, conformance, authoring lint, 12 maps, Refresh idempotent).
Earlier preparation passes are retained:
`build/verification-logs/prepare-card-batch-4be37eda-41cd-4c36-921b-919f7573f546` and
`build/verification-logs/card-evidence-5b72a62b-06c6-4f39-8787-f9f012b7944d`
(the latter's first attempt failed on a missing `tokens: ["treasure"]` declaration in the Savvy
Profiteer map, corrected). Metadata Refresh diff: 12 fingerprint rows, 12 checklist flips,
implemented count 7215 -> 7227 full (8 partial unchanged); no unrelated drift.
`git diff --check` passed.

## Rulings / acceptance

All pinned rulings are dispositioned above. Rules surface reuses existing shared engine/land
entry/mana/combat-restriction/damage/targeting behavior; no new interactive, networking,
privacy or physical-identity path was added. Manual/GUI acceptance: **N/A**.

## Review and delivery

Round 1 reviewer bundle SHA-256
`e2a1981c013fb0827979314caef32da23b851d8b935509bec9551b54f8994f8e`: **changes required** —
definitions, maps, identities and pinned rulings were clean; missing required evidence for
source-left resolution, illegal target scope (Rogue's Passage and Smoldering Spires),
target-controller assertions, and tapped/foreign mana-ability rejections for the lands.
Fixes added `q195_land_cards_source_left_scope_and_mana_rejections`, expanded registry target
filter controller/owner assertions and presentation/static/trigger checks, updated affected map
fixtures and reran focused/preparation checks green.
Round 2 delta reviewer bundle SHA-256
`b6e042632674f47510b041232f2ef53b43a23196ccb9f8dd489bb9d14d609674`:
**changes required (delta)** — one blocking evidence defect: the tapped Smoldering Spires mana
ability rejection attempt still ran while the land's ETB trigger was awaiting its target, so
the engine rejected activation for the pending trigger before testing the tap cost. All other
round 1 gaps were confirmed closed.
Post-delta evidence-only correction (no third review round requested because no card
semantics, typed shape, cost or RON/map semantic content changed): moved the tapped Smoldering
Spires activation attempt after the ETB trigger chose its target and resolved, asserting the
land remains tapped, pool stays empty and stack stays empty. Post-delta focused scenario
`build/campaign/queue-v195/evidence/20261218-200810-992-q195-scenario-tests-post-delta-fix.log`
(exit 0, 23/23); post-delta preparation
`build/verification-logs/prepare-card-batch-56a63d26-cdfe-47c4-87b7-f2ff4bb4055c` and
`build/verification-logs/card-evidence-bea308f6-c46b-4089-896f-70938013456b` (exit 0; all 28
exact tests, format, IDs, conformance, lint, 12 maps, idempotent Refresh).
The combined batch final gate passed on the unchanged committed tree
`22b93628db08cdc9983caf82ae4ad3c53f270ded` via `build/campaign/run-final-gate.sh`:
`verify-a2ae4d8d-3c64-4db8-9784-732c666c28e2` PASS exit 0
(`build/campaign/queue-v195/evidence/gate-batch-v195.log` / `.exit`,
`build/verification-logs/verify-a2ae4d8d-3c64-4db8-9784-732c666c28e2/summary.json`), covering
all three queue-v195 families (12 cards): **14,617 passed / 0 failed / 1 ignored across 21
suites**; pushed to `origin/card-campaign`, remote SHA verified
`22b93628db08cdc9983caf82ae4ad3c53f270ded`.
