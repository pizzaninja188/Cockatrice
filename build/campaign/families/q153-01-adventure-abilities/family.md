# q153-01-adventure-abilities

Five Adventure cards whose shared typed shape is `Layout::Adventure`: a creature front with one
printed non-keyword ability and one simple Adventure instant/sorcery. Casting the Adventure half
exiles the card with a permission to cast the creature later; the shared lifecycle is already
exercised by queue-v152's `q152-03-adventure-halves` and Bonecrusher Giant // Stomp.

## Cards

| Card | Oracle ID | Front (cost / body) | Front ability | Adventure half (cost / effect) |
|---|---|---|---|---|
| Frolicking Familiar // Blow Off Steam | `bbb6867f-7186-41de-9828-21be469178c1` | `{2}{U}` 2/2 Otter Wizard, flying | whenever you cast an instant or sorcery spell, +1/+1 until end of turn | `{R}`: 1 damage to any target |
| Giant Killer // Chop Down | `91e71279-c9d2-4873-916a-59da03a65741` | `{W}` 1/2 Human Peasant | `{1}{W}, {T}`: tap target creature | `{2}{W}`: destroy target creature with power 4 or greater |
| Merchant of the Vale // Haggle | `f88a096e-7497-4297-ab65-f18769b1cc47` | `{2}{R}` 2/3 Human Peasant | `{2}{R}, Discard a card`: draw a card | `{R}`: you may discard a card; if you do, draw a card |
| Shrouded Shepherd // Cleave Shadows | `de52b262-418e-418c-b2aa-8d5a776e3a75` | `{1}{W}` 2/2 Spirit Warrior | when this creature enters, target creature you control gets +2/+2 until end of turn | `{1}{B}`: creatures your opponents control get -1/-1 until end of turn |
| Tempest Hart // Scan the Clouds | `5005df36-a100-492d-89b9-e221793cfb56` | `{3}{G}` 3/4 Elemental Elk, trample | whenever you cast a spell with mana value 5 or greater, put a +1/+1 counter on this creature | `{1}{U}`: draw two cards, then discard two cards |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v153/families/q153-01-adventure-abilities/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling count:
**12 / 10 / 11 / 12 / 13** (Tempest Hart carries the extra 2023-09-01 `{X}` mana-value ruling).

The cohort excludes Young Blue Dragon and Young Red Dragon. Their fronts are keyword-only, which is
a different stable shape, and they are a coherent two-card pair rather than a fragment of a larger
cycle; they remain in the ready pool.

## Rulings

The sharable 2023-09-01 rulings (Frolicking Familiar, Shrouded Shepherd, Tempest Hart) and the
2019-10-04 rulings (Giant Killer, Merchant of the Vale) are dispositioned once for the cohort:

- An adventurer card is a permanent card in every zone except the stack (or while on the stack as
  its Adventure); the alternative characteristics are ignored off the stack. **Exercised** by the
  card entering exile as the full Adventure card and later returning as the creature face.
- Casting as an Adventure uses only the alternative characteristics for cost, colour, mana value
  and legality. **Exercised** by each Adventure-half cast paying its printed cost.
- The Adventure spell is exiled instead of going to the graveyard as it resolves. **Exercised** by
  every canary and by `q153_adventure_cards_apply_their_printed_abilities_and_adventure_half`.
- If the Adventure spell leaves the stack otherwise (countered or all targets illegal), it is not
  exiled and no permission is created. **Partially exercised**: Giant Killer's Chop Down rejects a
  power-3 target at cast; the all-targets-illegal resolution path is the shared queue-v152
  `q152_adventure_dizzying_swoop_optional_and_stale_targets` engine evidence. Countering remains
  N/A for this cohort.
- You must still follow timing permissions for the creature cast from exile. **Exercised** by the
  creature casts from exile in the canaries.
- Casting as an Adventure is not an alternative cost. **N/A**: no selected card has another
  alternative-cost permission.
- If an object becomes a copy of an Adventure permanent, the copy has Adventure. **N/A**: no
  selected card copies an Adventure permanent.
