# Handoff after queue-v187 (three families, 11 cards)

## Result

Three ready families, 11 cards, delivered on `card-campaign`:

- `q187-01-counter-card-selection-modal` (3) — Soul Read; Supreme Will; Confounding Riddle.
- `q187-02-five-charms` (5) — Crosis's Charm; Darigaaz's Charm; Esper Charm; Izzet Charm;
  Sultai Charm.
- `q187-03-rebound-spells` (3) — Fantastic Elasticity; Into the Time Vortex;
  It's Clobberin' Time!.

Product commits `17d6ee0ff63fbdea7e51390b64566f22b5b9a88e` (11 card definitions, 11 direct-RON
review maps, two new test modules and their harness registrations, 11 presentation fingerprint
rows, 11 checklist flips) and `f9c410132f494ffb0d85c6a86ef0fa3c018a5481` (stale shared-test
negative assertion update in `tricerules/tricerules-cards/tests/issue_426_one_mode_modal.rs` after
Confounding Riddle admission) were pushed to `origin/card-campaign`; `git ls-remote` verified the
remote at `f9c410132f494ffb0d85c6a86ef0fa3c018a5481`. This delivery-record commit follows on the
same branch. The session's three-family budget is reached, so this run stops here; no fourth
family was started.

No production engine, protobuf, relay or client code changed. No shared conformance fixture or
shared semantic contract changed. One stale shared test assertion was updated: issue #426's
one-mode modal test had retained Confounding Riddle as unregistered because its look-four mode
lacked a shipped destination shape; `LookChooseOneToHandRestToGraveyard` has since shipped for
Forbidden Alchemy/Glimpse the Future (including count 4), so the negative assertion was obsolete.
Threading that shared-test update through the delivery workflow required an individual full gate
for `q187-01-counter-card-selection-modal` plus the combined batch gate for
`q187-02-five-charms` and `q187-03-rebound-spells` on the same unchanged tree.

All mechanics reuse existing typed support:
- Counter/card-selection modal trio (3): one choose-one `modal_spell` each. Soul Read (soft counter
  unless pays {4}, or draw two), Supreme Will (soft counter unless pays {3}, or private top-four
  look choosing one to hand and ordering the rest to the bottom), Confounding Riddle (private
  top-four look choosing one to hand and ordering the rest into the graveyard, or soft counter
  unless pays {4}). Actual-card scenarios cover exact costs, both payment decline/pay outcomes
  with the targeted spell controller as decider, stale counter targets fizzling without the
  unchosen draw/look mode, private look/no reveal/no draw, exact hand/library/zone count deltas,
  chosen bottom ordering, short-library clamping, illegal/missing/zero-mode and underfunded
  rejection, and opponent-zone preservation.
- Five charms (5): three-mode choose-one templates. Crosis's Charm (bounce any permanent / destroy
  nonblack creature without regeneration / destroy artifact, including colorless-is-nonblack and
  regeneration-shield bypass), Darigaaz's Charm (return creature card from own graveyard / 3 damage
  to any target / +3/+3 until cleanup), Esper Charm (destroy enchantment / draw two / target
  player discards two with affected-player chooser and self/opponent scope), Izzet Charm (counter
  noncreature spell unless pays {2} / 2 damage to creature / draw two then discard two while
  resolving), Sultai Charm (destroy monocolored creature / destroy artifact or enchantment / draw
  two then discard one). All modes, target filters, stale/illegal/missing/zero-mode and underfunded
  paths, exact counts/destinations/player scope, and all pinned Esper/Izzet/Sultai rulings are
  exercised/dispositioned.
- Rebound spells (3): Fantastic Elasticity (modal bounce nonland permanent or return
  instant/sorcery from own graveyard; Rebound), Into the Time Vortex (Cascade / Rebound with no
  other resolution payload), It's Clobberin' Time! (modal power-damage from own creature to
  opponent-controlled creature with two distinct target groups or destroy artifact/enchantment;
  Rebound; target controller fixed to `TargetController::Opponent` in review). Scenarios cover
  hand-cast Rebound exile, free next-upkeep recast with fresh mode/target choices, decline/no-retry
  next-upkeep checks, fizzled/countered no-Rebound next-upkeep checks, all-targets-illegal vs one
  legal target behavior, Cascade printed-mana-value-5 strict threshold, face-up public prefix
  exile via `CardsRevealed`, Cascade-before-spell stack assertions, hit free cast/decline
  bottoming, countered spell still cascading, no-qualifying-card cascade, life/bystander
  preservation, and all nine pinned 2023-10-13 Cascade rulings dispositioned.

