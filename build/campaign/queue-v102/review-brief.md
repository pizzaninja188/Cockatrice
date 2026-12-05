# queue-v102 review brief

Three frozen families, 9 cards. Reviewers: one per family, inspection only, blocking defects only,
separate from non-blocking nits.

## Repository

- Repo: `/home/ubuntu/Cockatrice`
- Branch: `card-campaign`
- Base: `97a7744ed` (current head at freeze; the family commit will follow)
- Queue: `build/campaign/queue-v102/`

## Contract to follow

Read `docs/CARD-REVIEW.md` and follow it exactly. Allowed: read files/logs, search source, inspect
git, compute hashes. Forbidden: Cargo in any mode, tests, builds, lint/format, verify scripts,
generators, metadata Refresh/Check, packet generation, any write, commit or push.

Assess root-supplied logs for matching scope and real exit codes; state that execution evidence was
**inspected, not independently reproduced**. A gate intentionally scheduled after review is a
pending root delivery requirement, not a reason for another review round.

## What is frozen, and how to verify it

- Manifest: `build/campaign/queue-v102/review/manifest-r1.json`
- Manifest SHA-256: see `build/campaign/queue-v102/review/manifest-r1.sha256`
- Snapshot: `build/campaign/queue-v102/review/snapshot-r1.tar`
- **Product digest** (every product file the gate and reviewers judge): `product_digest` in the
  manifest. Record files are hashed separately because a record cannot cite the commit SHA that
  contains it without changing afterwards.
- Pinned bulk: `oracle-cards.jsonl.gz` SHA-256
  `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6`
- Campaign pin: `/tmp/scryfall-analysis/oracle-cards.jsonl.gz` SHA-256
  `a9a2fd3b550cc5cff4cec9bbc82aaf5fb8e3f781b4b95a896a0d94c15dce7853`
- Pinned rulings: `build/campaign/source/rulings.jsonl.gz` SHA-256
  `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`
  (the brief states `3ee07dbf…`; no file in the tree has that hash, the on-disk file's own
  `.meta.json` and every queue script since v95 assert `84f4c793…`, and the brief forbids fetching or
  switching the pinned rulings)

**First action for every reviewer: recompute the product digest from the manifest's
`product_paths` and confirm it matches `product_digest`. If it does not, report the mismatch instead
of reviewing a moving worktree.**

## The three families

### Family 01 — `01-devoid-exile` (3 cards)

| Card | Oracle ID | Cost | Payload |
|---|---|---|---|
| Complete Disregard | `b0bd842c-d518-42b3-850c-22a70f7f1436` | `{2}{B}` | Exile target creature with power 3 or less |
| Oblivion Strike | `ad3564f5-11f7-456b-8881-4db00a18a2ed` | `{3}{B}` | Exile target creature |
| Fanged Flames | `46515251-2172-4b0a-81ac-4c0120b73360` | `{1}{R}` | 4 damage to target creature or planeswalker; exile it instead if it would die this turn |

Shape: face-level `CharacteristicDefiningAbility::Devoid` + one payload. Analogues: Reality
Hemorrhage (devoid), Reaver Ambush / Taken by Nightmares (exile), Obliterating Bolt (damage +
turn-scoped exile). Paths: `data/{card}.ron`, `authoring/review-maps/{card}.json`,
`tests/scenario/q102_batch_a.rs` (core), `tests/q102_batch_a.rs` (registry), record
`build/campaign/families/q102-01-devoid-exile/family.md`.

### Family 02 — `02-raid-counters` (3 cards)

| Card | Oracle ID | Cost | Rider |
|---|---|---|---|
| Rigging Runner | `72b600e3-d671-4279-8ca6-9a3d6e774b53` | `{R}` | First strike |
| Storm Fleet Aerialist | `b128d0cf-77d9-4751-99c6-0f3bc3660318` | `{1}{U}` | Flying |
| War-Name Aspirant | `448c84f9-712b-4970-8719-2ab9c2a59d20` | `{1}{R}` | Can't be blocked by creatures with power 1 or less |

Shape: `EntersWithCounters(+1/+1, Conditional(ForPlayers(Controller, Any, AttackedThisTurn)))` + one
rider. Analogue: Swaggering Corsair (the raid static), Giltgrove Stalker (the blocker restriction).
Paths: `data/{card}.ron`, maps, `tests/scenario/q102_batch_b.rs`, `tests/q102_batch_b.rs`, record
`build/campaign/families/q102-02-raid-counters/family.md`.

