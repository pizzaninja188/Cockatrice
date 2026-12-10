# queue-v118 family 03 — flying entry riders

Eight creatures whose shared typed entry is the printed `Flying` keyword plus exactly one shipped
enters-the-battlefield effect. This continues the campaign's rider-family shape (q115 landfall, q116
dies, q117 entry lifegain) at the flier entry point.

## Delivery summary

| Item | Value |
|---|---|
| Family | q118-03-flying-etb-riders |
| Cards | 8 |
| Band | simple single-primitive cohort (3–10): one keyword plus one shipped entry rider |
| Queue | `build/campaign/queue-v118/` |
| Batch | queue-v118, one consolidated gate covering families 01–03 (18 cards) |
| Status | **verified** — review approved; batch gate `verify-3ea1d11a-8845-44e0-85da-7bfb0fb6b3d7` exit 0 |

## Cards

| Card | Oracle ID | Cost | Type | Body | Printed entry rider |
|---|---|---|---|---|---|
| Angel of Renewal | `c604fda4-164c-4966-94f8-1e3a96d5ef9d` | `{5}{W}` | Creature — Angel Ally | 4/4 | gain 1 life for each creature you control |
| Cadaver Imp | `7265d768-b79f-44eb-9873-d834e55f6463` | `{1}{B}{B}` | Creature — Imp | 1/1 | you may return target creature card from your graveyard to your hand |
| Griffin Dreamfinder | `ca5d5cbf-fc4f-43dd-a2af-767f277dfef9` | `{3}{W}{W}` | Creature — Griffin | 1/4 | return target enchantment card from your graveyard to your hand |
| Plundering Predator | `dfd260f2-90e6-464b-91e2-a66bb3877918` | `{4}{R}` | Creature — Dragon | 3/3 | you may discard a card. If you do, draw a card |
| Soul-Guide Gryff | `e26a08de-6108-4051-9c42-b5ce9dd8b533` | `{4}{W}` | Creature — Hippogriff Spirit | 3/4 | exile up to one target card from a graveyard |
| Toucan-Puffin | `39d283e0-9d9b-4c04-aa6a-66a9883af9a2` | `{2}{W}` | Creature — Bird | 2/2 | target creature you control gets +2/+0 until end of turn |
| Virtuous Variant | `fa4ed027-6e18-4a87-9845-e13f274d9994` | `{2}{W}` | Creature — Spider Human Hero | 1/2 | put a +1/+1 counter on target creature you control |
| Windgrace Acolyte | `334a98c0-9a16-4145-8f5b-bdf017afe73f` | `{4}{B}` | Creature — Cat Warrior | 3/2 | mill three cards and you gain 3 life |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v118/families/03-flying-etb-riders/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **1 / 0 / 0 / 0 /
0 / 0 / 0 / 0**.

Angel of Renewal's pinned 2015-08-25 ruling — *"Count the number of creatures you control as the
ability resolves to determine how much life you gain. Angel of Renewal will count toward this
number if it's still on the battlefield."* — is **EXERCISED** by
`q118_flying_angel_of_renewal_counts_each_controlled_creature`: a response removal leaves one
other controlled creature, so the resolving count gains exactly 2 for that creature plus the
entering Angel, while an opponent's creature is not counted.

Every other member has no card-specific ruling. The shared mechanics are CR 702.9a-b (flying),
603.6a (entry trigger), 603.5 (optional triggers), 118.12 ("if you do"), 115.1/115.1d (targets), 400.7 and 608.2b
(zone changes and stale targets), 701.9a (discard), 701.13/406.1 (exile), 701.17 (mill), 119.3
(life gain), 122.1 (counters) and 611.2c/613.4c (until-end-of-turn pump).

## The stable typed shape

`CardFace::keywords: [Flying]` plus one `WhenSelfEntersBattlefield` triggered ability whose effect
is exactly one shipped typed entry. The riders are independent shipped shapes:

| Rider | Typed destination | Shipped analogue |
|---|---|---|
| life per controlled creature | `GainLife(Count(BattlefieldCreatures(controllers: Controller)))` | Dwarven Priest |
| optional creature-card return | `MoveGraveyardCards(creature, Hand)` with `may: true` | Gravedigger |
| enchantment-card return | `MoveGraveyardCards(enchantment, Hand)` | Monk Idealist |
| optional discard then draw | `Discard(OptionalExact(1))` + `IfResult(DiscardOutcome)` program | Viashino Racketeer |
| up-to-one graveyard exile | `MoveGraveyardCards(owner: AnyPlayer, Exile)`, `min: 0, max: 1` | Crossroads Candleguide |
| +2/+0 pump | `PumpTarget(2, 0, Chosen(creature you control))` | Haazda Officer (values changed) |
| +1/+1 counter | `PutCounters(PlusOnePlusOne, 1, Chosen(creature you control))` | Kujar Seedsculptor |
| mill three then gain three | `Mill(3)` + `GainLife(3)` | Shinra Reinforcements |

