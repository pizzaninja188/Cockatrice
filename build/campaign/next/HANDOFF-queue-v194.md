# Handoff after queue-v194 (three families, 14 cards)

## Result

Three ready families, 14 cards, delivered on `card-campaign`:

- `q194-01-protection-activated` (4) — Apostle of Purifying Light; Stromgald Crusader;
  White Shield Crusader; Withered Wretch.
- `q194-02-self-modify-creatures` (5) — Duergar Cave-Guard; Pavel Maliki; Rakshasa
  Deathdealer; Trestle Troll; Truefire Paladin.
- `q194-03-mana-ability-compositions` (5) — Blood Celebrant; Crystal Vein; Fire Sprites;
  Goldhound; Skyshroud Elf.

Product commit `57b5eaae3c8614558d2541151ea22fa17b23c44d` (14 handwritten RON definitions, 14
direct-RON review maps, two new test modules with harness registrations, 14 fingerprint rows,
14 checklist flips, `blocked.tsv` +18 rows for issue #564, generated implemented-count update
7215 full, 8 partial unchanged) was pushed to `origin/card-campaign`; `git ls-remote` verified
remote SHA `57b5eaae3c8614558d2541151ea22fa17b23c44d`. Delivery-record commits follow on the
same branch. The session's three-family budget is reached, so this run stops here; no fourth
family was started. No context compaction occurred.

No production engine, protobuf, relay or client code changed. No shared conformance fixture or
shared semantic contract changed; the two new test modules were added to the existing scenario
and mechanic_registry harnesses. Manual/GUI acceptance is **N/A** for all three families (no new
interactive, networking, privacy or physical-identity surface beyond existing shared casting/
targeting/activation/mana/cost/protection/combat/regeneration/wither/graveyard-exile/metaplay
display surfaces).

All mechanics reuse existing typed support:

- Protection/activated family (4): Apostle of Purifying Light combines `{1}{W}` 2/1 white Human
  Cleric, `Protection from black`, and `{2}` targeted graveyard card `MoveGraveyardCards(owner:
  AnyPlayer, destination: Exile)`; Withered Wretch is the same target-exile at `{1}` on a 2/2
  black Zombie Cleric; Stromgald Crusader and White Shield Crusader each combine color
  protection (`white`/`black`), `{B}`/`{W}` flying grant and `{B}{B}`/`{W}{W}` +1/+0 pump.
  Scenarios prove exact casts/characteristics/protection quality, black/white target/block/
  damage prevention interactions, both graveyard creation and exiling either player's
  graveyard card, exact costs, stale-target fizzle, underfunded/missing/permanent/foreign
  rejections, flying/pump cleanup expiry. Shipped analogues: Paladin en-Vec/Black Knight/White
  Knight/Duskrider Falcon, Fade from Memory/Heap Doll, Whiptongue Frog, Angelfire Crusader.
- Self-modify creatures family (5): Duergar Cave-Guard (`Wither`, `{R/W}` pump +1/+0, either
  hybrid half), Pavel Maliki (Legendary 5/3, `{B}{R}` +1/+0), Rakshasa Deathdealer (`{B}{G}`
  +2/+2 and `{B}{G}` regenerate), Trestle Troll (Defender, Reach, `{1}{B}{G}` regenerate), and
  Truefire Paladin (Vigilance, `{R}{W}` +2/+0 and `{R}{W}` first-strike grant). Scenarios prove
  exact casts/identities/keywords/supertypes/color identities, every successful activation's
  exact pool debit, hybrid halves, pump/keyword cleanup expiry (including Rakshasa), regeneration
  shield placement/consumption/lethal-damage replacement, actual Wither -1/-1 counter combat,
  Defender attack rejection, Reach blocking a flyer, Vigilance untapped attack, all seven
  abilities' underfunded/foreign rejection with state preservation, and all seven abilities'
  stale-source resolution with no shield/continuous effect. Shipped analogues: Sickle Ripper,
  Parapet Watchers/Odious Trow, Cudgel Troll/Skyshroud Troll, Volcano Imp, Alpine Watchdog.
