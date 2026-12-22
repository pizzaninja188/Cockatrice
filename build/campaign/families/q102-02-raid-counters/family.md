# queue-v102 family 02 — raid counters

Three creatures whose shared typed entry is the raid +1/+1-counter static, each with a different
shipped rider.

## Delivery summary

| Item | Value |
|---|---|
| Family | 02-raid-counters |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v102/` |
| Status | **verified: round-1 fixes applied, round-2 review approved, consolidated batch gate exit 0** |
| Batch gate | **`verify-e026ccf0-3269-4493-a8d9-b662b3cdd392` PASS (exit 0)** on the unchanged reviewed tree, covering 01-devoid-exile, 02-raid-counters and 03-sac-cost-removal (one gate for the batch) |

## Cards

| Card | Oracle ID | Cost | Body | Rider |
|---|---|---|---|---|
| Rigging Runner | `72b600e3-d671-4279-8ca6-9a3d6e774b53` | `{R}` | 1/1 Goblin Pirate | First strike |
| Storm Fleet Aerialist | `b128d0cf-77d9-4751-99c6-0f3bc3660318` | `{1}{U}` | 1/2 Human Pirate | Flying |
| War-Name Aspirant | `448c84f9-712b-4970-8719-2ab9c2a59d20` | `{1}{R}` | 2/1 Human Warrior | Can't be blocked by creatures with power 1 or less |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v102/families/02-raid-counters/source/`, joined
by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: 2 / 2 / 3.

1. **All three 2024-11-08 comments:** *"Raid abilities evaluate the entire turn to see if you attacked
   with a creature. That creature doesn't have to still be on the battlefield. Similarly, the player,
   planeswalker, or battle it attacked doesn't have to still be in the game or on the battlefield."*
   — **EXERCISED** by `q102_raid_counters_members_apply_the_printed_counter`, which removes the
   attacker from the battlefield before the raid permanent enters and still requires the counter.
2. **All three 2024-11-08 comments:** *"Raid abilities care only that you attacked with a creature. It
   doesn't matter how many creatures you attacked with or which player …"* — **EXERCISED** by
   `q102_raid_counters_adds_exactly_one_counter_regardless_of_attacker_count`, which attacks with two
   creatures and still requires exactly one counter.
3. **War-Name Aspirant 2014-09-20:** *"Once a creature legally blocks War-Name Aspirant, changing that
   creature's power to 1 or less won't change or undo that block."* — **EXERCISED** by the hardest
   canary, which blocks with a power-2 creature and then sets its effective power to 1 through a layer-7b
   continuous effect.

## The stable typed shape

One `StaticAbilityDef::EntersWithCounters { counter: PlusOnePlusOne, amount: Conditional(condition:
ForPlayers(players: Relative(Controller), quantifier: Any, predicate: AttackedThisTurn), when_true: 1,
otherwise: 0) }` — the reviewed shape from Swaggering Corsair. The rider is a per-card parameter.

## Why this is a composition and not a keyword list

The two keyword members print *different* keywords and the third member prints no keyword at all;
its rider is a static combat restriction. The registry test asserts that split (2 keyword members, 1
restriction member, and the two keyword sets unequal), so a future change that reduced the family to
a keyword list would fail.

## Canaries

- **Simplest: Rigging Runner.** The shared static plus one keyword.
- **Hardest: War-Name Aspirant.** Two printed statics; the second is a power-declared blocker
  restriction whose post-block persistence is pinned by a ruling.

## Intended red, then green

| Mutation | Observed red |
|---|---|
| War-Name Aspirant: blocker restriction `AtMost(1) → AtMost(2)` | the hardest canary's `a power-2 blocker is legal` fails |
| War-Name Aspirant: restriction emptied | `q102_raid_counters_war_name_aspirant_rejects_a_power_one_blocker` fails at registry load |
| Engine probe: drop a blocker from combat when its power falls to 1 | the corrected canary fails with `the legal block is not undone by the later power change` (left `Some([])`, right `Some([42])`) |

**Review round 1 found the original persistence canary tautological:** it wrote the raw
`GameObject::power` field and then read the same combat map back with no characteristics
recomputation in between, so the second assertion repeated the first. The fix types the shrink as a
layer-7b continuous effect, asserts `effective_power == Some(1)`, passes one command boundary, and
only then rechecks the block — and the engine probe above shows the corrected test catches a broken
persistence path. Every mutation was restored and the green run repeated.

## Tests

- `tricerules-core/tests/scenario/q102_batch_b.rs` — 6 actual-card scenarios.
- `tricerules-cards/tests/q102_batch_b.rs` — 2 registry tests.

Scenario coverage: the Rigging Runner canary (enters as a 2/2 after an attack), the War-Name Aspirant
canary (no counter without an attack; a power-2 block is legal and survives the blocker shrinking to
power 1), each member's printed counter and body with the attacker removed, the no-attack negative,
the two-attacker single-counter case, and the power-1 blocker rejection.

## Presentation

- Rigging Runner line 1 → `/faces/0/keywords`, line 2 → `/faces/0/static_abilities/0`;
- Storm Fleet Aerialist line 1 → `/faces/0/keywords`, line 2 → `/faces/0/static_abilities/0`;
- War-Name Aspirant line 1 → `/faces/0/static_abilities/0`, line 2 → `/faces/0/static_abilities/1`.

## Evidence and limitations

- Fingerprints: three rows added to `presentation/oracle_fingerprints.tsv`; the diff was reviewed and
  contains no unrelated drift.
- `scripts/check-card-evidence.ps1` PASS with the family's three maps executable.
- No engine file was touched, so no blocker applies.
- N/A: no token, no copy effect, no replacement choice, no mana provenance.
