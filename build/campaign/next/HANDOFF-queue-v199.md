# Handoff after queue-v199 (three families, 15 cards)

## Result

Three ready families, 15 cards, delivered on `card-campaign`:

- `q199-01-additional-cost-or-pay` (5) — Bayou Groff; Lightning Axe; Morkrut Behemoth;
  Lash of the Balrog; Silence the Echo.
- `q199-02-typecycling-riders` (5) — Lórien Revealed; Ice Flan; Oliphaunt;
  Stockman, Mad Fly-entist; Troll of Khazad-dûm.
- `q199-03-regenerate-auras` (5) — Jolrael's Favor; The Brute; Blessing of Leeches;
  Dark Privilege; Keldon Mantle.

Product commit `457418922ed6ab18eabe14d834613e9e15e45abd` (15 handwritten RON definitions, 15
direct-RON review maps, two new test modules with existing harness registrations, 15
fingerprint rows, 15 checklist flips, implemented count 7263 -> 7278 full with 8 partial
unchanged, plus five new `blocked.tsv` rows) was pushed to `origin/card-campaign`; `git
ls-remote` verified remote SHA `457418922ed6ab18eabe14d834613e9e15e45abd`. The delivery-record
commit follows on the same branch. The session's three-family budget is reached; no fourth
family was started.

No production engine, protobuf, relay or client code changed. No shared conformance fixture or
shared semantic contract changed; the two new test modules were added to the existing scenario
and mechanic_registry harnesses. Manual/GUI acceptance is **N/A** for all three families
(shared engine surfaces only; no new interactive, networking, privacy or physical-identity
path).

All mechanics reuse existing typed support:

- Additional cost or pay (5): all five use one announced `cast_cost_groups` entry offering a
  sacrifice or discard alternative followed by a fixed mana alternative (`SacrificePermanent`
  with creature or creature-or-planeswalker filter, `DiscardCard`, and fixed `Mana`), plus one
  printed spell/creature clause: Bayou Groff 5/4 for `{1}{G}`; Lightning Axe 5 damage to a
  creature for `{R}`; Morkrut Behemoth 7/6 Menace for `{4}{B}`; Lash of the Balrog destroy a
  creature for `{B}`; Silence the Echo destroy a creature or planeswalker for `{1}{B}`. Tests
  cover sacrifice/discard and mana branches, exact costs and receipts, all six Silence cost/
  target combinations, own-artifact/opponent-permanent/land/player invalid choices, discard,
  Menace combat, atomic underfunded/two-option rejections, stale-target fizzles and printed mana
  value 1 for Lightning Axe. Pinned rulings (Bayou Groff 2, Lightning Axe 1, Morkrut Behemoth 0,
  Lash of the Balrog 2, Silence the Echo 0) are dispositioned in the family record and tests.
- Typecycling riders (5): all five reuse the shipped hand-zone typecycling activated-ability
  shape with exact land-subtype search, reveal and shuffle, plus one printed rider: Lórien
  Revealed draws three and Islandcycles `{1}`; Ice Flan is a 5/4 entry tap-plus-stun on an
  opponent artifact or creature and Islandcycles `{2}`; Oliphaunt is a 6/4 Trample attacker
  giving another controlled creature +2/+0 and Trample until cleanup and Mountaincycles `{1}`;
  Stockman, Mad Fly-entist is a legendary 3/4 Flying with ordered ETB draw-then-discard and
  Islandcycles `{2}`; Troll of Khazad-dûm is a 6/5 minimum-three-blockers creature and
  Swampcycles `{1}`. Tests cover exact costs, subtype filters including nonbasic lands, no draw,
  decline, reveal, stale-generation/underfunded rejections, opponent-zone preservation, entry
  and attack triggers, combat restriction and Hekma Sentinels' cycling observer. Pinned ruling
  counts: Lórien Revealed 2, Ice Flan 0, Oliphaunt 2, Stockman, Mad Fly-entist 0, Troll of
  Khazad-dûm 2; both shared typecycling rulings are dispositioned, with the activation-
  prohibition half recorded as N/A (engine prohibition reaches only battlefield abilities,
  never hand-zone typecycling) per Twisted Abomination precedent.
