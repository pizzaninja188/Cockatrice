# q160-01-magecraft-cast-copy (4 cards)

## Selection

Queue-v160 family 1. The stable typed shape is one `WheneverPlayerCastsOrCopiesSpell(player:
Controller, card_type: InstantOrSorcery)` triggered ability whose effect pumps the source by its
printed values or drains each opponent 1 life while gaining the controller 1 life; Lorehold
Pledgemage additionally prints First strike. The family combines the three-card one-missing-clause
group `magecraft - whenever you cast or copy an instant or sorcery spell, this creature gets
+#/+# until end of turn.` with the already-ready Witherbloom Apprentice print. Shipped analogues:
Professor Onyx (identical cast-or-copy trigger and `LoseLife(EachOpponent)` + `GainLife` pair);
Steppe Lynx and Beast-Kin Ranger (source-pump triggered shape); First strike and hybrid
`{R/W}` mana shipped on reviewed cards. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps, `CARDS.md`,
`queue-exclusions.txt` and `blocked.tsv`; see `../../queue-v160/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 696f554d-0485-48a5-9273-3f6fb7d16a5d | Witherbloom Apprentice | {B}{G} | Creature — Human Druid 2/2 | Magecraft — Whenever you cast or copy an instant or sorcery spell, each opponent loses 1 life and you gain 1 life. |
| 2c18d692-612c-4d43-b5dd-bd2bff37bbcb | Lorehold Pledgemage | {1}{R/W}{R/W} | Creature — Kor Shaman 2/2 | First strike / Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature gets +1/+0 until end of turn. |
| 74788d52-dad7-4c10-8567-a2c86ed90a67 | Eager First-Year | {1}{W} | Creature — Human Wizard 2/2 | Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature gets +1/+0 until end of turn. |
| 901eb916-f318-4a30-a43e-8e7f9eef358b | Clever Lumimancer | {W} | Creature — Human Wizard 0/1 | Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature gets +2/+2 until end of turn. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v160/families/q160-01-magecraft-cast-copy/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
**5 / 5 / 5 / 5**.

## Rulings

All four cards carry the same five pinned 2021-04-16 magecraft rulings:

- Creating a copy of an instant or sorcery spell triggers magecraft, and casting a copy of an
  instant or sorcery card outside the stack also triggers it when that copy is cast. **Exercised**
  for the shared trigger by Witherbloom Apprentice's Twincast scenario: casting Twincast and its
  copied Divination each trigger magecraft while the copy itself is not cast, and the controller's
  life total changes exactly once per trigger; non-stack copies are covered by the existing engine
  unit test `magecraft_nonstack_cards_are_not_copy_events_but_virtual_cast_facts_match`.
- If an effect creates multiple copies of an instant or sorcery spell, magecraft triggers once for
  each copy. **N/A as a separate fixture**: the shared
  `WheneverPlayerCastsOrCopiesSpell` contract publishes each copy event distinctly and is reused
  unchanged from Professor Onyx; no card-specific branch exists, and the shared scenario exercises
  one copied spell plus the non-cast copy identity.
- Each magecraft ability has a different effect but the same trigger condition. **Exercised** by
  the distinct actual-card effects in the shared loop and canaries (drain 1/1, +1/+0, +2/+2).
- Cast/copy trigger timing and player scope. **Exercised** for all four cards by the shared cast
  scenario (controller's instant/sorcery casts trigger; creature spells do not) plus the
  Witherbloom three-player cast/copy canary (opponent's instant spell does not trigger; copies
  trigger).

## The stable typed shape

1. One `WheneverPlayerCastsOrCopiesSpell { player: Controller, card_type: InstantOrSorcery }`
   triggered ability with `may: false`.
2. Witherbloom Apprentice's effect is exactly `LoseLife { amount: Fixed(1), who: EachOpponent }`
   followed by `GainLife { amount: Fixed(1), who: Controller }`.
3. Lorehold Pledgemage, Eager First-Year and Clever Lumimancer each have one
   `PumpTarget { power, toughness, subject: Source }` with printed values `+1/+0`, `+1/+0` and
   `+2/+2` respectively; Lorehold Pledgemage additionally has `Keyword::FirstStrike`.
4. Printed mana costs, colors, color identities, types, power/toughness and fingerprints match the
   pinned bulk (Lorehold's `{1}{R/W}{R/W}` has colors red/white and mana value 3).

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Witherbloom Apprentice | Professor Onyx's cast-or-copy trigger and LoseLife/GainLife pair | fixed 1 life instead of 2; 2/2 creature with `{B}{G}`; no planeswalker abilities |
| Lorehold Pledgemage | Professor Onyx trigger + Steppe Lynx source pump | hybrid `{1}{R/W}{R/W}` cost; printed First strike; +1/+0 pump |
| Eager First-Year | Lorehold Pledgemage | `{1}{W}`; no first strike; +1/+0 pump |
| Clever Lumimancer | Eager First-Year | `{W}`; 0/1 base; +2/+2 pump |

## Canaries and tests

- Simplest canary: **Eager First-Year** — casting Divination gives +1/+0 until cleanup; a
  creature spell does not trigger; the pump expires.
- Hardest canary: **Witherbloom Apprentice** — three-player game proves each opponent loses 1 and
  the controller gains only 1 (fixed, not per opponent); creature spell and opponent's instant do
  not trigger; Twincast and its copied Divination each trigger without casting the copy.
- Remaining cards: **Lorehold Pledgemage** (First strike, hybrid cost cast accepted with red/white
  and rejected with three colorless, exact pump) and **Clever Lumimancer** (0/1 base, +2/+2 pump).
- `scenario q160_batch_a::q160_canary_simplest_eager_first_year_pumps_on_instant_or_sorcery`
- `scenario q160_batch_a::q160_canary_hardest_witherbloom_apprentice_drains_each_opponent_once_on_cast_and_copy`
- `scenario q160_batch_a::q160_magecraft_cards_apply_printed_values_and_expire`
- `scenario q160_batch_a::q160_lorehold_pledgemage_casts_with_its_hybrid_cost`
- `mechanic_registry::q160_batch_a::q160_magecraft_cards_match_trigger_and_effects`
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

Each Magecraft line maps to `/faces/0/triggered_abilities/0`; Lorehold Pledgemage's first line maps
to `/faces/0/keywords`. There are no targets, tokens, library searches, hidden-information moves
or choice prompts; the only hidden surface is the ordinary draw from Divination used by the test
fixture, unchanged from existing cards. No interactive, networking, privacy or physical-identity
surface changed; manual/GUI acceptance is **N/A**.

## MTG applicability

CR 119.3/119.9 (life loss and gain), 603.2c and 707.10 (cast/copy trigger occurrences), 611.2a /
613.4c / 514.2 (until-end-of-turn power/toughness bonus) and 702.7a-b (First strike). All four are
Commander-legal normal single-face cards. No engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q160-01-magecraft-cast-copy`, SHA-256
`51d31909ed0036b9b88b79df05946a1d646255ac17f5b32cb98867ccd7bbe660`): **APPROVED for reviewed
semantics**, no blocking correctness defects and no missing required evidence. Accepted
non-blocking nits (no semantic or test-expectation changes; no delta review required): the
family-record ruling wording about the shared cast loop vs the Witherbloom canary was corrected
clerically to match the actual tests and cite the existing engine unit test
`magecraft_nonstack_cards_are_not_copy_events_but_virtual_cast_facts_match`; the Eager First-Year
RON header comment was corrected from "one ruling" to the five shared pinned 2021-04-16 rulings;
the CR 800.4a shorthand was dropped from the MTG applicability list; the early canary red logs
predate the final test-file cleanup (the final-byte `q160-red-scenario.log` and
`q160-red-registry.log` plus green logs are authoritative and match the frozen tests). Optional
assertion additions were deferred. Product semantics, tests and expected values did not change
after round 1; the batch gate runs on the final product bytes.

Batch gate `verify-7905dea5-50f1-46ed-9554-cd3e52567b2d` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined batch gate covering
`q160-01-magecraft-cast-copy`..`q160-03-additional-exile-creature` (12 cards): CardData, dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **13,774 passed /
0 failed / 1 ignored across 21 suites** (the 13,756 baseline plus the 18 new q160 tests). No proto,
relay or client change. Product commit `12c1ca13deda7d622c8ff069a321077ffc74eba2`; remote
`origin/card-campaign` matched that SHA. Manual/GUI acceptance is **N/A**: no interactive,
networking, privacy or physical-identity surface changed.
