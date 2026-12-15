# q167-03-top-of-library-spells (4 cards)

## Selection

Queue-v167 family 3, four cards. The stable typed shape is one face-level `CardProgram` performing
`PutInOwnersLibrary(subject: Chosen(filter), placement: Top)` with a single one-permanent target
group, differing only in the printed target filter: land (Uproot), any permanent (Temporal
Spring), enchantment plus Cycling {2} (Aura Extraction), or artifact-or-enchantment disjunction
(Disempower). Shipped analogues: Fallow Earth's land placement Program, Time Ebb/Chronostutter's
creature placement, Banishment Decree's disjunctive branches, Riverwalk Technique's nonland
filter, and Beneath the Sands / Barkhide Mauler's Cycling {2} hand ability. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v167/revalidation.tsv` (all `PASS`). Uproot was a strict-ready scan row; Temporal
Spring, Aura Extraction and Disempower were near-miss rows whose sole unmatched printed line is a
different chosen-permanent target filter over the shipped placement Program.

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 891d5c5e-3d4d-4183-b9fd-ab694639d1c3 | Uproot | {3}{G} | Sorcery — Arcane | | Put target land on top of its owner's library. |
| 1d7a4e9c-b3c9-421e-b5f4-82d51d7d5125 | Temporal Spring | {1}{G}{U} | Sorcery | | Put target permanent on top of its owner's library. |
| 84100106-1f97-4859-aadd-a35796ee000f | Aura Extraction | {1}{W} | Instant | | Put target enchantment on top of its owner's library. / Cycling {2} |
| ff9f4bfe-1585-4eaa-943c-1e85ed79a820 | Disempower | {1}{W} | Instant | | Put target artifact or enchantment on top of its owner's library. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v167/families/q167-03-top-of-library-spells/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Uproot 0, Temporal Spring 0, Aura Extraction 1, Disempower 0.

## Rulings and rules

