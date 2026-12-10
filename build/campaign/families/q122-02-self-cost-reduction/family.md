# q122-02-self-cost-reduction

Four cards whose shared typed entry is one static `cost_modifiers` reduction on the spell's own
face, followed by either a vanilla body or one shipped effect. The reduction condition is the
card's parameter and stays explicit: a creature death this turn, the controller's graveyard count,
a live Wizard, or the announced target being a tapped creature.

## Cards

| Card | Oracle ID | Cost | Type | Reduction | Body or payload |
|---|---|---|---|---|---|
| Bone Picker | `2edf106d-f504-430e-ad9c-50fc95b0ad9c` | `{3}{B}` | Creature — Bird 3/2 | `{3}` if a creature died this turn | flying, deathtouch |
| Cryptic Serpent | `0f26c04a-9bf7-4cbd-a95f-73ee4a3b1af1` | `{5}{U}{U}` | Creature — Serpent 6/5 | `{1}` per instant/sorcery card in your graveyard | — |
| Wizard's Retort | `b828251c-86a9-454f-9852-d0876d0f5153` | `{1}{U}{U}` | Instant | `{1}` if you control a Wizard | counter target spell |
| Fantastic Bounce | `71d09e00-e526-4899-beb3-0ee6d9b87f44` | `{3}{U}` | Sorcery | `{2}` if it targets a tapped creature | bounce target nonland permanent; draw a card |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v122/families/02-self-cost-reduction/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Stable typed shape and analogues

One `cost_modifiers` entry, then the printed body/payload.

- Bone Picker: Purple Worm / Dreaded Bat-Cloud for `ConditionalGenericReduction` with
  `CreatureDeathsThisTurn`, and Serra Angel for the keyword pair.
- Cryptic Serpent: Eddymurk Crab for the exact `GenericReduction(Count(GraveyardCards(...)))`
  shape. The reduction never touches the colored `{U}{U}` or the printed mana value.
- Wizard's Retort: Visions of Villainy for the permanent-scoped subtype count (Academy Journeymage /
  Arcane Epiphany are the earlier creature-scoped analogues) and Counterspell / Dissolve for the
  unrestricted counter payload.
- Fantastic Bounce: Fate of the Sun-Cryst for `TargetMatchGenericReduction` with a tapped-creature
  `Battlefield` filter, and Whoosh! for the nonland-permanent bounce plus draw.

No new typed contract. Each condition keeps its exact typed leaf; the family is not merged on
normalized text.

## Rulings

Cryptic Serpent (three pinned 2017-04-18 rulings):

| Ruling | Disposition |
|---|---|
| "A split card only counts once for Cryptic Serpent's ability, even if it's both an instant and a sorcery." | **N/A** — no split card is created in this family's scenarios, and the engine counts one graveyard card object once. |
| "Cryptic Serpent's ability doesn't change its mana cost or mana value. It just reduces the cost to cast the spell." | **EXERCISED** by the registry test (mana value 7) and the reduced-cost scenario. |
| "Cryptic Serpent's ability can't reduce its cost to less than {U}{U}." | **EXERCISED** by the six-card scenario: the generic five falls to zero and `{U}{U}` remains the floor. |

Wizard's Retort (one pinned 2018-04-27 ruling):

| Ruling | Disposition |
|---|---|
| "Once you announce that you're casting Wizard's Retort, no player may take other actions until the spell's been paid for. Notably, players can't try to raise the spell's cost by removing your Wizards." | **PARTIAL** — the engine locks the total cost at announcement and admits only the caster's mana actions while a cast is pending; the scenario pays the reduced cost with a live Wizard, requires the full cost without one, and rejects an opponent's Wizard, but does not separately stage an opponent action between begin and commit. |

Bone Picker (one pinned 2020-08-07 ruling):

| Ruling | Disposition |
|---|---|
| "In a multiplayer game, a player may lose the game at the same time that their creatures die. If so, Bone Picker's cost reduction applies." | **PARTIAL** — the scenario exercises the committed `CreatureDeathsThisTurn` count in the current turn; a simultaneous player-loss event is not separately exercised in the two-player fixture. |

Fantastic Bounce has no pinned rulings.

