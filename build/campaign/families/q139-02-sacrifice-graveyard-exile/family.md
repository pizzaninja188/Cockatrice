# q139-02-sacrifice-graveyard-exile

Three creatures whose shared activated ability is `SacrificeSelf` followed by a targeted
`MoveGraveyardCards(filter: (owner: AnyPlayer), destination: Exile)`. Ghost Vacuum ships the exact
targeted graveyard exile; `SacrificeSelf` is the shipped cost shape.

## Cards

| Card | Oracle ID | Cost | Type | P/T | Extra |
|---|---|---|---|---|---|
| Crypt Creeper | `00b3971b-5bf7-4a3f-9607-6265f9af9098` | `{1}{B}` | Creature — Zombie | 2/1 | — |
| Heap Doll | `aa7f0f15-bcbb-4af5-ad31-ff215dd81e71` | `{1}` | Artifact Creature — Scarecrow | 1/1 | — |
| Sewerdreg | `f05e3fb4-a7e0-4dfa-9f3e-5109be79ef16` | `{3}{B}{B}` | Creature — Spirit | 3/3 | Swampwalk |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v139/families/q139-02-sacrifice-graveyard-exile/`, copied from the pinned
bulk SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned
rulings SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling
counts: **1 / 0 / 0**.

## Rulings

- **Crypt Creeper** (2012-05-01): the ability can be activated only if a card in a graveyard can
  be targeted, and it cannot target itself because the source is on the battlefield when targets
  are chosen. The implementation chooses targets before paying `SacrificeSelf` (CR 602.2b), so
  this path is exact.

## The stable typed shape

```
costs: [SacrificeSelf]
effect: [MoveGraveyardCards(filter: (owner: AnyPlayer), destination: Exile)]
targeting: Some((groups: [(min: 1, max: 1, effect_indices: [0])]))
```

Sewerdreg adds `evasions: [Landwalk(land_subtype: "Swamp")]` on the same face. A battlefield
permanent is not a legal target; a graveyard with no cards rejects the activation and pays no
cost. The source is put into its owner's graveyard as the cost.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Crypt Creeper | Ghost Vacuum's exile-target ability | `SacrificeSelf` replaces `{T}` |
| Heap Doll | Crypt Creeper | artifact creature, `{1}`, 1/1 |
| Sewerdreg | Crypt Creeper + Whispering Shade's Swampwalk | five mana, 3/3, Swampwalk |

## Canaries and tests

- Simplest canary: **Heap Doll** — one mana, sacrifices itself and exiles the chosen graveyard
  card.
- Hardest canary: **Sewerdreg** — five mana, 3/3, Swampwalk plus the same sacrifice ability.
- Crypt Creeper proves the battlefield source cannot target itself; the no-target scenario proves
  activation rejection without a legal graveyard card.
- Tests: `tricerules-core/tests/scenario/q139_batch_a.rs` (five family scenarios) and
  `tricerules-cards/tests/q139_batch_a.rs` (identity, exact shape, Swampwalk and fingerprints).

## Evidence

- Red/green: the batch red log shows the missing RON path; the final 19/19 scenario and 5/5
  registry logs include this family (`build/campaign/queue-v139/evidence/`).
- Review maps validated by `check-card-evidence.ps1 -Preparation`
  (`build/verification-logs/card-evidence-35c0a87e-022e-42fd-aff9-11a3269afd4a/`).
- Metadata Refresh added exactly eleven fingerprint rows and eleven checklist flips
  (`build/verification-logs/card-data-bbf83bc7-497d-4d09-ad2e-3bfe3908ffca/`).

## Review

Round 1 independent review of frozen bundle `review-bundle-q139-02-sacrifice-graveyard-exile`
(bundle SHA-256 `57b4258a93024291091ca352fa0cf6aacbc9576d3d40195863fbfb6b19a06d6b`):
**APPROVED**, no blocking correctness defects and no missing semantic evidence. Optional nits
(error-text assertions, a stronger no-target availability assertion and direct Swampwalk combat
coverage) were recorded as non-blocking; the shipped landwalk path and registry assertion are the
reviewed reuse evidence.

## Batch

Queue-v139 consolidated full gate `verify-655885ae-ef99-4978-b059-53e595298b7a`, exit 0:
**13,369 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v139 families
(11 cards; `q139-01-graveyard-exile-spells`..`q139-03-tap-untap-cantrips`). Product commit
`3f33e0032`; remote `3f33e0032e5f3a3ddc12d73393dadcf45d683142`. The gate ran on the unchanged
reviewed tree after the round-1 review and the family-03 evidence-only delta review.

## MTG applicability

All three cards are Commander-legal. CR 602.1a/602.2 (activated ability; targets chosen before
costs), 701.21a (sacrifice as a cost), 406.2/701.7b (exile), 608.2b (stale target) and 702.14a-d
(landwalk). Manual/GUI acceptance is **N/A**; the cards reuse the shipped sacrifice and
graveyard-exile prompts.
