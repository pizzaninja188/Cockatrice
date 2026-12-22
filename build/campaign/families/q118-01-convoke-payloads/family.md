# queue-v118 family 01 — convoke payloads

Four cards whose shared typed entry is the printed `Convoke` keyword on the card face, each with
exactly one shipped payload shape. This is the four-card remainder of the delivered
`q107-02-convoke-payloads` family, now admitting one creature, one X-spell and the any-graveyard
reanimation shape.

## Delivery summary

| Item | Value |
|---|---|
| Family | q118-01-convoke-payloads |
| Cards | 4 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v118/` |
| Batch | queue-v118, one consolidated gate covering families 01–03 (18 cards) |
| Status | **verified** — review approved; batch gate `verify-3ea1d11a-8845-44e0-85da-7bfb0fb6b3d7` exit 0 |

## Cards

| Card | Oracle ID | Cost | Type | Body | Printed payload |
|---|---|---|---|---|---|
| Conclave Phalanx | `5a1bebe9-c940-4fac-8572-0833808eaa55` | `{4}{W}` | Creature — Human Soldier | 2/4 | entry: gain 1 life for each creature you control |
| Covenant of Blood | `20ca6a15-ba88-4efd-b5bd-da5938e9a43e` | `{6}{B}` | Sorcery | — | 4 damage to any target and gain 4 life |
| Endless Obedience | `312a831a-5da9-4a22-9974-f2d90ae3eb75` | `{4}{B}{B}` | Sorcery | — | put target creature card from a graveyard onto the battlefield under your control |
| Transcendent Message | `1f7f7765-aeb9-4e47-a6b9-ce823bb29e33` | `{X}{U}{U}{U}{U}` | Instant | — | draw X cards |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v118/families/01-convoke-payloads/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **6 / 7 / 6 / 6**
(shared 2024-01-12 convoke rulings plus Covenant of Blood's 2014-07-18 fizzle ruling).

The six shared convoke rulings are dispositioned once:

1. *"If a creature you control has a mana ability with {T} in the cost, activating that ability
   while casting a spell with convoke will result in the creature being tapped before you pay the
   spell's costs."* — **N/A:** no member adds a mana ability. The engine path is already held by
   q107's `issue_494_damage_mana.rs` coverage; no family member introduces a new interaction.
2. *"You can tap any untapped creature you control to convoke a spell, even one you haven't
   controlled continuously since the beginning of your most recent turn."* — **EXERCISED** by
   `q118_convoke_canary_simplest_conclave_phalanx_convokes_and_gains_life_per_creature`, which
   marks all four outlets summoning sick and requires the cast to succeed and tap them.
3. *"When calculating a spell's total cost … Convoke applies after the total cost is calculated.
   Convoke doesn't change a spell's mana cost or its mana value."* — **EXERCISED:** the Conclave
   canary asserts the stack object's mana value is the printed 5, and the Transcendent Message
   canary asserts the announced X and the exact blue-pip payment.
4. *"Because convoke isn't an alternative cost, it can be used in conjunction with alternative
   costs."* — **N/A:** no member prints an alternative cost.
5. *"Tapping an untapped creature that's attacking or blocking to convoke a spell won't cause that
   creature to stop attacking or blocking."* — **N/A for this family:** no member introduces a new
   combat interaction; the shipped convoke engine path is covered by q98's Stoke the Flames
   scenario.
6. *"Tapping a multicolored creature using convoke will pay for {1} or one mana of your choice of
   any of that creature's colors."* — **N/A:** every convoked fixture creature is monocolored. The
   color rule is covered by q107's dedicated `q107_convoke_rejects_a_coloured_pip_and_consumes_no_outlet`.

Covenant of Blood's 2014-07-18 ruling — *"If the target permanent or player is an illegal target
when Covenant of Blood tries to resolve, it won't resolve and none of its effects will happen. You
won't gain any life."* — is **EXERCISED** by
`q118_convoke_covenant_of_blood_stale_target_gains_no_life` (a fizzle log plus an unchanged life
total).

Transcendent Message's X interaction is governed by CR 107.3a-b and 601.2f rather than a
card-specific ruling: X is chosen while casting, the total cost is fixed, then convoke taps for
the generic symbols; the scenario asserts X=3, exactly four blue mana paid and three cards drawn.

## The stable typed shape

`CardFace::keywords: [Convoke]` plus exactly one payload entry. Convoke is the same face-level
`Keyword` the delivered q107 family and 42 registered cards already use, so creature and spell
faces take the identical casting/payment path. The payloads are independent shipped typed entries:

| Payload | Typed destination | Shipped analogue |
|---|---|---|
| life per controlled creature | `GainLife(Count(BattlefieldCreatures(controllers: Controller)))` | Dwarven Priest; Loxodon Restorer supplies the Convoke-plus-entry shape |
| 4 damage any target + 4 life | `DamageTarget(4, AnyTarget)` + `GainLife(4)` | Warleader's Helix |
| any-graveyard reanimation | `MoveGraveyardCards(owner: AnyPlayer, destination: Battlefield)` | Hymn of Rebirth |
| draw X | `Draw(count: X)` | Mind Spring; Worldsoul Colossus is the shipped X-plus-Convoke precedent |

## Copy from / differences / distinguishing tests

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Conclave Phalanx | Loxodon Restorer + Dwarven Priest | 2/4 Human Soldier; life equals the live controlled-creature count, including itself | `q118_convoke_canary_simplest_conclave_phalanx_convokes_and_gains_life_per_creature` |
| Covenant of Blood | Warleader's Helix | black sorcery with Convoke; the pinned fizzle ruling adds the no-life assertion | `q118_convoke_covenant_of_blood_damages_player_and_gains_four`, `q118_convoke_covenant_of_blood_stale_target_gains_no_life` |
| Endless Obedience | Hymn of Rebirth | black sorcery with Convoke; any player's graveyard | `q118_convoke_endless_obedience_returns_an_opponents_creature_under_your_control`, `..._rejects_a_noncreature_graveyard_card`, `..._stale_target_fizzles` |
| Transcendent Message | Mind Spring + Worldsoul Colossus | instant with four blue pips and Convoke | `q118_convoke_canary_hardest_transcendent_message_convokes_generic_x_and_draws_x` |

Reused evidence: every typed effect, target filter, payment and X path ships. This family adds the
actual identities, costs, body, mode order and line presentation; no primitive, composition,
engine, protobuf, relay or client change.

## Canaries and ordering

- **Simplest: Conclave Phalanx.** One mana colour, four generic convoke symbols, one shipped entry
  trigger; the canary also holds the summoning-sick and mana-value rulings.
- **Hardest: Transcendent Message.** X plus Convoke: X is announced first, the four blue pips
  are paid from the pool while three generic symbols are convoked, and the draw equals the chosen
  X. The separate coloured-pip rejection is q107's dedicated coverage.

## Intended red, then green

- Conclave Phalanx: `red-conclave-phalanx-canary.log` — `MissingCard("conclave_phalanx")`;
  `green-conclave-phalanx-canary.log` — 1 passed.
- Transcendent Message: `red-transcendent-message-canary.log` — `MissingCard("transcendent_message")`;
  `green-transcendent-message-canary.log` — 1 passed.
- Family green: `green-convoke-family.log` — 7 passed, 0 failed.

## Tests

`tricerules-core/tests/scenario/q118_batch_a.rs` — seven family-01 scenarios: both canaries, the
Covenant damage/life and fizzle paths, Endless Obedience reanimation, non-creature rejection and
the response-exile fizzle.

`tricerules-cards/tests/q118_batch_a.rs` — `q118_convoke_cards_map_each_printed_payload`, the
batch identity test and the fingerprint test.

## Presentation

Line 1 is the Convoke keyword, mapped to `/faces/0/keywords` (or `/keywords/0`); line 2 is the
payload, mapped to `/faces/0/spell_effect/0` (plus `/1` for Covenant of Blood's damage-plus-life
clause) or `/faces/0/triggered_abilities/0` for Conclave Phalanx. The review maps carry the exact
spans. Full presentation audit: `problems: 0` (`presentation-audit.log`).

## Fingerprints

The single queue-v118 refresh added the four rows with no unrelated drift. `update-card-data.ps1
-Mode Check` is rerun after review confirmation.

## Review and gate

Round 1 on bundle `c30574f3bf69524a0152f818aa973f11c3e6b0ca4c009528c8d8d1073ee726c8` found no
card-definition semantic defect. It required one map-claim correction (removing an unasserted
"mana value 7" cover from Transcendent Message's map) and post-review confirmation of the maps.
Round 2 on bundle `b2473b97c40d020229c1b40d46a697b4597aaca8c53fad50ed845081c17e6bf6` approved the
semantic delta and found only stale focused logs from an intermediate test file; those logs were
regenerated on the final content, accepted as evidence-only corrections under the two-round policy.
Accepted nits: Conclave's test comment and CR 208.1 citation corrected to CR 608.2h; the
coloured-pip wording in the family record now points at q107's dedicated coverage; the presentation
audit skips the three effect-only spells because they have no presentation nodes, which the review
maps cover. The consolidated queue-v118 gate `verify-3ea1d11a-8845-44e0-85da-7bfb0fb6b3d7` then passed exit 0 on the unchanged reviewed
tree: **12,938 tests passed, 0 failed** across 21 suites, including CardData, the dependency
boundary, all package format checks, all-target Clippy and the full Rust suite. Evidence:
`build/verification-logs/verify-3ea1d11a-8845-44e0-85da-7bfb0fb6b3d7/` and `build/campaign/queue-v118/evidence/batch-gate.log`.
