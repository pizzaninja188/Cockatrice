# queue-v103 family 02 — any-color rocks

Three mana rocks whose shared typed entry is the untapped `{2}: Add one mana of any color` ability,
each with one shipped rider.

## Delivery summary

| Item | Value |
|---|---|
| Family | 02-any-color-rocks |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v103/` |
| Batch gate | **`verify-ba62bee3-2ada-4b4f-a250-dfcca5323fd9` PASS (exit 0)** on the frozen r3 tree, covering 01-modal-one-or-both, 02-any-color-rocks and 03-end-step-elementals (one consolidated gate for the batch, 10 cards) |
| Status | **verified: round-1 fixes applied, round-2 delta review approved (family 01: two accepted evidence-only nits applied after the delta freeze), batch gate exit 0** |

## Cards

| Card | Oracle ID | Cost | Type | Body | Rider |
|---|---|---|---|---|---|
| Signpost Scarecrow | `5b6c6dab-0687-4297-b215-89e699d65681` | `{4}` | Artifact Creature — Scarecrow | 2/4 | Vigilance |
| Energy Refractor | `fd9dde4c-bacd-48d8-b4c9-a6a04f0b3338` | `{2}` | Artifact | — | When this artifact enters, draw a card |
| Crossroads Candleguide | `1b817184-4965-4186-bfa9-6d9cf198050e` | `{4}` | Artifact Creature — Scarecrow | 3/4 | When this creature enters, exile up to one target card from a graveyard |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v103/families/02-any-color-rocks/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. All three cards have **no pinned
ruling**; the absence was read from the pinned rulings file rather than assumed (each ruling file
exists and is empty).

The only official text that governs the shared ability is the CR itself:

1. **CR 605.1a / 605.3b:** a targetless mana ability resolves immediately and does not use the stack.
   — **EXERCISED:** every scenario activates it without a pass cycle and reads the pool in the same
   command sequence.
2. **CR 106.1a:** the choice is one of the five colors. — **EXERCISED** by
   `q103_any_color_rocks_canary_energy_refractor_offers_all_five_colors`, which offers each option in
   turn and requires exactly one mana of that color.
3. **CR 118.3:** the printed `{2}` is the whole cost, so the source is not tapped; a cost that cannot
   be paid prevents activation. — **EXERCISED** by every activation assertion (`!tapped`), by
   `q103_any_color_rocks_the_ability_is_repeatable_within_one_turn`, and by
   `q103_any_color_rocks_reject_activation_without_the_printed_cost` (funded with exactly `{1}`).
4. **CR 115.1:** "up to one target card" is optional. — **EXERCISED** by
   `q103_any_color_rocks_crossroads_candleguide_may_decline_the_graveyard_target`, which seeds a
   legal card in the opponent's graveyard, submits a zero-target answer for the up-to-one group, and
   requires the card to stay in the graveyard.
5. **CR 603.6a:** a targeted enters trigger picks its target as it goes on the stack. —
   **EXERCISED** by the canary, which resolves the spell first and then answers the trigger.

Note on the optional-target wording: the engine models "up to one target" as a target group with
`min: 0`, not as a declinable trigger. The `ChooseTriggerTarget { decline: true }` form is rejected
for these printed triggers ("trigger is not optional"), so the scenario answers with an empty target
list instead. That is the correct wire form for this card and is asserted by the test.

## The stable typed shape

One `costs: [Mana("{2}")]` + `ProduceMana(options: [(w: 1), (u: 1), (b: 1), (r: 1), (g: 1)])`
activated ability with `presentation: OracleLines([2])`, the reviewed Prismite / Letter of Acceptance
shape. It has no tap symbol, which is the distinguishing contract from the queue-v21
`{T}: Add one mana of any color` cycle.

## Why this is a composition and not a keyword list

The shared entry is an activated mana ability, not a keyword, and exactly one member prints a keyword
(Vigilance) as its rider. The other two riders are a draw trigger and an optional targeted graveyard
exile, which are unrelated shipped typed entries. The registry test asserts the rider distribution
and the five-color option set, so collapsing the family or dropping the rider would fail.

## Canaries

- **Simplest: Energy Refractor.** No body, one enters-draw rider; the only mechanics are the shared
  ability and the draw.
- **Hardest: Crossroads Candleguide.** A body, an optional targeted graveyard exile on entry, and the
  shared mana ability on the same permanent.

## Intended red, then green

All seven family-02 scenarios were red first (`MissingCard` for each of the three cards on the
unimplemented tree), then green after the three RON files landed. After green, these mutations were
applied one at a time, observed failing for the intended reason, and restored:

| Mutation | Observed red |
|---|---|
| Crossroads Candleguide: graveyard `owner: AnyPlayer → Controller` | `choose the graveyard card for the enters trigger: Illegal("target must be a matching card in the correct graveyard")` |
| Crossroads Candleguide: target group `min: 0 → min: 1` | `choosing zero targets for an up-to-one group is allowed: Illegal("target group cardinality is invalid")` |

The engine probe was reverted; `git diff` on the card RON is empty after restore.

## Tests

- `tricerules-core/tests/scenario/q103_batch_b.rs` — **7 actual-card scenarios**.
- `tricerules-cards/tests/q103_batch_b.rs` — **3 registry tests**.
- Focused run: `cargo test -p tricerules-core --test scenario q103_any_color_rocks` (7 tests) and
  `cargo test -p tricerules-cards --test mechanic_registry q103_any_color_rocks` (3 tests), both
  green.
- Family tests: **7 scenario + 3 registry**.

Scenario coverage: the Energy Refractor all-five-colors canary, the shared cost and untapped-source
contract on all three, the printed body and mana value on all three, one green activation per member
with the activator-only credit, the repeat-within-a-turn path, the unpayable-cost rejection, the
hardest Crossroads Candleguide graveyard exile then mana activation, and the zero-target optional
group.

## Presentation

Each card maps its two printed lines in `authoring/review-maps/`:

- Signpost Scarecrow line 1 → `/faces/0/keywords`, line 2 → `/faces/0/activated_abilities/0`;
- Energy Refractor line 1 → `/faces/0/triggered_abilities/0`, line 2 → the mana ability;
- Crossroads Candleguide the same triggered-then-activated shape.

All three maps resolve every `typed_paths` entry; `check-card-evidence.ps1` reports the full-corpus
PASS.

## Evidence and limitations

- Fingerprints: three family rows added to `presentation/oracle_fingerprints.tsv`; the reviewed diff
  contains only the ten batch rows and the checklist flips.
- No engine file was touched, so no blocker applies. The delivered RON bytes are untracked, so
  restoration was verified with `diff` against the archived pre-mutation copies, not `git diff`.
- N/A: no token, no copy effect, no face-down state, no mana provenance, no cost choice.
- **NOT EXERCISED:** no scenario applies a mana-spending restriction or a color-identity check to the
  produced mana; both are the engine's shared mana-pool contracts, not members of this family.
