# q171-02-powerstone-etb-tokens (3 cards)

## Selection

Queue-v171 family 2, three cards. The stable typed shape is one `WhenSelfEntersBattlefield`
triggered ability with `SpellEffectKind::CreateTokens(token: "powerstone", count: 1, tapped:
true)` plus the printed card characteristics/keywords: Flash and Flying (Koilos Roc), artifact
creature 2/3 (Stone Retrieval Unit), and 3/2 Human Scout (Argothian Opportunist). The only new
data is the data-only `TokenDefinition` `data/tokens/powerstone.ron`, using existing typed
`ActivatedAbilityDef` / `ProduceMana` / `ManaSpendingRestriction` fields and the registered token
namespace; no production Rust, engine, protobuf, relay or client change. Shipped analogues:
Long-Bodied Grey Dog's tapped-token ETB trigger and Hydraulic Helper's artifact-spell-or-
nonspell-cost mana restriction. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v171/revalidation.tsv` (all `PASS`). The preliminary staging token draft omitted the
Powerstone subtype; the pinned 2022-10-14 ruling explicitly gives each Powerstone token the
artifact subtype "Powerstone", so the reviewed token definition uses `types: ["Artifact",
"Powerstone"]`.

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 0956c0f5-ff1d-43d5-88de-4c2d603cf798 | Koilos Roc | {4}{U} | Creature — Bird | 3/3 | Flash / Flying / When this creature enters, create a tapped Powerstone token. |
| 31d9a771-09ae-4cd4-bd19-6012f839a9e8 | Stone Retrieval Unit | {4} | Artifact Creature — Construct | 2/3 | When this creature enters, create a tapped Powerstone token. |
| cc9d3868-9814-4506-80b3-660bc462ff98 | Argothian Opportunist | {2}{G} | Creature — Human Scout | 3/2 | When this creature enters, create a tapped Powerstone token. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v171/families/q171-02-powerstone-etb-tokens/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Koilos Roc 3, Stone Retrieval Unit 3, Argothian Opportunist 3 (all 2022-10-14).

## Rulings and rules

Governing CR concepts: CR 603.6a (enters-the-battlefield trigger), CR 111.1 (token creation), CR
111.10 (predefined token characteristics), CR 106.6 (restricted mana: the {C} added by the token
cannot be spent to cast a nonartifact spell but may pay every nonspell cost, including activated
abilities, special actions and Ward), CR 702.8a (Flash), CR 702.9a-b (Flying) and CR 118.3 (tap
cost is part of the mana ability). No card-specific target or player choice exists.

All three pinned 2022-10-14 Powerstone rulings are shared by the family's token definition:

- "Powerstone tokens are a kind of predefined token. Each one has the artifact subtype
  'Powerstone' and the ability '{T}: Add {C}. This mana can't be spent to cast a nonartifact
  spell.'" **EXERCISED** by the registered token definition (`types: ["Artifact", "Powerstone"]`)
  and by the hardest canary's restricted-mana artifact spell, nonartifact spell rejection and
  nonartifact activated ability payment; registry tests assert the subtype and restriction.
- "Although all the cards in The Brothers' War that create Powerstone tokens create a tapped
  Powerstone token, entering the battlefield tapped isn't part of the token's definition. Notably,
  if you create a token that is a copy of a Powerstone token, the token copy won't enter the
  battlefield tapped." **EXERCISED** for the creating side by all three actual-card ETB scenarios
  (exactly one tapped token) and by the registry shape/definition check (the token definition has
  no `EntersTapped` static; `tapped: true` is on `CreateTokens`). The copy-token branch is **N/A**
  for these cards: none creates or copies a token as a copy; the shared token-copy contract owns
  copied-token entry status.
- "You can use the {C} added by a Powerstone token on anything that isn't a nonartifact spell.
  This includes paying costs to activate abilities of both artifact and nonartifact permanents,
  paying ward costs, and so on." **EXERCISED** by `q171_canary_hardest_koilos_roc_powerstone_and_
  restricted_mana`: the restricted {C} casts an artifact spell (`Bonesplitter`) and pays the
  {1}{G} cost of a nonartifact creature's activated ability (`Basking Rootwalla`), while a
  nonartifact creature spell (`Grizzly Bears`) rejects the same contribution atomically. Ward
  payment is the same shared `all_nonspell_costs` contract exercised by Hydraulic Helper's
  reviewed tests; no card-specific Ward fixture is needed.

Card-specific clauses are all **EXERCISED**:

- Koilos Roc casts for `{4}{U}`, is 3/3 with Flash and Flying, creates one tapped Powerstone for
  its controller and none for opponents; the token's restricted mana behavior is exercised end to
  end.
- Stone Retrieval Unit casts for `{4}`, is an artifact creature 2/3, and creates one tapped
  Powerstone token.
- Argothian Opportunist casts for `{2}{G}`, is 3/2, and creates one tapped Powerstone token.
- Every underfunded cast is rejected atomically with hand, pool, stack and battlefield preserved
  and no Powerstone token created.

## The stable typed shape

Koilos Roc has lines 1–2 as `keywords: [Flash, Flying]` and line 3 as
`triggered_abilities[0]` (`triggered_01`, `OracleLines([3])`, `WhenSelfEntersBattlefield`,
`[CreateTokens(token: "powerstone", count: 1, tapped: true)]`). Stone Retrieval Unit and
Argothian Opportunist have line 1 as the same trigger (`triggered_01`, `OracleLines([1])`) and no
keywords. The token definition is `id: "powerstone"`, `name: "Powerstone"`,
`face_id: "powerstone"`, `types: ["Artifact", "Powerstone"]`, no colors/P/T, and one
`activated_abilities[0]` (`activated_01`, `AbilityPresentation::Fallback`, `costs: [Tap]`,
`ProduceMana(options: [(c: 1)], restriction: Some(ManaSpendingRestriction { cast_spell:
[(card_type: Some(Artifact))], all_nonspell_costs: true, ... }))`).

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Koilos Roc | Long-Bodied Grey Dog tapped-token trigger + Hydraulic Helper restriction via Powerstone token | `{4}{U}` 3/3 Bird with Flash and Flying; token is artifact subtype Powerstone |
| Stone Retrieval Unit | Long-Bodied Grey Dog tapped-token trigger | `{4}` artifact creature Construct 2/3; same Powerstone token |
| Argothian Opportunist | Long-Bodied Grey Dog tapped-token trigger | `{2}{G}` 3/2 Human Scout; same Powerstone token |

Token copy from Hydraulic Helper's restriction and existing `data/tokens/treasure.ron` shape;
differences: colorless restricted artifact-only spell/nonspell-cost restriction and the ruled
Powerstone subtype.

## Canaries and tests

- Simplest canary: **Stone Retrieval Unit** — casts for `{4}`, is an artifact creature 2/3, and
  creates exactly one tapped Powerstone token with the ruled Artifact Powerstone characteristics.
- Hardest canary: **Koilos Roc** — casts for `{4}{U}` with Flash/Flying, creates a tapped
  Powerstone, and exercises its restricted colorless mana on an artifact spell, a nonartifact
  ability, and rejection of a nonartifact spell.
- Remaining card: **Argothian Opportunist** — casts for `{2}{G}`, is a 3/2 Human Scout, and
  creates one tapped Powerstone token; shared loops cover all three printed costs/bodies and
  keywords.
- `scenario q171_batch_a::q171_canary_simplest_stone_retrieval_unit_creates_tapped_powerstone`
- `scenario q171_batch_a::q171_canary_hardest_koilos_roc_powerstone_and_restricted_mana`
- `scenario q171_batch_a::q171_powerstone_cards_match_costs_bodies_keywords_and_tokens`
- `scenario q171_batch_a::q171_powerstone_cards_reject_unpaid_casts_without_tokens`
- `mechanic_registry::q171_batch_a::q171_batch_identities_match_the_pinned_bulk`
- `mechanic_registry::q171_batch_a::q171_powerstone_etb_tokens_match_printed_shape`
- `mechanic_registry::q171_batch_a::q171_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary red (`../../queue-v171/evidence/q171-red-canaries.log`, exit 101): all six simplest/
  hardest canaries failed with `MissingCard` before any q171 definition existed. Focused simplest
  canary green (`q171-green-simplest-canaries.log`, exit 0): **3/3**. Focused hardest canary green
  (`q171-green-hardest-canaries.log`, exit 0): **3/3**.
