# q170-01-kicked-entry-counters (4 cards)

## Selection

Queue-v170 family 1, four cards. The stable typed shape is one `cast_cost_groups` entry with a
single `Mana` option of `kind: Kicker` at the printed fee, plus one linked
`StaticAbilityDef::EntersWithCounters` replacement with `counter: PlusOnePlusOne`, `amount: 1` and
`cast_cost_condition` pointing at that group/option. Their other printed lines are already-shipped
typed fields: `{B}: Regenerate this creature.` (Urborg Skeleton), `SelfCombatRestriction(cant_block:
true)` (Kavu Aggressor), `Vigilance` (Ardent Soldier) and `Reach` (Pincer Spider). Shipped
analogues: Viashino Branchrider and Baloth Gorger's reviewed kicker group and receipt-linked
counter replacement, Drudge Skeletons/Pygmy Troll's `Regenerate(Source)` activation, Jungle
Lion/Plasma Elemental's `SelfCombatRestriction`, and shipped Vigilance/Reach cards. No new typed
contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v170/revalidation.tsv` (all `PASS`). All four were near-miss rows whose missing printed
line was the kicker-linked entry counter replacement; every other clause maps to already-shipped
typed support.

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 712d7eb4-4044-4852-a5da-57635d3086b0 | Urborg Skeleton | {B} | Creature — Skeleton | 0/1 | Kicker {3} / {B}: Regenerate this creature. / If this creature was kicked, it enters with a +1/+1 counter on it. |
| 84c00644-d0e2-418b-b931-4e972ecb3366 | Kavu Aggressor | {2}{R} | Creature — Kavu | 3/2 | Kicker {4} / This creature can't block. / If this creature was kicked, it enters with a +1/+1 counter on it. |
| a56d301b-8f4c-4f12-8ee0-34c6b66faee0 | Ardent Soldier | {1}{W} | Creature — Human Soldier | 1/2 | Kicker {2} / Vigilance / If this creature was kicked, it enters with a +1/+1 counter on it. |
| fbe25c32-db20-464c-a0ed-d90e75b111a9 | Pincer Spider | {2}{G} | Creature — Spider | 2/3 | Kicker {3} / Reach / If this creature was kicked, it enters with a +1/+1 counter on it. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v170/families/q170-01-kicked-entry-counters/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43cb32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Urborg Skeleton 6, Kavu Aggressor 6, Ardent Soldier 6, Pincer Spider 6.

## Rulings and rules

Governing CR concepts: CR 702.33a-e (kicker is an optional additional cost; the spell is kicked
iff that cost was paid), CR 601.2f-h (total cost calculation and payment), CR 614.1c/614.12 (entry
replacement), CR 122.1 (+1/+1 counters), CR 701.19a-b (regeneration shield), CR 509.1b (can't
block), CR 702.20 (Vigilance) and CR 702.17 (Reach).

All four cards share the six pinned 2024-11-08 kicker rulings:

- "If a spell's kicker cost was paid, the spell is 'kicked.'" **EXERCISED** by the kicked/unkicked
  casts of all four cards and their exact stack `cast_cost_receipts` count (0 unkicked, 1 kicked).
- "To determine a spell's total cost, start with the mana cost ..., add any cost increases (such as
  kicker), then apply any cost reductions. The spell's mana value remains unchanged..." **EXERCISED**
  by exact pool-zero assertions for every printed base and kicked total: Urborg `{B}`/`{B}`+`{3}`,
  Kavu Aggressor `{2}{R}`/`{2}{R}`+`{4}`, Ardent Soldier `{1}{W}`/`{1}{W}`+`{2}`, Pincer Spider
  `{2}{G}`/`{2}{G}`+`{3}`; registry identities assert the unchanged printed mana values (`1/3/2/3`).
- "The kicker ability doesn't let you pay a kicker cost more than once." **SHARED CONTRACT**: each
  card has one kicker option/group, and the shipped cast-cost receipt validation rejects a second
  payment of the same group; no card-specific duplicate-fee fixture is needed beyond the registry
  shape assertion.
- "If you put a permanent with a kicker ability onto the battlefield without casting it, you can't
  kick it." **EXERCISED** by `q170_kicked_creature_not_cast_has_no_counter` via the engine entry
  path for all four cards: zero +1/+1 counters and the printed base body.
- "If you copy a kicked spell on the stack, the copy is also kicked. If the copied spell is a
  permanent spell, the token the copy of that spell becomes when it enters is also kicked." **N/A**:
  no shipped creature-spell-copy action is used by these cards; cast-cost receipt copying is the
  shared cast-cost contract already established by the shipped kicker family evidence, not new
  card-specific semantics.
- "If a card or token enters as a copy of a permanent, the new permanent isn't kicked, even if the
  original was." **N/A**: no copy-permanent fixture is needed for these cards; the non-cast entry
  path proves the absence of a cast receipt and the shared cast-cost contract owns copy entries.

Card-specific clauses are all **EXERCISED**:

- Urborg Skeleton's `{B}: Regenerate this creature.` costs exactly `{B}`, creates one regeneration
  shield, and replaces lethal Lightning Bolt damage: the creature stays on the battlefield, becomes
  tapped, loses the shield, and clears marked damage.
- Kavu Aggressor's "This creature can't block." excludes it from the engine's legal block pairs
  and rejects an attempted forced block while an ordinary creature remains offered.
- Pincer Spider's Reach is present and is offered as a legal blocker against a flying Storm Crow.
- Ardent Soldier's Vigilance is present and leaves it untapped when declared as an attacker.
- All four actual cards enter with their printed base body and exact `+1/+1` only when kicked, and
  reject an unpayable kicker announcement without spending mana or changing zones.

## The stable typed shape

Each face has one `cast_cost_groups` entry (`group_id: "kicker"`, `group.presentation:
OracleLines([1])`, one `Mana` option with `option_id: "kicker"`, `kind: Kicker`,
`presentation: OracleLines([1])` and the printed fee), and one `StaticAbilityDef::
EntersWithCounters` with `counter: PlusOnePlusOne`, `amount: Amount::Fixed(1)` and
`cast_cost_condition: Some((group_id: "kicker", option_id: "kicker"))`. Presentation line indices:
Urborg line 2 is `activated_abilities[0]`, line 3 is `static_abilities[0]`; Kavu line 2 is
`static_abilities[0]` (`SelfCombatRestriction`, `cant_block: true`) and line 3 is
`static_abilities[1]`; Ardent Soldier and Pincer Spider map line 2 to `keywords` (`Vigilance` /
`Reach`) and line 3 to `static_abilities[0]`. No card has spell effects, triggered abilities,
targeting, protections or evasions.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Urborg Skeleton | Viashino Branchrider kicker/receipt + Drudge Skeletons `Regenerate(Source)` | Skeleton 0/1 at `{B}`, kicker `{3}`, one counter; activated `{B}` regeneration |
| Kavu Aggressor | Viashino Branchrider kicker/receipt + Jungle Lion `SelfCombatRestriction` | Kavu 3/2 at `{2}{R}`, kicker `{4}`, one counter; `cant_block: true` |
| Ardent Soldier | Viashino Branchrider kicker/receipt + shipped Vigilance keyword | Human Soldier 1/2 at `{1}{W}`, kicker `{2}`, one counter; Vigilance |
| Pincer Spider | Viashino Branchrider kicker/receipt + shipped Reach keyword | Spider 2/3 at `{2}{G}`, kicker `{3}`, one counter; Reach |

## Canaries and tests

- Simplest canary: **Ardent Soldier** — casts unkicked and kicked at exact `{1}{W}` /
  `{3}{W}` totals, gets one +1/+1 counter only when kicked (1/2 vs 2/3), and keeps Vigilance.
- Hardest canary: **Urborg Skeleton** — casts kicked for `{B}`+`{3}`, enters as 1/2 with one
  counter, activates `{B}` regeneration, and survives lethal Lightning Bolt as a tapped 1/2 with
  cleared damage and consumed shield.
- Remaining cards: **Kavu Aggressor** (can't-block combat rejection) and **Pincer Spider** (Reach
  blocks a flyer), plus shared body/keyword/illegal-payment/non-cast coverage for all four.
- `scenario q170_batch_a::q170_canary_simplest_ardent_soldier_counters_only_when_kicked`
- `scenario q170_batch_a::q170_canary_hardest_urborg_skeleton_kicked_counter_and_regeneration`
- `scenario q170_batch_a::q170_kicked_cards_match_printed_bodies_fees_and_keywords`
- `scenario q170_batch_a::q170_kicked_cards_reject_unpayable_kicker_and_preserve_state`
- `scenario q170_batch_a::q170_kicked_creatures_preserve_printed_extras`
- `scenario q170_batch_a::q170_kicked_creature_not_cast_has_no_counter`
- `mechanic_registry::q170_batch_a::q170_kicked_entry_counters_match_printed_shape`
- `mechanic_registry::q170_batch_a::q170_batch_identities_match_the_pinned_bulk`
- `mechanic_registry::q170_batch_a::q170_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Focused canary red (`../../queue-v170/evidence/q170-red-canaries.log`, exit 101): all six
  simplest/hardest canary tests failed with `MissingCard` before any q170 definition existed; the
  two q170-01 canaries both failed with `MissingCard("ardent_soldier")` /
  `MissingCard("urborg_skeleton")`. Focused canary green on the six definition bytes
  (`q170-green-canaries.log`): **6/6**.
