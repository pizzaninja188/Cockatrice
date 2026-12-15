# q162-02-dies-return-grant (5 cards)

## Selection

Queue-v162 family 2, five cards. The stable typed shape is one spell that targets a creature and
grants it a `WhenSelfDies` triggered ability whose effect is
`ReturnTriggeredCard { reference: AbilitySource, from: [Graveyard], destination: Battlefield,
tapped: true, controller: Owner }`, optionally with one +1/+1 entry counter, plus each card's
printed bonus (`PumpTarget(+2/+0)`, `GrantKeywords(Deathtouch)`, or `GainLife(2)`). Shipped
analogues: Abnormal Endurance (the identical +2/+0 and dies-return grant shape); Perigee Beckoner
and Vincent's Limit Break (granted `WhenSelfDies` return); Unholy Indenture (one +1/+1 entry
counter on a returned card); Jump (`GrantKeywords(Deathtouch)`); Dromar's Charm / Agonizing
Syphon (`GainLife`). No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v162/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 65756e6d-9825-4ed6-91c4-79f1e3bd4ae5 | Supernatural Stamina | {B} | Instant | Until end of turn, target creature gets +2/+0 and gains "When this creature dies, return it to the battlefield tapped under its owner's control." |
| 8b061702-1bc3-45aa-a758-446b25034801 | Undying Malice | {B} | Instant | Until end of turn, target creature gains "When this creature dies, return it to the battlefield tapped under its owner's control with a +1/+1 counter on it." |
| f718e507-296b-4f22-842b-5fb91322069b | Feign Death | {B} | Instant | Until end of turn, target creature gains "When this creature dies, return it to the battlefield tapped under its owner's control with a +1/+1 counter on it." |
| 6799217a-030c-4c1b-9de3-99725c6ef4cf | Infuse with Vitality | {B}{G} | Instant | Until end of turn, target creature gains deathtouch and "When this creature dies, return it to the battlefield tapped under its owner's control." / You gain 2 life. |
| e9975888-c75f-471e-a70d-17449e92226d | Pain 101 | {1}{B} | Instant | Until end of turn, target creature gains deathtouch and "When this creature dies, return it to the battlefield tapped under its owner's control." |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v162/families/q162-02-dies-return-grant/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Supernatural Stamina 1; Undying Malice 0; Feign Death 0; Infuse with Vitality 0; Pain 101 1.

## Rulings and rules

Governing CR concepts: CR 115.1a/601.2c (target creature), CR 611.2a/514.2 (until-end-of-turn
grants), CR 702.2a-c (Deathtouch), CR 603.6c/603.10a (dies trigger from the battlefield), CR 400.7
(the returned card is a new object), CR 608.2b (stale target), CR 119.3 (GainLife), CR 122.1
(+1/+1 counter) and CR 111.7 (a token that dies stops existing).

- **Supernatural Stamina ruling (2020-11-10)**: the effect works only once; the returned creature
  is a new object and does not come back again if it dies again. **EXERCISED** by the shared
  dies-return scenarios: after the creature returns, a second lethal event sends it to the
  graveyard with no new trigger.
- **Pain 101 ruling (2026-01-27)**: if the target creature is a token, the granted ability still
  triggers when it dies, but the token is not returned. **EXERCISED** by
  `q162_pain_101_token_target_triggers_but_does_not_return`: the targeted Soldier token triggers
  the ability, ceases to exist, and never re-enters, while the untargeted Soldier remains on the battlefield without deathtouch.
- The two cards with no pinned rulings (Undying Malice, Feign Death) and Infuse with Vitality
  follow the same CR rules and are exercised by the same shared scenarios for every printed
  bonus, entry counter, owner-control return, stale target and cleanup expiry.