- Final test-byte focused red (`../../queue-v171/evidence/q171-red-final-scenario.log`, exit 101):
  all nine q171 card definitions temporarily absent and restored byte-identically (SHA-256
  checked); **0 passed / 13 failed**, every failure `MissingCard` (including both Powerstone
  rejection tests and the Aura stale-target tests after their first missing-card cast).
- Final green after restoration: scenario **13/13** (`q171-green-scenario.log`, exit 0) and
  registry **5/5** (`q171-green-registry.log`, exit 0).
- Preparation (`../../queue-v171/evidence/evidence-preparation.log`, exit 0): all workspace
  formatting checks, canonical card IDs, card conformance baseline, all 18 exact focused tests,
  authoring lint with `-D warnings`, 9 direct-RON review maps with executable test references and
  idempotent metadata Refresh.
- Metadata Refresh (`metadata-refresh.log`, exit 0): nine fingerprint rows and nine checklist
  flips; no unrelated fingerprint, fragment or checklist drift; presentation-exceptions.tsv gains
  one token-template row for the Powerstone activated ability.
- Presentation audit (`presentation-audit.log`): PASS `problems: 0`; `git diff --check` PASS
  (`diff-check.log`); map-evidence subset PASS for the nine maps (`map-evidence-subset.log`).
