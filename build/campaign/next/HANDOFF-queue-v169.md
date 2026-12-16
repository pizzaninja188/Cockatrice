# Handoff after queue-v169 (three families, ten cards)

## Result

Three ready families, ten cards, delivered on `card-campaign`:

- `q169-01-heroic-target-team-pump` — Hero of the Nyxborn; Hero of the Winds; Hero of the Pride;
  Hero of the Games (4).
- `q169-02-noncreature-cast-team-pump` — Strongarm Monk; Soulblade Djinn; Winter, Team Player
  (3).
- `q169-03-sacrifice-land-spells` — Raze; Magma Rift; Shard Volley (3).

Product commit `6c7a35e9c` (card definitions, maps, tests, metadata) was pushed to
`origin/card-campaign`; remote matched
`6c7a35e9cb4c9f22f6b69d9c831d41e54079a44c` after the push. This delivery-record commit follows on
the same branch. The session's three-family budget is reached, so this run stops here.

No production engine, protobuf, relay or client file changed. Only handwritten RON definitions,
review maps, two new test modules and their existing harness registrations, presentation
metadata/checklist refresh were added. All mechanics reuse existing typed contracts:
- heroic `WheneverSelfBecomesTarget(source: SpellCast, source_controller: Controller)` +
  `PumpAll(filter: (controller: YouControl), power: 1, toughness: 0)` on the four Heroes, with
  Hero of the Nyxborn ETB `CreateTokens(token: "human_soldier_w_1_1", count: 1)` and Hero of the
  Winds printed `Flying`;
- noncreature-cast `WheneverPlayerCastsSpell(caster: Controller, filter: (card_type:
  Some(Noncreature)))` + `PumpAll(YouControl, +1/+1 or +1/+0)` on Strongarm Monk, Soulblade Djinn
  (Flying) and Winter, Team Player (Legendary, Convoke);
- mandatory `AdditionalCost::SacrificePermanent(filter: (kind: AnyPermanent, controller: You,
  permanent_types: [Land]))` plus `Destroy` land (Raze), `DamageTarget(5, Creature)` (Magma Rift)
  or `DamageTarget(3, AnyTarget)` (Shard Volley).

## Queue expansion and revalidation

`build/campaign/queue-v169/` re-scans the remaining pinned Commander-legal normal-layout pool
after the v168 delivery: `scan_ready.py` reports 30 strict-ready rows, 16,050 near-miss cards
across 14,669 shapes, and 6 layout-ready rows in the post-v168 state. Selected: three multi-clause
near-miss cohorts (10 cards) whose missing printed line mapped to shipped typed support and whose
other printed clauses were already shipped. `revalidation.tsv` records 10 cards, all `PASS`;
source and pinned-ruling snapshots live under `queue-v169/families/<family>/`. Pinned inputs
unchanged: bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

No blocked candidate was retried; `blocked.tsv` rows #515 through #560 remain authoritative and
unchanged, and no new capability blocker was filed (no engine change was needed or attempted).

## Batch gate