- Regenerate Auras (5): all five are `Enchantment — Aura` with `AuraAttach` and one top-level
  `Regenerate(AttachedObject)` ability plus a printed rider: Jolrael's Favor Flash + `{1}{G}`;
  The Brute +1/+0 and `{R}{R}{R}`; Blessing of Leeches Flash, controller-upkeep lose 1 life and
  `{0}`; Dark Privilege +1/+1 and sacrifice-a-creature cost; Keldon Mantle `{B}` regenerate,
  `{R}` +1/+0 until end of turn and `{G}` Trample until end of turn. Tests cover Flash timing,
  attachment, mana and sacrifice costs, shield replacement/expiry, modifiers, upkeep trigger,
  invalid land/stale/opponent targets, cleanup expiry and underfunded rejections. All five have
  zero pinned rulings.

## Queue expansion and revalidation

Queue-v198 was exhausted at the starting head. A fresh read of the documented remaining pool
(`build/campaign/next/queue-v198-prep/remaining-loose-ready.tsv`) plus exact pinned bulk/rulings
revalidation (`build/campaign/queue-v199/revalidate.py`, `revalidation.tsv`, all 15 `PASS`)
selected the additional-cost, typecycling and regenerate-aura cohorts from the same pinned bulk.
All 15 admitted Oracle IDs were absent from `blocked.tsv`, `queue-exclusions.txt`,
`partial-cards.tsv`, review maps and the live registry; each is Commander-legal, present in the
pinned bulk and `cards-validation.xml`, has a unique in-game pinned record, and was unchecked in
live `CARDS.md`. Deferred Harmonize leads were not admitted partially; blockers were recorded in
`blocked.tsv`: Glacial Dragonhunt under existing #392, Synchronized Charge under existing #385,
Songcrafter Mage under existing #366, and Nature's Rhythm + Zenith Festival under new capability
issue #565 (https://github.com/pizzaninja188/Cockatrice/issues/565). No engine or
authoring-tooling changes were attempted.

