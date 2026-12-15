# q167-02-mass-damage-sweeps (4 cards)

## Selection

Queue-v167 family 2, four cards. The stable typed shape is a symmetric fixed-damage pair
`DamageAll(amount, kind: Creature)` plus `DamagePlayer(amount, who: EachPlayer)`, either as a
printed spell (Inferno at 6) or as a creature's activated ability: Bloodfire Colossus at 6 with
`{R}` + `SacrificeSelf`, Pestilence Demon at 1 with `{B}` and Flying, or Thrashing Wumpus at 1
with repeatable `{B}`. Shipped analogues: Fire Tempest / Dakmor Plague / Dry Spell / Famine's
`DamageAll` + `DamagePlayer(EachPlayer)` pair, Aeolipile's `SacrificeSelf` cost, and Nettletooth
Djinn / Talisman damage abilities. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v167/revalidation.tsv` (all `PASS`). Inferno was a strict-ready scan row; the three
creatures were near-miss rows whose sole unmatched printed line differs only by naming the
creature's activated ability.

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 69e2df4e-c7f3-4c3a-be5b-1c4afb29cead | Inferno | {5}{R}{R} | Instant | | Inferno deals 6 damage to each creature and each player. |
| cc59e28a-eda3-468c-a31b-73e4b615f953 | Bloodfire Colossus | {6}{R}{R} | Creature — Giant | 6/6 | {R}, Sacrifice this creature: It deals 6 damage to each creature and each player. |
| 2572add6-c0b1-44bd-8713-1e94e3fe69d6 | Pestilence Demon | {5}{B}{B}{B} | Creature — Demon | 7/6 | Flying / {B}: This creature deals 1 damage to each creature and each player. |
| ef220824-fab4-4d8e-9ba4-65ff5ba1db66 | Thrashing Wumpus | {3}{B}{B} | Creature — Beast | 3/3 | {B}: This creature deals 1 damage to each creature and each player. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v167/families/q167-02-mass-damage-sweeps/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Inferno 0, Bloodfire Colossus 0, Pestilence Demon 1, Thrashing Wumpus 0.

## Rulings and rules

Governing CR concepts: CR 120.2/120.3 (damage to creatures and players, simultaneous per-source
batch), CR 119.3 (damage causes life loss), CR 602.1/602.2 (activation), CR 118.3 (activation
costs), CR 701.21a (sacrifice as a cost), CR 608.2h (last known source information after a
sacrificed source leaves), CR 702.9a-b (Flying), CR 704.5g (lethal damage) and CR 514.2 (marked
damage clears at cleanup).

- **Pestilence Demon 2010-06-15**: "Pestilence Demon deals 1 damage to itself, as well as to
  each other creature and each player." **EXERCISED** by
  `q167_pestilence_demon_flies_and_damages_every_creature_and_player`: its own 7/6 takes 1 damage
  while both 1/1 creatures die and both players lose 1 life.
- **Inferno**: no pinned ruling. **EXERCISED** by
  `q167_canary_simplest_inferno_deals_six_to_each_creature_and_player` (exact 6 damage, 7/7
  survivors, 5/5 and 6/6 lethality, both players to 14, cleanup) and
  `q167_inferno_casts_at_instant_timing`.
- **Bloodfire Colossus**: no pinned ruling. **EXERCISED** by
  `q167_canary_hardest_bloodfire_colossus_sacrifices_and_deals_six_to_all` (exact costs, rejected
  unpaid activation, source sacrificed before resolution, 6 damage still dealt).
- **Thrashing Wumpus**: no pinned ruling. **EXERCISED** by
  `q167_thrashing_wumpus_activates_without_tap_and_damages_everything` (tap-free repeatable
  activation despite summoning sickness, three points killing the 3/3 itself, players to 17).

## The stable typed shape

1. **Inferno**: Instant with `spell_effect: [DamageAll(amount: 6, kind: Creature),
   DamagePlayer(amount: 6, who: EachPlayer)]`, no targeting.
2. **Bloodfire Colossus**: `{6}{R}{R}` 6/6 Giant; one activated ability costing
   `[Mana("{R}"), SacrificeSelf]` with the same pair at 6.
3. **Pestilence Demon**: `{5}{B}{B}{B}` 7/6 Demon with `keywords: [Flying]`; one activated ability
   costing `[Mana("{B}")]` with the same pair at 1.
4. **Thrashing Wumpus**: `{3}{B}{B}` 3/3 Beast; one activated ability costing `[Mana("{B}")]` with
   the same pair at 1.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Inferno | Fire Tempest / Dry Spell | Instant at `{5}{R}{R}` dealing fixed 6 damage to creatures and players |
| Bloodfire Colossus | Fire Tempest + Aeolipile `SacrificeSelf` | activated ability on a 6/6 Giant at `{6}{R}{R}`; source leaves before resolution |
| Pestilence Demon | Dry Spell + Fire Tempest ability costs | 7/6 flying Demon at `{5}{B}{B}{B}`; repeatable `{B}` ability |
| Thrashing Wumpus | Dry Spell + Fire Tempest ability costs | 3/3 Beast at `{3}{B}{B}`; repeatable `{B}` ability |

## Canaries and tests

- Simplest canary: **Inferno** — instant, exact `{5}{R}{R}`, 6 damage to each creature/player,
  cleanup.
- Hardest canary: **Bloodfire Colossus** — cast as a 6/6, reject unpaid activation, pay
  `{R}`+sacrifice as a cost, then deal 6 to each remaining creature/player.
- Remaining cards: **Pestilence Demon** (Flying, `{B}` self-inclusive 1 damage, 2010-06-15 ruling)
  and **Thrashing Wumpus** (tap-free repeatable `{B}` activations, self-lethal third activation).
- `scenario q167_batch_a::q167_canary_simplest_inferno_deals_six_to_each_creature_and_player`
- `scenario q167_batch_a::q167_canary_hardest_bloodfire_colossus_sacrifices_and_deals_six_to_all`
- `scenario q167_batch_a::q167_inferno_casts_at_instant_timing`
- `scenario q167_batch_a::q167_pestilence_demon_flies_and_damages_every_creature_and_player`
- `scenario q167_batch_a::q167_thrashing_wumpus_activates_without_tap_and_damages_everything`
- `mechanic_registry::q167_batch_a::q167_mass_damage_sweeps_match_printed_shape`
- `mechanic_registry::q167_batch_a::q167_batch_identities_match_the_pinned_bulk`
- `mechanic_registry::q167_batch_a::q167_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Simplest canaries red 0/3 (`q167-red-simplest-canaries.log`), green 3/3
  (`q167-green-simplest-canaries.log`).
