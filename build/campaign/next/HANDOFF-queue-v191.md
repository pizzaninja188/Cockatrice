# Handoff after queue-v191 (three families, 13 cards)

## Result

Three ready families, 13 cards, delivered on `card-campaign`:

- `q191-01-spell-effect-compositions` (5) — Common Bond; Gone Missing; Hearts on Fire;
  Rain of Thorns; Reverberate.
- `q191-02-keyword-compositions` (4) — Dig Site Inventory; Expunge; Radstorm;
  Timeless Dragon (including the `timeless_dragon_b_4_4_zombie_eternalized` token definition).
- `q191-03-permanent-ability-compositions` (4) — Kor Firewalker; Maro; Skyclave Pick-Axe;
  Sonic Screwdriver.

Product commits `4a61d42d7` (13 cards, maps, tests, fingerprints, checklist, blocked.tsv row) and
`7e1e14cc2` (Timeless Dragon token presentation-exception rows) were pushed to
`origin/card-campaign`; `git ls-remote` verified remote SHA
`7e1e14cc22b36daae19451095b3e8a39ee613ba3`. Delivery-record commits follow on the same branch.
The session's three-family budget is reached, so this run stops here; no fourth family was
started. No context compaction occurred.

Red Herring (`f0ee45b5-697b-48f8-b1a6-cb3ae75e4a29`) was ejected before delivery: the pinned
bulk contains a same-name `layout: "normal"` Mystery Booster Playtest Cards 2021 record
(`0e99efaf-6402-44c5-ae8b-1f5bb1b68333`, not Commander-legal) with different Oracle text, so
presentation source collection marks `red_herring` ambiguous and emits no fingerprint row. The
new blocked row links issue #563 (`https://github.com/pizzaninja188/Cockatrice/issues/563`);
existing blocked rows are unchanged and no engine changes were made.

No production engine, protobuf, relay or client code changed. No shared conformance fixture or
shared semantic contract changed; two new test modules were added to the existing scenario and
mechanic_registry harnesses, and one token definition plus two presentation exception rows were
added. Manual/GUI acceptance is **N/A** for all three families (no new interactive, networking,
privacy or physical-identity surface beyond existing shared casting/targeting/activation/
keyword/combat/search/token display surfaces).

All mechanics reuse existing typed support:

- Spell-effect compositions (5): Common Bond uses two independent `PutCounters` target groups
  (`Chosen(Creature)`, +1/+1) and follows the 2012-10-01 same-creature-both-targets ruling.
  Gone Missing uses a typed Program `PutInOwnersLibrary(Top)` bound to its sole permanent target
  then `Investigate(1)` in a second step. Hearts on Fire uses Appeal to Eirdu's one-or-two-target
  `PumpTarget(+2/+1)`. Rain of Thorns uses `modal_spell(min_modes: 1, max_modes: 3)` with
  artifact/enchantment/land `Destroy` modes and per-mode targeting. Reverberate uses Twincast's
  `CopyTargetSpell(spell_filter: InstantOrSorcery)`. Scenarios prove exact costs, identities,
  both target groups/partial and both-stale behavior, owner-library top and Clue creation, stale
  target no-investigate, one/two-target and single/all/duplicate-invalid mode behavior, copy new
  target/non-cast/original resolution and atomic underfunded-cast rejection.
- Keyword compositions (4): Dig Site Inventory copies Homestead Courage's flashback `{W}`,
  counter and vigilance composition. Expunge combines Terror's nonartifact/nonblack
  regeneration-preventing destroy with Stinging Shot's hand-zone `Cycling {2}`. Radstorm combines
  Astral Steel/Grapeshot `Storm` with Contentious Plan `Proliferate`. Timeless Dragon combines
  Alabaster Host Intercessor's hand-zone Plainscycling `{2}` search with Adorned Pouncer's
  graveyard Eternalize shape at its printed `{2}{W}{W}` cost and an exact 4/4 black Zombie Dragon
  token with no mana cost, retaining Flying and both printed activated abilities for copy
  fidelity. Scenarios/registry tests prove exact costs, target filters, regeneration shield,
  cycling cost/draw/reuse/foreign control, Storm copy proliferate across counter kinds/opponents/
  optional zero/no-cast, search reveal/shuffle, Eternalize cost/exile/sorcery timing/foreign
  rejection, token values and atomic underfunded-cast rejection.
