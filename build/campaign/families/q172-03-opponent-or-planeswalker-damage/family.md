# q172-03-opponent-or-planeswalker-damage (3 cards)

## Selection

Queue-v172 family 3, three cards. The stable typed shape is a Sorcery spell effect
`DamageTarget(amount: Fixed(6|5|7), target: ObjectFilter { any_of: [OpponentPlayer,
AnyPermanent(permanent_types: [Planeswalker])] })` with one explicit target group and prompt
`"Choose target opponent or planeswalker"`. Inferno Jet additionally has the printed hand-zone
Cycling `{2}` activated ability (`source_zone: Hand`, `costs: [Mana("{2}"), DiscardSelf]`,
`effect: [Draw(count: 1)]`, presentation line 2). Shipped analogues: Flame Jet's
player-or-planeswalker damage and hand-zone Cycling `{2}`, Goretusk Firebeast's recursive
`any_of` damage target, the shipped `TargetKind::OpponentPlayer` kind, and Ridge Rannet's
Cycling `{2}` shape. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v172/revalidation.tsv` (all `PASS`). The printed "opponent" branch is the existing
`TargetKind::OpponentPlayer` (not `AnyPlayer`), while the planeswalker branch is intentionally any
planeswalker with no controller restriction.

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 50c13b38-9865-4c60-b2df-3fd6e3a9c6a2 | Inferno Jet | {5}{R} | Sorcery | | ~ deals 6 damage to target opponent or planeswalker. / Cycling {2} |
| b3b58231-d532-423b-91d0-78d9c0f66f0f | Burning Fields | {4}{R} | Sorcery | | ~ deals 5 damage to target opponent or planeswalker. |
| d9cb5ae8-5594-46c4-9b77-4f9c6402bcd2 | Searing Flesh | {6}{R} | Sorcery | | ~ deals 7 damage to target opponent or planeswalker. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v172/families/q172-03-opponent-or-planeswalker-damage/`, copied from the
pinned bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Inferno Jet 0, Burning Fields 0, Searing Flesh 0.

## Rulings and rules

Governing CR concepts: CR 115.1/601.2c (one opponent-or-planeswalker target chosen on cast),
CR 120.3a (damage to a player causes life loss), CR 120.3c (damage to a planeswalker removes
loyalty counters), CR 608.2b (a stale sole target fizzles), CR 702.29a-b (Cycling is a hand-zone
activated ability; pay the printed cost, discard this card, draw a card), CR 118.3 (costs) and
CR 305/306/planeswalker targeting rules as shared. No card has a pinned ruling.

Card-specific clauses are all **EXERCISED**:

- Burning Fields casts for `{4}{R}`, deals exactly 5 damage to the targeted opponent (or removes
  5 loyalty from an opposing or controlled planeswalker), and fizzles without player damage when
  its planeswalker target leaves before resolution.
- Inferno Jet casts for `{5}{R}`, deals exactly 6 damage to the targeted opponent or planeswalker,
  fizzles on a stale planeswalker target, and its `{2}` hand-zone cycling pays the exact colorless
  cost, discards itself into the graveyard, and draws exactly one card while leaving the
  opponent's hand untouched.
- Searing Flesh casts for `{6}{R}`, deals exactly 7 damage to the targeted opponent or a
  planeswalker, and fizzles on a stale planeswalker target.
- For each card, targeting the controller as a player is rejected atomically (no mana spent, card
  stays in hand, stack empty), and targeting a creature is rejected atomically; a planeswalker
  you control is a legal target (the printed planeswalker branch is not restricted to opponents).

## The stable typed shape

All three have no keywords, static abilities, triggered abilities or spell_program. Burning
Fields line 1 maps to `/faces/0/spell_effect/0` (`DamageTarget` amount 5) and
`/faces/0/targeting`; Searing Flesh is identical with amount 7; Inferno Jet line 1 is identical
with amount 6 and target `any_of` branches `[OpponentPlayer, AnyPermanent[Planeswalker]]`.
Inferno Jet line 2 maps to `/faces/0/activated_abilities/0` (`activated_01`, `OracleLines([2])`,
`source_zone: Hand`, `costs: [Mana(\"{2}\"), DiscardSelf]`, `effect: [Draw(count: 1)]`).
All targeting groups are one required singleton (`min: 1`, `max: 1`, prompt `"Choose target
opponent or planeswalker"`, `effect_indices: [0]`).

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Burning Fields | Flame Jet player-or-planeswalker damage + Goretusk Firebeast `any_of` | `{4}{R}` Sorcery, target opponent (not any player), 5 damage, no cycling |
| Inferno Jet | Flame Jet player-or-planeswalker damage and hand-zone Cycling `{2}` | `{5}{R}` Sorcery, target opponent branch, 6 damage, Cycling `{2}` |
| Searing Flesh | Burning Fields opponent-or-planeswalker damage | `{6}{R}` Sorcery, 7 damage, no cycling |

