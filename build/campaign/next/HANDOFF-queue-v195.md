# Handoff after queue-v195 (three families, 12 cards)

## Result

Three ready families, 12 cards, delivered on `card-campaign`:

- `q195-01-targeted-utility-lands` (3) — Rogue's Passage; Smoldering Spires; Sunscorched
  Desert.
- `q195-02-mana-utility-artifacts` (4) — Commander's Sphere; Murmuring Volume; Snapping
  Voidcraw; Savvy Profiteer.
- `q195-03-sacrifice-activated-utility` (5) — Cephalid Scout; Dawntreader Elk; Dedicated
  Martyr; Font of Fortunes; Gibbering Barricade.

Product commit `22b93628db08cdc9983caf82ae4ad3c53f270ded` (12 handwritten RON definitions, 12
direct-RON review maps, two new test modules with harness registrations, 12 fingerprint rows,
12 checklist flips, implemented-count update 7215 -> 7227 full, 8 partial unchanged) was pushed
to `origin/card-campaign`; `git ls-remote` verified remote SHA
`22b93628db08cdc9983caf82ae4ad3c53f270ded`. The delivery-record commit follows on the same
branch. The session's three-family budget is reached; no fourth family was started. No context
compaction occurred.

No production engine, protobuf, relay or client code changed. No shared conformance fixture or
shared semantic contract changed; the two new test modules were added to the existing scenario
and mechanic_registry harnesses. Manual/GUI acceptance is **N/A** for all three families (no new
interactive, networking, privacy or physical-identity surface beyond existing shared
land/entry/mana/combat-restriction/targeting/damage/commander-identity/Devoid/cost/discard/draw/
sacrifice/search/Defender display surfaces).

All mechanics reuse existing typed support:

- Targeted utility lands (3): Rogue's Passage `{T}: Add {C}` and `{4}, {T}` target creature
  can't be blocked; Smoldering Spires enters tapped, ETB target creature can't block, `{T}: Add
  {R}`; Sunscorched Desert ETB 1 damage to target player or planeswalker and `{T}: Add {C}`
  (Land — Desert with no intrinsic mana ability). Scenarios prove exact types/identities/mana,
  target scope (including illegal creature/player rejection), source-left resolution after the
  land leaves, stale-target fizzle, cleanup expiry, post-block activation not unblocking
  (Rogue's Passage 2018-12-07 ruling), Smoldering Spires no-target trigger suppression and
  own/opponent creature legality, Sunscorched Desert player and planeswalker damage/loyalty
  with Desert subtype 2017-04-18 ruling, and tapped/foreign mana-ability rejections. Analogue:
  Teetering Peaks, Sonic Screwdriver, Crossway Vampire/Goblin Shortcutter, Goblin Fireslinger.
- Mana/artifact utility compositions (4): Commander's Sphere commander-identity mana and
  sacrifice-self draw (all three 2020-11-10 rulings: WUBG options, two-commander union, no or
  colorless commander gives no mana and not `{C}`, forged option rejection); Murmuring Volume
  five-color tap mana and `{2}, {T}, discard` draw (opponent scope, source-left, empty-hand,
  underfunded, tapped, foreign); Snapping Voidcraw Devoid CDA (colorless in all zones, green-
  blue identity, all five 2024-06-07 rulings dispositioned), `{T}` two colorless and `{3}{C}`
  draw with exact colorless requirement, summoning sickness, source-left and foreign/tapped
  rejections; Savvy Profiteer summoning-sickness on both `{T}` abilities, red mana, `{3}, {T}`
  one Treasure token for controller, underfunded/tapped/foreign/source-left evidence. Analogue:
  Arcane Signet/Command Tower, Alloy Myr, Sol Ring, Prophet of Distortion, Trading Post,
  Fountainport, Stalking Drone.
- Sacrifice-activated utility permanents (5): Cephalid Scout Flying and `{2}{U}` + controlled
  land sacrifice draw; Dawntreader Elk `{G}` + self-sacrifice basic-land search onto battlefield
  tapped with shuffle/fail-to-find/nonbasic exclusion; Dedicated Martyr `{W}` + self-sacrifice
  gain 3; Font of Fortunes `{1}{U}` + self-sacrifice draw two; Gibbering Barricade Defender and
  `{2}{B}` + sacrifice a creature (including itself per 2022-09-09 ruling) gain 1 then draw 1.
  Scenarios prove exact costs/bodies/types, controller-only draws/life, illegal/underfunded/
  foreign/graveyard-source rejections, source-left resolution, and all pinned ruling
  dispositions. Analogue: Zuran Orb/Bog Glider, Sakura-Tribe Elder, Alchemist's Apprentice,
  Vampiric Rites, Blood-Toll Harpy.

## Queue expansion and revalidation

Queue-v194 was already delivered at the starting head. A fresh read of the documented remaining
pool (`build/campaign/next/queue-v194-prep/remaining-loose-ready.tsv`) plus exact pinned
bulk/rulings revalidation (`build/campaign/queue-v195/revalidate.py`,
`revalidation.tsv` all 12 `PASS`) selected these three cohorts. All 12 admitted Oracle IDs are
absent from `blocked.tsv`, `queue-exclusions.txt`, `partial-cards.tsv`, review maps and the live
registry at revalidation time; each name has a unique in-game pinned record, is Commander-legal
normal single-face in the pinned bulk and `cards-validation.xml`, and was unchecked in live
`CARDS.md`. No previously blocked Oracle ID was retried and no new blocker was filed.

Pinned inputs unchanged: bulk `oracle-cards.jsonl.gz` SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` (36,104 XML cards) and
rulings `build/campaign/source/rulings.jsonl.gz` SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Review

Whole batch frozen with three independent read-only reviewer bundles dispatched in one message
(`build/campaign/queue-v195/review/`):

Round 1:
- `q195-01-targeted-utility-lands` bundle SHA-256
  `e2a1981c013fb0827979314caef32da23b851d8b935509bec9551b54f8994f8e`: **changes required** for
  missing source-left resolution, illegal target scope, target-controller assertions and
  tapped/foreign mana-ability evidence; definitions/maps/identities/rulings clean.
- `q195-02-mana-utility-artifacts` bundle SHA-256
  `cab24d6233b50c8eba0287d116e6f68e491ddaacedf5c2ad84fbd8a8840e9c66`: **changes required** for
  confounded foreign-controller attempts (missing exact foreign mana/Snapping ability-0),
  Murmuring Volume source-left/opponent scope, Devoid citation correction and two-commander
  extra-option assertion; definitions/maps/metadata clean.
- `q195-03-sacrifice-activated-utility` bundle SHA-256
  `5600f0eaf92c25c713b79515fe8d743763456eedac45a4714b3b30570b0be3c9`: **changes required** for
  confounded foreign-controller attempts (missing foreign mana/legal foreign sacrifice),
  Elk graveyard-source isolation, genuinely underfunded Elk/Martyr activation attempts and
  Barricade opponent-life scope; definitions/maps/identities/ruling clean.

Fixes added funded foreign attempts with exact mana and foreign-controlled legal choices,
source-left/illegal-target/tapped-mana evidence, zero-mana underfunded activation attempts,
opponent scope/life assertions, registry target filter/controller/presentation assertions,
two-commander option-5 rejection, corrected citations/map covers, and reran all 28 focused tests
and preparation green.

Round 2 delta review (second and final review round):
- q195-01 delta bundle SHA-256
  `b6e042632674f47510b041232f2ef53b43a23196ccb9f8dd489bb9d14d609674`: **changes required
  (delta)** — one vacuous fixture: tapped Smoldering Spires mana-ability rejection ran while
  the ETB trigger still awaited its target, so the engine rejected for the pending trigger
  rather than testing the tap cost. All other gaps closed.
- q195-02 delta bundle SHA-256
  `99c7393b5fdd9d0c63e7f89ecd8af16e8c994a2432785e5443d02c2234b646e8`: **approved for reviewed
  semantics (delta)**, no blocking defects/missing evidence/nits.
- q195-03 delta bundle SHA-256
  `4f25797775fca3a42fe274d2f55e673ed6bc1e7467dd9ddf65f7b1f04bcec1d7`: **approved for reviewed
  semantics (delta)**, no blocking defects/missing evidence/nits.

Post-delta evidence-only correction for q195-01: moved the tapped Smoldering Spires activation
attempt after the ETB trigger chose its target and resolved, asserting the land remains tapped,
pool stays empty and stack stays empty. This changes only a test fixture's sequencing; no card
semantics, typed shape, cost, RON or map semantic content changed, so no third review round was
requested (accepted as an evidence-only correction). Post-delta focused scenario
`build/campaign/queue-v195/evidence/20261218-200810-992-q195-scenario-tests-post-delta-fix.log`
(exit 0, 23/23); preparation
`build/verification-logs/prepare-card-batch-56a63d26-cdfe-47c4-87b7-f2ff4bb4055c` /
`build/verification-logs/card-evidence-bea308f6-c46b-4089-896f-70938013456b` (exit 0; all 28
focused tests, format, canonical IDs, conformance, authoring lint, 12 maps, idempotent Refresh).

All reviewers verified bundle manifest hashes/files and inspected source/rulings,
definitions/maps, tests, harness scope, fingerprints/checklist and logs inspection-only
(execution evidence inspected, not independently reproduced).

## Gates and delivery records

Combined full batch gate on unchanged committed tree
`22b93628db08cdc9983caf82ae4ad3c53f270ded` via `build/campaign/run-final-gate.sh`:

- Passing combined gate `verify-a2ae4d8d-3c64-4db8-9784-732c666c28e2` PASS exit 0:
  `build/campaign/queue-v195/evidence/gate-batch-v195.log` / `.exit`, summary
  `build/verification-logs/verify-a2ae4d8d-3c64-4db8-9784-732c666c28e2/summary.json`. Git diff
  check, CardData Check and dependency boundary, every package format check, all-target Clippy
  and the full Rust suite passed: **14,617 passed / 0 failed / 1 ignored across 21 suites**
  (the 14,589 q194 baseline plus 28 new q195 tests: 23 scenario, 5 registry). Each family record
  and `status.tsv` carries the same batch-gate summary naming the batch and covered families.
  Pushed to `origin/card-campaign`; `git ls-remote` verified remote SHA
  `22b93628db08cdc9983caf82ae4ad3c53f270ded`.

## Evidence

- Intended red canaries
  (`build/campaign/queue-v195/evidence/20261218-184926-246-q195-red-canary.log`, exit 101):
  six simplest/hardest canaries failed with missing card data before RON admission.
- Green canaries: `20261218-185845-576-q195-green-canary.log` exit 0 (6/6).
- Post-fix scenario tests: `20261218-190131-809-q195-scenario-tests.log` exit 0 (22/22);
  post-review-fix scenario `20261218-194929-023-q195-scenario-tests-post-review-fix.log` exit 0
  (23/23); post-delta scenario `20261218-200810-992-q195-scenario-tests-post-delta-fix.log`
  exit 0 (23/23).
- Registry: `20261218-191426-272-q195-registry-tests.log` exit 0 (5/5); post-review-fix
  `20261218-195641-582-q195-registry-tests-post-review-fix.log` exit 0 (5/5).
- Preparation: `build/verification-logs/prepare-card-batch-56a63d26-...` and
  `card-evidence-bea308f6-...` (exit 0: workspace formatting, canonical IDs, conformance, all 28
  focused tests, authoring lint, 12 direct-RON maps with executable test references, idempotent
  Refresh). Metadata Refresh diff: 12 fingerprint rows, 12 checklist flips, implemented count
  7215 -> 7227 full (8 partial unchanged); no unrelated drift. Earlier failed preparation
  attempt retained (`card-evidence-5b72a62b-...`: missing `tokens: ["treasure"]` on the Savvy
  Profiteer map, corrected before review).
- `git diff --check` passed at freeze, after fixes and at gate. Queue-v195 review/evidence
  directories retained under `build/campaign/queue-v195/`.

## Next-session prep

The three-family session budget is reached; no fourth family was started. Read-only next-session
prep under `build/campaign/next/queue-v195-prep/` (`remaining-loose-ready.tsv`, `notes.md`) lists
54 candidates from the remaining loose-ready snapshot after removing the 12 delivered cards; all
unverified. Likely follow-up cohorts to revalidate against live state include artifacts/
equipment utility (Bat'leth, Type-2 Phaser, Thrór's Map), return/bounce utilities (Fleeting
Image, Sliptide Serpent, Noggle Bridgebreaker, Stonecloaker), targeted removal/utility
creatures (Angel of Despair, Cephalid Scout-like discard/utility, Thornscape Apprentice, Uktabi
Faerie), and other loose-ready candidates listed there; verify each clause against typed
primitives, shipped analogues, exact costs/timing/presentation and Commander legality. Next
session should read live state from disk and expand under `build/campaign/queue-v196/` if needed.
