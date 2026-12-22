# Handoff after queue-v144 (three families, nine cards)

## Result

Three ready families, nine cards, delivered on `card-campaign`:

- `q144-01-power-threshold-block` — Brassclaw Orcs, Ironclaw Buzzardiers, Ironclaw Orcs (3)
- `q144-02-linked-exile-etb` — Alabaster Host Intercessor, Banisher Priest, Fairgrounds Warden (3)
- `q144-03-aura-shrink-strip` — Duskmourn's Domination, Fresh Start, Mystic Subdual (3)

Product commit `d6d1d5c6487ac2b37d0a70a40c1005d5f0e11dfa`; `origin/card-campaign` matched that SHA
after the product push. The delivery-record commit follows with `status.tsv`, the three family
records and this handoff. No engine, protobuf, relay or client file changed.

## Batch gate

`verify-d02e7591-778c-4d25-b1a2-ef71a854c31f` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree
(`-Side Rust -CardData -OracleBulk oracle-cards.jsonl.gz
-CardsXml build/campaign/source/cards-validation.xml`). **13,469 tests passed, 0 failed, 1 ignored
across 21 suites.** The gate included CardData, the dependency boundary, every package format
check, all-target Clippy and the full Rust suite. The +20 tests over queue-v143 are the 15 scenario
and 5 registry tests in this batch.

## Review

Round 1 on three frozen bundles (one reviewer per family, dispatched together):

| Family | Bundle | SHA-256 | Verdict |
|---|---|---|---|
| q144-01 | `review-bundle-q144-01-power-threshold-block` | `0985300b7212d90cd3a5b6f584f672cc0a706e7eb936c1c3af082a6cbbb648b7` | CHANGES REQUIRED |
| q144-02 | `review-bundle-q144-02-linked-exile-etb` | `93eb210b18e91bf57fe0e9e3080a7966dd4015adef215d98c85573ad24c63190` | APPROVED |
| q144-03 | `review-bundle-q144-03-aura-shrink-strip` | `065f86382d93fd2e9da5326286c361935a7fafc9554ff42917f8a59c9edda70e` | CHANGES REQUIRED |

Family 01's blocking findings were evidence gaps: the hardest canary did not re-check the
restriction after gaining flying, and the 2006-09-25 post-declaration half was untested. Family
03's blocking finding was also evidence: the registry test ignored the `AuraAttach` target and no
scenario rejected a non-creature target. Both were closed with actual-card assertions.

Round 2 delta review of the final bundles:

| Family | Delta bundle | SHA-256 | Verdict |
|---|---|---|---|
| q144-01 | `review-bundle-q144-01-power-threshold-block-final` | `497bb75aa408dc4a7f61fd6f242d776664d4b2ef672db15a8cd644b6bddf32a2` | APPROVED |
| q144-03 | `review-bundle-q144-03-aura-shrink-strip-final` | `ab4506a6e1284eaea9bc57a6f752b1d9dfad60141f02e7c5c3e5cc20d16aec35` | APPROVED |

No further review round. Accepted evidence-only nits were fixed afterwards (preflight summary added
to the final inspection bundles, CR 509.1b attribution, default `ObjectFilter` predicates asserted).
Final inspection bundle hashes after those evidence-only edits:
`5e261ae0bfcd3ef0f89fed43dab23333f343dfeb0359225b57d0ce5cb6c8044c` (01),
`f630a5a9b97d6d997a52b6c2fd6b6b1e2872e68dcb0f5265ceb15390460badbe` (02) and
`49a0f01fd34b64e082eca79260ae5b8c0ccd1dbb7d6f91d4851b52266d4dac2f` (03). Family 02 needed no
delta review for its comment/evidence-only corrections.

## Evidence

- Red on each family canary with its simplest card absent and the same test module covering the
  hardest card: `MissingCard("ironclaw_orcs")`, `MissingCard("banisher_priest")` and
  `MissingCard("fresh_start")`, exit 101
  (`build/campaign/queue-v144/evidence/q144-canary-red.log`).
- Final green: scenario **15/15** and registry **5/5**
  (`q144-scenario-green.log`, `q144-registry-green.log`).