- A copy of an Adventure spell is exiled as it resolves and cannot be cast as a permanent.
  **N/A**: no selected card copies an Adventure spell.
- A card-name choice may choose the Adventure name. **N/A**: no selected fixture names the card.
- If the card ends up in exile for any other reason, it does not gain the creature permission.
  **N/A**: no selected fixture exiles the card by another effect.
- An effect may refer to a card, spell or permanent that "has an Adventure" (2023-09-01 set).
  **N/A**: no selected fixture refers to the card that way.
- If a spell has `{X}` in its mana cost, use the chosen X for its mana value (Tempest Hart's extra
  ruling). **N/A**: neither selected face has `{X}`.
- Merchant of the Vale's 2019-10-04 discarding ruling: Haggle's discard is chosen while it
  resolves, unlike the activation cost, which requires the discard. **Exercised** by
  `q153_adventure_merchant_of_the_vale_haggle_discards_on_cost_and_on_resolution` (accept,
  decline, and the cost-paid activation discarding a noncreature card, which pins the unfiltered
  "discard a card" cost).
- Giant Killer's 2019-10-04 example rulings (Mystic Sanctuary, Vivien) are illustrations of the
  zone/alternative-characteristics rules above. **N/A** as separate mechanisms.

## The stable typed shape

1. `CardDefinition.layout == Layout::Adventure`, two faces, front creature and back
   `Instant|Sorcery` with the `Adventure` subtype.
2. Front face: printed P/T, its printed keyword (flying, trample) and exactly one non-keyword
   ability: a cast trigger, an activated ability, or an enters trigger.
3. Back face: one supported effect or one short authored program (`DamageTarget`, `Destroy` with a
   power filter, `Tap`, an optional discard with `IfResult`, `PumpAll`, or draw-then-discard).
4. No front ability targets more than one object and no back face has more than one target group.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Frolicking Familiar | Kiln Fiend's instant-or-sorcery cast trigger; Geistflame's one damage | +1/+1 instead of +3/+0; front is a flying 2/2 |
| Giant Killer | Master Decoy's tap activation; Reprisal's power-4 destruction | Chop Down has no regeneration rider |
| Merchant of the Vale | Lluwen's filtered discard cost (plain `Discard` here); Incinerating Blast's optional discard plus `IfResult` draw | the discard is an activation cost on the front and a resolution choice on Haggle |
| Shrouded Shepherd | Haazda Officer's entry pump; Hysterical Blindness's opponent-only shrink | pump is +2/+2; shrink is -1/-1 |
| Tempest Hart | Skybeast Tracker's mana-value-5 cast trigger; Faithless Looting's loot program | trample front; counter instead of a Food token |

## Canaries and tests

- Simplest canary: **Giant Killer // Chop Down** — Chop Down destroys only a power-4-or-greater
  creature, exiles the card, and the later creature cast is the printed 1/2 Giant Killer whose
  `{1}{W}, {T}` ability taps a creature (summoning sickness blocks the tap cost on the turn it
  enters).
- Hardest canary: **Tempest Hart // Scan the Clouds** — a mana-value-4 spell (Hoverguard Observer)
  does not trigger the counter, a mana-value-5 spell does, an opponent's mana-value-5 cast does not,
  Scan the Clouds draws two and discards two, and the later creature cast is a fresh 3/4 trample
  with no counter. Frolicking Familiar's control cases cast a creature spell and an opponent's
  instant to pin the "you cast an instant or sorcery" scope.
- Tests: `tricerules-core/tests/scenario/q153_batch_a.rs`:
  - `q153_adventure_canary_simplest_giant_killer_taps_then_chops_after_return`
  - `q153_adventure_canary_hardest_tempest_hart_counts_five_drops_and_loots`
  - `q153_adventure_cards_apply_their_printed_abilities_and_adventure_half`
  - `q153_adventure_merchant_of_the_vale_haggle_discards_on_cost_and_on_resolution`
