# Handoff after queue-v175 (three families, 13 cards)

## Result

Three ready families, 13 cards, delivered on `card-campaign`:

- `q175-01-alliance-payoffs` — Attended Socialite; Witty Roastmaster; Raphael, Tough Turtle;
  Elegant Entourage; Devilish Valet (5).
- `q175-02-expend-payoffs` — Junkblade Bruiser; Roughshod Duo; Brambleguard Veteran (3).
- `q175-03-sneak-creatures` — Raphael, the Nightwatcher; Oroku Saki, Shredder Rising;
  Leonardo, Cutting Edge; Elektra, Daughter of the Hand; Splinter, Hamato Yoshi (5).

Product commit `1d934e0910abf42a3fffd105cd6c7d0281647268` (card definitions, 13 review maps, two
new test modules and their harness registrations, 13 presentation fingerprint rows and 13
checklist flips) was pushed to `origin/card-campaign`; remote matched
`1d934e0910abf42a3fffd105cd6c7d0281647268` after the push. This delivery-record commit follows on
the same branch. The session's three-family budget is reached, so this run stops here.

No production engine, protobuf, relay or client code changed. All mechanics reuse existing typed
support:
- alliance payoffs (5): printed Alliance ability word on
  `WheneverPermanentEntersBattlefield(controller: Controller, filter: Creature, exclude_source:
  true)` with exact effects — Attended Socialite self +1/+1 until cleanup; Witty Roastmaster 1
  damage to each opponent; Raphael, Tough Turtle 1 damage to target opponent; Elegant Entourage
  target creature other than itself +1/+1 and trample until cleanup; Devilish Valet double current
  power (Subject(Power) scale) with printed Trample/Haste;
- expend payoffs (3): printed `WheneverPlayerExpendsMana(amount: 4)` with self +2/+1 pump
  (Junkblade Bruiser, hybrid `{3}{R/G}{R/G}`, Trample), targeted controlled-creature +1/+1 and
  trample (Roughshod Duo, Trample), and subtype-scoped Raccoon mass +1/+1 and vigilance
  (Brambleguard Veteran);
- sneak creatures (5): printed `sneak_cost` on legendary creatures plus attacking-creature double
  strike (Raphael, the Nightwatcher), combat-damage draw one/lose 1 life (Oroku Saki, Shredder
  Rising), Lifelink plus per-event life-gain +1/+1 counter (Leonardo, Cutting Edge), ETB destroy
  opponent's creature with power 3 or less (Elektra, Daughter of the Hand), and Menace plus
  exclude-self other-Ninja +1/+1 anthem (Splinter, Hamato Yoshi).

## Queue expansion and revalidation

`build/campaign/queue-v175/` revalidates 13 selected remaining pinned Commander-legal
normal-layout cards (`revalidation.tsv` all `PASS`; exact source/rulings snapshots under
`queue-v175/families/<family>/`). Pinned inputs unchanged: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. No previously blocked
Oracle ID was retried; no new blocker was found and `blocked.tsv` is unchanged.

Read-only next-queue preparation with the q175 definitions present is under
`build/campaign/next/queue-v176-prep/` (`README.md`, `scan_ready.py`, `scan.log`,
`all-ready.tsv` with 26 strict-ready rows, `near-miss.tsv` with 14,662 shapes / 16,001 cards and
`layout-ready.tsv`). Re-scan/revalidate against the live registry, `CARDS.md`,
`queue-exclusions.txt`, `partial-cards.tsv` and updated `blocked.tsv` before selecting; expand
under a fresh `build/campaign/queue-v176/` directory.

## Batch gate

`verify-b0704280-5b23-473d-ba65-bf2e5e7f7b3b` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate covering
`q175-01-alliance-payoffs`..`q175-03-sneak-creatures` (13 cards): Git diff check, CardData Check
and dependency boundary, every package format check, all-target Clippy and the full Rust suite.
**14,133 passed / 0 failed / 1 ignored across 21 suites** (the 14,105 q174 baseline plus 28 new
q175 tests: 23 scenario, 5 registry). Logs:
`build/campaign/queue-v175/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-b0704280-5b23-473d-ba65-bf2e5e7f7b3b/summary.json`.

## Review

Round 1 dispatched one independent read-only reviewer per frozen family bundle in a single
dispatch:

- `round1-review-bundle-q175-01-alliance-payoffs` — SHA-256
  `c5e299dc308be3f2c8ac3d50f8e638c638867853876a6ab084889231a7e711f0` — **approved for reviewed
  semantics**, no blocking defects or missing required evidence. Accepted non-blocking nits
  (evidence/documentation only): stale-target test could assert untouched source/other P/T and
  trample; Raphael test rejects controller player and could also reject a permanent target;
  preparation attempt-1 exit text in preflight fixed to `1`. No product semantics changed.
