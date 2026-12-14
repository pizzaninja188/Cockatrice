# Handoff after queue-v155 batch 1 (one family, four cards)

## Result

One ready family, four cards, delivered on `card-campaign`:

- `q155-01-saga-token-compositions` — History of Benalia, The Birth of Meletis, Oath of the Grey
  Host, Origin of the Hulk (4).

Product commit `1efde1bff7756ee310e9628e40acf3d68de54103`; `origin/card-campaign` matched that SHA
after the product push. The delivery-record commit follows with `status.tsv`, `family.md` and this
handoff. No engine, protobuf, relay or client file changed.

## Batch gate

`verify-f5ff5cb2-7c06-4a74-8bdf-5b2b4b595d8c` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree (`-Side Rust -CardData
-OracleBulk oracle-cards.jsonl.gz -CardsXml build/campaign/source/cards-validation.xml`).
**13,665 tests passed, 0 failed, 1 ignored across 21 suites.** The gate included CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.

## Review

Round 1 used two independent read-only reviewers on frozen bundle
`review-bundle-q155-01-saga-token-compositions` (SHA-256 `ac968254…`):

- Reviewer A: **approved for reviewed semantics**, no blocking defect; required final-bytes red
  evidence and the missing diff-check log.
- Reviewer B: **changes required**, but only evidence/freeze-integrity, no rules defect; requested a
  History later-Knight test, a Birth reveal assertion, a Birth failed-search continuation, an
  Origin chapter-III target restriction, and Origin controller assertions. It also flagged that the
  live worktree had moved after the round-1 freeze.

Both confirmed the four card definitions and two token definitions are semantically correct.
Evidence-only corrections, no card-definition or existing-expectation change:

- reran the canary red on the final test bytes with all four definitions removed
  (`evidence/q155-red-scenario-final.log`);
- added `q155_saga_history_of_benalia_does_not_pump_a_later_knight` (Dub makes a Bear a Knight
  after the pump; it stays 4/4, not 6/5);
- asserted exactly one `CardsRevealed` event for the chosen Plains and none on a failed search, and
  extended the failed-search test through chapters II and III;
- added Origin chapter-III opponent-target rejection and registry controller assertions;
- regenerated `q155-diff-check.log` and corrected the metadata-refresh attribution;
- kept the Citizen's `colors: [Green, White]` printed order (colors are unordered).

Final post-correction bundle: `review-bundle-q155-01-saga-token-compositions-final`, SHA-256
`8f77c200f90fe41d875f66457dde24e4e124b69a01eae02e255449058571c2f1` (70 files, verified against
the worktree). No third review was requested under the evidence-only rule.

## Evidence

- Red/green: `build/campaign/queue-v155/evidence/q155-red-scenario-final.log`,
  `q155-green-scenario-simplest.log`, `q155-green-scenario-hardest.log`,
  `q155-scenario-family-green.log` (6/6), `q155-registry-family-green.log` (7/7).
- Preparation batch `prepare-card-batch-28110077-ff4f-4a9d-b1a1-d1e9f57a3edb`: formatting, canonical
  IDs, card conformance, all 13 exact focused tests, authoring lint and the four-map review batch
  PASS; logs under `evidence/prepare-batch/`.
- Metadata Refresh `card-data-0fb5a5f5-8af7-4e78-8e21-ce5951503736` added exactly four fingerprint
  rows and four checklist flips (6,704 → 6,708); no unrelated drift. The later preparation refresh
  was a no-op.
- `q155-all-target-clippy.log`, `q155-map-evidence.log`, `q155-canonical-ids.log`,
  `q155-card-conformance.log`, `q155-authoring-lint.log`, `q155-diff-check.log`.

## Semantic notes

- Current CR is 715 for Saga Cards (November 6, 2026). The engine module comment that says CR 714
  is stale; the checked-in RON comments cite 715.
- Saga chapter lines begin with presentation markers (`I — `, `I, II — `), so the v154 strict
  line-matching scans never admitted them. The v155 expansion matches chapter effects instead.
- History's combined `I, II` is one `SagaChapter(chapters: [1, 2])` trigger. The final chapter
  applies only to Knights controlled when it resolves; Dub's later type change does not receive it.
- Oath's chapter I uses `TargetedPlayer(group_index: 0, kind: OpponentPlayer)`; the controller gets
  one Food and only the chosen opponent gets the other. Chapter II drains each opponent, not the
  controller.
- The two new tokens (`wall_c_0_4_defender`, `citizen_gw_1_1`) are token data, not new rules
  contracts.
- Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity
  surface changed.

## Blocked

No new blocker. `blocked.tsv` is unchanged.

## State to resume from

Batch 2 is prepared read-only but **not implemented or delivered**:

- `build/campaign/next/q155-saga-repeated/` — Year of Hell, Summon: Choco/Mog, Summon: G.F. Ifrit;
  revalidation PASS; RON/map/test drafts, sources and rulings.
- `build/campaign/next/q155-saga-interactions/` — Binding the Old Gods, The Eldest Reborn, Summon:
  Primal Garuda; sources and rulings; RON/map/test drafts; revalidation still to run.
- `build/campaign/next/q155-batch2-plan.md` — combined batch plan (two reviewers, one gate).

The queue is **not exhausted**: batch 2 has six ready candidates. Batch 1 is complete; a new
session can start batch 2 from the current `card-campaign` head.
