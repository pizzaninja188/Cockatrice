# q169-02-noncreature-cast-team-pump (3 cards)

## Selection

Queue-v169 family 2, three cards. The stable typed shape is the shipped noncreature-cast trigger
`WheneverPlayerCastsSpell(caster: Controller, filter: (card_type: Some(Noncreature)))` followed by
`PumpAll(filter: (controller: YouControl), ...)` with the printed `+1/+1` (Strongarm Monk,
Soulblade Djinn) or `+1/+0` (Winter, Team Player), plus printed `Flying` (Soulblade Djinn) or
`Convoke` (Winter, Team Player). Shipped analogues: Nimble-Blade Khenra and Wing Commando's exact
noncreature-cast trigger, Inspiring Captain's `PumpAll`, Appeal to Eirdu's `Convoke` and Flying
cards. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v169/revalidation.tsv` (all `PASS`). All three were near-miss rows whose missing
printed line was the noncreature-cast team pump.

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 8711b732-8dab-41d4-a85b-b10edcd25e97 | Strongarm Monk | {4}{W} | Creature — Human Monk | 3/3 | Whenever you cast a noncreature spell, creatures you control get +1/+1 until end of turn. |
| a598e6ce-21ee-49c1-989e-ee864208262f | Soulblade Djinn | {3}{U}{U} | Creature — Djinn | 4/3 | Flying / Whenever you cast a noncreature spell, creatures you control get +1/+1 until end of turn. |
| 254f133a-eee5-48b9-b19f-110555e49300 | Winter, Team Player | {4}{R} | Legendary Creature — Human Warrior | 3/3 | Convoke / Whenever you cast a noncreature spell, creatures you control get +1/+0 until end of turn. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v169/families/q169-02-noncreature-cast-team-pump/`, copied from the pinned
bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Strongarm Monk 0, Soulblade Djinn 2, Winter, Team Player 7.

## Rulings and rules

Governing CR concepts: CR 601.2a (casting), CR 603.2 (cast triggers), CR 611.2c/613.4c/514.2 (the
resolved one-shot team pump affects creatures controlled then and ends at cleanup), CR 702.9
(Flying), CR 702.51a-c (Convoke taps creatures to pay generic or colored mana after total cost is
determined), and CR 115.1 (no targets).

- **Soulblade Djinn 2015-06-22**: "Soulblade Djinn's ability goes on the stack on top of the spell
  that caused it to trigger. It will resolve before that spell." **EXERCISED** by the stack-order
  assertion in the Strongarm Monk simplest canary (shared trigger shape) and by
  `q169_noncreature_cast_trigger_resolves_even_if_spell_is_countered`: Winter's trigger still
  pumps the team when Lightning Bolt is countered.
- **Soulblade Djinn 2015-06-22**: "Any spell you cast that doesn't have the type creature will
  cause Soulblade Djinn's ability to trigger. If a spell has multiple types, and one of those
  types is creature (such as an artifact creature), casting it won't cause the ability to
  trigger. Playing a land also won't cause it to trigger." **EXERCISED** by
  `q169_soulblade_djinn_ignores_artifact_creature_spell_but_pumps_for_artifact` (Alloy Myr
  artifact creature spell does not trigger; Bone Saw noncreature artifact does) and by the
  noncreature-cast cohort loop (creature spell and land play do not trigger).
- **Winter, Team Player 2026-08-21**: "Winter's last ability resolves before the spell that caused
  it to trigger. It resolves even if that spell is countered or otherwise leaves the stack."
  **EXERCISED** by `q169_noncreature_cast_trigger_resolves_even_if_spell_is_countered`.
- **Winter, Team Player 2026-08-21**: "When calculating a spell's total cost, include any
  alternative costs, additional costs, or anything else that increases or reduces the cost to
  cast the spell. Convoke applies after the total cost is calculated. Convoke doesn't change a
  spell's mana cost or mana value." and the convoke payment rulings. **EXERCISED** by the hardest
  canary: Winter is cast with four tapped creatures paying `{4}` and one red mana paying `{R}`,
  consuming the exact printed cost; registry identity asserts mana value 5. The general Convoke
  timing/tapping contract (summoning-sick creatures, attacking/blocking creatures, multicolored
  convoke, mana-ability interactions) is the shipped shared `Convoke` keyword contract already
  covered by the reviewed `convoke_batch` evidence rather than new Winter-specific semantics.

## The stable typed shape

