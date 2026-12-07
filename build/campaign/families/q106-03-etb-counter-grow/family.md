# queue-v106 family 03 — ETB counter grow

Four creatures whose shared typed entry is the entry trigger
`PutCounters(+1/+1, 1, Chosen(Creature))`, each with exactly one shipped keyword or static rider.

## Delivery summary

| Item | Value |
|---|---|
| Family | 03-etb-counter-grow |
| Cards | 4 |
| Band | simple single-rider cohort (3–10) |
| Queue | `build/campaign/queue-v106/` |
| Batch gate | **`verify-4aecb64d-e6eb-46f4-85f1-e318bd551000` PASS (exit 0)** — one consolidated queue-v106 gate on the frozen final tree, covering all three families (11 cards), with `-Side Rust -CardData -CardsXml build/campaign/source/cards-validation.xml` |
| Reviewed product | r2 reviewed bytes, product digest `5f5c4870…`; post-nit final bytes, product digest `24621bff3d5dadcb7ab1a13d2b3f26db63d04a9aa4d51c839eb0383a48d5a909`, manifest `6c02282f…` |
| Status | **verified** — independent review approved, batch gate exit 0, cards `d9057f836` and evidence `9e7d997ce`, pushed to `origin/card-campaign` at `9e7d997ce4769b4d99b2a930260d6461835c8788` |

## Cards

| Card | Oracle ID | Cost | Type | P/T | Printed rider |
|---|---|---|---|---|---|
| Duskshell Crawler | `e54ad5a1-e79d-42db-a3e9-5caecae62c9f` | `{1}{G}` | Creature — Insect | 0/3 | Each creature you control with a +1/+1 counter on it has trample |
| Guardian Gladewalker | `03a3f54e-9289-4d99-beab-bfa0988a050e` | `{1}{G}` | Creature — Shapeshifter | 1/1 | Changeling |
| Iron Bully | `7d78155c-c63f-48a3-86e5-12b80400d8de` | `{3}` | Artifact Creature — Golem | 1/1 | Menace |
| Duskwatch Hunter | `6283e5ca-9924-478b-89a5-36924accb9aa` | `{2}{B/G}` | Creature — Wolf | 3/1 | This creature can't be blocked by tokens |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v106/families/03-etb-counter-grow/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Pinned ruling counts: Duskshell 0,
Guardian Gladewalker 4, Iron Bully 1, Duskwatch Hunter 0.

Every pinned ruling is dispositioned:

- **Guardian Gladewalker, 2021-02-05 (a)** — losing all abilities does not remove the creature types,
  because changeling applies before ability removal.
  → N/A as a card-specific path: no admitted effect in this batch removes abilities. The engine's
  own `ability_removal_keeps_changeling_types_but_face_down_values_do_not` regression covers this
  layer ordering for the shared `Changeling` CDA.
- **Guardian Gladewalker, 2021-02-05 (b)** — the printed Shapeshifter subtype is only flavor; a
  changeling creature is also every other creature type.
  → EXERCISED by the same test's type-line assertion: `face.types == ["Creature", "Shapeshifter"]`
  while `all_creature_types` is true.
- **Guardian Gladewalker, 2021-02-05 (c)** — a type-changing effect leaves only the new type and
  overwrites the changeling result.
  → N/A as a card-specific path: no admitted effect in this batch changes a creature type. The
  engine's own `changeling_is_a_layer_4_cda_and_type_setting_overwrites_it` regression covers the
  layer interaction.
- **Guardian Gladewalker, 2021-02-05 (d)** — changeling is a characteristic-defining ability that
  functions in all zones, not only on the battlefield.
  → EXERCISED for the printed shape by the registry assertion that this line is a
  `characteristic_defining_ability` entry; the all-zones behaviour itself is existing tested engine
  behaviour (`changeling_keyword_batch`, which reads changeling in every zone).
- **Iron Bully, 2020-08-07** — the Bully can be the target of its own ability.
  → EXERCISED by `q106_etb_counter_grow_canary_iron_bully_targets_itself`, which casts the Bully with
  no other creature in play and requires the counter to land on it.

Duskshell Crawler and Duskwatch Hunter have no pinned ruling; those absences were read from the
pinned rulings file rather than assumed.

## The stable typed shape

`triggered_abilities: [WhenSelfEntersBattlefield -> PutCounters(+1/+1, 1, Chosen(Creature))]` with a
one-group `(min: 1, max: 1)` targeting definition and a default any-controller target. This is
exactly Bond Beetle's trigger. Basri's Acolyte is the same counter placement but is *not* the same
shape: it scopes to `controller: You`, excludes the source, and takes up to two targets.

- Duskshell Crawler's rider is Pridemalkin's `AnthemKeyword` scoped to
  `required_counter: Some(PlusOnePlusOne)`, granting `Trample`.
- Guardian Gladewalker's rider is Woodland Changeling's `Changeling` CDA.
- Iron Bully's rider is the printed `Menace` keyword on the face keyword list.
- Duskwatch Hunter's rider is the shipped `SelfCombatRestriction` with
  `cant_be_blocked_by: [(kind: Creature, token: Some(true))]`; the `token` leaf is the same
  `ObjectFilter.token` predicate Kraul Whipcracker and Hivespine Wolverine use.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Duskshell Crawler | Bond Beetle's trigger; Pridemalkin's counter-scoped anthem | Two entries on one card, and the anthem reads a counter placed by the trigger | `q106_etb_counter_grow_canary_shared_trigger_places_exactly_one_counter`, `q106_etb_counter_grow_duskshell_crawler_grants_trample_only_with_a_counter` |
