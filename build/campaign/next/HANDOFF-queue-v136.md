# Handoff after queue-v136 (three families, fourteen cards)

## Result

Three ready families, fourteen cards, delivered on `card-campaign`:

- `q136-01-etb-return-permanent` — Dream Stalker, Emancipation Angel, Kor Skyfisher (3)
- `q136-02-aura-return` — Rancor, Brilliant Halo, Aspect of Mongoose, Despondency,
  Fiery Mantle, Launch (6)
- `q136-03-next-upkeep-draw` — Blessed Wine, Feral Instinct, Fevered Strength,
  Swift Maneuver, Updraft (5)

Product commit `0fe15a57b3d62accba0dc6277eb4b1cf0b0aea48`; `origin/card-campaign` matched that
SHA after the product push. The delivery-record commit follows with `status.tsv`, the three family
records and this handoff. No engine, protobuf, relay or client file changed.

## Batch gate

`verify-6acf61da-9d7a-493f-845d-a2238b561800` PASS exit 0 via `build/campaign/run-final-gate.sh`
on the reviewed fourteen-card tree (`-Side Rust -CardData -OracleBulk oracle-cards.jsonl.gz
-CardsXml build/campaign/source/cards-validation.xml`). **13,301 tests passed, 0 failed, 1 ignored
across 21 suites.** The gate included CardData, the dependency boundary, every package format
check, all-target Clippy and the full Rust suite. The +19 tests over queue-v135 are the 14 scenario
and 5 registry tests in this batch.

## Review

Round 1 on frozen bundle `review-bundle-r1`, bundle SHA-256
`3592a17c364c77921a389724b34152c4ff798385e88bda58abce5bb5a308cd77` (three reviewers, one per
family, dispatched together):

- family 01: approved semantics, one evidence gap (chosen-object identity was not distinguished
  from the first candidate);
- family 02: changes required, evidence-only (Fiery Mantle's return effect and exact `{R}` cost
  unasserted, Rancor's pinned fizzle ruling unexercised, Fiery Mantle map overclaimed coverage);
- family 03: approved, no blocking defects.

Round 2 delta review on `review-bundle-final`, bundle SHA-256
`8d05058a7587963f1a11f63d7da2edf0cba718586acea17abf022d7aa617436e`: **families 01 and 02
APPROVED**, no blocking defects. Fixes: Skyfisher now enters before the Relic and the later Relic is
chosen while asserting the Skyfisher remains; the registry asserts Fiery Mantle's `{R}` cost and
full self-return effect; the return scenario adds Fiery Mantle; a Rancor fizzle scenario removes the
target before resolution and asserts no return; the maps were narrowed. Accepted evidence-only nits
after round 2, fixed without another review: Fiery Mantle map wording, missing Shroud/Flying map
references, and self-identifying red/green/canary log headers. Family 03 needed no delta review
(record wording and self-identifying logs only).

## Evidence

- Red on the final test bytes with the fourteen RONs absent: scenario **0 passed / 14 failed**;
  registry **1 passed / 4 failed** (the fingerprint-only test passes without RONs; every
  card-dependent test fails) (`build/campaign/queue-v136/evidence/q136-red-scenario.log`,
  `q136-red-registry.log`).
- Final green: scenario **14/14** (`q136-scenario-green.log`); registry **5/5**
  (`q136-registry-green.log`).
- Canaries on the final bytes: Dream Stalker, Kor Skyfisher, the static-Aura loop, Fiery Mantle,
  Blessed Wine and Swift Maneuver; six self-identifying logs under
  `build/campaign/queue-v136/evidence/*-canary-*.log`.
- Presentation audit: full `presentation-audit --check` exit 0, **0 unresolved or invalid nodes**
  (`build/verification-logs/20261211-183525-018-Offline-card-author.log`).
- Focused formatting, canonical IDs, conformance, authoring lint, exact tests, map batch and
  metadata refresh: `prepare-card-batch` exit 0
  (`build/verification-logs/prepare-card-batch-00f2f3ad-588b-43e7-b5a9-3a3793eaed65/`).
- Review maps: all fourteen maps and their executable test references validated by
  `check-card-evidence.ps1 -Preparation`
  (`build/verification-logs/card-evidence-74f1b271-8546-4b34-ae01-ac563cd94b2b/`).
- Metadata: the first Refresh added exactly fourteen fingerprint rows and fourteen checklist flips,
  no unrelated drift (`build/verification-logs/card-data-0ea65705-9ef6-4050-a612-8a3824568059/`);
  the final prepare Refresh confirmed no further drift
  (`build/verification-logs/card-data-f94a0372-2728-43ed-b20e-7649e0672c39/`).
- Queue selection, revalidation, source/rulings, review bundles r1/final and evidence under
  `build/campaign/queue-v136/`; family records under `build/campaign/families/q136-*`.

## Shared test change

The only shared-file changes are two test-module registrations:
`tricerules-core/tests/scenario.rs` adds `q136_batch_a`, and
`tricerules-cards/tests/suites/mechanic_registry.rs` adds the same module. No existing shared test
changed expectations. The expected metadata Refresh output changed `tricerules/CARDS.md` (14 flips)
and `oracle_fingerprints.tsv` (14 rows).

## Blocked

No new blocker and no new issue this run. `blocked.tsv` is unchanged; #515, #518-#525, #529, #530,
#532, #540, #551 and #552 remain authoritative. No engine implementation was attempted.

Notable queue-selection ejections: ETB optional tap needs a reviewed optional-trigger target path;
ETB "look at the top four" has a `LibraryPartition` zero-destination prompt that does not present the
printed action; single-target self-damage equal to power has no typed single-target self-source
binding; protection from a subtype/monocolored remains unrepresentable. These are selection
deferrals, not new engine blockers.

## State to resume from

- Queue-v136 is exhausted. The next session expands queue-v137 from the delivery-record head.
- The strict ready pool was 57 Commander-legal cards at expansion time; after this batch the exact
  pool is mostly singles and pairs, so prepare the next batch from coherent near-ready shapes with
  shipped analogues.
- Remaining proven or near-proven cohorts include ETB optional tap (Leonin Snarecaster, Niblis of
  the Mist, Somnomancer), ETB/dies discard cohorts, and the still-deferred two-target modification
  trio.
- Reuse the final-byte scenario/registry/canary logs and the gate evidence; only new content or
  environment changes need reruns.

## Notes

- No proto, relay or client changes were needed; manual/GUI acceptance is **N/A**.
- The product commit is the authoritative delivered content; the batch gate ran on those bytes.
- Review bundles r1/final are inspection snapshots; the final gate ran after the accepted
  evidence-only corrections.
- `git status` is clean apart from ignored `build/` records.
