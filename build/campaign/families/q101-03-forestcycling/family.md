# queue-v101 family 03 — forestcycling

Three green creatures whose shared typed entry is one hand-zone activated ability: mana `{2}` plus
discarding the card itself, searching the library for a Forest-subtype card and revealing it.

## Delivery summary

| Item | Value |
|---|---|
| Family | 03-forestcycling |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v101/` |
| Status | **verified and ready to push** |
| Batch gate | **`verify-7eb10110-31fe-4438-977a-aa648d6cbf27` PASS (exit 0)** on the r3 reviewed bytes |

## Cards

| Card | Oracle ID | Cost | Body | Rider |
|---|---|---|---|---|
| Elvish Aberration | `1d25b831-c1de-4f79-bbb3-1582eda96452` | `{5}{G}` | 4/5 Elf Mutant | `{T}: Add {G}{G}{G}` |
| Timberland Ancient | `e71eca6f-388c-4750-b70e-3ee1832931f0` | `{4}{G}{G}` | 6/5 Treefolk | Reach, trample |
| Wirewood Guardian | `61ade140-5b11-4882-82e5-a075fc80b260` | `{5}{G}{G}` | 6/6 Elf Mutant | none |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v101/families/03-forestcycling/source/`, joined
by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: 2 / 0 / 4.

The rulings are the semantic spine of the family and are all exercised:

1. **Wirewood Guardian 2009-02-01:** *"The card you find can be a basic Forest or any land card with
   the Forest land type."* — **EXERCISED** by
   `q101_forestcycling_finds_any_land_with_the_forest_subtype`, which seeds a basic Forest, a
   nonbasic Forest-subtype land and a Swamp, and requires the nonbasic to be a candidate and the
   Swamp not to be.
2. **Wirewood Guardian 2009-02-01:** *"You can also choose not to find a card, even if there is a
   Forest card in your library."* — **EXERCISED** by `q101_forestcycling_may_fail_to_find`, which
   submits an empty choice and then asserts the card stayed discarded, no library card moved and the
   Forest was not taken.
3. **Wirewood Guardian 2009-02-01:** *"Unlike the normal cycling ability, Forestcycling doesn't
   allow you to draw a card."* — **EXERCISED** by the canary and by every member's cycle scenario,
   which assert the hand shrinks by exactly the discarded card and grows by exactly the found card.
   The registry test `q101_batch_c_forestcycling_is_not_a_draw` also asserts that no printed ability
   on any member carries a `Draw` effect.
4. **Wirewood Guardian 2009-02-01:** *"Forestcycling is an activated ability. Effects that interact
   with activated abilities … will interact with it. Effects that interact with spells … will not."*
   — **EXERCISED** by `q101_forestcycling_is_an_activated_ability_not_a_spell`, which requires the
   stack item to be its own object carrying the source card's identity and an activated-ability text
   rather than a card spell.
5. **Elvish Aberration 2022-12-08:** *"Forestcycling is a variant of the cycling ability … The card
   you find can be a basic Forest or any land card with the Forest land type."* — same as item 1 for
   this member; covered by the same scenario family.
6. **Elvish Aberration 2022-12-08:** *"Any ability that triggers whenever a card is cycled will
   trigger if you activate a forestcycling ability."* — **N/A for this family:** no member prints or
   depends on a "whenever you cycle" trigger, and the engine change that would be needed to observe
   it is outside this batch.

## The stable typed shape

One `ActivatedAbility` with `source_zone: Hand`, `costs: [Mana("{2}"), DiscardSelf]` and
`effect: [SearchLibrary(filter: Some(required_subtypes: ["Forest"]), reveal: true)]`. Generous Ent
ships exactly that action.

## Why this is a composition and not a keyword list

The shared entry is the typed search action, not the word "Forestcycling". The riders are three
distinct shapes rather than three variations of one: a battlefield `{T}` mana ability, a pair of
printed keywords, and nothing. The registry test `q101_batch_c_maps_definitions` asserts that
distribution explicitly (one mana-ability member, one keyword member, one bare member), so a future
change that collapsed the family into "three cards that all print one keyword" would fail.

## Why the costs must not be normalised away

The scan tooling collapses a keyword's parameter to `_`, so a normalized grouping would treat
`Forestcycling {2}` as the same shape as any other typecycling cost. All three members happen to
print `{2}`, which makes the assertion cheap, but each member's scenario still asserts the printed
`{2}` debit individually, and the underfunded-cast test proves that supplying `{1}` is not enough.

## Canaries

- **Simplest: Wirewood Guardian.** The shared entry and nothing else.
- **Hardest: Elvish Aberration.** Two activated abilities on one face, with different source zones
  and different kinds of cost, so an implementation that merged them or lost the zone would fail.

## Intended red, then green

All ten family-03 scenarios were run with the three RON files removed and failed with `MissingCard`.
Green followed on restore. Five mutations were then applied, each observed failing for the intended
reason, then restored:

| Mutation | Observed red |
|---|---|
| Wirewood Guardian: the search becomes `Draw(1)` | `the private search is offered` / the Forest-filter assertions |
| Timberland Ancient: forestcycling cost `{2} → {1}` | `timberland_ancient: the printed {2} cost is spent` |
| Wirewood Guardian: delete `source_zone: Hand` | activation from hand rejected; the zone assertions fail |
| Wirewood Guardian: drop the Forest filter (`filter: None`) | `the search is restricted to cards with the Forest land type (CR 702.29)` |
| Elvish Aberration: `ProduceMana([(g: 3)]) → [(g: 1)]` | `the printed ability adds exactly {G}{G}{G} (CR 106.1a)` |

## Tests

- `tricerules-core/tests/scenario/q101_batch_c.rs` — 10 actual-card scenarios.
- `tricerules-cards/tests/q101_batch_c.rs` — 3 registry tests.

Scenario coverage: the Wirewood Guardian canary (Forest found, Island refused, no draw, opponent's
library untouched), the Elvish Aberration canary (both abilities present with the right source
zones, `{G}{G}{G}` produced and the creature tapped, forestcycling still hand-only), every member's
printed cast and body, every member's printed `{2}` forestcycle, decline-to-find, the
activated-ability identity on the stack, the nonbasic Forest-subtype case, the underfunded
activation that must not discard the card, the summoning-sick mana-ability rejection, and the
zone-crossing negatives (hand ability unavailable on the battlefield, battlefield ability unavailable
from hand).

## Presentation

Each card maps its printed lines in `authoring/review-maps/`:

- Elvish Aberration line 1 → `/faces/0/activated_abilities/0`, line 2 →
  `/faces/0/activated_abilities/1`;
- Timberland Ancient line 1 → `/faces/0/keywords`, line 2 → `/faces/0/activated_abilities/0`;
- Wirewood Guardian line 1 → `/faces/0/activated_abilities/0`.

## Evidence and limitations

- Fingerprints: three rows added to `presentation/oracle_fingerprints.tsv`.
- `scripts/check-card-evidence.ps1` PASS with the family's three maps executable.
- `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --all -- --check` clean.
- No engine file was touched, so no blocker applies.
- N/A: no token, no copy effect, no replacement effect, no face-down state, no mana provenance.
- **NOT EXERCISED:** the "whenever you cycle" trigger ruling (item 6 above). No member prints such a
  trigger, so there is nothing on these cards to observe; the ruling is recorded here rather than
  asserted.
