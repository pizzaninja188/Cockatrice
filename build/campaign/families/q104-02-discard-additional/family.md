# queue-v104 family 02 — discard additional cost

Three spells whose shared typed entry is the reviewed Thrill of Possibility mandatory discard cost,
each with one shipped payload.

## Delivery summary

| Item | Value |
|---|---|
| Family | 02-discard-additional |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v104/` |
| Batch gate | **`verify-ce28bfcd-6acb-48f4-a482-e7e91186a436` PASS (exit 0)** on the frozen r3 tree, covering 01-pump-riders, 02-discard-additional and 03-etb-modal-choose-one (one consolidated gate for the batch, 11 cards); commit `a6f19d7e9`; remote `a6f19d7e99dbcf9c82841b50ff58f4edefaf75d0` |
| Status | **verified** — round-1 review fixes applied, round-2 delta review, batch gate exit 0, pushed |

## Cards

| Card | Oracle ID | Cost | Type | Printed extra cost | Payload |
|---|---|---|---|---|---|
| Wild Guess | `a05ab59e-680a-4050-aecb-56ee69dcd13f` | `{R}{R}` | Sorcery | discard a card | Draw two cards |
| Waste Away | `d7f25f7f-3fa2-47ba-be33-ba0b08f26c94` | `{4}{B}` | Instant | discard a card | Target creature gets -5/-5 |
| Electric Revelation | `c92af0f4-e5f1-4731-a781-b2ca360867a7` | `{2}{R}` | Instant | discard a card | Draw two cards, Flashback `{3}{R}` |

## Exact Oracle text (pinned bulk)

- Wild Guess — `As an additional cost to cast this spell, discard a card.` / `Draw two cards.`
- Waste Away — `As an additional cost to cast this spell, discard a card.` / `Target creature gets -5/-5 until end of turn.`
- Electric Revelation — `As an additional cost to cast this spell, discard a card.` / `Draw two cards.` / `Flashback {3}{R}` (reminder text dropped for this table; the definition does not copy it)

All three are Commander-legal, normal-layout, single-face, uniquely named in both pins, identical on
the `prepare.py` identity tuple in both pins, present in
`build/campaign/source/cards-validation.xml`, absent from the live registry, review maps and
`partial-cards.tsv`, unchecked in `CARDS.md` at admission (the refresh flips all three to `[x]`), and
absent from `blocked.tsv` and `queue-exclusions.txt`. See `revalidation.tsv`.

## The stable typed shape

`additional_costs: [DiscardCard]` — the flat mandatory cost that needs no announced receipt, which is
exactly the reviewed Thrill of Possibility shape. (Laughing Mad prints the same text but is authored
through a mandatory single-option `cast_cost_groups` entry; this family uses the flat form.) The
payload is one shipped entry per card.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Wild Guess | Thrill of Possibility cost; Divination draw | Printed cost `{R}{R}` and sorcery speed | `q104_discard_additional_canary_wild_guess_discards_then_draws_two` |
| Waste Away | Thrill of Possibility cost; Demon's Grasp shrink | Instant, one mandatory creature target | `q104_discard_additional_canary_waste_away_shrinks_one_creature_by_the_printed_amount` |
| Electric Revelation | Thrill of Possibility cost; Divination draw; Earth Rift flashback | The alternative cost still pays the discard | `q104_discard_additional_canary_electric_revelation_flashback_pays_the_discard_again` |

Reused evidence: the Issue #338 additional-cost review (`laughing_mad_discards_a_card_and_draws_two`),
the Divination draw payload, the Demon's Grasp -5/-5 review, and the Earth Rift flashback review.
Each new card still executes its own actual-card scenario.

Gaps: none. No new typed contract; no engine, protobuf, relay or client file changed.

## Rulings

Two pinned rulings, both exercised:

1. **Wild Guess 2012-07-01:** *"Because discarding a card is an additional cost, you can't cast Wild
   Guess if you have no other cards in hand."* — `q104_discard_additional_each_card_requires_the_printed_discard`
   rejects the cast with no selection, and `q104_discard_additional_the_spell_itself_cannot_pay_the_discard`
   rejects discarding the spell's own card.
2. **Electric Revelation 2021-09-24:** *"If you cast Electric Revelation using flashback, you must
   still pay its additional cost of discarding a card."* —
   `q104_discard_additional_canary_electric_revelation_flashback_pays_the_discard_again` requires the
   discard on the flashback cast, asserts the card exiles itself (CR 702.34a), and rejects a second
   flashback.

Waste Away has no pinned ruling; its printed text is the governing source.

## Canaries and ordering

- Simplest: **Wild Guess** (one cost, one symmetric draw, exact cards observable).
- Hardest: **Electric Revelation** (a second cast method whose additional cost and zone change differ
  from the first).

## Intended red, then green

The family-02 scenarios were red first (`MissingCard` for the three cards), then green after the three
RON files landed. After green, these mutations were applied one at a time, observed failing for the
intended reason, and restored byte-identically (md5 compared):

| Mutation | Observed red |
|---|---|
| Wild Guess: remove `additional_costs: [DiscardCard]` | `q104_discard_additional_each_card_requires_the_printed_discard` fails at the mandatory-cost assertion |
| Electric Revelation: remove `flashback_cost` | `q104_discard_additional_canary_electric_revelation_flashback_pays_the_discard_again` fails with `Illegal("card has no flashback cost")` |

## Tests

- `tricerules-core/tests/scenario/q104_batch_b.rs` — **10 actual-card scenarios**.
- `tricerules-cards/tests/q104_batch_bc.rs` — the shared discard-cohort registry tests (five of the
  file's ten), run in `mechanic_registry`.
- Focused run: `cargo test -p tricerules-core --test scenario q104_discard_additional` (10 tests) and
  `cargo test -p tricerules-cards --test mechanic_registry q104` (18 tests), both green.

Scenario coverage: both canaries, the mandatory and exactly-one discard, the self-discard rejection
(for the two targetless members; Waste Away's required target means the self-discard rule cannot be
isolated there, so its mandatory-discard path is covered by the cohort test), the payload of each
card, flashback paying the cost, the exile-on-leave behaviour, the rejected second flashback, and the
assertion that the two draw-two members differ only by flashback.

## Presentation

- Wild Guess line 1 → `additional_costs`, line 2 → `spell_effect/0`;
- Waste Away line 1 → `additional_costs`, line 2 → `spell_effect/0` plus `targeting/groups/0`;
- Electric Revelation line 1 → `additional_costs`, line 2 → `spell_effect/0`, line 3 → `flashback_cost`.

All three maps resolve every `typed_paths` entry; the batch re-runs `check-card-evidence.ps1` on the
final frozen bytes before the gate.

## Review rounds and accepted nits

- **Round 1** (frozen `manifest-r1.json`, product digest `57fa9768…`): family 03 returned
  `changes required` with three blocking findings — the freeze manifest pinned q103 records instead
  of the q104 ones, both family-03 RONs undercounted and omitted the pinned 2014-11-24 mode-choice
  ruling with wrong CR subrules, and the Hooded Assassin canary could not distinguish turn history
  from a live damage tally. Family 01 and 02 reviewers failed on a transport-level context error and
  were re-dispatched for the delta round.
- **Round 2** (frozen `manifest-r3.json`, product digest `8d5ec99d…`): all fixes verified. Remaining
  findings were evidence-only — CR subrule citations in test comments and records
  (`702.34d → 702.34a`, `115.1a → 115.1d`, `702.29a-d → 702.29a-c/702.29e-f`, `118.3 → 118.3a`,
  `700.2 → 700.2b`, `608.2 → 608.2c`), a tautological hand assertion, and canary wording. All were
  fixed and recorded as **accepted evidence-only nits** per campaign policy; no third review round
  was opened.
- Non-blocking nits also accepted: the Waste Away canary originally could not separate -5/-5 from
  -4/-4 (fixed: it now asserts a 3/6 becomes exactly 0/1); the self-discard test skips Waste Away
  because its required creature target makes the self-discard rejection unobservable there; the
  family-01 Commander test originally claimed color identity from the mana cost only (replaced with
  the whole-card `color_identity()` assertion, which includes the printed `{R}`/`{W}`/`{G}` pump
  symbols).

## Intended red probes (final)

Each probe was applied, observed failing for the intended reason, and restored byte-identically
(md5 compared). Engine source was restored and `git diff` on `tricerules-core/src/` is empty.

| Probe | Observed red |
|---|---|
| Stone Kavu's second pump `{W}: +0/+1 → {R}: +1/+0` | `stone_kavu: pump 1 accumulates on the effective body` (5,3) vs (4,4) |
| Tyrant entry damage `4 → 3` | `exactly the printed 4 damage is marked` (3 vs 4) |
| Wild Guess loses `additional_costs: [DiscardCard]` | `the printed discard cost is mandatory` |
| Electric Revelation loses `flashback_cost` | `Illegal("card has no flashback cost")` |
| Waste Away `-5/-5 → -4/-4` | `exactly the printed -5/-5 applies: 3/6 becomes 0/1` (0,2 vs 0,1) |
| Hooded Assassin loses `was_dealt_damage_this_turn` | `an undamaged creature is not a legal target` |
| Engine predicate `turn_history` → live `damage > 0` | `q104_etb_modal_canary_hooded_assassin…` rejects the target: `target must be a creature on the battlefield` |
