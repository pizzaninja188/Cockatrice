# Handoff after queue-v198 (three families, 11 cards)

## Result

Three ready families, 11 cards, delivered on `card-campaign`:

- `q198-01-station-spacecraft` (4) — Class-F Shuttlecraft; Enterprise NX-01;
  Suurok-Class Science Vessel; Oberth-Class Starship.
- `q198-02-warp-creatures` (4) — Nova Hellkite; Mechanozoa; Memorial Team Leader;
  Weftstalker Ardent.
- `q198-03-split-spells` (3) — Spite // Malice; Dead // Gone; Status // Statue.

Product commit `4cef0f9bd0025a4ff0f4df498c78b36e0770f0c1` (11 handwritten RON definitions, 11
direct-RON review maps, two new test modules with existing harness registrations, 14
fingerprint rows, 11 checklist flips, implemented count 7252 -> 7263 full with 8 partial
unchanged, plus one new `blocked.tsv` row) was pushed to `origin/card-campaign`; `git ls-remote`
verified remote SHA `4cef0f9bd0025a4ff0f4df498c78b36e0770f0c1`. The delivery-record commit
follows on the same branch. The session's three-family budget is reached; no fourth family was
started. No context compaction occurred.

No production engine, protobuf, relay or client code changed. No shared conformance fixture or
shared semantic contract changed; the two new test modules were added to the existing scenario
and mechanic_registry harnesses. One new `blocked.tsv` row was recorded for `Fast // Furious`
under existing issue #563; no new issue was filed. Manual/GUI acceptance is **N/A** for all
three families (shared engine surfaces only; no new interactive, networking, privacy or
physical-identity path).

All mechanics reuse existing typed support:

- Station Spacecraft (4): all four reuse the shipped Station activated ability
  (`TapPermanents(ExactCount(1), Creature/You, exclude_source)` + charge counters equal to tapped
  creature power, sorcery timing) and threshold `ConditionalSelfModifier` (6+/5+ Creature type,
  base P/T, Flying/Vigilance). Class-F adds `{T}` five-color mana; Enterprise NX-01 adds the
  Type-2 Phaser tap-plus-stun entry trigger; Suurok adds ETB draw one; Oberth adds basic-Plains
  reveal-to-hand search and shuffle. Actual-card tests cover exact costs, threshold crossing and
  de-animation, last-known power after removal, copy behavior (0-counter copied token activates
  its copied Station ability), summoning-sick crew payment, self/opponent/tapped/foreign/upkeep
  rejections, basic Plains filter/privacy and shuffle. All 13 shared 2026-10-07 Station rulings
  are dispositioned in the family record and tests.
- Warp creatures (4): all four reuse `CardFace::warp_cost` and the shared CR 702.185a delayed
  exile/later-turn cast permission. Nova Hellkite is Flying/Haste 4/5 with a 1-damage
  opponent-creature entry trigger and Warp `{2}{R}`; Mechanozoa is a 5/5 artifact creature with
  a tap-plus-stun entry trigger on an opponent artifact or creature and Warp `{2}{U}`; Memorial
  Team Leader is a 4/3 with an excluded-self `ActivePlayer` +1/+0 anthem and Warp `{1}{R}`;
  Weftstalker Ardent is a 2/3 with an excluded-self creature-or-artifact entry watcher dealing 1
  damage to each opponent (verified in a three-player game) and Warp `{R}`. Tests cover exact
  Warp costs, end-step exile/recast permission consumption, normal costs, stale targets, scope,
  underfunded rejections and exact typed shapes. All pinned ruling counts are 0.
- Split spells (3): Spite // Malice counters a noncreature spell / destroys a nonblack creature
  preventing regeneration; Dead // Gone deals 2 damage to a creature / returns a creature you
  don't control to its owner's hand; Status // Statue pays either hybrid color for +1/+1 and
  deathtouch until cleanup / destroys artifact, creature or enchantment for `{2}{B}{G}`. Tests
  cover both halves' exact costs, target validation, stale fizzles, regeneration shield defeat,
  owner-hand movement including foreign ownership, cleanup expiry, bystander preservation and
  underfunded rejections for all six faces. All seven shared 2022-12-08 split rulings are
  dispositioned in the family record and tests.

## Queue expansion and revalidation

Queue-v197 was exhausted at the starting head. A fresh read of the documented remaining pool
(`build/campaign/next/queue-v197-prep/remaining-loose-ready.tsv`) plus exact pinned bulk/rulings
revalidation (`build/campaign/queue-v198/revalidate.py`, `revalidation.tsv`, all 11 `PASS`)
selected the split and Warp cohorts and expanded the queue with the Station Spacecraft cohort
from the same pinned bulk. All 11 admitted Oracle IDs were absent from `blocked.tsv`,
`queue-exclusions.txt`, `partial-cards.tsv`, review maps and the live registry; each is
Commander-legal, present in the pinned bulk and `cards-validation.xml`, has a unique in-game
pinned record, and was unchecked in live `CARDS.md`. `Fast // Furious` was ejected during
revalidation because a same-name non-Commander Unknown Event split record makes presentation
source collection ambiguous; it was recorded under existing issue #563 in `blocked.tsv`.

