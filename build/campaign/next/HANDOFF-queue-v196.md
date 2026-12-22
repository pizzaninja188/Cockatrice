# Handoff after queue-v196 (three families, 11 cards)

## Result

Three ready families, 11 cards, delivered on `card-campaign`:

- `q196-01-adventure-utility-spells` (3) — Blessed Hippogriff // Tyr's Blessing; Young Blue
  Dragon // Sand Augury; Young Red Dragon // Bathe in Gold.
- `q196-02-shrink-pump-permanents` (3) — Flowstone Embrace; Flowstone Hellion; Storm God's Oracle.
- `q196-03-cost-reduction-compositions` (5) — Wizard's Lightning; Venom's Hunger; Revoke Demise;
  Gearseeker Serpent; Slag Strider.

Product commit `f216e67831e79ce105b8f1827c4989e3264a9b1e` (11 handwritten RON definitions, 11
direct-RON review maps, two new test modules with existing harness registrations, 14 fingerprint
rows, 11 checklist flips, implemented count 7227 -> 7238 full with 8 partial unchanged, and three
new `blocked.tsv` rows under existing issue #557) was pushed to `origin/card-campaign`;
`git ls-remote` verified remote SHA `f216e67831e79ce105b8f1827c4989e3264a9b1e`. The delivery-record
commit follows on the same branch. The session's three-family budget is reached; no fourth family
was started. No context compaction occurred.

No production engine, protobuf, relay or client code changed. No shared conformance fixture or
shared semantic contract changed; the two new test modules were added to the existing scenario
and mechanic_registry harnesses. Manual/GUI acceptance is **N/A** for all three families (no new
interactive, networking, privacy or physical-identity surface beyond existing shared
adventure/Aura/pump/dies-trigger/cost-reduction/damage/reanimation behavior).

All mechanics reuse existing typed support:

- Adventure utility spells (3): `Layout::Adventure` with printed front keyword/attack-trigger
  utility plus one simple Adventure face. Blessed Hippogriff: Flying, 2/3, `WheneverSelfAttacks`
  grants Flying to target attacking creature without Flying (target scope, no-trigger when not
  attacking, cleanup expiry), Tyr's Blessing grants indestructible until cleanup (survives destroy,
  expires, stale-target fizzle/no exile/no permission, player/land target rejection); all 11
  shared 2022-06-10 Adventurer rulings dispositioned per card. Young Blue Dragon: 3/3 Flying;
  Sand Augury ordered `Scry 1` then `Draw 1` program with private controller-only Scry choice,
  only offered top card, wrong-player/candidate rejection, both keep/bottom branches, opponent
  zones untouched, exile+creature cast. Young Red Dragon: 3/2 Flying + `cant_block` restriction
  (legal block pairs/declaration rejected, another blocker legal); Bathe in Gold creates exactly
  one Treasure artifact token for controller only (`tokens: ["treasure"]`). Analogue: Heavenly
  Qilin/Trained Condor, Adamant Will, Opt, Aesthir Glider, Brazen Freebooter, q152/q153 Adventure
  lifecycle.
