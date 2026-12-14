# q160-03-additional-exile-creature (4 cards)

## Selection

Queue-v160 family 3. The stable typed shape is the mandatory face-level additional cost
`additional_costs: [ExileGraveyardCards(constraint: ExactCount(1), filter: card_type Creature)]`
("As an additional cost to cast this spell, exile a creature card from your graveyard."), with the
printed creature body/keyword/entry replacement or shrink effect on top: Makeshift Mauler 4/5,
Stitched Drake flying 3/4, Headless Skaab 3/6 entering tapped, and Weigh Down a sorcery targeting
one creature with -3/-3 until end of turn. The family is the exact four-card one-missing-clause
group `as an additional cost to cast this spell, exile a creature card from your graveyard.` from
the queue-v160 scan. Shipped analogues: Artillerize / Altars' Reap / Electric Revelation (mandatory
`additional_costs` face field), Say Its Name / Forensic Researcher (typed `ExileGraveyardCards`
cost contract), Crooked Custodian / Clay Revenant (`EntersTapped(affected: Self_)`), Afflict /
Befuddle / Bewilder (`PumpTarget` shrink with a creature target group), and the shipped Flying
keyword. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps, `CARDS.md`,
`queue-exclusions.txt` and `blocked.tsv`; see `../../queue-v160/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 03025ec0-75fe-439d-b0c1-9bdb0f0ff336 | Makeshift Mauler | {3}{U} | Creature — Zombie Horror 4/5 | As an additional cost to cast this spell, exile a creature card from your graveyard. |
| 10fd868f-45b3-4e2f-89d9-5c0b8a92f9fe | Stitched Drake | {1}{U}{U} | Creature — Zombie Drake 3/4 | As an additional cost to cast this spell, exile a creature card from your graveyard. / Flying |
| 203365d4-4793-47af-840e-418bd5569d50 | Headless Skaab | {2}{U} | Creature — Zombie Warrior 3/6 | As an additional cost to cast this spell, exile a creature card from your graveyard. / This creature enters tapped. |
| 51f1ceb9-2305-4a4e-b422-7dd7f8deef98 | Weigh Down | {B} | Sorcery | As an additional cost to cast this spell, exile a creature card from your graveyard. / Target creature gets -3/-3 until end of turn. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v160/families/q160-03-additional-exile-creature/`, copied from the pinned
bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
**2 / 2 / 2 / 1**.

## Rulings

- Makeshift Mauler, Stitched Drake and Headless Skaab (two 2013-04-15 rulings each): the caster
  must exile exactly one creature card from their graveyard to cast the spell; they cannot cast it
  without exiling one and cannot exile additional creature cards. **Exercised** by the shared
  resolve loop and the rejection loop (missing payment, noncreature card, stale generation,
  two-card selection, and a noncreature target for Weigh Down all fail atomically without changing
  state).
- Makeshift Mauler, Stitched Drake and Headless Skaab (2013-04-15): players can respond only once
  the spell has been cast and all its costs have been paid. **Exercised** by asserting the chosen
  creature card is already in exile while the spell is on the stack and before resolution.
- Weigh Down (2021-02-05): the caster must exile exactly one creature card from their graveyard to
  cast this spell; cannot cast without or with additional creature cards. **Exercised** by the
  hardest canary (cost paid before resolution; target shrinks; stale target fizzles without
  refunding) and the shared rejection loop (missing/wrong/stale/extra payments plus land target).

## The stable typed shape

1. `additional_costs` is exactly `[ExileGraveyardCards { constraint: ExactCount(1), filter:
   ZoneCardFilter { card_type: Some(CardTypeFilter::Creature), .. }, exclude_source: false }]`.
2. Makeshift Mauler has no other mechanics and is a 4/5 Zombie Horror.
3. Stitched Drake carries `keywords: [Flying]`; Headless Skaab carries one
   `StaticAbilityDef::EntersTapped { affected: Self_, condition: None, unless_cost: None }`.
4. Weigh Down has `spell_effect: [PumpTarget { power: -3, toughness: -3, subject: Chosen(Creature) }]`
   with one mandatory `min: 1, max: 1` target group.
5. Exact printed mana costs, colors, types, bodies and fingerprints match the pin.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Makeshift Mauler | Big Score / Artillerize mandatory additional_costs + Say Its Name exact-count ExileGraveyardCards | creature face 4/5; exiled card filter is Creature; no spell effect |
| Stitched Drake | Makeshift Mauler + shipped Flying keyword | `{1}{U}{U}` flying 3/4 Zombie Drake |
| Headless Skaab | Makeshift Mauler + Clay Revenant EntersTapped | `{2}{U}` 3/6 that enters tapped |
| Weigh Down | Makeshift Mauler additional cost + Afflict PumpTarget and targeting | `{B}` sorcery; -3/-3 until cleanup on target creature |

