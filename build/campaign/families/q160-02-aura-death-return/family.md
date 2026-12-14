# q160-02-aura-death-return (4 cards)

## Selection

Queue-v160 family 2. The stable typed shape is an Aura with `AuraAttach()` and a
`WheneverAttachedObjectDies` triggered ability whose effect is
`ReturnTriggeredCard(from: Graveyard, reference: TriggerObject, controller: AbilityController)`
(returning that card to the battlefield under the Aura controller's control); Minion's Return adds
`Keyword::Flash` and Fool's Demise adds a `WhenSelfDies` ability returning the Aura itself with
`ReturnTriggeredCard(from: Graveyard, reference: AbilitySource, destination: Hand)`. The family is
the exact four-card group with the printed enchanted-creature death return clause. Shipped
analogues: Unholy Indenture (same `WheneverAttachedObjectDies` + `ReturnTriggeredCard` shape,
without entry counters), Rancor / Aspect of Mongoose / Brilliant Halo (Aura self-return), Alexi's
Cloak / Bonds of Quicksilver (Flash Aura), and AuraAttach. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps, `CARDS.md`,
`queue-exclusions.txt` and `blocked.tsv`; see `../../queue-v160/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 50ffa9f0-fb3b-4de4-b463-6d7ee8b5e93a | False Demise | {2}{U} | Enchantment — Aura | Enchant creature / When enchanted creature dies, return that card to the battlefield under your control. |
| 6cbe76c6-2b64-4389-b5f9-0b221cd92312 | Minion's Return | {2}{B} | Enchantment — Aura | Flash / Enchant creature / When enchanted creature dies, return that card to the battlefield under your control. |
| d719b761-a35d-4cec-b3fe-f0fc64278677 | Fool's Demise | {4}{U} | Enchantment — Aura | Enchant creature / When enchanted creature dies, return that card to the battlefield under your control. / When this Aura is put into a graveyard from the battlefield, return it to its owner's hand. |
| da1dd850-9118-42b9-8846-e6bd5042775c | Unhallowed Pact | {2}{B} | Enchantment — Aura | Enchant creature / When enchanted creature dies, return that card to the battlefield under your control. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v160/families/q160-02-aura-death-return/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
**0 / 2 / 1 / 2**.

## Rulings

- Minion's Return (2020-01-24): if it enchants a token creature, that token does not return to the
  battlefield. **Exercised** by the token loop for Minion's Return and Unhallowed Pact.
- Minion's Return (2020-01-24): in a multiplayer game, a player leaving takes their owned cards and
  exiles a creature they controlled but do not own. **N/A as a card-specific fixture**: this is the
  shared engine player-leave ownership rule (CR 800.4a / 800.4i), not a new branch authored by
  this card; no player-leave fixture is added by this reuse-only family.
- Fool's Demise (2006-09-25): if Fool's Demise and the enchanted creature go to the graveyard from
  the battlefield at the same time, both abilities trigger. **Exercised** by the hardest canary:
  Nevinyrral's Disk destroys both simultaneously, the creature returns under the Aura controller's
  control, and Fool's Demise returns itself to its owner's hand.
- Unhallowed Pact (2012-05-01): the card returns under the Aura's controller only if it is still in
  the graveyard when the ability resolves. **Exercised** by responding with Cremate to exile the
  creature card before the trigger resolves.
- Unhallowed Pact (2012-05-01): a token creature cannot return. **Exercised** by the token loop.
- False Demise has no pinned ruling; the shared return under the Aura controller and stale-target
  paths are exercised for all four Auras.

## The stable typed shape

1. `spell_effect` is exactly `[AuraAttach()]` with one target group (`Enchant creature`, default
   creature target; Minion's Return keeps the same target).
2. False Demise, Minion's Return and Unhallowed Pact have one `WheneverAttachedObjectDies` trigger
   whose effect is `ReturnTriggeredCard { from: [Graveyard], reference: TriggerObject,
   controller: AbilityController }` (destination defaults to Battlefield, no counters/tapped).
3. Minion's Return carries `keywords: [Flash]`; Fool's Demise has that same death trigger plus a
   second `WhenSelfDies` trigger with `ReturnTriggeredCard { from: [Graveyard], reference:
   AbilitySource, destination: Hand }`.
4. All four are Enchantment — Aura with the printed costs, colors and Oracle fingerprints in the
   pin.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| False Demise | Unholy Indenture's attached-death return trigger + AuraAttach | no entry counters; `{2}{U}` |
| Minion's Return | False Demise | adds printed `Flash`; `{2}{B}` |
| Fool's Demise | False Demise + Rancor self-return | `{4}{U}`; adds second `WhenSelfDies` self-return to hand |
| Unhallowed Pact | False Demise | `{2}{B}`; same attached-death return |

## Canaries and tests

- Simplest canary: **False Demise** — attaches to a creature, returns it under the Aura
  controller's control after destruction, and stays in the graveyard.
- Hardest canary: **Fool's Demise** — simultaneous destruction by Nevinyrral's Disk triggers both
  abilities, returning the creature under the Aura controller's control and the Aura to its owner's
  hand (pinned 2006-09-25 ruling).
- Remaining cards: **Minion's Return** (Flash cast on the opponent's turn, opponent-owned return,
  token non-return) and **Unhallowed Pact** (opponent-owned return, token non-return, stale
  graveyard via Cremate); shared loops also exercise all four Auras' target rejection and
  fizzle-on-target-leaves paths.
- `scenario q160_batch_a::q160_canary_simplest_false_demise_returns_the_enchanted_creature`
- `scenario q160_batch_a::q160_canary_hardest_fools_demise_both_triggers_fire_on_simultaneous_destruction`
- `scenario q160_batch_a::q160_aura_return_cards_return_an_opponent_owned_creature_under_the_aura_controllers_control`
- `scenario q160_batch_a::q160_aura_return_cards_reject_noncreature_targets_and_fizzle_on_stale_targets`
- `scenario q160_batch_a::q160_minions_return_flashes_in_on_the_opponents_turn`
- `scenario q160_batch_a::q160_aura_return_tokens_and_fools_demise_self_return_and_stale_graveyard`
- `mechanic_registry::q160_batch_a::q160_aura_return_cards_match_attached_death_and_self_return`
- `mechanic_registry::q160_batch_a::q160_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary increments: simplest canaries red 0/3 (`q160-red-simplest-canaries.log`) then green 3/3
  (`q160-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q160-red-hardest-canaries.log`) then green 3/3 (`q160-green-hardest-canaries.log`).
- Final-byte intentional red with all 12 card definitions absent across the batch:
  `../../queue-v160/evidence/q160-red-scenario.log` (**1/14**: the rejection-only test passes
  without definitions; all 13 positive tests fail with MissingCard) and `q160-red-registry.log`
  (**1/4**: the three definition-reading tests fail while the fingerprint table test passes).
- Focused green on the restored definitions: scenario **14/14**
  (`q160-green-scenario.log`) and registry **4/4** (`q160-green-registry.log`).
- Metadata Refresh `card-data-23d0eb83-705c-410a-8c8c-f98487737ad0` added the four family
  fingerprint rows and checklist flips (part of the shared twelve-card batch refresh, 6,758 ->
  6,770); no unrelated diff. `update-card-data.ps1 -Mode Check` PASS in
  `card-data-f3b03204-e923-45b3-a28a-1dbebc1970fa`.
- Presentation audit `presentation-audit --check` PASS; formatting PASS for `tricerules-core`
  (4 targets) and `tricerules-cards` (9 targets); Clippy with `-D warnings` PASS; `git diff --check`
  PASS.

## Presentation, privacy, targets and choices

Each Aura's Enchant line maps to `/faces/0/spell_effect/0`; keyword lines map to
`/faces/0/keywords`; each trigger maps to its `triggered_abilities/<n>` path and effect. The
returning creature is a public battlefield object with a new zone-change generation; the Aura's
self-return moves a public graveyard card to its owner's hand. No hidden cards are revealed, no
tokens are created and no choices are authored beyond choosing the Aura's enchant target. No
interactive, networking, privacy or physical-identity surface changed; manual/GUI acceptance is
**N/A**.

## MTG applicability

CR 303.4a (Aura attach), 400.7 (returned card is a new object), 603.6c/603.10a (dies triggers),
608.2b (stale target/graveyard card), 702.8a (Flash) and 704.5m (unattached Aura cleanup). All four
are Commander-legal normal single-face cards. No engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q160-02-aura-death-return`, SHA-256
`6c08274f5f9cf57ad8eceb61a7ecb1499da6e12a62b09073eb69b361f8a9be0a`): **APPROVED for reviewed
semantics**, no blocking correctness defects and no missing required evidence. Accepted
non-blocking nits (no semantic or test-expectation changes; no delta review required): the registry
test matches `ReturnTriggeredCard` with `..` rather than explicitly asserting empty
`entry_counters`/`set_types: None` or the default `ReturnController::Owner` on the self-return;
the scenario tests do not separately assert the returned creature's advanced zone-change
generation or extend the token loop to all four Auras (the shared primitive and ruled cards are
exercised); the False Demise RON header comment's Rancor attribution was corrected clerically to
the AuraAttach base shape; the early hardest-canary red log predates the final test-file line
cleanup (the final-byte `q160-red-scenario.log` and `q160-red-registry.log` plus green logs are
authoritative and match the frozen tests). Optional assertion additions were deferred. Product
semantics, tests and expected values did not change after round 1; the batch gate runs on the
final product bytes.

Batch gate `verify-7905dea5-50f1-46ed-9554-cd3e52567b2d` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined batch gate covering
`q160-01-magecraft-cast-copy`..`q160-03-additional-exile-creature` (12 cards): CardData, dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **13,774 passed /
0 failed / 1 ignored across 21 suites** (the 13,756 baseline plus the 18 new q160 tests). No proto,
relay or client change. Product commit `12c1ca13deda7d622c8ff069a321077ffc74eba2`; remote
`origin/card-campaign` matched that SHA. Manual/GUI acceptance is **N/A**: no interactive,
networking, privacy or physical-identity surface changed.
