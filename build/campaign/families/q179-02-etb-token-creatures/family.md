# q179-02-etb-token-creatures (4 cards)

## Selection

Queue-v179 family 2, four cards. The stable typed shape is a one-line
`WhenSelfEntersBattlefield` trigger with a single
`CreateTokens(token: <existing token>, count: 1)` effect for one printed token. No new typed
contract, engine, protobuf, relay or client change.

Cards: Elturgard Ranger; Ferocious Pup; Valorous Steed; Gallant Cavalry.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v179/revalidation.tsv` (all `PASS`; zero pinned rulings for each). Exact source JSON
and empty pinned-ruling snapshots live under
`build/campaign/queue-v179/families/q179-02-etb-token-creatures/`. Pinned inputs: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Exact cards

| Oracle ID | Card | Mana | Type line | P/T | Oracle text | Pinned rulings |
|---|---|---|---|---|---|---|
| 27083627-a5d0-4fc6-9e66-fa44803ef080 | Elturgard Ranger | {4}{G} | Creature — Human Elf Ranger | 4/1 | Reach / When this creature enters, create a 2/2 green Wolf creature token. | none |
| a1112750-8d38-49e0-ab1c-77110b2bbc4d | Ferocious Pup | {2}{G} | Creature — Wolf | 0/1 | When this creature enters, create a 2/2 green Wolf creature token. | none |
| 4b5f30a6-b0fb-4dcb-85d5-1db1bba73737 | Valorous Steed | {4}{W} | Creature — Unicorn | 3/3 | Vigilance / When this creature enters, create a 2/2 white Knight creature token with vigilance. | none |
| b500c460-2814-47a4-b307-17ca519f3565 | Gallant Cavalry | {3}{W} | Creature — Human Knight | 2/2 | Vigilance / When this creature enters, create a 2/2 white Knight creature token with vigilance. | none |

## Rules and clauses

CR 603.6a (enters-the-battlefield trigger), 111.1/111.10 (creating tokens under the controller),
111.4 (token characteristics), 702.17 (Reach), 702.20 (Vigilance), 119.3 and 121.1 (no life or
draw change) and 110.1 (permanents entering untapped). All four cards have no pinned
card-specific ruling; the pinned bulk is the exact Oracle authority.

Every printed clause is **EXERCISED** by actual-card scenarios:

- All four cast at their exact printed costs, keep their printed bodies and keywords (Reach on
  Elturgard Ranger, Vigilance on Valorous Steed and Gallant Cavalry, none on Ferocious Pup),
  and create exactly one token `wolf_g_2_2` (Elturgard Ranger, Ferocious Pup: 2/2 green Wolf) or
  `knight_w_2_2_vigilance` (Valorous Steed, Gallant Cavalry: 2/2 white Knight with vigilance)
  under the controller, untapped, with the exact name/types/colors/P-T/keywords; no opponent
  token appears, hand/library/opponent hand/opponent library/life totals stay unchanged
  (`q179_etb_token_cards_cast_at_exact_costs_and_create_exact_tokens`).
- All four reject an underfunded cast atomically without spending mana, moving the card, or
  creating any token (`q179_etb_token_cards_reject_underfunded_casts_without_creating_tokens`).
- Canaries: Ferocious Pup (simplest) and Valorous Steed (hardest, Vigilance plus vigilant
  Knight) (`q179_canary_etb_token_simplest_ferocious_pup_creates_wolf`,
  `q179_canary_etb_token_hardest_valorous_steed_creates_vigilant_knight`).

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Elturgard Ranger | Ferocious Pup / Bestial Menace `CreateTokens(wolf_g_2_2)`; Reach cards | `WhenSelfEntersBattlefield`, Reach, printed 4G 4/1 Human Elf Ranger |
| Ferocious Pup | Bestial Menace `CreateTokens(wolf_g_2_2)` + Hopeful Vigil entry trigger | No keyword, printed 2G 0/1 Wolf |
| Valorous Steed | Hopeful Vigil `CreateTokens(knight_w_2_2_vigilance)` | Printed 4W 3/3 Unicorn, Vigilance |
| Gallant Cavalry | Valorous Steed | Printed 3W 2/2 Human Knight, Vigilance |

All review maps cover the printed keyword/trigger lines with `/faces/0/keywords`,
`/faces/0/triggered_abilities/0`, `/faces/0/triggered_abilities/0/effect/0`, the
`CreateTokens`/`TriggerCondition::WhenSelfEntersBattlefield`/keyword primitive references, token
IDs, and executable scenario/registry test references.

## Canaries and tests

- Simplest canary: **Ferocious Pup**
  (`q179_canary_etb_token_simplest_ferocious_pup_creates_wolf`).
- Hardest canary: **Valorous Steed**
  (`q179_canary_etb_token_hardest_valorous_steed_creates_vigilant_knight`).
- Family tests: `q179_etb_token_cards_cast_at_exact_costs_and_create_exact_tokens`,
  `q179_etb_token_cards_reject_underfunded_casts_without_creating_tokens`.
- Registry: `mechanic_registry::q179_batch_a::q179_batch_identity_matches_the_pinned_bulk`,
  `mechanic_registry::q179_batch_a::q179_etb_token_creatures_match_printed_shapes`,
  `mechanic_registry::q179_batch_a::q179_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence: canary red (`../../queue-v179/evidence/q179-red-canaries.log`, exit 101, all
six final canaries failed with MissingCard before definitions); simplest green
(`q179-green-simplest-2.log`, exit 0, 1/1); hardest green (`q179-green-hardest-2.log`, exit 0,
1/1); all six canaries green (`q179-green-canaries.log`, exit 0, 6/6); focused scenario green
(`scenario-tests.log`, exit 0, 20/20 across the three families); focused registry green
(`registry-tests.log`, exit 0, 5/5); preparation (`evidence-preparation.log`, exit 0) with
workspace formatting, canonical card IDs, conformance, all 25 exact focused tests, authoring
lint with `-D warnings`, 14 direct-RON review maps, and idempotent metadata Refresh; metadata
Refresh (`metadata-refresh.log`, exit 0) added 14 fingerprint rows and 14 checklist flips with
no unrelated fingerprint, fragment, exception or checklist drift. `git diff --check` PASS at
freeze; independent review and the combined batch gate are pending at freeze time.