Pinned inputs unchanged: bulk `oracle-cards.jsonl.gz` SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` (36,104 XML cards) and rulings
`build/campaign/source/rulings.jsonl.gz` SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

Pinned ruling counts: Class-F Shuttlecraft 13, Enterprise NX-01 13, Suurok-Class Science
Vessel 13, Oberth-Class Starship 13 (shared 2026-10-07 Station rulings); Nova Hellkite 0,
Mechanozoa 0, Memorial Team Leader 0, Weftstalker Ardent 0; Spite // Malice 7, Dead // Gone 7,
Status // Statue 7 (shared 2022-12-08 split rulings). Every ruling is dispositioned in its
family record and actual-card assertions.

## Review

Whole batch frozen with three independent read-only reviewer bundles dispatched in one message
(`build/campaign/queue-v198/review/`):

- `q198-01-station-spacecraft` bundle SHA-256
  `cdc7bf613844490d2f238208b5a2642e4af2c9e24d7d720e62e9b67fd77bbae0`: **approved for reviewed
  semantics**, no blocking defects or missing required evidence. Accepted non-blocking nits:
  Enterprise observation uses an already-tapped target rather than a live tap transition (typed
  Tap effect and shared engine paths cover it); Oberth checks `reveal: true` by typed shape;
  intermediate focused logs predate final formatting/lint cleanup (final prepare reran all 23
  tests).
- `q198-02-warp-creatures` bundle SHA-256
  `c45d1947b7d30923ac787785d556d976ece4f4c53a49f75d882098551dcd6b0e`: **approved for reviewed
  semantics**, no blocking defects or missing required evidence. Accepted non-blocking nits:
  Warp lifecycle test adjusts `turn_instance` directly, relying on unchanged shared warp tests
  for same-turn/foreign permission denial; intermediate registry log predates dead-code cleanup
  (final prepare reran all 23 tests).
- `q198-03-split-spells` bundle SHA-256
  `77daabc359f447b3ed7c2b2e7dfd016153685fdea7adf03a79a9fd988d430a9a`: **approved for reviewed
  semantics**, no blocking defects or missing required evidence. Accepted non-blocking nits:
  `source-index.tsv`/`cards.tsv` summarize split cards with front-face cost/type only (exact
  source JSON/RON/maps/tests carry both faces); family-record wording about face-name and
  outside-stack resolution was corrected to cite shared whole-registry/multiface checks;
  intermediate focused logs predate final cleanup (final prepare reran all 23 tests).

No round 2 was needed; only evidence/wording nits were accepted and recorded.

## Gates and delivery records

Combined full batch gate on the unchanged committed product tree
`4cef0f9bd0025a4ff0f4df498c78b36e0770f0c1` via `build/campaign/run-final-gate.sh`:

- Passing combined gate `verify-8004f167-dca0-4817-b47c-2459d2cfb33c` PASS exit 0:
  `build/campaign/queue-v198/evidence/gate-batch-v198.log` / `.exit`, summary
  `build/verification-logs/verify-8004f167-dca0-4817-b47c-2459d2cfb33c/summary.json`. Git diff
  check, Card Data Check and dependency boundary, every package format check, all-target Clippy
  and the full Rust suite passed: **14,693 passed / 0 failed / 1 ignored across 21 suites**
  (14,670 q197 baseline plus 23 new q198 tests: 18 scenario, 5 registry). Each family record and
  `status.tsv` carries the same batch-gate summary naming the batch and covered families. Pushed
  to `origin/card-campaign`; `git ls-remote` verified remote SHA
  `4cef0f9bd0025a4ff0f4df498c78b36e0770f0c1`.

## Evidence

- Intended red canary
  `build/campaign/queue-v198/evidence/20261219-031944-881-q198-red-canary.log` (cargo test exit
  101; wrapper `red-canary.exit` = 1; six simplest/hardest canaries failed with `MissingCard`
  before RON admission).
- Green canary `build/campaign/queue-v198/evidence/20261219-032904-226-q198-green-canary.log`
  (exit 0, 6/6).
- Focused scenario `build/campaign/queue-v198/evidence/20261219-041347-310-q198-scenario-tests.log`
  (exit 0, 18/18); focused registry
  `build/campaign/queue-v198/evidence/20261219-034559-277-q198-registry-tests.log` (exit 0, 5/5);
  frozen-content preparation re-ran all 23 tests.
- Preparation `prepare-card-batch-ba7cdb9e-78d2-4a6b-9e02-dbf9bac7309f` /
  `card-evidence-e14c536d-cc79-4e43-bdb2-218d15de5f44` (exit 0: format, canonical IDs,
  conformance, all 23 focused tests, authoring lint, 11 direct-RON maps with executable
  references, idempotent Refresh); summary
  `build/campaign/queue-v198/evidence/prepare-summary.log` / `prepare.exit`.
- Metadata Refresh `card-data-27c85af6-222a-49fe-9cef-644305972a55` (initial; idempotent
  `card-data-3ce150ea-83a3-4a00-a3ef-ebaca63ee87c` during preparation): 14 fingerprint rows
  (one per printed face), 11 checklist flips, implemented count 7252 -> 7263 full (8 partial
  unchanged); no unrelated drift. `git diff --check` passed at freeze and gate. Queue-v198
  review/evidence directories retained under `build/campaign/queue-v198/`.

## Next-session prep

The three-family session budget is reached; no fourth family was started. Read-only next-session
prep under `build/campaign/next/queue-v198-prep/` (`remaining-loose-ready.tsv`, `notes.md`) lists
21 unverified candidates after removing the queue-v198 cards from the previous pool plus the
newly blocked `Fast // Furious` row. Next session must read live state from disk and revalidate
before selecting. Likely follow-up cohorts noted there include additional-cost-or-pay
(Lightning Axe/Morkrut Behemoth), typecycling (Lórien Revealed/Troll of Khazad-dûm), Harmonize
(Wild Ride), the two-card TSR storage-land remnant (avoid fragmenting the cycle), hand-reveal
statics needing a reusable contract, and singleton utility leads; Station, Warp and split-card
definitions/maps/tests from queue-v198 are now available as reuse anchors. No new engine blocker
or issue was added beyond the existing #563 blocked row.
