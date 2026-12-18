# Handoff after queue-v186 (three families, 12 cards)

## Result

Three ready families, 12 cards, delivered on `card-campaign`:

- `q186-01-etb-modal-extensions` (4) — Cleanup Crew; Dominion Assault Force;
  Rogue Artificial Intelligence; Saurian Symbiote.
- `q186-02-destroy-and-draw` (3) — Annihilate; Mirrodin Avenged; You Are Already Dead.
- `q186-03-modal-removal` (5) — Return to Nature; Start from Scratch; Tyrant's Scorn;
  Repel the Vile; Cast into the Fire.

Product commit `0dea946283f3a5c5018bd7b3245b2f01da13f9bd` (12 card definitions, 12 direct-RON
review maps, two new test modules and their existing harness registrations, one shared-test
conformance fixture profile, 12 presentation fingerprint rows and 12 checklist flips) was pushed
to `origin/card-campaign`; `git ls-remote` verified the remote at that SHA. This delivery-record
commit follows on the same branch. The session's three-family budget is reached, so this run
stops here; no fourth family was started.

No production engine, protobuf, relay or client code changed. One shared test fixture profile was
added in `tricerules-core/tests/conformance.rs`: `Profile::Damaged` / `damaged_board` marks real
damage on a surviving Air Elemental through an actual Hornet Sting cast so the two damaged-this-turn
spells have a legal target during registry conformance; it is fixture-only, appends after existing
profiles, leaves `baseline.tsv` unchanged and does not alter existing reviewed outcomes. Because
this is a shared-test change, `q186-02-destroy-and-draw` was gated individually per campaign policy.

All mechanics reuse existing typed support:
- ETB modal extensions (4): `WhenSelfEntersBattlefield` triggered `modal: Some((min_modes: 1,
  max_modes: 1))` with printed bullet modes — Cleanup Crew four modes (destroy target artifact,
  destroy target enchantment, exile target card from either player's graveyard, gain 4 life);
  Dominion Assault Force Vigilance plus exile graveyard card or private Surveil 1; Rogue Artificial
  Intelligence gain 3 life or private ordered Surveil 2 plus hand-zone basic landcycling `{2}`
  (discard self, basic-only search/reveal excluding nonbasic Taiga and artifacts, shuffle,
  fail-to-find, hand-only and underfunded paths); Saurian Symbiote Reach plus self +1/+1 counter or
  one 1/1 green Saproling token with exact name/types/color/body.
- Destroy and draw (3): Annihilate destroys target nonblack creature (black rejected, colorless
  legal, regeneration shield bypassed) and draws one, exercising the pinned 2016-06-08 stale sole
  target no-draw ruling; Mirrodin Avenged and You Are Already Dead destroy a target creature dealt
  damage this turn and draw one, with both mirrors covering turn-history surviving cleared marked
  damage, undamaged/noncreature rejection, own-creature target scope, exact draw deltas and stale
  target no-draw.
- Choose-one modal removal (5): one `modal_spell: (min_modes: 1, max_modes: 1)` with per-mode
  target groups — Return to Nature three modes (artifact/enchantment destruction, any-graveyard
  card exile); Start from Scratch Lesson sorcery (1 damage to any target — player/creature/
  planeswalker — or destroy artifact; both pinned 2021-04-16 Lesson rulings dispositioned);
  Tyrant's Scorn (destroy creature mana value 3 or less including exact boundary 3, X=4 Endless
  One and non-copy token; rejects token copy of Hill Giant; or return creature to hand; both
  pinned 2019-05-03/2024-04-12 rulings exercised); Repel the Vile (power 4+ creature or
  enchantment exile, power 3 boundary); Cast into the Fire (zero/one/two distinct target creatures
  at 1 PerTarget damage each, stale partial/both behavior, or exile artifact). All stale-target
  modes and underfunded casts are exercised.

## Queue expansion and revalidation

