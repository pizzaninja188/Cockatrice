# q168-02-threshold-mystics (4 cards)

## Selection

Queue-v168 family 2, four cards (replacement cohort after the provisional land-Aura family was
ejected under capability issue #560). The stable typed shape is a live threshold static
`ConditionalSelfModifier(condition: Quantity(GraveyardCards(owners: Controller), min: Some(7)),
delta_power/toughness, keywords: [Flying])` plus printed protections/Vigilance on Human Nomad
Mystic bodies. Shipped analogues: Krosan Beast's exact graveyard-count threshold
`ConditionalSelfModifier`, Paladin en-Vec/Mirran Crusader's `protections`, and Vigilance cards.
No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v168/revalidation.tsv` (all `PASS`). All four were near-miss rows whose missing line
was the printed threshold clause; every other clause maps to already-shipped typed support.

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 5a47b99d-19dd-4830-89ee-35f4a74aa656 | Mystic Zealot | {3}{W} | Creature — Human Nomad Mystic | 2/4 | Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1 and has flying. |
| 937d663d-c9a7-4312-a4cc-fcb54faa92bc | Mystic Crusader | {1}{W}{W} | Creature — Human Nomad Mystic | 2/1 | Protection from black and from red / Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1 and has flying. |
| cf3b79cc-ce97-48e9-a578-625e323d1b62 | Mystic Enforcer | {2}{G}{W} | Creature — Human Nomad Mystic | 3/3 | Protection from black / Threshold — As long as there are seven or more cards in your graveyard, this creature gets +3/+3 and has flying. |
| d3d59704-569d-42a7-8b31-8a31b9c0395f | Mystic Penitent | {W} | Creature — Human Nomad Mystic | 1/1 | Vigilance / Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1 and has flying. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v168/families/q168-02-threshold-mystics/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Mystic Zealot 1, Mystic Crusader 0, Mystic Enforcer 1, Mystic Penitent 0.

## Rulings and rules

Governing CR concepts: CR 611.3a and 613.4c (live layer-7c threshold P/T bonus), CR 613.1f
(layer-6 flying grant), CR 207.2c (Threshold is an ability word with no rules meaning), CR 702.16b-f
(protection from black/red prevents targeting, damage, attachment, blocking and Fortify from those
qualities), CR 702.20 (Vigilance) and CR 704.5g (lethal damage state-based action).

- **Mystic Zealot 2022-12-08** and **Mystic Enforcer 2022-12-08**: "Because damage remains marked
  on a creature until the damage is removed as the turn ends, nonlethal damage dealt to [the card]
  may become lethal if the number of cards in your graveyard falls below seven." **EXERCISED** by
  `q168_threshold_mystics_marked_damage_becomes_lethal_below_seven`: four marked damage is
  nonlethal at threshold toughness (5 for Zealot, 6 for Enforcer), then dropping to six graveyard
  cards turns off the bonus and the still-marked damage becomes lethal at printed toughness
  (4 and 3), destroying the creature.
- **Mystic Crusader**: no pinned ruling. Its two printed protections and threshold are
  **EXERCISED** by the hardest canary: black and red targeted spells are rejected, red Pyroclasm
  deals no damage while killing an unprotected 2/2, and the threshold bonus toggles at seven.
- **Mystic Enforcer**: protection from black only is **EXERCISED** by its scenario: black Murder is
  rejected, red Lightning Bolt resolves for 3 damage on the threshold 6/6; threshold +3/+3 flying
  is exercised.
- **Mystic Penitent**: no pinned ruling. Vigilance and threshold +1/+1 flying are **EXERCISED** by
  the cohort scenario.
- **Mystic Zealot**: threshold +1/+1 flying and cast cost `{3}{W}` are **EXERCISED** by its
  simplest canary and the cohort scenario.

## The stable typed shape

All four faces use one `static_abilities` entry with `ability_id: "static_01"`,
`presentation: OracleLines([1])` for Mystic Zealot and `OracleLines([2])` for the others, and
`definition: ConditionalSelfModifier(condition: Quantity(count: GraveyardCards(owners: Controller),
min: Some(7)), delta_power: d, delta_toughness: d, keywords: [Flying])` where `d` is +1, +1, +3, +1
respectively. Printed face fields add: Mystic Crusader `protections: [Color(Black), Color(Red)]`;
Mystic Enforcer `protections: [Color(Black)]`; Mystic Penitent `keywords: [Vigilance]`.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Mystic Zealot | Krosan Beast threshold static | Threshold grants +1/+1 and flying instead of +7/+7; printed 2/4 Human Nomad Mystic at `{3}{W}` |
| Mystic Crusader | Paladin en-Vec protections + Krosan Beast threshold | Two-color protections with +1/+1/flying threshold; printed 2/1 body at `{1}{W}{W}` |
| Mystic Enforcer | Paladin en-Vec black protection + Krosan Beast threshold | Green-white 3/3 at `{2}{G}{W}`; threshold grants +3/+3 and flying |
| Mystic Penitent | Krosan Beast threshold + Vigilance cards | One-mana 1/1 with Vigilance and +1/+1/flying threshold |

## Canaries and tests

- Simplest canary: **Mystic Zealot** — casts for `{3}{W}` as 2/4; six own graveyard cards leave
  threshold off; the seventh turns on +1/+1 and flying (3/5).
- Hardest canary: **Mystic Crusader** — casts for `{1}{W}{W}` as 2/1 with protection from black
  and red; threshold turns it into 3/2 flying; black Murder and red Lightning Bolt are rejected
  without spending mana; red Pyroclasm deals it 0 damage while killing an unprotected 2/2.
- Remaining cards: **Mystic Enforcer** and **Mystic Penitent** — cohort scenario covers all four
  printed bodies, colors, protections, Vigilance, controller-only graveyard counting, threshold
  on/off transitions; Enforcer-specific test covers black-only protection rejection and red damage
  landing; the marked-damage test covers the pinned 2022-12-08 ruling on Zealot and Enforcer.
- `scenario q168_batch_a::q168_canary_simplest_mystic_zealot_turns_on_threshold_at_seven`
- `scenario q168_batch_a::q168_canary_hardest_mystic_crusader_has_two_protections_and_threshold`
- `scenario q168_batch_a::q168_threshold_mystics_apply_printed_bonus_and_keywords`
- `scenario q168_batch_a::q168_mystic_enforcer_protects_only_from_black_with_threshold`
- `scenario q168_batch_a::q168_threshold_mystics_marked_damage_becomes_lethal_below_seven`
- `mechanic_registry::q168_batch_a::q168_threshold_mystics_match_printed_shape`
- `mechanic_registry::q168_batch_a::q168_batch_identities_match_the_pinned_bulk`
- `mechanic_registry::q168_batch_a::q168_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Replacement cohort red canaries (`q168-red-threshold-canaries.log`: 4 passed / 2 failed with
  `MissingCard("mystic_zealot")` and `MissingCard("mystic_crusader")`), then green 6/6 across all
  family canaries (`q168-green-threshold-canaries.log`).
- Full scenario file green **15/15** (`q168-green-scenario.log`; one fixture correction for color
  ordering and actual-card casting in the ruling test retained in the retry before final green)
  and registry **5/5** (`q168-green-registry.log`).
- Metadata Refresh (`metadata-refresh.log`, idempotent repeat inside `evidence-preparation.log`):
  final ten-card content produced 10 fingerprint rows and 10 checklist flips (6850 -> 6860); no
  unrelated fingerprint, fragment or checklist drift.
- Preparation (`evidence-preparation.log`): PASS across all workspace formatting checks, canonical
  card IDs, card conformance baseline, all 20 exact focused tests, authoring lint with
  `-D warnings`, and 4,477 direct-RON review maps with executable test references; presentation
  audit PASS `problems: 0` (`presentation-audit.log`) and `git diff --check` PASS
  (`diff-check.log`).

## Presentation, privacy, targets and choices

Mystic Zealot maps line 1 to the static threshold ability. Mystic Crusader maps line 1 to
`protections` and line 2 to the static threshold ability; Mystic Enforcer maps line 1 to
`protections` and line 2 to the static; Mystic Penitent maps line 1 to `keywords` (Vigilance) and
line 2 to the static. No card takes targets, makes choices, touches hidden zones or changes
network/client/presentation surfaces; manual/GUI acceptance is **N/A**. The printed dash is the
Oracle ability-word dash normalized by presentation metadata; RON stores no Oracle prose.

## MTG applicability

Commander-legal normal single-face cards. CR 611.3a, 613.4c, 613.1f, 207.2c, 702.16b-f, 702.20
and 704.5g. No production engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q168-02-threshold-mystics`, SHA-256
`9e0fb6613169c52d6554ce51c2ea71ff660425a0eb1726660ea155d0f0591e2c`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. No non-blocking nits. No
semantic rework.

Batch gate `verify-aa101c04-324b-41d2-833b-aab56af23364` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q168-01-graveyard-creature-reduction`..`q168-03-team-pump-trample` (10 cards): CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.
**13,958 passed / 0 failed / 1 ignored across 21 suites** (the 13,938 baseline plus 20 new q168
tests: 15 scenario, 5 registry). Logs:
`build/campaign/queue-v168/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-aa101c04-324b-41d2-833b-aab56af23364/summary.json`.
Product commit `d1f71281e`; remote `origin/card-campaign` matched
`d1f71281e9a42897cb9f8678f9723980024bbfa9` after the push. Manual/GUI acceptance is **N/A**:
no interactive, networking, privacy or physical-identity surface changed.