## Canaries and tests

- Simplest canary: **Burning Fields** — casts for `{4}{R}` and deals exactly 5 damage to the
  targeted opponent.
- Hardest canary: **Inferno Jet** — casts for `{5}{R}`, deals exactly 6 damage to the targeted
  opponent, then cycles from hand for `{2}` to discard itself and draw one.
- Remaining card: **Searing Flesh** — `{6}{R}` Sorcery deals exactly 7 damage to the opponent or
  a planeswalker.
- `scenario q172_batch_a::q172_canary_simplest_burning_fields_casts_and_damages_opponent`
- `scenario q172_batch_a::q172_canary_hardest_inferno_jet_deals_six_and_cycles`
- `scenario q172_batch_a::q172_opponent_or_planeswalker_damage_cards_match_printed_costs_and_amounts`
- `scenario q172_batch_a::q172_opponent_or_planeswalker_damage_cards_scope_planeswalkers_and_reject_self_or_creatures`
- `scenario q172_batch_a::q172_opponent_or_planeswalker_damage_cards_fizzle_on_stale_planeswalker_targets`
- `mechanic_registry::q172_batch_a::q172_batch_identity_matches_the_pinned_bulk`
- `mechanic_registry::q172_batch_a::q172_opponent_or_planeswalker_damage_matches_printed_shape`
- `mechanic_registry::q172_batch_a::q172_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary red (`../../queue-v172/evidence/q172-red-canaries.log`, exit 101): all six simplest/
  hardest canaries failed with `MissingCard` before any q172 definition existed. Focused simplest
  canary green (`q172-green-simplest-canaries.log`, exit 0): **3/3**. Focused hardest canary green
  (`q172-green-hardest-canaries.log`, exit 0): **3/3**.
- Focused final green after all nine definitions: scenario **18/18**
  (`q172-green-scenario.log`, exit 0) and registry **5/5** (`q172-green-registry.log`, exit 0).
- Preparation (`../../queue-v172/evidence/evidence-preparation.log`, exit 0): all workspace
  formatting checks, canonical card IDs, card conformance baseline, all 23 exact focused tests,
  authoring lint with `-D warnings`, 9 direct-RON review maps with executable test references and
  idempotent metadata Refresh.
- Metadata Refresh (`metadata-refresh.log`, exit 0): nine fingerprint rows and nine checklist
  flips; no unrelated fingerprint, fragment or checklist drift.
- Presentation audit (`presentation-audit.log`): PASS `problems: 0`; `git diff --check` PASS
  (`diff-check.log`); map-evidence subset PASS for the nine maps (`map-evidence-subset.log`).
- Independent review and combined batch gate are pending at freeze time; see handoff.

## Presentation, privacy, targets and choices

Burning Fields and Searing Flesh line 1 map to their spell_effect damage and targeting; Inferno Jet
line 1 maps to spell_effect damage and targeting, and line 2 maps to `/faces/0/activated_abilities/0`
with line presentation `[2]`. The spell target is public (opponent player or any planeswalker);
a stale planeswalker target fizzles and leaves both players' life totals unchanged. Cycling is
the shared hand-zone activated ability with its existing discard/draw presentation and no extra
hidden choice. No engine, protobuf, relay or client surface changed; manual/GUI acceptance is
**N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 115.1/601.2c, 120.3a, 120.3c, 608.2b, 702.29a-b and
118.3. No production engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q172-03-opponent-or-planeswalker-damage`, SHA-256
`cf677953498b0798df02cc891b6b9199a0189661d236e086d20455af22d9fda2`): **APPROVED for reviewed
semantics**, no blocking defects, no missing required evidence and no non-blocking nits. The
reviewer verified the manifest, pinned bulk/rulings (0 each), recomputed hashes, traced
opponent-or-planeswalker target legality, planeswalker loyalty damage, stale-target fizzling and
Inferno Jet cycling, and confirmed registry expectations were independent literals; no semantic
rework and no delta review were required.

Batch gate `verify-c2c533ca-ed55-4fa3-ad0c-f771d60ba0f9` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate covering
`q172-01-activated-sacrifice-damage`..`q172-03-opponent-or-planeswalker-damage` (9 cards):
CardData, the dependency boundary, every package format check, all-target Clippy and the full
Rust suite. **14,043 passed / 0 failed / 1 ignored across 21 suites** (the 14,020 baseline plus
23 new q172 tests: 18 scenario, 5 registry). Logs:
`build/campaign/queue-v172/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-c2c533ca-ed55-4fa3-ad0c-f771d60ba0f9/summary.json`. Product commit
`eac723ac1957b8b6682d627c047781db3fff44ae`; remote `origin/card-campaign` matched that SHA after
the push. Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or
physical-identity surface changed.
