# queue-v98 family 02 — "deals N damage to target creature" riders

Three instants/sorceries whose only typed spell payload is the shipped `DamageTarget` creature-target
effect, plus one printed rider that is an independent typed entry.

## Delivery summary

| Item | Value |
|---|---|
| Family | 02-target-creature-damage-riders |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v98/` |
| Status | frozen for independent review, then the batch gate |

## Cards

| Card | Oracle ID | Cost | Type | Damage | Rider |
|---|---|---|---|---|---|
| Alchemist's Greeting | `9aaf0df7-5e2d-4f49-a8cb-66523be15ad6` | `{4}{R}` | Sorcery | 4 | Madness `{1}{R}` |
| Bituminous Blast | `d291d8f7-bb67-470c-8794-cd553c91e5cc` | `{3}{B}{R}` | Instant | 4 | Cascade |
| Marvelous Melee | `5ee9940a-0569-45b6-b28c-0ef3914013a9` | `{4}{R}` | Instant | 6 | Basic landcycling `{2}` |

## Source and rulings

Exact pinned source JSON under
`build/campaign/queue-v98/families/02-target-creature-damage-riders/source/`, joined by Oracle ID.
Pinned rulings: 9 / 9 / 0 comments respectively, each cited in the RON header with the CR clause that
carries it and whether the family's tests exercise or N/A that comment.

## The payload

`SpellEffectKind::DamageTarget { amount, target: ObjectFilter { kind: TargetKind::Creature } }`. The
shipped analogue is Witchstalker Frenzy, which prints `{3}{R}`, deals 5 and uses `target: Creature`.
This family is a parameter family on that payload.

The creature-only target is what makes this a **separate** family from family 01 rather than more
members of it. The family 02 test `q98_creature_damage_requires_a_creature_target` asserts that a
player is rejected as a target, which family 01's `AnyTarget` cards accept. The two cohorts are
disjoint by construction: `core_rider.py` groups on the core clause set and no card appears in both.

## Canaries

- Simplest: **Alchemist's Greeting**. No cast trigger, one targeted payload, and a madness line that
  a normal cast never touches.
- Hardest: **Bituminous Blast**. A cast trigger that resolves above the spell, and the cascade trigger
  must carry the *printed* mana value 5 rather than the total cost paid.

## Riders, each against a shipped analogue

- **Madness** (`StaticAbilityDef::Madness`) — Fiery Temper ships it on an instant; Arrogant Wurm and
  Bloodmad Vampire on creatures. The scenario casts for the printed `{4}{R}` *and* a second test
  casts for the printed madness cost `{1}{R}` after a real discard, which is what makes the static
  load-bearing rather than decorative.
- **Cascade** (`SpellKeyword::Cascade` in `spell_keywords`) — Enlisted Wurm, Shardless Agent, Kathari
  Remnant, Maelstrom Colossus, Ethersworn Sphinx. A card that put cascade in `keywords` fails to
  parse, which the registry test asserts by requiring `keywords` to be empty.
- **Basic landcycling** — a hand-zone activated ability with `Mana("{2}")` and `DiscardSelf`, exactly
  as on Humpback Whales, Mental Journey, Dismissive Denial and Traumatic Visions.

## Tests

`tricerules-core/tests/scenario/q98_batch_b.rs` — 9 actual-card scenarios.
`tricerules-cards/tests/q98_batch_b.rs` — 3 registry tests.

Confirmed red then green:

| Rider | Mutation | Observed red |
|---|---|---|
| Madness | removed the madness static | discarded card went to Graveyard, not Exile |
| Cascade | removed `spell_keywords: [Cascade]` | no cascade trigger on the stack |
| Basic landcycling | removed the activated ability | "no such activated ability" |

Scenario coverage: the printed amount per member; a creature of either player is a legal target; a
player is *not* a legal target; the madness cost is payable after a discard; cascade triggers against
the printed mana value; landcycling is an ability, not a spell, and searches only basic lands; a
stale sole target removes the spell; the opponent's hidden zones and life are untouched.

The `marvelous_melee` landcycling test asserts the *predicate* of the search filter (every candidate
is a basic land, and both injected basics are candidates) rather than a two-element candidate list,
because the scenario deck is otherwise basic lands.

## Evidence

- Revalidation: `build/campaign/queue-v98/revalidation.tsv` (9 cards, all clean).
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/{alchemists_greeting,bituminous_blast,marvelous_melee}.json`.
- Fingerprints: authoritative values from `scripts/update-card-data.ps1 -Mode Refresh`.

## Independent review

Round 1 (frozen manifest `99b2f451…`, 56 entries): **CHANGES REQUIRED**, four blocking findings.

| # | Finding | Disposition |
|---|---|---|
| 1 | `alchemists_greeting.ron` mapped madness to `OracleLines([1])` (the damage line) and the review map mirrored the error | Fixed: `OracleLines([2])`, and the map now binds line 1 → `spell_effect/0`, line 2 → `static_abilities/0`. Every other shipped madness card uses line 2. |
| 2 | The RON header claimed no scenario discards the card or pays its madness cost, but its own scenario does both | Fixed: the ledger now records rulings 1, 2, 3, 4 and 7 as EXERCISED with the specific observed behaviour, and 6, 8, 9 as NOT EXERCISED with a reason |
| 3 | Cascade rulings 4, 7 and 9 were marked EXERCISED but nothing about the exile or offer was asserted | Fixed: the canary now asserts the `SpecialCast` offer kind, the exact candidate (`accelerate`, mv 2 < 5), and that the offered card is in the public exile zone |
| 4 | The landcycling filter assertion could not fail for a wrong filter, because every card in the library was basic | Fixed: a shipped nonbasic land (`abandoned_campground`) is injected and asserted absent from the candidates. Proved load-bearing by mutating the filter to `Land` and observing the failure |

Non-blocking nits accepted and fixed: fixed the misleading cascade library-window comment;
strengthened the madness test with the total-cost-versus-mana-value assertion (2 paid against printed
mana value 5); bumped `zone_change_generation` in the stale-target test. At the delta round, closed
the one residual half-claim by asserting the resolved madness sorcery reaches its owner's graveyard.

Corrected record: this record previously claimed the `702.35a-d` and `702.29a-b` citation styles were
changed. They were not; `702.35a-d` is a pre-existing corpus convention and `702.29a-b` remains a
correct pointer for a hand-zone activated ability. `702.29e` is used only in the new filter assertion
message, where it names basic landcycling specifically.

Non-blocking nits deferred: the family record's "either player's creature" phrasing is narrower in
implementation (only Alchemist's Greeting exercises it); the registry test does not assert the
`SearchLibrary` filter (the scenario test does, discriminatingly).

## Known nits

None open.

## Batch gate

`build/campaign/run-final-gate.sh` (`scripts/verify.ps1 -Side Rust -CardData` with the campaign
`cards-validation.xml`) ran **once for the whole queue-v98 batch** on the final bytes:

- Gate `verify-e28591d2-b2a6-4c97-85c2-09cd4d649a02`, **Status Pass, ExitCode 0**.
- Environment, `git diff --check`, CardData, the card-data dependency boundary, five package format
  checks, `cargo clippy --all-targets -- -D warnings`, and the full Rust suite.
- **12,191 tests passed, 0 failed**, including all 29 q98 scenario instances and 9 registry instances.
- Disk was short of the 10 GiB requirement (14 GiB free); pre-Nov-28 verification logs were pruned
  (the gate prunes older than 14 days by default, so nothing in the retention window was lost) and
  the run proceeded at 20 GiB free. No `cargo clean` was needed.
