# Handoff after queue-v137 (three families, nine cards)

## Result

Three ready families, nine cards, delivered on `card-campaign`:

- `q137-01-etb-optional-tap` — Leonin Snarecaster, Niblis of the Mist, Somnomancer (3)
- `q137-02-dies-opponent-discard` — Elvish Doomsayer, Noxious Toad, Screeching Buzzard (3)
- `q137-03-dies-mass-pump` — Death's-Head Buzzard, Havoc Demon, Plague Dogs (3)

Product commit `7eda18f7a52a5a9a3b14a077a524f4c73c30f4a1`; `origin/card-campaign` matched that
SHA after the product push. The delivery-record commit follows with `status.tsv`, the three family
records and this handoff. No engine, protobuf, relay or client file changed.

## Batch gate

`verify-ffe6986e-b98e-4961-9dfc-81c0f6270328` PASS exit 0 via `build/campaign/run-final-gate.sh`
on the reviewed nine-card tree (`-Side Rust -CardData -OracleBulk oracle-cards.jsonl.gz
-CardsXml build/campaign/source/cards-validation.xml`). **13,319 tests passed, 0 failed, 1 ignored
across 21 suites.** The gate included CardData, the dependency boundary, every package format
check, all-target Clippy and the full Rust suite. The +18 tests over queue-v136 are the 13 scenario
and 5 registry tests in this batch.

## Review

Round 1 on frozen bundle `review-bundle-r1`, bundle SHA-256
`d76baccbf218e4de1028ef7ed17c69bb7ffc1b429d5472cdc4c2b7f79dd795ec` (three reviewers, one per
family, dispatched together): **all three families APPROVED**, no blocking defects.

Accepted evidence/wording nits fixed without another review (verdicts under
`build/campaign/queue-v137/review/verdicts/`):

- family 01: added an actual-card already-tapped-target scenario, asserted the exact mana pool for
  Niblis and Somnomancer, deduplicated the Niblis map fixture; stale-target recheck stays on the
  shipped generic target-receipt path;
- family 02: "exact program" corrected to "exact shape", shape test now asserts no intervening-if
  clause and the fingerprint face-name field, red-log line drift recorded as historical (the
  frozen file's final-byte green logs are authoritative);
- family 03: Havoc Demon ruling summary now includes creatures that become creatures later,
  registry test asserts no intervening-if, no activated ability on the non-Plague-Dogs members, and
  the fingerprint face-name field.

The post-fix verification snapshot is `review-bundle-final`, bundle SHA-256
`f63e7a6f66058193c5c8cf59ec89bc3f676a625c014ea94ef5c82caacfb0ebbb`; it did not need another
review because only evidence and wording changed.

## Evidence

- Red on the family RONs absent: every canary/replication run fails at `MissingCard(...)`; registry
  red is the missing fingerprint row (`build/campaign/queue-v137/evidence/q137-*-red.log`).
- Final green: scenario **13/13** (`q137-scenario-green.log`); registry **5/5**
  (`q137-registry-green.log`).
- Canaries on the final bytes: Leonin Snarecaster, Somnomancer, Elvish Doomsayer, Screeching
  Buzzard, Death's-Head Buzzard and Plague Dogs; self-identifying logs under
  `build/campaign/queue-v137/evidence/`.
- Preparation (formatting, canonical IDs, conformance, 13 exact scenarios + 5 registry tests,
  authoring lint, map batch and metadata Refresh):
  `build/verification-logs/prepare-card-batch-9b93c5b3-b407-423a-b89c-4c7b5c04ebb4/`.
- Review maps validated by `check-card-evidence.ps1 -Preparation`
  (`build/verification-logs/card-evidence-8c4de803-e3d9-4981-809a-f0ca9668e430/`).
- Metadata: the first Refresh added exactly nine fingerprint rows and nine checklist flips, no
  unrelated drift (`build/verification-logs/card-data-109ce2ef-da63-4a05-a401-3e1862f4c427/`);
  the final preparation Refresh confirmed no further drift
  (`build/verification-logs/card-data-5df2b470-18be-492e-a6c9-d0011081c206/`).
- Queue selection, revalidation, source/rulings, review bundles and evidence under
  `build/campaign/queue-v137/`; family records under `build/campaign/families/q137-*`.

## Shared test change

The only shared-file changes are two test-module registrations:
`tricerules-core/tests/scenario.rs` adds `q137_batch_a`, and
`tricerules-cards/tests/suites/mechanic_registry.rs` adds the same module. No existing shared test
changed expectations. The expected metadata Refresh output changed `tricerules/CARDS.md` (9 flips)
and `oracle_fingerprints.tsv` (9 rows).

## Blocked

No new blocker and no new issue this run. `blocked.tsv` is unchanged; #515, #518-#525, #529, #530,
#532, #540, #551 and #552 remain authoritative. No engine implementation was attempted.

Notable queue-selection ejections: protection from a subtype/monocolored remains unrepresentable;
the ETB untap and target-player discard-two cohorts are below the minimum band; the two-target
modification trio has two different target cardinalities; the ETB "look at the top four" partition
prompt does not present the printed action; single-target self-damage equal to power still has no
typed single-target self-source binding.

## State to resume from

- Queue-v137 is exhausted. The next session expands queue-v138 from the delivery-record head.
- The strict ready pool was 62 Commander-legal cards at expansion time; the exact-shape scans still
  find no coherent 3+ group, so the next batch needs hand-checked near-ready shapes with shipped
  analogues.
- Proven remaining cohorts are mostly pairs or blocked groups. Recheck the ETB optional return
  pair, the ETB untap pair, and the "target player discards two cards" pair only if a third
  coherent member appears; otherwise expand the near-ready search.
- Reuse the final-byte scenario/registry/canary logs and the gate evidence; only new content or
  environment changes need reruns.

## Notes

- No proto, relay or client changes were needed; manual/GUI acceptance is **N/A**.
- The product commit is the authoritative delivered content; the batch gate ran on those bytes.
- Review bundles r1/final are inspection snapshots; the final gate ran after the accepted
  evidence-only corrections.
- `git status` is clean apart from ignored `build/` records.
