# queue-v114 family 03 — prowess riders

Four creatures whose shared typed entry is the Prowess trigger plus exactly one shipped rider.

## Delivery summary

| Item | Value |
|---|---|
| Family | q114-03-prowess-riders |
| Cards | 4 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v114/` |
| Batch | queue-v114, one consolidated gate covering families 01–03 (13 cards) |
| Gate | `verify-b6f8379d-4745-409c-980c-85aeb2464f42` exit 0; 12,829 tests passed, 0 failed (queue-v114 batch covering families 01–03) |
| Status | **verified** — round 2 approved; batch gate exit 0 |

## Cards

| Card | Oracle ID | Cost | Type | Body | Rider |
|---|---|---|---|---:|---|
| Dwarven Forge-Chanter | `e69a8970-3ead-479d-860a-26ed65f9c846` | `{1}{R}` | Creature — Dwarf Wizard | 1/3 | Ward—Pay 2 life |
| Ingenious Skaab | `9107ece7-a263-4203-ab09-069193cc4902` | `{2}{U}` | Creature — Zombie Horror | 2/3 | `{U}`: +1/-1 until end of turn |
| Jhessian Thief | `b917c3aa-2d54-49e0-924a-dfd02eaf4b2d` | `{2}{U}` | Creature — Human Rogue | 1/3 | combat damage to a player: draw a card |
| Lotus-Eye Mystics | `efb11270-4b5a-4c52-862f-1d24c6b95d73` | `{3}{W}` | Creature — Human Monk | 3/2 | entry: return target enchantment card from your graveyard to your hand |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v114/families/03-prowess-riders/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **3 / 0 / 3 / 4**.

| Ruling | Disposition |
|---|---|
| Dwarven Forge-Chanter 2022-10-14: prowess triggers on any noncreature spell, not on creature spells or lands | **EXERCISED** by `q114_prowess_each_member_has_the_shared_trigger` (noncreature) and its per-card creature-spell negative; the multitype and land clauses are **N/A** |
| Dwarven Forge-Chanter 2022-10-14: the trigger goes on the stack above the spell and resolves first | **EXERCISED** by the each-member scenario, which asserts a separate triggered stack object above the spell before resolving; the countered-spell clause is **N/A** |
| Dwarven Forge-Chanter 2022-10-14: a countered spell still leaves the trigger | **N/A** — no family scenario counters the triggering spell |
| Jhessian Thief 2015-06-22: any noncreature spell triggers prowess; multiple types and lands do not | **EXERCISED** for the noncreature path by the each-member scenario and the creature-spell negative; multitype and land are **N/A** |
| Jhessian Thief 2015-06-22: the trigger is independent of the spell and resolves first | **EXERCISED** by the stack-position assertion and the pump observed after the spell resolves |
| Lotus-Eye Mystics 2014-11-24: prowess triggers once per spell, independent of the spell, and resolves first | **EXERCISED** for one noncreature spell by the each-member scenario; the multitype, land and countered clauses are **N/A** |
| Ingenious Skaab | no pinned rulings |

## The stable typed shape

The shared entry is `WheneverPlayerCastsSpell(caster: Controller, filter: Noncreature)` plus
`PumpTarget(power: 1, toughness: 1, subject: Source)`. Each member then carries exactly one shipped
rider:

- Dwarven Forge-Chanter: `WheneverSelfBecomesTarget(source: SpellOrAbility, source_controller:
  Opponent)` with `CounterTriggeringStackObjectUnlessPays(cost: PayLife(amount: 2))`, the
  Hexing Squelcher shape.
- Ingenious Skaab: a `{U}` activation with `PumpTarget(power: 1, toughness: -1, subject: Source)`,
  the Metropolis Sprite shape.
- Jhessian Thief: `WheneverSelfDealsCombatDamageToPlayer` → `Draw(count: 1)`, the Scroll Thief shape.
- Lotus-Eye Mystics: `WhenSelfEntersBattlefield` →
  `MoveGraveyardCards(enchantment, destination: Hand)`, the Monk Idealist shape.

Shipped analogues: Monastery Swiftspear (prowess), Hexing Squelcher (PayLife Ward), Metropolis
Sprite (+1/-1 activation), Scroll Thief (combat draw) and Monk Idealist (entry enchantment return).

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Dwarven Forge-Chanter | Monastery Swiftspear (prowess) + Hexing Squelcher (PayLife ward) | Cost `{1}{R}`; 1/3; both triggers on one card | `q114_prowess_ward_declining_counters_the_spell`, `q114_prowess_ward_paying_two_life_lets_the_spell_resolve`, `q114_prowess_each_member_has_the_shared_trigger` |
| Ingenious Skaab | Monastery Swiftspear (prowess) + Metropolis Sprite (pump) | Cost `{2}{U}`; 2/3; +1/-1 | `q114_prowess_canary_ingenious_skaab_pumps_on_noncreature_spell` |
| Jhessian Thief | Monastery Swiftspear (prowess) + Scroll Thief (combat draw) | Cost `{2}{U}`; 1/3 | `q114_prowess_combat_damage_draws`, `q114_prowess_creature_spell_does_not_trigger` |
| Lotus-Eye Mystics | Monastery Swiftspear (prowess) + Monk Idealist (entry return) | Cost `{3}{W}`; 3/2 | `q114_prowess_etb_returns_enchantment` |

Reused evidence: Monastery Swiftspear owns the prowess trigger; Hexing Squelcher owns the PayLife
Ward trigger; Metropolis Sprite owns the +1/-1 activation; Scroll Thief owns the combat-damage draw;
Monk Idealist owns the entry enchantment return. This family adds each actual card's printed body,
cost and exact rider.

Gaps: no new typed contract; no engine, protobuf, relay or client file changed.

## Canaries and ordering

- Simplest: **Ingenious Skaab** — one prowess trigger plus one simple activation.
- Hardest: **Dwarven Forge-Chanter** — two independent triggers, one of which is an opponent-facing
  PayLife Ward with a payment prompt.

## Intended red, then green

- **Canary red:** `build/campaign/queue-v114/evidence/probe-prowess-skaab-pump.log` — the prowess
  pump was temporarily changed to +2/+1; the canary failed on the exact post-spell body, then the
  RON was restored with md5 `OK`.
- **Focused green:** `cargo test -p tricerules-core --test scenario q114_batch_a::` — 20 passed,
  0 failed.
- **Formal red on the final bytes with all thirteen queue-v114 RONs absent:**
  `build/campaign/queue-v114/evidence/red-scenario-all-ron-absent.log` — **20 of 20** scenarios
  failed, exit **101**; `red-registry-all-ron-absent.log` — **5 of 5** registry tests failed,
  exit **101**.
- **Green on the same bytes:** `green-scenario.log` (20 passed, exit **0**) and
  `green-registry.log` (5 passed, exit **0**). The RONs were restored byte-identically (the canary
  probes compare md5).

## Probes run

| Probe | Observed red |
|---|---|
| Ingenious Skaab prowess `+1/+1 → +2/+1` | canary failed: 4/4 instead of the printed 3/4 (`probe-prowess-skaab-pump.log`) |

## Tests

- `tricerules-core/tests/scenario/q114_batch_a.rs` — seven family-03 scenarios, including both ward
  payment branches and the creature-spell negative path.
- `tricerules-cards/tests/q114_batch_a.rs` — family-03 registry shape test, batch identity and
  fingerprint tests.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Dwarven Forge-Chanter | 2 | `/faces/0/triggered_abilities/0`, `/faces/0/triggered_abilities/1` |
| Ingenious Skaab | 2 | `/faces/0/triggered_abilities/0`, `/faces/0/activated_abilities/0` |
| Jhessian Thief | 2 | `/faces/0/triggered_abilities/0`, `/faces/0/triggered_abilities/1` |
| Lotus-Eye Mystics | 2 | `/faces/0/triggered_abilities/0`, `/faces/0/triggered_abilities/1` |

No `Fallback` and no fragment selector. `update-card-data.ps1 -Mode Check` passes every map and the
fingerprint table.

## Fingerprints

Added by the same single refresh
(`build/verification-logs/card-data-0391f661-83cc-4750-be91-231c58decc9d/`): 13 new rows and 13
checklist flips, no unrelated drift.

## Independent review

Round 1 on frozen bundle `24d6c7f64833ebfffdbe3341f74c2854feb4c49eed292de7aa0a24195e759699`
raised four blocking defects: overclaimed ruling dispositions for stack order, countered spells,
multitype and lands; a wrong Oracle ID in the Dwarven Forge-Chanter comment; the Mystics ETB test did
not pin the controller-owned graveyard; and the shared Prowess condition was not pinned per card.
All were fixed: the each-member scenario now asserts a triggered stack object above the spell and a
creature-spell negative for every card; the RON comments and family record mark the untested clauses
N/A; the Oracle ID is `3ead`; the registry pins `GraveyardOwner::Controller` and the scenario rejects
an opponent-owned enchantment; and `prowess_trigger` requires `caster: Controller` with the
`Noncreature` filter. Round 2 on frozen bundle
`9280b3a939d57c7651820b26c87140c5367a74ddea05ff764fcdfea39f510d65` approved the family for reviewed
semantics with no blocking defects.

Accepted non-blocking nits, fixed where cheap: the Dwarven and Lotus rows name the multitype/land
N/A clauses; the Skaab map attributes its creature-spell negative to the shared each-member test; the
CR wording distinguishes RON-comment citations. The optional lower-stack-object assertion and the
opponent-graveyard-remains assertion are accepted as coverage notes; the bundled probe log shows the
red failure, with md5 restoration checked in the shell.

## MTG applicability

Commander-legal. CR 118.12/119.4 (unless costs and paying life), 121.1, 603.6a, 611.2a, 613.4c,
702.21a-b (ward) and 702.108a-b (prowess) are cited in the RON comments and the scenario-test header;
the ward payment, prowess trigger, entry return and combat draw are exercised by the named
scenarios. CR 514.2 (pump expiry) is represented but **N/A** — no family-03 scenario advances to
cleanup. CR 608.2b is **N/A** — the ETB test rejects an illegal target choice rather than observing
a stale target. CR 118.12/119.4 and 613.4c appear in the RON comments rather than the scenario-test
header. No client, networking, privacy or
physical-identity surface changed, so manual/GUI acceptance is **N/A**; actual-card engine
scenarios are the applicable evidence.
