# q145-01-count-creature

Ten creatures whose shared typed shape is one `CharacteristicDefiningAbility::
CountScaledPowerToughness` whose count expression is the shipped
`BattlefieldCreatures(filter: (controllers: Controller))`: power and toughness (or power only) equal
the number of creatures you control. Sturmgeist and Psychosis Crawler ship the same CDA with a hand
count; Moon-Vigil Adherents, Boneclub Berserker and dozens of cards ship the same battlefield
creature count as a resolving amount. The composition is existing typed support in one struct.

## Cards

| Card | Oracle ID | Cost | Type line | P/T | Oracle text |
|---|---|---|---|---|---|
| Battle Squadron | `5783e71e-2497-4241-9d1a-8bced4745b1d` | `{3}{R}{R}` | Creature — Goblin | \*/\* | Flying / CDA |
| Burrowguard Mentor | `f293da27-e42d-4e87-8b61-d3c27e4c6d71` | `{G}{W}` | Creature — Rabbit Soldier | \*/\* | Trample / CDA |
| Crusader of Odric | `ea384b0d-3091-4d50-b15f-1f6763647b7c` | `{2}{W}` | Creature — Human Soldier | \*/\* | CDA |
| Scion of the Wild | `8aaa2217-012e-4e34-ba44-4986d7ee9ece` | `{1}{G}{G}` | Creature — Avatar | \*/\* | CDA |
| Seraph of the Masses | `5d6f75f1-dd9c-4d94-aea8-3bdec41eaa29` | `{5}{W}{W}` | Creature — Angel | \*/\* | Convoke / Flying / CDA |
| Esgaroth Garrison | `84597236-2cfc-4654-b126-a8ee252f4d14` | `{4}{W}` | Creature — Human Soldier | \*/5 | Power CDA / recruit |
| Freedom Fighter Recruit | `33e66662-aea6-480c-b69b-1907d987b69e` | `{1}{R}` | Creature — Human Rebel Ally | \*/2 | Power CDA |
| Snow Villiers | `01cdaf69-f53a-4735-92f2-ef149de4d5c9` | `{2}{W}` | Legendary Creature — Human Rebel Monk | \*/3 | Vigilance / Power CDA |
| Soulsurge Elemental | `a98764e2-3cf6-40a4-aba5-34e2411623ab` | `{3}{R}` | Creature — Elemental | \*/1 | First strike / Power CDA |
| Zurgo's Vanguard | `d6fdfd94-cef5-482c-83ed-11c5ba40abe9` | `{2}{R}` | Creature — Dog Soldier | \*/3 | Mobilize 1 / Power CDA |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v145/families/q145-01-count-creature/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned rulings affirm the
CDA works in all zones and counts itself on the battlefield (Battle Squadron 2016-06-08, Crusader
2024-11-08, Seraph 2014-07-18, Esgaroth 2026-06-29, Snow Villiers 2025-06-06, Soulsurge 2010-06-15,
Burrowguard 2024-07-26, Freedom Fighter Recruit 2025-10-02). Esgaroth's first pinned ruling
describes recruit resolving without other actions.

## The stable typed shape

1. One `characteristic_defining_abilities[0].definition == CountScaledPowerToughness { count:
   CountExpression::BattlefieldCreatures { filter }, power_per_match: 1, toughness_per_match: 0
   or 1 }` (CR 604.3, 208.2a, 613.4a). The filter is `controllers: Controller`, no source exclusion,
   no characteristic predicate, so it counts this creature itself and every other creature its
   controller controls.
2. The printed `*` base is authored as an absent `power`/`toughness`; the CDA supplies the live
   value, and an ability-less creature falls back to 0 under CR 208.5.
3. Keywords: Battle Squadron flying; Burrowguard Mentor trample; Seraph of the Masses convoke and
   flying; Snow Villiers vigilance; Soulsurge Elemental first strike (CR 702.9, 702.19, 702.51,
   702.20, 702.7).
4. Esgaroth Garrison's recruit is the shipped draw-one, typed-discard, `DiscardCount(Nonland)`
   branch creating `human_soldier_w_1_1` (CR 701.70). Zurgo's Vanguard's Mobilize 1 is the shipped
   `WheneverSelfAttacks` + `CreateAttackingTokens(warrior_r_1_1, sacrifice_timing: NextEndStep)`
   (CR 702.181).

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Crusader of Odric | Sturmgeist CDA + BattlefieldCreatures count | both stats, no keyword |
| Battle Squadron | Crusader + printed flying | 5-drop printed */*, flying |
| Burrowguard Mentor | Crusader + printed trample | 2-drop, trample |
| Scion of the Wild | Crusader | 3-drop Avatar |
| Seraph of the Masses | Crusader + printed convoke/flying | 7-drop Angel |
| Esgaroth Garrison | Crusader narrowed to power + The Mountain-king's Return recruit | printed */5, ETB recruit |
| Freedom Fighter Recruit | Esgaroth power-only CDA | 2-drop, toughness 2, no ETB |
| Snow Villiers | Esgaroth power-only CDA + vigilance | legendary, toughness 3 |
| Soulsurge Elemental | Esgaroth power-only CDA + first strike | toughness 1 |
| Zurgo's Vanguard | Esgaroth power-only CDA + Dragonback Lancer mobilize | toughness 3 |