- Shrink-pump permanents (3): Flowstone Embrace Aura attach (controller/owner Any), Aura-owned
  `{T}` ability, `+2/-2` on AttachedObject only, cleanup expiry, foreign/tapped/missing-color/
  underfunded/illegal-target rejections, zero-toughness creature+Aura death, and 2007-05-01
  ruling; destroy-in-response via Naturalize still pumps the last-enchanted creature (6/4→8/2,
  cleanup expiry; CR 303.4m/608.2h, Shiv's Embrace q126 analogue). Flowstone Hellion Haste,
  `{0}` +1/-1 to zero toughness immediate state-based death with no further activation
  (2004-10-04 ruling), same-turn attack with Haste, cleanup expiry, source-left fizzle, missing
  red/underfunded/foreign rejections. Storm God's Oracle 1/3 Enchantment Creature, `{1}` +1/-1
  expiry, `WhenSelfDies` deals 3 to any target (player/creature/planeswalker), stale-target
  fizzle, exile does not trigger, source-left Murder still resolves dies trigger while pump
  fizzles, missing generic/blue/red/underfunded/foreign rejections. Analogue: Flowstone Blade,
  Flowstone Shambler, Footlight Fiend.
- Cost-reduction compositions (5): Wizard's Lightning Wizard-conditional `{2}` reduction (only
  controller's Wizards, multiple still `{2}`, opponent ignored), cost locked when Wizard destroyed
  in response (pinned 2018-04-27 ruling), 3 any-target damage, non-target/stale/missing-red/
  underfunded paths; Venom's Hunger Villain-conditional reduction (controller-only, duplicate/
  opposing ignored), destroy any creature + controller-only g2, stale no life, invalid target/
  missing-black/underfunded rejections; Revoke Demise own-graveyard creature cards MV 2/3 reduce
  by `{2}` (MV4/5, noncreatures and opponent graveyards excluded), printed mana value 5 preserved
  on stack, reanimates untapped summoning-sick creature under controller + gain 2, stale target
  fizzle with no life (both 2024-11-08 rulings), missing-black/underfunded rejections; Gearseeker
  Serpent and Slag Strider artifact affinity counts only controlled artifacts, exact colored pips
  and floor behavior, stack mana value 7 and cost locked after artifact leaves; Gearseeker
  `{5}{U}` source `cant_be_blocked` (post-block activation doesn't unblock, cleanup expiry,
  missing-blue/underfunded/foreign rejections, source-left neutrality, all four 2025-02-07
  rulings); Slag `{1}`+sacrifice controlled artifact deals 1 to any target player/creature,
  invalid sacrifice/target/underfunded/foreign rejections, stale target keeps paid cost, source-
  left ability still resolves. Analogue: Academy Journeymage, Visions of Villainy, No One Left
  Behind/Zombify, Ethersworn Sphinx, Barrage Ogre, Blockade Runner.

## Queue expansion and revalidation

Queue-v195 was delivered at the starting head. A fresh read of the documented remaining pool
(`build/campaign/next/queue-v195-prep/remaining-loose-ready.tsv`) plus exact pinned bulk/rulings
revalidation (`build/campaign/queue-v196/revalidate.py`, `revalidation.tsv`, all 11 `PASS`)
selected these three cohorts. All 11 admitted Oracle IDs were absent from `blocked.tsv`,
`queue-exclusions.txt`, `partial-cards.tsv`, review maps and the live registry; each is
Commander-legal, present in the pinned bulk and `cards-validation.xml`, with a unique in-game
pinned record, and unchecked in live `CARDS.md`. No previously blocked Oracle ID was retried and
no new issue was filed.

The three remaining preparation candidates (`Blazing Firesinger // Seething Song`, `Pompous
Battlemage // Improvised Act`, `Spellbook Seeker // Careful Study`) were rejected because issue
#557's `source_layout` gap still rejects Scryfall `layout: "prepare"` on this branch; three rows
were appended to `blocked.tsv` under the existing #557 with exact Oracle IDs; existing rows were
unchanged and no engine/tooling change was made.

