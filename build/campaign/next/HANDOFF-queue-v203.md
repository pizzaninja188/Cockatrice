# Handoff after queue-v203 (three families, 14 cards)

## Result

Three ready families, 14 cards, delivered on `card-campaign`:

- `q203-01-color-anthem-paragons` (5) — Paragon of New Dawns; Paragon of Gathering Mists;
  Paragon of Open Graves; Paragon of Fierce Defiance; Paragon of Eternal Wilds.
- `q203-02-attack-trigger-pump-riders` (5) — Eel-Hounds; Burrenton Shield-Bearers;
  Seedpod Squire; Marshal of the Lost; Haunted Hellride.
- `q203-03-sacrifice-seals` (4) — Seal of Doom; Seal of Cleansing; Seal of Primordium;
  Seal of Removal.

Product commit `b798a72e7d8bd25d0730c36e8c70ca5d56897870` (14 handwritten RON definitions, 14
direct-RON review maps, two new test modules with existing harness registrations, 14 fingerprint
rows, 14 checklist flips, verified checklist count 7332 -> 7346, one shared conformance fixture
line, no new `blocked.tsv` row) was pushed to `origin/card-campaign`; `git ls-remote` verified
remote SHA `b798a72e7d8bd25d0730c36e8c70ca5d56897870`. The delivery-record commit follows on the
same branch. The session's three-family budget is reached; no fourth family was started.

No production engine, protobuf, relay or client code changed. The only shared-test change is a
one-line fixture-resource addition in `tricerules/tricerules-core/tests/conformance.rs`
(`rich_board` adds a player-0 controlled black `walking_corpse`) so Paragon of Open Graves's
legal “another target black creature you control” activated-ability target is prepared by the
existing Rich profile. The conformance baseline did not change. Manual/GUI acceptance is **N/A**
for all three families (shared engine surfaces only; no new interactive, networking, privacy or
physical-identity path).

All mechanics reuse existing typed support:

- Color anthem Paragons (5): each is a 2/2 with a color-filtered, controller-scoped,
  source-excluding `AnthemPt` (+1/+1) and one `{mana}, {T}` activated `GrantKeywords` ability
  targeting another matching-color controlled creature (source excluded): vigilance, flying,
  deathtouch (at `{2}{B}`), haste, trample. Tests cover exact casts/activation costs/underfunded
  rejections, self-exclusion, color/controlled scope, stacking, source-leaving cleanup, legal/
  stale/control-change resolution rechecking with no keyword to any witness, and the pinned
  2014-07-18 Gathering Mists ruling that gaining flying after a block does not undo it.
- Attack-trigger pump riders (5): Eel-Hounds (Trample; another controlled target +2/+2 and
  trample), Burrenton Shield-Bearers (any creature +0/+3), Seedpod Squire (Flying; controlled
  nonflier +1/+1; `{W/U}` paid with white or blue), Marshal of the Lost (Deathtouch; `Whenever you
  attack` targeted +X/+X from the live attacking-creature count, pinned 2025-04-04 ruling
  covered), Haunted Hellride (Vehicle whenever-you-attack shared target +1/+0, deathtouch, untap;
  Crew 1 aggregate power). Tests cover target scopes/illegal and stale targets, exact attacks
  and cleanup expiry, dynamic X at resolution and fixed afterward, Crew type change and cleanup.
