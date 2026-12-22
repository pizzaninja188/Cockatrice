# Handoff after queue-v190 (three families, 11 cards)

## Result

Three ready families, 11 cards, delivered on `card-campaign`:

- `q190-01-graveyard-bottom-cycle` (3) — Junktroller; Reito Lantern; Reito Sentinel.
- `q190-02-artifact-self-sacrifice` (4) — Elixir of Vitality; Potion of Healing; Springjaw Trap;
  Sarcomite Myr.
- `q190-03-self-keyword-grant-creatures` (4) — Mantis Engine; Wall of Tanglecord; Searchlight
  Geist; Obscura Initiate.

Product commit `ce0be9e6b834af9f8a160c8f0d9828d16c13609b` (11 card definitions, 11 direct-RON
review maps, two new test modules and their existing harness registrations, 11 presentation
fingerprint rows, 11 checklist flips and generated implemented-count update 7156 -> 7167 full;
8 partial unchanged) was pushed to `origin/card-campaign`; `git ls-remote` verified the remote at
`ce0be9e6b834af9f8a160c8f0d9828d16c13609b`. This delivery-record commit follows on the same
branch. The session's three-family budget is reached, so this run stops here; no fourth family was
started. No context compaction occurred.

No production engine, protobuf, relay or client code changed. No shared conformance fixture or
shared semantic contract changed; the two new test modules were added to the existing scenario and
mechanic_registry harnesses. Manual/GUI acceptance is **N/A** for all three families (no new
interactive, networking, privacy or physical-identity surface beyond existing shared
casting/targeting/activation-payment/cost-rejection/keyword-display surfaces).

All mechanics reuse existing typed support:

- Graveyard-bottom cycle (3): all three use `MoveGraveyardCards(owner: AnyPlayer, destination:
  LibraryBottom)` with mandatory one-card graveyard targeting and printed costs (`{T}` on
  Junktroller, `{3}` on Reito Lantern and Reito Sentinel); Junktroller and Reito Sentinel print
  Defender and Reito Sentinel has the exact Drownyard Amalgam `MillTargetPlayer(3, AnyPlayer)`
  entry trigger. Scenarios cover exact cast costs/bodies/Defender, cross-player owner-library
  bottom destination, Junktroller tap lockout and unpaid tap on rejected targets, stale shared
  graveyard target moving once, underfunded `{3}` activation rejection, funded foreign-player
  activation with priority rejection, Reito Sentinel target-player mill of exactly three leaving
  the fourth on top with invalid-player rejection and short-library handling, and underfunded
  casts.
- Artifact self-sacrifice (4): Elixir of Vitality copies Charcoal Diamond's `EntersTapped` plus
  Sunbeam Spellbomb's sacrifice-self life gains (4/8); Potion of Healing copies Energy Refractor's
  entry draw plus Tinker's Tote's `{W}` sacrifice-self 3-life activation; Springjaw Trap copies
  Aeolipile's `{4}, {T}, SacrificeSelf` 3-damage any-target activation with printed Flash;
  Sarcomite Myr copies Dukhara Peafowl's `{2}` self flying grant and Brass Secretary's `{2}`,
  sacrifice-self draw, with its pinned 2007-05-01 ruling (artifact creature, blue from mana cost)
  dispositioned. Scenarios cover exact printed costs/bodies/colors, enters tapped, entry draw,
  Flash cast during the opponent's main phase, player and creature damage targets, flying until
  cleanup, sacrifice-draw count, and atomic rejection of underfunded/wrong-color/missing/illegal
  target/funded foreign-controller activations preserving pools, zones, hands/libraries/
  graveyards, life totals and stack.
- Self-keyword-grant creatures (4): Mantis Engine copies two independent `{2}` self grants
  (flying and first strike); Wall of Tanglecord copies Defender plus `{G}` self reach; Searchlight
  Geist copies Flying plus `{3}{B}` self deathtouch; Obscura Initiate copies Flying plus
  `{1}{W/B}` self lifelink with white or black hybrid payment and W/U/B color identity. Scenarios
  cover exact cast costs/bodies/types/colors, printed keywords, self-only grants leaving other
  creatures unaffected, cleanup expiry, white and black hybrid payment, and atomic rejection of
  underfunded/colorless/wrong-color/foreign activations.

## Queue expansion and revalidation