- Permanent-ability compositions (4): Kor Firewalker combines protection from red with Dragon's
  Claw's optional any-player red-spell cast trigger Program resolving before the spell. Maro
  uses a hand-sized `CountScaledPowerToughness` CDA with live hand-size changes and empty-hand
  0-toughness SBA death. Skyclave Pick-Axe (canonical id `skyclave_pick-axe`, face_id
  `skyclave_pick_axe`) combines Bramble Armor's entry attach, Adventuring Gear's landfall
  `PumpTarget(+2/+2, AttachedObject)` and printed `{2}{G}` Equip. Sonic Screwdriver combines
  Alloy Myr's any-color mana ability, Manifold Key's untap-another-artifact and
  `cant_be_blocked` activations, and Seer's Lantern's private `Scry 1`. Scenarios prove
  costs/identities, protection and red damage/targeting, trigger ordering/decline/non-red,
  CDA/SBA, entry/landfall/re-equip rulings and equip timing/target/cost/foreign rejection, all
  four Sonic abilities/tap lockout/stale target/foreign/underfunded rejection, and atomic
  underfunded-cast rejection.

## Queue expansion and revalidation

Queue-v190 was already delivered at the starting head. A fresh read-only revalidation of
remaining pinned Commander-legal normal-layout candidates (`revalidate.py`, `revalidation.tsv`)
selected 14 candidates against the pinned bulk/rulings and search-time clean state; Red Herring
was ejected for the presentation-source ambiguity above, leaving 13 admitted cards in
`build/campaign/queue-v191/`. Exact source JSON and pinned-ruling snapshots are under
`families/<family>/source/` and `rulings/`; pinned inputs were unchanged (bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6`, 36,104 XML cards; rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`). No previously blocked Oracle
ID was retried.

## Gates and delivery records

- First combined gate attempt on product commit `4a61d42d7` (`gate-batch-v191-attempt1.log`,
  exit 1; summary `verify-6e0c8be0-1881-4aea-ba96-bcd43d7be355`) stopped at CardData presentation
  audit: the two Fallback ability nodes of the new Timeless Dragon Eternalize token lacked
  explicit `presentation-exceptions.tsv` rows. Commit `7e1e14cc2` added the two token exception
  rows (matching the existing Eternalize-token convention), CardData Check passed
  (`evidence/carddata-check-fix.log`, exit 0), and the single rerun full gate on the new committed
  tree passed.
- Passing combined batch gate on committed tree `7e1e14cc22b36daae19451095b3e8a39ee613ba3` via
  `build/campaign/run-final-gate.sh`: `verify-bc86f026-048f-4f61-8275-4a8ed2d32de3` PASS exit 0
  covering all three queue-v191 families. Logs `evidence/gate-batch-v191.log` / `.exit`; summary
  `build/verification-logs/verify-bc86f026-048f-4f61-8275-4a8ed2d32de3/summary.json`. Git diff
  check, CardData Check and dependency boundary, every package format check, all-target Clippy
  and the full Rust suite passed: **14,516 passed / 0 failed / 1 ignored across 21 suites** (the
  14,493 q190 baseline plus 23 new q191 tests: 17 scenario, 6 registry). Each family record and
  `status.tsv` carries the same batch-gate summary naming the batch and covered families.

## Review

Whole batch was frozen first, then one independent read-only reviewer per family was dispatched
in one message. All reviewers verified their bundle's `bundle_sha256` and all 147 manifest rows;
all three returned **APPROVED for reviewed semantics** with no blocking defects and no missing
required evidence:

- `q191-01-spell-effect-compositions` — bundle
  `e0d2ca6520a78db29ff3dbe6875b0e0c13d0b34cce28fa4bcfafd13a8c580a03`: approved. Non-blocking nits
  accepted/deferred (Hearts on Fire all-P0 targets/no bystander; three-target rejection repeated
  one object; Gone Missing empty-target case; stale Red Herring header attribution fixed).
