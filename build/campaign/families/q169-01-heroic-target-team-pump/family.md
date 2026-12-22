# q169-01-heroic-target-team-pump (4 cards)

## Selection

Queue-v169 family 1, four cards. The stable typed shape is the shipped heroic trigger
`WheneverSelfBecomesTarget(source: SpellCast, source_controller: Controller)` followed by
`PumpAll(filter: (controller: YouControl), power: 1, toughness: 0)`. Hero of the Nyxborn adds the
shipped ETB `CreateTokens(token: "human_soldier_w_1_1", count: 1)` and Hero of the Winds adds
`Flying`. Shipped analogues: Fabled Hero and Setessan Oathsworn's heroic trigger, Overcome's
`PumpAll`, Daysquad Marshal's Human Soldier token and Flying cards. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v169/revalidation.tsv` (all `PASS`). All four were near-miss rows whose missing printed
line was the heroic target-team pump; every other clause maps to already-shipped typed support.

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 19e483e7-a0a5-4164-a5ea-dab51c07a3d7 | Hero of the Nyxborn | {1}{R}{W} | Enchantment Creature — Human Soldier | 2/2 | When this creature enters, create a 1/1 white Human Soldier creature token. / Whenever you cast a spell that targets this creature, creatures you control get +1/+0 until end of turn. |
| 711893a5-2f4c-4957-90f5-2b1d6492b175 | Hero of the Winds | {3}{W} | Creature — Human Soldier | 1/4 | Flying / Whenever you cast a spell that targets this creature, creatures you control get +1/+0 until end of turn. |
| f3a2d80c-de6f-4b0e-aeb1-78639d55a6e6 | Hero of the Pride | {1}{W} | Creature — Cat Soldier | 2/2 | Whenever you cast a spell that targets this creature, creatures you control get +1/+0 until end of turn. |
| fc594e38-4297-44d4-b11b-3ab804cfcbdd | Hero of the Games | {2}{R} | Creature — Human Soldier | 3/2 | Whenever you cast a spell that targets this creature, creatures you control get +1/+0 until end of turn. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v169/families/q169-01-heroic-target-team-pump/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43cb32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Hero of the Nyxborn 4, Hero of the Winds 4, Hero of the Pride 4, Hero of the Games 4.

## Rulings and rules

Governing CR concepts: CR 603.2 (cast triggers), CR 115.9b (trigger on becoming the target of a
cast spell), CR 603.2c (one trigger per spell naming the creature), CR 611.2c/613.4c/514.2 (the
resolved one-shot +1/+0 affects creatures controlled at resolution and ends at cleanup), CR
603.6a/111.1/608.2c (entry trigger creates the printed token under the controller) and CR 702.9
(Flying for Hero of the Winds).

All four cards share the four pinned 2020-01-24 rulings, each exercised on the shared trigger
shape across actual-card scenarios:

- "An ability that triggers when you cast a spell resolves before the spell that caused it to
  trigger. It resolves even if that spell is countered." **EXERCISED** by the simplest canary's
  stack assertion (the heroic trigger is above Giant Growth) and by
  `q169_heroic_trigger_resolves_even_if_targeting_spell_is_countered` (Hero of the Winds is
  pumped +1/+0 even when the targeting Giant Growth is countered).
- "This ability doesn't trigger if you copy a spell that targets it, or if a spell's targets are
  changed to target it." **PARTIAL**: the copy branch is **EXERCISED** by
  `q169_heroic_trigger_ignores_opponent_nontarget_spells_and_copies` (controller copies its own
  Giant Growth with Twincast; both copies resolve for +3/+3 each, but only the original cast
  produces the single +1/+0 trigger). The changed-target branch is N/A: the engine exposes no
  target-change action/card, and `WheneverSelfBecomesTarget(source: SpellCast, ...)` only consumes
  committed cast target events.
