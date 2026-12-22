# queue-v109 family 02 — single ETB create-token riders

Five creatures whose shared typed entry is exactly one `WhenSelfEntersBattlefield` trigger whose
whole effect is one `CreateTokens` of an already-registered token, plus at most one printed keyword.

## Delivery summary

| Item | Value |
|---|---|
| Family | 02-etb-token-riders |
| Cards | 5 |
| Band | simple cohort (3–10) |
| Queue | `build/campaign/queue-v109/` |
| Batch gate | **`verify-3316f064-e4ee-466b-9890-96e3e1de5eba` PASS (exit 0)** — one consolidated queue-v109 gate on the frozen reviewed tree, covering all three families (13 cards), with `-Side Rust -CardData -CardsXml build/campaign/source/cards-validation.xml` |
| Reviewed product | bundle r2 `da74685d7e7f869b92520a491ae7886621b8c08a57a00b016dbafebbe0a65aa3`, reproducible from `build/campaign/queue-v109/review/manifest-r2.json` |
| Status | **verified** — independent review approved (family 03 round 2) or evidence-only round-2 findings accepted and fixed; batch gate exit 0; commit `5598321aa`; remote `5598321aa164cc70b228b7efc70fec091406020c` |

## Cards

| Card | Oracle ID | Cost | Type | P/T | Keyword | Token |
|---|---|---|---|---|---|---|
| Wakandan Shield Guard | `a9268e61-2697-46ff-b219-4f2be646cbe4` | `{1}{W}` | Creature — Human Soldier | 1/1 | — | 1/1 white Soldier |
| Attended Knight | `b3eb8f65-5eba-42a9-a1b4-4f37b14d03d9` | `{2}{W}` | Creature — Human Knight | 2/2 | First strike | 1/1 white Soldier |
| Voice of the Provinces | `81b15ed1-7069-4f8b-96b9-f6d67298afef` | `{4}{W}{W}` | Creature — Angel | 3/3 | Flying | 1/1 white Human |
| Aspiring Aeronaut | `b2e31c0f-8914-4a18-bc05-44efb7e0f18c` | `{3}{U}` | Creature — Human Artificer | 1/2 | Flying | 1/1 colorless Thopter with flying |
| Broodmate Dragon | `86529f12-6f0f-4b0d-96f1-785474f6763a` | `{3}{B}{R}{G}` | Creature — Dragon | 4/4 | Flying | 4/4 red Dragon with flying |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v109/families/02-etb-token-riders/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. **None of the five cards has a
pinned ruling**; that absence was read from the pinned rulings file rather than assumed, and each
`rulings/<oracle_id>.jsonl` is empty. CR 603.6a, 111.1 and 608.2c govern the one clause, so there is
no card-specific disposition to record.

## The stable typed shape

One `triggered_abilities` entry with `trigger: WhenSelfEntersBattlefield`, `may: false`,
`intervening_if: None`, `targeting: None`, `program: None`, and
`effect: [CreateTokens(token, count: Fixed(1))]`, plus zero or one `keywords` entry.

The four token identities are four **already-registered** token definitions:

| Token id | Printed characteristics | Registered by |
|---|---|---|
| `soldier_w_1_1` | 1/1 white Soldier | Raise the Alarm, Captain of the Watch |
| `human_w_1_1` | 1/1 white Human | Clarion Cathars |
| `thopter_c_1_1_flying` | 1/1 colorless Thopter artifact creature with flying | Aviation Pioneer, Broadcast Rambler |
| `dragon_r_4_4_flying` | 4/4 red Dragon with flying | Dragon Trainer |

## Copy from / differences / reused evidence / distinguishing tests / gaps

Copy from `aviation_pioneer` for the single entry-token trigger, `dragon_trainer` and
`clarion_cathars` for the exact token payloads, and `dragoons_wyvern` (Flying + `hero_c_1_1`) and
`prideful_parent` (Vigilance + `cat_w_1_1`) for a printed keyword on the same face as a single entry
token.

| Card | Differences | Distinguishing tests |
|---|---|---|
| Wakandan Shield Guard | Bare member: no keyword | `q109_etb_token_riders_cast_with_exact_printed_characteristics`, `…create_exactly_one_printed_token`, `…are_the_controllers_tokens`, `…trigger_once_per_entry_and_not_on_a_nonentry_zone_change` |
| Attended Knight | First strike on the same face | `…cast_with_exact_printed_characteristics`, `…create_exactly_one_printed_token` |
| Voice of the Provinces | Flying, human token rather than soldier | `…cast_with_exact_printed_characteristics`, `…create_exactly_one_printed_token` |
| Aspiring Aeronaut | Flying, artifact token with its own flying | `…cast_with_exact_printed_characteristics`, `…create_exactly_one_printed_token` |
| Broodmate Dragon | Flying, 4/4 token body, three-color cost | `…cast_with_exact_printed_characteristics`, `…create_exactly_one_printed_token` |