Governing CR concepts: CR 115.1a and 601.2c (one permanent target, chosen at cast), CR 400.3
(owner's zone receives the card), CR 608.2b (departed sole target fizzles the spell), CR 118.3
(cycling cost) and CR 702.29a-b (cycling is a hand-zone activated ability paid with `{2}` and
discarding this card to draw one card).

- **Aura Extraction 2008-10-01**: "Cycling is an activated ability. Effects that interact with
  activated abilities (such as Stifle or Rings of Brighthearth) will interact with cycling.
  Effects that interact with spells (such as Remove Soul or Faerie Tauntings) will not."
  **EXERCISED** by
  `q167_canary_hardest_aura_extraction_cycles_and_puts_enchantment_on_top`: cycling leaves the
  spell-cast count unchanged, puts exactly one activated ability on the stack, discards the card
  as a cost, draws exactly one card, and spends exactly `{2}`.
- **Uproot**: no pinned ruling. **EXERCISED** by
  `q167_canary_simplest_uproot_puts_target_land_on_top`,
  `q167_uproot_rejects_nonlands_and_aura_extraction_handles_its_paths` and
  `q167_top_library_spells_use_owner_library_and_fizzle_departed_targets` (land-only target, own
  and opponent owner library, departed target fizzle).
- **Temporal Spring**: no pinned ruling. **EXERCISED** by
  `q167_temporal_spring_puts_any_permanent_on_top_and_rejects_nonpermanents` (artifact, creature,
  enchantment and land targets; player target rejected) and the stale-target cohort test.
- **Disempower**: no pinned ruling. **EXERCISED** by
  `q167_disempower_puts_artifact_or_enchantment_on_top_and_rejects_others` (both accepted
  branches; creature and land rejected) and the stale-target cohort test.
- **Aura Extraction non-cycling paths**: **EXERCISED** by
  `q167_uproot_rejects_nonlands_and_aura_extraction_handles_its_paths` (artifact/creature/land
  target rejection, unpaid cycling rejection, cycling unavailable from the graveyard) and the
  stale-target cohort test.

## The stable typed shape

All four use `spell_program: Some((body: (steps: [Perform(PutInOwnersLibrary(subject: Chosen(filter),
placement: Top))]), target_bindings: [Subject -> group 0]))` and one targeting group `(min: 1,
max: 1, effect_indices: [])`.

1. **Uproot**: `types: ["Sorcery", "Arcane"]`; filter `AnyPermanent` + `permanent_types: [Land]`.
2. **Temporal Spring**: `types: ["Sorcery"]`; filter `AnyPermanent`.
3. **Aura Extraction**: `types: ["Instant"]`; filter `AnyPermanent` + `permanent_types:
   [Enchantment]`; one hand-zone activated ability `source_zone: Hand`, `costs: [Mana("{2}"),
   DiscardSelf]`, `effect: [Draw(count: 1)]`.
4. **Disempower**: `types: ["Instant"]`; filter `any_of: [AnyPermanent+Artifact,
   AnyPermanent+Enchantment]`.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Uproot | Fallow Earth | `{3}{G}` Arcane sorcery instead of `{2}{G}`; same land target and Top placement |
| Temporal Spring | Fallow Earth / Time Ebb | `{1}{G}{U}` sorcery; target any permanent instead of land/creature |
| Aura Extraction | Fallow Earth + Beneath the Sands Cycling {2} | `{1}{W}` instant; enchantment filter; no search/draw spell payload; adds cycling |
| Disempower | Banishment Decree + Fallow Earth | `{1}{W}` instant; only artifact and enchantment disjunction branches |

## Canaries and tests

- Simplest canary: **Uproot** — exact `{3}{G}`, target opponent land to owner's library top.
- Hardest canary: **Aura Extraction** — enchantment placement plus the hand-zone Cycling {2}
  activated ability and pinned 2008-10-01 ruling.
- Remaining cards: **Temporal Spring** (all four permanent card types, player target rejected)
  and **Disempower** (artifact/enchantment branches accepted, creature/land rejected); cohort
  tests cover owner library scope, stale targets, Uproot illegal targets, and Aura Extraction's
  illegal-target/unpaid/non-hand cycling paths.
- `scenario q167_batch_a::q167_canary_simplest_uproot_puts_target_land_on_top`
- `scenario q167_batch_a::q167_canary_hardest_aura_extraction_cycles_and_puts_enchantment_on_top`
- `scenario q167_batch_a::q167_temporal_spring_puts_any_permanent_on_top_and_rejects_nonpermanents`
- `scenario q167_batch_a::q167_disempower_puts_artifact_or_enchantment_on_top_and_rejects_others`
- `scenario q167_batch_a::q167_top_library_spells_use_owner_library_and_fizzle_departed_targets`
- `scenario q167_batch_a::q167_uproot_rejects_nonlands_and_aura_extraction_handles_its_paths`
- `mechanic_registry::q167_batch_a::q167_top_library_spells_match_printed_shape`
- `mechanic_registry::q167_batch_a::q167_batch_identities_match_the_pinned_bulk`
- `mechanic_registry::q167_batch_a::q167_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Simplest canaries red 0/3 (`q167-red-simplest-canaries.log`), green 3/3
  (`q167-green-simplest-canaries.log`).
- Hardest canaries red 0/3 (`q167-red-hardest-canaries.log`), green 3/3
  (`q167-green-hardest-canaries.log`).
- Remaining increment red (`q167-red-remaining.log`) then final dense scenario suite green
  **16/16** (`q167-green-scenario.log`); registry **5/5** (`q167-green-registry.log`).
- Metadata Refresh once (`metadata-refresh.log`): 11 fingerprint rows and 11 checklist flips
  (6,839 -> 6,850); no unrelated fingerprint, fragment or checklist drift.
- Preparation (`evidence-preparation.log`): PASS across all workspace formatting checks,
  canonical card IDs, card conformance baseline, all 21 exact focused tests, authoring lint with
  `-D warnings`, and 4,467 direct-RON review maps with executable test references; presentation
  audit PASS `problems: 0` (`presentation-audit.log`) and `git diff --check` PASS.

## Presentation, privacy, targets and choices

Uproot, Temporal Spring and Disempower map line 1 to their placement Program and targeting group;
Aura Extraction maps line 1 to the same Program/targeting and line 2 to its hand-zone cycling
activated ability. No tokens, no quoted ability fragments, no hidden-information choices beyond
the public hand-to-graveyard cycling discard and ordinary public library-top placement. No
network or client surface changed; manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 115.1a, 601.2c, 400.3, 608.2b, 118.3 and
702.29a-b. No production engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q167-03-top-of-library-spells`, SHA-256
`307aa3e46ee205bad8784c9f78f959103caf50eede5927e319711f4cde519b26`): **CHANGES REQUIRED**.
The definitions, maps, registry identities/fingerprints and scope were confirmed sound, but the
Aura Extraction graveyard-cycling rejection test ran with an empty mana pool after the prior hand
cycle, so `is_err()` did not distinguish the source-zone restriction from inability to pay `{2}`.
Fixed by funding `{2}` again before the graveyard attempt and asserting the pool is unchanged, and
by strengthening the canary to assert the card is discarded as a cost before the cycling ability
resolves. Focused scenario suite rerun green 16/16 (`q167-green-scenario.log`,
`q167-delta-green-aura.log`); preparation rerun PASS exit 0 (`evidence-preparation.log`, 21 exact
tests, lint, metadata validation and 4,467 review maps).

Delta review (frozen bundle `delta-review-bundle-q167-03-top-of-library-spells`, SHA-256
`e399dd0029a293128c9a9477e3d27056ad6cdff9d001bd1505235749d9bfe186`): **APPROVED for reviewed
semantics**, no blocking defects and no missing evidence; the funded graveyard attempt and
pre-resolution discard-as-cost assertion were verified. Optional nit (non-blocking, not required):
could explicitly assert the funded pool equals `(0, 0, 0, 0, 0, 2)`.

Batch gate `verify-92106ef4-44b8-458a-a9d7-2ef3c22e7d90` PASS exit 0 via `build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering `q167-01-discard-cost-spells`..`q167-03-top-of-library-spells` (11 cards): CardData, the dependency boundary, every package format check, all-target Clippy and the full Rust suite. **13,938 passed / 0 failed / 1 ignored across 21 suites** (the 13,917 baseline plus 21 new q167 tests: 16 scenario, 5 registry). No production engine, protobuf, relay or client change. Product commit `654cec128`; remote `origin/card-campaign` matched `654cec12871a32dab7d73e32e1eee6b3b8f7de11` after the push (the delivery-record commit follows on the same branch). Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity surface changed.
