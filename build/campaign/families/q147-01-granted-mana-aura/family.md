# q147-01-granted-mana-aura

Three Auras that grant the enchanted creature the shipped any-color mana ability
"{T}: Add one mana of any color." Gift of Paradise ships the same granted `ProduceMana` ability on a
land Aura; Hermetic Study ships the same `AttachedModifier` granted activated ability on a creature
Aura. Karametra's Favor adds a shipped enters-draw; Utopia Vow adds Pacifism's attack/block
restriction. No engine change.

## Cards

| Card | Oracle ID | Cost | Type line | Oracle text |
|---|---|---|---|---|
| Karametra's Favor | `fc3e48c9-e303-435c-bdb1-7dc7881a9858` | `{1}{G}` | Enchantment — Aura | Enchant creature / ETB draw / enchanted creature has "{T}: Add one mana of any color." |
| Multani's Harmony | `81c223a5-5ff2-43e5-bd0b-25c4f72b2150` | `{G}` | Enchantment — Aura | Enchant creature / enchanted creature has "{T}: Add one mana of any color." |
| Utopia Vow | `917652c7-ac12-4cd7-ab2d-f2260a620d02` | `{1}{G}` | Enchantment — Aura | Enchant creature / enchanted creature can't attack or block / enchanted creature has "{T}: Add one mana of any color." |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v147/families/q147-01-granted-mana-aura/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. None of the three has a
pinned ruling.

## The stable typed shape

1. `spell_effect == [AuraAttach()]` on the default creature target (CR 303.4a).
2. `static_abilities[0].definition == AttachedModifier { activated_abilities: [ActivatedAbilityDef
   { costs: [Tap], effect: [ProduceMana(options: five one-mana colors)] }] }` (CR 113.10a, 605.1a,
   611.3). The ability is presented with `OracleFragment { line, part: Quote(1) }`.
3. Karametra's Favor's `triggered_abilities[0]` is `WhenSelfEntersBattlefield` with
   `Draw(count: 1)` (CR 603.6a). Utopia Vow's `AttachedModifier.restriction` is
   `cant_attack: true, cant_block: true` (CR 508.1c, 509.1b).

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Multani's Harmony | Gift of Paradise granted ability + Hermetic Study creature grant | one-mana Aura, no ETB |
| Karametra's Favor | Multani's Harmony + shipped enters-draw | mana cost 2, ETB draw |
| Utopia Vow | Multani's Harmony + Pacifism restriction | mana cost 2, can't attack or block |

## Canaries and tests

- Simplest canary: **Multani's Harmony** — attaches to a creature, the creature activates the
  granted blue option, the pool gains one blue mana, the creature taps, and the mana ability does
  not use the stack.
- Hardest canary: **Karametra's Favor** — the entry trigger draws one net of the Aura leaving hand,
  then the enchanted creature activates the granted green option.
- Shared coverage: `q147_granted_mana_all_cards_share_the_any_color_ability` (all three grant the
  printed color options) and `q147_granted_mana_respects_summoning_sickness` (CR 302.6).
- Scenario: `tricerules-core/tests/scenario/q147_batch_a.rs`; registry:
  `tricerules-cards/tests/q147_batch_a.rs` (identity, fingerprints, Aura shape, presentation,
  restriction).
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`.

## Evidence

- Intended red with the cards absent: `MissingCard("multanis_harmony")` and
  `MissingCard("karametras_favor")`, exit 101
  (`build/campaign/queue-v147/evidence/q147-canary-red.log`).
- Focused green: scenario **5/5**, registry **3/3**
  (`q147-scenario-green.log`, `q147-registry-green.log`).
- Preflight: format check, focused Clippy, direct-RON/map evidence, metadata Check and
  `git diff --check` all exit 0 (`q147-fmt.log`, `q147-clippy.log`, `q147-map-evidence.log`,
  `q147-metadata-check.log`, `q147-diff-check.log`).
- Metadata Refresh added exactly 3 fingerprint rows, 3 quoted-fragment rows and 3 checklist flips
  (`build/verification-logs/card-data-*/`); no unrelated drift.

## Review

Round 1 on frozen bundle `review-bundle-q147-01-granted-mana-aura`
(`8947c325f82a6b32a3d786f459725366e5990ffd8e1699205a51739cbc6c01f0`): **changes required,
test/evidence only**. The summoning-sickness fixture placed the creature under player 1 but
activated as player 0, so the rejection could succeed for control rather than sickness. The
fixture now controls the creature as player 0, rejects the sick activation, then succeeds with the
same object and controller once the sickness flag is cleared. The map also cites the entry trigger.
No card definition changed. Round 2 delta review on the final bundle
(`3c651fc148a48c37d5c9b3d806ab845084af4a979cd40c138f4bfda5fcf10e9a`) approved the revised
fixture with no blocking defects; optional polish was deferred.

## Batch

Single-family batch. Consolidated full gate `verify-fde782bb-d99e-4388-b659-0fb670915b7d`, exit 0: **13,506 passed / 0 failed / 1
ignored across 21 suites**. The gate included CardData, the dependency boundary, every package
format check, all-target Clippy and the full Rust suite. Product commit `bf1ec44ef`;
`origin/card-campaign` matched `bf1ec44efd72ce5d415981034d3d1faa2cfc09ec` after the product push.

## Blockers and gaps

No blocked card and no partial admission. The enchant-creature attach, attached granted activated
ability, any-color mana production and attack/block restriction are shipped typed entries.
