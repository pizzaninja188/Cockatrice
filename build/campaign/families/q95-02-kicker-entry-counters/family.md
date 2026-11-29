# 02-kicker-entry-counters — kicker plus a kicked-only entry replacement

- Queue: `build/campaign/queue-v95` (ignored; this tracked record is the delivery evidence).
- Cards: 4.
- Band: multi-clause composition (3–5).
- Status: **delivered** (queue-v95 batch A).

## Typed shape and analogue

Two linked typed entries on the face:

1. `cast_cost_groups[(group_id: "kicker", options: [Mana(kind: Kicker, cost: <printed fee>)])]`
2. `static_abilities[(definition: EntersWithCounters { counter: PlusOnePlusOne, amount: 2,
   cast_cost_condition: Some((group_id: "kicker", option_id: "kicker")) })]`

**Gnarlid Colony is the exact analogue** — the only previously shipped card with this pair. `Blink of
an Eye`, `Burst Lightning`, `Cinder Strike`, `Into the Roil`, `Roil Eruption`, `Whoosh!`, `Aang's
Journey`, `Eject the Warp Core` and `Final Flourish` are the other kicker carriers; `Everflowing
Chalice` uses `Multikicker`; `Cinder Strike` and `Wild Unraveling` use the object-paid option forms.
Nothing new is needed: this family is a new `cost` value and a new printed line per card.

| Card | Oracle ID | Cost | Kicker | Keyword | Body | Kicked body |
|---|---|---|---|---|---|---|
| Academy Drake | `65f3ebeb-1ca5-4923-b681-032579991c8a` | `{2}{U}` | `{4}` | Flying | 2/2 | 4/4 |
| Shalai's Acolyte | `53ec394a-5aaa-4d83-82ec-f00e99902c0d` | `{4}{W}` | `{1}{G}` | Flying | 3/4 | 5/6 |
| Stronghold Confessor | `e7c200a9-4793-44c8-ba8d-6298dc83bbac` | `{B}` | `{3}` | Menace | 1/1 | 3/3 |
| Ghastly Gloomhunter | `70ab65ff-724f-4126-b472-97fa03ca3a34` | `{1}{B}` | `{3}{B}` | Flying, lifelink | 1/1 | 3/3 |

## Exact Oracle text (pinned bulk)

- Academy Drake — `Kicker {4} (You may pay an additional {4} as you cast this spell.)` / `Flying` /
  `If this creature was kicked, it enters with two +1/+1 counters on it.`
- Shalai's Acolyte — `Kicker {1}{G} (...)` / `Flying` / `If this creature was kicked, ...`
- Stronghold Confessor — `Kicker {3} (...)` / `Menace (...)` / `If this creature was kicked, ...`
- Ghastly Gloomhunter — `Kicker {3}{B} (...)` / `Flying, lifelink` / `If this creature was kicked, ...`

All four are Commander-legal, normal layout, single-face, uniquely named in both pins, identical on
the `prepare.py` identity tuple in both pins, present in
`build/campaign/source/cards-validation.xml`, absent from the live registry, review maps and
`partial-cards.tsv`, unchecked in `CARDS.md` at admission (the refresh flips all four to `[x]`), and
absent from `blocked.tsv` and `queue-exclusions.txt`. See
`build/campaign/queue-v95/revalidation.tsv`.

## Presentation and the id-shape trap

Each card presents exactly two Oracle lines from typed entries — line 1 (the kicker reminder line)
from the cast-cost group, line 3 (the kicked-counter clause) from the static ability. Line 2 is the
printed keyword line and is carried by `face.keywords`, not by an `OracleLines` selection, which is
exactly how Gnarlid Colony does it. `q95_kicker_cards_present_every_oracle_line_exactly_once` pins
this so a side cannot silently slide onto the keyword line or be duplicated.

**`Shalai's Acolyte` is the id-shape trap.** `slugify` removes the apostrophe only, so the id is
`shalais_acolyte`, not `shalai_s_acolyte` — unlike e.g. `Chandra's Embercat`, whose face id *is*
`chandra_s_embercat`. Both forms exist in the corpus; the id must equal `slugify(name)` because the
generator derives the `include_str!` path from it. The file stem is the same `shalais_acolyte`.

## Pinned rulings

Six per card, all 2024-11-08, one shared kicker cycle:

1. *"If a spell's kicker cost was paid, the spell is 'kicked.'"*
2. *"The kicker ability doesn't let you pay a kicker cost more than once."*
3. *"If you put a permanent with a kicker ability onto the battlefield without casting it, you can't
   kick it."*
4. *"If you copy a kicked spell on the stack, the copy is also kicked. If the copied spell is a
   permanent spell, the token the copy of that spell becomes when it enters is also kicked."*
5. *"If a card or token enters as a copy of a permanent, the new permanent isn't kicked, even if the
   original was."*
6. *"To determine a spell's total cost, start with the mana cost (or an alternative cost ...), add
   any cost increases (such as kicker), then apply any cost reductions. The spell's mana value
   remains unchanged."*

Ruling 3 is the one the engine path must not violate and is what the unpayable-kicker test asserts
from the other side: no announcement means no counters. Rulings 4 and 5 constrain the copy path,
which this family does not touch (N/A: no copy effect is admitted here, and the linked condition
reads the committed cast receipt, so a copied spell's receipt is the copy's own).