Shape and payloads copied from `aviation_pioneer`, `dragon_trainer` and `clarion_cathars`; the
`etb_vanilla_tokens_batch` fixture is that shape's existing shared coverage. The new scenarios
distinguish this family by asserting the
**token's own** name, types, colour, power, toughness and keywords — not merely the count — so a
definition that created a differently-shaped token of the same id would fail.

Gaps: no new typed contract; no engine, protobuf, relay or client file changed. The token's controller
and owner are asserted for Wakandan Shield Guard specifically; the other four are covered by the
shared per-card battlefield-delta assertion, which would catch a token on the wrong side.

## Canaries and ordering

- Simplest: **Wakandan Shield Guard** — one trigger, no keyword.
- Hardest: **Broodmate Dragon** — three-color cost, a 4/4 body, and the only token whose own body is
  not 1/1.

## Intended red, then green

- **Red on the final frozen bytes** (round-2 re-run with all thirteen RONs absent):
  `build/verification-logs/20261208-082059-620-q109-r2-red-final-bytes.log` — **all 17** scenarios
  failed, including all four family-02 scenarios.
- **Green on the final frozen bytes:**
  `build/verification-logs/20261208-082342-510-q109-r2c-scenarios.log` (17 scenarios, exit 0) and
  `build/verification-logs/20261208-082650-646-q109-r2c-registry.log` (8 registry tests, exit 0).
  The earlier `20261207-233804-750` green actually carried the `ScenarioCommandExt` unused-import
  warning and is superseded.

## Probes run

| Probe | Observed red | md5 before / after |
|---|---|---|
| Broodmate Dragon `dragon_r_4_4_flying → wurm_g_5_5_trample` | `q109_etb_token_riders_create_exactly_one_printed_token` fails: "exactly one Dragon token is created" | `e0a6bbc95527d2f06bd5f51f1961961b` / identical |

The probe proves the scenario filters on the token identity rather than a generic "one new permanent"
count. The name, types, colour and power/toughness assertions are non-vacuous by construction: a
definition creating a differently-shaped token with the same id would fail them, but the probe does
not independently demonstrate that.

**Review round 1** required one gate-blocking fix outside the card data: an unused
`ScenarioCommandExt` import in `q109_batch_b.rs` would have failed `clippy -D warnings`, and the file
was not rustfmt-clean. Both are fixed. **Round 2 (delta)** confirmed the bundle identity, the import
and formatting fixes, and every data claim, and returned **changes required** only on the green-log
citations above — a record-only correction, accepted and fixed without another review round.

## Tests

- `tricerules-core/tests/scenario/q109_batch_b.rs` — four scenarios covering all five members.
- `tricerules-cards/tests/q109_batch.rs` — `q109_etb_token_riders_map_one_entry_trigger_that_creates_the_printed_token`,
  `q109_etb_token_riders_use_four_distinct_registered_tokens`, plus the shared fingerprint guard.

## Presentation

Line 1 is the keyword line where one is printed; the last line is the entry trigger.

| Card | Lines | Paths |
|---|---|---|
| Wakandan Shield Guard | 1 | `/faces/0/triggered_abilities/0` |
| Attended Knight | 1, 2 | `/faces/0/keywords`, `/faces/0/triggered_abilities/0` |
| Voice of the Provinces | 1, 2 | `/faces/0/keywords`, `/faces/0/triggered_abilities/0` |
| Aspiring Aeronaut | 1, 2 | `/faces/0/keywords`, `/faces/0/triggered_abilities/0` |
| Broodmate Dragon | 1, 2 | `/faces/0/keywords`, `/faces/0/triggered_abilities/0` |

Each map also declares its created token in the `tokens` array, which
`scripts/check-card-evidence.ps1` compares against the typed `CreateTokens` reference.

No `Fallback` and no fragment selector. `q109_batch_fingerprints_match_the_pinned_oracle_text` pins
the normalized Oracle text.

## Fingerprints

All five were added by the single v109 refresh: 13 new fingerprint rows and 13 checklist flips, with
no unrelated drift.

## Review and gate

Round 1 review: changes required (fixed). Round 2 delta review: changes required on record
citations only (fixed). Batch gate: **PASS exit 0** (`verify-3316f064`), 12,702 tests. Push: `5598321aa` on `origin/card-campaign`, remote SHA verified.