- Hardest canaries red 0/3 (`q167-red-hardest-canaries.log`), green 3/3
  (`q167-green-hardest-canaries.log`).
- Remaining increment red (`q167-red-remaining.log`) then final dense scenario suite green
  **16/16** (`q167-green-scenario.log`); registry **5/5** (`q167-green-registry.log`).
- Metadata Refresh once (`metadata-refresh.log`): 11 fingerprint rows and 11 checklist flips
  (6,839 -> 6,850); no unrelated fingerprint, fragment or checklist drift.
- Preparation (`evidence-preparation.log`): PASS across all workspace formatting checks,
  canonical card IDs, card conformance baseline, all 21 exact focused tests, authoring lint with
  `-D warnings`, and 4,467 direct-RON review maps with executable test references; presentation
  audit PASS `problems: 0` (`presentation-audit.log`) and `git diff --check` PASS.

## Presentation, privacy, targets and choices

Inferno maps its one line to `DamageAll` + `DamagePlayer`. Bloodfire Colossus and Thrashing Wumpus
map line 1 to their activated abilities; Pestilence Demon maps line 1 to `Flying` and line 2 to
its activated ability. None takes a target or makes a hidden-information choice; each ability
resolves through the ordinary shared damage pipeline (marked damage public, cleanup clearing).
Manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 120.2, 120.3, 119.3, 602.1, 602.2, 118.3, 701.21a,
608.2h, 702.9a-b, 704.5g and 514.2. No production engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q167-02-mass-damage-sweeps`, SHA-256
`30c45013ff5df4556b31fa2c277fac324e5ab912411b0dd53f29d107afa013ce`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nit
(deferred): the registry cost assertion's first disjunct at
`tricerules/tricerules-cards/tests/q167_batch_a.rs:393-403` is not ID-guarded and would also
accept `Mana("{B}")` for bloodfire_colossus; scenario evidence still verifies exact `{R}` and
self-sacrifice. No required evidence changed after review.

Batch gate `verify-92106ef4-44b8-458a-a9d7-2ef3c22e7d90` PASS exit 0 via `build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering `q167-01-discard-cost-spells`..`q167-03-top-of-library-spells` (11 cards): CardData, the dependency boundary, every package format check, all-target Clippy and the full Rust suite. **13,938 passed / 0 failed / 1 ignored across 21 suites** (the 13,917 baseline plus 21 new q167 tests: 16 scenario, 5 registry). No production engine, protobuf, relay or client change. Product commit `654cec128`; remote `origin/card-campaign` matched `654cec12871a32dab7d73e32e1eee6b3b8f7de11` after the push (the delivery-record commit follows on the same branch). Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity surface changed.