## Presentation, privacy and acceptance

All line mappings are in the review maps; each printed keyword/ability maps to its typed field
and line. Token creation emits the standard public token-entry event and uses existing token
display entries (`wolf_g_2_2`, `knight_w_2_2_vigilance`); no hidden-information, privacy,
interactive or physical-identity surface changed. Manual/GUI acceptance is **N/A** beyond
existing shared token-entry presentation. MTG applicability: all four cards are Commander-legal,
normal single-face printed cards; current CR citations above govern their mechanics and Oracle
text is the card-specific authority.

## Review

Round 1 independent read-only review of frozen bundle
`round1-review-bundle-q179-02-etb-token-creatures`, SHA-256
`d81bd9924338c7b4bf45c4c4d620c260d248aa48fef940b45398294052e2aa67`: **approved for reviewed
semantics**, no blocking defects or missing evidence. Accepted non-blocking nit: canary
`semantic_fixtures[*].covers` strings repeat family-test boilerplate while the referenced family
tests actually assert those behaviors; actual coverage is complete, so no delta review or map
change was needed.

## Batch gate

`verify-58d6f524-7877-4221-a5c8-7bb08a6dbb10` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q179-01-dies-mill`..`q179-03-named-self-search` (14 cards): Git diff check, CardData
Check and dependency boundary, every package format check, all-target Clippy and the full Rust
suite. **14,228 passed / 0 failed / 1 ignored across 21 suites** (the 14,203 q178 baseline plus
25 new q179 tests: 20 scenario, 5 registry). Logs:
`build/campaign/queue-v179/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-58d6f524-7877-4221-a5c8-7bb08a6dbb10/summary.json`. Product
commit `9d55a9db51214002c89b63b60bce8f7500aa2cd8`; remote `origin/card-campaign` matched that
SHA after the push.
