# q161-01-dies-another-counter (3 cards)

## Selection

Queue-v161 family 1. The stable typed shape is one printed keyword plus one `WheneverCreatureDies`
triggered ability watching any player's creature other than the source (`controller: AnyPlayer`,
`filter: (permanent_type: Creature, exclude_source: true)`), with printed `may: true` and one
`PutCounters(counter: PlusOnePlusOne, count: 1, subject: Source)`. The family is the exact
three-card near-miss group `whenever another creature dies, you may put a +#/+# counter on this
creature.` from the pinned scan; each card additionally prints one shipped keyword (`Shroud`,
`Flying`, `FirstStrike`). Shipped analogues: Rot Shambler / Unruly Mob (the same
`WheneverCreatureDies` + `PutCounters` source shape, with `exclude_source: true`; their
`controller: Controller` is intentionally widened to `AnyPlayer` here because these cards print
"another creature dies", not "another creature you control dies") and Garruk's Packleader / Oculus
(`may: true`). No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v161/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 7020dc51-8271-40a3-9c4c-ebd40c0b08b2 | Algae Gharial | {3}{G} | Creature — Crocodile 1/1 | Shroud / Whenever another creature dies, you may put a +1/+1 counter on this creature. |
| 7d51b860-f7a4-4b13-a83c-134931ae7baf | Scavenger Drake | {3}{B} | Creature — Drake 1/1 | Flying / Whenever another creature dies, you may put a +1/+1 counter on this creature. |
| c848a9d8-40d5-498d-9da9-e71a9ddeb5ab | Rockslide Elemental | {2}{R} | Creature — Elemental 1/1 | First strike / Whenever another creature dies, you may put a +1/+1 counter on this creature. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v161/families/q161-01-dies-another-counter/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
**0 / 0 / 0**; there are no card-specific pinned rulings.

## Rulings and rules

The pinned ruling lists are empty for all three cards. The governing CR concepts are CR 700.4
(dies), CR 603.6c/603.10a (a battlefield-departure event and last-known information), CR 603.5
(the printed "you may" optional choice), CR 122.1 (+1/+1 counter), and the printed keyword rules:
CR 702.18 (shroud), CR 702.9 (flying), CR 702.7a-b (first strike).

- "Another creature" excludes only the source's own death; any player's other creature death
  triggers, matching the printed text and the `AnyPlayer` + `exclude_source` shape. **Exercised**
  by the Algae Gharial canary (opponent's creature) and the shared trigger test (both own and
  opponent creatures, decline and accept, and two separate deaths).
- The bonus is optional and exactly one +1/+1 counter per accepted trigger. **Exercised** for all
  three cards in the shared trigger test and registry shape test.
- A source that dies simultaneously with another creature is still destroyed and cannot receive a
  counter; the unavailable optional effect auto-declines and the stack empties. **Exercised** for
  all three cards in the shared own-death/simultaneous-death test.
- Shroud rejects targeting by Murder without spending resources. **Exercised** by the Algae
  Gharial canary; the other printed keywords are asserted through the engine's effective keyword
  characteristics and registry shape checks.

## The stable typed shape

1. `keywords`: `[Shroud]`, `[Flying]`, or `[FirstStrike]` on the corresponding card.
2. One `triggered_abilities/0` with `presentation: OracleLines([2])`,
   `trigger: WheneverCreatureDies(controller: AnyPlayer, filter: (permanent_type: Creature,
   exclude_source: true))`, `may: true`, and `effect: [PutCounters(counter: PlusOnePlusOne,
   count: 1, subject: Source)]`.
3. Printed mana costs, colors, color identities, types, 1/1 bodies and fingerprints match the
   pinned bulk.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Algae Gharial | Rot Shambler's dies watcher and `PutCounters` payload; Garruk's Packleader's `may: true` | `{3}{G}` Crocodile 1/1, Shroud, any-player `controller: AnyPlayer` and optional `may: true` |
| Scavenger Drake | Algae Gharial | `{3}{B}` Drake 1/1, Flying instead of Shroud |
| Rockslide Elemental | Algae Gharial | `{2}{R}` Elemental 1/1, First strike instead of Shroud |

## Canaries and tests

- Simplest canary: **Scavenger Drake** — cast as a 1/1 flying; an opponent's creature dies and
  accepting the optional trigger adds one +1/+1 counter (2/2).
