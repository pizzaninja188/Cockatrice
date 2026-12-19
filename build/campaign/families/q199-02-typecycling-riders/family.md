# q199-02-typecycling-riders (5 cards)

Queue-v199 family 2 (multi-clause composition, 5 cards). All five are Commander-legal normal
single-face cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v199/families/q199-02-typecycling-riders/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v199/revalidation.tsv`
(5 PASS). Pinned ruling counts: Lórien Revealed 2, Ice Flan 0, Oliphaunt 2, Stockman, Mad
Fly-entist 0, Troll of Khazad-dûm 2.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Lórien Revealed | 66f28905-c7fc-4ada-8fa0-199626d9bedb | Draw three cards. / Islandcycling {1} | `tricerules/tricerules-cards/data/lorien_revealed.ron`; `authoring/review-maps/lorien_revealed.json` |
| Ice Flan | 3b7120a6-700b-4c61-bea4-a835f0cc0bcb | When this creature enters, tap target artifact or creature an opponent controls. Put a stun counter on it. / Islandcycling {2} | `.../data/ice_flan.ron`; `.../review-maps/ice_flan.json` |
| Oliphaunt | 186b2256-4af3-48cb-96b0-b0e80a7ee6dc | Trample / Whenever this creature attacks, another target creature you control gets +2/+0 and gains trample until end of turn. / Mountaincycling {1} | `.../data/oliphaunt.ron`; `.../review-maps/oliphaunt.json` |
| Stockman, Mad Fly-entist | baa4cb1b-6fb5-46df-9cdd-54421ee0fc88 | Flying / When Stockman enters, draw a card, then discard a card. / Islandcycling {2} | `.../data/stockman,_mad_fly-entist.ron`; `.../review-maps/stockman,_mad_fly-entist.json` |
| Troll of Khazad-dûm | 222fd9fc-7af4-4269-bbb9-cd7b8ac029bd | This creature can't be blocked except by three or more creatures. / Swampcycling {1} | `.../data/troll_of_khazad-dum.ron`; `.../review-maps/troll_of_khazad-dum.json` |

## Typed semantics and shipped analogues

- **Lórien Revealed**: `Sorcery` for `{3}{U}{U}`. Line 1 `Draw(Controller, Fixed(3))`; line 2 hand-zone
  `activated_01` ({1}, `DiscardSelf`, `SearchLibrary(filter: required_subtypes ["Island"],
  destination Hand, reveal true, shuffle true)`). Copy of Blood Divination Draw three and
  Chartooth Cougar's hand-zone typecycling shape (CR 702.29a-f, 118.3, 121.1, 701.23/701.24).
- **Ice Flan**: `Creature — Elemental Ooze` for `{4}{U}{U}`, 5/4. Line 1 `WhenSelfEntersBattlefield`
  triggers `Tap(Chosen(AnyPermanent, Opponent, permanent_types [Artifact, Creature]))` then
  `PutCounters(Stun, Fixed(1), same chosen)` with one mandatory group (effect indices [0, 1]);
  line 2 hand-zone Islandcycling `{2}`. Copy of Mechanozoa/Type-2 Phaser's entry tap+stun and
  Chartooth Cougar's typecycling shape (CR 603.6a, 701.26, 122.1f, 115.1/608.2b).
- **Oliphaunt**: `Creature — Elephant` for `{5}{R}`, 6/4, printed `Trample`. Line 2 attack trigger
  `WheneverSelfAttacks(minimum_other_attackers: 0)` pumps `Chosen(Creature, You,
  excluded_objects: [Source])` +2/+0 and grants Trample (same subject), one mandatory target group
  (effect indices [0, 1]); line 3 hand-zone Mountaincycling `{1}`. Copy of Aerial Guide's
  source-excluding another controlled creature grant, shipped PumpTarget/GrantKeywords until-end-of-turn
  and Chartooth Cougar's typecycling shape (CR 702.19a-b, 508.3a/603.2c, 115.1/601.2c, 109.5,
  611.2a/514.2, 702.29a-f).
- **Stockman, Mad Fly-entist**: `Legendary Creature — Insect Mutant Scientist` for `{4}{U}`, 3/4,
  `Flying`. Line 2 `WhenSelfEntersBattlefield` ordered `program` steps `draw_cards: Draw(Controller,1)`
  then `discard_cards: Discard(Controller, Exact(1))`; line 3 hand-zone Islandcycling `{2}`. Copy of
  Cloistered Telepath/Flying ETB loot program and Chartooth Cougar's typecycling shape (CR 702.9a-b,
  603.6a, 121.1, 701.9, 702.29a-f).
- **Troll of Khazad-dûm**: `Creature — Troll` for `{5}{B}`, 6/5. Line 1 static
  `SelfCombatRestriction(restriction: minimum_blockers Some(3))`; line 2 hand-zone Swampcycling
  `{1}`. Copy of Rampaging Ceratops' minimum-blockers restriction and Chartooth Cougar's
  typecycling shape (CR 509.1b, 702.29a-f, 118.3, 701.23/701.24).

No new typed contract, primitive, keyword or presentation shape was added. Maps cover every raw
printed line, including the Stockman Program leaf paths; no tokens are referenced. Manual/GUI
acceptance is **N/A** (shared engine surfaces only).

## Pinned rulings disposition

The two pinned 2023-06-16 typecycling rulings are shared by Lórien Revealed, Oliphaunt and Troll
of Khazad-dûm (each count 2); Ice Flan and Stockman, Mad Fly-entist have no pinned rulings.

1. "Typecycling is a form of cycling. Any ability that triggers on a card being cycled also
   triggers on a card being typecycled. Any ability that stops a cycling ability from being
   activated also stops a typecycling ability from being activated." — **exercised** for all five
   cards through the one hand-zone activated-ability shape (same as Chartooth Cougar/Valley
   Rannet) and by `q199_typecycling_shared_costs_subtypes_no_draw_and_discard_observer`, where
   Hekma Sentinels' "cycle or discard" trigger fires exactly once per cycled card and resolves
   before the search; the activation-prohibition half is N/A because engine activation-prohibition
   effects reach only battlefield abilities, never a hand-zone typecycling ability (the same
   disposition recorded for Twisted Abomination).
2. "Unlike the normal cycling ability, typecycling doesn't allow you to draw a card. Rather, it
   lets you search your library for a card with the type or types indicated by the ability name."
   — **exercised** for every card by the shared scenario: exact subtype filter (Island, Mountain
   or Swamp), nonbasic matching land accepted (Tundra/Blood Crypt), wrong land excluded, found
   card publicly revealed and moved to hand, hand size net zero (no draw), decline with an
   available land leaves it in the library, underfunded and stale-generation activations rejected
   atomically, opponent zones unchanged.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q199_batch_a.rs` (18 tests in batch),