- Mana-ability compositions (5): Blood Celebrant (`{B}, Pay 1 life: Add one mana of any color`,
  five options), Crystal Vein (land `{T}` -> `{C}`, `{T}, SacrificeSelf` -> `{C}{C}`), Fire
  Sprites (Flying, `{G}, {T}` -> `{R}`), Goldhound (`{R}` 1/1 Artifact Creature — Treasure Dog,
  First strike/Menace, `{T}, SacrificeSelf` -> five-color options), Skyshroud Elf (`{T}` -> `{G}`,
  tap-free `{1}` -> `{R}` or `{W}`). Scenarios prove exact casts/type line/colors/color
  identities, immediate no-stack mana ability resolution, five-color and single-color options
  with extra option rejection, exact pay-life/tap/sacrifice/tap-free costs, summoning sickness
  for Fire Sprites/Goldhound and tap-free Skyshroud Elf activation while summoning sick/tapped,
  Crystal Vein land play/self-sacrifice, all three pinned 2022-04-29 Goldhound rulings (including
  Gold Rush counting Goldhound as a Treasure and shatter/murder artifact/creature targeting),
  concrete pool/life-preserving foreign/underfunded/non-black/tapped/zero-mana rejections.
  Shipped analogues: Sunbaked Canyon, Lifespring Druid, Bog Initiate/Shire Scarecrow, Irrigation
  Ditch/Geothermal Crevice, Ceta Disciple, Sol Ring/Palladium Myr.

## Queue expansion and revalidation

Queue-v193 was already delivered at the starting head. A fresh read-only scan/pool from
`build/campaign/next/queue-v192-prep/loose-ready.tsv` plus exact pinned bulk/rulings
revalidation (`build/campaign/queue-v194/revalidate.py`, `revalidation.tsv` all 14 `PASS`)
selected these three cohorts. All 14 admitted Oracle IDs are absent from `blocked.tsv`,
`queue-exclusions.txt`, `partial-cards.tsv`, review maps and the live registry at revalidation
time; each name has a unique in-game pinned record, is Commander-legal normal single-face in
the pinned bulk and `cards-validation.xml`, and each was unchecked in live `CARDS.md`.

Pinned inputs unchanged: bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6`
(36,104 XML cards) and rulings `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.
Suggested candidate Pili-Pala (`ad97333e-733c-402f-8ca3-e836c96b843c`) was ejected during
revalidation because its `{2}, {Q}` activation requires the untap-symbol activation cost, which
`AbilityCost` cannot represent and `ManaCost::parse` rejects. Deduped against open/closed issues
(no existing `{Q}` capability issue), filed issue #564 ("Blocker: untap-symbol {Q} activation
cost for the 18-card Commander cohort") and appended 18 exact Oracle-ID rows to `blocked.tsv`
with #564 links. No previously blocked Oracle ID was retried.

## Review

Whole batch frozen with three independent read-only reviewer bundles dispatched in one message
(`build/campaign/queue-v194/review/`):

Round 1:
- `q194-01-protection-activated`: bundle SHA-256
  `d526454aa9915b5940b7dfdf69c56ff93e6beac896de735dfb0534fc43b0b315`: **APPROVED for reviewed
  semantics**, no blocking defects/evidence gaps. Optional nits accepted/fixed in delta: vacuous
  foreign-pool assertion tightened; log citations refreshed.
- `q194-02-self-modify-creatures`: bundle SHA-256
  `5366d154c0f58d35a8b5050c7a3288620e1830f7a404287cd4790c8d47d1a722`: **CHANGES REQUIRED** for
  missing actual-card evidence (Rakshasa cleanup expiry, exact-cost pool debits, foreign atomic
  preservation, all-seven-ability stale-source coverage). Optional CR layer comment/family
  wording also corrected.
- `q194-03-mana-ability-compositions`: bundle SHA-256
  `9bd6cadbe04e1e701b5f67e1766f4078664a1738d965ca02bf16a7e43f1763ad`: **CHANGES REQUIRED** for
  a vacuous foreign pool assertion and missing Fire Sprites/Skyshroud Elf/Blood Celebrant
  negative activation evidence.

Round 2 delta review (all fixes frozen and logged; max two rounds respected):
- q194-01 delta bundle `1b4b6979607c800274430944f3bab9b18fcf93602a2e176d5b5e7297231aa5b2`:
  **APPROVED for reviewed semantics (delta)**; one documentation-only layer-6 CR prose nit
  accepted/corrected.
- q194-02 delta bundle `f2a2471a51ede6576aa2f8dd959c0355a1731335cc2f3ecc30426491373eea59`:
  **APPROVED for reviewed semantics (delta)**, no blocking defects/missing evidence/optional
  nits remaining.
