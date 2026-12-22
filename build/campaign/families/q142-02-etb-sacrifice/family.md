# q142-02-etb-sacrifice

Three black creatures whose shared typed shape is one entry trigger with
`ChooseAndSacrifice(players: Controller, count: 1, filter: (kind: Creature))`. Fleshbag Marauder
ships the same effect with `players: EachPlayer`; these cards narrow it to the entering creature's
controller. Kjeldoran Dead and Spined Fluke add the shipped `{B}: Regenerate this creature.`
activated ability.

## Cards

| Card | Oracle ID | Cost | Type line | P/T | Oracle text |
|---|---|---|---|---|---|
| Accursed Centaur | `b1e6921e-e460-4e58-82b0-d98ee31c279d` | `{B}` | Creature — Zombie Centaur | 2/2 | When this creature enters, sacrifice a creature. |
| Kjeldoran Dead | `61e00946-7df7-4298-91b2-c656169e6601` | `{B}` | Creature — Skeleton | 3/1 | When this creature enters, sacrifice a creature. / `{B}`: Regenerate this creature. |
| Spined Fluke | `3c880ac2-0b22-4f7e-a55a-381de235e971` | `{2}{B}` | Creature — Worm Horror | 5/1 | When this creature enters, sacrifice a creature. / `{B}`: Regenerate this creature. |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v142/families/q142-02-etb-sacrifice/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts: **1 / 2 / 0**.

## Rulings

- **Accursed Centaur** (2004-10-04): if it is the only creature on the battlefield, its controller
  must sacrifice it.
- **Kjeldoran Dead** (2004-10-04): the sacrifice is a triggered ability and not a cost. (2008-10-01):
  when the entry ability resolves with no other creatures, the controller must sacrifice Kjeldoran
  Dead itself.

## The stable typed shape

1. `triggered_abilities[0].trigger == WhenSelfEntersBattlefield` and the effect is one
   `ChooseAndSacrifice` with `players: Controller`, `count: 1` and a `Creature` filter
   (CR 603.6a, 101.4/101.4b, 701.21a). The source is a legal choice while it is on the battlefield.
2. Kjeldoran Dead and Spined Fluke add `activated_abilities[0]` with `costs: [Mana("{B}")]` and
   `effect: [Regenerate(subject: Source)]` (CR 602.2, 701.19a-b).
3. Presentation: line 1 is the entry trigger; line 2, where present, is the regeneration ability.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Accursed Centaur | Fleshbag Marauder's `ChooseAndSacrifice` | `{B}` 2/2; only the controller chooses, not every player |
| Kjeldoran Dead | Accursed Centaur + Cudgel Troll's activated regeneration | `{B}` 3/1; adds the printed `{B}` regeneration |
| Spined Fluke | Kjeldoran Dead | `{2}{B}` 5/1; identical text and ability shape |

## Canaries and tests

- Simplest canary: **Accursed Centaur** — enters with another creature, sacrifices the chosen other
  creature, and survives.
- Hardest canary: **Kjeldoran Dead** — entry sacrifice followed by the printed `{B}` regeneration
  and lethal-damage replacement.
- Tests: `tricerules-core/tests/scenario/q142_batch_a.rs`:
  - `q142_etb_sacrifice_canary_accursed_centaur_sacrifices_a_chosen_creature`
  - `q142_etb_sacrifice_canary_hardest_kjeldoran_dead_sacrifices_then_regenerates`
  - `q142_etb_sacrifice_cards_force_the_source_when_it_is_the_only_creature`
  - `q142_etb_sacrifice_cards_keep_the_printed_regeneration_activation`
- Registry: `tricerules-cards/tests/q142_batch_a.rs` identity, fingerprint and
  `q142_entry_sacrifice_cards_match_the_printed_trigger_and_regeneration`.
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`.

## Evidence

- Intended canary red with `accursed_centaur.ron` absent:
  `MissingCard("accursed_centaur")`, exit 101 —
  `build/campaign/queue-v142/evidence/q142-02-red.log`.
- Focused green: **14/14** batch scenarios and **5/5** registry tests
  (`q142-scenario-green.log`, `q142-registry-green.log`).
- Preflight: formatting, focused Clippy on both test packages, full direct-RON evidence check
  (4,200 maps), metadata Check, and `git diff --check` all exit 0.
- Metadata Refresh added exactly nine fingerprint rows and nine checklist flips for the batch;
  no unrelated drift (`card-data-59ad09fe-0f0d-448f-a727-78fd4f467c8b`).

## Review

Independent read-only review of frozen bundle `review-bundle-q142-02-etb-sacrifice`
(SHA-256 `d8aea3748d9a0f2e81a077eabc4e88c12c350efa5197938ee5127509b567ab91`): **APPROVED**, no
blocking correctness defects. Accepted evidence nits fixed without a delta review:
- the registry test now asserts the trigger presentation line 1, the exact
  `ObjectFilter::default_creature()` filter and `SacrificeRestriction::None`;
- the two-card regeneration loop now asserts the chosen other creature reaches the graveyard as
  well as the source surviving;
- the red-log note quotes `MissingCard("accursed_centaur")` and no longer implies the frozen test
  line numbers.

Deferred optional coverage recorded as accepted nits: a stricter no-prompt assertion for the
sole-candidate sacrifice (the engine auto-selects today, but prompting would also be legal), a
direct `card.targeting.is_none()` assertion, and reproducing the empty preflight logs (the final
gate is the delivery evidence). The unasserted empty-candidate path remains documented **N/A**:
`ChooseAndSacrifice` is not a target, and reaching zero candidates requires removing the source
before resolution; the shared primitive handles it without a new card contract.

## Batch

Queue-v142 consolidated full gate `verify-87afd9fa-e6c4-4ce7-aec8-e90336fa7578`, exit 0:
**13,427 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v142 families
(9 cards; `q142-01-pay-life-regenerate`..`q142-03-damage-self`). Product commit `12fce0f76`;
remote `12fce0f766064bd96d54b464f801f4c5249b5682`. The gate ran on the frozen reviewed tree and
the product commit captures those exact bytes.

## Blockers and gaps

No blocked card and no partial admission.

## MTG applicability

All three cards are Commander-legal, normal-layout and single-face. CR 603.6a (entry trigger),
101.4/101.4b (the affected player chooses), 701.21a (sacrifice), 602.2 (activation) and
701.19a-b (regeneration). Manual/GUI acceptance is **N/A**; the cards reuse the shipped
controller-sacrifice and activated-regeneration prompts.