| Guardian Gladewalker | Bond Beetle's trigger; Woodland Changeling's CDA | The CDA is the first printed line, so the trigger is line 2 | `q106_etb_counter_grow_guardian_gladewalker_has_changeling` |
| Iron Bully | Bond Beetle's trigger; Menace keyword | Artifact creature with a printed keyword | `q106_etb_counter_grow_canary_iron_bully_targets_itself`, `q106_etb_counter_grow_iron_bully_has_menace_and_its_counter_still_lands` |
| Duskwatch Hunter | Bond Beetle's trigger; Kraul Whipcracker's `token` leaf; Foggy Swamp Vinebender's `SelfCombatRestriction` | Hybrid `{B/G}` cost and a blocker-token restriction | `q106_etb_counter_grow_duskwatch_hunter_rejects_token_blockers` |

Reused evidence: the Bond Beetle / Backup Agent / Dauntless Survivor / Ironshell Beetle / Satyr Grovedancer /
Timberland Guide `etb_counter_target_batch` review (which already covers the shared trigger, its
self-target and its stale-target path; Basri's Acolyte is a different shape, reviewed under q65), the
Pridemalkin counter-scoped anthem review, the Woodland Changeling review, and the Kraul Whipcracker token
filter review. Each new card still executes its own actual-card scenario.

Gaps: no new typed contract; no engine, protobuf, relay or client file changed. Reused rather than
re-asserted: the shared trigger's any-controller target and its stale-target path come from the Bond
Beetle / Dauntless Survivor `etb_counter_target_batch` (the self-target path *is* re-asserted here for
Iron Bully because it has a pinned ruling); the Menace two-blocker requirement comes from the existing
menace regressions (this family asserts only the keyword bit); the counter-scoped anthem's controller
scope is shared with Pridemalkin. The token-blocker scenario uses a real 3/3 Beast creature token so
the two blockers differ in token-ness and in creature subtype, but match on every restriction-relevant predicate, and deleting the restriction makes it fail.

## Canaries and ordering

- Simplest: **Duskshell Crawler**'s shared trigger (the family canary drives all four members through
  the same assertion).
- Hardest: **Iron Bully** (pinned self-target with no other legal target) and **Duskwatch Hunter**
  (a live blocker restriction against a token).

## Intended red, then green

- The shared-trigger canary was red first with the cards absent from the deck and registry, then
  green once the RONs landed.
- Probe (applied, observed red, restored byte-identically, md5 compared): changing Duskshell
  Crawler's anthem keyword from `Trample` to `Menace` makes
  `q106_etb_counter_grow_duskshell_crawler_grants_trample_only_with_a_counter` fail.
- The token-blocker scenario was rewritten after review: it previously replaced a `grizzly_bears`
  token origin with the noncreature `treasure` face, so the "token" was rejected as a non-creature
  blocker before the restriction was consulted. It now uses the registered 3/3 Beast creature token.
- Probe: replacing the anthem's `required_counter: Some(PlusOnePlusOne)` with
  `requires_any_counter: true` is semantically equivalent for this fixture (the only counter a
  creature can carry here is +1/+1), so it did not distinguish. That is recorded as a probe that was
  not discriminating rather than as coverage; the stronger probe above is the one that proves the
  assertion is live.

## Tests

- `tricerules-core/tests/scenario/q106_batch_a.rs` — family 03 owns six of the file's twenty-one
  scenarios: the shared-trigger
  canary over all four members, the Iron Bully self-target canary, the counter-scoped anthem, the
  changeling characteristics, the menace coexistence, and the token-blocker restriction against a
  real creature token.
- `tricerules-cards/tests/q106_batch.rs` — family 03 owns three dedicated tests
  (`q106_growers_map_definitions_and_print_the_shared_trigger`,
  `q106_growers_share_exactly_one_printed_entry_trigger`,
  `q106_growers_carry_only_their_printed_riders`) plus the fingerprint guard.
- Focused run: `cargo test -p tricerules-core --test scenario q106_batch_a` (20 tests, all three
  families) and `cargo test -p tricerules-cards --test mechanic_registry q106` (10 tests), both
  green — `build/verification-logs/20261207-034423-927-q106-focused-scenario.log` (21 passed) and
  `build/verification-logs/20261207-034517-107-q106-focused-registry.log` (10 passed).

## Presentation

- The shared trigger maps to its own printed line: line 1 for Duskshell Crawler and Duskwatch Hunter,
  line 2 for Guardian Gladewalker (changeling is line 1) and Iron Bully (Menace is line 1).
  `q106_growers_share_exactly_one_printed_entry_trigger` pins the exact line per card.
- Each rider maps to its own printed line, recorded in the review map.

## Fingerprints

All four cards were added by the single v106 refresh. No unrelated fingerprint drift.

## Review

Round 1 dispatched on the frozen r1 bundle. Verdict recorded in the batch handoff.