- `round1-review-bundle-q175-02-expend-payoffs` — SHA-256
  `0a9dda4688f417d826133083ef1fceb5ce619d916da6dff5b19095ad2325c379` — **changes required
  (evidence only)**: Brambleguard Veteran scenarios did not assert absence of Vigilance on the
  excluded opponent and later-entering Raccoons. Round 2 delta bundle
  `round2-delta-review-bundle-q175-02-expend-payoffs` — SHA-256
  `22b6b19ecf859e84287304ec0a2729da7ec38337cf1398bf23339f22987489d2` — **changes required**:
  the opposing-Raccoon vigilance assertion was still absent because the first edit did not apply
  (Roughshod Duo exact-pool and cleanup assertions landed). Because that delta review identified a
  test-expectation defect, a permitted third review round was opened for this family only:
  `round3-delta-review-bundle-q175-02-expend-payoffs` — SHA-256
  `ab6e96bb9bad2e14d96270606824a0dfa4a09d39cbb6bbe2bab177cb849724a1` — **approved for reviewed
  semantics**, no blocking defects or missing evidence. Accepted non-blocking: reduced/alternative
  cost expend accounting relies on unchanged shared trigger/existing engine coverage; preparation
  log predates the final assertion but fresh focused tests and final gate cover it.
- `round1-review-bundle-q175-03-sneak-creatures` — SHA-256
  `81cb6110dfe552422d3f9e85cbac25ae675e7a7fd49f92103e2db2fc861bd533` — **changes required
  (evidence only)**: Elektra normal-cast test needed untapped/not-attacking assertions and the
  Elektra scenario needed the offered Sneak action with exact `{1}{B}{B}` cost. Delta bundle
  `round2-delta-review-bundle-q175-03-sneak-creatures` — SHA-256
  `7ed2f39c73b31f3a93678f019ab977ceec28fb300f9ff3640654b5ade81dc1fa` — **approved for reviewed
  semantics**, no blocking defects or missing evidence. Added those assertions plus blocked Oroku
  Saki life/hand-scope checks and corrected the analogue wording; focused tests rerun green 23/23
  and 5/5. Accepted non-blocking: preparation log predates final assertions; final gate covers it.

## Evidence

- Canary red (`queue-v175/evidence/q175-red-canaries.log`, exit 101): six simplest/hardest
  canaries failed with `MissingCard` before any q175 definition existed (0 passed / 6 failed).
- Simplest green (`q175-green-simplest-canaries.log`, exit 0): 3/3; hardest green
  (`q175-green-hardest-canaries.log`, exit 0): 3/3.
- Focused scenario green (`scenario-tests.log`, exit 0): **23/23**; focused registry green
  (`registry-tests.log`, exit 0): **5/5**.
- Preparation (`evidence-preparation.log`, exit 0): all workspace formatting checks, canonical
  card IDs, card conformance baseline, all 28 exact focused tests, authoring lint with
  `-D warnings`, 13 direct-RON review maps with executable test references, and idempotent
  metadata Refresh. Earlier attempt 1 (`evidence-preparation-attempt1.log` / `.exit` 1) failed only
  workspace rustfmt; `cargo fmt --all` formatted the new test module only.
- Metadata Refresh (`metadata-refresh.log`, exit 0): 13 fingerprint rows and 13 checklist flips;
  no unrelated fingerprint, fragment, exception or checklist drift.
- Presentation/fingerprint maps cover every Oracle line; `git diff --check` PASS; final CardData
  Check validated the complete corpus.

## Semantic notes

- Alliance payoffs: all five cast at exact printed costs/bodies; another controlled creature
  triggers once, while self-entry and opponent entries do not. Witty Roastmaster deals exactly 1
  to each opponent in a three-player game and 0 to controller; Raphael, Tough Turtle targets only
  an opponent; Elegant Entourage can target an opposing creature other than itself, rejects self
  and ignores stale targets; Devilish Valet doubles current power 1→2→4 and expires at cleanup.
- Expend payoffs: Junkblade Bruiser pays hybrid symbols with either color/mixed and rejects
  colorless-only payment atomically; trigger observes exact fourth mana actually spent once per
  turn, with pre-entry mana counted and no retroactive trigger from its own five-mana cast;
  Roughshod Duo targets only controlled creatures and grants +1/+1/trample until cleanup; stale
  targets and opponent creatures are rejected/unaffected; Brambleguard Veteran pumps and grants
  vigilance only to controlled Raccoons present at resolution, including itself, excluding
  opponents, non-Raccoons and later entrants.
- Sneak creatures: all five advertise and pay exact normal/sneak costs, return an unblocked
  attacker atomically and enter tapped/attacking the same defender on Sneak or untapped/not
  attacking on normal cast. Raphael grants double strike only to attacking creatures you control;
  Oroku Saki draws one/loses controller 1 life on unblocked player damage and not when blocked;
  Leonardo gains one counter per controller life-gain event (Lifelink or each separate spell), not
  per life point and not opponent life gain; Elektra allows power 3, rejects power 4/own/stale
  targets; Splinter pumps only other controlled Ninjas, excluding itself/non-Ninjas/opposing
  Ninjas. Manual/GUI acceptance is **N/A** (no interactive, networking, privacy or
  physical-identity surface changed beyond shared prompts/events).
