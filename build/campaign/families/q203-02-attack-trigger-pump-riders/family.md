# q203-02-attack-trigger-pump-riders (5 cards)

Queue-v203 family 2 (multi-clause composition, 5 cards). All five are Commander-legal normal
single-face cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v203/families/q203-02-attack-trigger-pump-riders/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v203/revalidation.tsv` (5 PASS).
Pinned ruling counts: Marshal of the Lost 1; the other four cards 0.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Eel-Hounds | 25432a3a-bcfd-4c43-b662-07676e9b3fdd | Trample / Whenever this creature attacks, another target creature you control gets +2/+2 and gains trample until end of turn. | `tricerules/tricerules-cards/data/eel-hounds.ron`; `authoring/review-maps/eel-hounds.json` |
| Burrenton Shield-Bearers | 8d038c81-b43f-4721-abda-5dacfc194ed3 | Whenever this creature attacks, target creature gets +0/+3 until end of turn. | `tricerules/tricerules-cards/data/burrenton_shield-bearers.ron`; `authoring/review-maps/burrenton_shield-bearers.json` |
| Seedpod Squire | e2f57e48-ff5b-4a42-9b7c-1bd23b0d78ed | Flying / Whenever this creature attacks, target creature you control without flying gets +1/+1 until end of turn. | `tricerules/tricerules-cards/data/seedpod_squire.ron`; `authoring/review-maps/seedpod_squire.json` |
| Marshal of the Lost | af762373-e159-4a36-83b5-a82b8b16fa41 | Deathtouch / Whenever you attack, target creature gets +X/+X until end of turn, where X is the number of attacking creatures. | `tricerules/tricerules-cards/data/marshal_of_the_lost.ron`; `authoring/review-maps/marshal_of_the_lost.json` |
| Haunted Hellride | 47944bf1-b954-4143-b479-45c10071e35a | Whenever you attack, target creature you control gets +1/+0 and gains deathtouch until end of turn. Untap it. / Crew 1 | `tricerules/tricerules-cards/data/haunted_hellride.ron`; `authoring/review-maps/haunted_hellride.json` |

## Typed semantics and shipped analogues

- **Eel-Hounds** (`{3}{G}`, 4/2 Fish Dog, printed Trample): `WheneverSelfAttacks` trigger with one
  target group `[0, 1]` that applies `PumpTarget(+2/+2)` and `GrantKeywords([Trample])` to
  `Chosen((kind: Creature, controller: You, excluded_objects: [Source]))`; "another" excludes the
  source. Copy of Oliphaunt's printed trample and Aerial Guide's source-excluding target shape.
- **Burrenton Shield-Bearers** (`{4}{W}`, 3/3 Kithkin Soldier): `WheneverSelfAttacks` with
  `PumpTarget(+0/+3)` on `Chosen((kind: Creature))` (any creature, self included); copy of
  Borderland Marauder's self-attack trigger plus an unbounded Chosen pump target.
- **Seedpod Squire** (`{3}{W/U}`, 3/3 Bird Scout, printed Flying): `WheneverSelfAttacks` with
  `PumpTarget(+1/+1)` on `Chosen((kind: Creature, controller: You, excluded_keywords: [Flying]))`.
  Hybrid mana is paid with either white or blue (CR 107.4e); target grant uses the shipped
  without-flying target predicate (Blessed Hippogriff // Tyr's Blessing).
- **Marshal of the Lost** (`{2}{W}{B}`, 3/3 Orc Warrior, printed Deathtouch):
  `WheneverControllerAttacks()` (one trigger for the whole declaring cohort; CR 508.1m/603.2c)
  with `PumpTarget(power: 0, toughness: 0)` scaled by
  `Amount(Count(BattlefieldCreatures(filter: (controllers: All, matching: (kind: Creature,
  combat_role: Attacking)))))`, `power_per_unit: 1`, `toughness_per_unit: 1`; target any creature.
  Copy of Battlesong Berserker's `Whenever you attack` shared target and Brambleguard Captain's
  scaled pump basis.
- **Haunted Hellride** (`{1}{U}{B}`, 3/3 Artifact Vehicle): `WheneverControllerAttacks()` with one
  target group `[0, 1, 2]` for `Chosen((kind: Creature, controller: You))`: `PumpTarget(+1/+0)`,
  `GrantKeywords([Deathtouch])`, `Untap` (all sharing the same chosen target). `activated_01` is
  Crew 1: `TapPermanents(AggregateMinimum(minimum: 1, contribution: CurrentPower), filter:
  (kind: Creature, controller: You), exclude_source: true)` and `AddTypes(Source, [Creature])`.
  Copy of Battlesong Berserker's shared target group, Aim High's Chosen(Creature) Untap (one-shot
  CR 701.26 untap, not an until-end-of-turn effect), and Brute Suit / Broadcast Rambler's Crew 1
  shape.

CR 508.1m/603.2c/508.3a (attack triggers), 115.1/601.2c (one target), 109.5/115.1 ("another"),
611.2a/514.2 (until-end-of-turn effects and expiry), 613.4c (layer 7c), 613.1f (layer 6), 702.2a-c
(deathtouch), 702.9a-b (flying), 702.19a-b (trample), 301.7/301.7a and 702.122a-e (Vehicle/Crew),
701.26 (untap), 107.4e (hybrid), 608.2h (X calculated on resolution). No new typed contract,
primitive or keyword was added.

## Pinned rulings disposition

- **Marshal of the Lost (1)**: 2025-04-04 — X is calculated only once, as the triggered ability
  resolves. Exercised by
  `q203_marshal_of_the_lost_counts_attackers_at_resolution_and_keeps_x_fixed`: an attacker leaving
  before resolution lowers X (computed as it resolves), and removing an attacker after resolution
  leaves the fixed pump unchanged.
- Eel-Hounds, Burrenton Shield-Bearers, Seedpod Squire and Haunted Hellride have zero pinned
  rulings.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q203_batch_a.rs` (registered in
`tricerules-core/tests/scenario.rs`); registry module
`tricerules/tricerules-cards/tests/q203_batch_a.rs` (registered in
`tricerules-cards/tests/suites/mechanic_registry.rs`).

