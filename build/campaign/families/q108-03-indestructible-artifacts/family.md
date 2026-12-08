# queue-v108 family 03 — indestructible artifact keywords

Three artifacts whose shared typed entry is the printed `Indestructible` keyword and whose **entire**
printed rules text is supported keyword lines.

## Delivery summary

| Item | Value |
|---|---|
| Family | 03-indestructible-artifacts |
| Cards | 3 |
| Band | simple cohort (3–10) |
| Queue | `build/campaign/queue-v108/` |
| Status | **frozen for review** — batch gate pending |

## Cards

| Card | Oracle ID | Cost | Type | P/T | Printed keywords |
|---|---|---|---|---|---|
| Darksteel Relic | `2bda1fb1-528c-4e66-89f1-bb1a85e9181e` | `{0}` | Artifact | — | Indestructible |
| Darksteel Gargoyle | `73010421-374f-458e-aa88-248ef8ae4f8b` | `{7}` | Artifact Creature — Gargoyle | 3/3 | Flying / Indestructible |
| Darksteel Sentinel | `b91c8946-591b-4c0d-a37e-36803df40db7` | `{6}` | Artifact Creature — Golem | 3/3 | Flash / Vigilance / Indestructible |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v108/families/03-indestructible-artifacts/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. **All three cards have no pinned
ruling**; that absence was read from the pinned rulings file rather than assumed, and each
`rulings/<oracle_id>.jsonl` is empty. CR 702.12/702.12b governs indestructible itself, so there is no
card-specific disposition to record.

## The stable typed shape

A card whose entire printed rules text is keyword lines and whose keyword list holds
`Indestructible`, with:

- no activated ability,
- no triggered ability,
- no static ability,
- no spell effect.

The family split was corrected during authoring: **Golden Egg** and **Spare Supplies** were in an
earlier draft of this family because they are cheap artifacts, but neither prints `Indestructible` at
all. The focused green test caught it (`golden_egg prints Indestructible` failed), the two cards were
dropped, and the family was rebuilt around the real shared entry. That correction is why this family
holds the two Darksteel **artifact creatures** plus the bare `{0}` artifact instead.

The keyword sets are deliberately distinct — `{Indestructible}`, `{Flying, Indestructible}`, and
`{Flash, Vigilance, Indestructible}` — and the registry test asserts they are pairwise distinct, so
this is a keyword-line cohort, not an exact-keyword-set cohort. `keyword_sets.py` in queue-v107
proved no exact-keyword-set cohort exists at 3+.

`Indestructible` ships on Darksteel Ingot, Darksteel Axe, Nutrient Block, Silverbluff Bridge,
Nylea God of the Hunt and others.

## Copy from / differences / reused evidence / distinguishing tests / gaps

