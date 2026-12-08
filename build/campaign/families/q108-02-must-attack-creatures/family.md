# queue-v108 family 02 — attacks each combat if able

Three creatures whose shared typed entry is the shipped `must_attack_if_able` characteristic and
whose other printed clause is exactly one shipped typed rider.

## Delivery summary

| Item | Value |
|---|---|
| Family | 02-must-attack-creatures |
| Cards | 3 |
| Band | simple cohort (3–10) |
| Queue | `build/campaign/queue-v108/` |
| Status | **frozen for review** — batch gate pending |

## Cards

| Card | Oracle ID | Cost | Type | P/T | Printed rules text |
|---|---|---|---|---|---|
| Deathbellow Raider | `3b14e7ea-e01c-421d-acd2-0b70436ca6aa` | `{1}{R}` | Creature — Minotaur Berserker | 2/3 | This creature attacks each combat if able. / `{2}{B}`: Regenerate this creature. |
| Impetuous Sunchaser | `7f240b1f-fb7b-49a3-bcaf-6348956d2a38` | `{1}{R}` | Creature — Human Soldier | 1/1 | Flying, haste / This creature attacks each combat if able. |
| Kuldotha Ringleader | `dff72513-b67a-4732-a8fc-269cbf21ae99` | `{4}{R}` | Creature — Giant Berserker | 4/4 | Battle cry / This creature attacks each combat if able. |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v108/families/02-must-attack-creatures/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`.

- **Deathbellow Raider** — two pinned 2013-09-15 rulings. Ruling 1 (the "doesn't attack" enumeration:
  tapped, can't-attack effect, not controlled continuously, unpaid attack cost) is **EXERCISED** by
  `q108_must_attack_cards_may_be_skipped_while_unable` (tapped) and by the summoning-sick case in
  `q108_must_attack_cards_cast_with_exactly_their_printed_characteristics`. Ruling 2 ("You still
  choose which player or planeswalker … attacks") is **N/A**: the fixture is two-player, so there is
  exactly one legal defender and no choice to observe.
- **Impetuous Sunchaser** — two pinned 2014-02-01 rulings, dispositioned the same way: ruling 1 is
  N/A for the same two-player reason; ruling 2 is **EXERCISED** by the tapped-creature case.
- **Kuldotha Ringleader** — no pinned ruling.

## The stable typed shape

The shared entry is exactly `must_attack_if_able: true` (CR 508.1d), which Ashen Monstrosity,
Frontline Rebel, Goblin Brigand, Bloodrock Cyclops, Berserkers of Blood Ridge, Crazed Goblin,
Flameborn Hellion, Juggernaut, Rubblebelt Recluse and Tattermunge Maniac already carry, with the
whole reviewed `attack_each_combat_batch` and `attack_haste_batch` regressions behind it.

Each member adds one rider:

- **Deathbellow Raider** — `Regenerate(subject: Source)` for `{2}{B}`, the shape Cudgel Troll and Clay
  Statue ship.
- **Impetuous Sunchaser** — the printed `Flying, haste` keyword pair on **one** Oracle line, the
  comma-joined-line shape queue-v107 pinned on Oona's Gatewarden.
- **Kuldotha Ringleader** — the shipped battle-cry attack trigger
  (`WheneverSelfAttacks` + `PumpAll(exclude_self, attacking, +1/+0)`) that Accorder Paladin, Goblin
  Wardriver and Loxodon Partisan ship.

Battle cry is modelled as a **triggered ability, not a `Keyword`** — the registry test asserts
`keywords.is_empty()` and that the single trigger carries the `+1/+0` attack pump. A card that put
"battle cry" in `keywords` would lose the trigger.

## Copy from / differences / reused evidence / distinguishing tests / gaps

Copy from `ashen_monstrosity` / `frontline_rebel` for the must-attack characteristic, `cudgel_troll`
for the regenerate ability, `oonas_gatewarden` for the comma-joined keyword line, and
`accorder_palin` for battle cry.

Reused evidence: `attack_each_combat_batch` owns the three must-attack paths (required, rejected
omission, allowed skip while unable); `attack_haste_batch` owns haste-plus-must-attack;
`q31_battle_cry_batch` owns the battle-cry trigger; the queue-v42 regenerate batch owns the shield.

| Card | Distinguishing tests |
|---|---|
| Deathbellow Raider | `q108_deathbellow_raider_regenerates_for_two_black` |
| Impetuous Sunchaser | `q108_impetuous_sunchaser_pairs_flying_and_haste_on_one_printed_line` |
| Kuldotha Ringleader | `q108_kuldotha_ringleader_battle_cry_pumps_only_other_attackers` |
| all three | `q108_must_attack_cards_cast_with_exactly_their_printed_characteristics`, `..._must_be_declared_when_able`, `..._may_be_skipped_while_unable` |

Gaps: no new typed contract; no engine, protobuf, relay or client file changed. N/A with reasons:
the "you choose which player or planeswalker it attacks" rulings on two cards, because the scenario is
two-player.

**Fixture note.** The runtime `must_attack_if_able` characteristic is seeded when the card object is
constructed (`new_object_from_card` copies `face.must_attack_if_able`; `commit_zone_move` only
rewrites it when a permanent *leaves* the battlefield). A normal cast therefore carries the flag. The
cast test uses the deck-constructed copy — not the fixture-injected one, whose `GameObject` literal
hardcodes the flag false — and asserts the runtime flag plus `summoning_sick`, which is exactly the
combination that proves the requirement is stored but not yet applicable. The reviewed
`advance_to_declare_attackers` path is used only for the enforcement scenarios, because it clears
summoning sickness so the requirement becomes observable.

An earlier draft of this record claimed the cast path does not set the flag at all. That claim was
wrong and was corrected after round-1 review traced the seeding site.

## Canaries and ordering

- Simplest: **Impetuous Sunchaser** — a 1/1 whose only non-must-attack text is two keywords.
- Hardest: **Kuldotha Ringleader** — the battle-cry trigger must pump every *other* attacker and
  exclude itself while the same creature is also a must-attack attacker.

## Intended red, then green

- **Red (rerun on the final test file):** with all three RON files removed,
  `cargo test -p tricerules-core --test scenario q108_batch_c` failed **all six** scenarios with
  `MissingCard("deathbellow_raider")` / `("impetuous_sunchaser")` / `("kuldotha_ringleader")`. Log:
  `build/verification-logs/20261207-203726-086-q108-red-family-02-must-attack.log`.
- **Green** after the RONs landed, on the final reviewed bytes:
  `build/verification-logs/20261207-203507-490-q108-r2-focused-scenarios.log` (19 scenarios across
  all three families, exit 0).

Probes run (each applied, observed red for the intended reason, restored byte-identically):

| Probe | Observed red |
|---|---|
| Kuldotha Ringleader battle cry `+1/+0 → +2/+0` | `q108_kuldotha_ringleader_battle_cry_pumps_only_other_attackers` failed with the ally at power 4 instead of 3 |
| Deathbellow Raider regenerate cost `{2}{B} → {1}{B}` | `q108_deathbellow_raider_regenerates_for_two_black` failed the exact-cost assertion |

Restored md5s matched the pre-probe files exactly (`06faa420…` and `96f56f48…`).

## Tests

- `tricerules-core/tests/scenario/q108_batch_c.rs` — six scenarios.
- `tricerules-cards/tests/q108_batch.rs` —
  `q108_must_attack_cards_map_definitions_and_carry_the_printed_characteristic` and
  `q108_must_attack_cards_keep_only_their_printed_riders`, plus the shared fingerprint guard.
- Focused runs on the final reviewed bytes:
  `build/verification-logs/20261207-212530-793-q108-r3-focused-scenarios.log` (19 scenarios) and
  `build/verification-logs/20261207-212530-810-q108-r3-registry.log` (7 tests), both exit 0.
  Clippy: `build/verification-logs/q108-clippy-r3-verbose.log` — `Finished` with exit 0 and no
  warnings (the earlier `203409-377` log was zero bytes because `--quiet` suppresses a clean run,
  so it was not usable as `-D warnings` evidence).

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Deathbellow Raider | 1, 2 | `/faces/0/must_attack_if_able`; `/faces/0/activated_abilities/0` |
| Impetuous Sunchaser | 1, 2 | `/faces/0/keywords` (line 1 carries two references: `/keywords/0`, `/keywords/1`); `/faces/0/must_attack_if_able` |
| Kuldotha Ringleader | 1, 2 | `/faces/0/triggered_abilities/0`; `/faces/0/must_attack_if_able` |

No `Fallback` and no fragment selector. `q108_batch_fingerprints_match_the_pinned_oracle_text` pins
the normalized Oracle text.

## Fingerprints

All three were added by the single v108 refresh: 9 new fingerprint rows and 9 checklist flips, with
no unrelated drift.

## Review and gate

- **Round 1** (frozen r1, SHA-256 `6efb9abd…f776`) returned **changes required** with one blocking
  finding, fixed: the record's claim that the runtime `must_attack_if_able` flag is "only populated on
  the dev-move entry path" was **false** — the flag is seeded at object construction. The cast test
  now casts the deck-constructed copy and asserts the runtime flag directly (see the fixture note
  above), so the printed characteristic is genuinely proven after a normal cast.
  - Also fixed from the round-1 evidence findings: the false all-six-`MissingCard` red citation was
    replaced with the rerun `203726-086` log; the non-existent focused-log filename was corrected to
    `203507-490`/`203507-496`; and the battle-cry test now also asserts the non-attacking bystander
    stays 2/2, proving the `combat_role: Attacking` filter is load-bearing.
  - Accepted as non-blocking nits: the summoning-sick arm of Deathbellow ruling 1 is not separately
    exercised (the tapped case supports the EXERCISED disposition), the Impetuous map's span-level
    granularity, and the lack of `layout`/type-line assertions in the focused registry test (the map
    validator and CardData check cover identity).
- **Round 2** (delta, SHA-256 `b0e76f72…`) returned **approved for reviewed semantics**. The delta
  reviewer confirmed the cast test now exercises the seeded runtime characteristic, that
  `ensure_card_in_hand` moves the deck-constructed object rather than synthesizing one, that the
  helper is not orphaned, that the bystander assertion is non-vacuous, and that the red log is
  genuine with panic line numbers matching the frozen file. Its only remaining item was evidence
  hygiene — the zero-byte Clippy log, fixed as recorded above — plus a wording nit on the
  enforcement-test comment, also fixed.

Batch gate: **pending**.