- "If you cast a spell that targets this creature multiple times, this ability triggers just
  once." **EXERCISED** by `q169_heroic_trigger_fires_once_for_multiple_target_references`
  (Seeds of Strength names Hero of the Pride in three target instances; the team receives one
  +1/+0, not three).
- "This effect affects only creatures you control at the time the ability resolves. Creatures you
  begin to control later in the turn won't get +1/+0." **EXERCISED** by the Hero of the Nyxborn
  hardest canary: a creature injected after the trigger resolves stays 2/2.

Additional scope checks: an opponent's targeting spell and a controller spell targeting elsewhere
do not trigger; the team pump excludes opponent creatures and expires at cleanup. Hero of the
Nyxborn creates exactly one 1/1 white Human Soldier token under its controller on entry.

## The stable typed shape

All four faces use one triggered ability with `ability_id: "heroic"`,
`trigger: WheneverSelfBecomesTarget(source: SpellCast, source_controller: Controller)` and
`effect: [PumpAll(filter: (controller: YouControl), power: 1, toughness: 0)]`. Presentation line
indices: Nyxborn line 2 (line 1 is its ETB trigger), Winds line 2 (line 1 is `keywords: [Flying]`),
Pride line 1, Games line 1. Hero of the Nyxborn has a second ability `triggered_01` with
`WhenSelfEntersBattlefield` and `CreateTokens(token: "human_soldier_w_1_1", count: 1)`.
Hero of the Winds has `keywords: [Flying]`; no card has protection, spell effects, targeting,
activated or static abilities.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Hero of the Nyxborn | Fabled Hero heroic trigger + Overcome `PumpAll` + Daysquad Marshal token | Enchantment Creature 2/2 at `{1}{R}{W}`; ETB creates one `human_soldier_w_1_1`; heroic pumps the whole team +1/+0 |
| Hero of the Winds | Fabled Hero heroic trigger + Overcome `PumpAll` + Flying cards | 1/4 Human Soldier at `{3}{W}` with Flying; heroic pumps the whole team +1/+0 |
| Hero of the Pride | Fabled Hero heroic trigger + Overcome `PumpAll` | Cat Soldier 2/2 at `{1}{W}`; heroic pumps the whole team +1/+0 |
| Hero of the Games | Fabled Hero heroic trigger + Overcome `PumpAll` | Human Soldier 3/2 at `{2}{R}`; heroic pumps the whole team +1/+0 |

## Canaries and tests

- Simplest canary: **Hero of the Pride** — casts for `{1}{W}` as a 2/2; casting Giant Growth at it
  puts the heroic trigger above the spell, gives all controlled creatures +1/+0 and the Hero
  +3/+3 from Giant Growth; opponents are unaffected and the pump expires at cleanup.
- Hardest canary: **Hero of the Nyxborn** — casts for `{1}{R}{W}` as a 2/2 Enchantment Creature,
  creates one 1/1 white Human Soldier token, pumps Hero/token/other controlled creatures on a
  targeted Giant Growth, excludes opponents and a later-controlled creature, and expires at
  cleanup.
- Remaining cards: **Hero of the Winds** (Flying, 1/4, counter ruling) and **Hero of the Games**
  (3/2, untargeted-spell negative path), plus shared copy, multiple-target-reference and
  opponent/untargeted negative scenarios.
