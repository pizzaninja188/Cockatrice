# Handoff after queue-v204 (three families, 13 cards)

## Result

Three ready families, 13 cards, delivered on `card-campaign`:

- `q204-01-aura-return-restrictions` (3) — Cessation; Sluggishness; Undying Rage.
- `q204-02-self-activated-modifiers` (5) — Blighted Bat; Shriekdiver; Serpentine Kavu;
  Skyship Stalker; Savage Knuckleblade.
- `q204-03-activated-surveil-permanents` (5) — Rummaging Wizard; House Guildmage; Lunatic Pandora;
  D'Vana Tendi, Optimistic Ensign; Coastal Bulwark.

Product commits `c80be1a33c87a9542b77361c82621d95f25356dd` (13 handwritten RON definitions, 13
direct-RON review maps, two new test modules with existing harness registrations, 13 fingerprint
rows, 13 checklist flips, verified checklist count 7346 -> 7359) and
`3742e09a2b61e2eb0612a0c9293ea8f3af722852` (shared test exclusion-list update for the two newly
admitted q204-03 cards) were pushed to `origin/card-campaign`; `git ls-remote` verified remote SHA
`3742e09a2b61e2eb0612a0c9293ea8f3af722852`. The delivery-record commit follows on the same branch.
The session's three-family budget is reached; no fourth family was started.

No production engine, protobuf, relay or client code changed. No shared conformance fixture
changed. One existing shared test changed: `tricerules/tricerules-cards/tests/issue_454_activated_surveil.rs`
had listed `lunatic_pandora` and `coastal_bulwark` among identities that must remain unregistered
because they printed unsupported clauses; after admitting both cards, the exclusion list was
updated to retain only `laser_screwdriver` (and its name) in commit `3742e09a2`. Manual/GUI
acceptance is **N/A** for all three families (shared engine surfaces only; no new interactive,
networking, privacy or physical-identity path).

All mechanics reuse existing typed support:

- Aura return restrictions (3): Cessation `{2}{W}` (`cant_attack`), Sluggishness `{1}{R}`
  (`cant_block`), Undying Rage `{2}{R}` (+2/+2 and `cant_block`) are Auras with `AuraAttach`, one
  `AttachedModifier`, and one `WhenSelfDies` → `ReturnTriggeredCard(Graveyard, AbilitySource,
  Hand)` trigger. Tests cover exact costs/underfunded casts, legal creature vs illegal land
  target, attack/block restrictions including an opponent's enchanted creature, static modifier
  and cleanup/removal, return after destruction and after the enchanted creature dies, owner-vs-
  controller hand destination, and the pinned Undying Rage 2022-12-08 illegal-target fizzle
  ruling (all three fizzle from the stack without returning).
- Self-activated modifiers (5): Blighted Bat and Shriekdiver `{2}{B}` 2/1 Flying (`{1}`: self
  haste), Serpentine Kavu `{4}{G}` 4/4 (`{R}`: self haste; G/R color identity), Skyship Stalker
  `{2}{R}{R}` 3/3 Flying (three independent `{R}` abilities: +1/+0, first strike, haste), Savage
  Knuckleblade `{G}{U}{R}` 4/4 (`{2}{G}` +2/+2 once each turn, `{2}{U}` self-bounce to owner's
  hand, `{R}` haste). Tests cover exact casts/activations with pool assertions and underfunded
  rejections, printed bodies/keywords, self-only effects, cleanup expiry, once-per-turn limit
  reset, owner-vs-controller self-bounce, and rejection of noncontroller P1 activation of every
  one of the nine abilities.