Pinned inputs unchanged: bulk `oracle-cards.jsonl.gz` SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` (36,104 XML cards) and rulings
`build/campaign/source/rulings.jsonl.gz` SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Review

Whole batch frozen with three independent read-only reviewer bundles dispatched in one message
in round 1 (`build/campaign/queue-v199/review/`), followed by one round-2 delta bundle per family:

- `q199-01-additional-cost-or-pay` round 1 bundle SHA-256
  `9569c0f141f351eb5a1d52b8a3cca84255064eda85ccb12cd9d19666c70be0d6`: **changes required**
  (freeze script hard-coded q198 test paths; missing Silence six-combination/invalid-sacrifice
  and Bayou/Lash sacrifice-filter assertions). Fixes: `freeze_v199.py` now bundles the actual
  q199 scenario/registry test modules; scenario tests cover all six Silence cost/target
  combinations, own-artifact/opponent-creature/planeswalker invalid sacrifices for Silence, own
  artifact rejection for Bayou Groff, and own artifact/opponent creature rejection for Lash; maps
  and family record coverage updated. Round 2 delta bundle SHA-256
  `42ec7813bc2a2984cbb7e7738f1e365b18845b65f3f31cd5fda937d7cb6896b7`: **approved for reviewed
  semantics**, no blocking defects or missing required evidence.
- `q199-02-typecycling-riders` round 1 bundle SHA-256
  `71b31a7384b4c9d7517d2007af92051edd872a4ab9807a822cce6f277b78fa36`: **changes required**
  (same freeze-script q198 test-module path bug). Non-blocking nits accepted and fixed: Stockman
  scenario snapshots and asserts opponent hand/library unchanged; typecycling ruling comments
  and family record state the activation-prohibition half is N/A (Twisted Abomination
  precedent) while Hekma Sentinels exercises the cycling/discard trigger; Stockman map coverage
  notes opponent zones unchanged. Round 2 delta bundle SHA-256
  `5023e4eda0162dc318312fa8c2727375425f71a95908ef0f44402cec4458eb6c`: **approved for reviewed
  semantics**, no blocking defects or missing required evidence. Accepted non-blocking nit:
  `stockman,_mad_fly-entist.json` wording noted shared cycling coverage (fixed after delta review
  without a third round).
- `q199-03-regenerate-auras` round 1 bundle SHA-256
  `9e7cd14a9c911474b4b75ffc4f1e5f8ac4652c83cc708cb804fd169194035f70`: **approved for reviewed
  semantics**, no blocking defects, no missing required evidence (final gate pending). The
  corrected freeze script then included the actual q199 test modules; no RON, map or test file
  changed. Round 2 delta bundle SHA-256
  `c9dd6253a9ad0572c63383e7ea3197033cdd1ee4e7ff5e55f6398dd4d70e2007`: **approved for reviewed
  semantics**.

Audit-trail note: pre-fix round-1 bundle files on disk were overwritten during re-freeze;
original hashes/findings are preserved in `build/campaign/queue-v199/delta-review-brief.md` and
the round-2 bundles/family records.

## Gates and delivery records

Combined full batch gate on the unchanged committed product tree
`457418922ed6ab18eabe14d834613e9e15e45abd` via `build/campaign/run-final-gate.sh`:

- Passing combined gate `verify-c5fb0543-4f07-473d-955a-29eb4036d9b5` PASS exit 0:
  `build/campaign/queue-v199/evidence/gate-batch-v199.log` / `.exit`, summary
  `build/verification-logs/verify-c5fb0543-4f07-473d-955a-29eb4036d9b5/summary.json`. Git diff
  check, Card Data Check and dependency boundary, every package format check, all-target Clippy
  and the full Rust suite passed: **14,716 passed / 0 failed / 1 ignored across 21 suites**
  (14,693 q198 baseline plus 23 new q199 tests: 18 scenario, 5 registry). Each family record and
  `status.tsv` carries the same batch-gate summary naming the batch and covered families.
  Pushed to `origin/card-campaign`; `git ls-remote` verified remote SHA
  `457418922ed6ab18eabe14d834613e9e15e45abd`.
- Earlier gate attempt timed out at the external 3600s tool limit while the Rust test suite was
  compiling; its completed environment, diff, CardData, dependency-boundary, formatting and
  Clippy steps passed in
  `build/verification-logs/verify-fd37a8d8-c52e-47eb-adf1-3299ce24f2ab/` and its partial log is
  retained as `build/campaign/queue-v199/evidence/gate-batch-v199-attempt1-timeout.log`. No
  Cargo processes remained and the tree was unchanged; the rerun above passed.

## Evidence

- Intended red canary `build/campaign/queue-v199/evidence/20261219-053446-111-q199-red-canary.log`
  (wrapper exit 1; six simplest/hardest canaries failed 6/6 with `MissingCard` before RON
  admission).
- Green canary `build/campaign/queue-v199/evidence/20261219-054410-974-q199-green-canary.log`
  (exit 0, 6/6).
- Focused scenario `build/campaign/queue-v199/evidence/20261219-070139-012-q199-scenario-tests.log`
  (exit 0, 18/18); focused registry
  `build/campaign/queue-v199/evidence/20261219-070850-036-q199-registry-tests.log` (exit 0, 5/5).
- Preparation `prepare-card-batch-baf9a8f7-2790-43f8-ad28-6a1ebe264361` /
  `card-evidence-86c875c7-bf96-4522-89a9-ff1451a089df` (exit 0: format, canonical IDs,
  conformance, all 23 focused tests, authoring lint, 15 direct-RON maps with executable
  references, idempotent Refresh); summary
  `build/campaign/queue-v199/evidence/20261219-070920-338-q199-prepare.log`.
- Metadata Refresh `card-data-b1bbfb59-f84c-4235-b73e-50897f369cc2` (initial; idempotent
  `card-data-003bcb41-7e35-4dfb-951a-5836e46d4ae1` during preparation): 15 fingerprint rows, 15
  checklist flips, implemented count 7263 -> 7278 full (8 partial unchanged); no unrelated
  drift. Queue-v199 review/evidence directories retained under `build/campaign/queue-v199/`.

## Next-session prep

The three-family session budget is reached; no fourth family was started. Read-only
next-session prep under `build/campaign/next/queue-v199-prep/` (`remaining-loose-ready.tsv`,
`notes.md`) lists 16 unverified candidates after removing the five queue-v199 cards from the
previous remaining pool. Next session must read live state from disk and revalidate before
selecting. Likely follow-up leads noted there include Harmonize singleton Wild Ride (with
Channeled Dragonfire noted as an unverified supported companion), the two-card TSR storage-land
remnant (avoid fragmenting the cycle), hand-reveal statics needing a reusable contract, and
singleton utility leads; additional-cost/typecycling/regenerate-aura definitions/maps/tests from
queue-v199 are now available as reuse anchors. Five deferred Harmonize cards are recorded in
`blocked.tsv` under existing #392/#385/#366 and new #565.
