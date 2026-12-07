# queue-v106 family 01 — flash aura lock

Three flash Auras whose shared typed entry is the `enchant creature` Aura with the printed `Flash`
keyword, each with exactly one shipped `AttachedModifier` rider.

## Delivery summary

| Item | Value |
|---|---|
| Family | 01-flash-aura-lock |
| Cards | 3 |
| Band | simple single-rider cohort (3–10) |
| Queue | `build/campaign/queue-v106/` |
| Batch gate | **`verify-4aecb64d-e6eb-46f4-85f1-e318bd551000` PASS (exit 0)** — one consolidated queue-v106 gate on the frozen final tree, covering all three families (11 cards), with `-Side Rust -CardData -CardsXml build/campaign/source/cards-validation.xml` |
| Reviewed product | r2 reviewed bytes, product digest `5f5c4870…`; post-nit final bytes, product digest `24621bff3d5dadcb7ab1a13d2b3f26db63d04a9aa4d51c839eb0383a48d5a909`, manifest `6c02282f…` |
| Status | **verified** — independent review approved, batch gate exit 0, cards `d9057f836` and evidence `9e7d997ce`, pushed to `origin/card-campaign` at `9e7d997ce4769b4d99b2a930260d6461835c8788` |

## Cards

| Card | Oracle ID | Cost | Type | Printed rider |
|---|---|---|---|---|
| Bonds of Quicksilver | `03ce87f1-cdda-4121-8c0a-988642053055` | `{3}{U}` | Enchantment — Aura | Enchanted creature doesn't untap during its controller's untap step |
| Lawmage's Binding | `10f0e797-3887-4c2b-9cff-80f110b952e1` | `{1}{W}{U}` | Enchantment — Aura | Enchanted creature can't attack or block, and its activated abilities can't be activated |
| Maggot Therapy | `ab4887e6-f71b-462d-9243-9ebe54da98f4` | `{2}{B}` | Enchantment — Aura | Enchanted creature gets +2/-2 |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v106/families/01-flash-aura-lock/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Pinned ruling counts: Bonds 1,
Lawmage's Binding 2, Maggot Therapy 0.

Every pinned ruling is dispositioned:

- **Bonds of Quicksilver, 2011-01-01** — "may target and may enchant an untapped creature."
  → EXERCISED by `q106_flash_aura_lock_canary_bonds_of_quicksilver_locks_an_untapped_creature`,
  which asserts the creature starts untapped, casts the Aura at it, and requires the attach. A
  target filter that required a tapped creature would fail the cast.
- **Lawmage's Binding, 2019-01-25 (a)** — activated abilities contain a colon and keyword abilities
  with colons are activated; triggered abilities are unaffected.
  → MAPPED: the card's second static entry is
  `ProhibitActivatedAbilitiesOfAttachedPermanent`, the same rule prohibition Petrify ships, which
  names activated abilities and leaves triggered ones alone.
  `q106_flash_aura_lock_canary_lawmages_binding_prohibits_attack_and_block` exercises the combat
  prohibitions on the same printed line, and the registry test pins the prohibition entry by name.
  The activated-versus-triggered distinction itself is existing tested engine behaviour.
- **Lawmage's Binding, 2019-01-25 (b)** — a creature that has already attacked or blocked is not
  removed from combat, and an already-activated ability is not countered.
  → EXERCISED for the combat half by
  `q106_flash_aura_lock_lawmages_binding_does_not_remove_a_blocker`, which declares a blocker, casts
  the Binding afterwards, requires the Aura to have actually resolved onto that blocker, and requires
  that blocker to still be assigned to that exact attacker (the engine keeps an empty blocker group
  for an attacker that lost its blockers, so a blocker-count assertion alone would be vacuous).
  → REUSED for the already-activated half: the shared
  `activation_restrictions::attached_activation_prohibition_preserves_keywords_static_and_triggered_abilities`
  regression covers the typed prohibition itself. No card-specific scenario activates an ability
  after this Aura arrives, so the card-specific evidence is the combat half only.
- **Maggot Therapy** — no pinned ruling; that absence was read from the pinned rulings file rather
  than assumed.

## The stable typed shape

`spell_effect: [AuraAttach()]` plus `keywords: [Flash]` plus one static `AttachedModifier` (Lawmage's
Binding has the Petrify pair). This is exactly Feebleness / Greel's Caress / Slimebind (signed P/T),
Buoyancy (keyword grant) and Dehydration (untap lock) for the frame, and Petrify for the
binding pair.

