# Handoff after queue-v201 (three families, 20 cards)

## Result

Three ready families, 20 cards, delivered on `card-campaign`:

- `q201-01-subtype-anthem-lords` (10) — Wizened Cenn; Chief of the Edge; Chief of the Scale;
  Gallows Warden; Veteran Armorsmith; Veteran Swordsmith; Kobold Taskmaster;
  Kobold Drill Sergeant; Rageblood Shaman; Sunrise Sovereign.
- `q201-02-aura-modifiers` (5) — Crippling Blight; Cagemail; Maniacal Rage; Serra's Embrace;
  Zephid's Embrace.
- `q201-03-toughness-anthems` (5) — Fortifying Provisions; Angelic Shield; Spidersilk Armor;
  Builder's Blessing; Castle.

Product commit `9f8a8311a15468062d5fefad18a8dbaf52b72ee7` (20 handwritten RON definitions, 20
direct-RON review maps, two new test modules with existing harness registrations, 20 fingerprint
rows, 20 checklist flips, verified checklist count 7292 -> 7312, no new `blocked.tsv` row) was
pushed to `origin/card-campaign`; `git ls-remote` verified remote SHA
`9f8a8311a15468062d5fefad18a8dbaf52b72ee7`. Note `builders_blessing.ron` and its review map
collide with the ignored `build*` pattern and required `git add -f`. The delivery-record commit
follows on the same branch. The session's three-family budget is reached; no fourth family was
started.

No production engine, protobuf, relay or client code changed. No shared conformance fixture or
shared semantic contract changed; the two new test modules were added to the existing scenario
and mechanic_registry harnesses. Manual/GUI acceptance is **N/A** for all three families (shared
engine surfaces only; no new interactive, networking, privacy or physical-identity path).

All mechanics reuse existing typed support:

- Subtype-anthem lords (10): each is a normal creature with one controller-scoped
  `AnthemPt` (`controller: YouControl`, `exclude_self: true`) scoped to one printed creature
  subtype with the exact printed P/T deltas; Kobold Drill Sergeant, Rageblood Shaman and
  Sunrise Sovereign add a same-filter `AnthemKeyword` Trample grant on the same or second
  printed Oracle line; Gallows Warden and Rageblood Shaman print Flying/Trample. Tests cover
  exact costs/bodies/keywords, subtype-only controlled scope, self-exclusion, nonmatching and
  opponent creatures untouched, dynamic later entries, stacking of two copies, source-leaving
  cleanup, and underfunded cast rejection. All ten have zero pinned rulings.
- Aura modifiers (5): each is `Enchantment — Aura` with `AuraAttach` and one
  `AttachedModifier` combining a printed P/T delta with keyword grants (Flying/Vigilance,
  Flying/Shroud) or one printed combat restriction flag (can't block / can't attack). Tests
  cover exact costs, attachment, P/T deltas, keyword grants, actual combat attack/block
  restrictions, shroud target rejection for controller and opponent, noncreature and
  underfunded rejection without mana spend, stale target fizzle into the Aura owner's
  graveyard, and modifier removal on leaving. All five have zero pinned rulings.
- Toughness-anthem Enchantments (5): Fortifying Provisions (controller-wide `AnthemPt` +0/+1
  plus mandatory entry `CreateTokens(food, 1)`), Angelic Shield (`AnthemPt` +0/+1 plus
  `SacrificeSelf` activated `ReturnToOwnersHand(Chosen(Creature))` with one target group),
  Spidersilk Armor (shared-line controller-wide `AnthemPt` +0/+1 and `AnthemKeyword` Reach),
  Builder's Blessing and Castle (controller-wide `AnthemPt` matching untapped creatures,
  +0/+2). Tests cover exact costs, controller-only scope, untapped-only dynamic reevaluation,
  reach, later entries and source-leaving cleanup, underfunded rejection, Food token
  identity/controller/consumption and all three pinned 2024-11-08 rulings (first flavor remark
  N/A; Food artifact type not creature type; single Food cannot pay multiple costs), and
  Angelic Shield's sacrifice-as-cost ruling 2009-10-01 (source leaves immediately, anthem bonus
  drops while ability is on the stack, a damaged 1/1 dies under state-based actions before
  return and the return fizzles, plus successful own/opponent bounce). Spidersilk Armor,
  Builder's Blessing and Castle have zero pinned rulings.

## Queue expansion and revalidation

Queue-v200 was exhausted at the starting head `672b2fb43`. Queue-v201 was expanded under
`build/campaign/queue-v201/` from fresh pinned bulk reads; all 20 admitted Oracle IDs were
absent from `blocked.tsv`, `queue-exclusions.txt`, `partial-cards.tsv`, review maps and the
live registry (including generated/multiface data); each is Commander-legal, present in the
pinned bulk and `cards-validation.xml`, has a unique in-game pinned record, is normal
single-face, and was unchecked in live `CARDS.md`. `build/campaign/queue-v201/revalidate.py` /
`revalidation.tsv` recorded 20 PASS rows with exact source/rulings snapshots under
`build/campaign/queue-v201/families/<family>/source/` and `rulings/`.