- Activated surveil permanents (5): Rummaging Wizard `{3}{U}` (`{2}{U}` surveil 1);
  House Guildmage `{U}{B}` (`{1}{U},{T}` `SkipNextUntap` target creature; `{2}{B},{T}` surveil
  2); Lunatic Pandora `{1}` Legendary Artifact (`{2},{T}` surveil 1; `{6},{T},SacrificeSelf`
  destroy target nonland permanent); D'Vana Tendi `{1}{G/U}{G/U}` Legendary 2/4 (`{T}` untap
  another target permanent; `{3}` surveil 1 while tapped or untapped); Coastal Bulwark `{2}`
  Artifact Creature 1/3 Defender (+2/+0 while controlling an Island; `{2},{T}` surveil 1).
  Tests cover exact costs/underfunded/tapped rejections, hybrid payments both ways and colorless
  rejection, private surveil choices (keep, put, reorder, put both), stale/illegal/empty/player
  target handling with explicit `TargetRefKind::Player`, self-target fizzle after sacrifice,
  owner graveyard destination including P1-owned/P0-controlled target, all three pinned House
  Guildmage rulings, Defender and Island-conditional modifier including opponent Island/nonstack.

## Queue expansion and revalidation

Queue-v203 was exhausted at starting head `d92769115`. Queue-v204 was expanded under
`build/campaign/queue-v204/` from fresh pinned bulk reads; all 13 admitted Oracle IDs were absent
from `blocked.tsv`, `queue-exclusions.txt`, `partial-cards.tsv`, live review maps and live registry
(including generated/multiface data); each is Commander-legal, present in the pinned bulk and
`build/campaign/source/cards-validation.xml`, unique in-game, normal single-face, and was unchecked
in live `CARDS.md`. `revalidate.py`/`revalidation.tsv` recorded 13 PASS rows with exact
source/rulings snapshots under `build/campaign/queue-v204/families/<family>/source/` and
`rulings/`.