- Bonds of Quicksilver's rider is Dehydration's `doesnt_untap_during_untap_step: true`.
- Lawmage's Binding's rider is Petrify's `AttachedModifier(restriction: (cant_attack: true,
  cant_block: true))` plus `ProhibitActivatedAbilitiesOfAttachedPermanent`. Petrify prints both on
  one line; this card also prints them on one line, so both entries carry `[3]`.
- Maggot Therapy's rider is Feebleness's and Slimebind's signed `AttachedModifier`, here
  `delta_power: 2, delta_toughness: -2`.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Bonds of Quicksilver | Dehydration frame and untap lock | Printed Flash and Aura without a creature-type restriction | `q106_flash_aura_lock_canary_bonds_of_quicksilver_locks_an_untapped_creature`, `q106_flash_aura_lock_each_aura_resolves_and_attaches_at_instant_speed` |
| Lawmage's Binding | Petrify's two static entries; Feebleness's flash Aura frame | Enchants creatures only (Petrify also allows artifacts), and the activation prohibition is printed on the same line as the combat restriction | `q106_flash_aura_lock_canary_lawmages_binding_prohibits_attack_and_block`, `q106_flash_aura_lock_lawmages_binding_does_not_remove_a_blocker` |
| Maggot Therapy | Feebleness / Slimebind signed `AttachedModifier` | Positive power delta with a negative toughness delta | `q106_flash_aura_lock_maggot_therapy_kills_a_one_toughness_creature`, `q106_flash_aura_lock_the_pump_is_attached_not_global` |

Reused evidence: the Feebleness / Greel's Caress / Slimebind flash-Aura reviews, the Dehydration
untap-lock review, and the Petrify restriction-plus-prohibition review. Each new card still executes
its own actual-card scenario; no assertion was copied without running against the new definition.

Gaps: no new typed contract; no engine, protobuf, relay or client file changed. Coverage not
duplicated in this family and reused instead: the actual untap-step turn advance is Dehydration's
`q67` scenario (this family reads the same attached-modifier predicate through the zone-view rules
annotation); the noncreature "Enchant creature" rejection is now asserted per member by
`q106_flash_aura_lock_each_aura_rejects_a_noncreature_enchant_target`; the already-activated-ability
half of Lawmage's pinned ruling is the shared `activation_restrictions` regression named above.

## Canaries and ordering

- Simplest: **Bonds of Quicksilver** — one untap lock, and the pinned ruling's exact untapped-target
  case.
- Hardest: **Lawmage's Binding** — two static entries on one printed line, plus the pinned
  already-blocking ruling.

## Intended red, then green

- The Bonds canary was red first with the Aura absent from the deck (`missing card
  bonds_of_quicksilver`), then green once the deck and the RON were in place.
- Probe (applied, observed red, restored byte-identically, md5 compared): replacing Bonds's
  `doesnt_untap_during_untap_step: true` with `delta_power: 1` makes the canary fail with
  `right: ["Doesn't untap during its controller's untap step"]`.
- Probe (applied, observed red, restored byte-identically, md5 compared): changing Lawmage's Binding's
  `cant_attack`/`cant_block` restriction to a bare P/T delta makes
  `q106_flash_aura_lock_canary_lawmages_binding_prohibits_attack_and_block` fail at the attack
  rejection. (Test-only blockers found in review — a fizzled Aura with no attach assertion, and an
  unpinned `Enchant creature` target — were fixed before this probe.)
- Probe: replacing the value with a no-op `AttachedModifier(delta_power: 0)` is rejected at load with
  `AttachedModifier must modify at least one value`, which is the engine's own guard rather than the
  test's.

## Tests

- `tricerules-core/tests/scenario/q106_batch_a.rs` (shared three-family file) — family 01 owns seven
  of the file's twenty-one scenarios: the two canaries, the per-member attach loop, the per-member noncreature-target
  rejection, the lethal `-2` toughness case, the attachment-scoped pump case, and the
  already-blocking ruling case.
- `tricerules-cards/tests/q106_batch.rs` (module `mechanic_registry::q106_batch`) — family 01 owns
  two dedicated tests (`q106_auras_map_definitions_and_print_flash`,
  `q106_auras_carry_exactly_their_printed_attached_rider`) plus the shared fingerprint guard.
- Focused run: `cargo test -p tricerules-core --test scenario q106_batch_a` (20 tests, all three
  families) and `cargo test -p tricerules-cards --test mechanic_registry q106` (10 tests), both
  green — `build/verification-logs/20261207-034423-927-q106-focused-scenario.log` (21 passed) and
  `build/verification-logs/20261207-034517-107-q106-focused-registry.log` (10 passed).

## Presentation

- Each card's printed lines map to `/faces/0/keywords`, `/faces/0/spell_effect/0` and
  `/faces/0/static_abilities/<n>`; the map records the exact Oracle line numbers. The primitive
  references name the parent static-ability node (the same convention 199 shipped maps use; only
  Petrify descends to `.definition`). Lawmage's Binding maps both static entries to line 3, the one
  printed line.
- The registry test pins the entry by name, so a swapped rider fails.

## Fingerprints

All three cards were added by the single v106 refresh. The v106 fingerprint diff was eleven rows
total — these three plus eight for the other two families — and the `CARDS.md` diff was eleven
unchecked-to-checked flips plus the implemented-count line, with no unrelated drift.

## Review

- Round 1 dispatched on the frozen r1 bundle (manifest `432aaa2c…`). Round-1 blocking findings
  were fixed.
- Round 2 dispatched on the frozen r2 bundle (manifest `b4342a3f…`, product `5f5c4870…`) as a delta
  review and returned **approve** with no blocking defects. Remaining findings were evidence-only
  and were accepted as nits.
