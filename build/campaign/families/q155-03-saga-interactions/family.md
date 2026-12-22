# q155-03-saga-interactions (3 cards)

## Selection

Queue-v155 batch 2, three-chapter interaction Sagas. The stable typed shape is a Saga whose three
chapters each resolve one existing targeted or mass interaction instruction. Revalidated by Oracle
ID and printed name against the pinned bulk, live registry, maps, `CARDS.md`,
`queue-exclusions.txt` and `blocked.tsv`; see `revalidation.tsv` under the queue packet.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 4050e5b3-07c2-461c-9852-a2c081c0198d | Binding the Old Gods | {2}{B}{G} | Enchantment — Saga | I — Destroy target nonland permanent an opponent controls. II — Search your library for a Forest card, put it onto the battlefield tapped, then shuffle. III — Creatures you control gain deathtouch until end of turn. |
| 44ed4c0c-a012-4895-a547-b04150553bba | The Eldest Reborn | {4}{B} | Enchantment — Saga | I — Each opponent sacrifices a creature or planeswalker of their choice. II — Each opponent discards a card. III — Put target creature or planeswalker card from a graveyard onto the battlefield under your control. |
| aaf9e711-94e1-4869-81b0-baa6380ee873 | Summon: Primal Garuda | {3}{W} | Enchantment Creature — Saga Harpy (3/3, flying) | I — Aerial Blast — This creature deals 4 damage to target tapped creature an opponent controls. II, III — Slipstream — Another target creature you control gets +1/+0 and gains flying until end of turn. |

