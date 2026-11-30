# queue-v97 family 01 — one-shot "copy the next instant or sorcery this turn"

Three spells whose only typed payload is the shipped one-shot copy observer, plus the printed cost
variants that let each member carry a second typed entry.

## Delivery summary

| Item | Value |
|---|---|
| Family | 01-next-spell-copy |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Status | frozen for independent review, then the batch gate |
| Queue | `build/campaign/queue-v97/` |

## Cards

| Card | Oracle ID | Cost | Type | Rider |
|---|---|---|---|---|
| Doublecast | `946675f5-8998-4f1b-934b-85ffe6e2f002` | `{R}{R}` | Sorcery | none |
| Galvanic Iteration | `c51ed6e3-813b-49c4-b1de-7f92a77f8f6e` | `{U}{R}` | Instant | Flashback `{1}{U}{R}` |
| Teach by Example | `d85ba214-fa05-44ca-a7f9-ab2c5dc07962` | `{U/R}{U/R}` | Instant | none (hybrid cost) |

## Source and rulings

Exact pinned source JSON under
`build/campaign/queue-v97/families/01-next-spell-copy/source/`, joined by Oracle ID. Pinned rulings:
8 / 14 / 7 comments respectively, all cited one by one in each RON header with the CR clause that
carries them and whether the family's tests exercise or N/A that comment.

## The payload

`SpellEffectKind::CopyNextSpellThisTurn` is the shipped one-shot delayed-copy observer. It is
implemented in `tricerules-core/src/engine/delayed_copy.rs::register_next_spell_copy`, which builds a
`TriggerCondition::WheneverPlayerCastsSpell { filter: InstantOrSorcery }` observer restricted to the
spell's controller and stages a `CopyCapturedSpell { count: 1 }` delayed trigger. Pigment Wrangler
// Striking Palette is the shipped card that reaches this payload, through its prepared copy.

That makes the family a *parameter* family on one payload: the three cards differ only in printed
cost (two coloured, one coloured pair, two hybrid) and in whether a flashback line is printed.

## Copy-from definitions

| Card | Copy-from | Difference |
|---|---|---|
| Galvanic Iteration | `pigment_wrangler_striking_palette.ron` (Striking Palette face) + `scorching_missile.ron` | the payload as the whole spell; the printed `flashback_cost` field |
| Doublecast | the same payload with no second entry | none |
| Teach by Example | the same payload with a fully hybrid printed cost | `{U/R}` symbols, shipped on Abandon Attachments and Boros Recruit |

## Differences from the analogue

No new primitive and no new parameter value. `CopyNextSpellThisTurn` is the existing leaf; the
flashback field and hybrid `ManaCost` are existing typed values on shipped cards. `ManaCost::parse`
already accepts hybrid symbols in printed costs (Boros Recruit, Blade Historian) and in activation
costs (Cabaretti Initiate, Ashenmoor Gouger), and 43 shipped cards print an all-hybrid cost
(`Frostburn Weird`, `Eclipsed Kithkin`, `Boros Recruit` and the rest), so Teach by Example introduces
no new cost shape.

## Test evidence

`tricerules-core/tests/scenario/q97_batch_a.rs` — 9 tests:

| Test | What it proves |
|---|---|
| `..._canary_simplest_doublecast_copies_a_targetless_instant_once` | canary: exact `{R}{R}`, exactly one armed observer, a *targetless* instant resolves twice (the printed "not just one with targets" ruling), the caster's per-turn spell count rises by **one** across that double resolution (the printed "not 'cast'" ruling), the observer is consumed and the captured copy released |
| `..._canary_hardest_teach_by_example_pays_either_hybrid_half` | canary: both hybrid symbols paid with red alone, printed mana value stays 2 on the stack, one copy |
| `..._galvanic_iteration_prints_flashback_and_pays_the_alternative_cost` | printed `{1}{U}{R}` paid exactly, printed mana value stays 2, the card is exiled on the way out, and the flashback cast still arms the observer |
| `..._expires_at_cleanup_and_does_not_copy_next_turn` | the observer does not survive cleanup and copies nothing the following turn |
| `..._copies_keep_the_original_target_and_offer_retargeting` | the copy parks a target choice whose published candidate set is exactly the original's chosen target, and accepting it deals 3 + 3 to the same 8/8 while the opponent stays at 20 |
| `..._does_not_copy_an_opponents_spell` | the opponent's instant resolves once; the observer still waits for its controller's spell |
| `..._the_copy_keeps_the_copied_spells_x` | CR 707.2: copying `blaze` cast with X=2 leaves the copy's `chosen_x` at 2, so both deal 2; proven falsifiable by mutating the executor to `chosen_x: 0` |
| `..._the_copy_keeps_the_copied_spells_mode` | CR 707.2: copying `prismari_charm` in its damage mode carries exactly one mode, and the target takes damage from both |
| `..._leaves_opponent_zones_and_life_untouched` | privacy and scope |

`tricerules-cards/tests/q97_batch_a.rs` — 2 registry tests: identity, printed cost and printed mana
value, the absence of every other typed entry, exactly one `CopyNextSpellThisTurn`, and the pinned
fingerprint.

The Teach by Example review map claims Oracle line 1 (the hybrid reminder) at `/faces/0/mana_cost`
and line 2 (the whole rules text) at `/faces/0/spell_effect/0`. Ten shipped maps use that same
line-1 → `/faces/0/mana_cost` shape for a cost reminder, among them `gut_shot`, `mental_misstep`,
`dismember`, `marrow_shards` and `phyrexian_metamorph`.

## Mutation evidence

Four mutations were run and reverted:

1. Replacing `spell_effect: [CopyNextSpellThisTurn]` with `Draw(count: 0)` fails the canary.
2. Removing `flashback_cost` from Galvanic Iteration fails the flashback scenario.
3. Expecting the caster's spell count to rise by two (i.e. treating the copy as a cast) fails the
   canary, so the "not cast" claim is real evidence rather than an assertion that would pass either
   way.
4. Replacing `chosen_x: src.chosen_x` with `chosen_x: 0` in the copy executor fails the X scenario.

All four failures were the intended red, so none of the consequential assertions is vacuous.

## Round-2 correction note

Review rounds 1 and 2 both found that several of the intended corrections were written in the
disposition log but never applied to the reviewed bytes — a `claws_out` header, a `teach_by_example`
ruling disposition, a `galvanic_iteration` mana-value sentence and two review-map `covers` strings.
Round 3 (this state) applies them and re-verifies against the tree rather than against intent. A
stripped-comment diff of all eleven RONs against `snapshot-r1.tar` shows exactly one body difference,
an indentation-only change in `galvanic_iteration.ron`; no card's typed definition changed across any
round.

## Scope boundary

No shared test, no shared helper and no engine file changed. The only shared files touched are the
two test-registration files (`tests/suites/mechanic_registry.rs`, `tests/scenario.rs`), which take
one module line each.