- q194-03 delta bundle `242cd57e53e46e861a858fbd9bc08ec6785cd034b5616fb4808661ae0be7a1d8`:
  **APPROVED for reviewed semantics (delta)**, no blocking defects/missing evidence/optional
  nits remaining.

All reviewers verified bundle manifest hashes/files and inspected source/rulings, definitions/
maps, tests, harness scope, fingerprints/checklist and logs inspection-only (execution evidence
inspected, not independently reproduced).

## Gates and delivery records

Combined full batch gate on unchanged committed tree
`57b5eaae3c8614558d2541151ea22fa17b23c44d` via `build/campaign/run-final-gate.sh`:

- Passing combined gate `verify-de1b508c-030a-43e2-b0ce-c4197389c510` PASS exit 0:
  `build/campaign/queue-v194/evidence/gate-batch-v194.log` / `.exit`, summary
  `build/verification-logs/verify-de1b508c-030a-43e2-b0ce-c4197389c510/summary.json`. Git diff
  check, CardData Check and dependency boundary, every package format check, all-target Clippy
  and the full Rust suite passed: **14,589 passed / 0 failed / 1 ignored across 21 suites**
  (the 14,564 q193 baseline plus 25 new q194 tests: 20 scenario, 5 registry). Each family record
  and `status.tsv` carries the same batch-gate summary naming the batch and covered families.
  Pushed to `origin/card-campaign`; `git ls-remote` verified remote SHA
  `57b5eaae3c8614558d2541151ea22fa17b23c44d`.

## Evidence

- Intended red canaries (`evidence/20261218-164007-677-q194-red-canary-scenario.log`, exit 101):
  six exact simplest/hardest canaries failed with missing card data for all 14 cards before RON
  admission; definitions were staged in the worktree only after red proof.
- Green canaries: pre-fix `20261218-165019-265-q194-green-canary-scenario.log` exit 0; post-fix
  `20261218-175957-670-q194-green-canary-scenario-post-review-fix.log` exit 0 (6/6).
- Focused post-review-fix scenario green:
  `evidence/20261218-174733-619-q194-scenario-tests-post-review-fix.log` exit 0 (20/20 actual-
  card scenarios covering all 14 cards). Post-review-fix registry green:
  `evidence/20261218-175432-814-q194-registry-tests-post-review-fix.log` exit 0 (5/5 identity/
  shape/fingerprint tests).
- Preparation post-review-fix: `evidence/evidence-preparation-post-review-fix.log` exit 0:
  workspace formatting checks, canonical card IDs, card conformance, all 25 exact focused tests,
  authoring lint `-D warnings`, 14 direct-RON maps with executable test references, and
  idempotent metadata Refresh. Metadata Refresh diff: 14 fingerprint rows, 14 checklist flips,
  implemented count 7201 -> 7215 full (8 partial unchanged); no unrelated drift. Earlier failed
  preparation attempts retained (`evidence-preparation.log` rustfmt; round2 Clippy lints),
  as are all focused iteration logs.
- `git diff --check` passed at freeze, after fixes and at gate. Queue-v194 review/evidence
  directories retained under `build/campaign/queue-v194/`.

## Next-session prep

The three-family session budget is reached; no fourth family was started. Read-only next-session
prep under `build/campaign/next/queue-v194-prep/` (`remaining-loose-ready.tsv`, `notes.md`) lists
66 candidates from the old loose-ready snapshot after removing implemented/blocked entries; all
unverified. Likely follow-up cohorts to revalidate against live state include utility lands
(Rogue's Passage, Smoldering Spires, Sunscorched Desert), mana/artifact utility compositions
(Commander's Sphere, Murmuring Volume, Snapping Voidcraw, Savvy Profiteer), sacrifice/activated
utility creatures (Cephalid Scout, Dawntreader Elk, Dedicated Martyr, Font of Fortunes,
Gibbering Barricade, Uktabi Faerie, Carnivorous Moss-Beast), and remaining storage lands/
Auras only if a coherent third card exists. Remember blocked.tsv now has the 18-card `{Q}`
cohort (#564) and only 2 storage-counter lands remain (Fungal Reaches, Molten Slagheap).

Do not infer support from grouping or normalized text alone; verify each clause against typed
primitives, shipped analogues, exact costs/timing/presentation and Commander legality. Next
session should read live state from disk and expand under `build/campaign/queue-v195/` if needed.
