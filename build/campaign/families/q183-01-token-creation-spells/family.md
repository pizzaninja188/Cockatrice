# q183-01-token-creation-spells (5 cards)

## Selection

Queue-v183 family 1, five cards whose stable typed shape is one face-level
`spell_effect: [CreateTokens(...)]` producing existing registry tokens, with printed Convoke on
March and Triplicate and no abilities. This is the simple single-primitive cohort 3–10 band.

Cards: March of the Multitudes; Triplicate Spirits; Spectral Procession; Goblin Offensive;
Secure the Wastes.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v183/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v183/families/q183-01-token-creation-spells/`. Pinned inputs:
bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f6256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text | Pinned rulings |
|---|---|---|---|---|---|
| 0c26ab0d-80f6-4e5b-9d0e-af17c1519583 | March of the Multitudes | {X}{G}{W}{W} | Instant | Convoke / Create X 1/1 white Soldier creature tokens with lifelink. | 7 (2024-01-12) |
| 48090c64-f41a-447b-ad7a-54e3194f759b | Triplicate Spirits | {4}{W}{W} | Sorcery | Convoke / Create three 1/1 white Spirit creature tokens with flying. | 6 (2024-01-12) |
| 376271a6-80f0-47a6-990a-5ec5517aae42 | Spectral Procession | {2/W}{2/W}{2/W} | Sorcery | Create three 1/1 white Spirit creature tokens with flying. | 4 (2008-05-01) |
| 25cb5c86-83cd-4a06-b0d1-a0f6fc9158a6 | Goblin Offensive | {X}{1}{R}{R} | Sorcery | Create X 1/1 red Goblin creature tokens. | 1 (2022-06-10) |
| b2347910-d6c6-4681-8316-7ef27056485c | Secure the Wastes | {X}{W} | Instant | Create X 1/1 white Warrior creature tokens. | none |

## Rules and clauses

CR 107.3a-b (choose X as cast), 107.4e (monocolored hybrid `{2/W}` is `{2}` or `{W}`), 111.1 and
111.10 (token creation), 202.2/202.3 (colors and mana value), 601.2f (total cost then convoke),
702.51a-c (convoke taps one generic or one mana of a tapped creature's color; summoning-sick
creatures may pay; multicolor choice; convoke never changes mana cost/value), 608.2 (resolve in
order) and 514.2 (cleanup). Every printed clause is **EXERCISED**:

- **Token creation and exact token bodies (all five):**
  `q183_token_creation_cards_cast_at_exact_costs_and_create_exact_tokens` casts each card at its
  exact printed cost and asserts controller, untapped entry, exact token count, name, types,
  colors, 1/1 body, printed keywords (lifelink Soldiers, flying Spirits), opponent token absence
  and stack/zone cleanliness. Registry test `q183_token_creation_spells_match_printed_shapes`
  pins each `CreateTokens` token id, count (`3` or X), controller recipient and untapped entry;
  `q183_batch_identity_matches_the_pinned_bulk` pins costs, colors, color identities, mana values
  and Convoke keywords.
- **Spectral Procession hybrid cost:** `q183_canary_token_creation_simplest_spectral_procession`
  pays three white mana and asserts white color and mana value 6 on the stack plus three flying
  Spirits; `q183_spectral_procession_accepts_every_printed_hybrid_payment_choice` exercises all
  four printed splits `{W}{W}{W}`, `{W}{2}{2}`, `{2}{W}{W}` and `{2}{2}{2}` and asserts white
  color and mana value 6 on the stack for every split.
- **March of the Multitudes Convoke + X:** `q183_canary_token_creation_hardest_march_of_the_multitudes`
  announces X=2, convokes two summoning-sick creatures as generic contributions, pays `{G}{W}{W}`,
  checks the stack chosen X and tapped outlets, and creates two 1/1 white Soldiers with lifelink.
- **Convoking colored pips and multicolor choice (March and Triplicate):**
  `q183_march_and_triplicate_convoke_colored_pips_and_multicolor_choice` casts March at X=0 with
  three zero-mana colored contributions (green, white, and a W/U multicolor creature chosen as
  white), casts March at X=1 with four contributions including the multicolor creature choosing
  generic, and rejects six generic contributions against Triplicate's white pips without tapping
  any outlet.
- **X=0 and underfunded paths:** `q183_token_creation_cards_create_no_tokens_for_x_zero` checks
  March, Goblin Offensive and Secure the Wastes with X=0 (printed colored mana still paid, zero
  tokens); `q183_token_creation_cards_reject_underfunded_casts_atomically` checks all five cards
  (including Convoke underfunding for March and Triplicate), atomic rejection, unchanged mana,
  card stays in hand, no tap, no tokens.
- **Shared Convoke rulings:** tapping summoning-sick creatures is EXERCISED in the canary and cast
  test; multicolor `{1}`-or-color choice is EXERCISED above; X choice before convoke payment is
  EXERCISED by March; tapping an attacking/blocking creature without removing it from combat is
  the shared engine contract exercised by the shipped q98 Stoke the Flames blocker-convoke
  scenario (`q98_any_target_damage_stoke_the_flames_convokes_a_blocker_in_combat`); mana-ability
  timing before convoke is **NOT EXERCISED by this family**: the shared engine guard in
  `tricerules-core/src/engine/payment/convoke.rs` requires an untapped creature at commit, the
  shipped `issue_494_damage_mana.rs` holds a cast open across a mana-ability activation (the same
  disposition as q107/q98), and no family member adds a mana ability; alternative-cost
  combination is **N/A** (no family member has an alternative cost).

## Pinned rulings disposition

- **March of the Multitudes (7, 2024-01-12):** total-cost-before-convoke and unchanged mana
  cost/value -> EXERCISED by the exact X/payment canary, Triplicate's stack mana value 6 assertion
  and Spectral's stack mana value 6 across all four payment splits; multicolor `{1}`-or-color ->
  EXERCISED by the two-cast multicolor scenario; summoning-sick outlet -> EXERCISED by canary and
  cast test; choose-X-first with Convoke -> EXERCISED by canary X=2 and scenario X=0/X=1;
  attacking/blocking tap does not stop combat -> shared q98 blocker-convoke scenario (shared
  Convoke path); mana ability timing -> NOT EXERCISED by this family (shared engine guard in
  `payment/convoke.rs` requires an untapped creature at commit; `issue_494_damage_mana.rs` holds
  a cast open across a mana-ability activation; no family member adds a mana ability); Convoke is
  not an alternative cost -> N/A (no alternative cost).
- **Triplicate Spirits (6, 2024-01-12):** shared six Convoke rulings dispositioned as above;
  mana-value 6 stack assertion is in the cast table; summoning-sick outlets are in the cast
  table; generic contributions cannot pay the white pips is EXERCISED by the mismatch scenario.
- **Spectral Procession (4, 2008-05-01):** printed colors white regardless of payment, mana
  value 6, every `{2/W}` chosen independently, and generic cost reduction only when generic was
  chosen -> first three EXERCISED by canary/hybrid scenario and registry identity; cost-reduction
  clause is **N/A** because no family effect reduces costs.
- **Goblin Offensive (1, 2022-06-10):** tokens are 1/1 red with creature type Goblin (the pinned
  ruling literally calls them "Goblin Token"; the shared registry token `goblin_r_1_1` has engine
  display name "Goblin", consistent with shipped Dragon Fodder/Empty the Warrens definitions and
  q43 tests) -> EXERCISED by the cast table asserting the shared token's name/type/color/body and
  controller.
- **Secure the Wastes:** no pinned rulings.

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| March of the Multitudes | Transcendent Message `keywords: [Convoke]` + Doomed Traveler `CreateTokens` | `{X}{G}{W}{W}` Instant, X lifelink Soldier tokens (`soldier_w_1_1_lifelink`) |
| Triplicate Spirits | Meditation Puzzle Convoke + Doomed Traveler spirit token | `{4}{W}{W}` Sorcery, fixed three flying Spirits |
| Spectral Procession | Doomed Traveler spirit token + monocolored hybrid cost parser | `{2/W}{2/W}{2/W}` Sorcery, fixed three flying Spirits |
| Goblin Offensive | Dragon Fodder goblin token | `{X}{1}{R}{R}` Sorcery, X goblin tokens |
| Secure the Wastes | Take Up Arms warrior token | `{X}{W}` Instant, X warrior tokens |

No card has activated, triggered, static or spell program/static abilities; the face roster is
one `CreateTokens` effect plus printed Convoke where applicable.

## Canaries and tests

- Simplest canary: **Spectral Procession**
  (`q183_canary_token_creation_simplest_spectral_procession`).
- Hardest canary: **March of the Multitudes**
  (`q183_canary_token_creation_hardest_march_of_the_multitudes`).
- Family tests: `q183_token_creation_cards_cast_at_exact_costs_and_create_exact_tokens`,
  `q183_spectral_procession_accepts_every_printed_hybrid_payment_choice`,
  `q183_march_and_triplicate_convoke_colored_pips_and_multicolor_choice`,
  `q183_token_creation_cards_create_no_tokens_for_x_zero`,
  `q183_token_creation_cards_reject_underfunded_casts_atomically`.
- Registry tests: `q183_batch_identity_matches_the_pinned_bulk`,
  `q183_token_creation_spells_match_printed_shapes`,
  `q183_cards_fingerprint_match_pinned_oracle_text`.

## Focused evidence

- Canary red (`../../queue-v183/evidence/q183-red-canaries.log`, exit 101): all six batch
  simplest/hardest canaries failed with `MissingCard` before definitions existed (0 passed / 6
  failed).
- Canary green (`../../queue-v183/evidence/q183-green-canaries.log`, exit 0): 6/6 passed.
  Individual simplest logs `q183-green-simplest-1..3.log` (each 1 passed) and hardest logs
  `q183-green-hardest-1..3.log` (each 1 passed).
- Focused scenario green (`../../queue-v183/evidence/scenario-tests.log`, exit 0): 22/22 actual-card
  scenarios across the batch. Focused registry green
  (`../../queue-v183/evidence/registry-tests.log`, exit 0): 5/5.
- Preparation (`../../queue-v183/evidence/evidence-preparation.log`, exit 0): workspace formatting
  checks, canonical card IDs, card conformance, all 27 exact focused tests, authoring lint with
  `-D warnings`, 13 direct-RON review maps with executable test references, and idempotent metadata
  Refresh. Earlier format-failed attempt is retained locally (not bundled) as `evidence-preparation-attempt1.log`/`.exit`.
- Metadata Refresh (`../../queue-v183/evidence/metadata-refresh.log`, exit 0): 13 fingerprint rows,
  13 checklist flips and generated implemented-count update; no unrelated fingerprint, fragment,
  exception or checklist drift.

## Presentation, privacy, targets and choices

All printed source line mappings are in each direct-RON map (`spans` over raw Oracle lines,
including reminder lines where printed; `tokens` lists the exact token dependency:
`soldier_w_1_1_lifelink`, `spirit_w_1_1_flying`, `goblin_r_1_1`, `warrior_w_1_1`). Token creation is
untargeted; board visibility is public; no private zone or hidden choice is introduced. No new
interactive, networking, privacy or physical-identity surface exists beyond existing shared
mana/casting/token-entry display; manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face spells. No production engine, protobuf, relay or client change.
All mechanics reuse existing typed `CreateTokens`, `Convoke`, `Amount::X`, token registry entries
and hybrid/convoke payment paths.

## Review and gate

Round 1 independent review of frozen bundle `round1-review-bundle-q183-01-token-creation-spells`
(manifest `bundle_sha256` `db35f5fde7a98d925432809d894c0974c23d51ba197c68c2c6c8827dc499b7cd`):
**changes required** — add the missing `{2}{W}{W}` Spectral split and stack color/MV assertions
for every split; correct the shared Convoke mana-ability-timing disposition to cite the engine
guard; tighten map/canary/fixture wording and Goblin token-name wording. All findings were fixed
in tests, maps, generator and records; focused tests and preparation rerun; round 2 delta review approved and combined batch gate green (below).

Round 2 delta review of delta bundle `round2-delta-review-bundle-q183-01-token-creation-spells`, SHA-256
`951e806fd88104f71a238f1033faafd0a48f78e4cb354ab537896ccb32f2de5c`: **approved for
reviewed semantics**, no blocking defects or missing evidence. Accepted non-blocking nits
recorded without another review: family record wording about the unbundled failed preparation
attempt was clarified, and the delta-scope note that shared-file hunks also cover families 02/03
was recorded; no semantic change.

`verify-b85e15df-eaca-4963-8f5b-b8fabaf36c04` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q183-01-token-creation-spells`..`q183-03-threaten-riders` (13 cards): Git diff check,
CardData Check and dependency boundary, every package format check, all-target Clippy and the
full Rust suite. **14,346 passed / 0 failed / 1 ignored across 21 suites** (the 14,319 q182
baseline plus 27 new q183 tests: 22 scenario, 5 registry). Logs:
`build/campaign/queue-v183/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-b85e15df-eaca-4963-8f5b-b8fabaf36c04/summary.json`. Product
commit `f353921631fe2a7bcfbfe2a7467e1bf66b1596db`; remote `origin/card-campaign` matched that
SHA after the push.