Copy from `silverbluff_bridge` / `darksteel_ingot` for the bare `keywords: [Indestructible]` artifact
shape and `darksteel_myr` for an artifact creature body. None of these three cards has a
multi-keyword single printed line, so the comma-joined-line precedent (Oona's Gatewarden) is not
reused here; each keyword sits on its own line and maps separately.

| Card | Printed keywords | Distinguishing tests |
|---|---|---|
| Darksteel Relic | Indestructible | `q108_darksteel_relic_is_a_free_keyword_only_artifact` |
| Darksteel Gargoyle | Flying, Indestructible | `q108_darksteel_gargoyle_flies_and_survives_lethal_damage` |
| Darksteel Sentinel | Flash, Vigilance, Indestructible | `q108_darksteel_sentinel_can_be_cast_as_an_instant_on_the_opponents_turn`, `q108_darksteel_sentinel_is_untapped_after_attacking` |
| all three | — | `q108_indestructible_artifacts_enter_with_exactly_their_printed_keywords`, `q108_indestructible_artifacts_survive_destroy_effects` |

Reused evidence: the queue-v18 `01-keyword-only` and v107 `03-wither-keywords` reviews own the
printed-body-plus-keyword handling; `darkness_batch` and `state_based` own the indestructible
destroy interaction.

Gaps: no new typed contract; no engine, protobuf, relay or client file changed. Reused rather than
re-asserted: the toughness-0 exception (CR 704.5f) for the two artifact **creatures**, because the
shared indestructible regression already owns it and neither new card prints a toughness-changing
ability. Darksteel Relic is a noncreature artifact, so that path is not applicable to it.

## Canaries and ordering

- Simplest: **Darksteel Relic** — `{0}`, one keyword, no abilities at all.
- Hardest: **Darksteel Sentinel** — three printed lines, flash timing across a turn boundary, and
  vigilance, which needs its own attack declaration to observe.

## Intended red, then green

- **Red (rerun on the final six-scenario file):** with the three RON files removed,
  `cargo test -p tricerules-core --test scenario q108_batch_a` failed **all six** scenarios with
  `MissingCard("darksteel_relic")` / `("darksteel_gargoyle")` / `("darksteel_sentinel")`. Log:
  `build/verification-logs/20261207-203845-014-q108-red-family-03-final.log`.
- **Green** after the corrected RONs landed, on the final reviewed bytes:
  `build/verification-logs/20261207-203507-490-q108-r2-focused-scenarios.log` (19 scenarios across
  all three families, exit 0).

An earlier draft of this record cited `20261207-173139-175-…` as the red log. That file is a malformed
CLI invocation (303 bytes, `error: no such command: test,--quiet,…`), not a test result. The citation
was wrong and was replaced with the rerun above; the earlier `20261207-173215-435-…` log shows the
pre-correction six-card draft (including Golden Egg and Spare Supplies) and is not evidence for this
family.

Probes run (each applied, observed red for the intended reason, restored byte-identically):

| Probe | Observed red |
|---|---|
| Darksteel Sentinel `[Flash, Vigilance, Indestructible] → [Flash, Indestructible]` | `q108_darksteel_sentinel_is_untapped_after_attacking` failed at `CR 702.20b: a vigilance attacker is not tapped`, proving the vigilance behavior (not merely the keyword's presence) is exercised |

Restored md5 matched the pre-probe file exactly (`d6b3408a…`).

## Tests

- `tricerules-core/tests/scenario/q108_batch_a.rs` — six scenarios.
- `tricerules-cards/tests/q108_batch.rs` —
  `q108_indestructible_artifacts_map_definitions_and_print_only_keyword_lines` and
  `q108_indestructible_artifacts_have_distinct_printed_keyword_sets`, plus the shared fingerprint
  guard.
- Focused runs: `build/verification-logs/20261207-203507-490-q108-r2-focused-scenarios.log`
  (19 scenarios) and `build/verification-logs/20261207-203507-496-q108-r2-registry.log`
  (7 tests), both exit 0. Clippy:
  `build/verification-logs/20261207-203409-377-q108-clippy-after-fixes.log`.

## Presentation

Every printed line is a keyword line, so each maps to its `/faces/0/keywords/<n>` references:

| Card | Lines | Paths |
|---|---|---|
| Darksteel Relic | 1 | `/faces/0/keywords` |
| Darksteel Gargoyle | 1, 2 | `/faces/0/keywords/0`, `/faces/0/keywords/1` |
| Darksteel Sentinel | 1, 2, 3 | `/faces/0/keywords/0`, `/faces/0/keywords/1`, `/faces/0/keywords/2` |

Darksteel Sentinel's flash line, vigilance line and indestructible line each map their own keyword
reference; the long reminder text in the third line is reminder text only and adds no rules entry.

No `Fallback` and no fragment selector. `q108_batch_fingerprints_match_the_pinned_oracle_text` pins
the normalized Oracle text.

## Fingerprints

All three were added by the single v108 refresh: 9 new fingerprint rows and 9 checklist flips, with
no unrelated drift.

## Review and gate

- **Round 1** (frozen r1, SHA-256 `6efb9abd…f776`) returned **changes required** with one blocking
  finding, fixed: `q108_darksteel_sentinel_can_be_cast_as_an_instant_and_keeps_vigilance` asserted
  only that the permanent was untapped, which would pass for any permanent; **vigilance behavior was
  never exercised**. The test is now split into
  `q108_darksteel_sentinel_can_be_cast_as_an_instant_on_the_opponents_turn` (flash timing) and
  `q108_darksteel_sentinel_is_untapped_after_attacking`, which declares a real attack, asserts the
  Sentinel is attacking and still untapped, and includes a non-vigilance control creature on the same
  battlefield. The probe above shows the new assertion fails when Vigilance is removed.
  - Also fixed: the invalid red-log citation (see above); the wrong focused-log filename; and the
    stale `ashen_monstrosity` "multi-keyword single-line" attribution (these cards have no
    multi-keyword printed line).
  - Accepted as non-blocking nits: a non-indestructible control for the Naturalize scenario, a real
    damage source instead of writing `damage = 3`, and `layout`/subtype assertions in the registry
    test.
- **Round 2** (delta, SHA-256 `b0e76f72…`) returned **changes required** on one machine-checked
  defect the delta introduced: the vigilance-test rename left `review-maps/darksteel_sentinel.json`
  citing the old `…_and_keeps_vigilance` name. Fixed: the map now cites
  `…_on_the_opponents_turn` and adds a second fixture for
  `q108_darksteel_sentinel_is_untapped_after_attacking` covering CR 702.20b. The delta reviewer also
  confirmed the new attack scenario genuinely proves CR 702.20b (the tap decision reads
  `effective_has_keyword(oid, Vigilance)`), that the flash test still proves flash timing, that the
  red log is genuine, and that the `selection.md` inconsistency is resolved. CardData check re-run:
  `build/verification-logs/card-data-61c245ce-c03c-482b-b1df-81d6b2efa179/` — all four sub-checks
  plus `PASS canonical card data`, exit 0.
  - Round-2 nit accepted and fixed: the stale comment claiming the dev-move path *applies* the
    printed characteristic now says it clears summoning sickness so the seeded characteristic becomes
    enforceable.

Batch gate: **pending**.
