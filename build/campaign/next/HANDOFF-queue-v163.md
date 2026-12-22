# Handoff after queue-v163 (three families, nine cards)

## Result

Three ready families, nine cards, delivered on `card-campaign`:

- `q163-01-amass-zombies` — Invading Manticore; Lazotep Reaver; Aven Eternal (3).
- `q163-02-exile-graveyard-three` — Decompose; Rapid Decay; Scarab Feast (3).
- `q163-03-discard-sorcery-speed` — Cat Burglar; Vodalian Hypnotist; Wall of Distortion (3).

Product commit `0db0fd18581ee6bb2394db1f57b96d372da91a07`.
`origin/card-campaign` matched that SHA after the push (and this delivery-record commit follows on
the same branch).

No engine, protobuf, relay or client file changed. The batch reused existing typed contracts:
- `WhenSelfEntersBattlefield` plus `SpellEffectKind::Amass { subtype: ArmySubtype::Zombie, count:
  1 or 2 }` together with shipped Flying on Aven Eternal;
- face-level `SpellEffectKind::MoveGraveyardCards { filter: owner AnyPlayer, destination: Exile }`
  with a `min: 0, max: 3, relation: SameGraveyard` target group, plus hand-zone Cycling `{2}` /
  `{B}` on Rapid Decay / Scarab Feast;
- `{2}{B}, {T}` activated ability with `timing: SorcerySpeed` and
  `SpellEffectKind::ChooseHandCards { action: Discard, count: 1, target: AnyPlayer }`, plus
  Defender on Wall of Distortion.

## Batch gate

`verify-6497b50d-666b-45ae-9107-2b3f58411a19` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, run once for the three-family
batch:

**13,845 passed / 0 failed / 1 ignored across 21 suites.**

The gate included CardData, the dependency boundary, every package format check, all-target
Clippy and the full Rust suite. The count is exactly the prior 13,829 baseline plus the 16 new
q163 tests (12 scenario, 4 registry). No proto, relay or client change.

## Review

Round 1 used independent read-only reviewers against frozen bundles; all three were **APPROVED
for reviewed semantics** with no blocking defects and no missing required evidence:

- `round1-review-bundle-q163-01-amass-zombies` — SHA-256
  `27efd0b4f8a37d9f371cf7f6a46892f1420335a30fb5354fba7f42c511f2c1c2` — **APPROVED for reviewed
  semantics**. Accepted non-blocking evidence/logging nits: the simplest-canary green log retains
  warnings from the intermediate test-file state, and `clippy.log` is an empty quiet-success
  log; preflight and final gate record results.
- `round1-review-bundle-q163-02-exile-graveyard-three` — SHA-256
  `60560c8e6d4de145c5482972c65a03c505d97ee228f4db55da4121e846bbee52` — **APPROVED for reviewed
  semantics**. Accepted non-blocking documentation/evidence nits: the cycling draw CR citation
  was corrected from CR 701.24 to CR 121.1; the record now states the graveyard-zone rejection
  scenario uses Rapid Decay while the registry test asserts `source_zone: Hand` for both cycling
  cards; the optional opponent-exile zone assertion was not added.
- `round1-review-bundle-q163-03-discard-sorcery-speed` — SHA-256
  `6e4da9fd5e03491397fff4821ebfcfeee09df0d96bcc6a072142ffbdfb88ebfb` — **APPROVED for reviewed
  semantics**. Accepted non-blocking documentation/evidence nits: Implement of Malice attribution
  was corrected (its cost is `{B}, SacrificeSelf`, so the new cards share the
  `ChooseHandCards`/`SorcerySpeed` shape with the printed `{2}{B}, {T}` cost); the optional extra
  runtime `public_reveal`/multi-card hand assertion was not added because typed `PrivateLook` and
  the registry test already assert the private affected-player choice.

No product semantics, RON definitions, maps or test expectations changed after round 1; no delta
review was required.

## Evidence

