# q172-01-activated-sacrifice-damage (3 cards)

## Selection

Queue-v172 family 1, three cards. The stable typed shape is one `{T}, Sacrifice this creature:`
activated ability (`costs: [Tap, SacrificeSelf]`) whose `SpellEffectKind::DamageTarget` points one
`ObjectFilter { kind: Creature, combat_role: AttackingOrBlocking }` target at a printed 3 or 2
damage, with the printed `Flying` keyword on Divebomber Griffin and Dive Bomber and no keyword on
Expendable Troops. Shipped analogues: Cosmium Blast / Burning Oil's combat-role `DamageTarget`,
Flamecast Wheel / Explosive Apparatus / Moonglove Extract's tap-and-sacrifice activated cost, and
the shipped `Keyword::Flying` contract. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v172/revalidation.tsv` (all `PASS`). The preliminary staging drafts matched the
printed costs, types, bodies and damage totals; the reviewed definitions add the exact CR/ruling
comments and the targeting/primitive map references.

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 11e84e48-0f18-41b6-9f2a-30c64aecf9a7 | Divebomber Griffin | {3}{W}{W} | Creature — Griffin | 3/2 | Flying / {T}, Sacrifice this creature: It deals 3 damage to target attacking or blocking creature. |
| 9c121cc4-1ef4-4b8c-bcb1-d3f56f576d84 | Dive Bomber | {3}{W} | Creature — Bird Soldier | 2/2 | Flying / {T}, Sacrifice this creature: It deals 2 damage to target attacking or blocking creature. |
| 70ebd18a-c878-4a93-b7c4-3f7a2aa65f5e | Expendable Troops | {1}{W} | Creature — Human Soldier | 2/1 | {T}, Sacrifice this creature: It deals 2 damage to target attacking or blocking creature. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v172/families/q172-01-activated-sacrifice-damage/`, copied from the pinned
bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Divebomber Griffin 0, Dive Bomber 0, Expendable Troops 0.

## Rulings and rules

Governing CR concepts: CR 602.1/602.2a (activated ability; activation is put on the stack after
costs are paid), CR 118.3 and 701.21a (tap and sacrifice as activation costs), CR 115.1 and
601.2c (one target chosen on activation), CR 508.1/509.1 (declared attackers and blockers),
CR 120.3 (damage), CR 704.5g (state-based lethal damage), CR 608.2b (a stale sole target fizzles),
and CR 702.9a-b (Flying). None of the three cards has a pinned ruling.

Card-specific clauses are all **EXERCISED**:

- Divebomber Griffin casts for `{3}{W}{W}`, is a 3/2 with Flying, and its activated ability pays
  `{T}` and sacrifices itself to deal exactly 3 damage to an attacking creature (a 4/4 survives
  with exactly 3 marked damage) or to an opposing blocking creature.
- Dive Bomber casts for `{3}{W}`, is a 2/2 with Flying, and deals exactly 2 damage through the
  same paid tap-and-sacrifice cost to an attacking or opponent-controlled blocking creature.
- Expendable Troops casts for `{1}{W}`, is a 2/1 with no keyword, and its 2 damage kills a 2/2
  attacking creature while resolving through the same cost shape.
- For each card, a missing target, an idle creature and a player are rejected atomically with the
  source untapped on the battlefield and the stack empty; a tapped source cannot activate; after
  a legal activation the source is already in the graveyard as a paid cost, and a target that
  left before resolution makes the ability fizzle with no damage to any bystander.

## The stable typed shape

Divebomber Griffin line 1 maps to `/faces/0/keywords` (`[Flying]`); line 2 maps to
`/faces/0/activated_abilities/0` with `OracleLines([2])`, `costs: [Tap, SacrificeSelf]`,
`effect: [DamageTarget(amount: 3, target: (kind: Creature, combat_role: AttackingOrBlocking))]`
and one explicit `targeting` group (`min: 1, max: 1`, prompt `"Choose target attacking or blocking
creature"`, `effect_indices: [0]`). Dive Bomber has the same shape with line 1 keywords, line 2
ability and printed amount 2. Expendable Troops has one line 1 mapping to the same ability shape
at printed amount 2, with no keywords. All three have normal Battlefield source zone, normal
timing, no other abilities, programs or targets.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Divebomber Griffin | Cosmium Blast combat-role damage + Flamecast Wheel tap-sacrifice cost + Flying | `{3}{W}{W}`, 3/2 Griffin, 3 damage, printed Flying |
| Dive Bomber | Divebomber Griffin shape | `{3}{W}`, 2/2 Bird Soldier, 2 damage, printed Flying |
| Expendable Troops | Dive Bomber shape | `{1}{W}`, 2/1 Human Soldier, 2 damage, no keyword |

## Canaries and tests

- Simplest canary: **Expendable Troops** — casts for `{1}{W}`, is 2/1 with no keyword, then pays
  tap and sacrifice to deal exactly 2 damage to an attacking 2/2.
- Hardest canary: **Divebomber Griffin** — casts for `{3}{W}{W}`, is 3/2 with Flying, and deals
  exactly 3 damage to a 4/4 attacker while paying tap and sacrifice.
- Remaining card: **Dive Bomber** — `{3}{W}`, 2/2 Flying, 2 damage to attackers/opposing blockers.
- `scenario q172_batch_a::q172_canary_simplest_expendable_troops_casts_and_deals_two`
- `scenario q172_batch_a::q172_canary_hardest_divebomber_griffin_casts_and_deals_three`
- `scenario q172_batch_a::q172_activated_sacrifice_damage_cards_match_printed_costs_bodies_and_keywords`
- `scenario q172_batch_a::q172_activated_sacrifice_damage_cards_deal_printed_amounts_to_attackers`
- `scenario q172_batch_a::q172_activated_sacrifice_damage_cards_target_an_opposing_blocker`
- `scenario q172_batch_a::q172_activated_sacrifice_damage_cards_reject_illegal_and_stale_targets`
- `mechanic_registry::q172_batch_a::q172_batch_identity_matches_the_pinned_bulk`
- `mechanic_registry::q172_batch_a::q172_activated_sacrifice_damage_matches_printed_shape`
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

Divebomber Griffin line 1 maps to `/faces/0/keywords` and line 2 to `/faces/0/activated_abilities/0`
and its target prompt; Dive Bomber has the same mapping; Expendable Troops line 1 maps to the
activated ability and target prompt. The ability has one public creature target whose attacking or
blocking role is rechecked by the shared combat-role filter on activation and resolution; the
source is sacrificed as a cost and never becomes a hidden-information choice. No engine, protobuf,
relay or client surface changed; manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 602.1/602.2a, 118.3, 701.21a, 115.1/601.2c,
508.1/509.1, 120.3, 704.5g, 608.2b and 702.9a-b. No production engine, protobuf, relay or client
change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q172-01-activated-sacrifice-damage`, SHA-256
`f7e2a82a7353c1bf207eadaeb5e3844d17bd2814c38726b66d429f5dbec285d0`): **APPROVED for reviewed
semantics**, no blocking defects, no missing required evidence and no non-blocking nits. The
reviewer verified the manifest, pinned bulk/rulings and recomputed hashes, then traced costs,
target legality, combat-role scope, exact damage and stale-target paths; no semantic rework and
no delta review were required.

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
