# Review brief — queue-v104 batch (three families, 11 cards)

You are reviewing a **frozen** batch. Inspect only. Do not edit files, run Cargo, run tests, refresh
metadata, or touch Git. Report **blocking defects** separately from **non-blocking nits**.

**Round 2 (delta) instructions.** Round 1 findings have been applied. Judge only the delta named in
the `DELTA` section at the end of this brief, plus whether any applied fix introduced a new defect.
Do not re-open settled findings whose fix is correct.

## Frozen bundle

Compute the manifest identity first and report it in your verdict:

```bash
cd /home/ubuntu/Cockatrice
sha256sum build/campaign/queue-v104/review/manifest-r1.json
cat build/campaign/queue-v104/review/manifest-r1.sha256
```

The `product_digest` in that manifest is the stable invariant. Read the manifest's `entries` for the
exact bytes you are judging.

## Scope

| Family | Cards |
|---|---|
| `01-pump-riders` | Stone Kavu, Pygmy Pyrosaur, Chartooth Cougar, Tyrant of Kher Ridges, Viashivan Dragon |
| `02-discard-additional` | Wild Guess, Waste Away, Electric Revelation |
| `03-etb-modal-choose-one` | Tormentor Exarch, Defiant Ogre, Hooded Assassin |

You are assigned **one** family. Read its record at
`build/campaign/families/q104-<family>/family.md` (the record states the family id in its heading),
its RON files under `tricerules/tricerules-cards/data/`, its review maps under
`tricerules/tricerules-cards/authoring/review-maps/`, its pinned source/rulings under
`build/campaign/queue-v104/families/<family>/`, and the test functions it cites.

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

Round 1 found three blocking defects in family 03 and none elsewhere. Applied fixes:

1. `build/campaign/queue-v104/freeze.py` pinned the q103 family records instead of the q104 ones, so
   the q104 records were absent from the manifest and snapshot. The three q104 records are now
   pinned; re-freeze as `r2` and confirm the manifest contains them.
2. `defiant_ogre.ron` and `hooded_assassin.ron` undercounted and omitted the pinned 2014-11-24
   mode-choice ruling, and had a wrong CR citation. Both RONs now state the exact pinned count, cite
   CR 603.3c/700.2b and 603.3d, and name a per-card test that exercises mode immutability. The
   provenance SHA typo in `defiant_ogre.ron` is fixed.
3. `q104_batch_c.rs` now has a per-card `q104_etb_modal_defiant_ogre_and_hooded_assassin_cannot_replace_their_mode`
   test, and the Hooded Assassin canary now proves history over a live tally: it gives the 4/4 a
   regeneration shield, deals exactly lethal damage (Flame Slash), asserts damage 0 and a surviving
   history record, then requires the destroy mode to accept that zero-damage creature. Mutating the
   engine predicate to a live `damage > 0` tally makes it fail.

Everything else in the frozen bundle is unchanged from r1 except where a fix touches it.