registered in `tricerules-core/tests/scenario.rs`; registry module
`tricerules/tricerules-cards/tests/q199_batch_a.rs` (5 tests), registered in
`tricerules-cards/tests/suites/mechanic_registry.rs`.

- `q199_canary_typecycling_simplest_lorien_revealed`: cast for `{3}{U}{U}` drawing exactly three,
  Islandcycling `{1}` search (basic + nonbasic Tundra, no draw, decline), underfunded/stale rejection.
- `q199_canary_typecycling_hardest_oliphaunt`: cast 6/4 Trample, attack trigger target validation
  (self/opponent rejected, another controlled creature accepted), +2/+0 and Trample until cleanup,
  Mountaincycling `{1}` basic+nonbasic Blood Crypt search/no draw/decline/underfunded.
- `q199_typecycling_ice_flan_tap_stun_and_cycling`: cast 5/4, entry target artifact-or-creature
  opponent scope, tap + stun counter, already-tapped stun skip next untap, stale target fizzle.
- `q199_typecycling_stockman_flying_loot_and_cycling`: cast legendary 3/4 Flying, ordered ETB
  draw-top then mandatory discard (empty choice rejected), opponent hand and library unchanged.
- `q199_typecycling_troll_of_khazad_dum_cast_body`: cast 6/5 Troll.
- `q199_typecycling_shared_costs_subtypes_no_draw_and_discard_observer`: all five cycling costs,
  subtype filters, nonbasic lands, reveal event, no draw, decline, underfunded/stale rejections,
  opponent preservation and Hekma Sentinels observer.
- `q199_combat_restrictions_menace_and_three_or_more_blockers`: actual Troll rejects 1/2 blockers
  and accepts 3.