- **Target scope and target isolation**: the printed "target creature" has no controller
  restriction; all five cards are exercised against both the caster's creature and an opponent's
  creature, and the opponent's creature returns under that opponent's control, not the caster's.
  Each card is also exercised with an untargeted bystander creature: its power/toughness and
  deathtouch state remain unchanged and lethal damage to it produces no return trigger. For
  Pain 101 the untargeted Soldier sibling also remains without deathtouch.
- **Stale target**: each card rejects a noncreature permanent target atomically and fizzles on a
  stale creature target without granting the return ability or gaining life.
- **Cleanup expiry**: each card's grant expires at cleanup and a creature that dies on the next
  turn is not returned.
- **Infuse with Vitality life gain**: the +2 life happens once when the spell resolves and never
  again when the granted trigger resolves or the creature returns; a fizzled spell gains no life.
- **Returned-object identity**: the returned creature is tapped, under its owner's control, has a
  new zone-change generation, and carries no memory of the old until-end-of-turn pump or
  deathtouch grant; Undying Malice and Feign Death carry exactly one +1/+1 counter.

## The stable typed shape

Every card has explicit `targeting: Some((groups: [(min: 1, max: 1, effect_indices: ...)]))` over
`Chosen((kind: Creature))` effects:

- `supernatural_stamina`: `PumpTarget(power: 2, toughness: 0, subject: Chosen(Creature))` then
  `GrantTriggeredAbility(subject: Chosen(Creature), WhenSelfDies -> ReturnTriggeredCard(
  from: [Graveyard], reference: AbilitySource, tapped: true))`; target group covers effects 0-1.
- `undying_malice` / `feign_death`: one `GrantTriggeredAbility` whose `ReturnTriggeredCard` adds
  `entry_counters: [(counter: PlusOnePlusOne, count: 1)]`; target group covers effect 0.
- `infuse_with_vitality`: `GrantKeywords(Deathtouch)`, `GrantTriggeredAbility(...)`,
  `GainLife(amount: 2)`; target group covers effects 0-1.
- `pain_101`: `GrantKeywords(Deathtouch)`, `GrantTriggeredAbility(...)`; target group covers
  effects 0-1.

All granted abilities use `presentation: OracleFragment { line: 1, part: Quote(1) }` and default
until-end-of-turn duration.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Supernatural Stamina | Abnormal Endurance's +2/+0 and grant; Abnormal Endurance's ReturnTriggeredCard | `{B}` (Abnormal Endurance is `{1}{B}`) and the same printed +2/+0, tapped return without counters |
| Undying Malice | Abnormal Endurance's grant; Unholy Indenture's one +1/+1 entry counter | `{B}`; no pump; returns tapped with one +1/+1 counter |
| Feign Death | Undying Malice | exact reprint shape at `{B}` with the same text and fingerprint |
| Infuse with Vitality | Abnormal Endurance's grant; Jump's `GrantKeywords(Deathtouch)`; printed GainLife 2 | `{B}{G}`; gains deathtouch and 2 life on resolution; no pump |
| Pain 101 | Abnormal Endurance's grant; Jump's `GrantKeywords(Deathtouch)` | `{1}{B}`; deathtouch only, no life gain |

## Canaries and tests

- Simplest canary: **Supernatural Stamina** — grant +2/+0 and the dies-return ability; lethal
  damage returns the exact Grizzly Bears tapped under its owner's control as a new 2/2.
- Hardest canary: **Infuse with Vitality** — deathtouch + dies-return grant and GainLife 2, then
  lethal damage returns tapped while the life total stays 22 and the new object has no deathtouch.
- Remaining cards: Undying Malice, Feign Death (entry counter), Pain 101 (deathtouch and token
  ruling).
