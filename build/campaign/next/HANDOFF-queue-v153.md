# Handoff after queue-v153 (two families, eight cards)

## Result

Two ready families, eight cards, delivered on `card-campaign`:

- `q153-01-adventure-abilities` — Frolicking Familiar // Blow Off Steam, Giant Killer // Chop Down,
  Merchant of the Vale // Haggle, Shrouded Shepherd // Cleave Shadows, Tempest Hart // Scan the
  Clouds (5).
- `q153-02-split-remainder` — Collision // Colossus, Integrity // Intervention, Said // Done (3).

Product commit `1e5e044c4b4ab582dd9e5ea1ff644f614c86f6b6`; `origin/card-campaign` matched that SHA
after the product push. The delivery-record commit follows with `status.tsv`, `blocked.tsv` and the
family records. No engine, protobuf, relay or client file changed.

A third prepared family, `q153-03-prepare-inset-spells` (5 cards), was implemented and
focused-green, then ejected before delivery: the authoring review-map validator rejects Scryfall
`layout: "prepare"` because `source_layout` in `tricerules-cards/src/authoring/review.rs` has no
`prepare` arm. Issue **#557** records the gap; its five Oracle IDs are in `blocked.tsv`, and the
unverified RONs/tests/maps/generator are preserved under
`build/campaign/next/q153-prepare-spells-staging/`.

## Batch gate

`verify-2b9b3705-34cf-4e75-8c0a-df9c0530c672` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the product tree (`-Side Rust -CardData
-OracleBulk oracle-cards.jsonl.gz -CardsXml build/campaign/source/cards-validation.xml`).
**13,652 tests passed, 0 failed, 1 ignored across 21 suites.** The gate included CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.

## Review

Round 1 on two frozen bundles:

- `q153-01-adventure-abilities` bundle `c3a22401…` — **NOT APPROVED** for required-evidence gaps,
  no card-semantic defect: trigger filters/caster scope, Merchant's unfiltered discard cost, and
  Shrouded Shepherd's "you control" target were only indirectly asserted. Registry tests now pin
  `caster: Controller`, `CardTypeFilter::InstantOrSorcery`, `min_mana_value: 5`,
  `AbilityCost::Discard` and `TargetController::You`; scenarios add creature/opponent-instant
  controls for Frolicking Familiar, a mana-value-4 and an opponent-cast control for Tempest Hart, a
  noncreature discard for Merchant, and an opponent-creature target rejection.
- `q153-02-split-remainder` bundle `0154a14a…` — **NOT APPROVED** for one evidence gap: Done's
  untargeted control creature started untapped, so "only the chosen creatures skip" was vacuous.
  The control is now tapped before the untap step and the skip set is asserted to hold exactly the
  two chosen incarnations. Map symbol label fixed; Said now pins its opponent-graveyard rejection.

Round 2 deltas:

- `q153-01-adventure-abilities` delta `13849d26…` — **NOT APPROVED** only for evidence/manifest
  problems (the final hand-zone assertion postdated the cited green run; the post-fix logs were not
  in the manifest). Accepted as delta corrections without a third round under the campaign's
  evidence-only rule: focused scenario/registry greens were rerun on the final bytes and both logs
  are in the final bundle.
- `q153-02-split-remainder` delta `52b74341…` — **APPROVED**.

Final post-record bundles:

- `review-bundle-q153-01-adventure-abilities-final` — `2975da385c439b9aa5d63c21232ec07119adfa806973d9838d80803ff65570b3`
- `review-bundle-q153-02-split-remainder-final` — `d37a00af12fcb6357e188382c6cf35f7a1e70da9302884036b5987b4cb527e5c`

## Evidence

- Adventure red/green: `evidence/q153-red-adventure-simplest.log`,
  `q153-red-adventure-hardest.log`, `q153-green-adventure-simplest.log`,
  `q153-green-adventure-hardest.log`, `q153-adventure-family-green.log`,
  `q153-adventure-registry-green.log`.
- Split red/green: `q153-red-split-simplest.log`, `q153-red-split-hardest.log`,
  `q153-green-split-simplest.log`, `q153-green-split-hardest.log`, `q153-split-family-green.log`,
  `q153-split-registry-green.log`.
- Post-ejection and post-review-fix greens: `q153-family-green-after-ejection.log`,
  `q153-registry-green-after-ejection.log`, `q153-family-green-review-fixes.log` (7/7),
  `q153-registry-green-review-fixes.log` (4/4).
- Map evidence `q153-map-evidence.log` and `q153-diff-check.log`; preparation batch
  `prepare-card-batch-477befa9-f49c-46ba-9ef1-1964982559ba` exit 0 (format, canonical IDs,
  conformance, 11 exact focused tests, Clippy, map evidence).
- Metadata Refresh `card-data-4e412f51-594d-49a8-a916-482b26a51054` added 16 fingerprint rows (two
  per card) and eight checklist flips; implemented count 6,696 → 6,704. No unrelated drift.

## Semantic notes worth carrying forward

- **Adventure** is CR 716 (716.1-716.3) under the November 6, 2026 rules; 715 is Saga Cards and 717
  is Class Cards. Older shipped Adventure comments still use the superseded 715 numbering.
- **Split** faces are independently castable; ordinary hybrid pips (`{R/W}`, `{1}{R/G}`) are paid
  directly from the pool and do **not** use `FlexPipPayment` (that path is Phyrexian-only).
- **Preparation** is CR 723 and the engine path works (issue #180); only the review-map
  `source_layout` mapping for the bulk string `prepare` is missing (#557). Note that the module doc
  in `engine/preparation.rs` still says CR 722 (now Station Cards) — a stale comment, not a
  behavior change.
- Shop for MV-boundary controls by exact mana value; `Divination` is MV 3, `Hoverguard Observer`
  MV 4, `Jace's Ingenuity` MV 5.

## Blocked

Five prepare cards added to `blocked.tsv` under issue **#557**. No other new blocker. Existing rows
were left unchanged; issue #555 is closed upstream but its rows were not rechecked because this run
did not rebase or merge master.

## State to resume from

- Queue-v153 is exhausted after this delivery. The next session expands queue-v154 from this
  delivery-record head.
- Remaining ready pool: the Young Blue Dragon // Young Red Dragon pair (keyword-only Adventure
  fronts, two cards), the three other prepare candidates (same #557 gap), and the previously
  identified 1–2 card normal-layout remnants (Crucible of Worlds/Ramunap Excavator, Ground
  Assault/Stonefury, Twiddle/Jolt, Wandering Eye/Revelation, Scavenged Blade/Skyclave Pick-Axe,
  storage/depletion land tails). No coherent ready family of three or more cards remains without a
  typed contract, a presentation fix or the #557 mapping.
- Reuse final-byte scenario/registry/gate evidence; only new content or environment changes need
  reruns.

## Notes

- No proto, relay or client changes were needed; manual/GUI acceptance is **N/A**.
- The product commit is authoritative delivered content; the gate ran after that commit and before
  the delivery-record commit.
- Review bundles are inspection snapshots. Final bundle hashes differ from the reviewed hashes only
  by the accepted evidence/attribution corrections, the rerun logs and the final gate-adjacent
  record text; no card definition or card-semantics expectation changed after the relevant review.
