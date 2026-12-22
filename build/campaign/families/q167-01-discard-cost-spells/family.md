# q167-01-discard-cost-spells (3 cards)

## Selection

Queue-v167 family 1, three cards. The stable typed shape is a flat mandatory discard additional
cost (`additional_costs: [DiscardCard]`) paid while casting, with either a vanilla creature body
(Mardu Outrider) or a two-card draw followed by Amass Zombies 1 (Honor the God-Pharaoh) or one
1/1 white Human Soldier token (Quarrel's End). Shipped analogues: Electric Revelation / Thrill of
Possibility's flat `DiscardCard`, Divination's `Draw(count: 2)`, Callous Dismissal / Relentless
Advance's `Amass(subtype: Zombie, ...)`, and Daysquad Marshal's `human_soldier_w_1_1` token. No
new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v167/revalidation.tsv` (all `PASS`). Mardu Outrider was a strict-ready scan row;
Honor the God-Pharaoh and Quarrel's End were near-miss rows whose sole unmatched printed line is an
existing primitive combination over the shipped `Draw` / `Amass` / `CreateTokens` vocabulary.

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 9bc5ed59-ae13-40df-94b9-c56c32673857 | Mardu Outrider | {1}{B}{B} | Creature — Orc Warrior | 5/5 | As an additional cost to cast this spell, discard a card. |
| 5ce7780d-8a32-44c2-b779-aae732f5b05d | Honor the God-Pharaoh | {2}{R} | Sorcery | | As an additional cost to cast this spell, discard a card. / Draw two cards. Amass Zombies 1. |
| fc46649d-9d84-4082-9d2d-fbb7ce91c6a4 | Quarrel's End | {2}{R} | Sorcery | | As an additional cost to cast this spell, discard a card. / Draw two cards and create a 1/1 white Human Soldier creature token. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v167/families/q167-01-discard-cost-spells/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Mardu Outrider 0, Honor the God-Pharaoh 7, Quarrel's End 0.

## Rulings and rules

Governing CR concepts: CR 118.8 and 601.2b/601.2f-h (additional cost paid while casting; one
mandatory card), CR 701.16 (discard), CR 121.1 (draw), CR 111.1/111.10 (token creation),
CR 608.2c (printed instruction order), CR 701.47a-b (amass Zombies) and CR 122.1 (counters).

- **Honor the God-Pharaoh 2019-05-03**: "You must discard exactly one card to cast Honor the God-Pharaoh; you can't cast it without discarding a card, and you can't discard additional cards."
  **EXERCISED** by `q167_canary_hardest_honor_the_god_pharaoh_discards_draws_two_and_amasses` and
  `q167_discard_cost_cards_require_exactly_one_other_card` (missing and duplicate selections
  rejected, self-discard rejected, no mana or state committed).
- **Honor the God-Pharaoh 2023-06-16**: amass Zombies creates a 0/0 black Zombie Army token if
  needed, chooses one Army you control, puts one +1/+1 counter on it, and adds Zombie if it isn't
  already one; multiple Armies require the controller's choice; only controlled Armies are
  candidates. **EXERCISED** by the Honor canary (no Army creates the token with exactly one
  +1/+1 counter) and `q167_honor_the_god_pharaoh_amasses_existing_and_multiple_armies` (public
  choice among two controlled Armies, stale choice rejected, chosen Goblin Army gains one counter
  and Zombie, unchosen and opponent Armies unchanged, no new token). The 2023-06-16 errata wording
  and "amassed Army" term add no behavior beyond the shipped amass primitive; the token's printed
  base 0/0 plus one counter yields the asserted 1/1 black Zombie Army body.
- **Mardu Outrider**: no pinned ruling. Its mandatory discard cost and 5/5 body are **EXERCISED**
  by `q167_canary_simplest_mardu_outrider_discards_to_cast_five_five` and the cohort cost test.
- **Quarrel's End**: no pinned ruling. Its mandatory discard, draw two and one white 1/1 Human
  Soldier token are **EXERCISED** by `q167_quarrels_end_draws_two_and_creates_one_soldier` and the
  cohort cost test.

## The stable typed shape

1. **Mardu Outrider**: one flat `additional_costs: [DiscardCard]`; no spell effect, targeting,
   keyword or ability; `{1}{B}{B}` 5/5 Orc Warrior.
2. **Honor the God-Pharaoh**: the same flat `DiscardCard` cost; ordered `spell_effect` list
   `[Draw(who: Controller, count: 2), Amass(subtype: Zombie, count: 1)]`; no targets.
3. **Quarrel's End**: the same flat `DiscardCard` cost; ordered `spell_effect` list
   `[Draw(who: Controller, count: 2), CreateTokens(token: "human_soldier_w_1_1", count: 1, who: Controller)]`;
   no targets.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Mardu Outrider | Electric Revelation (flat `DiscardCard`) | creature spell at `{1}{B}{B}` with printed 5/5 Orc Warrior body; no draw or flashback |
| Honor the God-Pharaoh | Electric Revelation + Callous Dismissal `Amass` + Divination `Draw` | sorcery at `{2}{R}`; draw then amass Zombies 1; 7 pinned rulings |
| Quarrel's End | Electric Revelation + Divination + Daysquad Marshal token | sorcery at `{2}{R}`; draw two then create one `human_soldier_w_1_1` token |

## Canaries and tests

- Simplest canary: **Mardu Outrider** — mandatory discard paid before resolution, exact
  `{1}{B}{B}`, resolves as a 5/5 black Orc Warrior.
- Hardest canary: **Honor the God-Pharaoh** — mandatory discard, exact `{2}{R}`, exact two-card
  draw, amass Zombies 1 with one black 1/1 Zombie Army token.
- Remaining card: **Quarrel's End** — mandatory discard, exact draw two and one white 1/1 Human
  Soldier token, no unrelated token; cohort also covers mandatory/duplicate/self-discard and
  multiple existing Armies.
- `scenario q167_batch_a::q167_canary_simplest_mardu_outrider_discards_to_cast_five_five`
- `scenario q167_batch_a::q167_canary_hardest_honor_the_god_pharaoh_discards_draws_two_and_amasses`
- `scenario q167_batch_a::q167_discard_cost_cards_require_exactly_one_other_card`
- `scenario q167_batch_a::q167_honor_the_god_pharaoh_amasses_existing_and_multiple_armies`
- `scenario q167_batch_a::q167_quarrels_end_draws_two_and_creates_one_soldier`
- `mechanic_registry::q167_batch_a::q167_discard_cost_spells_match_printed_shape`
- `mechanic_registry::q167_batch_a::q167_batch_identities_match_the_pinned_bulk`
- `mechanic_registry::q167_batch_a::q167_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Simplest canaries red 0/3 (`q167-red-simplest-canaries.log`), then green 3/3
  (`q167-green-simplest-canaries.log`; an initial green attempt with an underfunded Mardu mana
  fixture is retained as `q167-green-simplest-canaries-attempt1.log`).
- Hardest canaries red 0/3 (`q167-red-hardest-canaries.log`), then green 3/3
  (`q167-green-hardest-canaries.log`).
- Remaining increment red (`q167-red-remaining.log`) then final dense scenario suite green
  **16/16** (`q167-green-scenario.log`); registry **5/5** (`q167-green-registry.log`).
- Metadata Refresh once (`metadata-refresh.log`): 11 fingerprint rows and 11 checklist flips
  (6,839 -> 6,850); no unrelated fingerprint, fragment or checklist drift.
- Preparation (`evidence-preparation.log`): PASS across all workspace formatting checks,
  canonical card IDs, card conformance baseline, all 21 exact focused tests, authoring lint with
  `-D warnings`, and 4,467 direct-RON review maps with executable test references; presentation
  audit PASS `problems: 0` (`presentation-audit.log`) and `git diff --check` PASS.

## Presentation, privacy, targets and choices

Mardu Outrider maps line 1 to the flat additional-cost list. Honor the God-Pharaoh maps line 1 to
the discards and line 2 to `Draw` + `Amass`; the amass choice among multiple controlled Armies is a
public battlefield choice (no hidden information), while the discarded card is a normal public
graveyard move. Quarrel's End maps line 1 to the discard and line 2 to `Draw` + `CreateTokens`;
the declared token dependency is `human_soldier_w_1_1`. No hidden-information, network or client
surface changed; manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 118.8, 601.2b, 601.2f-h, 701.16, 121.1, 111.1,
111.10, 608.2c, 701.47a-b and 122.1. No production engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q167-01-discard-cost-spells`, SHA-256
`137fd8183ebe7b6c63cd1d9253d387c389b3885ad9cb7e1b78095b21f3560e84`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nits
(deferred): optional direct ETB observation of the amass token entering as 0/0 before receiving
counters relies on the already-reviewed shipped amass primitive; the self-discard rejection branch
does not re-assert `command_index` unchanged; scenario tests do not separately assert created
tokens are untapped (`CreateTokens` default `tapped: false`). No card definition or required
evidence changed after review.

Batch gate `verify-92106ef4-44b8-458a-a9d7-2ef3c22e7d90` PASS exit 0 via `build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering `q167-01-discard-cost-spells`..`q167-03-top-of-library-spells` (11 cards): CardData, the dependency boundary, every package format check, all-target Clippy and the full Rust suite. **13,938 passed / 0 failed / 1 ignored across 21 suites** (the 13,917 baseline plus 21 new q167 tests: 16 scenario, 5 registry). No production engine, protobuf, relay or client change. Product commit `654cec128`; remote `origin/card-campaign` matched `654cec12871a32dab7d73e32e1eee6b3b8f7de11` after the push (the delivery-record commit follows on the same branch). Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity surface changed.
