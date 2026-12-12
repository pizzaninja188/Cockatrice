# q138-02-sacrifice-counter

Three creatures whose shared typed shape is one activated ability with
`SacrificePermanent(filter: (kind: Creature, controller: You))` and
`PutCounters(counter: PlusOnePlusOne, count: 1, subject: Source)`.

## Cards

| Card | Oracle ID | Cost | Type | Extra static |
|---|---|---|---|---|
| Bloodflow Connoisseur | `ddb2fb87-235a-4365-aa25-40c197425e43` | `{2}{B}` | Creature — Vampire 1/1 | — |
| Carrion Feeder | `a1cc5e37-b09a-4b7f-afd5-77c1c35aa425` | `{B}` | Creature — Zombie 1/1 | This creature can't block |
| Scarland Thrinax | `1a185f90-69eb-496b-8e38-8dcf241a84a4` | `{B}{R}{G}` | Creature — Lizard 2/2 | — |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v138/families/q138-02-sacrifice-counter/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts:
**1 / 0 / 0**.

## Rulings

- **Bloodflow Connoisseur** (2018-12-07): you can sacrifice it to pay the cost for its own ability;
  in that case nothing happens as the ability resolves. The source is no longer a battlefield object
  when `PutCounters(subject: Source)` resolves, so no counter is placed. The shared scenario covers
  the same behavior for all three cards.
- Carrion Feeder and Scarland Thrinax have no card-specific pinned ruling.

## The stable typed shape

- One `activated_abilities` entry with exactly
  `costs: [SacrificePermanent(filter: (kind: Creature, controller: You))]` and
  `effect: [PutCounters(counter: PlusOnePlusOne, count: 1, subject: Source)]`.
- Carrion Feeder additionally has one `static_abilities` entry:
  `SelfCombatRestriction(restriction: (cant_block: true))`.
- The sacrifice is a selection cost, not a target (CR 701.21a); shroud and hexproof do not apply.
  The ability has no mana or tap cost. Counters are added in layer 7d (CR 613.4c).

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Bloodflow Connoisseur | Bloodthrone Vampire's sacrifice-cost activation | source +1/+1 counter instead of a pump; 1/1 Vampire for `{2}{B}` |
| Carrion Feeder | the same activation + Jungle Lion's source-only block restriction | 1/1 Zombie for `{B}`; two printed lines |
| Scarland Thrinax | the same activation | 2/2 Lizard for `{B}{R}{G}` |

## Canaries and tests

- Simplest canary: **Bloodflow Connoisseur** — sacrifice another creature, resolve, assert exactly
  one +1/+1 counter and the printed body increase.
- Hardest canary: **Carrion Feeder** — the can't-block restriction is published and the engine
  rejects it as a blocker, plus the shared self-sacrifice and accumulation scenarios.
- All three cards accumulate two counters; all three can sacrifice themselves with no counter; all
  three reject an opponent's creature as the cost; all three need no mana and remain untapped.
- Tests: `tricerules-core/tests/scenario/q138_batch_a.rs` (six family scenarios) and
  `tricerules-cards/tests/q138_batch_a.rs` (identity, exact shape and fingerprint).

## Evidence

- Red with the family RONs absent: the family scenarios fail at `MissingCard(...)` or
  `Illegal("no such activated ability")` (`build/campaign/queue-v138/evidence/q138-red.log`).
- Green: six family scenarios pass, with the batch total 23/23
  (`build/campaign/queue-v138/evidence/q138-scenario-green.log`); registry 5/5
  (`build/campaign/queue-v138/evidence/q138-registry-green.log`).
- Preparation: `build/verification-logs/prepare-card-batch-bbe8385c-8bfa-4c76-9616-ba123723a2f1/`
  is the final ten-card run (format, canonical IDs, conformance, 26 focused tests, authoring lint,
  all-map batch and metadata Refresh); the earlier eleven-card run was
  `prepare-card-batch-614d2add-335c-4dc1-b6b9-2febb07d48bd/`.
- Review maps validated by `check-card-evidence.ps1 -Preparation` on the ten-map selection
  (`build/verification-logs/card-evidence-b2266723-792e-46d0-a757-af376b4c249a/`); the earlier
  eleven-map run was `card-evidence-140ebdfd-990f-4212-82e0-92caf9a809d2/`.
- Metadata: the final Refresh added exactly ten fingerprint rows and ten checklist flips with no
  unrelated drift (`build/verification-logs/card-data-95df09b3-fc66-4dec-86ad-5cb815315cc3/`); the
  earlier eleven-card runs were `card-data-4884e06d-...` and `card-data-84929222-...`.

## Review

Round 1 independent review of frozen bundle `review-bundle-q138-02-sacrifice-counter`, bundle
SHA-256 `bc2e7a3b0020be9ccfe40c90386111f37647887f545128ed4be089c692f2d858`: **APPROVED**, no
blocking defects. Accepted non-blocking evidence nits recorded without a re-review: the frozen
scenario proves the forbidden block is rejected but does not add the Jungle Lion positive control or
the rules-annotation assertion; the canary asserts the sacrificed card's zone but not explicit
graveyard-list membership; the shape test does not assert the absence of targeting/triggered
abilities/keywords. The typed contract and engine single-object scope establish the source-only
restriction, and the registry test pins the variant. Shared-file changes after this frozen bundle
only removed the unrelated ejected Bone Harvest cases; no card in this family changed.

## Batch

Queue-v138 consolidated full gate `verify-77954d72-a029-4b01-aa17-85396914fe42`, exit 0:
**13,345 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v138 families
(10 cards). Product commit `655d9700e`; remote `655d9700eb838e0215eb6565cc10c675ba7f4855`. The
batch gate ran after the Bone Harvest ejection and the accepted evidence-only corrections; the
family records and status update are in the following delivery-record commit.

## MTG applicability

All three cards are Commander-legal. CR 602.1a/602.2 (activated ability and cost), 701.21a
(sacrifice as a cost), 122.1/122.2 (counters), 613.4c (layer 7d), 509.1b (block restriction) and
704.4 (state-based actions after the program). Manual/GUI acceptance is **N/A**; the cards reuse the
shipped sacrifice-selection and counter-placement surfaces.