- Independent review and combined batch gate are pending at freeze time; see handoff.

## Presentation, privacy, targets and choices

Koilos Roc line 1 (Flash) and line 2 (Flying) map to `/faces/0/keywords`; line 3 maps to
`/faces/0/triggered_abilities/0`. Stone Retrieval Unit and Argothian Opportunist line 1 map to
`/faces/0/triggered_abilities/0`. Each card's map declares the `powerstone` token dependency.
The token's activated ability is an intentional token-template `Fallback` recorded in
`authoring/presentation-exceptions.tsv`; its `ManaSpendingRestriction` presentation is
`Generated` (engine label). The ETB trigger has no target and no hidden-information choice;
the token is created for its controller only and enters tapped. No engine, protobuf, relay or
client surface changed; manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 603.6a, 111.1/111.10, 106.6, 118.3, 702.8a and
702.9a-b. The Powerstone token's data-only definition uses existing typed primitives; no
production engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q171-02-powerstone-etb-tokens`, SHA-256
`e3e6ab8300cbc80610f823d7bc238894ea640beaef9411460f6f9ce425aa3a47`): **APPROVED for reviewed
semantics**, no blocking defects, no missing required evidence and no non-blocking nits. The
reviewer verified the bundle manifest, pinned bulk/rulings, token shape/restriction, presentation
exception and refresh diffs; no semantic rework and no delta review were required.

Batch gate `verify-14d5b63e-fa40-480f-86eb-f4de27706eb7` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate covering
`q171-01-delirium-self-modifiers`..`q171-03-aura-regenerate-grants` (9 cards): CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.
**14,020 passed / 0 failed / 1 ignored across 21 suites** (the 14,002 baseline plus 18 new q171
tests: 13 scenario, 5 registry). Logs: `build/campaign/queue-v171/evidence/batch-gate.log` /
`batch-gate.exit` and
`build/verification-logs/verify-14d5b63e-fa40-480f-86eb-f4de27706eb7/summary.json`. Product
commit `c9e2ea7a944cdc7d5a56862501ce21be0b893026`; remote `origin/card-campaign` matched that SHA
after the push. Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-
identity surface changed.
