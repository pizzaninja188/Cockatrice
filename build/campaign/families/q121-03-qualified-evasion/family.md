# q121-03-qualified-evasion

Four creatures whose shared typed entry is one static `SelfCombatRestriction` with a single
qualified "can't be blocked by [filter]" clause. Vine Mare also prints hexproof.

## Cards

| Card | Oracle ID | Cost | Type | P/T | Blocker filter | Other |
|---|---|---|---|---|---|---|
| Audacious Infiltrator | `e01b3d52-297d-42e3-9de9-4f45c2359bcc` | `{1}{W}` | Creature — Dwarf Rogue | 3/1 | artifact creatures | none |
| Bog Rats | `035d61a9-5ca2-4275-b8df-fcfa9f5c1b31` | `{B}` | Creature — Rat | 1/1 | Walls | none |
| Rampart Crawler | `302c0400-043d-42fa-abbb-488e520116ba` | `{B}` | Creature — Lizard Mercenary | 1/1 | Walls | none |
| Vine Mare | `499c7ee3-08a3-4f40-809a-3f7087ab9b24` | `{2}{G}{G}` | Creature — Elemental Horse | 5/3 | black creatures | hexproof |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v121/families/03-qualified-evasion/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Stable typed shape and analogues

One `StaticAbilityDef::SelfCombatRestriction` with `cant_be_blocked_by: [one ObjectFilter]`:

- Audacious Infiltrator: Argothian Sprite's `permanent_types: [Artifact]` filter.
- Bog Rats / Rampart Crawler: positive `required_subtypes: ["Wall"]`. The typed leaf is the same
  one used by Invisibility's inverse "except by Walls" restriction; Juggernaut prints this exact
  clause but does not encode it, so Juggernaut is deliberately not used as the analogue.
- Vine Mare: Raven's Run Dragoon's `is_color: Black` filter plus Invisible Stalker's
  hexproof-plus-self-restriction shape.

No new typed contract. `Tenacious Tosk` (a maximum-blocker restriction) and `Vedalken Infiltrator`
(unconditional evasion plus metalcraft) are not merged in; their restriction shapes differ.

## Rulings

None of the four cards has a pinned ruling. The exercise covers the positive filter, the
source-only scope (the same blocker can block an unrestricted attacker), explicit rejection of the
forbidden declared block, and Vine Mare's hexproof rejection of an opponent's removal.

## Canaries and tests

- Simplest canary: **Bog Rats** — a Wall cannot block it, a non-Wall 2/2 can and is accepted as a
  blocker, and the same Wall can still block an unrestricted attacker.
- Hardest canary: **Vine Mare** — a black creature cannot block it, a green creature can, and
  opponent removal is rejected by hexproof.
- Rampart Crawler: same Wall restriction with its own printed body, including an accepted non-Wall block.
- Audacious Infiltrator: an artifact creature cannot block it; a nonartifact creature can and is
  accepted as a blocker.
- All four: printed bodies and keyword presence are independent of the restriction.

Tests: `tricerules-core/tests/scenario/q121_batch_a.rs` (family 03) and
`tricerules-cards/tests/q121_batch_a.rs` (identity, fingerprints, distinguishing filter leaves).

## Evidence

- Intended red on final bytes with all ten queue-v121 RONs absent: **13/13 scenario tests failed**
  (`build/campaign/queue-v121/evidence/red-scenario-all-ron-absent.log`); **4/5 registry tests
  failed** (`red-registry-all-ron-absent.log`).
- Green on the same bytes: scenario exit 0 (`green-scenario-final.log`), registry exit 0
  (`green-registry-final.log`).
- Focused Clippy with warnings denied: exit 0 (`clippy-focused.log`).
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card_id>.json`; all ten maps
  validated by `check-card-evidence.ps1 -Preparation`.
- Presentation: one static line for Audacious Infiltrator, Bog Rats and Rampart Crawler; Vine Mare
  line 1 (hexproof) and line 2 (blocking restriction).
- One metadata refresh added exactly ten fingerprint rows and ten checklist flips
  (`build/verification-logs/card-data-33edb881-a38e-4672-acd1-28e5e029b75a/`).

## MTG applicability

Commander-legal. CR 509.1b (a declared blocker must satisfy the attacker's restrictions), 105.2/
202.2 (current color), 205.3m/302.3 (Wall subtype), 205.2b/300.2 (artifact creatures) and
702.11a-b (hexproof) are cited and exercised. No engine, schema, relay or client surface changed.

## Review and gate

- Round 1 on bundle `52e4eddccd30ebc883c0c9e8afbab423f8ab970e38fc012d5054a24b2273dbe4` approved with
  fixes. Two blocking findings: the record and maps claimed permitted-blocker coverage that the
  scenarios did not assert, and four CR citations named the wrong rules (301.7 Vehicles and 303.7
  Role Aura instead of the multi-type and creature-subtype rules). Both were fixed: every scenario
  now adds a defender-controlled non-Wall/nonartifact/green blocker, asserts the permitted pair and
  accepts that block alongside the source-only block, and the RON comments and family record cite
  CR 205.2b/300.2 and 205.3m/302.3. The "exact filters" wording was narrowed to the distinguishing
  filter leaf.
- Round 2 delta review on bundle `a90bed45e25c2a61b512123fbc1d20d66542b436cc464506a9050c5164ac8c71` approved the family with no blocking defects. The round-1 fixes (permitted-blocker assertions and exact CR citations) were confirmed, and the non-blocking Wall-protection confound was removed by switching the forbidden Wall to Wall of Wood.
- Final reviewed content is bundle `0baccebfa59734eb5ad0665edd1710adbd908ec8faa387837914251540d0213e` (`review-bundle-final`); the final evidence-only
  and Wall-swap corrections after the round-2 approval changed no card semantics or test
  expectations for the printed restrictions.
- Batch gate: **PASS exit 0** — `verify-def0f206-35fd-43e1-b35c-1541c0d60475`, 13,007 tests passed / 0 failed / 1 ignored across
  21 suites, including CardData, the dependency boundary, all package format checks, all-target
  Clippy and the full Rust suite. One consolidated queue-v121 gate covers
  q121-01-once-per-turn-pump..q121-03-qualified-evasion.
- Manual/GUI acceptance: **N/A** for changed surfaces. No client, relay, networking or privacy
  code changed.
