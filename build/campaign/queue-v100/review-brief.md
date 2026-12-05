# queue-v100 review brief

Three frozen families, 11 cards. Reviewers: one per family, inspection only, blocking defects only,
separate from non-blocking nits.

## Repository

- Repo: `/home/ubuntu/Cockatrice`
- Branch: `card-campaign`
- Base: `d986af671` (current head at freeze; the family commit will follow)
- Queue: `build/campaign/queue-v100/`

## Contract to follow

Read `docs/CARD-REVIEW.md` and follow it exactly. Allowed: read files/logs, search source, inspect
git, compute hashes. Forbidden: Cargo in any mode, tests, builds, lint/format, verify scripts,
generators, metadata Refresh/Check, packet generation, any write, commit or push.

Assess root-supplied logs for matching scope and real exit codes; state that execution evidence was
**inspected, not independently reproduced**. A gate intentionally scheduled after review is a
pending root delivery requirement, not a reason for another review round.

## What is frozen, and how to verify it

- Manifest: `build/campaign/queue-v100/review/manifest-r1.json`
- Manifest SHA-256: see `build/campaign/queue-v100/review/manifest-r1.sha256`
- Snapshot: `build/campaign/queue-v100/review/snapshot-r1.tar`
- **Product digest** (the 36 product files the gate and reviewers judge):
  `product_digest` in the manifest. Record files are hashed separately because a record cannot cite
  the commit SHA that contains it without changing afterwards.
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

### Family 01 — `01-convoke-spells` (5 cards)

| Card | Oracle ID | Cost | Payload |
|---|---|---|---|
| Meeting of Minds | `3b91dc3e-46ef-4a68-829f-ef7d79598cf7` | `{3}{U}` | Draw two |
| Mob | `5307a61f-2142-4e12-8329-ceb729f6eb79` | `{4}{B}` | Destroy target creature |
| Meditation Puzzle | `724c29a2-1783-401e-887c-2189afd5a944` | `{3}{W}{W}` | Gain 8 life |
| Pause for Reflection | `a7f266b5-7258-4eaa-b447-66460ec38505` | `{2}{G}` | Prevent all combat damage this turn |
| Sundering Vitae | `132c8a62-00bc-4b89-b775-099d8909f200` | `{2}{G}` | Destroy target artifact or enchantment |

Shape: `keywords: [Convoke]` + one payload. Analogue: Overwhelm, Gather Courage, Stoke the Flames.
Paths: `data/{card}.ron`, `authoring/review-maps/{card}.json`,
`tests/scenario/q100_batch_a.rs` (core), `tests/q100_batch_a.rs` (registry),
record `build/campaign/families/q100-01-convoke-spells/family.md`.

### Family 02 — `02-tutor-sorceries` (3 cards)

| Card | Oracle ID | Cost | Rider |
|---|---|---|---|
| Diabolic Tutor | `14589b6b-1814-46f9-a364-83cc15dacac2` | `{2}{B}{B}` | none |
| Razaketh's Rite | `0ab0be8e-d6be-411b-827f-584bb5d03766` | `{3}{B}{B}` | Cycling `{B}` |
| Diabolic Intent | `038519b9-bca8-4b27-b5ac-2409595469d0` | `{1}{B}` | Additional cost: sacrifice a creature |

Shape: `SearchLibrary(filter: None, destination: Hand)` + rider. Analogue: Demonic Tutor, Mystical
Tutor. Paths: `data/{card}.ron`, maps, `tests/scenario/q100_batch_b.rs`,
`tests/q100_batch_b.rs`, record `build/campaign/families/q100-02-tutor-sorceries/family.md`.

### Family 03 — `03-destroy-creature-or-planeswalker` (3 cards)

| Card | Oracle ID | Cost | Announced additional cost |
|---|---|---|---|
| Powerstone Fracture | `f13baf38-27fc-4c5d-8fee-459eefdb32da` | `{1}{B}` | sacrifice an artifact or creature |
| Annihilating Glare | `a75087aa-41bd-4e0f-a118-61b5209356f5` | `{B}` | pay `{4}`, or sacrifice an artifact or creature |
| Spark Harvest | `25756e33-25e5-4976-8cce-a39fa2c4b007` | `{B}` | sacrifice a creature, or pay `{3}{B}` |

Shape: `Destroy(Chosen(Creature | Planeswalker))` + one announced cost. Analogue: Dreadbore, Deadly
Derision, Fanatical Offering, Bitter Triumph. Paths: `data/{card}.ron`, maps,
`tests/scenario/q100_batch_c.rs`, `tests/q100_batch_c.rs`, record
`build/campaign/families/q100-03-destroy-creature-or-planeswalker/family.md`.

## Post-review delivery requirements (not defects)

- One consolidated full gate for the whole batch after review fixes: focused tests, formatting,
  Clippy, registry/CardData identity, `git diff --check`, then `build/campaign/run-final-gate.sh`
  (`scripts/verify.ps1 -Side Rust -CardData`).
- Metadata was refreshed once at `card-data-b3ea4d41-7c06-4975-be77-8873089d1eab`; the diff was
  reviewed for unrelated fingerprint drift.

## Requests to every reviewer

1. Verdict: approved for reviewed semantics, changes required, or unable to assess (with reason).
2. Blocking correctness defects: file/line, concrete failure, smallest required correction.
3. Missing required evidence: exact unproven behavior and the root action requested. Call out any
   pending gate separately rather than as a code defect.
4. Optional improvements, explicitly non-blocking; "none" is fine.
5. Evidence inspected and limits: the product digest you recomputed, logs/exit codes inspected,
   remaining delivery checks.

Also check the recurring finding across runs 96–99: **a vacuous test** — an assertion that would
still pass without the behaviour it claims to prove. Ask whether each test's expectation would fail
under a plausible wrong implementation, and say which specific assertion pins which printed value.
