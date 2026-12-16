# q171-03-aura-regenerate-grants (3 cards)

## Selection

Queue-v171 family 3, three cards. The stable typed shape is an Enchant creature Aura with
`AuraAttach()`, one top-level `{G}` activated ability with effect
`Regenerate(subject: EffectSubject::AttachedObject)`, and optional printed attached modifier:
none (Regeneration), `AttachedModifier(delta_power: 3, delta_toughness: 3, keywords: [Trample])`
(Gaea's Embrace), or `AttachedModifier(delta_power: 1, delta_toughness: 1)` with printed Flash
(Serpent Skin). Shipped analogues: Thrull Retainer/Stamina/Carapace's Aura attach plus
`Regenerate(AttachedObject)` shape and `AttachedModifier`; shipped Trample/Flash keywords. The
difference from the shipped q164 Aura regeneration cycle is the printed `{G}` mana cost on the
Aura's top-level activation (the Aura is not sacrificed) rather than `SacrificeSelf`. No new
typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v171/revalidation.tsv` (all `PASS`). Regeneration's Oracle line includes reminder
text after the printed `{G}: Regenerate enchanted creature.` sentence; its normalized pinned line
matches the shipped reminder-free authored shape.

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 89390a33-b289-4edd-a114-6616e49a49c2 | Regeneration | {1}{G} | Enchantment — Aura | | Enchant creature / {G}: Regenerate enchanted creature. |
| b44e3f2e-3185-40d5-b50c-d3a1e473120c | Gaea's Embrace | {2}{G}{G} | Enchantment — Aura | | Enchant creature / Enchanted creature gets +3/+3 and has trample. / {G}: Regenerate enchanted creature. |
| bc606d13-6c01-4f22-a514-1d0a16ec4cf6 | Serpent Skin | {2}{G} | Enchantment — Aura | | Flash / Enchant creature / Enchanted creature gets +1/+1. / {G}: Regenerate enchanted creature. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v171/families/q171-03-aura-regenerate-grants/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43cb32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Regeneration 0, Gaea's Embrace 0, Serpent Skin 0.

## Rulings and rules

Governing CR concepts: CR 303.4a (Aura target and attach), CR 702.8a (Flash), CR 613.4c
(attached P/T modifier), CR 613.1f/702.19 (Trample), CR 602.1/602.2 (activated ability; the
ability belongs to the Aura and uses the stack), CR 701.19a-b (regeneration shield: the next time
the enchanted creature would be destroyed this turn, instead tap it, remove it from combat, heal
all damage on it; the shield expires at cleanup), CR 514.2 (cleanup expiry), CR 608.2b (a stale
sole target fizzles) and CR 400.7/608.2h (the Aura subject is its attached creature). No card has
a printed ruling; no targeting or choice exists on the `{G}` ability itself.

Card-specific clauses are all **EXERCISED**:

- Regeneration casts for `{1}{G}` on a creature, grants no P/T bonus, rejects an unpaid `{G}`
  activation atomically, then pays exact `{G}`, stays attached, creates one shield, lets the first
  Murder be replaced (creature survives tapped, shield consumed), and the second Murder destroys
  the creature and sends the Aura to the graveyard.
- Gaea's Embrace casts for `{2}{G}{G}`, grants +3/+3 and Trample to the enchanted creature,
  creates one shield for `{G}`, and remains attached at cleanup.
- Serpent Skin has Flash and casts during the opponent's turn (while a non-Flash Aura,
  Regeneration, is rejected at that window); it grants +1/+1, creates one shield for `{G}` while
  the Aura stays attached, and its shield expires at cleanup.
- All three Auras reject a land target atomically with no mana spent, card still in hand, no Aura
  entered and empty stack; all three fizzle a stale creature target to the graveyard without
  attaching or granting anything; unpaid `{G}` activations are rejected without a shield or stack
  item.

## The stable typed shape

Regeneration: line 1 `/faces/0/spell_effect/0` (`AuraAttach()` default creature target), line 2
`/faces/0/activated_abilities/0` (`activated_01`, `OracleLines([2])`, `costs: [Mana("{G}")]`,
`effect: [Regenerate(subject: AttachedObject)]`), no keywords/static abilities/triggers.
Gaea's Embrace: line 1 `AuraAttach`, line 2 static `static_01` (`OracleLines([2])`,
`AttachedModifier(delta_power: 3, delta_toughness: 3, keywords: [Trample])`), line 3 activated
`{G}` regeneration. Serpent Skin: line 1 `keywords: [Flash]`, line 2 `AuraAttach`, line 3 static
`AttachedModifier(delta_power: 1, delta_toughness: 1)`, line 4 activated `{G}` regeneration. All
three activated abilities are `AbilitySourceZone::Battlefield`, normal timing, no targeting, no
program/modal.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Regeneration | Thrull Retainer `AuraAttach` + `Regenerate(AttachedObject)` | `{1}{G}` Aura with top-level `{G}` activation; no sacrifice cost and no attached modifier |
| Gaea's Embrace | Thrull Retainer Aura shape + shipped AttachedModifier with Trample | `{2}{G}{G}` Aura, `+3/+3` and Trample; top-level `{G}` regeneration without sacrifice |
| Serpent Skin | Thrull Retainer Aura shape + shipped Flash keyword | `{2}{G}` Aura with Flash, `+1/+1` modifier and top-level `{G}` regeneration without sacrifice |

## Canaries and tests

- Simplest canary: **Regeneration** — casts for `{1}{G}`, pays exact `{G}` without sacrificing
  the Aura, survives one Murder through the shield, and loses the creature/Aura to the second.
- Hardest canary: **Serpent Skin** — Flash timing on the opponent's turn (with a non-Flash
  control), exact `{2}{G}` cost, attached +1/+1, and `{G}` regeneration creating one shield.
- Remaining card: **Gaea's Embrace** — `{2}{G}{G}`, exact attached +3/+3 and Trample, `{G}`
  shield creation and cleanup expiry.
- `scenario q171_batch_a::q171_canary_simplest_regeneration_aura_shields_and_stays_attached`
- `scenario q171_batch_a::q171_canary_hardest_serpent_skin_flashes_and_regenerates`
- `scenario q171_batch_a::q171_aura_regenerate_cards_match_costs_modifiers_and_shield_expiry`
- `scenario q171_batch_a::q171_aura_regenerate_cards_reject_land_and_stale_targets`
- `mechanic_registry::q171_batch_a::q171_batch_identities_match_the_pinned_bulk`
- `mechanic_registry::q171_batch_a::q171_aura_regenerate_grants_match_printed_shape`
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
  flips; no unrelated fingerprint, fragment or checklist drift.
- Presentation audit (`presentation-audit.log`): PASS `problems: 0`; `git diff --check` PASS
  (`diff-check.log`); map-evidence subset PASS for the nine maps (`map-evidence-subset.log`).
- Independent review and combined batch gate are pending at freeze time; see handoff.

## Presentation, privacy, targets and choices

Regeneration line 1 maps to `/faces/0/spell_effect/0` and line 2 to
`/faces/0/activated_abilities/0`; Gaea's Embrace lines map to spell effect 0, static 0 and
activated 0; Serpent Skin lines map to keywords, spell effect 0, static 0 and activated 0. The
Aura's `{G}` ability is untargeted and attached-object-bound, so no target legality or hidden
choice exists on activation; Enchant creature uses the shared Aura attach targeting and rejects
noncreature/stale targets. No engine, protobuf, relay or client surface changed; manual/GUI
acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 303.4a, 702.8a, 613.4c, 613.1f/702.19, 602.1/602.2,
701.19a-b, 514.2, 608.2b and 400.7/608.2h. No production engine, protobuf, relay or client
change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q171-03-aura-regenerate-grants`, SHA-256
`ad7070d8e2b1eefe1d2d4cab422553f2ee399fe8ab5f7fa39fdaead85cf82f95`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nit
(deferred wording-only): `tricerules/tricerules-cards/authoring/review-maps/serpent_skin.json`
line 68 `covers` wording is garbled and appears to describe Serpent Skin being rejected for
Regeneration; the referenced test, spans and typed paths are correct (the test rejects non-Flash
Regeneration in that window and casts Serpent Skin with Flash). The frozen reviewed product bytes
were preserved; no semantic rework and no delta review were required.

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