- Final test-byte focused red (`../../queue-v170/evidence/q170-red-final-scenario.log`, exit 101):
  all twelve q170 definitions temporarily absent and restored byte-identically (SHA-256 checked);
  15 of 17 scenario tests failed with `MissingCard` or the dev-move registry lookup. The two
  passing tests are the illegal-payment/kicker rejection tests whose `is_err()` also accepts
  `MissingCard`. Final green: scenario **17/17** (`q170-green-scenario.log`) and registry **5/5**
  (`q170-green-registry.log`).
- Preparation (`evidence-preparation.log`, exit 0): all workspace formatting checks, canonical
  card IDs, card conformance baseline, all 22 exact focused tests, authoring lint with
  `-D warnings`, 12 direct-RON review maps with executable test references, and idempotent
  metadata Refresh.
- Metadata Refresh (`metadata-refresh.log`, exit 0; idempotent repeat inside
  `evidence-preparation.log`): 12 fingerprint rows and 12 checklist flips; no unrelated
  fingerprint, fragment or checklist drift.
- Presentation audit (`presentation-audit.log`): PASS `problems: 0`; `git diff --check` PASS
  (`diff-check.log`); map-evidence subset PASS for the 12 maps (`map-evidence-subset.log`).

## Presentation, privacy, targets and choices

