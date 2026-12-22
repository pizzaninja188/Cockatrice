# q159-01-beast-token-spells (3 cards)

## Selection

Queue-v159 family 1. The stable typed shape is one `CreateTokens(token: "beast_g_4_4", count: 1)`
spell effect plus a face-level `flashback_cost` or `SpellKeyword::Storm`. The family is the exact
three-card one-missing-clause group `create a #/# green beast creature token.` from the
queue-v159 near-miss scan. Shipped analogues: Moan of the Unhallowed and Folk Medicine for the
face-level flashback field, Empty the Warrens and Astral Steel for Storm, and From Beyond / Beast
Within for registered-token creation. The pinned 4/4 green Beast token is a new data-only
`TokenDefinition` matching the existing `beast_g_3_3.ron` and `elephant_g_5_5.ron` shape; no
engine, schema, protobuf, relay or client file changed.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps, `CARDS.md`,
`queue-exclusions.txt` and `blocked.tsv`; see `../../queue-v159/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 3f5acd90-199c-4ed3-9c8a-eeac4670d876 | Beast Attack | {2}{G}{G}{G} | Instant | Create a 4/4 green Beast creature token. / Flashback {2}{G}{G}{G} |
| d3e1848a-c236-4352-a7be-b0b4699af968 | Hunting Pack | {5}{G}{G} | Instant | Create a 4/4 green Beast creature token. / Storm |
| f05d5632-0a82-45bf-b66e-22cf4080ed5e | Shadowbeast Sighting | {3}{G} | Sorcery | Create a 4/4 green Beast creature token. / Flashback {6}{G} |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v159/families/q159-01-beast-token-spells/`, copied from the pinned bulk
`1cee09ee…` and pinned rulings `84f4c793…`. Pinned ruling counts: **6 / 4 / 6**.

## Rulings

Beast Attack (six 2021-03-19 rulings) and Shadowbeast Sighting (six 2025-06-06 rulings) share the
flashback disposition:

- Cast using flashback pays the alternative cost, then exiles the card instead of changing zones;
  the card cannot be recast after exile. **Exercised** by the normal and flashback casts of both
  cards, the recast rejection, and Beast Attack's exact mana-pool assertions (Shadowbeast Sighting
  pays its printed alternative cost through the cast path without a separate pool-total assertion).
- The spell's mana value is determined only by its mana cost, no matter the total cost paid.
  **Exercised** by the on-stack `mana_value_on_stack` assertions (5 for Beast Attack, 4 for
  Shadowbeast Sighting) and exact alternative-cost payment.
- The flashback cast must still follow timing restrictions/permissions. **Exercised** in the
  chosen main-phase cast windows for the instant and sorcery; no off-turn cast is permitted by the
  fixture, and no other timing permission exists on these cards.
- Flashback can also be cast if the card was put into the graveyard without being cast, and a card
  put there during your turn can be cast before other actions. **N/A**: both fixtures cast the card
  normally first; no discard/mill or pre-resolution flashback fixture is needed for the printed
  effects.
- Flashback-as-alternative-cost and copy/name/exile-other branches are **N/A**: no fixture copies
  these spells or exiles them by another effect.

Hunting Pack (four 2022-12-08 storm rulings):

- Storm copies are put directly on the stack and are not cast. **Exercised** by the
  `turn_history.current.spells_cast` assertion (2, not 3) and the two-token count with one earlier
  spell; zero earlier spells creates exactly one token.
- A copy can be countered individually and the storm triggered ability can itself be countered.
  **N/A**: no counter or storm-trigger-counter fixture; the shared storm primitive regression covers
  the copy/counter behavior, and this card's clause is the shipped Storm keyword.
- Spells cast from other zones and countered spells are counted by storm. **N/A**: the fixture
  uses one ordinary Divination cast before Hunting Pack; storm semantics come from the shared
  shipped primitive, not a card-specific rule.

## The stable typed shape

1. `spell_effect` is exactly one `CreateTokens(token: "beast_g_4_4", count: 1)` instruction.
2. Beast Attack and Shadowbeast Sighting carry the printed face-level `flashback_cost`; Hunting
   Pack carries `spell_keywords: [Storm]` and no flashback.
3. The registered token definition `data/tokens/beast_g_4_4.ron` has name `Beast`, face id `beast`,
   types `Creature`/`Beast`, color Green, power/toughness 4/4, and no abilities.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Beast Attack | Moan of the Unhallowed flashback + From Beyond token creation | instant; flashback cost equals printed `{2}{G}{G}{G}`; creates one 4/4 green Beast |
