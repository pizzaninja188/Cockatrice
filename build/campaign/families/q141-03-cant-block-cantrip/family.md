# q141-03-cant-block-cantrip

Three red spells whose shared typed shape is one
`ApplyCombatRestriction(scope: Chosen((kind: Creature)), restriction: (cant_block: true))` with a
one-creature target group, plus a shipped rider. Beat a Path ships the same restriction on a 0–2
group; Abandon the Post ships it with flashback; Infiltrate ships the single-target 1–1 group for
the sibling "can't be blocked" restriction.

## Cards

| Card | Oracle ID | Cost | Rider |
|---|---|---|---|
| Demonic Dread | `b090f1e5-1f7e-4492-9928-c5911a8ef95b` | `{1}{B}{R}` | Cascade |
| Renegade Tactics | `7fbcd256-c132-406f-a490-df9709835504` | `{R}` | Draw 1 |
| Stun | `d3491972-44c5-4962-a680-42b79357a189` | `{1}{R}` | Draw 1 |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v141/families/q141-03-cant-block-cantrip/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts:
**9 / 1 / 2**.

## Rulings

- **Demonic Dread** (2021-06-18): cascade triggers on cast, exiles until the first cheaper
  nonland, offers only that card, and the cast is optional; a countered cascade spell still
  leaves its cascade trigger to resolve. The printed mana value is 3.
- **Renegade Tactics** (2020-11-10): if the target is illegal as the spell resolves, the spell
  doesn't resolve and its controller does not draw.
- **Stun** (2004-10-04): it must be used before blockers are declared to affect blocking; a later
  use still draws a card but has no other effect.

## The stable typed shape

1. Index 0: `ApplyCombatRestriction` with `scope: Chosen((kind: Creature))` and
   `restriction: (cant_block: true)`; the until-end-of-turn cleanup removes it (CR 514.2).
2. Target group: `min: 1`, `max: 1`, `effect_indices: [0]`.
3. Riders: Demonic Dread's `spell_keywords: [Cascade]`; Renegade Tactics and Stun's
   `Draw(count: 1)` at index 1.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Demonic Dread | Beat a Path's restriction + Bituminous Blast's cascade | `{1}{B}{R}` sorcery, cascade, no draw |
| Renegade Tactics | Beat a Path's restriction + the shipped `Draw(count: 1)` | `{R}` sorcery |
| Stun | Beat a Path's restriction + the shipped `Draw(count: 1)` | `{1}{R}` instant |

## Canaries and tests

- Simplest canary: **Stun** — the target is published as "Can't block", is not offered as a
  blocker, the forbidden block is rejected, and Stun draws one.
- Hardest canary: **Demonic Dread** — cascade offers the prepared cheaper nonland above the
  spell, declining still applies the restriction, and the restriction survives the cascade
  resolution.
- Tests: `tricerules-core/tests/scenario/q141_batch_a.rs` (five restriction scenarios) and
  `tricerules-cards/tests/q141_batch_a.rs` (identity, fingerprint and typed-shape checks).
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`; preparation check
  `card-evidence-71cf4647-2add-46ad-8b0f-836e846e04e3`.

## Evidence

- Red with the RONs absent: the batch canary failed at `missing card data` before implementation
  (`build/campaign/queue-v141/evidence/q141-red.log`).
- Green: **15/15** batch scenarios (`q141-scenario-green.log`) and **5/5** registry tests
  (`q141-registry-green.log`).
- Preparation: formatting (`q141-fmt.log`), focused Clippy (`q141-clippy.log`), review-map/test
  reference check (`q141-evidence-check.log`).
- Metadata Refresh added exactly nine fingerprint rows and nine checklist flips for the batch
  (`build/verification-logs/card-data-e41c0309-a705-41f3-aa2f-a6c663c97e25/`).

## Review

Round 1 independent review of frozen bundle `review-bundle-q141-03-cant-block-cantrip`
(SHA-256 `29355fa159f6423806dc169c1a1872f51d0b4c0bad8d597ccd945d30a715a95c`):
**APPROVED**, no blocking correctness defects and no missing semantic evidence. Accepted
non-blocking nits fixed without another review: review-map fixtures were narrowed to the tests
that actually execute each card; Renegade Tactics now asserts its exact two-effect count like
Stun; the preparation citation was refreshed. Deferred optional coverage: a Stun-specific
stale-target scenario (Renegade Tactics shares the same effect program), a two-target rejection
test, and a cascade threshold case above mana value 2.

## Batch

Queue-v141 consolidated full gate `verify-6a34d883-3df2-487f-aeea-7644d61de7d0`, exit 0:
**13,408 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v141
families (9 cards; `q141-01-divided-damage`..`q141-03-cant-block-cantrip`). Product commit
`e089c16b7`; remote `e089c16b739cdbbe5917010406325fd959a20762`. The gate ran on the frozen
reviewed tree and the product commit captures those exact bytes.

## MTG applicability

All three cards are Commander-legal. CR 509.1b (a block declaration that disobeys a restriction
is illegal), 611.2a/514.2 (until end of turn), 115.1/601.2c (target at cast), 608.2b (stale target
fizzles the whole spell and the draw) and 702.85a-c (cascade). Manual/GUI acceptance is **N/A**;
the cards reuse the shipped combat-restriction, cascade and draw prompts.
