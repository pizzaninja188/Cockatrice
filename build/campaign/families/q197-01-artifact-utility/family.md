# q197-01-artifact-utility (5 cards)

Queue-v197 family 1 (multi-clause composition, 5 cards). All five are Commander-legal normal
single-face cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v197/families/q197-01-artifact-utility/source/<oracle_id>.json`
and `rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v197/revalidation.tsv`
(5 PASS). Pinned ruling counts: Bat'leth 0, Type-2 Phaser 0, Thrór's Map 0, Copper Tablet 0,
Contagion Clasp 7 (2011-01-01 and 2023-02-04).

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Bat'leth | 1000d26e-7a29-48df-806f-9eb7d4e1082d | When this Equipment enters, target creature an opponent controls gets -2/-2 until end of turn. / Equipped creature gets +2/+0. / Equip {2} | `tricerules/tricerules-cards/data/batleth.ron`; `authoring/review-maps/batleth.json` |
| Type-2 Phaser | 9d4d3682-e904-412d-b8ae-734962865dfb | When this Equipment enters, tap target creature an opponent controls and put a stun counter on it. / Equipped creature gets +3/+0. / Equip {3} | `.../data/type-2_phaser.ron`; `.../review-maps/type-2_phaser.json` |
| Thrór's Map | 925cacdc-6d09-4fbd-9258-9f0539da180c | When Thrór's Map enters, search your library for a basic land card, reveal it, put it into your hand, then shuffle. / {2}, {T}: Draw a card, then discard a card. | `.../data/thrors_map.ron`; `.../review-maps/thrors_map.json` |
| Copper Tablet | 16d1023b-2162-4010-8bf4-218dbe7c99a0 | At the beginning of each player's upkeep, this artifact deals 1 damage to that player. | `.../data/copper_tablet.ron`; `.../review-maps/copper_tablet.json` |
| Contagion Clasp | 43f2d81e-aa01-4fa9-9046-6a27a05dbd2d | When this artifact enters, put a -1/-1 counter on target creature. / {4}, {T}: Proliferate. | `.../data/contagion_clasp.ron`; `.../review-maps/contagion_clasp.json` |

## Typed semantics and shipped analogues

- **Bat'leth**: `Artifact — Equipment` for `{2}{B}`; `WhenSelfEntersBattlefield` trigger line 1
  `PumpTarget(power: -2, toughness: -2, subject: Chosen(Creature, controller Opponent))` with one
  1/1 opponent-creature target group (Eyeblight Assassin entry shrink-pump analogue); static line
  2 `AttachedModifier(delta_power: 2, delta_toughness: 0)` and activated line 3 `{2}` `Equip`
  targeting a creature you control (Trusty Machete analogue). CR 301.5/702.6, 603.6a, 613.4c,
  611.2a/514.2, 115.1, 608.2b and 701.3. No pinned ruling.
- **Type-2 Phaser**: `Artifact — Equipment` for `{2}`; entry trigger line 1 applies `Tap` then
  `PutCounters(Stun, 1)` to the same `Chosen(Creature, controller Opponent)` target (Referee Squad
  analogue); static line 2 `AttachedModifier(delta_power: 3, delta_toughness: 0)`; activated line
  3 `{3}` `Equip` (Trusty Machete analogue). CR 301.5/702.6, 603.6a, 701.26, 122.1f, 613.4c,
  115.1, 608.2b and 701.3. No pinned ruling.
- **Thrór's Map**: `Legendary Artifact` for `{2}`; entry trigger line 1
  `SearchLibrary(controller, count 1, filter BasicLand, destination Hand, shuffle true, reveal
  true)` (Lay of the Land analogue); activated line 2 costs `{2}, {T}` and runs the two-step
  `program` `Perform(Draw(Controller, 1))` then `Perform(Discard(Controller, Exact(1)))` (Merfolk
  Traders analogue). CR 603.6a, 701.23/701.24, 602.1/602.2, 118.3, 121.1, 701.9 and 608.2c. No
  pinned ruling.
- **Copper Tablet**: `Artifact` for `{2}`; triggered line 1
  `AtBeginningOfUpkeep(player: AnyPlayer)` → `DamagePlayer(amount: Fixed(1), who:
  AffectedPlayer)` (Sulfuric Vortex analogue). CR 503.1a, 603.3a, 603.3b, 608.2c and 120.3. No
  pinned ruling.
- **Contagion Clasp**: `Artifact` for `{2}`; mandatory entry trigger line 1
  `PutCounters(MinusOneMinusOne, 1, subject: Chosen(Creature))` with one 1/1 creature target
  group (Skinrender counter analogue); activated line 2 costs `{4}, {T}` and runs the single-step
  `program` `Perform(Proliferate)` (Karn's Bastion analogue). CR 603.6a, 122.1, 701.8, 701.34,
  115.1 and 608.2b. All seven pinned rulings are dispositioned here:
  1. 2011-01-01 mandatory target: if you are the only player who controls a creature, you must
     target one of them — **exercised** by casting with only the controller's 2/2 on the
     battlefield, targeting it (legal), and by the no-creature case where the trigger is removed.
  2. 2023-02-04 an ability that triggers "Whenever you proliferate" triggers even if you chose no
     permanents or players — **exercised** with a battlefield `Ezuri, Stalker of Spheres` whose
     `WheneverYouProliferate` draw trigger fires after choosing zero recipients.
  3. 2023-02-04 may choose any permanent/player with a counter including opponents', but not cards
     in other zones — **exercised** by choosing an opponent's counter-bearing creature, the
     opponent's poison counter, a multi-counter permanent, rejecting a graveyard card in the offer
     and as an illegal submission.
  4. 2023-02-04 choosing zero or any subset is legal — **exercised** by the zero-recipient and
     partial-selection runs with unchosen objects/players verified unchanged.
  5. 2023-02-04 a chosen permanent/player with multiple counter kinds gets one of each — **exercised**
     by the artifact holding +1/+1 and charge counters (both increment) and a multi-kind creature.
  6. 2023-02-04 players can respond to the spell/ability whose effect includes proliferating, but
     choices cannot be answered once resolution starts — **exercised in part** by the activated
     ability being placed on the stack before resolution and by the wrong-player/bad-recipient
     rejections preserving the pending Proliferate prompt; response-window stack priority is shared
     engine behavior also exercised elsewhere.
  7. 2023-02-04 +1/+1 and -1/-1 counters on the same permanent are removed in pairs as an SBA —
     **exercised** by targeting a 2/2 holding one +1/+1 counter with the Clasp entry, leaving zero
     counters of both kinds and a 2/2 body after the SBA pass.

No new typed contract, primitive, keyword or presentation shape was added. The family has no new
private hidden-zone or interactive surface beyond shared search/draw-discard/upkeep/Proliferate
behavior; manual/GUI acceptance is **N/A**.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q197_batch_a.rs` (21 tests in batch),
registered in `tricerules-core/tests/scenario.rs`; registry module
`tricerules/tricerules-cards/tests/q197_batch_a.rs` (5 tests), registered in
`tricerules-cards/tests/suites/mechanic_registry.rs`.

