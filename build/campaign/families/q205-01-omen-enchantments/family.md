# q205-01-omen-enchantments (5 cards)

Queue-v205 family 1 (multi-clause composition, 5 cards). All five are Commander-legal normal
single-face Enchantments verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v205/families/q205-01-omen-enchantments/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is
`build/campaign/queue-v205/revalidation.tsv` (5 PASS). Pinned ruling counts: all five cards 0.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Omen of the Dead | 0aa9ee99-69a8-452b-a0d5-001384bdff3c | Flash / When this enchantment enters, return target creature card from your graveyard to your hand. / {2}{B}, Sacrifice this enchantment: Scry 2. | `tricerules/tricerules-cards/data/omen_of_the_dead.ron`; `authoring/review-maps/omen_of_the_dead.json` |
| Omen of the Forge | e11e2dc8-b28e-415d-9a5d-0eb46da8945c | Flash / When this enchantment enters, it deals 2 damage to any target. / {2}{R}, Sacrifice this enchantment: Scry 2. | `tricerules/tricerules-cards/data/omen_of_the_forge.ron`; `authoring/review-maps/omen_of_the_forge.json` |
| Omen of the Hunt | 53295b03-717d-481d-9d5c-212c5f30bbbf | Flash / When this enchantment enters, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle. / {2}{G}, Sacrifice this enchantment: Scry 2. | `tricerules/tricerules-cards/data/omen_of_the_hunt.ron`; `authoring/review-maps/omen_of_the_hunt.json` |
| Omen of the Sea | 41960d32-ddb5-42be-94b2-3a2e77ca148d | Flash / When this enchantment enters, scry 2, then draw a card. / {2}{U}, Sacrifice this enchantment: Scry 2. | `tricerules/tricerules-cards/data/omen_of_the_sea.ron`; `authoring/review-maps/omen_of_the_sea.json` |
| Omen of the Sun | 08740dda-0629-4b6f-bbcc-c8088105b5e7 | Flash / When this enchantment enters, create two 1/1 white Human Soldier creature tokens and you gain 2 life. / {2}{W}, Sacrifice this enchantment: Scry 2. | `tricerules/tricerules-cards/data/omen_of_the_sun.ron`; `authoring/review-maps/omen_of_the_sun.json` |

## Typed semantics and shipped analogues

All five share printed `Flash` (`Keyword::Flash`), one `WhenSelfEntersBattlefield` trigger with
`may: false`, and one `{2}{color}, SacrificeSelf:` activated ability resolving `Scry(count: 2)`:

- **Omen of the Dead** `{B}`: ETB trigger `MoveGraveyardCards(filter: (owner: Controller,
  card: Some((card_type: Some(Creature)))), destination: Hand)` with one required graveyard-card
  target group and prompt "Choose target creature card in your graveyard"; copied from Gravedigger
  / Cadaver Imp / Archaeomancer.
- **Omen of the Forge** `{1}{R}`: ETB trigger `DamageTarget(amount: 2, target: (kind: AnyTarget))`
  with one required target group and prompt "Choose any target"; copied from Akoum Boulderfoot and
  Seal of Fire.
- **Omen of the Hunt** `{2}{G}`: ETB trigger `SearchLibrary(optional: true, filter:
  Some((card_type: Some(BasicLand))), destination: Battlefield(tapped: true))`, hidden-zone /
  private search and shuffle; copied from Sylvan Ranger / Elven Passage optional search plus
  Rampant Growth-style tapped entry.
- **Omen of the Sea** `{1}{U}`: ETB trigger `[Scry(count: 2), Draw(count: 1)]` with scry completed
  before the draw; copied from Preordain's ordered scry-then-draw.
- **Omen of the Sun** `{2}{W}`: ETB trigger `[CreateTokens(token: "human_soldier_w_1_1", count:
  2), GainLife(amount: 2)]`; copied from Daysquad Marshal / Hero of the Nyxborn's registered 1/1
  white Human Soldier token and the reviewed token-plus-life composition.
- Activated ability on all five: costs `[Mana("{2}{color}"), SacrificeSelf]`, effect
  `[Scry(count: 2)]`; copied from Seal of Fire's sacrifice cost and Automatic Librarian's Scry 2.

