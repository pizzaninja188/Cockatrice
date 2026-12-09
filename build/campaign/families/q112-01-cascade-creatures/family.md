# queue-v112 family 01 — cascade creatures

Four creatures whose shared typed entry is the printed `Cascade` **spell** keyword, each with only
additional printed battlefield keywords and no separate spell payload.

## Delivery summary

| Item | Value |
|---|---|
| Family | 01-cascade-creatures |
| Cards | 4 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v112/` |
| Batch | queue-v112, one consolidated gate covering families 01–03 (10 cards) |
| Status | **verified** — round 1 + delta round 2 evidence fixes accepted, batch gate exit 0 |

## Cards

| Card | Oracle ID | Cost | Type | P/T | Printed keywords |
|---|---|---|---|---|---|
| Bloodbraid Elf | `3f0c9466-5ab9-4205-a84f-b4b27b5a678e` | `{2}{R}{G}` | Creature — Elf Berserker | 3/2 | Haste; Cascade |
| Boarding Party | `ef69ce86-48ae-4d90-8e29-051583671321` | `{5}{R}` | Creature — Human Pirate | 6/3 | Haste; Cascade |
| Annoyed Altisaur | `a8135179-51ef-454e-98ff-69137440339f` | `{5}{G}{G}` | Creature — Dinosaur | 6/5 | Reach, trample; Cascade |
| Heralds of Tzeentch | `c4ecfc13-a335-42bb-92db-133998b2af5d` | `{4}{U}` | Creature — Demon | 3/3 | Flying; Cascade |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v112/families/01-cascade-creatures/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **9 / 9 / 9 / 9**.

The three 2021-06-18 cards carry the same shared nine cascade rulings; Heralds of Tzeentch labels
its eight shared rulings 2022-10-07 and its ninth is the set-specific note about two new cards that
grant cascade to the next spell. Dispositions:

| Ruling | Disposition |
|---|---|
| Cascade triggers on cast and resolves before the spell | **EXERCISED** by `q112_cascade_canary_simplest_bloodbraid_elf` — the trigger is found on the stack |
| You must exile; only casting the last card is optional | **EXERCISED** by `q112_cascade_hardest_annoyed_altisaur` — the offer is declined and the passed land plus the found card are bottomed |
| You exile the cards face up | **N/A in this family's scenarios** — the tests read zone membership and library order, not the face-up flag; the shared cascade path's `CardsRevealed` event and public exile zone are exercised by `q41_static_keyword_batch` and `q98_batch_b` |
| A spell's mana value is determined only by its mana cost | **EXERCISED** — every member's trigger asserts its printed mana value (4, 6, 7, 5) |
| The cascaded spell must also have lesser mana value | **PARTIAL** — the stop-at-first-cheaper-nonland half is exercised by `q112_cascade_hardest_annoyed_altisaur`, and the found cheaper creature is cast for free by `q112_cascade_heralds_accepts_the_free_cast`; the face-mana-value equality half for Adventures/MDFCs is covered by the shared q41/q98 cascade evidence |
| Cascade triggers even if the spell is countered | **N/A** — no scenario counters a family member |
| `{X}` cards are cast with X = 0 | **N/A** — no `{X}` card is in any library window |
| No alternative costs when casting without paying | **N/A** — the accepted free cast is a normal creature with no alternative cost |
| Split-card mana value is the sum of both halves | **N/A** — no split card is in any library window |
| Two new cards give the next spell cascade (Heralds only) | **N/A** — no family card grants cascade to another spell |

## The stable typed shape

`CardFace::spell_keywords: [Cascade]` plus exactly the printed battlefield keywords: Haste, Haste,
Reach + Trample, Flying. Cascade is a `SpellKeyword`, not a `Keyword`; a card that put it in
`keywords` fails to parse. `q112_cascade_maps_definitions` asserts both the `spell_keywords` presence
and the exact `keywords` set, with no spell effect, static, triggered or activated ability.

Cascade ships in `spell_keywords` on Enlisted Wurm, Shardless Agent, Kathari Remnant, Maelstrom
Colossus and the queue-v107 cascade spells.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Bloodbraid Elf | Enlisted Wurm (cascade creature) + Boggart Ram-Gang (Haste) | Four-mana 3/2; no payload | `q112_cascade_canary_simplest_bloodbraid_elf`, `q112_cascade_each_member_enters_with_printed_body_and_keywords` |
| Boarding Party | Enlisted Wurm + Haste | Six-mana 6/3 | `q112_cascade_each_member_enters_with_printed_body_and_keywords` |
| Annoyed Altisaur | Enlisted Wurm + Colossadactyl (Reach + Trample) | Seven-mana 6/5; hardest cascade bound | `q112_cascade_hardest_annoyed_altisaur`, `…each_member_enters…` |
| Heralds of Tzeentch | Enlisted Wurm + Silver Raven (Flying) | Five-mana 3/3; free-cast acceptance | `q112_cascade_heralds_accepts_the_free_cast`, `…each_member_enters…` |

Reused evidence: the queue-v107 cascade family owns the shared cast-trigger path;
`q41_static_keyword_batch` owns the accepted free cast, the no-mana-paid assertion, the
first-cheaper-nonland stop and the public `CardsRevealed` event; `q98_batch_b` owns the public exile
zone. This family adds each actual creature's cast, trigger bound, body and keywords.

Gaps: no new typed contract; no engine, protobuf, relay or client file changed.

## Canaries and ordering

- Simplest: **Bloodbraid Elf** — two keyword lines, four mana, a single cheaper card and the decline path.
- Hardest: **Annoyed Altisaur** — three printed keywords, a seven-mana bound, and the exile walk that must pass a land and stop at the first cheaper nonland.

## Intended red, then green

- **Red on the final frozen bytes** with all ten queue-v112 RONs absent:
  `build/campaign/queue-v112/evidence/red-scenario-all-ron-absent.log` — **13 of 13** scenarios
  failed, exit **101**; `red-registry-all-ron-absent.log` — **5 of 5** registry tests failed, exit
  **101**. No vacuous pass: the fingerprint guard now requires live registration before reading its row.
- **Green on the same bytes:** `green-scenario.log` (13 passed, exit **0**) and
  `green-registry.log` (5 passed, exit **0**). The ten RONs were restored byte-identically between
  the red and green runs (md5 compared).

## Probes run

Each probe was applied, observed with a targeted Cargo run for the intended failure, then restored
byte-identically with md5 compared.

| Probe | Observed red |
|---|---|
| Bloodbraid Elf `spell_keywords: [Cascade] → []` | `q112_cascade_canary_simplest_bloodbraid_elf` failed on "Cascade trigger on the stack" (`probe-cascade.log`) |

## Tests

- `tricerules-core/tests/scenario/q112_batch_a.rs` — 13 actual-card scenarios across the batch:
  four cascade, five aura and four team-haste scenarios.
- `tricerules-cards/tests/q112_batch_a.rs` — 5 registry tests.
- Registered in `tricerules-core/tests/scenario.rs` and
  `tricerules-cards/tests/suites/mechanic_registry.rs`.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Bloodbraid Elf | 2 | `/faces/0/keywords/0`, `/faces/0/spell_keywords/0` |
| Boarding Party | 2 | `/faces/0/keywords/0`, `/faces/0/spell_keywords/0` |
| Annoyed Altisaur | 2 | `/faces/0/keywords`, `/faces/0/spell_keywords/0` |
| Heralds of Tzeentch | 2 | `/faces/0/keywords/0`, `/faces/0/spell_keywords/0` |

No `Fallback` and no fragment selector. The fingerprint guard pins the normalized Oracle text.

## Fingerprints

The ten queue-v112 cards were added by one refresh
(`build/verification-logs/card-data-4d47c547-8867-44dd-8e56-570deaf84939/`): **10 new fingerprint
rows** and **10 checklist flips** in `CARDS.md`, with no unrelated drift.

## Review

- **Round 1** (frozen `review-bundle-r1`, bundle `bb0bc769…82d8`): **CHANGES REQUIRED**. All five
  findings were evidence/map/record defects, not card semantics: the Annoyed Altisaur map called the
  bound eight-mana; the Boarding Party map cited a test that never instantiated the card; the four
  maps overclaimed what the maps-definitions test checks; the lesser-mana-value ruling was marked
  fully exercised; and the face-up N/A reason misattributed the public-exile evidence. All were
  corrected, and the identity test is now cited by every map.
- **Round 2 delta** (frozen `review-bundle-r2`, bundle `761a2306…c188`): the five fixes verified, but
  one further wording contradiction remained in the ruling-inventory sentence (Heralds has eight
  shared rulings plus the set-specific note, not nine shared). This is an evidence/attribution-only
  defect, accepted and corrected without a third round per the batch review policy. The q107
  attribution was narrowed at the same time. No card semantics or test expectations changed.
- `check-card-evidence.ps1` passed on 3,837 direct-RON maps and their executable test references.

## Batch gate

`build/campaign/run-final-gate.sh` (`scripts/verify.ps1 -Side Rust -CardData -CardsXml
build/campaign/source/cards-validation.xml`) ran **once for the whole queue-v112 batch** on the
final reviewed bytes:

- Gate `verify-9038c47a-ec4a-42ef-912f-d688a7fa2b65`, **Status Pass, ExitCode 0**.
- Batch `queue-v112` consolidated: this family plus the other two queue-v112 families, 10 cards.
- Verification environment, `git diff --check`, CardData, the card-data dependency boundary, five
  package format checks, `cargo clippy --all-targets -- -D warnings` and the full Rust suite.
- **12,777 tests passed, 0 failed**, including all 18 `q112_batch_a` test names (13 scenario tests
  and 5 registry tests).
- `scripts/check-card-evidence.ps1` also passed: 3,837 direct-RON review maps and their executable
  test references.
- Product commit `c1bb6a38a`; remote `c1bb6a38a41bf0e7b43f3b206276894f5298535b`.
- No engine, protobuf, relay or client file changed.