- Queue expansion and revalidation: `build/campaign/queue-v163/scan_ready.py` (57 strict-ready
  cards; 16,079 near-miss cards across 14,682 shapes; 6 layout-ready),
  `revalidation.tsv` (9 cards, all `PASS`), `cards.tsv`, source/rulings snapshots and
  `selection.md`.
- Canary increments: simplest canaries red 0/3 (`q163-red-simplest-canaries.log`) then green 3/3
  (`q163-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q163-red-hardest-canaries.log`) then green 3/3 (`q163-green-hardest-canaries.log`).
- Focused final-byte green: scenario **12/12** (`q163-green-scenario.log`), registry **4/4**
  (`q163-green-registry.log`).
- Metadata Refresh once (`metadata-refresh.log`,
  `build/verification-logs/card-data-388eb3f2-f4f1-46e4-82e6-98c2deec9986/`): nine normal-card
  fingerprint rows and nine checklist flips (6,795 -> 6,804); no unrelated fingerprint or
  checklist drift and no fragment rows.
- Presentation audit (`presentation-audit.log`) PASS `problems: 0`; direct-RON evidence
  preparation (`evidence-preparation.log`) PASS 4,421 maps and executable test references;
  formatting PASS for both packages; Clippy with `-D warnings` PASS; `git diff --check` PASS.
- Batch gate logs: `build/campaign/queue-v163/evidence/batch-gate.log` and `batch-gate.exit`
  (exit 0); full run under
  `build/verification-logs/verify-6497b50d-666b-45ae-9107-2b3f58411a19/`.

## Semantic notes

- All three amass cards trigger on entry only; Lazotep Reaver and Aven Eternal amass Zombies 1
  while Invading Manticore amasses Zombies 2. Without an Army, each creates a black 0/0 Zombie
  Army token then adds the printed counters (1/1 or 2/2); with an existing Army, it adds counters
  and adds Zombie if absent without creating a token; multiple Armies use the public
  `PermanentObjects` choice with stale-choice rejection; an opponent's Army is never chosen.
  Aven Eternal has printed Flying. The 2023-06-16 amass rulings are dispositioned in the family
  record, including N/A items (Orcs, observed 0/0 entry, "amassed Army").
- All three graveyard-exile cards use `MoveGraveyardCards` to Exile with one up-to-three
  `SameGraveyard` target group: zero targets is legal, any player's graveyard is eligible, mixed
  graveyards and four targets are rejected atomically, stale sole targets fizzle, and stale
  partial targets still exile the remaining legal cards (pinned 2004-10-04 Rapid Decay ruling).
  Rapid Decay and Scarab Feast cycle from hand for `{2}` / `{B}`, discarding themselves and
  drawing one; cycling is not activatable from the graveyard and rejects underfunding atomically.
- All three discard creatures have the printed `{2}{B}, {T}` sorcery-speed activation targeting
  any player (controller or opponent); the affected player privately chooses their own discard
  (`PrivateLook`), an empty hand resolves cleanly, and combat timing, tapped sources and
  underfunded activations reject atomically without paying costs. Wall of Distortion has Defender
  and cannot attack. Vodalian Hypnotist has blue/black color identity from its `{U}` cost and
  `{B}` activation symbol.
- Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity
  surface changed beyond existing shared amass Army-choice and private affected-player discard
  prompts.

## Blocked

No new engine blocker appeared for the selected families and no new blocked rows or capability
issue were filed. Existing `blocked.tsv` rows (#515 through #559) remain unchanged; no blocked
Oracle ID was retried.

## State to resume from

Queue-v163 is delivered (three families/nine cards; this session's three-family cap is reached).
The worktree is clean after the delivery-record commit and on `card-campaign`. Re-scan the
remaining pinned Commander-legal normal-layout ready pool (48 strict-ready cards remain from the
57 scanned) and revalidate candidates against the current registry, `CARDS.md`,
`queue-exclusions.txt` and `blocked.tsv`; expand under a fresh `build/campaign/queue-vN/`
directory. The `build/campaign/queue-v163/` selection, sources, frozen review bundles and
evidence are retained for audit.