Queue-v185 was already delivered at the starting head. A fresh scan (`build/campaign/next/queue-v186-prep/`)
was revalidated live and the selected three cohorts were written to `build/campaign/queue-v186/`
(`selection.md`, `cards.tsv`, `revalidation.tsv` all 12 `PASS`, exact source JSON and pinned-ruling
snapshots under `families/<family>/`). Pinned inputs unchanged: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` (36,104 XML cards) and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Canonical id/face_id
`tyrants_scorn` for Tyrant's Scorn (apostrophe removed by `slugify`) passed the canonical card ID
check and CardData gate. No previously blocked Oracle ID was retried; `blocked.tsv` is unchanged
and no new blocker or issue was created.

## Batch gates

Both gates ran via `build/campaign/run-final-gate.sh` (full Rust + CardData) on the same reviewed
committed tree `0dea946283f3a5c5018bd7b3245b2f01da13f9bd`:

- Individual gate for `q186-02-destroy-and-draw` (required for shared conformance fixture change):
  `verify-9c42f6c2-41c9-44c9-a148-e3498154850f` PASS exit 0. Logs:
  `build/campaign/queue-v186/evidence/gate-q186-02.log` / `.exit` and
  `build/verification-logs/verify-9c42f6c2-41c9-44c9-a148-e3498154850f/summary.json`.
- Batch gate covering `q186-01-etb-modal-extensions` and `q186-03-modal-removal`:
  `verify-2e5995f1-e2b7-4d9c-a10d-f201633d2163` PASS exit 0. Logs:
  `build/campaign/queue-v186/evidence/gate-batch-q186-01-03.log` / `.exit` and
  `build/verification-logs/verify-2e5995f1-e2b7-4d9c-a10d-f201633d2163/summary.json`.

Each gate ran Git diff check, CardData Check and dependency boundary, every package format check,
all-target Clippy and the full Rust suite: **14,419 passed / 0 failed / 1 ignored across 21 suites**
(the 14,398 q185 baseline plus 21 new q186 tests: 16 scenario, 5 registry). Customer-facing
manual/GUI acceptance is **N/A** for all three families (no new interactive, networking, privacy or
physical-identity surface beyond existing shared casting/trigger/mode/target/life/zone/library-choice
display).

## Review

Round 1 was dispatched as one independent read-only reviewer per frozen family bundle in a single
message (whole batch frozen first; each bundle contains all 12 RON/maps, shared tests/docs/evidence
and the selected family's source/rulings/family record):

- `q186-01-etb-modal-extensions` — round 1 bundle `round1-review-bundle-q186-01-etb-modal-extensions`,
  SHA-256 `d212d25f6379466949caf6dabae746191b438ec58399b418f471dd5ece558091`: **changes required** —
  definitions/maps/registry sound; missing actual-card evidence that basic landcycling rejects a
  nonbasic land in the activator's own library. Fixed: seeded nonbasic Taiga, asserted absent from
  `candidate_object_ids`, not revealed, remains in library. Round 2 delta bundle
  `round2-delta-review-bundle-q186-01-etb-modal-extensions`, SHA-256
  `9248f4f84190592a85367133ad3cfac73ea796d363bf8344ec71c54b70cee62d`: **approved for reviewed
  semantics**, no blocking defects or missing evidence. Accepted non-blocking notes: missing `.exit`
  files for early red/conformance/git-diff logs were added; pre-fix development logs retained as
  historical evidence alongside final green logs.
- `q186-02-destroy-and-draw` — round 1 bundle `round1-review-bundle-q186-02-destroy-and-draw`,
  SHA-256 `6ad88f1e71d82edfdc0195ea4547fe803034a15f08bcc50e51ccd72db7cdac89`: **changes required** —
  definitions/maps/registry/shared conformance fixture sound; missing legal target in Annihilate
  underfunded loop, missing regeneration-cleared-damage and own-creature cases for You Are Already
  Dead, and missing exact one-card draw count deltas. Fixed those three items with independent
  expectations. Round 2 delta bundle `round2-delta-review-bundle-q186-02-destroy-and-draw`,
  SHA-256 `84a0ff3e6aec3c8096ad4927740ef99c636f48bc21b39e69cf3e7a7c10ab53fb`: **approved for
  reviewed semantics**, no blocking defects or missing evidence. Accepted non-blocking note: seed
  reuse across independent engines is harmless because the draw card is explicitly seated.
- `q186-03-modal-removal` — round 1 bundle `round1-review-bundle-q186-03-modal-removal`, SHA-256
  `c43a75ac210b7d73327b6b2f4fc40b27894022deb47ba462a17335e3c1019d88`: **changes required** — only
  missing Tyrant's Scorn actual mode-0 cast at mana-value-3 boundary; optional wording nit on
  Start from Scratch map "missing targets". Fixed: added Centaur Courser ({2}{G}, 3/3) mode-0 cast
  asserting mana value 3 and destruction while retaining Hill Giant MV4 rejection; added selected
  mode empty-target rejections for Start from Scratch. Round 2 delta bundle
  `round2-delta-review-bundle-q186-03-modal-removal`, SHA-256
  `6e33c7ccc8c6fa82cdc3609c3cb2b0a9c42ffc22d31b226089979fdd80a91379`: **approved for reviewed
  semantics**, no blocking defects, missing evidence or optional improvements.

Only two review rounds were used for the batch; no third round was needed. Shared delta test file
also carried sibling-family evidence additions; no cross-family semantic change and no RON/map/
registry/fingerprint changes in round 2.

## Evidence

- Canary red (`queue-v186/evidence/q186-red-canaries.log`, exit 101): historical pre-definition
  run; all six simplest/hardest canaries failed with `MissingCard` (0 passed / 6 failed).
- Simplest green (`q186-green-simplest-1.log`..`-3.log`, exit 0): each exact fully-qualified
  canary run `1 passed; 0 failed` (3/3 aggregate). Hardest green (`q186-green-hardest-1.log`..`-3.log`,
  exit 0): each `1 passed; 0 failed` (3/3 aggregate). All six canaries green
  (`q186-green-canaries.log`, exit 0): 6/6.
- Focused final scenario green (`scenario-tests.log`, exit 0): **16/16** actual-card scenarios
  covering all 12 cards; focused registry green (`registry-tests.log`, exit 0): **5/5**
  identity/shape/fingerprint tests.
- Preparation (`evidence-preparation.log`, exit 0 after delta fixes): workspace formatting checks,
  canonical card IDs, card conformance with `Profile::Damaged`, all 21 exact focused tests, authoring
  lint `-D warnings`, 12 direct-RON review maps with executable test references, and idempotent
  metadata Refresh. Metadata Refresh (`metadata-refresh.log`, exit 0): 12 fingerprint rows, 12
  checklist flips and generated implemented-count update (7110 -> 7122 full; 8 partial unchanged);
  no unrelated fingerprint, fragment, exception or checklist drift. Map check (`map-check.log`,
  exit 0): 12 maps and executable references. `git diff --check` PASS at freeze and gate.
- `blocked.tsv` unchanged; no new blocker or issue created. Queue-v186 local review/evidence
  directories retained under `build/campaign/queue-v186/` (round 1 bundles and all round 2 delta
  bundles preserved).

## Next-session prep

The three-family budget is reached; no fourth family was started. Read-only next-queue leads are
recorded under `build/campaign/next/queue-v187-prep/notes.md` (existing `queue-v186-prep` candidate
lists remain available; they are unverified prep only, not selected or revalidated). Next session
should read live state from disk, revalidate remaining candidates against pinned bulk and live
registry/CARDS/blocked/exclusions, and expand under a new `build/campaign/queue-v187/` directory if
fewer than 3 ready families remain in the latest queue selection. The new `Profile::Damaged`
conformance fixture now provides a generic damaged-this-turn creature target for future eligible
spells.
