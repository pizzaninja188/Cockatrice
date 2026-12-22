# queue-v110 family 01 — typecycling riders

Four creatures whose shared typed entry is one hand-zone typecycling ability on a printed basic land
subtype, each with exactly one further shipped typed entry.

## Delivery summary

| Item | Value |
|---|---|
| Family | 01-typecycling-riders |
| Cards | 4 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v110/` |
| Batch | queue-v110, one consolidated gate covering families 01–03 (11 cards) |
| Status | **verified** — delta review (round 2) approved, batch gate exit 0, pushed on `card-campaign` |

## Cards

| Card | Oracle ID | Cost | Type | P/T | Subtype searched | Rider |
|---|---|---|---|---|---|---|
| Noble Templar | `e7079969-8d88-4f18-a872-2661bed6ff74` | `{5}{W}` | Creature — Human Cleric Soldier | 3/6 | Plains | Vigilance |
| Shoreline Ranger | `606fbf99-d3e3-4131-b991-3cb71c003834` | `{5}{U}` | Creature — Bird Soldier Ranger | 3/4 | Island | Flying |
| Furnace Host Charger | `fea60c45-cc36-4dd1-8475-23a9361e370d` | `{5}{R}` | Creature — Phyrexian Giant | 5/5 | Mountain | Haste |
| Twisted Abomination | `139af10d-a3e5-4ade-b876-87324e6c8017` | `{5}{B}` | Creature — Zombie Mutant | 5/3 | Swamp | `{B}`: Regenerate |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v110/families/01-typecycling-riders/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **0 / 0 / 0 / 4**.
Only Twisted Abomination has card-specific rulings, all four from 2016-06-08 and all dispositioned in
its RON comment: the activated-ability status is exercised by the hand activation path; the
"form of cycling / triggers on cycling / stops cycling" comment is partly exercised (the cost discard)
with the unobservable halves marked N/A; the no-draw search plus reveal/shuffle is exercised by the
zone and hand assertions; and the nonbasic/decline leg is exercised by the seeded Blood Crypt offer and
the declined Swamp.

## The stable typed shape

One hand-zone `activated_abilities` entry with `source_zone: Hand`, `costs: [Mana("{2}"), DiscardSelf]`
and `effect: [SearchLibrary(filter: Some((required_subtypes: [<basic land subtype>])), reveal: true)]`,
plus exactly one other typed entry. This is the shape `Generous Ent`, `Timberland Ancient` and
`Elvish Aberration` ship for Forestcycling, extended to the four remaining basic land types:

- Noble Templar: `keywords: [Vigilance]` + Plainscycling
- Shoreline Ranger: `keywords: [Flying]` + Islandcycling
- Furnace Host Charger: `keywords: [Haste]` + Mountaincycling
- Twisted Abomination: `{B}: Regenerate this creature` + Swampcycling

Twisted Abomination prints the regenerate first, so its hand-zone cycling is `activated_abilities[1]`;
the tests assert the index order explicitly.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Noble Templar | Cloudbound Moogle / Soaring Sandwing (Plainscycling) + vigilance keyword | Six-mana body, Plains parameter | `q110_typecycling_riders_cast_with_exact_printed_characteristics`, `…cycle_for_the_exact_subtype_and_never_draw`, `…keep_their_printed_riders_separate`, `…reject_underfunded_and_stale_activations` |
| Shoreline Ranger | Daggermaw Megalodon / Marauding Brinefang (Islandcycling) + flying keyword | Island parameter, three-toughness body | `…cast_with_exact_printed_characteristics`, `…cycle_for_the_exact_subtype_and_never_draw`, `…keep_their_printed_riders_separate` |
| Furnace Host Charger | Chartooth Cougar / Hill Gigas / Seismic Monstrosaur (Mountaincycling) + haste keyword | Five/five body, Mountain parameter | `…cast_with_exact_printed_characteristics`, `…cycle_for_the_exact_subtype_and_never_draw` (Blood Crypt must appear), `…keep_their_printed_riders_separate` |
| Twisted Abomination | Drudge Skeletons / Metathran Zombie (`{B}` regenerate) + Canyon Crawler / Rampaging Spiketail (Swampcycling) | Two activations, printed order regenerate then cycling | `…battlefield_regenerate_pays_black_once`, `…cycle_for_the_exact_subtype_and_never_draw`, `…decline_an_available_land`, `…keep_their_printed_riders_separate` |

Reused evidence: the shipped typecycling family (q101-03 forestcycling) owns the action itself and its
ruling family; this batch adds the four remaining subtypes and the four different riders.

Gaps: no new typed contract; no engine, protobuf, relay or client file changed.

## Canaries and ordering

- Simplest: **Shoreline Ranger** — one printed keyword and one hand-zone search.
- Hardest: **Twisted Abomination** — two activations (a battlefield regenerate at index 0 and the
  hand-zone cycling at index 1), plus the only pinned rulings in the family.

## Intended red, then green

- **Red on the final frozen bytes** with all eleven queue-v110 RONs absent:
  `build/campaign/queue-v110/families/01-typecycling-riders/evidence/red-core-final2-bytes-all-ron-absent.log`
  and `.../red-registry-final2-bytes-all-ron-absent.log` — **34 of 34** tests failed with
  **0 vacuous passes** (card missing from the registry, or an explicit registry-presence assertion).
- **Green on the same bytes:**
  `.../evidence/green-core-final2-bytes.log` (24 scenarios, exit 0) and
  `.../evidence/green-registry-final2-bytes.log` (10 registry tests, exit 0).

## Probes run

Each applied, observed the intended failure, and restored byte-identically with md5 compared:

| Probe | Observed red |
|---|---|
| Noble Templar `required_subtypes: ["Plains"] → ["Island"]` | `…cycle_for_the_exact_subtype_and_never_draw` and `…keep_their_printed_riders_separate` fail |
| Twisted Abomination regenerate removed from index 0 | (covered by `…battlefield_regenerate_pays_black_once`) |

## Review

- Round 1 returned changes required: the Twisted Abomination ruling disposition overclaimed a cycle
  event and did not name its tests. Fixed by disposing the trigger/prohibition halves as N/A with a
  reason and naming the test in every disposition.
- Round 2 (delta) **approved**. Remaining items were accepted evidence-only nits and were applied
  without another round: exact wording of the activation-prohibition vocabulary, standalone test
  names per disposition, reveal/shuffle wording, and precedent phrasing.

## Tests

- `tricerules-core/tests/scenario/q110_batch_a.rs` — six scenarios covering all four members.
- `tricerules-cards/tests/q110_batch_a.rs` — three registry tests, including the pinned fingerprint
  guard. Registered in `tests/suites/mechanic_registry.rs`.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Noble Templar | 1, 2 | `/faces/0/keywords`, `/faces/0/activated_abilities/0` |
| Shoreline Ranger | 1, 2 | `/faces/0/keywords`, `/faces/0/activated_abilities/0` |
| Furnace Host Charger | 1, 2 | `/faces/0/keywords`, `/faces/0/activated_abilities/0` |
| Twisted Abomination | 1, 2 | `/faces/0/activated_abilities/0`, `/faces/0/activated_abilities/1` |

No `Fallback` and no fragment selector. The fingerprint guard pins the normalized Oracle text.

## Fingerprints

All eleven queue-v110 cards were added by one refresh: **11 new fingerprint rows** and **11 checklist
flips** in `CARDS.md`, with no unrelated drift.

## Batch gate

One consolidated queue-v110 gate on the frozen reviewed tree, covering all three families (11 cards),
with `-Side Rust -CardData -CardsXml build/campaign/source/cards-validation.xml`. Result recorded in
`status.tsv` and the run-115 handoff.
