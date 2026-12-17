# q178-02-dies-token-creatures (7 cards)

## Selection

Queue-v178 family 2, seven cards. The stable typed shape is a one-line `WhenSelfDies` triggered
ability with a single `CreateTokens(token: <existing registered token>, count: 1)` effect:
Tukatongue Thallid, Deathbloom Thallid, Doomed Traveler, Doomed Dissenter, Discordant Piper,
Garrison Cat, and Hunted Witness. No new typed contract, engine, protobuf, relay or client
change; all token definitions already ship in `tricerules-cards/data/tokens/`.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v178/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v178/families/q178-02-dies-token-creatures/`. Pinned inputs:
bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Exact cards

| Oracle ID | Card | Mana | Type line | P/T | Oracle text | Token |
|---|---|---|---|---|---|---|
| c7dbd008-e941-497e-8305-80c53b1dffe2 | Tukatongue Thallid | {G} | Creature — Fungus | 1/1 | When this creature dies, create a 1/1 green Saproling creature token. | `saproling_g_1_1` |
| ce873790-de4d-4ba3-8023-c44306ba3ff8 | Deathbloom Thallid | {2}{B} | Creature — Fungus | 3/2 | When this creature dies, create a 1/1 green Saproling creature token. | `saproling_g_1_1` |
| a30907c0-fbde-4fd3-a8c7-f304305fcea7 | Doomed Traveler | {W} | Creature — Human Soldier | 1/1 | When this creature dies, create a 1/1 white Spirit creature token with flying. | `spirit_w_1_1_flying` |
| 11cb509d-21af-48f1-b355-135ebd3e4bd1 | Doomed Dissenter | {1}{B} | Creature — Human | 1/1 | When this creature dies, create a 2/2 black Zombie creature token. | `zombie_b_2_2` |
| bb0107f4-723a-4f2c-8e4b-237d5f668e3c | Discordant Piper | {1}{B} | Creature — Zombie Satyr | 2/1 | When this creature dies, create a 0/1 white Goat creature token. | `goat_w_0_1` |
| e7bc7c44-946c-4131-b764-add0c5f21020 | Garrison Cat | {W} | Creature — Cat | 1/1 | When this creature dies, create a 1/1 white Human Soldier creature token. | `human_soldier_w_1_1` |
| 1fde570c-aa96-45ca-a6be-f59c8e4f4b6a | Hunted Witness | {W} | Creature — Human | 1/1 | When this creature dies, create a 1/1 white Soldier creature token with lifelink. | `soldier_w_1_1_lifelink` |

Pinned ruling counts: all seven cards have zero pinned rulings. The oracle texts contain no
replacement, optional or hidden-information clauses; each token is a fixed public token.

## Rules and clauses

CR 603.6c/603.10a (a dies trigger triggers when the creature is put into a graveyard from the
battlefield and looks back in time), CR 111.1/111.10 (token creation and token characteristics),
CR 702.9a-b (flying on the Spirit token), CR 702.15a-b (lifelink on the Soldier token), CR
601.2f-h/608.2 (casting cost and resolution), CR 400.7 (the dying card becomes a new object in
its owner's graveyard), and CR 119.3/121.1 (no life or draw change from the trigger).

Every printed clause is **EXERCISED** by actual-card scenarios:

- All seven cast at their exact printed costs and printed bodies, die to Lightning Bolt, put
  exactly one token onto the battlefield under the dying creature's controller with the exact
  printed name, power/toughness, colors, types and keywords; the dying card reaches its
  owner's graveyard; hand/library/opponent hand and life totals are unchanged and no opposing
  token is created (`q178_dies_token_cards_cast_and_create_exact_tokens`).
- All seven reject an underfunded cast without spending mana or moving the card; casting Swords
  to Plowshares to exile the creature does not trigger the dies ability and creates no token
  (`q178_dies_token_cards_reject_underfunded_and_do_not_trigger_on_exile`).
- When a creature controlled by the opponent dies, the token enters under that creature's
  controller, not under the caster of the killing spell
  (`q178_dies_token_cards_credit_the_dying_creatures_controller`).
- Canaries: Tukatongue Thallid (simplest, Saproling) and Hunted Witness (hardest, lifelink
  Soldier) (`q178_canary_dies_simplest_tukatongue_thallid_makes_a_saproling`,
  `q178_canary_dies_hardest_hunted_witness_makes_a_lifelink_soldier`).

The dies trigger has no targets, so there is no stale-target or player-target path; the only
relevant timing boundary is the zone transition, proved by the no-trigger-on-exile test.

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Tukatongue Thallid | Filigree Crawler `WhenSelfDies -> CreateTokens` | Existing `saproling_g_1_1` token; `{G}` 1/1 |
| Deathbloom Thallid | Tukatongue Thallid / Filigree Crawler | Same Saproling token; `{2}{B}` 3/2 |
| Doomed Traveler | Tukatongue Thallid / Filigree Crawler | Existing `spirit_w_1_1_flying` token; `{W}` 1/1 |
| Doomed Dissenter | Tukatongue Thallid / Filigree Crawler | Existing `zombie_b_2_2` token; `{1}{B}` 1/1 |
| Discordant Piper | Tukatongue Thallid / Filigree Crawler | Existing `goat_w_0_1` token; `{1}{B}` 2/1 |
| Garrison Cat | Tukatongue Thallid / Filigree Crawler | Existing `human_soldier_w_1_1` token; `{W}` 1/1 |
| Hunted Witness | Tukatongue Thallid / Filigree Crawler | Existing `soldier_w_1_1_lifelink` token; `{W}` 1/1 |

All seven review maps cover line 1 with `/faces/0/triggered_abilities/0`, the trigger and
`CreateTokens` primitive references, the existing token id dependency, and executable
scenario/registry test references.

## Canaries and tests

- Simplest canary: **Tukatongue Thallid** (`q178_canary_dies_simplest_tukatongue_thallid_makes_a_saproling`).
- Hardest canary: **Hunted Witness** (`q178_canary_dies_hardest_hunted_witness_makes_a_lifelink_soldier`).
- Family tests: `q178_dies_token_cards_cast_and_create_exact_tokens`,
  `q178_dies_token_cards_reject_underfunded_and_do_not_trigger_on_exile`,
  `q178_dies_token_cards_credit_the_dying_creatures_controller`.
- Registry: `mechanic_registry::q178_batch_a::q178_batch_identity_matches_the_pinned_bulk`,
  `mechanic_registry::q178_batch_a::q178_dies_token_creatures_match_printed_shapes`,
  `mechanic_registry::q178_batch_a::q178_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence: canary red (`../../queue-v178/evidence/q178-red-canaries.log`, exit 101, all
six final canaries missing cards); simplest green 3/3
(`q178-green-simplest-canaries.log`, exit 0); hardest green 3/3
(`q178-green-hardest-canaries.log`, exit 0); focused scenario green 19/19
(`scenario-tests.log`, exit 0); focused registry green 5/5 (`registry-tests.log`, exit 0);
preparation (`evidence-preparation.log`, exit 0) with workspace formatting, canonical card IDs,
conformance, all 24 exact focused tests, authoring lint, 16 map checks and idempotent metadata
Refresh; metadata Refresh (`metadata-refresh.log`, exit 0) added 16 fingerprint rows and 16
checklist flips with only the expected count line change.

