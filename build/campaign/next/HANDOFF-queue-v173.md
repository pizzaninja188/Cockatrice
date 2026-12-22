# Handoff after queue-v173 (three families, 25 cards)

## Result

Three ready families, 25 cards, delivered on `card-campaign`:

- `q173-01-named-etb-search` — Screaming Seahawk; Avarax; Daru Cavalier; Embermage Goblin (4).
- `q173-02-single-card-tutor-spells` — Call the Gatewatch; Cateran Summons; Eerie Procession;
  Eladamri's Call; Fabricate; Idyllic Tutor; Merchant Scroll; Open the Armory; Open the Gates;
  Safewright Quest; Sarkhan's Triumph; Solve the Equation; Steelshaper's Gift; Sylvan Scrying;
  Time of Need (15).
- `q173-03-embalm-graveyard-copies` — Sacred Cat; Oketra's Attendant; Tah-Crop Skirmisher; Aven
  Initiate; Honored Hydra; Unwavering Initiate (6).

Product commit `ce6d915aa99ab775053c5f14c91dc0d113623681` (card definitions, six data-only embalm
token definitions, review maps, tests, presentation fingerprints, presentation exceptions and
checklist metadata) was pushed to `origin/card-campaign`; remote matched
`ce6d915aa99ab775053c5f14c91dc0d113623681` after the push. This delivery-record commit follows on
the same branch. The session's three-family budget is reached, so this run stops here.

No production engine, protobuf, relay or client code changed. All mechanics reuse existing typed
support:
- named ETB search: `WhenSelfEntersBattlefield` optional `Choose` branch around
  `SearchLibrary(exact_name: Some(~), zones: Fixed([Library]), reveal: true,
  selection_bounds: min 0 max 1)` on all four cards, plus printed Flying, Haste + `{1}{R}` +1/+0
  self-pump, First strike, and `{T}` 1 damage to any target;
- single-card tutor spells: one direct Sorcery/Instant `SearchLibrary(filter: <printed
  characteristic predicate>, reveal: true)` to hand with shuffle for each of the 15 cards; filters
  cover card types, subtypes, supertype, color and pure-OR combinations; Safewright Quest uses
  the printed `{G/W}` hybrid cost;
- embalm graveyard copies: graveyard `Mana + ExileSelf` `SorcerySpeed` activated ability creating
  a card-specific white Zombie copy token (original types plus Zombie, printed P/T/keywords, no
  mana cost/MV 0, copied abilities for copy fidelity) on all six cards; Oketra's Attendant also
  has hand-zone Cycling `{2}` (`source_zone: Hand`, costs `[Mana("{2}"), DiscardSelf]`, effect
  `[Draw(count: 1)]`). Seven copied-token `Fallback` exception rows were recorded in
  `presentation-exceptions.tsv` following the shipped Eternalize-token pattern.

## Queue expansion and revalidation

`build/campaign/queue-v173/` revalidates the selected remaining pinned Commander-legal
normal-layout pool after the queue-v172 delivery, starting from the read-only `queue-v173-prep`
leads. `revalidation.tsv` records 25 cards, all `PASS`; exact source/rulings snapshots live under
`queue-v173/families/<family>/`. Pinned inputs unchanged: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

No previously blocked Oracle ID was retried; no new blocker was found and `blocked.tsv` is
unchanged. `Trapmaker's Snare` has the same one-line tutor shape and is not blocked, but was not
selected in this cohort because the live registry currently has no Trap-subtype card to provide a
positive real-card library fixture; it remains in the remaining pool.

## Batch gate

`verify-db85c613-88f6-410c-919e-4f528bcf4444` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate covering
`q173-01-named-etb-search`..`q173-03-embalm-graveyard-copies` (25 cards): CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.
**14,068 passed / 0 failed / 1 ignored across 21 suites** (the 14,043 q172 baseline plus 25 new
q173 tests: 19 scenario, 6 registry). Logs:
`build/campaign/queue-v173/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-db85c613-88f6-410c-919e-4f528bcf4444/summary.json`.

## Review

Round 1 used independent read-only reviewers against three frozen bundles, all dispatched
together:

- `round1-review-bundle-q173-01-named-etb-search` — SHA-256
  `9da8d373a4a1484b9177d543ef2f34e9aa77c8001c8a8989690427001dd369fc` — **changes required
  (evidence only)**: the Embermage Goblin missing-target rejection was attempted while summoning
  sick, so it did not independently prove target legality. Round 2 delta bundle
  `round2-delta-review-bundle-q173-01-named-etb-search` — SHA-256
  `7c0f95cf3c77399d5b18d3e6e783a548698e435c56e75484806e561c2e065f90` — **PASS / approved for
  reviewed semantics**, no blocking defects. Fix moved the missing-target check to the owner's
  next main phase after summoning sickness clears (atomic rejection, then a legal creature ping)
  and added the no-reveal assertion to the decline test; card definitions/maps/registry tests
  were unchanged. Accepted non-blocking observation: reveal-name expectation derives from the
  resolved target while the registry test pins every literal printed name.