- Hardest canary: **Algae Gharial** — cast as a 1/1 with shroud; Murder targeting it is rejected
  atomically; an opponent's creature dying triggers the optional +1/+1 counter.
- Remaining card: **Rockslide Elemental** — First strike keyword, any-player death trigger, own
  death exclusion and simultaneous destruction coverage in the shared tests.
- `scenario q161_batch_a::q161_canary_simplest_scavenger_drake_adds_counter_for_another_creature`
- `scenario q161_batch_a::q161_canary_hardest_algae_gharial_shroud_and_any_creature_death`
- `scenario q161_batch_a::q161_dies_another_counter_cards_cast_and_match_printed_keywords`
- `scenario q161_batch_a::q161_dies_another_counter_cards_trigger_for_any_other_creature_and_may_decline`
- `scenario q161_batch_a::q161_dies_another_counter_cards_exclude_own_death_and_do_not_save_source_on_simultaneous_death`
- `mechanic_registry::q161_batch_a::q161_dies_another_counter_cards_match_printed_shape`
- `mechanic_registry::q161_batch_a::q161_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary increments: simplest canaries red 0/3 (`q161-red-simplest-canaries.log`) then green 3/3
  (`q161-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q161-red-hardest-canaries.log`) then green 3/3 (`q161-green-hardest-canaries.log`).
- Final-byte intentional red with all nine batch definitions absent:
  `q161-red-scenario.log` (**0/18**; 14 tests fail `MissingCard` and the four activated-mana-ability
  tests fail `Illegal("no such activated ability")` for the absent definitions) and
  `q161-red-registry.log` (**1/4**; fingerprint table test passes while the three
  definition-reading tests fail).
- Focused green on the restored definitions: scenario **18/18**
  (`q161-green-scenario.log`) and registry **4/4** (`q161-green-registry.log`).
- Metadata Refresh once: `build/campaign/queue-v161/evidence/metadata-refresh.log` added nine
  fingerprint rows and flipped nine `CARDS.md` rows (6,770 -> 6,779); no unrelated drift.
  `update-card-data.ps1 -Mode Check` PASS in `card-data-check.log`; presentation audit PASS in
  `presentation-audit.log`; formatting PASS for both packages; Clippy with `-D warnings` PASS;
  `git diff --check` PASS.
- The batch full gate is pending review and runs once for the three q161 families.

## Presentation, privacy, targets and choices

Line 1 (keyword) maps to `/faces/0/keywords/0`; line 2 maps to
`/faces/0/triggered_abilities/0` and `/faces/0/triggered_abilities/0/effect/0`. The optional
trigger uses the engine's generated resolution-branch choice presentation
(`ChoiceKind::ResolutionBranch`); there are no targets, hidden-information moves, library
searches, tokens or manual choice prompts. No interactive, networking, privacy or
physical-identity surface changed; manual/GUI acceptance is **N/A**.

## MTG applicability

CR 700.4, 603.6c/603.10a, 603.5, 122.1, 702.18, 702.9 and 702.7a-b. All three are Commander-legal
normal single-face cards. No engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q161-01-dies-another-counter`, SHA-256
`731abf772d32a04ac21991439cdbcbae6a3d3a95a5ed8514ff3764e78cff41dc`): **APPROVED for reviewed
semantics**, no blocking defects, no missing required evidence. Accepted non-blocking evidence
nits (no semantic or test-expectation changes; no delta review required): the preflight/family
record wording that all 18 red scenario tests fail `MissingCard` was corrected to the exact
14 `MissingCard` + 4 `Illegal("no such activated ability")` split in `q161-red-scenario.log`; an
optional explicit mana-pool assertion after Algae Gharial's shroud rejection was deferred (the
reused Murder with no additional mana already demonstrates no spend).

Batch gate `verify-00bc4b7e-716b-4369-bc6b-17e180f60f8d` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q161-01-dies-another-counter`..`q161-03-cast-creature-sacrifice` (9 cards): CardData, dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **13,796 passed /
0 failed / 1 ignored across 21 suites** (the 13,774 baseline plus the 22 new q161 tests). No proto,
relay or client change. Product commit `f4956fbfb9a01dba8b3c36560c8412c32aa0870d`; remote
`origin/card-campaign` matched that SHA. Manual/GUI acceptance is **N/A**: no interactive,
networking, privacy or physical-identity surface changed.