- `q191-02-keyword-compositions` — bundle
  `1b4e51c44dc2b86cda2a2d046967ad8f24b8d96d550731361a4ca024d9b60de0`: approved. Non-blocking nits
  accepted/deferred (family-record precedent citations corrected to Stinging Shot Cycling {2}
  and Adorned Pouncer `{3}{W}{W}` vs Timeless Dragon `{2}{W}{W}`; optional token Plainscycling
  cost/effect re-assertion deferred; stale Red Herring header attribution fixed).
- `q191-03-permanent-ability-compositions` — bundle
  `f1ce488e32ec95b22fe2631c4ed6792db18326a5ce85613956f0a6a80dc79274`: approved. Non-blocking nits
  accepted/deferred (test-module header Red Herring attribution fixed; `Kor Soldier Soldier` and
  Sonic `timing` fixture prose corrected; optional Maro/Skyclave/Sonic coverage notes deferred
  as shared-evidence-backed).

No round 2 delta review was opened because no blocking defect or semantic/required-evidence
change was requested; post-round-1 changes were clerical wording/attribution fixes only
(`round1-findings.md`). Hard cap of two review rounds respected.

## Evidence

- Intended red (`evidence/q191-red-canary-1.log`..`-6.log`, `.exit` all 101): historical
  pre-definition runs before RON files were staged into `data/`; five failed with `MissingCard`
  and Timeless Dragon canary 4 failed because the unregistered card had no activated ability.
  The canonical `skyclave_pick-axe` slug rename happened after these historical logs.
- Green canaries (`evidence/q191-green-canary-1.log`..`-6.log`, `.exit` all 0): each exact
  fully-qualified simplest/hardest canary passed 1/1 on final content.
- Focused scenario green (`evidence/scenario-tests.log`, exit 0): **17/17** actual-card scenarios
  covering all 13 cards. Focused registry green (`evidence/registry-tests.log`, exit 0): **6/6**
  identity/shape/token/fingerprint tests.
- Preparation (`evidence/evidence-preparation.log`, exit 0): workspace formatting checks,
  canonical card IDs, card conformance, all 23 exact focused tests, authoring lint `-D warnings`,
  13 direct-RON maps with executable test references, and idempotent metadata Refresh.
  Metadata Refresh history (`evidence/metadata-refresh-initial.log`, then final
  `evidence/metadata-refresh.log`, exit 0): final implemented count 7167 -> 7180 full (8 partial
  unchanged), 13 fingerprint rows and 13 checklist flips; no unrelated fingerprint, fragment,
  exception or checklist drift. The initial refresh preceded ejection/slug correction; final
  refresh has canonical `skyclave_pick-axe` row and no Red Herring row.
- `git diff --check` (`evidence/git-diff-check.log`, exit 0).
- `blocked.tsv` gained only the Red Herring row under #563; issue #563 was filed with exact
  Oracle IDs, missing presentation-source contract, acceptance and presentation-only scope.
- Queue-v191 local review/evidence directories retained under `build/campaign/queue-v191/`
  (round 1 bundles preserved; no delta bundles).

## Next-session prep

The three-family session budget is reached; no fourth family was started. A fresh read-only scan
under `build/campaign/next/queue-v191-prep/` (`scan_ready.py`, `all-ready.tsv` 5 strict-ready,
`near-miss.tsv`, `near-miss-leads.md`, `notes.md`, `ambiguous-normal-names.tsv`) remains
unverified prep only. Only two of the five strict-ready candidates look likely ready (Class-F
Shuttlecraft and Wilson, Refined Grizzly); Elite Inquisitor is the existing #558 subtype-protection
blocker, and Revelation/Wandering Eye lack generic hand-reveal/World support. Next session should
read live state from disk, revalidate remaining candidates against pinned bulk/rulings, registry,
CARDS.md, queue-exclusions.txt and blocked.tsv, and expand under a new
`build/campaign/queue-v192/` directory.
