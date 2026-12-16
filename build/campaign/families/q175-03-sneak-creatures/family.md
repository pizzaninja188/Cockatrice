# q175-03-sneak-creatures (5 cards)

## Selection

Queue-v175 family 3, five cards. The stable typed shape is a printed `sneak_cost` alternative on
legendary creatures plus one direct static or triggered ability: Raphael, the Nightwatcher
(attacking creatures you control have double strike), Oroku Saki, Shredder Rising (combat damage
to a player: draw one and lose 1 life), Leonardo, Cutting Edge (Lifelink; whenever you gain life,
put a +1/+1 counter on Leonardo), Elektra, Daughter of the Hand (ETB destroy target creature an
opponent controls with power 3 or less) and Splinter, Hamato Yoshi (Menace; other Ninjas you
control get +1/+1). Shipped analogues: Foot Ninjas and Shredder, Unrelenting (`sneak_cost`);
Blade Historian (attacking double-strike anthem); Moonglove Extractor (attack draw/lose adapted to the printed combat-damage-to-player trigger);
Blood Researcher (life-gain counter); Mudbutton Cursetosser (power-limited destroy); Merfolk
Mistbinder (exclude-self subtype anthem). No new typed contract, engine, protobuf, relay or client
change.

Revalidated against the pinned bulk, live registry, maps, `CARDS.md`, `queue-exclusions.txt`,
`partial-cards.tsv` and `blocked.tsv`; see `../../queue-v175/revalidation.tsv` (all `PASS`).
Sources/rulings snapshots live under
`build/campaign/queue-v175/families/q175-03-sneak-creatures/`.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 8c1e5b25-ee5a-4ea9-a715-08dd1a4f51c4 | Raphael, the Nightwatcher | {2}{R}{R} | Legendary Creature — Mutant Ninja Turtle | Sneak {1}{R}{R} / Attacking creatures you control have double strike. |
| d14f620c-0fbd-485c-9fe4-34949e742147 | Oroku Saki, Shredder Rising | {2}{B} | Legendary Creature — Human Ninja | Sneak {1}{B} / Whenever Oroku Saki deals combat damage to a player, you draw a card and lose 1 life. |
| 933fe6e5-8d00-4411-aa54-7780382c1ea6 | Leonardo, Cutting Edge | {1}{W} | Legendary Creature — Mutant Ninja Turtle | Sneak {W} / Lifelink / Whenever you gain life, put a +1/+1 counter on Leonardo. |
| b46647a1-0c91-451b-8c0b-be8fe02faee2 | Elektra, Daughter of the Hand | {2}{B}{B} | Legendary Creature — Human Ninja Villain | Sneak {1}{B}{B} / When Elektra enters, destroy target creature an opponent controls with power 3 or less. |
| 41fbdaa2-7a7a-44d5-a8f4-77624350eedd | Splinter, Hamato Yoshi | {1}{B} | Legendary Creature — Mutant Ninja Rat | Sneak {B} / Menace / Other Ninjas you control get +1/+1. |

Pinned inputs: bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Raphael, the Nightwatcher 3; Oroku Saki 3; Leonardo, Cutting Edge 8; Elektra 0; Splinter 3. The
pinned rulings confirm Sneak timing during the declare blockers step after blockers are declared,
returning an unblocked attacker to hand as part of the cost, entering tapped and attacking the
same defender without having been declared attacking; Leonardo's life-gain trigger fires once per
life-gain event for its controller's life gain (not opponent or teammate life gain), and a
simultaneous lethal-damage event does not save it.

## Rulings and rules

CR 702.190a-d (Sneak alternative cost, timing, returned attacker and enters tapped and attacking),
CR 508.4/506.3 (enters attacking without having attacked), CR 510.2/603.2 (combat damage to a
player trigger), CR 121.1 (draw), CR 119.3/118.3 (life gain/loss), CR 702.15b (lifelink),
CR 122.1 (counters), CR 702.111a (menace), CR 603.6a (ETB destroy trigger), CR 115.1/601.2c and
608.2b (targeting, targeting restrictions and stale target), CR 701.8a (destroy), CR 208.1/608.2h
(power checked against at-most-three), CR 611.3b/613.4c/613.1f (static anthems and keywords) and
CR 514.2 (cleanup expiry).

Every printed clause is **EXERCISED** by actual-card scenarios:

- All five cast normally for their exact printed costs and enter untapped/not attacking with
  printed bodies and keywords (Lifelink on Leonardo, Menace on Splinter; Elektra normal cast
  verified with exact cost/body in its targeting scenario).