| Hunting Pack | Empty the Warrens Storm + token creation | instant; 7 mana; creates one 4/4 green Beast per resolved copy |
| Shadowbeast Sighting | Moan of the Unhallowed flashback + token creation | sorcery; `{3}{G}` / flashback `{6}{G}`; creates one 4/4 green Beast |

## Canaries and tests

- Simplest canary: **Shadowbeast Sighting** — the normal and flashback casts each make exactly one
  4/4 green Beast token for the caster, preserve the printed mana value, and exile the card after
  flashback.
- Hardest canary: **Hunting Pack** — zero earlier spells creates one Beast; one earlier Divination
  creates two Beasts through the Storm copy while the copy is not cast.
- Remaining card: **Beast Attack** — both casts create one Beast each, preserve printed mana value
  5, pay the exact alternative cost, and exile after flashback.
- `scenario q159_batch_a::q159_canary_simplest_shadowbeast_sighting_creates_beast_and_flashbacks`
- `scenario q159_batch_a::q159_canary_hardest_hunting_pack_storm_copies_the_token_effect`
- `scenario q159_batch_a::q159_beast_attack_creates_beast_on_normal_and_flashback_casts`
- `mechanic_registry::q159_batch_a::q159_beast_cards_match_token_and_flashback_or_storm`
- `mechanic_registry::q159_batch_a::q159_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary increments: simplest canaries red 0/3 (`q159-red-simplest-canaries.log`) then green 3/3
  (`q159-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q159-red-hardest-canaries.log`) then green 3/3 (`q159-green-hardest-canaries.log`).
- Final-byte intentional red with all nine card definitions and the token definition absent:
  `../../queue-v159/evidence/q159-red-scenario.log` (**0/12**) and `q159-red-registry.log`
  (**1/4**: the three definition-reading tests fail while the fingerprint table test passes).
- Focused green on the restored definitions: scenario **12/12**
  (`q159-green-scenario.log`) and registry **4/4** (`q159-green-registry.log`).
- Metadata Refresh `card-data-b2893716-cc2b-40c4-ba60-62ef03b58682` added the three family
  fingerprint rows and checklist flips (part of the shared nine-card batch refresh, 6,749 → 6,758);
  no unrelated drift. `update-card-data.ps1 -Mode Check` PASS in
  `card-data-156f7b46-2c87-4029-90bc-ab2bf14b53fb`.
- Presentation audit `presentation-audit --check` PASS; formatting PASS for `tricerules-core`
  (4 targets) and `tricerules-cards` (9 targets); Clippy with `-D warnings` PASS; `git diff --check`
  PASS.

## Presentation note

The new data-only token definition `beast_g_4_4.ron` gives the engine the exact `Beast` identity,
4/4 green characteristics and token dependency. The repository does not own the client's external
Magic-Token database; token artwork/display is the standard 4/4 green Beast entry. Manual token-art
display confirmation is deferred to the user; rules identity, token creation and characteristics
are covered by the automated scenarios. No other interactive, networking, privacy or
physical-identity surface changed.

## MTG applicability

CR 111.1/111.4 (creating a token with the printed characteristics), 601.2b/h (alternative and total
costs), 702.34a-d (flashback), 702.40a (Storm copies) and 608.2 (resolution). All three are
Commander-legal normal single-face cards. No engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q159-01-beast-token-spells`, SHA-256
`41575b6c8a967ae6caaa10f67623a8325112e0d2720129cb37091d5b597f5ac7`): **APPROVED for reviewed
semantics**, no blocking correctness defects and no missing required evidence. Accepted
non-blocking nits (no semantic or test-expectation change; no delta review required): the
Shadowbeast Sighting canary does not separately assert its mana pool empties (family wording
narrowed to match), the mana-value assertions read the registered face rather than an independent
stack query, the token registry test does not separately assert empty static/evasion fields, and
the preflight Clippy log is zero-byte because Clippy ran quiet (the batch gate reruns Clippy with
full logs). Attribution-only RON comments and family-record wording were corrected clerically
after round 1; product semantics, tests and expected values did not change.

Batch gate `verify-1a6e9e2f-f0ca-4ab6-8659-0ef388038fb6` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined gate covering
`q159-01-beast-token-spells`..`q159-03-artifact-enters-pump` (9 cards): CardData, dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **13,756 passed /
0 failed / 1 ignored across 21 suites** (the 13,740 baseline plus the 16 new q159 tests). No proto,
relay or client change. Product commit `10372d088119d1df7d5d3eddcb138d0f8ef687f9`; remote
`origin/card-campaign` matched that SHA. Manual/GUI rules acceptance is **N/A**: no interactive,
networking, privacy or physical-identity surface changed; manual token-art display confirmation
for the new data-only 4/4 green Beast token remains deferred to the user (external Magic-Token
database is outside this repository).