- `round1-review-bundle-q173-02-single-card-tutor-spells` — SHA-256
  `9e6958b0e6905aac9eb632dc396b6049472d972fa93e60a3dfb31b8631e2e082` — **APPROVED for reviewed
  semantics**, no blocking defects, no missing required evidence and no non-blocking nits.
- `round1-review-bundle-q173-03-embalm-graveyard-copies` — SHA-256
  `6ef6f9b0559c12b3ef4ac37ecb8313a90a746d2abde9ab21fd0c7ce2f963dea7` — **APPROVED for reviewed
  semantics**, no blocking defects and no missing required evidence. Accepted non-blocking
  observations (no product bytes changed): the six embalm RON headers carry a stale trailing
  `No pinned ruling.` comment sentence despite the five recorded 2017 rulings; the timing
  scenario exercises the opponent-main rejection rather than a separate own-main nonempty-stack
  or source-zone path; and the registry token test checks Oketra's copied cycling source
  zone/costs/presentation while the canary checks ability count but not the copied `Draw(count:
  1)` value directly.

## Evidence

- Canary red (`queue-v173/evidence/q173-red-canaries.log`, exit 101): all six simplest/hardest
  canaries failed with `MissingCard` before any q173 definition existed (0 passed / 6 failed).
  Focused simplest green (`q173-green-simplest-canaries.log`, exit 0): **3/3**; hardest green
  (`q173-green-hardest-canaries.log`, exit 0): **3/3**.
- Final focused green after all 25 definitions: scenario **19/19**
  (`q173-green-scenario.log`, exit 0) and registry **6/6** (`q173-green-registry.log`, exit 0).
- Preparation (`evidence-preparation.log`, exit 0): all workspace formatting checks, canonical
  card IDs, card conformance baseline, all 25 exact focused tests, authoring lint with
  `-D warnings`, 25 direct-RON review maps with executable test references, and idempotent
  metadata Refresh. Earlier failed attempts are retained as
  `evidence-preparation-attempt1..4.log` / `.exit`.
- Metadata Refresh (`metadata-refresh.log`, exit 0): 25 fingerprint rows and 25 checklist flips;
  no unrelated fingerprint, fragment or checklist drift.
- Presentation audit (`presentation-audit.log`, exit 0): PASS `problems: 0` after recording the
  seven copied embalm-token exceptions; `git diff --check` PASS (`diff-check.log`, exit 0);
  map-evidence subset PASS for the 25 maps (`map-evidence-subset.log`, exit 0).

## Semantic notes

- Named ETB search: all four cast at exact printed costs and keep their printed bodies and
  keywords. Their ETB trigger is not targeted and offers declaration-time optional choice; only
  your own exact-name copy is offered, reveal puts it into your hand with one shuffle, decline
  moves/shuffles nothing, and searching with no match may fail to find while shuffling. Avarax's
  `{1}{R}` pump is exactly +1/+0 until cleanup; Embermage Goblin enforces summoning sickness,
  rejects missing targets atomically and taps for exactly 1 damage to any target.
- Single-card tutor spells: all 15 cast for exact costs (including either `{G/W}` half for
  Safewright Quest) and reject colorless-only payment atomically. Every printed filter predicate
  and pure-OR branch is exercised against positive own-library fixtures and negative distractors
  from both libraries; the chosen card is revealed to hand and the library shuffles once; no
  matching card still permits failing to find and shuffling.
- Embalm graveyard copies: all six cast at exact costs/bodies with printed keywords and reject
  colorless-only casts. Embalm pays exact mana, exiles the card immediately as a cost, requires
  the owner's own main phase, and creates exactly one white Zombie copy token with original types
  plus Zombie, printed P/T/keywords, no mana cost/MV 0, no copied counters/tap, and copied printed
  abilities. Oketra's Attendant's Cycling `{2}` discards itself and draws one card; its token
  retains Flying and both copied cycling/embalm abilities.
- Manual/GUI acceptance is **N/A**: no interactive, networking, privacy, hidden-information
  client or physical-identity surface changed beyond existing shared search/activation/damage
  prompts and public token creation.

## State to resume from

Queue-v173 is delivered (three families/25 cards; three-family cap reached). Worktree is on
`card-campaign` at this delivery record; status.tsv has the three verified queue-v173 rows.
Read-only next-queue preparation from the current registry is under
`build/campaign/next/queue-v174-prep/` with `README.md`, `scan_ready.py`, `scan.log`,
`all-ready.tsv` (29 strict-ready rows), `near-miss.tsv` (16,005 cards across 14,659 shapes) and
`layout-ready.tsv` (6 layout rows). Re-scan/revalidate against the live registry, `CARDS.md`,
`queue-exclusions.txt`, `partial-cards.tsv` and updated `blocked.tsv` before selecting; expand
under a fresh `build/campaign/queue-v174/` directory. The `build/campaign/queue-v173/` selection,
sources, review bundles and evidence are retained for audit.