## Canaries and tests

- Simplest canary: **Bone Picker** — one black mana fails before the death, then a real removal
  spell creates a death and the reduced `{B}` casts the 3/2 flying deathtouch body.
- Hardest canary: **Cryptic Serpent** — four graveyard instants pay `{1}{U}{U}`, six pay `{U}{U}`
  exactly, and an empty graveyard still requires the full `{5}{U}{U}`.
- Wizard's Retort: `{U}{U}` counters a spell with a live controlled Wizard; the same mana is rejected
  without one and with only an opponent's Wizard.
- Fantastic Bounce: a tapped creature target reduces `{3}{U}` to `{1}{U}`, the bounce and draw both
  happen, an untapped target keeps the full cost, and a target removed before resolution leaves the
  spell fizzled with no bounce or draw (CR 608.2b).

Tests: `tricerules-core/tests/scenario/q122_batch_a.rs` (family 02) and
`tricerules-cards/tests/q122_batch_a.rs` (identity, fingerprints, typed shape).

## Evidence

- Review maps: all four maps validated by `check-card-evidence.ps1 -Preparation`
  (`build/verification-logs/card-evidence-923aadbd-379b-4721-a2c1-1b4cd2aea22e/`).
- Metadata: one refresh added exactly 12 fingerprint rows and 12 checklist flips across the batch;
  `update-card-data.ps1 -Mode Check` passed. The batch's shared refresh log is
  `build/verification-logs/card-data-1b47578c-7713-45b8-a024-b51297768719/`; the full Check log is
  `build/verification-logs/card-data-67e7e5d9-761d-4bc7-a1c3-3b9a85cd679e/`.
- Red/green logs and the batch gate are recorded after the family freeze under
  `build/campaign/queue-v122/evidence/`.

## MTG applicability

Commander-legal. CR 109.2/205.3m (any permanent with the Wizard subtype counts), 121.1 (draw),
400.3 (owner's zone), 601.2c/601.2f (target announcement before the total-cost lock), 118.7a (a
generic reduction never removes a colored symbol), 701.6 (counter) and 608.2b (a fizzled bounce
draws nothing) are exercised. No engine, schema, relay or client
surface changed.

## Review and gate

- Round 1 on bundle `836ec90fccf552033d2cf58de5b4e48a0e754e59a58053afdb5a85202f8cc031`:
  changes required. The blocking semantic finding was real: Wizard's Retort counted
  `BattlefieldCreatures`, so a noncreature Wizard would not reduce the cost even though Oracle
  says "if you control a Wizard" (CR 109.2). The definition now uses the shipped permanent-scoped
  `BattlefieldPermanents` subtype count, the shape test pins `AnyPermanent`/`Controller` and
  rejects the creature-scoped form, and the scenario rejects an opponent's Wizard and the
  unreduced cost. Remaining round-1 findings were citation/evidence gaps.
- Round 2 delta review on bundle `e9cea458cca9092b7afe1ad7f3b65883cbdede9509351a89725d64bdbfe7be8d`
  approved the Wizard's Retort semantics. Its remaining findings were evidence/record-only: the
  map still named the old `BattlefieldCreatures` symbol, the Sustainer engine-scope rationale was
  inaccurate, and the announcement/payment-lock ruling was overclaimed. The symbol was corrected,
  the ruling was narrowed to PARTIAL with the engine lock description, and the rationale was
  reworded. Under the two-round policy these evidence-only corrections were accepted without a
  third round; no card semantics or test expectation changed after the round-2 approval.
- Batch gate: **PASS exit 0** — `verify-0f665743-e4c5-47e8-9915-2a128072dfbb`, 13,031 tests
  passed / 0 failed / 1 ignored across 21 suites, including CardData, the dependency boundary,
  all package format checks, all-target Clippy and the full Rust suite. One consolidated queue-v122
  gate covers q122-01-additional-cost-sacrifice..q122-03-combat-self-pump.
- Product commit `aebb51c0a43b25a72dd6264d900411f538331907`; `origin/card-campaign` matched that
  SHA at push time.
- Manual/GUI acceptance: **N/A** for changed surfaces. No client, relay, networking or privacy
  code changed.