Pinned inputs unchanged: bulk `oracle-cards.jsonl.gz` SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` (36,104 XML cards) and rulings
`build/campaign/source/rulings.jsonl.gz` SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Review

Whole batch frozen with three independent read-only reviewer bundles dispatched in one message
in round 1 (`build/campaign/queue-v201/review/`):

- `q201-01-subtype-anthem-lords` round 1 bundle SHA-256
  `b14cb7140de6221256dc209fdb620fe9bd0240ae758ad52a322754f45ab0eeb8`: **approved for reviewed
  semantics**, no blocking defects, no missing required evidence. Optional non-blocking nits
  (unused-ish subtype test field, possible extra wrong-color/multi-subtype cases, two map
  symbol names) deferred as optional polish after green.
- `q201-02-aura-modifiers` round 1 bundle SHA-256
  `66883c8d538259286d41ab4f21d11eb7b706534e34d5e2892ad0b17f0ab5b09c`: **approved for reviewed
  semantics**, no blocking defects, no missing required evidence. Optional non-blocking
  robustness nits (positive blocker control; opposing keyword-absence assertion) deferred after
  green.
- `q201-03-toughness-anthems` round 1 bundle SHA-256
  `9ba1755caa00f3fedb2d9e4225a73b283bbc7454acbf013719fd5e0b8b3ab2ec`: **approved for reviewed
  semantics**, no blocking defects, no missing required evidence. Accepted non-blocking nit
  fixed without another review: the `fortifying_provisions.ron` comment and family-record
  analogue attribution now name Vinereap Mentor's entry trigger only (Mintstrosity has a dies
  trigger); comment/documentation wording only, with no semantics, map, test, fingerprint or
  checklist change. The indirect disposition of Food ruling (3) was accepted as adequate.

No blocking defects required a round-2 delta review and no third round was opened.

## Gates and delivery records

Combined full batch gate on the unchanged committed product tree
`9f8a8311a15468062d5fefad18a8dbaf52b72ee7` via `build/campaign/run-final-gate.sh`:

- Passing combined gate `verify-0ac9776e-9130-4ee0-b168-619f6ff02b48` PASS exit 0:
  `build/campaign/queue-v201/evidence/20261220-202037-511-gate-batch-v201.log`, summary
  `build/verification-logs/verify-0ac9776e-9130-4ee0-b168-619f6ff02b48/summary.json`. Git diff
  check, Card Data Check and dependency boundary, every package format check, all-target Clippy
  and the full Rust suite passed: **14,761 passed / 0 failed / 1 ignored across 21 suites**.
  Each family record and `status.tsv` carries the same batch-gate summary naming the batch and
  all three covered families. Product commit `9f8a8311a15468062d5fefad18a8dbaf52b72ee7` was
  pushed to `origin/card-campaign`; `git ls-remote` verified that remote SHA.

## Evidence

- Red canary `build/campaign/queue-v201/evidence/20261219-120025-106-q201-red-canary.log`
  (wrapper exit 1; 6/6 canaries failed with `MissingCard` before RON admission).
- Green simplest canaries:
  `build/campaign/queue-v201/evidence/20261219-121353-868-q201-green-canaries-simplest.log`,
  `20261219-122338-917-q201-green-canaries-simplest-auras.log`,
  `20261219-122339-758-q201-green-canaries-simplest-anthems.log`; hardest/all canaries
  `20261219-122357-043-q201-green-canaries.log` (exit 0, 6/6).
- Focused scenario `build/campaign/queue-v201/evidence/20261219-124440-973-q201-scenario-tests.log`
  (exit 0, 17/17); focused registry
  `build/campaign/queue-v201/evidence/20261219-125819-867-q201-registry-tests.log`
  (exit 0, 5/5). Final preparation summary
  `build/campaign/queue-v201/evidence/20261219-132438-089-q201-prepare.log` (exit 0: formatting,
  canonical IDs, conformance, all 22 focused exact tests, authoring lint, 20 direct-RON maps with
  executable references, idempotent Refresh and refreshed checklist validation). Earlier failed
  formatting/map-list invocation logs remain in `build/verification-logs/` as historical
  attempts.
- Metadata Refresh `card-data-8f9fb30f-e890-4d7e-bcec-9395d1ecfa3a` during preparation was
  idempotent; initial refresh
  `build/campaign/queue-v201/evidence/20261219-125441-270-q201-refresh-metadata.log` added 20
  fingerprint rows and 20 checklist flips (7292 -> 7312), no unrelated drift.

## Next-session prep

The three-family session budget is reached; no fourth family was started. Read-only next-session
notes were prepared under `build/campaign/next/queue-v201-prep/notes.md` (unverified): remaining
same-shape subtype lords, Aura modifiers, toughness anthems, an attack-trigger pump cohort
(Eel-Hounds, Burrenton Shield-Bearers, Seedpod Squire, Marshal of the Lost, Haunted Hellride),
a snow `{S}` simple activated cohort (verify primitives), and singleton leads (Claws of Wirewood,
Decisive Denial, Magus of the Jar, Rummaging Wizard, Shivan Gorge, Trespassing Souleater,
Wild Ride, Wilson Refined Grizzly, Primal Forcemage). Remaining TSR storage lands still must not
be fragmented into a two-card remnant, and the remaining Harmonize pair is below band. Next
session must revalidate against live state before selecting and must not treat this prep as
verified.
