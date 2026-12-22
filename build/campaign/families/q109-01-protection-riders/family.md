# queue-v109 family 01 — protection riders

Four creatures whose shared typed entry is a single expressible printed protection quality, each
with exactly one further shipped typed rider.

## Delivery summary

| Item | Value |
|---|---|
| Family | 01-protection-riders |
| Cards | 4 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v109/` |
| Batch gate | **`verify-3316f064-e4ee-466b-9890-96e3e1de5eba` PASS (exit 0)** — one consolidated queue-v109 gate on the frozen reviewed tree, covering all three families (13 cards), with `-Side Rust -CardData -CardsXml build/campaign/source/cards-validation.xml` |
| Reviewed product | bundle r2 `da74685d7e7f869b92520a491ae7886621b8c08a57a00b016dbafebbe0a65aa3`, reproducible from `build/campaign/queue-v109/review/manifest-r2.json` |
| Status | **verified** — independent review approved (family 03 round 2) or evidence-only round-2 findings accepted and fixed; batch gate exit 0; commit `5598321aa`; remote `5598321aa164cc70b228b7efc70fec091406020c` |

## Cards

| Card | Oracle ID | Cost | Type | P/T | Protection | Rider |
|---|---|---|---|---|---|---|
| Needlebug | `2d5fba80-c84f-4f84-84e4-9c797ac244fc` | `{4}` | Artifact Creature — Insect | 2/2 | from artifacts | Flash |
| Tel-Jilad Archers | `939203ec-3de4-44d8-932e-63a32e5f2d47` | `{4}{G}` | Creature — Elf Archer | 2/4 | from artifacts | Reach |
| Woodlot Crawler | `e5b11e43-fc7c-4cea-a44a-8af3f124e29e` | `{U}{B}` | Creature — Insect | 2/1 | from green | Forestwalk |
| Mountain Yeti | `375ea10b-da68-4c66-b3eb-f5113c09ea4b` | `{2}{R}{R}` | Creature — Yeti | 3/3 | from white | Mountainwalk |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v109/families/01-protection-riders/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. **None of the four cards has a
pinned ruling**; that absence was read from the pinned rulings file rather than assumed, and each
`rulings/<oracle_id>.jsonl` is empty. CR 702.16b-f and 702.14a-c govern the two clauses, so there is
no card-specific disposition to record.

## The stable typed shape

One `protections` entry that `ProtectionQuality` can express, plus exactly one other typed entry:

- Needlebug: `protections: [CardType(Artifact)]` + `keywords: [Flash]`
- Tel-Jilad Archers: `protections: [CardType(Artifact)]` + `keywords: [Reach]`
- Woodlot Crawler: `protections: [Color(Green)]` + `evasions: [Landwalk(land_subtype: "Forest")]`
- Mountain Yeti: `protections: [Color(White)]` + `evasions: [Landwalk(land_subtype: "Mountain")]`

This uses both `ProtectionQuality` variants and both riders that are not keywords of the face.
`blocked.tsv` does not carry any `protection from` row today; the ten qualities the model cannot
express are listed in the rejected cohort in `queue-v109/selection.md`, and none is re-attempted
here.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Needlebug | Tel-Jilad Chosen (`CardType(Artifact)`) + Darksteel Sentinel (`Flash`) | Artifact creature body with flash | `q109_protection_riders_cast_with_exact_printed_characteristics`, `q109_protection_riders_reject_targeting_by_the_protected_quality`, `q109_protection_riders_prevent_damage_from_the_protected_quality`, `q109_protection_riders_reach_blocks_a_flyer_and_flash_casts_off_turn`, `q109_protection_riders_allow_damage_from_other_qualities`, `q109_protection_riders_allow_a_neutral_blocker` |
| Tel-Jilad Archers | Tel-Jilad Chosen + Cogwork Archivist (`Reach`) | Reach on the same face as the artifact protection | `…cast_with_exact_printed_characteristics`, `…reject_targeting_by_the_protected_quality`, `…cannot_be_blocked_by_the_protected_quality`, `…prevent_damage_from_the_protected_quality`, `…reach_blocks_a_flyer_and_flash_casts_off_turn`, `…allow_damage_from_other_qualities`, `…allow_a_neutral_blocker` |
| Woodlot Crawler | Cerulean Wyvern (`Color(Green)`) + Emerald Oryx (`Landwalk "Forest"`) | Two evasion-shaped entries on one face | `…cast_with_exact_printed_characteristics`, `…landwalk_needs_the_named_land_subtype`, `…allow_damage_from_other_qualities`, `…allow_a_neutral_blocker`, `…reject_targeting_by_the_protected_quality`, `…prevent_damage_from_the_protected_quality` |
| Mountain Yeti | Black Knight (`Color(White)`) + Canyon Wildcat (`Landwalk "Mountain"`) | Same two-entry shape as Woodlot Crawler with the other landwalk subtype | `…cast_with_exact_printed_characteristics`, `…landwalk_needs_the_named_land_subtype`, `…allow_damage_from_other_qualities`, `…allow_a_neutral_blocker`, `…reject_targeting_by_the_protected_quality`, `…prevent_damage_from_the_protected_quality`, `…cannot_be_blocked_by_the_protected_quality` |

Reused evidence: `protection_cycle_batch` owns the five protection effects and `forestwalk_batch` /
`mountainwalk_batch` own the landwalk restriction. The new scenarios add the *combination*: each
member's rider is observed separately from its protection.

Gaps: no new typed contract; no engine, protobuf, relay or client file changed. The
protection-from-artifacts reject leg deliberately uses an **artifact Equipment's equip ability**
rather than Naturalize: Naturalize is a green instant, so it is not a source of "protection from
artifacts" and may legally target an artifact creature. That distinction is recorded in the test's
module comment because the naive choice would have produced a vacuous rejection.

## Canaries and ordering

- Simplest: **Needlebug** — one keyword on an artifact body, and its own body is the protected
  quality's subject.
- Hardest: **Mountain Yeti** — two entries, one of which is a subtype-parameterized evasion, and the
  protection quality is a color rather than a card type.

## Intended red, then green

- **Red on the final frozen bytes** (round-2 re-run with all thirteen RONs absent):
  `build/verification-logs/20261208-082059-620-q109-r2-red-final-bytes.log` — **all 17** scenarios
  failed, every one with `MissingCard` or an explicit registry-presence assertion. This supersedes
  the earlier `20261207-233245-257` run, whose scenario names predate two rewrites; that log is kept
  as history and is **not** evidence for the current file.
- **Focused red probe** removing only `skophos_reaver` (the registry suite):
  `q109_during_your_turn_cards_map_the_active_player_condition` and
  `…_keep_their_second_printed_entry_separate` failed with `skophos_reaver: missing from the
  registry`.
- **Green on the final frozen bytes:**
  `build/verification-logs/20261208-082342-510-q109-r2c-scenarios.log` (17 scenarios, exit 0) and
  `build/verification-logs/20261208-082650-646-q109-r2c-registry.log` (8 registry tests, exit 0).

## Probes run

Each probe was applied, observed failing for the intended reason, then restored and the restored
md5 compared with the pre-probe value.

| Probe | Observed red | md5 before / after |
|---|---|---|
| Tel-Jilad Archers `keywords: [Reach]` removed | `q109_protection_riders_reach_blocks_a_flyer_and_flash_casts_off_turn` fails | `9c2640986828ead805b3121508918dce` / identical |
| Woodlot Crawler `Landwalk "Forest" → "Island"` | `q109_protection_riders_landwalk_needs_the_named_land_subtype` fails | `0b1450dd3c4800e8d399b021d3128cb3` / identical |
| Needlebug `protections: [CardType(Artifact)]` removed | `q109_protection_riders_reject_targeting_by_the_protected_quality` fails at "an artifact source cannot target the protected creature it controls" | `69c0fa140bf78df55f1aa7b133ebd459` / identical |
| Needlebug `protections` removed, prevention leg | `q109_protection_riders_prevent_damage_from_the_protected_quality` fails on the protected creature's zone | `69c0fa140bf78df55f1aa7b133ebd459` / identical |

**The protection probe caught a real defect.** The first version of the reject leg equipped an
opponent's artifact-protected creature with the caster's own Bonesplitter, so removing `protections`
still left the activation rejected — for "not your creature" rather than for protection. The probe
passed, the test was rewritten to equip an artifact-protected creature **the same player controls**,
and the probe then failed for the protection reason.

**Review round 1 then caught a second one.** The prevention leg observed only the protected
creature's survival and a current-characteristics power read, neither of which proves the combat
damage step ran; a skipped step would pass. It now pairs the combat with a neutral-blocker control
on the same attacker and requires the control to take damage, and it records honestly that
`inject_creature_on_battlefield` builds every fixture body as a generic 2/2 so the printed bodies
cannot be relied on.

## Tests

- `tricerules-core/tests/scenario/q109_batch_a.rs` — eight scenarios covering all four members.
- `tricerules-cards/tests/q109_batch.rs` — `q109_protection_riders_map_definitions_and_print_exactly_their_protection_line`,
  `q109_protection_riders_split_color_and_card_type_qualities`, plus the shared fingerprint guard.

## Presentation

Each card maps its printed lines separately:

| Card | Lines | Paths |
|---|---|---|
| Needlebug | 1, 2 | `/faces/0/keywords`, `/faces/0/protections` |
| Tel-Jilad Archers | 1, 2 | `/faces/0/keywords`, `/faces/0/protections` |
| Woodlot Crawler | 1, 2 | `/faces/0/evasions/0`, `/faces/0/protections` |
| Mountain Yeti | 1, 2 | `/faces/0/evasions/0`, `/faces/0/protections` |

No `Fallback` and no fragment selector. `q109_batch_fingerprints_match_the_pinned_oracle_text` pins
the normalized Oracle text.

## Fingerprints

All four were added by the single v109 refresh: 13 new fingerprint rows and 13 checklist flips, with
no unrelated drift.

## Review and gate

Round 1 review returned **changes required**; every finding was fixed (see the probes and evidence
sections above). Round 2 (delta) confirmed the bundle identity, the prevention-control fix and the
map completeness, and returned **changes required** only on evidence citations — a stale red-run
citation, stale green citations, a vacuous `control.damage == 0` assertion, an unused
`Rejection::ColoredSpell.mana` field and several wording nits. All were accepted and fixed without
another review round, since none changes card semantics: the fresh red was re-run on the frozen
bytes, the greens were re-run after the last edit, the vacuous assertion and the unused field were
deleted, and the Woodlot analogue comment was corrected to Emerald Oryx (a Forest landwalker) rather
than Anaconda (Swampwalk).

Batch gate: **PASS exit 0** (`verify-3316f064`), 12,702 tests. Push: `5598321aa` on `origin/card-campaign`, remote SHA verified.