CR 702.8a (flash), 603.6a (entry triggers), 115.1/115.4 (targets and any target), 120.3 (damage),
701.23/701.24 (search and shuffle), 614.1c (enters tapped), 701.22 (scry), 121.1 (draw), 111.10
(tokens), 119.3 (life gain), 602.1/602.2 (activated ability and costs), 118.3/701.21a (sacrifice
as cost), 404.1/400.7 (graveyard card identity on move) and 608.2b (stale-target fizzle). No new
typed contract, primitive, keyword or vocabulary was added.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q205_batch_a.rs` (registered in
`tricerules-core/tests/scenario.rs`); registry module
`tricerules/tricerules-cards/tests/q205_batch_a.rs` (registered in
`tricerules-cards/tests/suites/mechanic_registry.rs`).

- `q205_canary_omen_simplest_omen_of_the_forge_deals_two_and_scries`: exact ETB trigger target
  player damage to 18, exact `{2}{R}` sacrifice activation, source in graveyard as cost, private
  Scry 2 choice with top two candidates and bottom placement.
- `q205_canary_omen_hardest_omen_of_the_hunt_optional_search`: optional private basic-land search
  branch, nonbasic and opponent library exclusion, found land enters tapped, library shuffle log.
- `q205_omen_enchantments_cast_costs_flash_and_underfunded_rejections`: all five cast at Flash
  timing on the opponent's main phase for exact printed costs, and underfunded casts reject with
  no mana spent and card retained.
- `q205_omen_of_the_dead_returns_creature_card_and_fizzles_stale_target`: own graveyard creature
  card returns to hand; noncreature and opponent graveyard cards rejected; Coffin Purge in
  response exiles the chosen card and the trigger fizzles.
- `q205_omen_of_the_forge_entry_damage_targets_player_or_creature_and_fizzles_stale`: opponent
  player takes 2; creature takes 2; noncreature artifact is not a legal any-target; Unsummon in
  response makes the trigger fizzle.
- `q205_omen_of_the_hunt_declining_search_does_not_shuffle`: decline branch leaves library and
  battlefield unchanged with no shuffle event.
- `q205_omen_of_the_sea_entry_scries_then_draws_privately`: private Scry 2, rejected three-card
  submission, chosen card put on bottom before the draw, drawn card is the kept top card,
  opponent hand unchanged.
- `q205_omen_of_the_sun_creates_two_human_soldiers_and_gains_two_life`: two distinct 1/1
  `human_soldier_w_1_1` tokens on the controller's battlefield, controller gains 2 life.
- `q205_omen_enchantments_sacrifice_scry_two_and_reject_bad_costs_atomically`: exact sacrifice
  cost and graveyard-as-cost, Scry 2 resolution, wrong-color and underfunded rejections without
  spending or sacrificing, foreign-controller rejection after priority pass, second activation
  impossible after sacrifice.
- Registry `q205_batch_identity_matches_the_pinned_bulk`,
  `q205_cards_fingerprint_match_pinned_oracle_text` and
  `q205_omen_enchantments_match_printed_shapes` assert identity, costs, types, colors/color
  identity, Flash, all trigger effects/targeting, activated costs/effects and tokens.

Manual/GUI acceptance: **N/A** (shared engine surfaces only; no interactive, networking, privacy or
physical-identity path).

## MTG applicability

All five cards are Commander-legal and fully represented with existing typed primitives. CR
702.8a, 603.6a, 115.1/115.4, 120.3, 701.23/701.24, 614.1c, 701.22, 121.1, 111.10, 119.3,
602.1/602.2, 118.3/701.21a, 404.1/400.7 and 608.2b apply as listed above; no ruling, simplification
or unsupported clause is deferred.

## Evidence

- Red canaries `build/campaign/queue-v205/evidence/20261221-132808-797-q205-red-canaries.log`
  (exit 101; all six canaries failed before RON admission).
- Green canaries `build/campaign/queue-v205/evidence/20261221-134402-268-q205-green-canaries.log`
  (exit 0, 6/6).
- Focused scenario `build/campaign/queue-v205/evidence/20261221-135729-750-q205-scenario-tests.log`
  (exit 0, 22/22) and focused registry
  `build/campaign/queue-v205/evidence/20261221-141248-938-q205-registry-tests.log` (exit 0, 5/5).
- Final preparation `build/campaign/queue-v205/evidence/20261221-142404-q205-prepare.log`
  (exit 0: formatting, canonical IDs, conformance, all 27 exact focused tests, authoring lint,
  14 direct-RON maps with executable references, idempotent Refresh and refreshed checklist
  validation; logs under `build/verification-logs/prepare-card-batch-58372ad5-065d-4405-b4eb-0c695969259d/`).
- Metadata Refresh added 14 fingerprint rows and 14 checklist flips (7359 -> 7373), no unrelated
  drift.

## Review

- Round 1 frozen bundle SHA-256
  `b41e2fbf8461e2a7a44d3f3f876eab070b7e4148966c08af6965bbc52e1f9538`: **approved for reviewed
  semantics**, no blocking defects, no missing evidence. Accepted non-blocking nits without
  another review: the Omen of the Hunt canary names `grizzly_bears` as a nonbasic exclusion
  example (it is a nonland; the typed `BasicLand` filter and registry shape test establish the
  filter), and the Omen of the Sun scenario checks token identity/P-T/distinctness/no Flying but
  not explicit white color/Human Soldier subtypes (the registered token definition is pinned and
  registry-covered).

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