Canonical IDs: `binding_the_old_gods`, `the_eldest_reborn`, `summon:_primal_garuda` (the Summon
name keeps its colon; the RON/map file uses `summon_primal_garuda`). All are Commander-legal normal
single-face Sagas; Primal Garuda is a Saga creature with the printed Flying keyword in the lower
text box (CR 715.1a).

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v155/families/q155-03-saga-interactions/`, from the pinned bulk and rulings.
The Eldest Reborn's 2018-04-27 rulings fix the opponents' turn-order choices and simultaneous
sacrifice/discard, and the controller-leaves-game exile; the other cards have only generic Saga
rulings.

## The stable typed shape

1. Binding: `Destroy` with `kind: AnyPermanent`, `controller: Opponent`,
   `permanent_types: [Artifact, Creature, Enchantment, Planeswalker, Battle]` and
   `excluded_permanent_types: [Land]` (an artifact land is not a nonland permanent);
   `SearchLibrary(required_subtypes: [Forest], destination: Battlefield(tapped: true))`;
   `GrantKeywordsAll(controller: YouControl, [Deathtouch])`.
2. Eldest: `ChooseAndSacrifice(players: EachOpponent, count: 1, any_of Creature/Planeswalker)`;
   `Discard(EachOpponent, Exact(1))`; `MoveGraveyardCards(owner: AnyPlayer, any_of
   Creature/Planeswalker, destination: Battlefield)` returning under the controller.
3. Primal: `DamageTarget(amount: 4, target: (Creature, Opponent, tapped: true))`; two chapters of
   `PumpTarget(+1/+0)` plus `GrantKeywords([Flying])` on a Chosen creature you control with
   `excluded_objects: [Source]` ("another"). The lower-box Flying keyword is independent of lore.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Binding the Old Gods | Feed the Swarm / Ancient Grudge typed destroy; Rampant Growth search; Crash Through keyword grant | nonland filter with Land excluded; Forest only; deathtouch |
| The Eldest Reborn | Demon's Disciple `ChooseAndSacrifice`; shipped each-opponent discard; Reanimate `MoveGraveyardCards` | opponents only; creature or planeswalker; any graveyard |
| Summon: Primal Garuda | Aerial Assault/Aerial Predation tapped/flying-damage filters; Aerial Boost pump-plus-flying | Saga creature 3/3 flying; tapped opponent creature; another creature you control |

## Canaries and tests

- Simplest canary: **Binding the Old Gods** — artifact land rejected as a nonland target; a
  nonland permanent destroyed; Forest enters tapped; only your creatures gain deathtouch.
- Hardest canary: **The Eldest Reborn** — three-player; each opponent chooses and sacrifices,
  each opponent discards, the chosen graveyard card returns under the controller; controller
  unaffected.
- `scenario q155_batch_c::q155_saga_interactions_binding_of_the_old_gods_excludes_lands_and_fetches_forest`
- `scenario q155_batch_c::q155_saga_interactions_the_eldest_reborn_scopes_each_opponent_and_reanimates`
- `scenario q155_batch_c::q155_saga_interactions_summon_primal_garuda_hits_only_a_tapped_opponent_and_pumps_another`
- `mechanic_registry::q155_batch_c::q155_interaction_saga_identity_matches_the_pinned_bulk`
- `mechanic_registry::q155_batch_c::q155_binding_the_old_gods_destroys_nonland_searches_forest_and_grants_deathtouch`
- `mechanic_registry::q155_batch_c::q155_the_eldest_reborn_sacrifices_discards_and_reanimates`
- `mechanic_registry::q155_batch_c::q155_summon_primal_garuda_damages_tapped_and_pumps_another`
- `mechanic_registry::q155_batch_c::q155_interaction_saga_fingerprints_match_the_pinned_oracle_text`

## Focused evidence

- Intentional red on the two simplest canaries with all six batch-2 definitions absent:
  `evidence/batch2/q155-b2-red-year-of-hell.log` and `q155-b2-red-binding.log` (missing card at
  `move_ready_to_battlefield`).
- Final-byte green: `evidence/batch2/q155-b2-scenario-interactions.log` (3/3), plus the registry
  exact tests in `evidence/batch2/prepare-batch/` (16/16 across both families).
- Preparation batch `prepare-card-batch-6e60af81-509d-41b8-b83a-eba9b177aa01` and metadata
  Refresh `card-data-3f40ff1c-821f-4cdf-8d68-5f45d90a73e3` (six fingerprint rows, six checklist
  flips, 6,708 → 6,714).
- `q155-b2-all-target-clippy.log`, `q155-b2-map-evidence.log`, `q155-b2-canonical-ids.log`,
  `q155-b2-card-conformance.log`, `q155-b2-authoring-lint.log`, `q155-b2-diff-check.log`.

## MTG applicability

Current Comprehensive Rules (November 6, 2026): CR 715.1a (Saga creatures), 715.2b/715.2c/715.3a/
715.3c/715.4 (Saga frame), 101.4/701.21a (each opponent chooses then all sacrifice), 701.7 (destroy),
701.8 (discard), 701.23 (search), 702.2 (deathtouch), 702.9 (flying), 120.3 (damage), 613.4c
(layer-7c pump), 110.2 (reanimation controller). All three are Commander-legal.

## Review and gate

Round 1 independent review of frozen bundle `review-bundle-q155-03-saga-interactions`
(SHA-256 `cb9c5829e1b64ebd65887e70633a1144e4cd39eb11a94ccb0b2ab128cac6ab03`): **approved for
reviewed semantics**, no blocking defect. Evidence nits accepted and fixed without changing any
card definition: removed the stale DRAFT header, corrected the Eldest Reborn ruling count from
eight to ten, and extended the three-player scenario to exercise both the planeswalker sacrifice
and planeswalker reanimation branches (a Jace Beleren enters with loyalty, is chosen by p1, and is
returned by chapter III). The optional Primal opponent-target negative is already covered by the
registry's exact controller assertions.

Final post-correction bundle: `review-bundle-q155-03-saga-interactions-final`, SHA-256
`f206500c3a68a6611f916f8e252a22975cea18df0724d46947023090aa37ff1a`.

Batch final gate `verify-89d17bae-5562-4269-979b-e7bdf8abb43a` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree: **13,681 passed / 0 failed / 1
ignored across 21 suites**. The gate included CardData, the dependency boundary, every package
format check, all-target Clippy and the full Rust suite. Product commit `14a2e3852`;
`origin/card-campaign` matched `14a2e38522361563593d573c1c91ea6d94ab7e14` after the push.