- All five have the offered Sneak action at the exact printed sneak cost after blockers are
  declared; paying it returns the unblocked attacker to hand, consumes exactly the sneak cost, and
  enters the card tapped and attacking the same defender. Raphael canary additionally verifies
  both its own and another attacker gain double strike while a bystander does not.
- Raphael, the Nightwatcher grants double strike to attacking creatures you control; Oroku Saki
  deals 3 combat damage to the opponent, then draws exactly one card and makes only its controller
  lose 1 life, and does not trigger when blocked; Leonardo has Lifelink (combat gain 1 life puts
  one counter and becomes 2/2), gains exactly one counter per controller life-gain event (two
  Revitalize casts = two counters, not six), and opponent life gain does not trigger it; Elektra
  destroys a power-3 target, rejects own creatures and power-4 targets, and leaves a stale target
  dead; Splinter gives +1/+1 only to other controlled Ninjas, excluding itself, non-Ninjas and
  opposing Ninjas.

## Canaries and tests

- Simplest canary: **Raphael, the Nightwatcher**
  (`q175_canary_sneak_simplest_raphael_the_nightwatcher_sneaks_and_grants_double_strike`).
- Hardest canary: **Elektra, Daughter of the Hand**
  (`q175_canary_sneak_hardest_elektra_sneaks_and_destroys_small_creature`).
- Family tests: `q175_sneak_cards_cast_normally_at_printed_costs_and_enter_ready`,
  `q175_sneak_cards_pay_sneak_costs_return_attacker_and_enter_tapped_attacking`,
  `q175_oroku_saki_combat_damage_draws_and_loses_life_only_on_player_damage`,
  `q175_leonardo_cutting_edge_lifelink_and_one_counter_per_life_gain_event`,
  `q175_elektra_restricts_targets_and_stale_target_stays_dead`,
  `q175_splinter_pumps_only_other_controlled_ninjas`.
- Registry: `mechanic_registry::q175_batch_a::q175_batch_identity_matches_the_pinned_bulk`,
  `q175_sneak_cards_match_printed_costs_and_abilities`,
  `q175_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence: canary red (`q175-red-canaries.log`, exit 101, all 6 MissingCard); simplest
green 3/3; hardest green 3/3; scenario 23/23; registry 5/5; preparation exit 0 with 28 exact tests,
formatting, authoring lint and 13 maps; metadata Refresh 13 rows/flips.

## Review

Round 1 independent read-only review of frozen bundle
`round1-review-bundle-q175-03-sneak-creatures`, SHA-256
`81cb6110dfe552422d3f9e85cbac25ae675e7a7fd49f92103e2db2fc861bd533`: **changes required
(evidence only)** — definitions, maps and registry expectations were correct, but Elektra's
normal-cast scenario did not assert untapped/not attacking and the Elektra scenario did not assert
the offered Sneak action and exact `{1}{B}{B}` cost. Round 2 delta review of
`round2-delta-review-bundle-q175-03-sneak-creatures`, SHA-256
`7ed2f39c73b31f3a93678f019ab977ceec28fb300f9ff3640654b5ade81dc1fa`: **approved for reviewed
semantics**, no blocking defects and no missing evidence after adding both assertions (plus blocked
Oroku Saki life/hand-scope assertions) and rerunning focused scenario/registry tests green (23/23,
5/5). Accepted non-blocking: the preparation log predates the final assertions but the fresh
focused runs and final gate cover them; the Moonglove Extractor analogue wording was corrected to
an attack draw/lose pair adapted to the printed combat-damage trigger; manual/GUI acceptance is
**N/A** (no interactive, networking, privacy or physical-identity surface changed).

Batch gate `verify-b0704280-5b23-473d-ba65-bf2e5e7f7b3b` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q175-01-alliance-payoffs`..`q175-03-sneak-creatures` (13 cards): all workspace format
checks, CardData Check and dependency boundary, all-target Clippy and the full Rust suite.
**14,133 passed / 0 failed / 1 ignored across 21 suites** (the 14,105 q174 baseline plus 28 new
q175 tests: 23 scenario, 5 registry). Logs:
`build/campaign/queue-v175/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-b0704280-5b23-473d-ba65-bf2e5e7f7b3b/summary.json`. Product commit
`1d934e0910abf42a3fffd105cd6c7d0281647268`; remote `origin/card-campaign` matched that SHA after
the push.
