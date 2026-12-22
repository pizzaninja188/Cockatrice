# Review brief — queue-v103 batch (three families, 10 cards)

You are reviewing a **frozen** batch. Inspect only. Do not edit files, run Cargo, run tests, refresh
metadata, or touch Git. Report **blocking defects** separately from **non-blocking nits**.

## Frozen bundle

Compute the manifest identity first and report it in your verdict:

```bash
cd /home/ubuntu/Cockatrice
sha256sum build/campaign/queue-v103/review/manifest-r1.json
cat build/campaign/queue-v103/review/manifest-r1.sha256
```

The `product_digest` in that manifest is the stable invariant. Read the manifest's `entries` for the
exact bytes you are judging.

## Scope

Three independent families. Review the family you were assigned, not the others.

| Family | Cards | Files |
|---|---|---|
| 01-modal-one-or-both | Subtle Strike, Winterflame, Artful Takedown, Crush Contraband | `data/{subtle_strike,winterflame,artful_takedown,crush_contraband}.ron`, maps of the same names, `tests/q103_batch_a.rs`, `tests/scenario/q103_batch_a.rs` |
| 02-any-color-rocks | Signpost Scarecrow, Energy Refractor, Crossroads Candleguide | `data/{signpost_scarecrow,energy_refractor,crossroads_candleguide}.ron`, maps, `tests/q103_batch_b.rs`, `tests/scenario/q103_batch_b.rs` |
| 03-end-step-elementals | Arc Runner, Groundbreaker, Spark Trooper | `data/{arc_runner,groundbreaker,spark_trooper}.ron`, maps, `tests/q103_batch_c.rs`, `tests/scenario/q103_batch_c.rs` |

Shared files in scope: `tricerules-core/tests/scenario.rs` and
`tricerules-cards/tests/suites/mechanic_registry.rs` (three `mod` lines each),
`presentation/oracle_fingerprints.tsv` (ten rows), `CARDS.md` (ten flips).

Family records:
`build/campaign/families/q103-01-modal-one-or-both/family.md`,
`build/campaign/families/q103-02-any-color-rocks/family.md`,
`build/campaign/families/q103-03-end-step-elementals/family.md`.

Selection and revalidation: `build/campaign/queue-v103/selection.md`,
`build/campaign/queue-v103/revalidation.tsv`, `build/campaign/queue-v103/cards.tsv`, and the pinned
source/rulings under `build/campaign/queue-v103/families/<family>/`.

## What to check

1. **Exact identity.** Oracle text, mana cost, type line, power/toughness, layout, color identity per
   the pinned bulk. Compare against `build/campaign/queue-v103/families/<family>/source/*.json`.
2. **Clause → typed mapping.** Every printed clause maps to a typed entry, and the entry is the right
   one (not merely one that loads). Check the review map's `typed_paths` against the RON.
3. **Choices, targets, costs, timing.** Mode bounds, per-mode target groups (min/max, effect_indices),
   optional targets, end-step scope, and the printed cost.
4. **Presentation.** Every `OracleLines` index points at the printed line for that node, and no node
   uses `Fallback` without a recorded exception.
5. **Scenario evidence.** Does each test assert an independent printed expectation? Look specifically
   for the campaign's recurring defect: a test that would still pass if the engine silently did
   nothing, or a "stale target" test that does not bump the target's zone-change generation. Check
   the mutation log in the family record and confirm the named mutation genuinely fails the named
   test.
6. **Registry tests.** Do they assert typed structure rather than re-reading the same field they
   claim to check? Do the fingerprint rows match the pinned Oracle text?
7. **Metadata hygiene.** Exactly ten fingerprint rows and ten checklist flips, no unrelated drift.

## Report format

```
VERDICT: approved | changes required
FROZEN: manifest-r1.json sha256 <digest>, product_digest <digest>
BLOCKING:
- <file>:<line> — <defect> — <why it changes a card's semantics or evidence>
NON-BLOCKING NITS:
- <file>:<line> — <nit>
```

A blocking defect is one where the card's rules behaviour, its printed identity, or its required
evidence is wrong or vacuous. Everything else is a nit. If you find nothing blocking, say so
explicitly.
