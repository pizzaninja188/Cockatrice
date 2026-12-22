# q146-02-graveyard-spell-cda (blocked)

This family was selected and frozen for review, then ejected before admission.

## Cards

| Card | Oracle ID | Reason |
|---|---|---|
| Enigma Drake | `62007675-8a0d-4211-83b2-0daf3641dedc` | graveyard card-count CDA recursion |
| Haughty Djinn | `44036bb5-f300-40bd-9180-6b246315d886` | graveyard card-count CDA recursion |
| Spellheart Chimera | `9745fc92-4955-48e3-a6c8-1300891cf078` | graveyard card-count CDA recursion |

Exact source and rulings remain under `build/campaign/queue-v146/families/q146-02-graveyard-spell-cda/`.

## Blocker

The intended typed shape is `CharacteristicDefiningAbility::CountScaledPowerToughness` over
`Cohort::Graveyard { owners: Controller, filter: Some((card_type: Some(InstantOrSorcery))) }` with
`CohortAggregate::Count`. The engine's `graveyard_cohort_members` applies the card filter through
`zone_card_matches_filter`, which calls `zone_card_characteristics` for each graveyard card. For
the source itself, that re-enters the same CDA and recurses without bound.

Reproduction: `cargo test -p tricerules-core --lib
issue_546_derived_graveyard_characteristics_match_printed_data_for_every_card` aborts with a stack
overflow while any of the three definitions is registered; removing them makes the whole-corpus
test pass. The focused battlefield scenarios pass because the source is not in the graveyard there,
but the pinned rulings require the CDA to work in every zone.

Closest support: Carrion Grub's `CountScaledSelfPt` with `GraveyardCards(..., Maximum(Power))`
uses the layer-7c static consumer and a characteristic-reading aggregate (issue #546); Mirkwood
Pathmaker's battlefield count uses the pre-layer-6 view and the source does not match a land count.

Issue: [#555](https://github.com/pizzaninja188/Cockatrice/issues/555). Engine changes are out of
scope for this campaign. The three Oracle IDs are recorded in `build/campaign/blocked.tsv`; no card
was partially admitted and no family 02 RON, map, fingerprint row or test remains in the tree.