- Registry: `tricerules-cards/tests/q153_batch_a.rs` identity, face/typed shape and fingerprints.
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`.

## Evidence

- Intended red with the card absent (`MissingCard`, exit 101):
  `evidence/q153-red-adventure-simplest.log`, `evidence/q153-red-adventure-hardest.log`.
- Focused green: `evidence/q153-green-adventure-simplest.log`,
  `evidence/q153-green-adventure-hardest.log`, `evidence/q153-adventure-family-green.log`,
  `evidence/q153-adventure-registry-green.log`.
- Post-ejection rebaseline (the prepare family was removed before the batch): 7 scenario tests and
  4 registry tests green in `evidence/q153-family-green-after-ejection.log` and
  `evidence/q153-registry-green-after-ejection.log`.
- Post-review-fix green: `evidence/q153-family-green-review-fixes.log` (7 scenario tests) and
  `evidence/q153-registry-green-review-fixes.log` (4 registry tests).
- Metadata Refresh `card-data-e038c423-df65-4a4f-9eac-79b61ac640c4` added two fingerprint rows per
  card and the checklist flips; a second Refresh after the prepare ejection removed only the
  ejected cards' rows. No unrelated drift.
- `git diff --check` is recorded in the batch evidence.

## Review

Round 1 (frozen bundle `c3a22401…`): **NOT APPROVED** for required-evidence gaps, no card-semantic
defect. The trigger filters/caster scope (Frolicking Familiar's instant-or-sorcery filter and
Tempest Hart's mana-value-5 boundary plus "you" scope), Merchant of the Vale's unfiltered discard
cost, and Shrouded Shepherd's "you control" target restriction were asserted only indirectly.
Fixes: registry tests now pin `caster: Controller`, `CardTypeFilter::InstantOrSorcery`,
`min_mana_value: 5`, `AbilityCost::Discard` and `TargetController::You`; scenario tests add a
creature-spell and an opponent-instant control for Frolicking Familiar, a mana-value-4 and an
opponent-cast control for Tempest Hart, a noncreature discard for Merchant of the Vale, and an
opponent-creature target rejection for Shrouded Shepherd. No card definition changed.

Round 2 (delta bundle `13849d26…`): **NOT APPROVED** only for evidence/manifest problems, no
semantic mismatch. The final scenario edit (the rejected Chop Down card's hand-zone assertion) was
made after the cited green run, and the delta bundle's manifest omitted the two post-fix green logs.
Per the campaign's evidence-only rule these findings were accepted as delta corrections, not taken
to a third review round: the focused scenario and registry suites were rerun on the final bytes
(`evidence/q153-family-green-review-fixes.log` 7/7 and
`evidence/q153-registry-green-review-fixes.log` 4/4), both post-fix logs are included in the final
bundle, and no card definition or expected outcome changed.

Accepted non-blocking nits: the Frolicking Familiar analogue is Geistflame rather than Shock; the
Giant Killer map wording now distinguishes the ready-permanent activation from the returned
(summoning-sick, not "copy") creature; the review's claimed CR correction (Adventure = 715) is
rejected against the current rules text effective November 6, 2026 (716.1-716.3; 715 is Saga
Cards, 717 is Class Cards).

## Batch gate

`verify-2b9b3705-34cf-4e75-8c0a-df9c0530c672` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the product tree (`-Side Rust -CardData
-OracleBulk oracle-cards.jsonl.gz -CardsXml build/campaign/source/cards-validation.xml`).
Batch queue-v153 consolidated gate covering `q153-01-adventure-abilities` and
`q153-02-split-remainder` (8 cards): CardData, the dependency boundary, every package format check,
all-target Clippy and the full Rust suite. **13,652 passed / 0 failed / 1 ignored across 21
suites.** No proto, relay or client change; manual/GUI acceptance is **N/A**.

Final post-record bundle: `review-bundle-q153-01-adventure-abilities-final`, bundle
`2975da385c439b9aa5d63c21232ec07119adfa806973d9838d80803ff65570b3` (frozen before the
delivery-record text was added to this working copy).