### Family 03 — `03-sac-cost-removal` (3 cards)

| Card | Oracle ID | Cost | Payload |
|---|---|---|---|
| Fiery Conclusion | `91af3c81-615a-4b89-acf2-34c72001ebbd` | `{1}{R}` | 5 damage to target creature |
| Spontaneous Combustion | `0f81064d-01cd-4a61-8aea-2544e4d14b70` | `{1}{B}{R}` | 3 damage to each creature |
| Launch Party | `f713a6b4-bd9c-4bc3-9e00-26ecf16e4a92` | `{3}{B}` | Destroy target creature; its controller loses 2 life |

Shape: `additional_costs: [SacrificePermanent(creature you control)]` + one removal payload.
Analogues: Collateral Damage (the cost), Dakmor Plague (DamageAll), Certain Death / Hideous End
(Destroy + controller drain). Paths: `data/{card}.ron`, maps, `tests/scenario/q102_batch_c.rs`,
`tests/q102_batch_c.rs`, record `build/campaign/families/q102-03-sac-cost-removal/family.md`.

## Round-1 findings and fixes (round 2 input)

All three reviewers returned **changes required**. The same two defects were found in every family:

1. **Vacuous stale-target / persistence evidence.** Round 1 accepted a bare state splice that left the
   cast's target receipt current, and a raw `GameObject::power` write that nothing recomputed. Fixed:
   - `q102_batch_a.rs` and `q102_batch_c.rs` now move the victim with
     `move_permanent_to_graveyard` (bumps `zone_change_generation`), assert the engine's own
     `fizzles (no legal targets)` log, check the spent pool, and add a live bystander that must not be
     retargeted.
   - `q102_batch_b.rs` now applies the shrink as a layer-7b `ContinuousEffect`, asserts
     `effective_power == Some(1)`, passes one command boundary, and only then rechecks the block.
   - Each fix was probed against an engine mutation: disabling the CR 608.2b fizzle branch fails the
     two stale-target tests; dropping a shrunken blocker from combat fails the persistence canary.
2. **Records overclaimed delivery.** All three records said "verified, delivered" and cited a
   `status.tsv` row; no q102 row existed and nothing was committed. Fixed: status now reads
   "review round 2 pending; gate not run", and the mutation tables are scoped to the right family.
3. **Freeze-scope gap.** `freeze.py` listed the q101 family records. Fixed: it now lists the three
   q102 records, so this round's manifest and snapshot include them.
4. Nit fixes: the registry tests now assert the printed type line; the maps include the
   `CounterKind::PlusOnePlusOne` reference and the precise `PowerComparison::AtMost` path; the weak-
   blocker test reads the published legal-block-pair offer with a legal strong blocker alongside; the
   two canaries assert the spell is still on the stack; CR 118.12 was corrected to 701.21a.

Nothing in the engine was changed (verified by `git status` on the three engine source trees).

## Post-review delivery requirements (not defects)

- One consolidated full gate for the whole batch after review fixes: focused tests, formatting,
  Clippy, registry/CardData identity, `git diff --check`, then `build/campaign/run-final-gate.sh`
  (`scripts/verify.ps1 -Side Rust -CardData`).
- Metadata was refreshed once at `card-data-fa4da943-091b-4741-a687-537b9652793f`; the diff was
  reviewed for unrelated fingerprint drift (only the nine new rows and the checklist increments).

## Requests to every reviewer

1. Verdict: approved for reviewed semantics, changes required, or unable to assess (with reason).
2. Blocking correctness defects: file/line, concrete failure, smallest required correction.
3. Missing required evidence: exact unproven behavior and the root action requested. Call out any
   pending gate separately rather than as a code defect.
4. Optional improvements, explicitly non-blocking; "none" is fine.
5. Evidence inspected and limits: the product digest you recomputed, logs/exit codes inspected,
   remaining delivery checks.

Also check the recurring finding across runs 96–101: **a vacuous test** — an assertion that would
still pass without the behaviour it claims to prove. Ask whether each test's expectation would fail
under a plausible wrong implementation, and say which specific assertion pins which printed value.