- Preflight: formatting, focused Clippy on both test packages, direct-RON evidence check,
  metadata Check and `git diff --check` all exit 0
  (`q144-fmt.log`, `q144-clippy-core.log`, `q144-clippy-cards.log`, `metadata-check.log`,
  `q144-diff-check.log`, `q144-preflight-summary.log`).
- Metadata Refresh added exactly nine fingerprint rows and nine checklist flips
  (`build/verification-logs/card-data-3bd3bf5c-48ab-4e5d-aa45-66e48f856080/`).
- Queue selection, revalidation, sources/rulings, review bundles and evidence under
  `build/campaign/queue-v144/`; family records under `build/campaign/families/q144-*`.

## Semantic notes worth carrying forward

- `cant_block_creatures_matching: [(kind: Creature, power: Some(AtLeast(2)))]` is the typed
  prohibition shape; the check reads current derived power at block declaration and a later pump
  does not unblock (CR 509.1b; pinned 2006-09-25). `{R}: gains flying` does not lift the
  restriction.
- `WhenSelfEntersBattlefield` + `ExileUntilSourceLeaves(kind: Creature, controller: Opponent)`
  composes the delivered Hieromancer's Cage pair with Seal Away's explicit one-creature target
  group. The source-left-first and target-left-first paths are the pinned rulings; the returned
  card is a new object under its owner's control.
- `AuraAttach` + `AttachedModifier(delta_power: -N, remove_all_abilities: true)` is the Aura
  shrink/strip shape; `ControlsAttached` is the Mind Control layer-2 companion. The default
  `AuraAttach` target is creature/any-controller, now asserted. An ability gained after attachment
  is kept (pinned 2025-04-04).
- Plainscycling is the shipped hand-zone `Mana("{2}") + DiscardSelf` search for
  `required_subtypes: ["Plains"]` with `reveal: true`; the search choice is private and the shuffle
  is public.

## Blocked

No new blocker and no partial admission. `blocked.tsv` is unchanged. The strict ready pool has no
other exact-text cohort; two larger near-ready cohorts remain **ready and not blocked** for a
future queue:

- `CountScaledPowerToughness` count-scaling, 14 cards: 5 P/T = creatures you control, 5 power =
  creatures you control, 4 P/T = lands you control; shipped `Sturmgeist`/`Psychosis Crawler`
  (hand count), `Lumbering Worldwagon` (lands) and `BattlefieldCreatures` counts compose it.
- `cant_be_blocked_by` keyword-filter evasion, 9 cards: can't be blocked by flying (3), except by
  flying (3), except by flying or reach (3); shipped `cant_be_blocked_by` with power/color filters
  and shipped keyword filters compose it.

The protection-from-quality near-ready group is **not** authorable: `ProtectionQuality` is a
closed color/card-type vocabulary, so creature-subtype and monocolored/multicolored protection
would need a new contract. No card from it was selected or blocked.

## Shared test change

The only shared-file changes are two test-module registrations:
`tricerules-core/tests/scenario.rs` adds `q144_batch_a`, and
`tricerules-cards/tests/suites/mechanic_registry.rs` adds the same module. No existing shared test
changed expectations. The expected metadata Refresh output changed `tricerules/CARDS.md` (9 flips)
and `oracle_fingerprints.tsv` (9 rows).

## State to resume from

- Queue-v144 is exhausted. The next session expands queue-v145 from the delivery-record head.
- The v144 read-only helpers (`ready_pool.py`, `fullset_scan.py`, `near_ready.py`,
  `subset_cohorts.py`, `revalidate.py`, `freeze_bundle.py`) are under
  `build/campaign/queue-v144/`; copy them to queue-v145 and update the queue path.
- Reuse the final-byte scenario/registry/canary logs and the gate evidence; only new content or
  environment changes need reruns.

## Notes

- No proto, relay or client changes were needed; manual/GUI acceptance is **N/A**.
- The product commit is the authoritative delivered content; the batch gate ran before the commit
  on the same bytes.
- Review bundles are inspection snapshots; the final gate ran after the delta fixes.
  `git status` is clean apart from ignored `build/` records.