## Copy from / differences / distinguishing tests

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Angel of Renewal | Dwarven Priest | flying 4/4 body | `q118_flying_angel_of_renewal_counts_each_controlled_creature` |
| Cadaver Imp | Gravedigger | flying 1/1 body | `q118_flying_cadaver_imp_may_return_a_creature_card`, `..._may_decline` |
| Griffin Dreamfinder | Monk Idealist | flying 1/4 body | `q118_flying_griffin_dreamfinder_returns_an_enchantment_card` |
| Plundering Predator | Viashino Racketeer | flying 3/3 Dragon body | `q118_flying_canary_hardest_plundering_predator_optional_discard_then_draw` |
| Soul-Guide Gryff | Crossroads Candleguide's trigger | flying 3/4 body | `q118_flying_soul_guide_gryff_exiles_up_to_one_graveyard_card`, `..._may_decline_the_up_to_one_target` |
| Toucan-Puffin | Haazda Officer | flying 2/2 body; +2/+0 instead of +1/+1 | `q118_flying_canary_simplest_toucan_puffin_pumps_a_creature_you_control` |
| Virtuous Variant | Kujar Seedsculptor | flying 1/2 body | `q118_flying_virtuous_variant_places_one_counter_on_your_creature` |
| Windgrace Acolyte | Shinra Reinforcements | flying 3/2 body | `q118_flying_windgrace_acolyte_mills_three_and_gains_three` |

Reused evidence: every rider ships; the family adds the identities, costs, bodies, player scope and
line presentation. No primitive, composition, engine, protobuf, relay or client change.

## Canaries and ordering

- **Simplest: Toucan-Puffin.** One mandatory target, one pump, one printed flying keyword; the
  canary proves the controller scope and the rejection of an opponent's creature.
- **Hardest: Plundering Predator.** An ordered optional-discard program whose draw is conditional
  on the performed discard; the canary asserts both the decline and the discard-then-draw paths.

## Intended red, then green

- Toucan-Puffin: `red-toucan-puffin-canary.log` — the registry lookup helper panics on the absent
  card (`Option::unwrap`), confirming it is not registered; `green-flying-family.log` includes the
  10-test family green.
- Plundering Predator: `red-plundering-predator-canary.log` — the registry lookup helper panics on
  the absent card, confirming it is not registered.
- Family green: `green-flying-family.log` — 10 passed, 0 failed.

## Tests

`tricerules-core/tests/scenario/q118_batch_a.rs` — ten family-03 scenarios covering both canaries,
the resolution-time Angel count (a response removal reduces it), Cadaver accept/decline and its
owner/card-type boundaries, Griffin's enchantment filter and controller-graveyard scope,
Soul-Guide's any-graveyard exile and no-target decline, Virtuous Variant's counter and opponent
rejection, and Windgrace Acolyte's exact mill and life totals.

`tricerules-cards/tests/q118_batch_a.rs` — `q118_flying_cards_map_the_shared_entry_and_each_rider`,
the batch identity test and the fingerprint test.

## Presentation

Line 1 is `Flying`, mapped to `/faces/0/keywords`; line 2 is the entry rider, mapped to
`/faces/0/triggered_abilities/0` (plus the program steps for Plundering Predator). Full presentation
audit: `problems: 0` (`presentation-audit.log`).

## Fingerprints

The single queue-v118 refresh added the eight rows with no unrelated drift. The pre-gate CardData
check caught one identity convention difference: the card ids keep the printed hyphen
(`soul-guide_gryff`, `toucan-puffin`, matching the shipped `soul-guide_lantern`), while the face
ids use canonical snake_case (`soul_guide_gryff`, `toucan_puffin`). The correction changes no
mechanics or test expectations; the metadata was refreshed and `update-card-data.ps1 -Mode Check`
then passed.

## Review and gate

Round 1 on bundle `c30574f3bf69524a0152f818aa973f11c3e6b0ca4c009528c8d8d1073ee726c8` found one
gate-blocking evidence defect: all eight maps used `q118_batch_a::...` instead of the required
`scenario q118_batch_a::...` fixture namespace. It also required controller-vs-any-graveyard scope
evidence. Both were fixed: the namespace and the missing Cadaver Imp/Griffin Dreamfinder/Soul-Guide
Gryff boundary assertions, plus a response-removal Angel count. Round 2 on bundle
`b2473b97c40d020229c1b40d46a697b4597aaca8c53fad50ed845081c17e6bf6` **approved the delta** with no
blocking defects. Accepted nits: the Angel self-removal branch of its 2015-08-25 ruling is not
separately exercised (the response removal proves resolution-time counting); CR citations were
corrected to 608.2h, 603.5, 205.2a and layer 7c; the red narrative now says the registry-lookup
helper panics for the absent card. Focused logs were regenerated on the final test content. The
consolidated queue-v118 gate runs on the unchanged reviewed tree after the post-review map
confirmation.