- `scenario q169_batch_a::q169_canary_simplest_hero_of_the_pride_pumps_team_when_targeted`
- `scenario q169_batch_a::q169_canary_hardest_hero_of_the_nyxborn_creates_token_and_pumps_team`
- `scenario q169_batch_a::q169_heroic_cards_keep_printed_bodies_keywords_and_team_pump`
- `scenario q169_batch_a::q169_heroic_trigger_ignores_opponent_nontarget_spells_and_copies`
- `scenario q169_batch_a::q169_heroic_trigger_resolves_even_if_targeting_spell_is_countered`
- `scenario q169_batch_a::q169_heroic_trigger_fires_once_for_multiple_target_references`
- `mechanic_registry::q169_batch_a::q169_heroic_target_team_pump_matches_printed_shape`
- `mechanic_registry::q169_batch_a::q169_batch_identities_match_the_pinned_bulk`
- `mechanic_registry::q169_batch_a::q169_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Historical intermediate red logs retained (`q169-red-simplest-canaries.log`: 0/3,
  `q169-red-hardest-canaries.log`: 0/3, `q169-red-remaining.log`: 8 passed / 7 failed on a
  15-test intermediate snapshot before the last two scenario tests were appended); they are
  superseded for final test bytes by the run below.
- Final test-byte focused red (`q169-red-final-scenario.log`, exit 101): all ten new definitions
  were temporarily absent and then restored byte-identically; 16 of 17 scenarios failed with
  `MissingCard`, including every family canary and
  `q169_soulblade_djinn_ignores_artifact_creature_spell_but_pumps_for_artifact`
  (`MissingCard("soulblade_djinn")`). The single passing test is the illegal-target rejection
  scenario whose `is_err()` also accepts `MissingCard`. Final green: scenario file **17/17**
  (`q169-green-scenario.log`) and registry **5/5** (`q169-green-registry.log`).
- Preparation (`evidence-preparation.log`, exit 0): all workspace formatting checks, canonical card
  IDs, card conformance baseline, all 22 exact focused tests, authoring lint with `-D warnings`,
  and 4,487 direct-RON review maps with executable test references.
- Metadata Refresh (`metadata-refresh.log`, idempotent repeat inside `evidence-preparation.log`):
  10 fingerprint rows and 10 checklist flips (6860 -> 6870); no unrelated fingerprint, fragment or
  checklist drift.
- Presentation audit (`presentation-audit.log`): PASS `problems: 0`; `git diff --check` PASS
  (`diff-check.log`); map-evidence subset PASS for the 10 maps (`map-evidence-subset.log`).

## Presentation, privacy, targets and choices

Hero of the Nyxborn maps line 1 to its ETB token trigger and line 2 to the heroic pump. Hero of
the Winds maps line 1 to `Flying` and line 2 to heroic; Pride and Games map line 1 to heroic.
The heroic ability has no targets; it triggers from the cast event and affects the resolving
controlled-creature set. The entry trigger creates one Human Soldier token under the controller.
No hidden information, network or client surface changed; manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 603.2, 115.9b, 603.2c, 603.6a, 111.1, 608.2c,
611.2c, 613.4c, 514.2 and 702.9. No production engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q169-01-heroic-target-team-pump`, SHA-256
`21231219f0a2aef47bffe09da3268eb8a9f458ac9c1014aeeb42fb9db032ca18`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nits
(deferred/evidence-only): the family record's scope wording mistakenly mentioned creature/land
plays (that behavior belongs to q169-02; wording corrected after review without semantic change);
directly asserting the Human Soldier token characteristics in the scenario remains optional
because the token id and registry identity/token assertions cover them. No semantic rework or
delta review. Evidence-only post-review update: the final-test-byte full red log was added and
historical intermediate-log wording was clarified; no RON, map, test or metadata changed.

Batch gate `verify-b4f876b1-b21f-4c33-8228-afa37bbdaa77` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q169-01-heroic-target-team-pump`..`q169-03-sacrifice-land-spells` (10 cards): CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.
**13,980 passed / 0 failed / 1 ignored across 21 suites** (the 13,958 baseline plus 22 new q169
tests: 17 scenario, 5 registry). Logs: `build/campaign/queue-v169/evidence/batch-gate.log` /
`batch-gate.exit` and
`build/verification-logs/verify-b4f876b1-b21f-4c33-8228-afa37bbdaa77/summary.json`. Product
commit `6c7a35e9c`; remote `origin/card-campaign` matched
`6c7a35e9cb4c9f22f6b69d9c831d41e54079a44c` after the push. Manual/GUI acceptance is **N/A**:
no interactive, networking, privacy or physical-identity surface changed.