- `q199_all_cards_reject_underfunded_casts_atomically`: shared 15-card cast rejection matrix.
- Registry `q199_batch_identity_matches_the_pinned_bulk`,
  `q199_cards_fingerprint_match_pinned_oracle_text`, `q199_typecycling_rider_shapes` assert exact
  identity, fingerprints, cycling ability shape/costs/search, draw/spell effects, entry triggers,
  attack trigger, ordered program and combat restriction.

## Evidence and delivery

- Canaries: simplest Lórien Revealed and hardest Oliphaunt were red before RON admission
  (`build/campaign/queue-v199/evidence/20261219-053446-111-q199-red-canary.log`, wrapper exit 1,
  6/6 canaries MissingCard) and green after canary RONs
  (`build/campaign/queue-v199/evidence/20261219-054410-974-q199-green-canary.log`, exit 0, 6/6).
- Focused scenario tests `build/campaign/queue-v199/evidence/20261219-070139-012-q199-scenario-tests.log`
  (exit 0, 18/18); focused registry tests
  `build/campaign/queue-v199/evidence/20261219-070850-036-q199-registry-tests.log` (exit 0, 5/5).
- Preparation `prepare-card-batch-baf9a8f7-2790-43f8-ad28-6a1ebe264361` /
  `card-evidence-86c875c7-bf96-4522-89a9-ff1451a089df` (exit 0, all 23 focused tests, 15 maps,
  idempotent Refresh); summary
  `build/campaign/queue-v199/evidence/20261219-070920-338-q199-prepare.log`.
- Metadata Refresh: initial `card-data-b1bbfb59-f84c-4235-b73e-50897f369cc2` and idempotent
  preparation `card-data-003bcb41-7e35-4dfb-951a-5836e46d4ae1`: 15 fingerprint rows,
  15 checklist flips, implemented count 7263 -> 7278 full (8 partial unchanged); no unrelated
  drift.

## Review and batch gate

- Round 1 frozen bundle SHA-256
  `71b31a7384b4c9d7517d2007af92051edd872a4ab9807a822cce6f277b78fa36`: **changes required**
  (freeze script bundled q198 test paths). Non-blocking nits accepted and fixed: Stockman scenario
  now snapshots and asserts opponent hand/library unchanged; typecycling ruling comments and this
  record now state the activation-prohibition half is N/A (engine prohibition reaches only
  battlefield abilities, never hand-zone typecycling) while Hekma Sentinels exercises the
  cycling/discard trigger; map wording clarified that shared scenario covers Islandcycling.
- Round 2 delta bundle SHA-256
  `5023e4eda0162dc318312fa8c2727375425f71a95908ef0f44402cec4458eb6c`: **approved for reviewed
  semantics**, no blocking defects or missing required evidence. Accepted non-blocking nit:
  `stockman,_mad_fly-entist.json` wording noted shared cycling coverage (fixed).
- Audit-trail note: pre-fix round-1 bundle files on disk were overwritten during re-freeze;
  original hash/findings are preserved in `delta-review-brief.md` and the round-2 bundle.
- Combined final batch gate on the unchanged committed product tree
  `457418922ed6ab18eabe14d834613e9e15e45abd` via `build/campaign/run-final-gate.sh`:
  passing combined gate `verify-c5fb0543-4f07-473d-955a-29eb4036d9b5` PASS exit 0
  (`build/campaign/queue-v199/evidence/gate-batch-v199.log` / `.exit`, summary
  `build/verification-logs/verify-c5fb0543-4f07-473d-955a-29eb4036d9b5/summary.json`).
  Git diff check, Card Data Check and dependency boundary, every package format check, all-target
  Clippy and the full Rust suite passed: **14,716 passed / 0 failed / 1 ignored across 21
  suites** (the 14,693 q198 baseline plus 23 new q199 tests: 18 scenario, 5 registry). The
  combined gate covers `q199-01-additional-cost-or-pay`, `q199-02-typecycling-riders` and
  `q199-03-regenerate-auras` (15 cards). Product commit
  `457418922ed6ab18eabe14d834613e9e15e45abd` was pushed to `origin/card-campaign`;
  `git ls-remote` verified that remote SHA. Manual/GUI acceptance: **N/A** (shared engine
  surfaces only; no new interactive, networking, privacy or physical-identity path).