- Sacrifice seals (4): `SacrificeSelf` enchantments with one targeted ability — Seal of Doom
  (nonblack creature, destroy can't be regenerated), Seal of Cleansing and Seal of Primordium
  (artifact or enchantment union destroy), Seal of Removal (return target creature to owner's
  hand). Tests cover exact costs, colorless-is-nonblack destruction, regeneration shield bypass,
  separate artifact/enchantment destruction, pinned 2004-10-04 artifact↔enchantment recheck and
  2017-03-14 self-target fizzle, pinned 2021-06-18 sacrifice-as-cost immediate payment, owner vs
  controller hand destination, stale targets/source state, and empty/player/plain-creature
  rejection without sacrifice.

## Queue expansion and revalidation

Queue-v202 was exhausted at starting head `a08558fa7`. Queue-v203 was expanded under
`build/campaign/queue-v203/` from fresh pinned bulk reads; all 14 admitted Oracle IDs were absent
from `blocked.tsv`, `queue-exclusions.txt`, `partial-cards.tsv`, live review maps and live registry
(including generated/multiface data); each is Commander-legal, present in the pinned bulk and
`build/campaign/source/cards-validation.xml`, has a unique in-game pinned record, is normal
single-face, and was unchecked in live `CARDS.md`. `revalidate.py` / `revalidation.tsv` recorded 14
PASS rows with exact source/rulings snapshots under
`build/campaign/queue-v203/families/<family>/source/` and `rulings/`.

Pinned inputs unchanged: bulk `oracle-cards.jsonl.gz` SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` (36,104 XML cards) and rulings
`build/campaign/source/rulings.jsonl.gz` SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Paragon of Gathering Mists 1; Marshal of the Lost 1; Seal of Cleansing 1; Seal of Primordium 2;
Seal of Removal 1; other nine cards 0.

## Review

Whole batch frozen with three independent read-only reviewer bundles dispatched in one message
in round 1 (`build/campaign/queue-v203/review/`):

- `q203-01-color-anthem-paragons` round 1 bundle SHA-256
  `5e8871b40413edd128c600e7cad6dd10503da802107900a9ba99d2916abeb022`: **changes required** —
  missing resolution-time stale/control-change target recheck coverage for all five activated
  abilities; definitions/maps/identities/shared fixture line otherwise correct. Fixed by adding
  `q203_paragons_activated_abilities_recheck_stale_and_foreign_targets_at_resolution` and map
  references. Round 2 delta bundle SHA-256
  `daa3adb52513b47b94a8182802b64a3f02fb9b101b20bc4fd57cd5dfd07879ac`: **approved for reviewed
  semantics**, no blocking defects, no missing required evidence.
- `q203-02-attack-trigger-pump-riders` round 1 bundle SHA-256
  `04fe3a9a733f4d04848b7a49f1e771048718a8ec0cd62b32dd2bb223c6add343`: **approved for reviewed
  semantics**, no blocking defects, no missing required evidence. Accepted non-blocking attribution
  nit fixed without another review: `haunted_hellride.ron` now cites Aim High's Chosen(Creature)
  Untap as a one-shot CR 701.26 untap (not Aether Adept), and the family record matches. Optional
  evidence hardening deferred as optional polish after green (Crew 1 insufficient-power/source-
  exclusion rejection, crewed-self target, Marshal printed-deathtouch/opponent-target/bystander).
  No round-2 delta review was needed because only wording/attribution changed after approval.
- `q203-03-sacrifice-seals` round 1 bundle SHA-256
  `ca9db9be95a127bec27a04d2abb3635e614e952c2d0c885ed9717e7921d22075`: **changes required
  (evidence-only)** — missing colorless nonblack Seal of Doom destruction; missing Primordium
  non-modal artifact↔enchantment recheck and separate enchantment destruction; missing Seal of
  Removal owner-vs-controller destination; missing empty/player-target rejection for all seals;
  missing stale-source graveyard assertion. Fixed in scenario tests/maps and CR citation comments.
  Round 2 delta bundle SHA-256
  `101826415a7c86cc98766a96ad7cd0c210c9571986815a043dd8678f6dca9254`: **changes required
  (evidence-only)** — the new player-target rejection loop used `target_player`, which creates
  `TargetRefKind::Unspecified` rather than `TargetRefKind::Player`. Accepted as an evidence-only
  nit and fixed without a third review round by constructing an explicit `TargetRefKind::Player`
  target inline; focused scenario and preparation evidence rerun on the fixed content. Non-blocking
  CR citation nits were also fixed.

No blocking defect changed card semantics or test expectations in a later round; no third review
round was opened.

## Gates and delivery records

Full batch gate on unchanged committed product tree
`b798a72e7d8bd25d0730c36e8c70ca5d56897870` via `build/campaign/run-final-gate.sh`:

- Passing gate `verify-5afde3f5-cb60-484b-b2b9-73737bfdbcfe` PASS exit 0
  (`build/campaign/queue-v203/evidence/20261221-091043-q203-gate-batch-v203.log`, summary
  `build/verification-logs/verify-5afde3f5-cb60-484b-b2b9-73737bfdbcfe/summary.json`): Git diff
  check, Card Data Check and dependency boundary, every package format check, all-target Clippy
  and the full Rust suite passed: **14,815 passed / 0 failed / 1 ignored across 21 suites**. The
  gate was a full (not routine narrow RON) gate because of the shared conformance fixture line;
  it covers `q203-01-color-anthem-paragons`, `q203-02-attack-trigger-pump-riders` and
  `q203-03-sacrifice-seals` (14 cards). Product commit `b798a72e7` was pushed to
  `origin/card-campaign`; `git ls-remote` verified remote SHA
  `b798a72e7d8bd25d0730c36e8c70ca5d56897870`. Each family record and `status.tsv` carry the same
  batch-gate summary naming the batch and all three covered families.

## Evidence

- Red canary `build/campaign/queue-v203/evidence/20261221-054447-q203-red-canaries.log` (exit 101;
  all six canaries failed before RON admission).
- Green canary `build/campaign/queue-v203/evidence/20261221-061229-q203-green-canaries.log`
  (exit 0, 6/6).
- Final focused scenario `build/campaign/queue-v203/evidence/20261221-084927-q203-scenario-tests.log`
  (exit 0, 18/18) and focused registry
  `build/campaign/queue-v203/evidence/20261221-062329-q203-registry-tests.log` (exit 0, 5/5).
- Focused conformance `build/campaign/queue-v203/evidence/20261221-073114-q203-conformance.log`
  (exit 0) after the one-line Rich-board fixture addition.
- Final preparation summary
  `build/campaign/queue-v203/evidence/20261221-085556-q203-prepare.log` (exit 0: formatting,
  canonical IDs, conformance, all 23 focused exact tests, authoring lint, 4,963 direct-RON maps
  with executable references, idempotent Refresh and refreshed checklist validation).
- Metadata Refresh added 14 fingerprint rows and 14 checklist flips (7332 -> 7346), no unrelated
  drift. Earlier failed attempts are retained under `build/campaign/queue-v203/evidence/`.

## Next-session prep

The three-family session budget is reached; no fourth family was started. Read-only next-session
notes were prepared under `build/campaign/next/queue-v203-prep/notes.md` (unverified). Next
session must revalidate against live state before selecting and must not treat this prep as
verified.
