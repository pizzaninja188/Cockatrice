# Handoff after queue-v189 (three families, 11 cards)

## Result

Three ready families, 11 cards, delivered on `card-campaign`:

- `q189-01-upkeep-pay-or-sacrifice` (3) — Junún Efreet; Whipstitched Zombie; Wild Leotau.
- `q189-02-devoid-colorless-activated` (5) — Blinding Drone; Havoc Sower; Maw of Kozilek;
  Prophet of Distortion; Slaughter Drone.
- `q189-03-artifact-scry-activation` (3) — Crystal Ball; Darksteel Pendant; Seer's Lantern.

Product commit `3ec82db5ef622f4edfda0bdecaa88ece92b8e997` (11 card definitions, 11 direct-RON
review maps, two new test modules and their existing harness registrations, 11 presentation
fingerprint rows, 11 checklist flips and generated implemented-count update 7145 -> 7156 full;
8 partial unchanged) was pushed to `origin/card-campaign`; `git ls-remote` verified the remote at
`3ec82db5ef622f4edfda0bdecaa88ece92b8e997`. This delivery-record commit follows on the same
branch. The session's three-family budget is reached, so this run stops here; no fourth family was
started.

No production engine, protobuf, relay or client code changed. No shared conformance fixture or
shared semantic contract changed; the two new test modules were added to the existing scenario and
mechanic_registry harnesses. Manual/GUI acceptance is **N/A** for all three families (no new
interactive, networking, privacy or physical-identity surface beyond existing shared casting/
targeting/activation-payment/upkeep-choice/Shatter/scry-choice display).

All mechanics reuse existing typed support:

- Upkeep pay-or-sacrifice family (3): Junún Efreet copies the exact Molting Harpy / Phantasmal
  Forces `AtBeginningOfUpkeep` optional `Choose` Program paying `{B}{B}` or sacrificing the source,
  plus the printed Flying keyword and `{1}{B}{B}` 3/3 Efreet body. Whipstitched Zombie (`{1}{B}`
  2/2 Zombie, `{B}` upkeep) and Wild Leotau (`{2}{G}{G}` 5/4 Cat, `{G}` upkeep) copy the same
  Program with their printed costs/bodies. Actual-card scenarios cover exact cast and upkeep costs,
  bodies/Flying, exact pay vs decline sacrifice, controller-only upkeep (no trigger on the
  opponent's upkeep), atomic rejection of wrong-color/underfunded payment leaving mana/source
  unchanged, and underfunded casts.
- Devoid + colorless-activated family (5): every card has the shipped face-level
  `CharacteristicDefiningAbility::Devoid` CDA (colorless in battlefield/hand/graveyard while the
  printed colored pip still defines Commander color identity) plus one `{C}`-bearing activated
  ability. Blinding Drone copies Akroan Jailer's single-target tap with `{C}, {T}` costs; Havoc
  Sower uses printed `+2/+1`, Maw of Kozilek `+2/-2` self pumps; Prophet of Distortion copies Azure
  Mage's activated draw for `{3}{C}`; Slaughter Drone copies the self-only deathtouch grant for
  `{C}`. Actual-card scenarios cover exact costs/bodies, colorless faces, tap-at-activation vs
  target-on-resolution, stale target fizzle, repeat pumps and cleanup expiry, hand/library draw
  counts, deathtouch grant/expiry, illegal/missing/noncreature targets, colored-only, zero-mana
  and underfunded atomic rejections, and underfunded casts.
- Artifact scry activation family (3): Crystal Ball copies Lorehold Campus's activated
  `Scry(count: 2)` for `{1}, {T}`; Darksteel Pendant combines Darkmoss Bridge's Indestructible
  keyword with `{1}, {T}` Scry 1; Seer's Lantern combines Archaeological Dig's immediate
  `{T}: Add {C}` mana ability with `{2}, {T}` Scry 1. Actual-card scenarios cover exact costs,
  colorless Artifact bodies, private top-N scry choices scoped to the activating controller,
  wrong-actor/over-selection rejection, bottom/keep-both ordering (including the two-card top-order
  prompt and restored Crystal Ball library order), Darksteel Pendant surviving Shatter while a
  control artifact is destroyed, Seer's Lantern immediate colorless mana ability and tap lockout
  across both abilities, underfunded/tapped activation rejection, and underfunded casts.

## Queue expansion and revalidation

Queue-v188 was already delivered at the starting head. A fresh read-only revalidation of remaining
pinned Commander-legal normal-layout candidates against live state (`revalidate.py`,
`revalidation.tsv` all 11 `PASS`) selected these three cohorts and wrote them to
`build/campaign/queue-v189/` (`selection.md`, `cards.tsv`, exact source JSON and pinned-ruling
snapshots under `families/<family>/`). Pinned inputs unchanged: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` (36,104 XML cards) and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. All 11 cards have empty
pinned-ruling snapshots. No previously blocked Oracle ID was retried; `blocked.tsv` is unchanged
and no new blocker or issue was created.

## Gates and delivery records

The combined batch gate ran via `build/campaign/run-final-gate.sh` (full Rust + CardData) on the
unchanged committed tree `3ec82db5ef622f4edfda0bdecaa88ece92b8e997`:

- Passing combined gate `verify-fc2b4de3-8e34-42c1-990b-d4f744b47ff2` PASS exit 0:
  `evidence/gate-batch-v189.log` / `.exit`, summary
  `build/verification-logs/verify-fc2b4de3-8e34-42c1-990b-d4f744b47ff2/summary.json`. Git diff
  check, CardData Check and dependency boundary, every package format check, all-target Clippy and
  the full Rust suite passed: **14,475 passed / 0 failed / 1 ignored across 21 suites** (the
  14,458 q188 baseline plus 17 new q189 tests: 12 scenario, 5 registry). Each family record and
  `status.tsv` carries the same batch-gate summary.

## Review

Round 1 was dispatched as one independent read-only reviewer per frozen family bundle in a single
message (whole batch frozen first):

- `q189-01-upkeep-pay-or-sacrifice` — round 1 bundle
  `round1-review-bundle-q189-01-upkeep-pay-or-sacrifice`, SHA-256
  `78df1f3f872441e11238f4e8ee508cef5e25485b3fc8923ab1d6ea3b0a25cab4`: **APPROVED** for reviewed
  semantics, no blocking defects, no missing required evidence. One optional non-blocking nit
  (literal total-underfunded upkeep-payment attempt and direct branch-presentation assertion in
  `q189_upkeep_shapes`) was noted and deferred; existing wrong-color/unpayable atomic rejection and
  map presentation coverage already exercise the path.
- `q189-02-devoid-colorless-activated` — round 1 bundle
  `round1-review-bundle-q189-02-devoid-colorless-activated`, SHA-256
  `646ef4a8385ec71eea8659a36342e02cd821b5645e57847b1d1464018186341c`: **APPROVED** for reviewed
  semantics, no blocking defects, no missing required evidence, no optional improvements.
- `q189-03-artifact-scry-activation` — round 1 bundle
  `round1-review-bundle-q189-03-artifact-scry-activation`, SHA-256
  `53275feb47013929537cf468080e509460208b3f447e383bdb21ef112e7fd127`: **APPROVED** for reviewed
  semantics, no blocking defects, no missing required evidence, no optional improvements.

All three reviewers verified their bundle's `bundle_sha256` and all 111 manifest-listed file
hashes, and inspected source/rulings, definitions/maps, scenario/registry tests, harnesses,
fingerprints/checklist scope and evidence logs/exit codes (inspection only; execution evidence was
not independently reproduced). No findings required fixes and no round 2 delta review was opened
(hard cap of two rounds respected).

## Evidence

- Canary red (`evidence/q189-red-canary-1.log`..`-6.log`, each exit 101): historical
  pre-definition runs; all six simplest/hardest canaries failed with `MissingCard` while the new
  definitions were staged outside `data/`.
- Simplest green (`evidence/q189-green-simplest-1.log`..`-3.log`, exit 0): each exact
  fully-qualified canary run `1 passed; 0 failed` (3/3 aggregate). Hardest green
  (`evidence/q189-green-hardest-1.log`..`-3.log`, exit 0): each `1 passed; 0 failed` (3/3
  aggregate). All six canaries green (`evidence/q189-green-canaries.log`, exit 0): 6/6.
- Focused final scenario green (`evidence/scenario-tests.log`, exit 0): **12/12** actual-card
  scenarios covering all 11 cards. Focused registry green (`evidence/registry-tests.log`, exit
  0): **5/5** identity/shape/fingerprint tests.
- Preparation (`evidence/evidence-preparation.log`, exit 0): workspace formatting checks,
  canonical card IDs, card conformance, all 17 exact focused tests, authoring lint `-D warnings`,
  11 direct-RON review maps with executable test references, and idempotent metadata Refresh.
  Metadata Refresh (`evidence/metadata-refresh.log`, exit 0): 11 fingerprint rows, 11 checklist
  flips and generated implemented-count update (7145 -> 7156 full; 8 partial unchanged); no
  unrelated fingerprint, fragment, exception or checklist drift. First preparation attempt stopped
  only at rustfmt ordering in the two new test modules and is retained as
  `evidence/evidence-preparation-format-failed.log` / `.exit` (exit 1); formatting was applied and
  the rerun passed. `git diff --check` (`evidence/git-diff-check.log`, exit 0) and the new-file
  trailing-whitespace check passed.
- `blocked.tsv` unchanged; no new blocker or issue created. Queue-v189 local review/evidence
  directories retained under `build/campaign/queue-v189/` (round 1 bundles preserved).

## Next-session prep

The three-family session budget is reached; no fourth family was started. Read-only next-queue
leads remain under `build/campaign/next/queue-v189-prep/notes.md` and `all-shape-ready.tsv`
(96 shape-ready candidates at prep time); no new selection or expansion was performed for the next
queue. Next session should read live state from disk, revalidate remaining candidates against
pinned bulk/rulings, registry, CARDS.md, queue-exclusions.txt and blocked.tsv, and expand under a
new `build/campaign/queue-v19N/` directory if fewer than 3 ready families remain.