- `q197_canary_artifact_simplest_batleth`: casts for `{2}{B}`, gives an opponent 3/3 -2/-2
  until cleanup through the entry trigger, then pays `{2}` to equip and grants exactly +2/+0.
- `q197_canary_artifact_hardest_contagion_clasp`: casts for `{2}`, puts a mandatory -1/-1 counter
  on target, then pays `{4}, {T}` and resolves the Proliferate choice adding a second counter.
- `q197_batleth_entry_target_scope_expiry_and_equip_rules`: own-creature target rejection,
  opponent target and cleanup expiry, 2/2 zero-toughness death, stale target fizzle, no-target
  trigger removal, equip target scope/re-equip/+2/+0 movement, foreign equip rejection and
  sorcery-speed timing rejection on the opponent's turn.
- `q197_type_2_phaser_taps_stuns_and_equips`: opponent-creature tap + stun counter including an
  already-tapped target, stun counter replaces the next untap and is removed, `{3}` equip with
  +3/+0 and re-equip, stale entry target fizzle and foreign equip rejection.
- `q197_thrors_map_basic_search_and_loot_program`: `{2}` cast, ETB search offers only own basic
  lands (not nonbasic or opponent's library), chosen land goes to hand, one shuffle; `{2}, {T}`
  draw then private mandatory discard (drawn and held cards offered, empty/wrong-player
  submissions rejected, hand net unchanged, opponent zones untouched); underfunded/tapped/foreign
  activation rejections.
- `q197_copper_tablet_hits_each_upkeep_player`: cast for `{2}`, triggers on each player's upkeep
  under the artifact controller's ownership, deals exactly 1 to that upkeep's player, and hits
  the controller on the controller's own upkeep.
- `q197_contagion_clasp_target_and_proliferate_rulings`: own-creature mandatory target and
  +1/+1 with -1/-1 pair cancellation, no-creature trigger removal, stale entry target fizzle;
  Proliferate with zero recipients still triggers `WheneverYouProliferate` and draws, rejects the
  graveyard card/non-controller answer, rejects invalid selection atomically, adds one of each
  existing counter kind to opponent/multi-kind recipients and increments opponent poison while
  leaving unchosen permanent/player/graveyard counters unchanged.
- `q197_all_cards_reject_underfunded_casts_atomically`: shared 14-card cast matrix.

Registry: `q197_batch_identity_matches_the_pinned_bulk`,
`q197_cards_fingerprint_match_pinned_oracle_text`, and `q197_artifact_utility_shapes` assert
exact printed identity, fingerprints, Bat'leth/Phaser Equipment modifiers and entry trigger
filters, Thrór's Map basic-land hand search and draw-discard program, Copper Tablet upkeep damage
to AffectedPlayer, and Contagion Clasp counter/Proliferate program.

## Presentation and evidence

Review maps cover every normalized Oracle line with exact typed paths; no `Fallback`, no token
dependencies. Five fingerprint rows match pinned normalized text. Intended red canary
`build/campaign/queue-v197/evidence/20261219-003341-818-q197-red-canary.log` (cargo test exit 101;
wrapper `red-canary.exit` records 1, all six batch canaries including the Bat'leth and Contagion
Clasp canaries failed as missing-card failures); green canary
`build/campaign/queue-v197/evidence/20261219-004204-059-q197-green-canary.log` (exit 0, 6/6).
Focused scenario `build/campaign/queue-v197/evidence/20261219-012751-360-q197-scenario-tests.log`
(exit 0, 21/21); focused registry
`build/campaign/queue-v197/evidence/20261219-013507-069-q197-registry-tests.log` (exit 0, 5/5).
Preparation `prepare-card-batch-0acbe6e6-6dd0-4dae-854c-3865b285e023` /
`card-evidence-3fc4a1a1-dc05-44f9-ab0d-69b3588b4a5c` (exit 0: format, canonical IDs, conformance,
all 26 focused tests, authoring lint, 14 maps with executable references, idempotent Refresh).
Metadata Refresh `card-data-cb9ab306-9701-40d1-87b2-673eda6379e1` (initial
`card-data-b36c7252-baa0-489e-aac5-33c34dd5bc7f`) added 14 batch fingerprint rows and 14 checklist
flips (7238 → 7252 full, 8 partial unchanged), no unrelated drift. `git diff --check` passed at
freeze.

## Review and delivery

Round 1 review (`round1-review-bundle-q197-01-artifact-utility`, bundle SHA-256
`8f3c8d51f8a72349c738488762a9fbcc1559c15c11cad4a8092f78fe6dbf4993`): **approved for reviewed
semantics**, no blocking defects and no missing required evidence. Deferred optional non-blocking
nits recorded by the reviewer: the Bat'leth equip opponent-target rejection used a 2/2 opponent
creature already killed by the entry trigger (typed shape plus shared equipment tests cover live
opponent rejection); Contagion Clasp lacks separate foreign/tapped/underfunded activation
subcases for `{4}, {T}` (exact shape and shared engine activation checks cover it); Thrór's Map
checks `reveal: true` by typed shape without asserting a public reveal event and checks opponent
zones only via hand length. Red-canary wrapper exit wording was corrected as an accepted record
nit (`red-canary.exit` = 1; cargo test exit 101). Combined batch gate passed.

Final combined batch gate on the unchanged committed product tree `2624aea3eb034d70fbe6cdf90ab7340f9cad13c5`
via `build/campaign/run-final-gate.sh`:

- Passing combined gate `verify-2b05aee7-6538-47dc-a90c-60507802b530` PASS exit 0:
  `build/campaign/queue-v197/evidence/gate-batch-v197.log` / `.exit`, summary
  `build/verification-logs/verify-2b05aee7-6538-47dc-a90c-60507802b530/summary.json`.
  Git diff check, Card Data Check and dependency boundary, every package format check,
  all-target Clippy and the full Rust suite passed: **14,670 passed / 0 failed / 1 ignored
  across 21 suites** (the 14,644 q196 baseline plus 26 new q197 tests: 21 scenario, 5 registry).
  The combined gate covers `q197-01-artifact-utility`,
  `q197-02-return-to-hand-creatures` and `q197-03-activated-creature-abilities` (14 cards).
  Product commit `2624aea3eb034d70fbe6cdf90ab7340f9cad13c5` was pushed to
  `origin/card-campaign`; `git ls-remote` verified that remote SHA. Manual/GUI acceptance:
  **N/A** (shared engine surfaces only; no new interactive, networking, privacy or
  physical-identity path).