Pinned inputs unchanged: bulk `oracle-cards.jsonl.gz` SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` (36,104 XML cards) and rulings
`build/campaign/source/rulings.jsonl.gz` SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Undying Rage 1; House Guildmage 3; all other eleven cards 0.

## Review

Whole batch frozen with three independent read-only reviewer bundles dispatched in one message in
round 1 (`build/campaign/queue-v204/review/`):

- `q204-01-aura-return-restrictions` round 1 bundle SHA-256
  `301c78a6835249af9e926ffa2a683267cc5c3d2239e2b414f895ccfbc83f7de9`: **approved for reviewed
  semantics**, no blocking defects, no missing evidence; no optional improvements.
- `q204-02-self-activated-modifiers` round 1 bundle SHA-256
  `c499bc279628efe04a57d9e6b1de9c63f9e4c9a20bb6f948d9e82e76ce9aaab5`: **changes required
  (evidence-only)** — no noncontroller activation rejection for any of the five cards/nine
  abilities; Savage Knuckleblade's `{R}` and `{2}{U}` runtime pools not independently asserted.
  Fixed with the new foreign-controller test, explicit pool-zero assertions, map fixtures,
  family-record update and refreshed evidence; no RON/span/typed-path/registry semantics changed.
  Round 2 delta bundle SHA-256
  `2b77469c9f986bc876384d944b61aa610ec26f31439f63a9d33b84c854b3f64d`: **approved for reviewed
  semantics**, no blocking defects, no missing evidence. Accepted non-blocking wording nits fixed
  without another review: family record now says "exact `{2}{U}` pool" rather than "hybrid-cast
  pool", and its unchanged-characteristics wording was narrowed to the asserted P/T and absence of
  granted haste/first strike.
- `q204-03-activated-surveil-permanents` round 1 bundle SHA-256
  `508ff986aa0461f5b6db46114c9fbcd1a1fa1a9b228eda6ac37bd6f8e6ffceb2`: **changes required
  (evidence-only)** — missing empty/player-target rejection for three targeted abilities, missing
  owner-vs-controller graveyard destination/foreign-control destroy path for Lunatic Pandora,
  House Guildmage ordering test not proving a reorder, incomplete atomic rejection assertions.
  Fixed with the explicit-player-target rejection test, owner-graveyard assertions and
  P1-owned/P0-controlled destroy case, proven reorder `[top[1], top[0], top[2]]`, complete
  tap/battlefield/stack rejection assertions, updated maps/family record/focused manifest and
  refreshed evidence. Round 2 delta bundle SHA-256
  `65c0c2cd1182d6d17b0be4798bc66eb1d199d614ba92e4e0a3406bd3ed1585ea`: **approved for reviewed
  semantics**, no blocking defects, no missing evidence. Accepted non-blocking nits without
  another review: transient failed scenario log `20261221-113909` remains preserved (superseded by
  green `20261221-114700`), and the foreign-control subcase repeats owner-graveyard assertions
  harmlessly.

No third review round was opened. The round-2 bundles were frozen beside the preserved round-1
bundles and verified by manifest hash.

## Gates and delivery records

First full batch gate attempt
`build/campaign/queue-v204/evidence/20261221-121356-q204-gate-batch-v204.log` (on product commit
`c80be1a33`) exited 101 at the pre-existing shared test
`issue_454_activated_surveil::issue_454_excluded_two_mana_identities_stay_unregistered`, which
still asserted that Lunatic Pandora and Coastal Bulwark must stay unregistered. The exclusion list
was updated in follow-up commit `3742e09a2` to leave only Laser Screwdriver (a mechanical
admission-bookkeeping shared-test update; no card semantics or q204 card expectations changed),
and the focused regression
`build/campaign/queue-v204/evidence/20261221-123919-q204-issue454-surveil-regression.log` passed
exit 0 (6/6).

Full batch gate on committed final product tree
`3742e09a2b61e2eb0612a0c9293ea8f3af722852` via `build/campaign/run-final-gate.sh`:

- Passing gate `verify-af2c2dba-8bf6-486d-8c48-d4835263bed2` PASS exit 0
  (`build/campaign/queue-v204/evidence/20261221-124223-q204-gate-batch-v204.log`, summary
  `build/verification-logs/verify-af2c2dba-8bf6-486d-8c48-d4835263bed2/summary.json`): Git diff
  check, Card Data Check and dependency boundary, every package format check, all-target Clippy
  and the full Rust suite passed: **14,846 passed / 0 failed / 1 ignored across 21 suites**. The
  gate was a full (not routine narrow RON) gate because of the shared-test update and covers
  `q204-01-aura-return-restrictions`, `q204-02-self-activated-modifiers` and
  `q204-03-activated-surveil-permanents` (13 cards). Product commits `c80be1a33` + `3742e09a2`
  were pushed to `origin/card-campaign`; `git ls-remote` verified remote SHA
  `3742e09a2b61e2eb0612a0c9293ea8f3af722852`. Each family record and `status.tsv` carry the same
  batch-gate summary naming the batch and all three covered families.

## Evidence

- Red canary `build/campaign/queue-v204/evidence/20261221-101528-q204-red-canaries.log` (exit 101;
  all six canaries failed before RON admission).
- Green canary `build/campaign/queue-v204/evidence/20261221-102610-q204-green-canaries.log`
  (exit 0, 6/6).
- Final focused scenario `build/campaign/queue-v204/evidence/20261221-114700-q204-scenario-tests.log`
  (exit 0, 26/26) and focused registry
  `build/campaign/queue-v204/evidence/20261221-120855-q204-registry-tests.log` (exit 0, 5/5).
- Focused shared-test regression
  `build/campaign/queue-v204/evidence/20261221-123919-q204-issue454-surveil-regression.log`
  (exit 0, 6/6).
- Final preparation summary
  `build/campaign/queue-v204/evidence/20261221-115407-q204-prepare.log` (exit 0: formatting,
  canonical IDs, conformance, all 31 focused exact tests, authoring lint, 4,976 direct-RON maps
  with executable references, idempotent Refresh and refreshed checklist validation; logs under
  `build/verification-logs/prepare-card-batch-0ae09284-3039-4f3e-addd-0c59fa64d25a/`).
- Metadata Refresh added 13 fingerprint rows and 13 checklist flips (7346 -> 7359), no unrelated
  drift. Earlier failed/intermediate attempts are retained under
  `build/campaign/queue-v204/evidence/`.

## Next-session prep

The three-family session budget is reached; no fourth family was started. Read-only unverified
next-session notes were prepared under `build/campaign/next/queue-v204-prep/notes.md`. Next
session must revalidate against live state before selecting and must not treat this prep as
verified.