- `scenario q162_batch_a::q162_canary_simplest_supernatural_stamina_pumps_and_returns_tapped`
- `scenario q162_batch_a::q162_canary_hardest_infuse_with_vitality_grants_deathtouch_life_and_return`
- `scenario q162_batch_a::q162_dies_return_cards_apply_printed_bonuses_and_gain_life_once`
- `scenario q162_batch_a::q162_dies_return_cards_return_dead_creature_tapped_with_printed_counters_once`
- `scenario q162_batch_a::q162_dies_return_cards_return_opponents_creature_under_its_owners_control`
- `scenario q162_batch_a::q162_dies_return_cards_reject_noncreature_and_fizzle_on_stale_target`
- `scenario q162_batch_a::q162_dies_return_cards_affect_only_the_targeted_creature`
- `scenario q162_batch_a::q162_dies_return_cards_expire_at_cleanup`
- `scenario q162_batch_a::q162_pain_101_token_target_triggers_but_does_not_return`
- `mechanic_registry::q162_batch_a::q162_dies_return_cards_match_printed_shape`
- `mechanic_registry::q162_batch_a::q162_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary increments: simplest canaries red 0/3 (`q162-red-simplest-canaries.log`) then green 3/3
  (`q162-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q162-red-hardest-canaries.log`) then green 3/3 (`q162-green-hardest-canaries.log`).
- Focused final-byte green: scenario **29/29** across all three q162 families
  (`q162-green-scenario.log`), registry **4/4** (`q162-green-registry.log`).
- Metadata Refresh once: `build/campaign/queue-v162/evidence/metadata-refresh.log` and
  `build/verification-logs/card-data-bdc55e1f-2644-47e1-98eb-2a17828bae37/` added sixteen
  fingerprint rows and sixteen checklist flips (6,779 -> 6,795), plus five new quoted-fragment
  rows for these granted abilities; no unrelated fingerprint drift.
- Preparation checks: presentation audit (`presentation-audit.log`, problems 0); direct-RON
  evidence preparation (`evidence-preparation.log`, 4,412 maps and executable test references
  PASS); formatting PASS for both packages; Clippy with `-D warnings` PASS; `git diff --check`
  PASS.
- The combined batch full gate is pending independent review of the three q162 families.

## Presentation, privacy, targets and choices

Line 1 maps to `/faces/0/spell_effect/0` and `/faces/0/spell_effect/1` (plus
`/faces/0/spell_effect/2` for Infuse's line 2) and `/faces/0/targeting`; each granted trigger is a
quoted `OracleFragment { line: 1, part: Quote(1) }`. No hidden-information movement, library
search, tokens, or manual choice prompts. No interactive, networking, privacy or physical-identity
surface changed. Manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 115.1a/601.2c, 611.2a/514.2, 702.2a-c, 603.6c/603.10a,
400.7, 608.2b, 119.3, 122.1 and 111.7. No engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q162-02-dies-return-grant`, SHA-256
`d0ee9731d4342263fb7f9163fbff2619973c9a84381c1bf0ec03dc1993e2e005`): changes required only for
missing target-isolation evidence. Added focused scenario
`q162_dies_return_cards_affect_only_the_targeted_creature` and the untargeted sibling token
deathtouch assertion for Pain 101; product semantics, RON definitions, maps and existing
expectations were unchanged. The re-frozen delta bundle
`delta-review-bundle-q162-02-dies-return-grant`, SHA-256
`d2fabfcb468c8bdda65092e7ebfc817818c8e07f967471da126df21bc5f874e1`, was **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nits (no
further product semantic or test-expectation changes; no further review required).

Batch gate `verify-7625f9c5-1f72-4938-b9ce-6b73278800d9` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q162-01-token-doubling`..`q162-03-library-reorder` (16 cards): CardData, dependency boundary,
every package format check, all-target Clippy and the full Rust suite. **13,829 passed / 0 failed /
1 ignored across 21 suites** (the 13,796 baseline plus the 33 new q162 tests). No proto, relay or
client change. Product commit `ef3f2f753f23ea743aedc4a365ea18cbfa8df902`; remote
`origin/card-campaign` matched that SHA. Manual/GUI acceptance is **N/A**: no interactive,
networking, privacy or physical-identity surface changed.
