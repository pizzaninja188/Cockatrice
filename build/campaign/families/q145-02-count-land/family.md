# q145-02-count-land

Four creatures whose shared typed shape is one `CharacteristicDefiningAbility::
CountScaledPowerToughness` over the shipped
`BattlefieldPermanents(filter: (controllers: Controller, matching: (kind: AnyPermanent,
permanent_types: [Land])))` count. Lumbering Worldwagon ships the same count as a power-only CDA;
the other clauses reuse shipped keyword and Ward surfaces.

## Cards

| Card | Oracle ID | Cost | Type line | P/T | Oracle text |
|---|---|---|---|---|---|
| Dakkon Blackblade | `1aa78e3b-bf7e-4645-9521-4b3537c93f46` | `{2}{W}{U}{U}{B}` | Legendary Creature — Human Warrior | \*/\* | CDA |
| Flora Colossus | `04dce348-be42-443a-a88d-c47436ba2ec4` | `{5}{G}{G}` | Creature — Treefolk | \*/\* | Hexproof / CDA |
| Harmonious Grovestrider | `0ebec97e-3cb1-41e2-a693-0febb5623016` | `{3}{G}{G}` | Creature — Beast | \*/\* | Ward {2} / CDA |
| Mirkwood Pathmaker | `f1b36dde-9cde-46c8-8d5a-9ad93feba41f` | `{2}{G}` | Creature — Elf Ranger | \*/\* | CDA |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v145/families/q145-02-count-land/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned rulings: Mirkwood
2026-06-29 and Grovestrider 2025-07-25 both confirm the CDA works in all zones.

## The stable typed shape

1. One `characteristic_defining_abilities[0].definition == CountScaledPowerToughness { count:
   CountExpression::Cohort { cohort: Cohort::Battlefield(BattlefieldPermanentFilter {
   controllers: Controller, matching: { permanent_types: [Land], kind: AnyPermanent } }),
   aggregate: CohortAggregate::Count }, power_per_match: 1, toughness_per_match: 1 }`
   (CR 604.3, 208.2a, 613.4a, 305.6). The count includes every land its controller controls, not
   just basics, and excludes opponents' lands.
2. The printed `*` base is authored as absent `power`/`toughness`; the CDA supplies both live
   components.
3. Flora Colossus adds hexproof (CR 702.18). Harmonious Grovestrider adds the shipped Ward {2}
   trigger: `WheneverSelfBecomesTarget(source: SpellOrAbility, source_controller: Opponent)` whose
   program is `CounterTriggeringStackObjectUnlessPays(Mana("{2}"))` (CR 702.21a-c).

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Mirkwood Pathmaker | Lumbering Worldwagon land CDA | both stats, creature body |
| Dakkon Blackblade | Mirkwood | legendary 6-drop printed */* |
| Flora Colossus | Mirkwood + printed hexproof | 7-drop Treefolk |
| Harmonious Grovestrider | Mirkwood + Tolarian Terror Ward {2} | 5-drop Beast |

## Canaries and tests

- Simplest canary: **Mirkwood Pathmaker** — one land makes it 1/1; three lands you control make it
  3/3; an opponent's land is not counted.
- Hardest canary: **Harmonious Grovestrider** — two lands make it 2/2; Doom Blade's controller can
  pay the printed `{2}` and let it resolve, or decline and have Ward counter the spell.
- Shared coverage: `q145_count_land_cards_share_the_printed_cda` (all four bodies and hexproof).
- Scenario: `tricerules-core/tests/scenario/q145_batch_a.rs`; registry:
  `tricerules-cards/tests/q145_batch_a.rs`.
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`.

## Evidence

- Intended red with the simplest canary absent: `MissingCard("mirkwood_pathmaker")`, exit 101 —
  `build/campaign/queue-v145/evidence/q145-canary-red.log`.
- Accepted round-1 nits after the frozen review: the Ward attribution was corrected to Tolarian
  Terror's Ward {2}, the `*` base wording was corrected, and the map coverage claim now says
  lands enter (the canary does not remove a land).
- Focused green: scenario **10/10**, registry **6/6**
  (`q145-scenario-green.log`, `q145-registry-green.log`).
- Preflight: formatting, focused Clippy on both packages, direct-RON evidence check, map evidence
  validation, metadata Check and `git diff --check` all exit 0
  (`q145-fmt-core.log`, `q145-fmt-cards.log`, `q145-clippy-core.log`, `q145-clippy-cards.log`,
  `q145-map-evidence.log`, `metadata-check.log`, `q145-diff-check.log`).
- Metadata Refresh added 23 fingerprint rows and 23 checklist flips for the batch; no unrelated
  drift (`build/verification-logs/card-data-2d422a8e-69e2-4761-8133-7f51570459e7/`).

## Review

Round 1 on frozen bundle `review-bundle-q145-02-count-land`
(`3b4285fa9496acf92c7d8cd69cab44a68e879a2da83aaf9e09a061fe2a34a315`): **no blocking defects**.
Accepted non-blocking nits were all evidence/wording: the Ward analogue was corrected to Tolarian
Terror's Ward {2}, the printed `*` base wording was corrected, and the Mirkwood map coverage claim
now says lands enter (the canary does not remove a land). Because no finding changed card semantics
or a required expectation, no delta review was requested. Final inspection bundle after those
evidence-only edits: `review-bundle-q145-02-count-land-final`(the hash is recorded in `build/campaign/next/HANDOFF-queue-v145.md`).

## Batch

Queue-v145 consolidated full gate `verify-a31d49da-e273-4684-993f-43c293f5075d`, exit 0:
**13,485 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v145 families
(23 cards; `q145-01-count-creature`..`q145-03-cant-be-blocked-by`). The gate included CardData,
the dependency boundary, every package format check, all-target Clippy and the full Rust suite.
Product commit `a7af02c94`; `origin/card-campaign` matched
`a7af02c94d64f0798527ee378ebe4fc3ae1ef423`. The gate ran on the frozen reviewed tree; only
`build/` records changed afterwards.

## Blockers and gaps

No blocked card and no partial admission. The count is a parameter of the shipped land-count CDA;
hexproof and Ward {2} are shipped typed surfaces.

## MTG applicability

All four cards are Commander-legal, normal-layout and single-face. CR 604.3/208.2a/613.4a (CDA),
305.6 (lands), 702.18 (hexproof) and 702.21a-c (ward). Manual/GUI acceptance is **N/A**; every card
reuses a shipped prompt and effect surface.