## Canaries and tests

- Simplest canary: **Makeshift Mauler** — exiles exactly one chosen creature card as a cast cost,
  leaves other graveyard cards, and resolves as a 4/5 under the caster's control.
- Hardest canary: **Weigh Down** — pays the exile cost before resolution, gives -3/-3 until
  cleanup, restores a surviving target at end of turn, and fizzles without refund when the target
  is destroyed by Murder in response.
- Remaining cards: **Stitched Drake** (flying 3/4) and **Headless Skaab** (3/6 enters tapped);
  shared loops exercise all four cards' payment acceptance, rejection of missing/noncreature/
  stale/extra payments, and printed characteristics.
- `scenario q160_batch_a::q160_canary_simplest_makeshift_mauler_exiles_one_creature_card_as_cost`
- `scenario q160_batch_a::q160_canary_hardest_weigh_down_pays_the_exile_cost_and_shrinks_then_fizzles_on_a_stale_target`
- `scenario q160_batch_a::q160_additional_exile_creature_cards_resolve_with_printed_characteristics`
- `scenario q160_batch_a::q160_additional_exile_creature_cards_reject_missing_wrong_stale_or_extra_payments`
- `mechanic_registry::q160_batch_a::q160_additional_exile_cards_match_cost_and_keywords`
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
  6,770); no unrelated drift. `update-card-data.ps1 -Mode Check` PASS in
  `card-data-f3b03204-e923-45b3-a28a-1dbebc1970fa`.
- Presentation audit `presentation-audit --check` PASS; formatting PASS for `tricerules-core`
  (4 targets) and `tricerules-cards` (9 targets); Clippy with `-D warnings` PASS; `git diff --check`
  PASS.

## Presentation, privacy, targets and choices

The additional-cost line maps to `/faces/0/additional_costs/0`; keywords map to
`/faces/0/keywords`; Headless Skaab's entry replacement maps to `/faces/0/static_abilities/0`;
Weigh Down's shrink and target map to `/faces/0/spell_effect/0` and `/faces/0/targeting`. The
graveyard payment is a private selection by the caster before the spell becomes a stack object
(CR 601.2h); the chosen card moves to public exile, which is announced by the standard zone-change
log, and no other private information is revealed. Choices are the cost selection and (for Weigh
Down) a single creature target; illegal target and stale payment/target paths are exercised. No
interactive, networking, privacy or physical-identity surface changed; manual/GUI acceptance is
**N/A**.

## MTG applicability

CR 118.8 and 601.2f-h (additional costs paid while casting, before responses), 115.1a/601.2c
(target creature for Weigh Down), 608.2b (stale target), 613.4c (until-end-of-turn -3/-3),
614.1d/614.12 (enters tapped replacement), 701.13 (exile) and 702.9a-b (Flying). All four are
Commander-legal normal single-face cards. No engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q160-03-additional-exile-creature`, SHA-256
`d8b1673cd06c6ab203aa91bda0a9e795bd152cf0b1c6cb8ef0f5cafd8f8ed549`): **APPROVED for reviewed
semantics**, no blocking correctness defects and no missing required evidence. Accepted
non-blocking nits (no semantic or test-expectation changes; no delta review required): the Headless
Skaab registry assertion matches `EntersTapped { .. }` rather than the exact
`Self_`/`None`/`None` shape; the scenario tests assert the cost is exiled during the cast
transaction and before resolution rather than adding a separate on-stack length check; an
opponent-graveyard candidate-scope check and Weigh Down's `effect_indices == [0]` assertion were
not added (the typed consumer enforces caster-graveyard ownership and the targeting group is
verified); the early hardest-canary red log predates the final test-file line cleanup (the
final-byte `q160-red-scenario.log` and `q160-red-registry.log` plus green logs are authoritative
and match the frozen tests). Optional assertion additions were deferred. Product semantics, tests
and expected values did not change after round 1; the batch gate runs on the final product bytes.

Batch gate `verify-7905dea5-50f1-46ed-9554-cd3e52567b2d` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined batch gate covering
`q160-01-magecraft-cast-copy`..`q160-03-additional-exile-creature` (12 cards): CardData, dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **13,774 passed /
0 failed / 1 ignored across 21 suites** (the 13,756 baseline plus the 18 new q160 tests). No proto,
relay or client change. Product commit `12c1ca13deda7d622c8ff069a321077ffc74eba2`; remote
`origin/card-campaign` matched that SHA. Manual/GUI acceptance is **N/A**: no interactive,
networking, privacy or physical-identity surface changed.