`verify-b4f876b1-b21f-4c33-8228-afa37bbdaa77` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q169-01-heroic-target-team-pump`..`q169-03-sacrifice-land-spells` (10 cards): CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.
**13,980 passed / 0 failed / 1 ignored across 21 suites** (the 13,958 baseline plus 22 new q169
tests: 17 scenario, 5 registry). Logs: `build/campaign/queue-v169/evidence/batch-gate.log` /
`batch-gate.exit` and
`build/verification-logs/verify-b4f876b1-b21f-4c33-8228-afa37bbdaa77/summary.json`.

## Review

Round 1 used independent read-only reviewers against frozen bundles:

- `round1-review-bundle-q169-01-heroic-target-team-pump` — SHA-256
  `21231219f0a2aef47bffe09da3268eb8a9f458ac9c1014aeeb42fb9db032ca18` — **APPROVED for reviewed
  semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nits
  (deferred/evidence-only): family record scope wording mistakenly mentioned creature/land plays
  (belongs to q169-02; corrected after review without semantic change); directly asserting token
  characteristics in the scenario stayed optional because the token id and registry tests cover
  them. No semantic rework; no delta round.
- `round1-review-bundle-q169-02-noncreature-cast-team-pump` — SHA-256
  `db263564a5839a1dbfbbfc28e9f26e7bd5a7ff43d5cf71af60d58063f71c07ee` — **changes required**:
  card semantics, maps, identities and green scenario coverage were correct, but focused
  pre-definition red evidence for Soulblade Djinn on the final test bytes was missing and the
  15-test `q169-red-remaining.log` wording was stale. Fixed with a final-test-byte focused red
  run (`q169-red-final-scenario.log`: all ten definitions temporarily removed then restored
  byte-identically; exit 101, 16/17 failed with `MissingCard`, including
  `q169_soulblade_djinn_ignores_artifact_creature_spell_but_pumps_for_artifact` with
  `MissingCard("soulblade_djinn")`; the single passing rejection test and its `is_err()`
  limitation are documented) and corrected evidence wording.
- `round2-delta-review-bundle-q169-02-noncreature-cast-team-pump` — SHA-256
  `91a2c936ac29e23f9aaa6b33cd02a52f4051f54b14e13c4594977b49b517a4e2` — **APPROVED for reviewed
  semantics**, no blocking defects and no missing evidence for the delta; RON/maps/tests/metadata
  remained byte-identical to round 1. Accepted non-blocking nits (deferred): optional explicit
  enchantment spell and direct opponent-cast negative in the Soulblade scenario; Winter canary
  map description says "Legendary 3/3" while identity asserts Legendary. Two rounds total; no
  third round.
- `round1-review-bundle-q169-03-sacrifice-land-spells` — SHA-256
  `57700b4b6816e668fcccb88d941264846cdedde218b0a5afd2686c8dfb39be01` — **APPROVED for reviewed
  semantics**, no blocking defects, no missing required evidence, no non-blocking nits. No
  semantic rework; no delta round.

## Evidence

- Historical intermediate focused-red logs retained: simplest canaries 0/3
  (`q169-red-simplest-canaries.log`), hardest canaries 0/3 (`q169-red-hardest-canaries.log`),
  remaining snapshot 8 passed / 7 failed on a 15-test intermediate file
  (`q169-red-remaining.log`).
- Final test-byte focused red `q169-red-final-scenario.log` (exit 101): all ten new definitions
  temporarily absent and restored byte-identically; 16/17 scenarios failed with `MissingCard`,
  including the Soulblade-specific scenario; the single passing rejection test accepts
  `MissingCard` through `is_err()`. Final green: scenario **17/17**
  (`q169-green-scenario.log`), registry **5/5** (`q169-green-registry.log`).
- Preparation (`evidence-preparation.log`, exit 0): all workspace formatting checks, canonical card
  IDs, card conformance baseline, all 22 exact focused tests, authoring lint with `-D warnings`,
  and 4,487 direct-RON review maps with executable test references.
- Metadata Refresh (`metadata-refresh.log`, idempotent repeat inside `evidence-preparation.log`):
  10 fingerprint rows and 10 checklist flips (6,860 -> 6,870); no unrelated fingerprint, fragment
  or checklist drift.
- Presentation audit (`presentation-audit.log`): PASS `problems: 0`; `git diff --check` PASS
  (`diff-check.log`); map-evidence subset PASS for the 10 maps (`map-evidence-subset.log`).

## Semantic notes

- Heroic target-team pump: all four Heroes cast at exact printed costs, colors, types and bodies
  (Pride 2/2 Cat Soldier; Games 3/2 Human Soldier; Winds 1/4 Human Soldier with Flying; Nyxborn
  2/2 Enchantment Creature with one 1/1 white Human Soldier token on entry). The heroic trigger
  is `SpellCast`/`Controller`, pumps only creatures controlled at resolution +1/+0 (excludes
  opponents and later-controlled creatures), resolves above the targeting spell and even when it
  is countered, does not trigger on copies or untargeted spells/opponent casts, fires once for a
  spell naming the creature multiple times (Seeds of Strength), and expires at cleanup.
- Noncreature-cast team pump: Strongarm Monk 3/3 `{4}{W}`, Soulblade Djinn 4/3 Flying `{3}{U}{U}`,
  Winter, Team Player Legendary 3/3 Convoke `{4}{R}`. Triggers only on the controller's
  noncreature spells with no extra filter, pumps controlled creatures (+1/+1 Monk/Djinn, +1/+0
  Winter), resolves above/even if countered, ignores creature spells and land plays; Soulblade's
  artifact-creature vs noncreature-artifact distinction is exercised; Winter's exact convoke
  payment of four tapped creatures plus red mana is exercised.
- Sacrifice-land spells: mandatory additional cost sacrifices exactly one controlled land and
  rejects no sacrifice, nonland sacrifice and two selections without spending mana or moving
  permanents; the chosen land is in the graveyard before resolution. Raze destroys a target land
  (creature target rejected); Magma Rift deals 5 only to a target creature (2/5 dies, 2/6 has 5
  marked; player target rejected without paying costs); Shard Volley deals 3 to any target
  (creature, player and planeswalker); stale sole targets fizzle while the paid land stays paid.
- Manual/GUI acceptance is **N/A**: no interactive, networking, privacy, hidden-information client
  or physical-identity surface changed beyond existing shared heroic/cast/team-pump/sacrifice
  cost/target prompts.

## State to resume from

Queue-v169 is delivered (three families/ten cards; three-family cap reached). Worktree is clean
and on `card-campaign` at this delivery record. Read-only next-queue preparation from the current
registry is under `build/campaign/next/queue-v170-prep/` (30 strict-ready rows, 16,044 near-miss
cards across 14,669 shapes, 6 layout-ready rows; see its `all-ready.tsv`, `near-miss.tsv`,
`layout-ready.tsv` and `README.md` preliminary triage leads). Re-scan/revalidate against the live
registry, `CARDS.md`, `queue-exclusions.txt` and updated `blocked.tsv` before selecting; expand
under a fresh `build/campaign/queue-v170/` directory. The `build/campaign/queue-v169/` selection,
sources, review bundles and evidence are retained for audit.