Kicker line 1 maps to both the cast-cost group and its mana option; Urborg line 2 maps to the
activated ability and line 3 to the kicked replacement; Kavu line 2 maps to the self combat
restriction and line 3 to the kicked replacement; Ardent Soldier/Pincer Spider line 2 map to
keywords and line 3 to the kicked replacement. The kicker choice is a public cast-cost group
selection; the replacement reads only the cast receipt and creates one +1/+1 counter. No targets
or hidden-information choices exist. No engine, protobuf, relay or client surface changed;
manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 702.33a-e, 601.2f-h, 614.1c/614.12, 122.1,
701.19a-b, 509.1b, 702.17 and 702.20. No production engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q170-01-kicked-entry-counters`, SHA-256
`dbbad10ffd6b1d00ef007c193bddab09ee383df32868b807064606765249182b`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nits
(deferred/attribution-only): the Urborg Skeleton map references `AbilityCost::Mana` at
`/faces/0/activated_abilities/0` rather than the more precise `/costs/0` (the reference resolves
under the validator and is not materially misleading), and Pincer Spider's Reach scenario asserts
the legal blocker pair rather than also declaring the block through resolution (it still directly
proves Reach at the engine block-legality surface). No semantic, test-expectation or map-coverage
rework; no delta review required.

Batch gate `verify-6fe41634-7d6b-46d3-9d6f-86b0862a567c` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate covering
`q170-01-kicked-entry-counters`..`q170-03-cycle-discard-pump` (12 cards): CardData, the dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **14,002 passed /
0 failed / 1 ignored across 21 suites** (13,980 baseline plus 22 new q170 tests: 17 scenario, 5
registry). Logs: `build/campaign/queue-v170/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-6fe41634-7d6b-46d3-9d6f-86b0862a567c/summary.json`. Product
commit `45c5c4d1877f98cddebbab040d2d7d0c080e1960`; remote `origin/card-campaign` matched
`45c5c4d1877f98cddebbab040d2d7d0c080e1960` after the push. Manual/GUI acceptance is **N/A**: no
interactive, networking, privacy or physical-identity surface changed.
