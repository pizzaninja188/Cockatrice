# Handoff after queue-v164 (three families, twelve cards)

## Result

Three ready families, twelve cards, delivered on `card-campaign`:

- `q164-01-amass-zombie-spells` — Toll of the Invasion; Crush Dissent; Callous Dismissal;
  Relentless Advance (4).
- `q164-02-aura-regeneration-cycle` — Thrull Retainer; Stamina; Carapace (3).
- `q164-03-mercenary-search` — Rathi Fiend; Cateran Slaver; Cateran Overlord; Rathi Assassin;
  Bog Glider (5).

Product commit `03dcf8f135e08e4b0f3aac2fb600b2c1ee0efee9`.
`origin/card-campaign` matched that SHA after the push (and this delivery-record commit follows on
the same branch).

No engine, protobuf, relay or client file changed. The batch reused existing typed contracts:
- face-level `SpellEffectKind::Amass { subtype: ArmySubtype::Zombie, count: 1/2/3 }` with
  `ChooseHandCards`, `CounterTargetSpell` and `ReturnToOwnersHand` on the spell face;
- `AuraAttach()` + `StaticAbilityDef::AttachedModifier` + a `SacrificeSelf` activated
  `SpellEffectKind::Regenerate { subject: EffectSubject::AttachedObject }`;
- `SpellEffectKind::SearchLibrary` filtered to Mercenary permanent cards with a mana-value cap and
  destination battlefield untapped, plus Tap/Mana/land/creature sacrifice costs,
  `Evasion::Landwalk(Swamp)`, `Keyword::Flying`, `LoseLife(EachPlayer)`, `Destroy` tapped nonblack
  and `Regenerate(Source)` riders.

## Batch gate

