# q166-01-land-mana-permanents (3 cards)

## Selection

Queue-v166 family 1, three cards. The stable typed shape is land/mana permanents whose
printed clauses combine mana production with a rider: a land that enters tapped and taps for
two colorless mana plus a mandatory enter bounce (Guildless Commons), a land that enters tapped
and taps for one of three printed colors (Savage Lands), and a creature that grants each land its
controller controls a tap ability for one mana of any color (Joiner Adept). Shipped analogues:
Azorius Chancery's enter-bounce program, Hedron Archive's `{C}{C}` output, Obelisk of Jund's
three-color tap output, and Chromatic Lantern's scoped land-ability grant. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v166/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| ee723c7c-ec9f-4ffb-8f36-cd7637eb1fae | Guildless Commons | | Land | | This land enters tapped. / When this land enters, return a land you control to its owner's hand. / {T}: Add {C}{C}. |
| a3292406-3f49-42d6-a547-e43dd5797f84 | Savage Lands | | Land | | This land enters tapped. / {T}: Add {B}, {R}, or {G}. |
| 139b098c-d4be-4dca-9bde-9eb8ea97c7bf | Joiner Adept | {1}{G} | Creature — Elf Druid | 2/1 | Lands you control have "{T}: Add one mana of any color." |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v166/families/q166-01-land-mana-permanents/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Guildless Commons 1, Savage Lands 0, Joiner Adept 1 (2 total).

## Rulings and rules

Governing CR concepts: CR 614.1d/614.12 (enters tapped), CR 603.6a (enter trigger), CR 115.1d and
608.2c-d (resolution-time land choice, not targeting), CR 401.4/400.7 (returned card is a new
object), CR 605.1a/605.3b (mana abilities use no stack), CR 106.1a-b (mana colors), CR 611.3b/613.1f
(granted abilities), CR 109.5 ("you" is controller) and CR 903.4 (identity).