## Review

Round 1 independent read-only review of frozen bundle
`round1-review-bundle-q178-02-dies-token-creatures`, SHA-256
`40c10a0b805e357b06255302ec7fddc7c445d7a5e56e6f6e380cb2b86c35199b`: **approved for reviewed
semantics**, no blocking defects or missing required evidence. Accepted non-blocking nits:
map `semantic_fixtures[].covers` wording is shared across referenced scenario tests (all test
references are executable and collectively cover each clause); family record wording tightened
to list the asserted hand/library/opponent-hand/life invariants rather than claiming full
opponent-zone or bystander snapshots; the preflight note about the retained initial red log
does not affect the final frozen red log (all six final canaries). No delta review required.

## Batch gate

`verify-6df81560-a038-4df4-ad1b-a7489bdd6029` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q178-01-destroy-prevent-regeneration`..`q178-03-etb-minus-counters` (16 cards): Git
diff check, CardData Check and dependency boundary, every package format check, all-target
Clippy and the full Rust suite. **14,203 passed / 0 failed / 1 ignored across 21 suites** (the
14,179 q177 baseline plus 24 new q178 tests: 19 scenario, 5 registry). Logs:
`build/campaign/queue-v178/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-6df81560-a038-4df4-ad1b-a7489bdd6029/summary.json`. Product
commit `ffcc4e49bf519cf3d839ed1538ad40e8062bb533`; remote `origin/card-campaign` matched that
SHA after the push.

## Acceptance

Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity
surface changed beyond existing shared cast prompts and token zone events. MTG applicability:
all seven cards are Commander-legal, normal single-face printed cards; current CR citations
above govern their mechanics and Oracle text is the card-specific authority.
