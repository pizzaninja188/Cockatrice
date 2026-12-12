# q140-03-mill-spells

Four spells whose shared typed shape is one targeted
`MillTargetPlayer(count: N, target: (kind: AnyPlayer))` plus a shipped rider. Tome Scour and
Millstone ship the exact mill contract; Grapeshot ships Storm and Firebolt ships the flashback
alternative cost.

## Cards

| Card | Oracle ID | Cost | Mill | Rider |
|---|---|---|---|---|
| Brain Freeze | `464c0150-3dbc-403b-9ada-fef25ab1f29d` | `{1}{U}` | 3 | Storm |
| Dream Twist | `d569d969-ce39-4314-b5f0-76b45f5c4c7f` | `{U}` | 3 | Flashback `{1}{U}` |
| Glimpse the Unthinkable | `552f0163-a19d-4671-888f-044fc0354875` | `{U}{B}` | 10 | none |
| Thought Scour | `83101ba8-a569-4827-8c53-9ca0dfcd59a7` | `{U}` | 2 | Draw a card |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v140/families/q140-03-mill-spells/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts:
**5 / 6 / 0 / 2**.

## Rulings

- **Thought Scour** (2011-01-22): follow the instructions in order; targeting yourself mills the top
  two cards and then draws the next card. If the target player is illegal when it resolves, the
  spell does not resolve and its controller does not draw (CR 608.2b).
- **Dream Twist** (2021-03-19): flashback is an alternative cost; normal timing still applies; a
  spell cast with flashback is exiled afterward whether it resolves, is countered, or leaves the
  stack in any other way; a card put into the graveyard during your turn may be flashed back before
  another player acts.
- **Brain Freeze** (2022-12-08): a spell copy can be countered individually and countering the
  original does not affect the copies; the storm trigger itself can be countered, which prevents all
  copies; spells cast from non-hand zones and countered spells are counted; each copy may choose a
  new target independently; the copies are put directly onto the stack, are not cast, and are not
  counted by later storm spells.
- **Glimpse the Unthinkable** has no card-specific pinned ruling.

## The stable typed shape

1. Index 0: `MillTargetPlayer` with the printed fixed count and `target.kind: AnyPlayer`.
2. Optional rider: `Draw(count: 1)` after the mill (Thought Scour), `flashback_cost` on the face
   (Dream Twist), or `spell_keywords: [Storm]` (Brain Freeze).
3. Presentation: the physical spell carries its printed text; the typed nodes keep stable
   identities and need no face-level Oracle mapping (the spell-effect and keyword surfaces are
   already exact).
4. The target is carried by the mill effect, so the face has no separate `targeting` group; this is
   Tome Scour's shipped representation.

Mill is not a draw (CR 701.17a-b / 121.1). A short library is milled as far as possible. The milled
cards go to their owner's graveyard; the searching/target choice is public only through the target
announcement and the resulting graveyard moves. An illegal player target removes the whole spell,
including the draw.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Brain Freeze | Tome Scour's mill + Grapeshot's Storm | `{1}{U}`, mill three |
| Dream Twist | Tome Scour's mill + Firebolt's flashback | `{U}`, mill three, flashback `{1}{U}` |
| Glimpse the Unthinkable | Tome Scour's mill | `{U}{B}`, mill ten, no rider |
| Thought Scour | Tome Scour's mill + shipped Draw | `{U}`, mill two, then draw one |

## Canaries and tests

- Simplest canary: **Glimpse the Unthinkable** — the chosen opponent mills exactly ten and no card
  is drawn.
- Hardest canary: **Dream Twist** — the hand cast mills three and goes to the graveyard; the
  flashback cast mills three more and is exiled after resolution.
- Brain Freeze's Storm test casts one earlier spell, resolves the copy-target choice for the
  opponent player, and proves the original plus one copy mill six while the copy is not cast.
- Thought Scour's order test proves the top two cards are milled and the third is drawn; the
  three-player test proves a departed player target fizzles the whole spell and removes the draw.
- Tests: `tricerules-core/tests/scenario/q140_batch_a.rs` (six mill scenarios) and
  `tricerules-cards/tests/q140_batch_a.rs` (identity, mill/rider shape and fingerprint).
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`; preparation check
  `card-evidence-e40da17e-88aa-4b8b-a365-a4fd9a32b386` (and the earlier `card-evidence-9e36d0c1-56a0-4e84-981a-f9e8bf3ba199`).

## Evidence

- Red with the family RONs absent: `q140_mill_canary_glimpse_the_unthinkable_mills_exactly_ten`
  fails at `missing card data glimpse_the_unthinkable`, exit 101 (`q140-red.log`).
- Green: **14/14** batch scenarios (`q140-scenario-green.log`) and **5/5** registry tests
  (`q140-registry-green.log`).
- Preparation: formatting, focused Clippy, review-map/test-reference check, metadata Refresh
  (`q140-fmt.log`, `q140-clippy.log`, `q140-evidence-check.log`, `q140-refresh.log`).
- Metadata Refresh added exactly twenty fingerprint rows and twenty checklist flips
  (`build/verification-logs/card-data-9ecd25b3-42c6-4df4-bc7b-d8776d508f3e/`).

## Review

Round 1 independent review of frozen bundle `review-bundle-q140-03-mill-spells`
(bundle SHA-256 `8800b2f4ccf56f7202e3c1ac76b1e77a46f4a3c5c8706bfb31e19b32a79a4bfb`):
**APPROVED**, no blocking correctness defects and no missing semantic evidence. Accepted
non-blocking nits fixed without another review: the family record now describes the spell
presentation surface accurately (the physical spell carries its printed text) and cites the current
preparation run. The suggested countered-flashback scenario and a different-target Storm copy test
are deferred optional coverage; the RONs, tests, maps and fingerprints did not change after the
freeze.

## Batch

Queue-v140 consolidated full gate `verify-7558447e-705f-4538-a7b8-e2f1ef1beeff`, exit 0:
**13,388 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v140 families
(20 cards; `q140-01-fetch-lands`..`q140-03-mill-spells`). Product commit `e5d35ba5c`; remote
`e5d35ba5c963cfa6882442f42eb40af819bc1579`. The gate ran on the committed reviewed tree.

## MTG applicability

All four cards are Commander-legal. CR 701.17a-b (mill), 121.1 (mill is not a draw), 115.1/601.2c
(the player target at cast), 608.2b (stale targets), 702.40a (Storm) and 702.34a-b (flashback).
Manual/GUI acceptance is **N/A**; the cards reuse the shipped player-target, mill, draw and
flashback prompts.