All three faces have one triggered ability `triggered_01` with
`trigger: WheneverPlayerCastsSpell(caster: Controller, filter: (card_type: Some(Noncreature)))`
(no ordinal, color, subtype, targeted-type, mana-value or origin restriction) and
`effect: [PumpAll(filter: (controller: YouControl), power: 1, toughness: 1|0)]`. Presentation line
indices: Monk line 1, Djinn line 2 (line 1 is `keywords: [Flying]`), Winter line 2 (line 1 is
`keywords: [Convoke]`). No card has protection, spell effects, targeting, activated or static
abilities; Winter is Legendary.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Strongarm Monk | Nimble-Blade Khenra noncreature-cast trigger + Inspiring Captain `PumpAll` | Human Monk 3/3 at `{4}{W}`; pumps every controlled creature +1/+1 (not just itself) |
| Soulblade Djinn | Wing Commando Flying + Nimble-Blade Khenra trigger + Inspiring Captain `PumpAll` | Djinn 4/3 at `{3}{U}{U}`; Flying; pumps the whole team +1/+1 |
| Winter, Team Player | Appeal to Eirdu `Convoke` + Nimble-Blade Khenra trigger + Overcome `PumpAll` | Legendary Human Warrior 3/3 at `{4}{R}`; Convoke; pumps the whole team +1/+0 |

## Canaries and tests

- Simplest canary: **Strongarm Monk** — casts for `{4}{W}` as a 3/3, puts its cast trigger above
  Lightning Bolt, pumps itself and another controlled creature +1/+1, excludes an opponent's
  creature, and expires at cleanup.
- Hardest canary: **Winter, Team Player** — casts with convoke tapping four creatures for `{4}`
  and paying `{R}`, is a 3/3 Legendary creature, triggers on Lightning Bolt to pump controlled
  creatures +1/+0 only (including tapped convoke creatures), excludes opponents, and expires at
  cleanup.
- Remaining card: **Soulblade Djinn** — Flying 4/3 and team +1/+1; artifact-creature vs
  noncreature-artifact trigger distinction; shared creature-spell and land-play negative paths.
- `scenario q169_batch_a::q169_canary_simplest_strongarm_monk_pumps_team_on_noncreature_cast`
- `scenario q169_batch_a::q169_canary_hardest_winter_team_player_convokes_and_pumps_team`
- `scenario q169_batch_a::q169_noncreature_cast_cards_pump_only_for_noncreature_spells`
- `scenario q169_batch_a::q169_soulblade_djinn_ignores_artifact_creature_spell_but_pumps_for_artifact`
- `scenario q169_batch_a::q169_noncreature_cast_trigger_resolves_even_if_spell_is_countered`
- `mechanic_registry::q169_batch_a::q169_noncreature_cast_team_pump_matches_printed_shape`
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
  10 fingerprint rows and 10 checklist flips (6860 -> 6870); no unrelated drift.
- Presentation audit (`presentation-audit.log`): PASS `problems: 0`; `git diff --check` PASS
  (`diff-check.log`); map-evidence subset PASS for the 10 maps (`map-evidence-subset.log`).

## Presentation, privacy, targets and choices

Strongarm Monk maps line 1 to its cast trigger. Soulblade Djinn maps line 1 to `Flying` and line 2
to the cast trigger; Winter maps line 1 to `Convoke` and line 2 to the cast trigger. No card takes
targets; each trigger affects the resolving controlled-creature set and expires at cleanup. The
cast trigger is not triggered by copying a spell; no hidden information, network or client surface
changed; manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 601.2a, 603.2, 611.2c, 613.4c, 514.2, 702.9 and
702.51a-c. No production engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q169-02-noncreature-cast-team-pump`, SHA-256
`db263564a5839a1dbfbbfc28e9f26e7bd5a7ff43d5cf71af60d58063f71c07ee`): **changes required** — card
definitions, maps, identities and final green scenario coverage were semantically correct, but
focused pre-definition red evidence for Soulblade Djinn on the final test bytes was missing and
the 15-test `q169-red-remaining.log` claim was stale. Fix: final-test-byte focused red
`q169-red-final-scenario.log` (all ten definitions temporarily removed then restored
byte-identically; exit 101, 16/17 failed with `MissingCard`, including
`q169_soulblade_djinn_ignores_artifact_creature_spell_but_pumps_for_artifact` with
`MissingCard("soulblade_djinn")`; the single passing rejection test is accurately documented) and
corrected evidence wording in `family.md`/`preflight.md`. Delta review round 2 (delta bundle
`round2-delta-review-bundle-q169-02-noncreature-cast-team-pump`, SHA-256
`91a2c936ac29e23f9aaa6b33cd02a52f4051f54b14e13c4594977b49b517a4e2`): **APPROVED for reviewed
semantics**, no blocking defects and no missing evidence for the delta; RON definitions, maps,
tests, fingerprints/checklist and preparation metadata remained byte-identical to round 1.
Accepted non-blocking nits (deferred): optional explicit enchantment spell and direct
opponent-cast negative in the Soulblade scenario; the Winter canary map description says
"Legendary 3/3" while the identity test separately asserts Legendary. Two rounds total; no third
round. Evidence-only post-review update: reran final-byte green after restoring definitions and
added the final red evidence; no RON, map, test or metadata changed.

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