- `q203_canary_attack_simplest_burrenton_shield_bearers_pumps_target`: declares attack, one
  pending trigger, chooses target, +0/+3 until cleanup.
- `q203_canary_attack_hardest_marshal_of_the_lost_scales_with_attacking_creatures`: three
  attackers produce one trigger; target gets +3/+3 until cleanup.
- `q203_attack_riders_cast_costs_and_underfunded_rejections`: all five exact casts including
  Seedpod Squire paid with white and with blue hybrid mana; underfunded rejections spend no mana.
- `q203_attack_riders_trigger_scopes_targets_and_modifiers`: Eel-Hounds source/opponent target
  rejections, +2/+2 and trample, non-target preservation, cleanup, stale-target fizzle;
  Burrenton opponent and self-target legality, +0/+3; Seedpod source/flyer/opponent rejections,
  controlled nonflier +1/+1, cleanup.
- `q203_marshal_of_the_lost_counts_attackers_at_resolution_and_keeps_x_fixed`: X from current
  attackers at resolution and fixed after resolution (pinned ruling), cleanup.
- `q203_haunted_hellride_crews_and_untaps_target_of_attack_trigger`: printed noncreature Vehicle,
  Crew 1 cost taps a creature with enough power and adds Artifact Creature 3/3 until cleanup;
  attack trigger rejects opponent and uncrewed-self targets, legally grants +1/+0 and deathtouch
  and untaps a tapped target, cleanup expiry.
- Registry tests `q203_batch_identity_matches_the_pinned_bulk`,
  `q203_cards_fingerprint_match_pinned_oracle_text`,
  `q203_attack_trigger_pump_riders_match_printed_shapes` assert identities, costs/bodies,
  keywords, trigger kinds, target filters, effect sequences, scale basis and Crew cost/effect.

Manual/GUI acceptance: **N/A** (shared engine surfaces only; no new interactive, networking,
privacy or physical-identity path).

## Evidence and delivery

- Red canary `build/campaign/queue-v203/evidence/20261221-054447-q203-red-canaries.log` (exit 101;
  all six batch canaries failed before RON admission).
- Green canary `build/campaign/queue-v203/evidence/20261221-061229-q203-green-canaries.log`
  (exit 0, 6/6).
- Focused scenario after review-fix rerun
  `build/campaign/queue-v203/evidence/20261221-084927-q203-scenario-tests.log` (exit 0, 18/18;
  supersedes the pre-review `20261221-061958` 16/16 run); focused registry
  `build/campaign/queue-v203/evidence/20261221-062329-q203-registry-tests.log` (exit 0, 5/5).
- Final preparation batch summary
  `build/campaign/queue-v203/evidence/20261221-085556-q203-prepare.log` (exit 0: formatting,
  canonical IDs, conformance, all 23 focused exact tests, authoring lint, 14 direct-RON maps with
  executable references, idempotent Refresh and refreshed checklist validation).
- Metadata Refresh added 14 fingerprint rows and 14 checklist flips (7332 -> 7346), no unrelated
  drift.

## Review and batch gate

- Round 1 frozen bundle SHA-256
  `04fe3a9a733f4d04848b7a49f1e771048718a8ec0cd62b32dd2bb223c6add343`: **approved for reviewed
  semantics**, no blocking defects, no missing required evidence. Accepted non-blocking attribution
  nit fixed without another review: `haunted_hellride.ron` now cites Aim High's Chosen(Creature)
  Untap as a one-shot CR 701.26 untap (not Aether Adept), and the family record matches. Optional
  evidence hardening (Crew 1 insufficient-power/source-exclusion rejection, crewed-self target,
  Marshal printed-deathtouch/opponent-target/bystander assertions) deferred as optional polish
  after green. No round-2 delta review was needed because the only change after approval was the
  comment/record attribution wording.
- Full batch gate on committed product tree `b798a72e7d8bd25d0730c36e8c70ca5d56897870` via
  `build/campaign/run-final-gate.sh`: passing gate
  `verify-5afde3f5-cb60-484b-b2b9-73737bfdbcfe` PASS exit 0
  (`build/campaign/queue-v203/evidence/20261221-091043-q203-gate-batch-v203.log`, summary
  `build/verification-logs/verify-5afde3f5-cb60-484b-b2b9-73737bfdbcfe/summary.json`): Git diff
  check, Card Data Check and dependency boundary, every package format check, all-target Clippy
  and the full Rust suite passed: **14,815 passed / 0 failed / 1 ignored across 21 suites**. The
  full batch gate covers `q203-01-color-anthem-paragons`, `q203-02-attack-trigger-pump-riders` and
  `q203-03-sacrifice-seals` (14 cards). Product commit `b798a72e7` was pushed to
  `origin/card-campaign`; `git ls-remote` verified remote SHA
  `b798a72e7d8bd25d0730c36e8c70ca5d56897870`. Manual/GUI acceptance: **N/A**.