## Queue expansion and revalidation

Queue-v186 was already delivered at the starting head. A fresh read-only revalidation of
remaining pinned Commander-legal normal-layout candidates against live state (`revalidate.py`,
`revalidation.tsv` all 11 `PASS`) selected these three cohorts and wrote them to
`build/campaign/queue-v187/` (`selection.md`, `cards.tsv`, exact source JSON and pinned-ruling
snapshots under `families/<family>/`). Pinned inputs unchanged: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` (36,104 XML cards) and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Canonical ids/face ids passed
canonical card ID and evidence checks, including `its_clobberin_time!` with face id
`its_clobberin_time`. No previously blocked Oracle ID was retried; `blocked.tsv` is unchanged and
no new blocker or issue was created.

## Gates, stale test fix, and delivery records

All gates ran via `build/campaign/run-final-gate.sh` (full Rust + CardData) on the final committed
tree `f9c410132f494ffb0d85c6a86ef0fa3c018a5481`:

- First combined-gate attempt (`evidence/gate-batch-v187-first-failed.log` / `.exit`, exit 101)
  failed only on the pre-existing stale assertion
  `issue_426_one_mode_modal::issue_426_registers_the_ten_one_mode_away_identities`
  ("Confounding Riddle must stay unsupported while no instruction sends one looked-at card to
  hand and the remainder to the graveyard"). Fixed in commit `f9c410132` by removing that obsolete
  negative assertion and recording the later-shipped vocabulary in the test's module comment
  (matching the existing precedent for a formerly excluded card shipping later). Focused test
  rerun green.
- Individual gate for `q187-01-counter-card-selection-modal` (required for the shared test change):
  `verify-46261496-f312-4c31-b78c-c98d4c00b702` PASS exit 0. Logs:
  `evidence/gate-q187-01.log` / `.exit` and
  `build/verification-logs/verify-46261496-f312-4c31-b78c-c98d4c00b702/summary.json`.
- Combined batch gate covering `q187-02-five-charms` and `q187-03-rebound-spells`:
  `verify-63536627-eb3f-468b-8ebf-fcfcf8cafb81` PASS exit 0. Logs:
  `evidence/gate-batch-v187-02-03.log` / `.exit` and
  `build/verification-logs/verify-63536627-eb3f-468b-8ebf-fcfcf8cafb81/summary.json`.

Each gate ran Git diff check, CardData Check and dependency boundary, every package format check,
all-target Clippy and the full Rust suite: **14,440 passed / 0 failed / 1 ignored across 21 suites**
(the 14,419 q186 baseline plus 21 new q187 tests: 16 scenario, 5 registry). Customer-facing
manual/GUI acceptance is **N/A** for all three families (no new interactive, networking, privacy
or physical-identity surface beyond existing shared casting/mode/target/library-choice/counter/
damage/zone/hand-choice/stack display).

## Review

Round 1 was dispatched as one independent read-only reviewer per frozen family bundle in a single
message (whole batch frozen first):

- `q187-01-counter-card-selection-modal` — round 1 bundle
  `round1-review-bundle-q187-01-counter-card-selection-modal`, SHA-256
  `a86c4bf402b4d798456f507bbacb4b44ca33a438cbac6c2d647f750002138eeb`: **approved for reviewed
  semantics**, no blocking defects/missing evidence. Accepted optional non-blocking notes: map
  `TargetingDef` nav refs on untargeted modes resolved to null, and Supreme Will/Confounding
  Riddle counter-mode target-count assertions were not mirrored in the shape test. Fixed as
  non-semantic map/assertion hygiene. Delta bundle
  `round2-delta-review-bundle-q187-01-counter-card-selection-modal`, SHA-256
  `10306ca30b92e4f808ed23dd05b4b284b1c6f334fe850dbe41bd81f0dcd02925`: **approved for reviewed
  semantics**, no blocking defects/evidence gaps/optional improvements.
- `q187-02-five-charms` — round 1 bundle
  `round1-review-bundle-q187-02-five-charms`, SHA-256
  `d3da7174ae096d71fdc348fd3c2890e97af4477433f91edabce70cf5575e8555`: **changes required** — map
  defects only: null `TargetingDef` refs on untargeted modes in `esper_charm.json`,
  `izzet_charm.json`, `sultai_charm.json`, and an Izzet map coverage description misattributed to
  the target-legality test instead of the canary. Fixed by regenerated maps and corrected wording;
  no RON/test/fingerprint/ruling defect. Delta bundle
  `round2-delta-review-bundle-q187-02-five-charms`, SHA-256
  `d22e9f8fa60741b647fd1443d533c6204f8f0627a651172369dbb4406e1f6801`: **approved for reviewed
  semantics**, no blocking defects/evidence gaps/optional improvements.
- `q187-03-rebound-spells` — round 1 bundle
  `round1-review-bundle-q187-03-rebound-spells`, SHA-256
  `9e3a56f364c3f3ee83b136b666aa4c43285dbb3e9c580ea6000ff60803c7ba69`: **changes required** —
  `its_clobberin_time!.ron` mode 0 used `TargetController::NotYou` for printed "an opponent
  controls" instead of `Opponent`; evidence gaps for isolated target-role rejection cases,
  face-up/public Cascade prefix assertion, Cascade-before-spell stack evidence, Rebound decline/
  no-retry and post-failure next-upkeep checks, and bystander-zone/life/owner-destination
  preservation. Fixed: target filter changed to `Opponent` and registry shape updated; all listed
  evidence added with independent expectations (including turn-transition-correct counts).
  Delta bundle `round2-delta-review-bundle-q187-03-rebound-spells`, SHA-256
  `ffd85f6dc159e42f2a193355076e82e919e99461980f30bcd758b427a407c7ae`: **approved for reviewed
  semantics**, no blocking defects/evidence gaps/optional improvements.

No third review round was needed for any family (hard cap two rounds).

## Evidence

- Canary red (`evidence/q187-red-canaries.log`, exit 101): historical pre-definition run; all six
  simplest/hardest canaries failed with `MissingCard` (0 passed / 6 failed).
- Simplest green (`evidence/q187-green-simplest-1.log`..`-3.log`, exit 0): each exact
  fully-qualified canary run `1 passed; 0 failed` (3/3 aggregate). Hardest green
  (`evidence/q187-green-hardest-1.log`..`-3.log`, exit 0): each `1 passed; 0 failed` (3/3
  aggregate). All six canaries green (`evidence/q187-green-canaries.log`, exit 0): 6/6.
- Focused final scenario green (`evidence/scenario-tests.log`, exit 0): **16/16** actual-card
  scenarios covering all 11 cards; focused registry green (`evidence/registry-tests.log`, exit
  0): **5/5** identity/shape/fingerprint tests.
- Preparation (`evidence/evidence-preparation.log`, exit 0 after delta fixes): workspace
  formatting checks, canonical card IDs, card conformance, all 21 exact focused tests, authoring
  lint `-D warnings`, 11 direct-RON review maps with executable test references, and idempotent
  metadata Refresh. Metadata Refresh (`evidence/metadata-refresh.log`, exit 0): 11 fingerprint
  rows, 11 checklist flips and generated implemented-count update (7122 -> 7133 full; 8 partial
  unchanged); no unrelated fingerprint, fragment, exception or checklist drift. Map check
  (`evidence/map-check.log`, exit 0): 11 maps and executable references. `git diff --check` PASS
  at freeze and gate.
- `blocked.tsv` unchanged; no new blocker or issue created. Queue-v187 local review/evidence
  directories retained under `build/campaign/queue-v187/` (round 1 and round 2 delta bundles
  preserved).

## Next-session prep

The three-family budget is reached; no fourth family was started. Read-only next-queue leads are
recorded under `build/campaign/next/queue-v188-prep/notes.md` (existing `queue-v186-prep` and
`queue-v187-prep` candidate lists remain available; they are unverified prep only, not selected
or revalidated). Next session should read live state from disk, revalidate remaining candidates
against pinned bulk and live registry/CARDS/blocked/exclusions, and expand under a new
`build/campaign/queue-v188/` directory if fewer than 3 ready families remain in the latest queue
selection. Note that the shared modal targeting helper/generator now omits `TargetingDef` refs on
untargeted modes, and the stale issue_426 negative assertion is cleared.
