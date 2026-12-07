# Review brief — queue-v105 batch (three families, 12 cards)

You are reviewing a **frozen** batch. Inspect only. Do not edit files, run Cargo, run tests, refresh
metadata, or touch Git. Report **blocking defects** separately from **non-blocking nits**.

**Round 2 (delta) instructions.** Round 1 findings have been applied. Judge only the delta named in
the `DELTA` section at the end of this brief, plus whether any applied fix introduced a new defect.
Do not re-open settled findings whose fix is correct. Round 2 is the campaign's last review round
for this batch unless a delta finding changes card semantics or test expectations.

## Frozen bundle

Compute the manifest identity first and report it in your verdict:

```bash
cd /home/ubuntu/Cockatrice
sha256sum build/campaign/queue-v105/review/manifest-r2.json
cat build/campaign/queue-v105/review/manifest-r2.sha256
```

The `product_digest` in that manifest is the stable invariant. Read the manifest's `entries` for the
exact bytes you are judging. The r1 manifest is retained under
`build/campaign/queue-v105/review/manifest-r1.json` for comparison.

## Scope

| Family | Cards |
|---|---|
| `01-modal-restricted-destroy` | Crushing Canopy, Crushing Vines, Destroy Evil |
| `02-colorless-land-riders` | Archaeological Dig, Blasted Landscape, Holdout Settlement, Survivors' Encampment |
| `03-payload-then-draw` | Healing Hands, Recover, Leave in the Dust, True Love's Kiss, Urborg Uprising |

You are assigned **one** family. Read its record at
`build/campaign/families/q105-<family>/family.md` (the record states the family id in its heading),
its RON files under `tricerules/tricerules-cards/data/`, its review maps under
`tricerules/tricerules-cards/authoring/review-maps/`, its pinned source/rulings under
`build/campaign/queue-v105/families/<family>/`, and the test functions it cites.

## What to check

Judge the whole card, not only the lines a test names.

1. **Exact source.** Oracle text, mana cost, type line, power/toughness and layout in the pinned
   source JSON match the RON and the record. Commander legality. No copied Oracle prose in RON.
2. **Typed semantics.** Every printed clause maps to a typed entry. Costs, target groups, quantities,
   player scope, timing, ordering, optionality and zone changes are the printed ones. Card identity
   (`id` equals `slugify(name)`) and face identity are correct.
3. **Rulings.** Every pinned ruling is either exercised by a cited test or explicitly dispositioned
   as N/A with a reason. A ruling claim that no test can observe is a blocking defect.
4. **Test honesty.** Expectations are printed values or CR citations, not values read back from the
   engine. Each assertion would fail if the behaviour it names were removed or changed. Adjacent
   cards' assertions are not silently reused in place of this card's own execution. Stale-target,
   rejected-input, privacy and multi-actor paths are asserted where the card has them.
5. **Presentation.** Each printed line maps to a real typed path in the review map, and the map's
   `semantic_fixtures` name tests that actually exist and cover what their `covers` text claims.
6. **Record accuracy.** Counts, file names, test names, CR citations and status claims in the family
   record are true of the frozen bytes. A record claiming a gate or a delivery that has not happened
   is a blocking defect.
7. **Scope.** No engine, protobuf, relay or client change. No unrelated card or shared-test drift.

## Report format

```
FAMILY: <family id>
MANIFEST SHA256: <sha256sum of manifest-r1.json>
PRODUCT DIGEST: <product_digest from the manifest>
VERDICT: approved | changes required
BLOCKING:
- <file:line> <defect> <why it changes semantics or evidence>
NON-BLOCKING NITS:
- <file:line> <nit>
```

Report blocking defects only as blocking. If you find none, say so explicitly and list the nits.

## DELTA (round 2)

Round 1 returned blocking findings in families 02 and 03 and a transport failure for family 01 (no
content verdict). The family-01 reviewer is re-dispatched for a first full review in this round, not
a delta. Applied fixes:

**Family 02**

1. `q105_colorless_lands_second_ability_rejects_a_missing_creature` was vacuous: a command with no
   cost selection is rejected before the candidate filter is consulted, so the old `.is_err()`
   assertions passed even with a legal creature present. Replaced by
   `q105_colorless_lands_second_ability_rejects_an_illegal_creature_payment`, which announces a real
   tap selection, names three candidates the printed filter must reject (tapped own creature,
   untapped opposing creature, the source itself), and adds a positive control with the same command
   shape. The tapped and opposing negatives were probed by making the announced creature legal; both
   flip to red.
2. The 2017-04-18 Desert ruling was misattributed to a test that never reads the subtype. Fixed:
   `q105_colorless_lands_desert_subtype_is_printed_but_grants_no_mana` now reads the engine's derived
   runtime `types` and asserts `["Land", "Desert"]` (dropping the subtype from the RON flips it to
   red, probe run). The registry type-line assertion is cited too. The fixture tautology in
   `q105_batch_b.rs` was replaced with a fixture-consistency check that no longer pretends to prove
   the runtime type line.
3. Non-blocking nits applied: the archaeological_dig map fixture now points its identity claim at
   `q105_batch_commander_color_identity_is_the_printed_one` and its shared-ability covers text names
   only what that test asserts; the garbled "different zones (none)" wording is fixed; the family-02
   test count is enumerated rather than counted; the summoning-sick test comment is corrected;
   survivors_encampment.ron and the record attribute the Desert subtype half to the runtime test that
   observes it; negative-3's rationale in the payment test is corrected.

**Family 03**

1. Urborg Uprising has **two** pinned 2022-12-08 rulings, not none. Both are now dispositioned in the
   RON header and the record, and two new tests exercise them:
   `q105_payload_then_draw_urborg_uprising_skips_the_draw_when_every_chosen_target_is_illegal`
   (removing the test's intervening removal flips it to red, probe run) and
   `q105_payload_then_draw_urborg_uprising_returns_one_of_two_chosen_targets`.
2. `q105_payload_then_draw_payload_resolves_before_the_draw` did not observe order. Renamed
   `q105_payload_then_draw_both_effects_complete_with_distinct_objects`, with the record and map now
   stating that printed order is pinned structurally at the definition level.
3. Nits applied: the hardcoded library-size 12 became a captured baseline; the family-03 test count
   is corrected to 10; the `MissingCard` red narrative is softened to match the retained logs.

Everything else in the frozen bundle is unchanged from r1 except where a fix touches it.