Queue-v189 was already delivered at the starting head. A fresh read-only revalidation of remaining
pinned Commander-legal normal-layout candidates against live state (`revalidate.py`,
`revalidation.tsv` all 11 `PASS`) selected these three cohorts and wrote them to
`build/campaign/queue-v190/` (`selection.md`, `cards.tsv`, exact source JSON and pinned-ruling
snapshots under `families/<family>/`). Pinned inputs unchanged: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` (36,104 XML cards) and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ten cards have empty
pinned-ruling snapshots; Sarcomite Myr has its one pinned 2007-05-01 ruling. No previously blocked
Oracle ID was retried; `blocked.tsv` is unchanged and no new blocker or issue was created.

## Gates and delivery records

The combined batch gate ran via `build/campaign/run-final-gate.sh` (full Rust + CardData) on the
unchanged committed tree `ce0be9e6b834af9f8a160c8f0d9828d16c13609b`:

- Passing combined gate `verify-04c84ca4-3b0d-4c52-a597-0509f9df503f` PASS exit 0:
  `evidence/gate-batch-v190.log` / `.exit`, summary
  `build/verification-logs/verify-04c84ca4-3b0d-4c52-a597-0509f9df503f/summary.json`. Git diff
  check, CardData Check and dependency boundary, every package format check, all-target Clippy and
  the full Rust suite passed: **14,493 passed / 0 failed / 1 ignored across 21 suites** (the
  14,475 q189 baseline plus 18 new q190 tests: 13 scenario, 5 registry). Each family record and
  `status.tsv` carries the same batch-gate summary.

## Review

Round 1 was dispatched as one independent read-only reviewer per frozen family bundle in a single
message (whole batch frozen first):

- `q190-01-graveyard-bottom-cycle` — round 1 bundle
  `round1-review-bundle-q190-01-graveyard-bottom-cycle`, SHA-256
  `cc12510d3d1c8a063af8ee5fa63d44c2fd2150783751852eed6c33e6a9f28c02`: **CHANGES REQUIRED** for
  missing/vacuous foreign-controller activation evidence, missing underfunded `{3}` activation
  rejections, and a Junktroller map fixture `{2}` cost typo. Fixed in tests/maps/family record;
  round 2 delta bundle SHA-256
  `d195238f58154ad06e8fdef39315ccf4f94e7c72ec2b07afb04d08f73a699fab` (104 files) was
  **APPROVED for reviewed semantics** with no blocking defects and no missing required evidence.
  Optional nits accepted/deferred (controller-scope mill shares AnyPlayer evidence/fixture wording;
  round1-findings record description about `.ron` comment timing corrected).
- `q190-02-artifact-self-sacrifice` — round 1 bundle
  `round1-review-bundle-q190-02-artifact-self-sacrifice`, SHA-256
  `3c44008f948c289fe42231ee5cb9708c1a015375cf434f437cbf89fb0e75ef11`: **CHANGES REQUIRED** for
  missing foreign-controller rejection evidence on all four cards and incomplete rejection
  preservation assertions for Springjaw Trap and Sarcomite Myr. Fixed in tests/maps/family record;
  round 2 delta bundle SHA-256
  `2016e0f4dd6bf5a8b76c46cdb5bb403d385d68d95eb93cb5e2566ec4574d04ab` (104 files) was
  **APPROVED for reviewed semantics** with no blocking defects and no missing required evidence.
  Optional nits accepted/deferred (exact 3-damage creature assertion, literal tapped-source checks
  for Potion/Springjaw/Elixir 8-life, stale-target reuse; round1-findings record description
  corrected).
- `q190-03-self-keyword-grant-creatures` — round 1 bundle
  `round1-review-bundle-q190-03-self-keyword-grant-creatures`, SHA-256
  `ea6c2aa2509badf07ea2fdf4988a886b01cc63ab1a4bddae77da19131056680b`: **APPROVED for reviewed
  semantics**, no blocking defects, no missing required evidence. Optional nits accepted/deferred
  (identity attribution wording in fixture prose, "underfunded" wording for colorless/hybrid
  rejection fixture text, no extra opponent bystander beyond same-controller other creature). No
  delta review opened for this family.

All reviewers verified their bundle's `bundle_sha256` and manifest-listed file hashes, and inspected
source/rulings, definitions/maps, scenario/registry tests, harnesses, fingerprints/checklist scope
and evidence logs/exit codes (inspection only; execution evidence was not independently
reproduced). `round1-findings.md` records the round 1/2 findings and fixes. Hard cap of two review
rounds respected.

## Evidence

- Canary red (`evidence/q190-red-canary-1.log`..`-6.log`, each exit 101): historical
  pre-definition runs; all six simplest/hardest canaries failed with `MissingCard` while the new
  definitions were staged outside `data/`.
- Green canaries (`evidence/q190-green-canary-1.log`..`-6.log`, each exit 0): each exact
  fully-qualified canary run `1 passed; 0 failed` (6/6 aggregate).
- Focused final scenario green (`evidence/scenario-tests.log`, exit 0): **13/13** actual-card
  scenarios covering all 11 cards. Focused registry green (`evidence/registry-tests.log`, exit 0):
  **5/5** identity/shape/fingerprint tests.
- Preparation (`evidence/evidence-preparation.log`, exit 0): workspace formatting checks, canonical
  card IDs, card conformance, all 18 exact focused tests, authoring lint `-D warnings`, 11
  direct-RON review maps with executable test references, and idempotent metadata Refresh.
  Metadata Refresh (`evidence/metadata-refresh.log`, exit 0): 11 fingerprint rows, 11 checklist
  flips and generated implemented-count update (7156 -> 7167 full; 8 partial unchanged); no
  unrelated fingerprint, fragment, exception or checklist drift. First preparation attempt stopped
  only at rustfmt ordering in the two new test modules; formatting was applied and the rerun
  passed. `git diff --check` (`evidence/git-diff-check.log`, exit 0) passed at freeze.
- `blocked.tsv` unchanged; no new blocker or issue created. Queue-v190 local review/evidence
  directories retained under `build/campaign/queue-v190/` (round 1 and round 2 bundles preserved).

## Next-session prep

The three-family session budget is reached; no fourth family was started. A fresh read-only scan
under `build/campaign/next/queue-v190-prep/` (`scan_ready.py`, `all-ready.tsv` 19 strict-ready,
`near-miss.tsv`, `layout-ready.tsv`) and older leads in `build/campaign/next/queue-v189-prep/`
remain unverified prep only; none is selected. Next session should read live state from disk,
revalidate remaining candidates against pinned bulk/rulings, registry, CARDS.md,
queue-exclusions.txt and blocked.tsv, and expand under a new `build/campaign/queue-v191/` directory
if fewer than 3 ready families remain.