`verify-6b46c40a-545f-4bb0-9dbd-69aefea369f6` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q164-01-amass-zombie-spells`..`q164-03-mercenary-search` (12 cards): CardData, the dependency
boundary, every package format check, all-target Clippy and the full Rust suite.

**13,865 passed / 0 failed / 1 ignored across 21 suites** (the 13,845 baseline plus the 20 new
q164 tests: 16 scenario, 4 registry). No proto, relay or client change. Logs:
`build/campaign/queue-v164/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-6b46c40a-545f-4bb0-9dbd-69aefea369f6/summary.json`.

Environment note: the first gate attempt stopped before any code check because only 9.0 GiB was
free (10.0 GiB required); documented `cargo clean --profile dev` freed 32.7 GiB and the retry ran
on the committed reviewed tree. A 30-minute shell wrapper timeout interrupted only the caller;
the underlying gate continued and was allowed to finish without starting any other Cargo process.

## Review

Round 1 used independent read-only reviewers against frozen bundles:

- `round1-review-bundle-q164-01-amass-zombie-spells` — SHA-256
  `844e2c880b311e0327bc9355270d8ebf3c4198c007dbf9aac4ce7c99f96493b4` — **APPROVED for reviewed
  semantics**, no blocking defects and no missing required evidence. Accepted non-blocking
  attribution/wording nits: the Crush Dissent/Callous Dismissal provenance comments and the
  Relentless Advance copy-from row were corrected; optional extra assertions (retained subtypes,
  an order-sensitive bounce/Armass runtime case, Toll empty-hand counter count) were deferred
  because existing coverage proves the contracts. No product semantics, RON mechanics, maps or
  test expectations changed for this family after review.
- `round1-review-bundle-q164-02-aura-regeneration-cycle` — SHA-256
  `671f5279df25c428855e9b04070a0748a28ae50100e446cc1a3bb258a675c4fa` — **CHANGES REQUIRED**:
  missing stale Aura-spell target evidence for all three cards, land-target rejection only for
  Carapace, and false map/family claims. Fixed by a shared all-three-Aura actual-card test
  (`q164_aura_regeneration_cycle_reject_land_and_stale_targets`) plus map/record corrections.
- `round1-review-bundle-q164-03-mercenary-search` — SHA-256
  `225e942de8996bf8b18105c1f3746ca892723fe26020fed885ddf9b4a3cc1d8b` — **CHANGES REQUIRED**:
  Cateran Slaver's at-cap candidate was MV4 `cateran_kidnappers` rather than a true MV5 Mercenary;
  Rathi Assassin lacked stale-target resolution evidence; Bog Glider lacked actual-card
  privacy/decider evidence; missing-selection was tested without an available land. Fixed with true
  MV5 `primeval_shambler`, exact candidate-set assertions in every search test, Rathi Assassin
  untap-before-resolution and leave-before-resolution fizzle paths, and Bog Glider
  privacy/decider/controller plus controlled-land missing-selection coverage.

Round 2 delta reviews (only the two fixed families) were both **APPROVED for reviewed semantics**
with no blocking defects and no missing required evidence:

- `delta-review-bundle-q164-02-aura-regeneration-cycle` — SHA-256
  `0dd67e0d5f10cf50a4b978412f74cc9309259cb2fb70c72fcee69d74d46d18cd`.
- `delta-review-bundle-q164-03-mercenary-search` — SHA-256
  `d0effa4e135751b3517852c96542543c0941d6f67bade40f9e0c109c3cb9b8d0`.

Accepted non-blocking nits were the stale "pending review" wording in the family records/preflight
(now updated) and optional test strengthening (bystander scoping, independent Stamina
first/second-destruction, Cateran Overlord noncreature-sacrifice runtime rejection); no further
review cycle was requested for these evidence-only items.

## Evidence

- Queue expansion and revalidation: `build/campaign/queue-v164/scan_ready.py` (57 strict-ready
  cards; 16,074 near-miss cards across 14,683 shapes; 6 layout-ready), `revalidation.tsv`
  (12 cards, all `PASS`), `cards.tsv`, source/rulings snapshots, `selection.md`.
- Canary increments: simplest canaries red 0/3 (`q164-red-simplest-canaries.log`) then green 3/3
  (`q164-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q164-red-hardest-canaries.log`) then green 3/3 (`q164-green-hardest-canaries.log`).
- Focused final-byte green after formatting: scenario **16/16**
  (`q164-green-scenario.log`), registry **4/4** (`q164-green-registry.log`).
- Metadata Refresh once (`metadata-refresh.log`,
  `build/verification-logs/card-data-fc43f29c-7bf2-483e-a0f2-f5d7a6c47c27/`): twelve normal-card
  fingerprint rows and twelve checklist flips (6,804 -> 6,816); no unrelated fingerprint or
  checklist drift and no fragment rows.
- Evidence preparation (`evidence-preparation.log`): PASS 4,433 maps and executable test
  references; presentation audit `problems: 0` (`presentation-audit.log`); formatting PASS for both
  packages; Clippy with `-D warnings` PASS; `git diff --check` PASS.
- Batch gate: see the Batch gate section above (filled from `batch-gate.log`/summary).

## Semantic notes

- Amass: all four spell faces use the printed Zombies counts (Toll 1, Crush 2, Callous 1,
  Relentless 3). Toll publicly reveals the opponent hand, the controller chooses a nonland card,
  the opponent discards it, and the spell still amasses 1 with no nonland card (2019-05-03).
  Crush's target-spell controller may pay {2}; the spell is countered on decline, resolves on
  payment, and the controller still amasses 2 either way (2019-05-03). A stale sole target makes
  Crush/Callous fail to resolve and not amass (2023-06-16). Multiple Armies use the public
  `PermanentObjects` choice with stale rejection; chosen non-Zombie Armies gain Zombie; opponent
  Armies are untouched. The 2023-06-16 amass rulings are dispositioned in the family record,
  including N/A Orcs, amassed-Army and observed-0/0-entry items.
- Aura cycle: Thrull Retainer/Stamina/Carapace attach and grant +1/+1, Vigilance or +0/+2; the
  sacrifice cost removes the Aura immediately, the bonus ends before the regeneration ability
  resolves, and lethal damage can destroy the creature before the shield is created per the pinned
  2004-10-04 Thrull Retainer and Carapace rulings. A surviving enchanted creature receives one
  shield after the Aura is gone; one destruction is replaced, the second destroys; shields expire
  at cleanup. All three reject land targets and stale creature targets fizzle the Aura spell.
- Mercenary search: Rathi Fiend/Cateran Slaver/Cateran Overlord/Rathi Assassin/Bog Glider use the
  printed search costs and caps 3/5/6/3/2 with exact subtype/cap candidate sets and untapped
  battlefield entry; searches are private and may fail to find and still shuffle (2004-10-04).
  Riders: Rathi Fiend ETB each player loses 3; Cateran Slaver Swampwalk with/without a Swamp;
  Cateran Overlord sacrifices a creature (including itself) to Regenerate(Source) and rejects an
  opponent's creature; Rathi Assassin destroys only a tapped nonblack creature, with illegal and
  stale-target fizzle paths, then searches MV<=3; Bog Glider has Flying and sacrifices a controlled
  land, with nonland/opponent-land/missing-selection/tapped-source rejection.
- Manual/GUI acceptance is **N/A**: no interactive, networking, privacy, hidden-information client
  or physical-identity surface changed beyond existing shared Amass Army-choice, public-reveal hand
  choice, soft-counter payment, private library-search and regeneration prompts.

## Blocked

No new engine blocker appeared for the selected families and no new blocked rows or capability
issue were filed. Existing `blocked.tsv` rows (#515 through #559) remain unchanged; no blocked
Oracle ID was retried. The four near-miss amass-Orcs spells remain outside the closed
`ArmySubtype` vocabulary and were not selected.

## State to resume from

Queue-v164 is delivered (three families/twelve cards; this session's three-family cap is reached).
The worktree is clean after the delivery-record commit and on `card-campaign`. A read-only next
scan (`build/campaign/next/queue-v165-prep/scan_ready.py`, `all-ready.tsv`, `triage-notes.md`)
reports 57 remaining strict-ready cards; revalidate candidates against the current registry,
`CARDS.md`, `queue-exclusions.txt` and `blocked.tsv` and expand under a fresh
`build/campaign/queue-v165/` directory. The `build/campaign/queue-v164/` selection, sources, frozen
review bundles, delta bundles and evidence are retained for audit.
