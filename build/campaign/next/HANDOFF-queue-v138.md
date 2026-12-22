# Handoff after queue-v138 (three families, ten cards)

## Result

Three ready families, ten cards, delivered on `card-campaign`:

- `q138-01-delayed-draw-complements` — Flare, Force Void, Heal, Mystic Melting (4)
- `q138-02-sacrifice-counter` — Bloodflow Connoisseur, Carrion Feeder, Scarland Thrinax (3)
- `q138-03-equipment-trample` — Brawler's Plate, Meteoric Mace, Ramosian Greatsword (3)

Product commit `655d9700eb838e0215eb6565cc10c675ba7f4855`; `origin/card-campaign` matched that SHA
after the product push. The delivery-record commit follows with `status.tsv`, the three family
records, the blocked row and this handoff. No engine, protobuf, relay or client file changed.

## Batch gate

`verify-77954d72-a029-4b01-aa17-85396914fe42` PASS exit 0 via `build/campaign/run-final-gate.sh`
on the reviewed ten-card tree (`-Side Rust -CardData -OracleBulk oracle-cards.jsonl.gz
-CardsXml build/campaign/source/cards-validation.xml`). **13,345 tests passed, 0 failed, 1 ignored
across 21 suites.** The gate included CardData, the dependency boundary, every package format
check, all-target Clippy and the full Rust suite. The +26 tests over queue-v137 are the 21 scenario
and 5 registry tests in this batch.

## Review

Round 1 on three frozen bundles (one reviewer per family, dispatched together): family 02 and
family 03 **APPROVED**, no blocking defects. Family 01 was **CHANGES REQUIRED** on Bone Harvest:
the 2004-10-04 ruling reveals which cards go on top but not their order, while
`MoveGraveyardCards(destination: LibraryTop)` iterates the public target list in order with a
public per-card move log. Bone Harvest was ejected to the coherent four-card remainder and recorded
in `blocked.tsv` under issue #553. Round 2 delta review of `review-bundle-q138-01-delta`, bundle
SHA-256 `c50685ef2a18853e2e2cc3e45250a78de188748d09670000584e2e2bbd35d2d9`: **APPROVED**, no
blocking defects. Accepted evidence/wording nits fixed without another review: stale Bone Harvest
mentions in the two test-module headers, an imprecise preparation-evidence pointer in the family
record, and the earlier review's test-strength nits recorded in the family records.

Bundle hashes:

| Family | Round 1 bundle | SHA-256 |
|---|---|---|
| q138-01 | `review-bundle-q138-01-delayed-draw-complements` | `9b5e00de43db880bf682978322c393086501fe3ea4fb000a2fb39800098cadfa` |
| q138-02 | `review-bundle-q138-02-sacrifice-counter` | `bc2e7a3b0020be9ccfe40c90386111f37647887f545128ed4be089c692f2d858` |
| q138-03 | `review-bundle-q138-03-equipment-trample` | `f59f7684746687c3560b642a87852255242d96cca785a51dc483713148fe6473` |
| q138-01 delta | `review-bundle-q138-01-delta` | `c50685ef2a18853e2e2cc3e45250a78de188748d09670000584e2e2bbd35d2d9` |

## Evidence

- Red on the family RONs absent: every canary/replication run fails at `MissingCard(...)` or the
  missing activated/static shape; the log still contains the later-ejected Bone Harvest cases
  (`build/campaign/queue-v138/evidence/q138-red.log`).
- Final green after the ejection: scenario **21/21** (`q138-scenario-green.log`); registry **5/5**
  (`q138-registry-green.log`).
- Canaries on the final bytes: Flare, Force Void, Heal, Mystic Melting, Bloodflow Connoisseur,
  Carrion Feeder, Brawler's Plate, Meteoric Mace and Ramosian Greatsword; self-identifying logs
  under `build/campaign/queue-v138/evidence/`.
- Post-ejection preparation (formatting, canonical IDs, conformance, 26 exact scenarios/tests,
  authoring lint, all-map batch and metadata Refresh):
  `build/verification-logs/prepare-card-batch-bbe8385c-8bfa-4c76-9616-ba123723a2f1/`.
- Review maps validated by `check-card-evidence.ps1 -Preparation`
  (`build/verification-logs/card-evidence-b2266723-792e-46d0-a757-af376b4c249a/`).
- Metadata: exactly ten fingerprint rows and ten checklist flips after the ejection
  (`build/verification-logs/card-data-95df09b3-fc66-4dec-86ad-5cb815315cc3/`); the earlier
  eleven-card runs were `card-data-4884e06d-...` and `card-data-84929222-...`.
- Queue selection, revalidation, source/rulings, review bundles and evidence under
  `build/campaign/queue-v138/`; family records under `build/campaign/families/q138-*`.

## Shared test change

The only shared-file changes are two test-module registrations:
`tricerules-core/tests/scenario.rs` adds `q138_batch_a`, and
`tricerules-cards/tests/suites/mechanic_registry.rs` adds the same module. No existing shared test
changed expectations. The expected metadata Refresh output changed `tricerules/CARDS.md` (10 flips)
and `oracle_fingerprints.tsv` (10 rows).

## Blocked

One new blocker this run: Bone Harvest (`0cc38d20-5ae8-413a-9f26-ff13cd92f24c`) needs a
controller-only hidden ordering choice for a multi-card graveyard-to-library-top move; the shipped
primitive's public target order and per-card log expose the order. Recorded in `blocked.tsv` under
issue #553. `blocked.tsv` still carries #515, #518-#525, #529, #530, #532, #540, #551 and #552; no
engine implementation was attempted.

Notable queue-selection ejections: protection from a subtype/monocolored remains unrepresentable;
the ETB untap and target-player discard-two cohorts are below the minimum band; the two-target
modification trio has two different target cardinalities; the ETB "look at the top four" partition
prompt does not present the printed action; single-target self-damage equal to power still has no
typed single-target self-source binding.

## State to resume from

- Queue-v138 is exhausted. The next session expands queue-v139 from the delivery-record head.
- The strict ready pool was 62 Commander-legal cards at expansion time; after these ten entered the
  registry it is 52 (Bone Harvest remains unimplemented and blocked). The exact-shape scans still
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
- Review bundles r1/final are inspection snapshots; the final gate ran after the ejection and the
  accepted evidence-only corrections.
- `git status` is clean apart from ignored `build/` records.
