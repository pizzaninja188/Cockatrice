# q175-01-alliance-payoffs (5 cards)

## Selection

Queue-v175 family 1, five cards. The stable typed shape is the printed Alliance ability word on
`WheneverPermanentEntersBattlefield(controller: Controller, filter: (permanent_type: Some(Creature),
exclude_source: true))` plus each printed direct effect: Attended Socialite (self +1/+1), Witty
Roastmaster (1 damage to each opponent), Raphael, Tough Turtle (1 damage to target opponent),
Elegant Entourage (target creature other than this creature gets +1/+1 and gains trample) and
Devilish Valet (double this creature's power) with printed Trample/Haste. Shipped analogues:
Mutant Town Musicians/East Wind Avatar (Alliance trigger), Teapot Slinger
(`DamagePlayer(EachOpponent)`), Shocking Sharpshooter (`DamageTarget(OpponentPlayer)`), Due
Diligence (Chosen pump+keyword), Mightform Harmonizer (`Subject(Power)` doubling). No new typed
contract, engine, protobuf, relay or client change.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v175/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v175/families/q175-01-alliance-payoffs/`.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 5f7c6fa9-4208-4dc8-a75b-9586200d8e19 | Attended Socialite | {1}{G} | Creature — Elf Druid | Alliance — Whenever another creature you control enters, this creature gets +1/+1 until end of turn. |
| 34edbf1b-0826-49f1-a04d-15cc8c543b22 | Witty Roastmaster | {2}{R} | Creature — Devil Citizen | Alliance — Whenever another creature you control enters, this creature deals 1 damage to each opponent. |
| 2c72e6d2-bbb0-42de-b465-438d584cbddc | Raphael, Tough Turtle | {1}{R} | Legendary Creature — Mutant Ninja Turtle | Alliance — Whenever another creature you control enters, Raphael deals 1 damage to target opponent. |
| e049eb22-a01a-463e-8de9-705d6eaf84e2 | Elegant Entourage | {3}{G} | Creature — Elf Druid | Alliance — Whenever another creature you control enters, target creature other than this creature gets +1/+1 and gains trample until end of turn. |
| e1e0dc37-20c9-4236-ae01-e0891ce83afb | Devilish Valet | {2}{R} | Creature — Devil Warrior | Trample, haste / Alliance — Whenever another creature you control enters, double this creature's power until end of turn. |

Pinned inputs: bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Attended Socialite 0, Witty Roastmaster 0, Raphael, Tough Turtle 0, Elegant Entourage 0, Devilish
Valet 1 (2022-04-29: doubling power means +X/+0 where X is its power as the ability resolves).
No other pinned rulings change behavior.

## Rulings and rules

CR 603.2/603.6a (another creature enters trigger), CR 109.5 ("you" is the source's controller),
CR 115.1/115.1d and 601.2c (target player/creature chosen as the trigger is placed), CR 115.3
(targets), CR 608.2b (stale target recheck), CR 120.3/120.3a (damage to players), CR 611.2a/c
(until-end-of-turn effects and resolution-time affected set), CR 613.4c (layer 7c pump), CR 613.1f
(layer 6 trample), CR 514.2 (cleanup expiry), CR 107.1b/608.2h (double power snapshots current
power), CR 702.19 (trample) and CR 702.10 (haste). Alliance is an ability word, not a keyword.

Every printed clause is **EXERCISED** by actual-card scenarios:

- All five cast at exact printed costs, keep printed bodies and keywords (Trample/Haste on
  Devilish Valet), exclude their own entry from triggering and ignore an opponent's creature
  entering.
- Attended Socialite pumps itself +1/+1 until cleanup on another controlled creature's entry.
- Witty Roastmaster deals exactly 1 damage to each of two opponents in a three-player game and 0
  to its controller, and ignores an opponent's creature entry.
- Raphael, Tough Turtle rejects the controller as target, deals exactly 1 damage to the chosen
  opponent and leaves the controller untouched.
- Elegant Entourage rejects targeting itself, grants +1/+1 and trample to another controlled or
  opposing creature until cleanup, and does nothing for a target that left before resolution.
- Devilish Valet doubles current power 1→2→4 across two separate triggers, keeps toughness 3,
  has printed Trample/Haste and expires at cleanup.

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Attended Socialite | Mutant Town Musicians / East Wind Avatar Alliance trigger | Printed +1/+1 self pump rather than +1/+0 |
| Witty Roastmaster | Teapot Slinger `DamagePlayer(EachOpponent)` + shared Alliance trigger | 1 damage instead of 2; Alliance trigger instead of expend |
| Raphael, Tough Turtle | Shocking Sharpshooter `DamageTarget(OpponentPlayer)` + shared Alliance trigger | Legendary 1/3; direct damage to target opponent |
| Elegant Entourage | Due Diligence Chosen pump+keyword pair + shared Alliance trigger | Target may be any creature other than the source; +1/+1 and Trample |
| Devilish Valet | Mightform Harmonizer `Subject(Power)` scale + shared Alliance trigger | Self subject; printed Trample/Haste |

All review maps cover every printed Oracle line and declare the typed trigger, effect symbols,
targeting definitions and test references.

## Canaries and tests

- Simplest canary: **Attended Socialite** (`q175_canary_alliance_simplest_attended_socialite_pumps_and_expires`).
- Hardest canary: **Elegant Entourage** (`q175_canary_alliance_hardest_elegant_entourage_targets_other_creature_and_grants_trample`).
- Family tests: `q175_alliance_cards_cast_at_exact_costs_and_ignore_self_and_opponent_entries`,
  `q175_witty_roastmaster_damages_each_opponent_and_ignores_its_controller`,
  `q175_raphael_tough_turtle_targets_only_an_opponent`,
  `q175_devilish_valet_doubles_power_on_each_trigger_and_expires`,
  `q175_elegant_entourage_can_target_an_opposing_creature`,
  `q175_elegant_entourage_stale_target_does_nothing`.
- Registry: `mechanic_registry::q175_batch_a::q175_batch_identity_matches_the_pinned_bulk`,
  `q175_alliance_cards_match_printed_triggers_and_effects`,
  `q175_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence: canary red (`../../queue-v175/evidence/q175-red-canaries.log`, exit 101, all 6
batch canaries MissingCard); simplest green 3/3 and hardest green 3/3; scenario green 23/23
(`scenario-tests.log`, exit 0); registry green 5/5 (`registry-tests.log`, exit 0); preparation
(`evidence-preparation.log`, exit 0) with all 28 exact tests, formatting, authoring lint and 13
map checks; metadata Refresh 13 rows/flips.

## Review

Round 1 independent read-only review of frozen bundle
`round1-review-bundle-q175-01-alliance-payoffs`, SHA-256
`c5e299dc308be3f2c8ac3d50f8e638c638867853876a6ab084889231a7e711f0`: **approved for reviewed
semantics**, no blocking correctness defects and no missing required evidence. Accepted
non-blocking nits (no product semantics changed): the stale-target scenario could also assert
source/other creature P/T and trample unchanged; Raphael's test rejects the controller player and
could also reject a permanent target; `preflight.md` initially misstated preparation attempt 1's
recorded exit code (corrected to `1` in delivery records). Manual/GUI acceptance is **N/A**: no
interactive, networking, privacy or physical-identity surface changed beyond existing shared
prompts.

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