## Rules evidence

CR 702.33a-e (kicker is an optional additional cost announced as the spell is cast; the spell is
kicked iff that cost was paid), CR 601.2b/f-h (announcing and paying an additional cost), CR 614.1c
and 614.12 (the entry replacement modifies the proposed entry event), CR 122.1a and 122.6 (counters
on entering), CR 702.9a-b (flying), CR 702.15 (lifelink) and CR 702.111 (menace).

## Copy-from and differences

Copy `gnarlid_colony` for the pair. Differences: four different base costs, four different kicker
fees — two **generic-only** (`{4}` on Academy Drake, `{3}` on Stronghold Confessor), one colored
(`{3}{B}` on Ghastly Gloomhunter) and one a green symbol on a white card (`{1}{G}` on Shalai's
Acolyte, the case a color-inferring implementation would get wrong), two bodies at 1/1 and one at 3/4, and four
different keyword riders — one of which is a *compound* printed line (`Flying, lifelink`), so
Ghastly Gloomhunter carries two `Keyword` entries from one Oracle line.

Ghastly Gloomhunter's kicker fee is `{3}{B}` on a `{1}{B}` body: the same color, no inference
involved. Shalai's Acolyte is the one that would break a color-inferred implementation.

## Semantic evidence

- `scenario q95_batch_a::q95_kicker_canary_simplest_academy_drake_enters_with_two_counters_only_when_kicked`
- `scenario q95_batch_a::q95_kicker_canary_hardest_shalais_acolyte_charges_its_green_fee_on_a_white_body`
- `scenario q95_batch_a::q95_kicker_cards_take_exactly_two_extra_for_the_same_two_counters`
- `scenario q95_batch_a::q95_kicker_cards_reject_the_kicker_fee_when_it_cannot_be_paid`
- `scenario q95_batch_a::q95_kicker_cards_leave_opponents_untouched`
- `mechanic_registry::q95_batch_a::q95_kicker_cards_map_kicker_and_the_linked_entry_replacement`
- `mechanic_registry::q95_batch_a::q95_kicker_cards_present_every_oracle_line_exactly_once`
- `mechanic_registry::q95_batch_a::q95_batch_fingerprints_match_the_pinned_oracle_text`

## Canaries

- Simplest: **Academy Drake** — one colored pip, one keyword, no ruling subtlety. The canary runs
  both branches in one test: unkicked it must have zero counters and a 2/2 body with flying; kicked
  it must have exactly two counters and a 4/4 body, with exactly one cast-cost receipt on the stack
  in the kicked branch and none in the unkicked one.
- Hardest: **Shalai's Acolyte** — a green kicker fee on a white card, the largest printed body, and
  the only one whose id could plausibly be mis-derived from the apostrophe. Asserts the exact
  7-mana total, the two counters, and the derived 5/6 body.

## Red/green

- Red: one retained red — with `brine_giant.ron` removed, the shared loop fails on
  `missing brine_giant` (`build/verification-logs/red-q95-registry.log`), showing it executes every
  card. The pre-refresh `missing fingerprint row` red was observed and fixed during authoring but
  not separately logged.
- Green: `mechanic_registry` 6/6 and `scenario` 16/16, `cargo clippy --all-targets -- -D warnings`
  and `cargo fmt --all -- --check` both clean. Logs: `build/verification-logs/red-q95-registry.log`,
  `green-q95-registry.log`, `green-q95-scenario.log`, `clippy-q95.log`, `fmt-q95.log`.

An earlier focused red was a real defect in my own test: I asserted `hand.len() == 1` after a
rejected cast, but the shuffled opener leaves seven cards. The test now snapshots the pre-cast hand,
pool and battlefield and asserts they are unchanged — a stronger assertion that does not depend on
the opener.

## Review

Three independent read-only rounds for the batch (see
`build/campaign/queue-v95/review-rounds.md`). This family's verdicts: round 1 **CHANGES REQUIRED**
(2 blocking, both evidence defects on Brine Giant), round 2 **APPROVE**, round 3 not requested because
the remaining findings were evidence/CR/wording only.

Accepted corrections from review (no further round, per policy):

- Brine Giant's mana-value expectation was tautological (it read the printed cost back out of the
  RON). It now reads the **stack spell's** derived characteristics and asserts 7 while only 5 mana
  was paid; mutating the expectation to 5 fails, so it discriminates.
- `CR 500.4` → `CR 500.5` for the mana-pool rule; `CR 502.2` → `CR 502.3` for the untap action.
- The untap test now loops all three cards instead of only Undersea Invader, so every map's fixture
  reference is genuinely exercised.
- Family records reworded from "two retained reds" to one retained red plus one observed-but-unlogged
  red, which is what the evidence shows.
- `review-brief.md` now names both rounds' manifests; `selection.md`'s Spire Golem comparison and the
  "four Golems" claim were corrected.

Accepted nits left as-is: the `fmt-q95.log` is empty (clean `--check` output) and `clippy-q95.log`
records no command line; the final gate re-covers both. `fields[3]` in the fingerprint row is
unchecked because it duplicates the name already asserted at `fields[1]`. The r1 and r2 pre-fix bytes
are not snapshotted, so their manifests cannot be re-verified against disk; both digests are
preserved in `review-rounds.md`.