- **Guildless Commons 2020-11-10**: it returns itself if you control no other lands or if you
  choose it. **EXERCISED** by
  `q166_canary_hardest_guildless_commons_bounces_a_land_then_taps_for_two_colorless` both with an
  owned forest (candidate list includes the forest and Commons, excludes the opponent's land) and
  with no other land (self-return).
- **Joiner Adept 2004-12-01**: each land you control gets this ability. **EXERCISED** by
  `q166_joiner_adept_grants_each_controlled_land_all_five_mana_options`: two controlled lands
  receive all five single-color options, the opponent's land and a nonland artifact do not, native
  Forest mana remains available, and the grant disappears with Joiner Adept.
- **Savage Lands**: no pinned ruling. Its enters-tapped replacement, tapped activation rejection,
  untap, and each printed B/R/G option with exact one-mana pool and no stack use are **EXERCISED**
  by `q166_canary_simplest_savage_lands_enters_tapped_and_taps_for_each_printed_color`.

## The stable typed shape

1. **Guildless Commons**: `EntersTapped(affected: Self_)`; a `WhenSelfEntersBattlefield`
   `CardProgram` choosing one `Land` you control and returning `PreviousEffectObject` to its
   owner's hand; one `{T}` activated ability producing `ProduceMana(options: [(c: 2)])`.
2. **Savage Lands**: `EntersTapped(affected: Self_)`; one `{T}` activated ability producing
   `ProduceMana(options: [(b: 1), (r: 1), (g: 1)])`.
3. **Joiner Adept**: one `GrantActivatedAbilityToPermanents` filtered to `AnyPermanent`,
   `controller: You`, `permanent_types: [Land]`, granting a nested `{T}` ability producing the five
   single-color options `(w:1)..(g:1)`.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Guildless Commons | Azorius Chancery + Hedron Archive | land mana is `{C}{C}`; bounce target is any land you control; enters-tapped static and mana cost-less land face |
| Savage Lands | Obelisk of Jund + Azorius Chancery static | land face, enters tapped, B/R/G printed option order |
| Joiner Adept | Chromatic Lantern land grant | only the land grant, no own mana ability; Elf Druid 2/1 at {1}{G} |

## Canaries and tests

- Simplest canary: **Savage Lands** — enters tapped, untaps, taps for each printed option, rejects
  a tapped activation.
- Hardest canary: **Guildless Commons** — mandatory enter bounce with candidate scope and
  self-return ruling, then two colorless mana after untapping.
- Remaining card: **Joiner Adept** — cast, printed body, scoped five-option grant, native ability
  preservation, opponent/nonland exclusion, grant loss.
- `scenario q166_batch_a::q166_canary_simplest_savage_lands_enters_tapped_and_taps_for_each_printed_color`
- `scenario q166_batch_a::q166_canary_hardest_guildless_commons_bounces_a_land_then_taps_for_two_colorless`
- `scenario q166_batch_a::q166_joiner_adept_grants_each_controlled_land_all_five_mana_options`
- `mechanic_registry::q166_batch_a::q166_land_mana_permanents_match_printed_shape`
- `mechanic_registry::q166_batch_a::q166_batch_identities_match_the_pinned_bulk`
- `mechanic_registry::q166_batch_a::q166_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary increments: simplest canaries red 0/3 (`q166-red-simplest-canaries.log`) then green 3/3
  (`q166-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q166-red-hardest-canaries.log`) then green 3/3 (`q166-green-hardest-canaries.log`).
- Remaining six-card increment red log `q166-red-remaining.log`; final-byte dense scenario file
  green **23/23** (`q166-green-scenario.log`); registry **5/5**
  (`q166-green-registry.log`).
- Metadata Refresh (`metadata-refresh.log`; repeat inside `evidence-preparation.log`): 12
  fingerprint rows, one quoted-fragment row for Joiner Adept, and 12 checklist flips
  (6,827 -> 6,839); no unrelated drift.
- Preparation (`evidence-preparation.log`): formatting all packages, canonical IDs, conformance
  baseline, all 28 exact focused tests, authoring lint with `-D warnings`, and 4,456 direct-RON
  review maps with executable references PASS.

## Presentation, privacy, targets and choices

Guildless Commons maps lines 1-3 to the enters-tapped static, enter-trigger program and mana
ability; the returned land is chosen from public battlefield state during resolution, never
targeted and not hidden information. Savage Lands maps lines 1-2 to the static and activated mana
ability. Joiner Adept maps line 1 to the static grant; the quoted granted mana ability is the sole
presentation fragment row. No hidden-information, network or client surface changed; manual/GUI
acceptance is **N/A**: only existing land-entry, mana-ability and grant surfaces are reused.

## MTG applicability

Commander-legal normal single-face cards. CR 614.1d/614.12, 603.6a, 115.1d, 608.2c-d, 401.4/400.7,
605.1a/605.3b, 106.1a-b, 611.3b/613.1f, 109.5 and 903.4. No production engine, protobuf, relay or
client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q166-01-land-mana-permanents`, SHA-256
`e3033c03b91612aff8ead03d808bea27c72f10c9b49cacdf9c5f4747aa9e672c`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nits
(deferred): option to add deep program primitive references to the Guildless Commons map, a direct
tapped-activation/chooser-actor assertion for Guildless Commons, wording of the "nonbasic/other
land" assertion message while exercising the basic Island, and optional explicit `may == false` /
nested quoted-fragment registry assertions. No card definition or required evidence changed after
review.

Batch gate `verify-055af513-f263-4dcf-bc47-2e7093dc90ce` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q166-01-land-mana-permanents`..`q166-03-single-target-removal` (12 cards): CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.
**13,917 passed / 0 failed / 1 ignored across 21 suites** (the 13,889 baseline plus 28 new q166
tests: 23 scenario, 5 registry). No production engine, protobuf, relay or client change.
Product commits `fa5f61328` (card definitions/tests/metadata) and `f61ebf02b` (test-only removal
of the obsolete negative assertion in the existing Arena registry test, which had asserted that
the now-reviewed Magus of the Arena reuse witness was not admitted); remote `origin/card-campaign`
matched `f61ebf02b4a32f8d5cee4d06b952f0f29e65c753` after the push (the delivery-record commit
follows on the same branch). Manual/GUI acceptance is **N/A**: no interactive, networking,
privacy or physical-identity surface changed.
