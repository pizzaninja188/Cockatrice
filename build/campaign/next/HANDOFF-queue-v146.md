# Handoff after queue-v146 (two families, six cards; one family blocked)

## Result

Two ready families, six cards, delivered on `card-campaign`:

- `q146-01-artifact-count-cda` — Brotherhood Vertibird, Cephalopod Sentry, Filigree Attendant (3)
- `q146-03-aura-permanent-lock` — Coma Veil, Ice Over, Malfunction (3)

Product commit `f759754a07db1b58dda708124084b25caa7ebd7e`; `origin/card-campaign` matched that SHA
after the product push. The delivery-record commit follows with `status.tsv`, the family records,
`blocked.tsv` and this handoff. No engine, protobuf, relay or client file changed.

Family `q146-02-graveyard-spell-cda` was ejected before admission: Enigma Drake, Haughty Djinn and
Spellheart Chimera are recorded in `blocked.tsv` under issue #555.

## Batch gate

`verify-865ba493-7516-4c33-864a-2e2bc3a6964c` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree
(`-Side Rust -CardData -OracleBulk oracle-cards.jsonl.gz
-CardsXml build/campaign/source/cards-validation.xml`). **13,498 tests passed, 0 failed, 1 ignored
across 21 suites.** The gate included CardData, the dependency boundary, every package format
check, all-target Clippy and the full Rust suite.

## Review

Round 1 on three frozen bundles (one reviewer per family, dispatched together):

| Family | Bundle | SHA-256 | Verdict |
|---|---|---|---|
| q146-01 | `review-bundle-q146-01-artifact-count-cda` | `7493454ddf70a80e514a32252dc607c30052981680caf91e32caa44d64f8a065` | APPROVED (evidence fixes required) |
| q146-02 | `review-bundle-q146-02-graveyard-spell-cda` | `7208f063dc1f06337ed908a8211a96c02f103dae25abe54e294aee9d4cc206a2` | APPROVED (evidence fixes required; later ejected by the gate) |
| q146-03 | `review-bundle-q146-03-aura-permanent-lock` | `9c63d439c7b00ddc9c6d662ab6f3a312ee7a9ad0e7831005f70526fd5ff90a28` | CHANGES REQUIRED (vacuous untap fixture) |

Round 1 fixes:

- Family 01: pinned the exact Crew 2 `TapPermanents` cost and the payer-tap/reject/aggregate
  behavior; recaptured the format log.
- Family 02: added the split-card single-count and outside-battlefield checks (later removed with
  the family); corrected analogue citations and the reduced-cost comment.
- Family 03: the shared fixture now pre-taps an own artifact and advances to that controller's next
  upkeep before asserting the lock; added land-target rejection, other-untap-effect and
  stale-target tests.

Round 2 delta review on the final bundles:

| Family | Final bundle | SHA-256 | Verdict |
|---|---|---|---|
| q146-01 | `review-bundle-q146-01-artifact-count-cda-final` | `68a6cbb7533d723d22bc78c7472d0648ea653669f16ca7cca1186a3acaa59ad8` | APPROVED |
| q146-03 | `review-bundle-q146-03-aura-permanent-lock-final` | `03266768304f3009f6c6b2e1798beb9185bee3ea0d9717e3119a6337685920a8` | APPROVED |

No blocking delta defect remained. Optional polish (stronger outside-zone probes for the ejected
family, a self-describing format log, extra stale-target assertions) was deferred.

## Why family 02 was blocked

The intended shape was `CountScaledPowerToughness` over `Cohort::Graveyard { owners: Controller,
filter: instant-or-sorcery }` with `CohortAggregate::Count`. The engine's `graveyard_cohort_members`
applies the card filter through `zone_card_matches_filter`, which calls
`zone_card_characteristics` for each graveyard card. For the source itself, that re-enters the same
CDA and recurses without bound.

Reproduction: `cargo test -p tricerules-core --lib
issue_546_derived_graveyard_characteristics_match_printed_data_for_every_card` aborts with a stack
overflow while any of the three definitions is registered; removing all three makes the
whole-corpus test pass. The focused battlefield scenarios passed because the source was not in the
graveyard there, but the card rulings require the CDA in every zone. Engine changes are out of
scope, so the whole family was ejected. Issue: #555. `blocked.tsv` records the three Oracle IDs.

## Evidence

- Red on each delivered family's simplest canary with its card absent:
  `MissingCard("filigree_attendant")` and `MissingCard("ice_over")`, exit 101
  (`build/campaign/queue-v146/evidence/q146-canary-red.log`).
- Focused green on the delivered scope: scenario **9/9**, registry **4/4**
  (`q146-scenario-green.log`, `q146-registry-green.log`).
- Preflight: format check, focused Clippy, direct-RON/map evidence, metadata Check and
  `git diff --check` all exit 0 (`q146-fmt.log`, `q146-clippy.log`, `q146-map-evidence.log`,
  `q146-metadata-check.log`, `q146-diff-check.log`).
- Metadata Refresh added exactly 6 fingerprint rows and 6 checklist flips; the two later Refresh
  runs removed the three blocked family rows and left only the delivered six.
- Final gate summary: `build/verification-logs/verify-865ba493-7516-4c33-864a-2e2bc3a6964c/`.
- Queue selection, revalidation, sources/rulings, review bundles and evidence under
  `build/campaign/queue-v146/`; family records under `build/campaign/families/q146-*`.

## Shared test change

The only shared-test expectation changed outside the new q146 modules is
`tricerules-cards/tests/issue_429_aura_restriction.rs`: Malfunction was removed from the list of
Aura identities that "still print unsupported clauses" because it is now implemented. No other
existing expectation changed. The two new module registrations are
`tricerules-core/tests/scenario.rs` and `tricerules-cards/tests/suites/mechanic_registry.rs`.

## Blocked

Three new rows in `blocked.tsv`, one capability issue (#555), no partial admission. Existing rows
were left unchanged.

## State to resume from

- Queue-v146 is exhausted for ready work. The next session expands queue-v147 from the
  delivery-record head.
- The v146 read-only helpers are under `build/campaign/queue-v146/`; copy them to queue-v147 and
  update the queue path.
- Reuse the focused and gate evidence on unchanged content. If issue #555 is fixed by master,
  re-check the three blocked IDs and re-admit the family only after the whole-corpus graveyard test
  and a fresh focused scenario pass.
- Remaining ready shapes observed but not selected: artifact/creature/oracle count variants,
  first-strike-while-attacking, equipment-count pump, and the near-ready keyword cohorts that still
  lack typed support.

## Notes

- No proto, relay or client changes were needed; manual/GUI acceptance is **N/A**.
- The product commit is the authoritative delivered content; the batch gate ran before the commit
  on the same bytes.
- Review bundles are inspection snapshots. The final gate ran after the evidence-only fixes and
  after the blocked family was removed; `git status` is clean apart from ignored build records.