## Canaries and tests

- Simplest canary: **Crusader of Odric** — starts at 1/1 because it counts itself; grows to 3/3
  with two other creatures you control; ignores an opponent's creature; shrinks when a creature
  leaves.
- Hardest canary: **Esgaroth Garrison** — power-only CDA plus both recruit discard branches: a
  discarded nonland card draws, discards, and creates exactly one Human Soldier; a discarded land
  creates none.
- Shared coverage: `q145_count_creature_cards_share_the_printed_cda` (all ten bodies and keywords)
  and `q145_zurgos_vanguard_mobilize_creates_a_tapped_attacker_and_sacrifices_it`.
- Scenario: `tricerules-core/tests/scenario/q145_batch_a.rs`; registry:
  `tricerules-cards/tests/q145_batch_a.rs` (identity, fingerprints, CDA shape, special clauses).
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`.

## Evidence

- Intended red with the simplest canary absent: `MissingCard("crusader_of_odric")`, exit 101 —
  `build/campaign/queue-v145/evidence/q145-canary-red.log`.
- Accepted round-1 nits after the frozen review: the Zurgo's Vanguard header SHA typo was corrected,
  Esgaroth's two pinned rulings are cited in source order, the `*` base wording was corrected, the
  mobilize scenario was added to Zurgo's review map, and the recruit canary now asserts the draw.
- Focused green: scenario **10/10**, registry **6/6**
  (`q145-scenario-green.log`, `q145-registry-green.log`).
- Preflight: formatting, focused Clippy on both packages, direct-RON evidence check, map evidence
  validation, metadata Check and `git diff --check` all exit 0
  (`q145-fmt-core.log`, `q145-fmt-cards.log`, `q145-clippy-core.log`, `q145-clippy-cards.log`,
  `q145-map-evidence.log`, `metadata-check.log`, `q145-diff-check.log`).
- Metadata Refresh added 23 fingerprint rows and 23 checklist flips for the batch; no unrelated
  drift (`build/verification-logs/card-data-2d422a8e-69e2-4761-8133-7f51570459e7/`).

## Review

Round 1 on frozen bundle `review-bundle-q145-01-count-creature`
(`3b9ed80839670beff94c291e80f9fd7f4cd045d07b703bc27624a6a9e326a26c`): **no blocking defects**.
Accepted non-blocking nits were all evidence/wording: the Zurgo's Vanguard header bulk-SHA typo,
Esgaroth's two pinned rulings cited in source order, the printed `*` base wording, the mobilize
scenario added to Zurgo's review map, and the recruit canary now asserting the draw. Because no
finding changed card semantics or a required expectation, no delta review was requested. Final
inspection bundle after those evidence-only edits: `review-bundle-q145-01-count-creature-final`
(the hash is recorded in `build/campaign/next/HANDOFF-queue-v145.md`).

## Batch

Queue-v145 consolidated full gate `verify-a31d49da-e273-4684-993f-43c293f5075d`, exit 0:
**13,485 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v145 families
(23 cards; `q145-01-count-creature`..`q145-03-cant-be-blocked-by`). The gate included CardData,
the dependency boundary, every package format check, all-target Clippy and the full Rust suite.
Product commit `a7af02c94`; `origin/card-campaign` matched
`a7af02c94d64f0798527ee378ebe4fc3ae1ef423`. The gate ran on the frozen reviewed tree; only
`build/` records changed afterwards.

## Blockers and gaps

No blocked card and no partial admission. Convoke and the printed keywords are shipped engine
keywords; the CDA, recruit branch and mobilize trigger are shipped typed entries. The land-count
and evasion families are separate stable shapes in this queue.

## MTG applicability

All ten cards are Commander-legal, normal-layout and single-face. CR 604.3/208.2a/613.4a (CDA),
702.9a-b (flying), 702.19 (trample), 702.51 (convoke), 702.20 (vigilance), 702.7 (first strike),
701.70 (recruit) and 702.181 (mobilize). Manual/GUI acceptance is **N/A**; every card reuses a
shipped prompt and effect surface.
