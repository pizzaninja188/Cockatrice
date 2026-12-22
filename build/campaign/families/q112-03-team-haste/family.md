# queue-v112 family 03 — team haste

Three permanents whose shared typed entry is the static team-haste anthem, each with one shipped
permanent rider (a restricted Aura attach, a sacrifice pump, or nothing further).

## Delivery summary

| Item | Value |
|---|---|
| Family | 03-team-haste |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v112/` |
| Batch | queue-v112, one consolidated gate covering families 01–03 (10 cards) |
| Status | **verified** — round-1 approval with accepted evidence nits, batch gate exit 0 |

## Cards

| Card | Oracle ID | Cost | Type | Rider |
|---|---|---|---|---|
| Emblem of the Warmind | `86e88219-0f8e-405d-8439-c3b4acf11330` | `{1}{R}` | Enchantment — Aura | Enchant creature you control; creatures you control have haste |
| Fires of Yavimaya | `e23d6f3b-0e18-423b-943b-15db7837255b` | `{1}{R}{G}` | Enchantment | Sacrifice this enchantment: target creature gets +2/+2 until end of turn |
| Samut, Hazoret's Champion | `add02a36-8811-438b-a8e1-f5c8a8146b4e` | `{1}{R}` | Legendary Creature — Human Warrior Cleric | 2/2; creatures you control have haste |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v112/families/03-team-haste/source/`, joined by
Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **1 / 0 / 0**.

| Ruling | Disposition |
|---|---|
| Emblem of the Warmind 2007-05-01: although this is an Aura, it has no ability that specifically references the enchanted creature | **EXERCISED** by `q112_team_haste_emblem_haste_is_independent_of_the_enchanted_creature` — a second creature you control, not the enchanted one, has haste |
| Fires of Yavimaya and Samut, Hazoret's Champion: no card-specific ruling | **N/A** — none exists |

## The stable typed shape

`StaticAbilityDef::AnthemKeyword { filter: (controller: YouControl), keyword: Haste }` on every
member. Emblem of the Warmind restricts the Aura attach to a creature you control; Fires of Yavimaya
adds exactly one `SacrificeSelf` activated ability with `PumpTarget(2, 2, Chosen(Creature))`; Samut
is a creature, so its own static ability grants itself haste. A definition that broadened the anthem
to all creatures, dropped the restricted attach, or changed the pump fails
`q112_team_haste_maps_definitions`.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Emblem of the Warmind | Fervor (team haste) + Cartouche of Knowledge (restricted attach) | Aura whose anthem is independent of the enchanted creature | `q112_team_haste_emblem_haste_is_independent_of_the_enchanted_creature`, `…each_member_grants_haste` |
| Fires of Yavimaya | Fervor + Seal of Strength (sacrifice pump) | Three-mana enchantment; pump is +2/+2 | `q112_team_haste_fires_sacrifice_pump`, `…each_member_grants_haste` |
| Samut, Hazoret's Champion | Fervor (team haste) | Legendary 2/2 creature; the anthem includes the source | `q112_team_haste_canary_simplest_samut`, `…each_member_grants_haste` |

Reused evidence: Fervor owns the controller-wide haste anthem and its layer-6 behavior; Seal of
Strength owns the sacrifice-for-pump activation; Cartouche of Knowledge owns the restricted Aura
attach. This family adds each actual card's composition and the self-haste case.

Gaps: no new typed contract; no engine, protobuf, relay or client file changed.

## Canaries and ordering

- Simplest: **Samut, Hazoret's Champion** — one static ability and a 2/2 body; its own anthem lets
  the summoning-sick creature attack.
- Hardest: **Fires of Yavimaya** — two independent entries (a static anthem and a sacrifice
  activation) whose pump must expire at cleanup.

## Intended red, then green

- **Red on the final frozen bytes** with all ten queue-v112 RONs absent:
  `build/campaign/queue-v112/evidence/red-scenario-all-ron-absent.log` — **13 of 13** scenarios
  failed, exit **101**; `red-registry-all-ron-absent.log` — **5 of 5** registry tests failed, exit
  **101**. No vacuous pass.
- **Green on the same bytes:** `green-scenario.log` (13 passed, exit **0**) and
  `green-registry.log` (5 passed, exit **0**). The ten RONs were restored byte-identically between
  the red and green runs (md5 compared).

## Probes run

| Probe | Observed red |
|---|---|
| Fires of Yavimaya `PumpTarget(power: 2 → 3)` | `q112_team_haste_fires_sacrifice_pump` failed with effective power 5 where the printed +2 expects 4 (`probe-team-haste.log`) |

## Tests

- `tricerules-core/tests/scenario/q112_batch_a.rs` — four team-haste scenarios:
  `q112_team_haste_canary_simplest_samut`, `q112_team_haste_each_member_grants_haste`,
  `q112_team_haste_emblem_haste_is_independent_of_the_enchanted_creature`,
  `q112_team_haste_fires_sacrifice_pump`.
- `tricerules-cards/tests/q112_batch_a.rs` — `q112_team_haste_maps_definitions` plus the shared
  identity and fingerprint guards.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Emblem of the Warmind | 1, 2 | `/faces/0/spell_effect/0`, `/faces/0/static_abilities/0` |
| Fires of Yavimaya | 1, 2 | `/faces/0/static_abilities/0`, `/faces/0/activated_abilities/0` |
| Samut, Hazoret's Champion | 1 | `/faces/0/static_abilities/0` |

No `Fallback` and no fragment selector. The fingerprint guard pins the normalized Oracle text.

## Fingerprints

The ten queue-v112 cards were added by one refresh
(`build/verification-logs/card-data-4d47c547-8867-44dd-8e56-570deaf84939/`): **10 new fingerprint
rows** and **10 checklist flips** in `CARDS.md`, with no unrelated drift.

## Review

- **Round 1** (frozen `review-bundle-r1`, bundle `bb0bc769…82d8`): **APPROVED** with no blocking
  defects. Evidence-only nits were accepted and applied: the family-record wording was corrected,
  the review maps now cite the shared identity guard, the Audacity comment no longer cites an absent
  entry trigger, and the probe log was regenerated on the final formatted bytes. No card semantics
  changed, so no delta review was requested.
- `check-card-evidence.ps1` passed on 3,837 direct-RON maps and their executable test references.

## Batch gate

`build/campaign/run-final-gate.sh` (`scripts/verify.ps1 -Side Rust -CardData -CardsXml
build/campaign/source/cards-validation.xml`) ran **once for the whole queue-v112 batch** on the
final reviewed bytes:

- Gate `verify-9038c47a-ec4a-42ef-912f-d688a7fa2b65`, **Status Pass, ExitCode 0**.
- Batch `queue-v112` consolidated: this family plus the other two queue-v112 families, 10 cards.
- Verification environment, `git diff --check`, CardData, the card-data dependency boundary, five
  package format checks, `cargo clippy --all-targets -- -D warnings` and the full Rust suite.
- **12,777 tests passed, 0 failed**, including all 18 `q112_batch_a` test names (13 scenario tests
  and 5 registry tests).
- `scripts/check-card-evidence.ps1` also passed: 3,837 direct-RON review maps and their executable
  test references.
- Product commit `c1bb6a38a`; remote `c1bb6a38a41bf0e7b43f3b206276894f5298535b`.
- No engine, protobuf, relay or client file changed.
