# q196-03-cost-reduction-compositions (5 cards)

Queue-v196 family 3 (multi-clause composition, 5 cards). All five are Commander-legal normal
single-face cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v196/families/q196-03-cost-reduction-compositions/source/<oracle_id>.json`
and `rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v196/revalidation.tsv`
(5 PASS). Pinned ruling counts: Wizard's Lightning 1 (2018-04-27), Venom's Hunger 0, Revoke Demise
2 (2024-11-08), Gearseeker Serpent 4 (2025-02-07), Slag Strider 0.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Wizard's Lightning | 2bd81743-84c8-43ec-86f5-68230036827b | This spell costs {2} less to cast if you control a Wizard. / Wizard's Lightning deals 3 damage to any target. | `tricerules/tricerules-cards/data/wizards_lightning.ron`; `authoring/review-maps/wizards_lightning.json` |
| Venom's Hunger | 8388faa0-f64e-4b01-836e-617f99b808a4 | This spell costs {2} less to cast if you control a Villain. / Destroy target creature. You gain 2 life. | `.../data/venoms_hunger.ron`; `.../review-maps/venoms_hunger.json` |
| Revoke Demise | 83f0b573-58a0-457d-80e5-6e0b690e5f4e | This spell costs {2} less to cast if it targets a creature card with mana value 3 or less. / Return target creature card from your graveyard to the battlefield. You gain 2 life. | `.../data/revoke_demise.ron`; `.../review-maps/revoke_demise.json` |
| Gearseeker Serpent | fdbd8a95-1dc8-4df2-bab0-a93d1941a405 | Affinity for artifacts / {5}{U}: This creature can't be blocked this turn. | `.../data/gearseeker_serpent.ron`; `.../review-maps/gearseeker_serpent.json` |
| Slag Strider | 2b154d55-37dd-4e5f-aa99-d4bc547cdec0 | Affinity for artifacts / {1}, Sacrifice an artifact: This creature deals 1 damage to any target. | `.../data/slag_strider.ron`; `.../review-maps/slag_strider.json` |

## Typed semantics and shipped analogues

- **Wizard's Lightning**: `cost_modifiers: [ConditionalGenericReduction { amount: 2, condition:
  Quantity(BattlefieldCreatures(controller Controller, matching Creature required_subtypes
  ["Wizard"]), min 1) }]` (Academy Journeymage's Wizard-conditional reduction);
  `spell_effect: [DamageTarget(amount: Fixed(3), target: AnyTarget)]` with one 1/1 target group.
  CR 601.2c/f/h, 115.1/115.4, 120.3, 608.2b. Pinned 2018-04-27 ruling: after announcement no
  player may act to change the cost by removing your Wizard — **exercised** by casting for `{R}`
  with a Wizard then destroying the Wizard with Murder in response; the reduced spell still
  resolves for 3 damage.
- **Venom's Hunger**: same `ConditionalGenericReduction` shape for `required_subtypes ["Villain"]`
  (Visions of Villainy analogue); `spell_effect: [Destroy(Chosen(Creature)), GainLife(amount:
  Fixed(2), who: Controller)]` with one 1/1 creature target group. CR 601.2f, 115.1/601.2c,
  701.8, 119.3, 608.2b.
- **Revoke Demise**: `TargetMatchGenericReduction { amount: 2, filter: Graveyard(card:
  ZoneCardFilter { card_type: Creature, max_mana_value: Some(3) }) }` (No One Left Behind's
  graveyard target-match reduction); `spell_effect: [MoveGraveyardCards(filter: Graveyard
  Controller creature, destination: Battlefield { tapped: false }), GainLife(2, Controller)]`
  (Zombify reanimation + life rider) with one 1/1 graveyard target group. CR 601.2c/f/h, 202.3,
  115.1d, 400.7, 119.3, 608.2b. Pinned 2024-11-08 rulings: total-cost calculation keeps printed
  mana value 5 on the stack — **exercised**; an illegal target at resolution means no effects and
  no life gain — **exercised** by the stale-target test (card moves out of the graveyard before
  resolution, spell fizzles, controller stays at 20).
- **Gearseeker Serpent**: 5/6 Serpent for `{5}{U}{U}`; `cost_modifiers:
  [BattlefieldCountGenericReduction { amount_per_match: 1, filter: Controller/AnyPermanent
  Artifact, aggregate Count }]` (Ethersworn Sphinx affinity shape); activated line 2 costs
  `[Mana("{5}{U}")]` and `ApplyCombatRestriction(scope: Source, restriction: cant_be_blocked:
  true)` (Blockade Runner). CR 702.41a, 601.2f, 202.3, 602.1/602.2, 118.3, 509.1b,
  611.2a/514.2. Four pinned 2025-02-07 rulings: (1) affinity cannot reduce colored pips below
  `{U}{U}` — **exercised** by 7 controlled artifacts + colored-only cast and missing-colored-pip
  rejection; (2/3) total cost locks before payment and no actions after announcement change the
  artifact count — **exercised** by exact reduced payment, stack mana value 7, and removing a
  counted artifact after the cast while the spell still resolves; (4) once blocked, activating
  the last ability does not unblock — **exercised** by post-block activation with blockers map
  preserved.
- **Slag Strider**: 3/3 Elemental for `{5}{R}{R}` with the same artifact-affinity modifier;
  activated line 2 costs `[Mana("{1}"), SacrificePermanent { filter: AnyPermanent controller You
  permanent_types [Artifact], count: 1 }]` and `DamageTarget(amount: Fixed(1), target:
  AnyTarget)` with one 1/1 any-target group (Barrage Ogre sacrifice-artifact ping shape). CR
  702.41a, 601.2f, 202.3, 602.1/602.2, 118.3, 701.21a, 115.1/601.2c, 120.3, 608.2b.

No new typed contract, primitive, keyword or presentation shape was added. The family has no
new private hidden-zone or interactive surface beyond shared cost/cast/target/damage/reanimation
behavior; manual/GUI acceptance is **N/A**.

## Actual-card evidence

- `q196_canary_cost_simplest_wizards_lightning`: no Wizard pays `{2}{R}` for exactly 3 player
  damage; a controlled Wizard reduces it to `{R}` for exactly 3 damage.
- `q196_canary_cost_hardest_revoke_demise`: MV2 graveyard creature is targeted for `{2}{B}`,
  returns to the battlefield as a 2/2, and its controller gains 2 life.
- `q196_venoms_hunger_villain_reduction_destroy_and_life`: full `{4}{B}` without a Villain;
  reduced `{2}{B}` with a controlled Villain (two own Villains still reduce only 2, opponent's
  Villain ignored); own creature is legal; destroys target and gains exactly 2 only for the
  controller; stale target fizzles with no life; rejects player/artifact targets, missing black
  pip and underfunded reduced cast atomically.
- `q196_wizards_lightning_target_scope_cost_lock_and_rejections`: opponent's Wizard does not
  reduce; three own Wizards still reduce only `{2}`; cost locked when the Wizard is destroyed in
  response (spell still deals 3); non-target permanent rejected; stale creature target fizzles;
  colorless mana cannot pay the red pip; shared underfunded cast matrix.
- `q196_revoke_demise_target_match_reduction_and_reanimate`: qualifying-target query returns
  only own-graveyard creature cards of MV2/MV3; MV3 boundary cast at `{2}{B}` reanimates untapped,
  summoning-sick, under the controller with printed mana value 5 on the stack and 2 life gain;
  MV4 target rejects the reduced cost then succeeds at full `{4}{B}`; MV5/noncreature/opponent
  graveyard targets are excluded; missing black pip and underfunded reduced casts reject; stale
  target leaves the graveyard and the spell fizzles with no life gain.
- `q196_affinity_cards_count_only_controlled_artifacts_and_keep_pips`: both Gearseeker Serpent
  and Slag Strider count only controlled artifacts (opponent artifacts, nonartifact creature and
  land excluded), pay exact reduced costs, keep printed mana value 7 on the stack, resolve after
  a counted artifact leaves, accept colored-pips-only payment with seven artifacts, and reject
  attempts to pay colored pips with colorless/generic mana.
- `q196_gearseeker_serpent_activation_and_cost_lock_rulings`: `{5}{U}` makes the source unable to
  be blocked (legal block pairs empty and declaration rejected); activation after blockers are
  declared leaves the existing block intact; cleanup expiry; missing-blue and underfunded
  activations and foreign activation reject atomically; source leaving before resolution leaves
  no restriction on a bystander.
- `q196_slag_strider_sacrifice_artifact_damage_paths`: `{1}` + controlled artifact sacrifice deals
  exactly 1 damage to a chosen player or creature with bystanders/players unchanged; rejects
  opponent-artifact/land/self sacrifice, illegal non-AnyTarget target, underfunded activation and
  foreign activation; stale target keeps the paid artifact cost and deals no damage; the
  activated ability still resolves for 1 damage after its source leaves.
- Shared `q196_all_cards_reject_underfunded_casts_atomically` covers all five spells/creatures
  and the shared scenario characteristics/casts; registry
  `q196_batch_identity_matches_the_pinned_bulk`, `q196_cards_fingerprint_match_pinned_oracle_text`
  and `q196_cost_reduction_shapes` assert exact printed identities, fingerprints, both conditional
  reduction filters, graveyard target-match reduction, reanimation/life order, artifact affinity
  counting and both activated ability shapes.

## Presentation and evidence

Review maps cover every normalized Oracle line with exact typed paths; no `Fallback`, no token
dependencies. Five fingerprint rows match pinned normalized text. Focused evidence: red canary
`.../20261218-210414-q196-red-canary.log` (exit 101, including both cost canaries as missing-card
failures); green canary `.../20261218-211152-q196-green-canary.log` (exit 0, 6/6); latest focused
scenario `.../20261218-221054-q196-scenario-tests.log` (exit 0, 22/22); preparation
`prepare-card-batch-06892a45-d7da-49f3-8991-8363c18b20ea` / `card-evidence-548be8f0-4577-4e71-bafe-e7cd71efca52`
(exit 0; all 27 focused tests, format, IDs, conformance, authoring lint, 11 maps, idempotent
Refresh). Metadata Refresh `card-data-61fe5ff5-8e86-444f-9d24-920a6c4883dd` added 14 batch
fingerprint rows and 11 checklist flips (7227 → 7238 full, 8 partial unchanged), no unrelated
drift. `git diff --check` passed at freeze.

## Review and delivery

Round 1 review (`round1-review-bundle-q196-03-cost-reduction-compositions`, bundle SHA-256
`989205381781b86ce6250b1a765a133b0cf2badc3d4c5d89e5c5baa41d87766e`): **approved for reviewed
semantics**, no blocking defects, no missing required evidence and no non-blocking nits.

Final combined batch gate on the unchanged committed product tree `f216e67831e79ce105b8f1827c4989e3264a9b1e`
via `build/campaign/run-final-gate.sh`:

- Passing combined gate `verify-6563df73-e29a-4872-b16d-8c6fc98b0d96` PASS exit 0:
  `build/campaign/queue-v196/evidence/gate-batch-v196.log` / `.exit`, summary
  `build/verification-logs/verify-6563df73-e29a-4872-b16d-8c6fc98b0d96/summary.json`.
  Git diff check, Card Data Check and dependency boundary, every package format check,
  all-target Clippy and the full Rust suite passed: **14,644 passed / 0 failed / 1 ignored
  across 21 suites** (the 14,617 q195 baseline plus 27 new q196 tests: 22 scenario, 5 registry).
  The combined gate covers `q196-01-adventure-utility-spells`,
  `q196-02-shrink-pump-permanents` and `q196-03-cost-reduction-compositions` (11 cards).
  A first attempt failed preflight with 9.0 GiB free versus the 10.0 GiB reserve; it is retained
  as `build/campaign/queue-v196/evidence/gate-batch-v196-attempt1-env-free-space.log` / `.exit`.
  `cargo clean --profile dev` freed 30 GiB as documented disk recovery, after which the gate
  passed on the unchanged committed tree. Product commit `f216e67831e79ce105b8f1827c4989e3264a9b1e`
  was pushed to `origin/card-campaign`; `git ls-remote` verified that remote SHA. Manual/GUI
  acceptance: **N/A** (shared engine surfaces only; no new interactive, networking, privacy or
  physical-identity path).