Pinned inputs unchanged: bulk `oracle-cards.jsonl.gz` SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` (36,104 XML cards) and
rulings `build/campaign/source/rulings.jsonl.gz` SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Review

Whole batch frozen with three independent read-only reviewer bundles dispatched in one message
(`build/campaign/queue-v196/review/`):

Round 1:
- `q196-01-adventure-utility-spells` bundle SHA-256
  `5b36bad67f420ea4b1fb263092be29e64f8b9881aa2edf27072b2fc845d1a6c8`: **approved for reviewed
  semantics**, no blocking defects or missing evidence. Optional comment-only SHA-256 typo in
  `young_red_dragon_bathe_in_gold.ron` (`cad491` → `cad991`) fixed as accepted comment nit; other
  optional test-tightening nits deferred.
- `q196-02-shrink-pump-permanents` bundle SHA-256
  `e09d2c7f9e79314937cedef866be26c54b38387e54456197a18099385614cfaa`: **changes required** for one
  blocking correctness defect: the Flowstone Embrace source-left subcase expected a fizzle after
  moving the Aura with a direct state helper, contrary to CR 113.7a/303.4m/608.2h and the
  Shiv's Embrace last-known-attached ruling; definitions, registry and other paths were clean.
- `q196-03-cost-reduction-compositions` bundle SHA-256
  `989205381781b86ce6250b1a765a133b0cf2badc3d4c5d89e5c5baa41d87766e`: **approved for reviewed
  semantics**, no blocking defects, missing evidence or nits.

Round 2 delta review (only q196-02 changed semantically; no third round requested):
- Fix: Flowstone Embrace source-left test now casts Naturalize (`{1}{G}`) targeting the Aura in
  response, resolves Naturalize first, asserts the pending `+2/-2` resolves onto the last-enchanted
  Craw Wurm (6/4→8/2) and expires at cleanup (6/4); map fixture wording, family record and review
  brief corrected. Delta bundle SHA-256
  `b5b5e733f1c3642ef6d13ba93cd5284d14c0a17fd100149be1ba6f23326bb9d4`: **approved for reviewed
  semantics (delta)**, no blocking defects or missing evidence. Accepted non-blocking nits
  (record evidence pointers updated; delta-brief wording about one wording-only Oracle map
  fixture) fixed in records without changing semantics/tests.

All reviewers verified bundle manifest hashes/files and inspected source/rulings, definitions/
maps, tests, harness scope, fingerprints/checklist and logs inspection-only.

## Gates and delivery records

Combined full batch gate on unchanged committed product tree
`f216e67831e79ce105b8f1827c4989e3264a9b1e` via `build/campaign/run-final-gate.sh`:

- First attempt failed verification-environment preflight with 9.0 GiB free versus the 10.0 GiB
  reserve (retained as `build/campaign/queue-v196/evidence/gate-batch-v196-attempt1-env-free-space.log`
  / `.exit`). `cargo clean --profile dev` freed 30 GiB as documented disk recovery; no product
  content changed. A 40-minute tool timeout during the cold rebuild is retained as
  `gate-batch-v196-attempt2-tool-timeout.log`; no competing Cargo process was started.
- Passing combined gate `verify-6563df73-e29a-4872-b16d-8c6fc98b0d96` PASS exit 0:
  `build/campaign/queue-v196/evidence/gate-batch-v196.log` / `.exit`, summary
  `build/verification-logs/verify-6563df73-e29a-4872-b16d-8c6fc98b0d96/summary.json`. Git diff
  check, Card Data Check and dependency boundary, every package format check, all-target Clippy
  and the full Rust suite passed: **14,644 passed / 0 failed / 1 ignored across 21 suites**
  (14,617 q195 baseline plus 27 new q196 tests: 22 scenario, 5 registry). Each family record and
  `status.tsv` carries the same batch-gate summary naming the batch and covered families. Pushed
  to `origin/card-campaign`; `git ls-remote` verified remote SHA
  `f216e67831e79ce105b8f1827c4989e3264a9b1e`.

## Evidence

- Intended red canaries
  (`build/campaign/queue-v196/evidence/20261218-210414-q196-red-canary.log`, exit 101): six
  simplest/hardest canaries failed with missing card data before RON admission.
- Green canaries: `20261218-211152-q196-green-canary.log` exit 0 (6/6).
- Post-fix focused scenario: `20261218-223929-q196-scenario-tests-post-review-fix.log` exit 0
  (22/22). Earlier scenario log `20261218-221054-q196-scenario-tests.log` retained (22/22).
- Post-fix preparation: `build/verification-logs/prepare-card-batch-709906d9-97b3-41e0-90e7-067eaa7d5934`
  and `card-evidence-56f786ff-04ea-4208-b709-a21751ca6306` (exit 0: format, canonical IDs,
  conformance, all 27 focused tests, authoring lint, 11 direct-RON maps with executable test
  references, idempotent Refresh). Earlier preparation logs retained.
- Metadata Refresh `card-data-61fe5ff5-8e86-444f-9d24-920a6c4883dd`: 14 fingerprint rows, 11
  checklist flips, implemented count 7227 -> 7238 full (8 partial unchanged); no unrelated drift.
- `git diff --check` passed at freeze, after fixes and at gate. Queue-v196 review/evidence
  directories retained under `build/campaign/queue-v196/`.

## Next-session prep

The three-family session budget is reached; no fourth family was started. Read-only next-session
prep under `build/campaign/next/queue-v196-prep/` (`remaining-loose-ready.tsv`, `notes.md`) lists
40 candidates after removing the 11 delivered cards and current blocked/implemented/excluded/
partial/mapped/checked rows; all unverified. Likely follow-up cohorts include artifact/equipment
utility (Bat'leth, Type-2 Phaser, Thrór's Map, Contagion Clasp, Copper Tablet), return/bounce
utility creatures (Fleeting Image, Sliptide Serpent, Noggle Bridgebreaker, Stonecloaker), targeted
removal/activation utility (Angel of Despair, Thornscape Apprentice, Uktabi Faerie, Poison Dart
Frog), cost reduction remnants (Dragonspeaker Shaman) and other loose-ready candidates. Next
session should read live state from disk and expand under `build/campaign/queue-v197/` if needed.
