# q146-03-aura-permanent-lock

Three Auras whose shared typed shape is Encrust's artifact-or-creature attach plus the shipped
`AttachedModifier(doesnt_untap_during_untap_step: true)`: "Enchant artifact or creature /
Enchanted permanent doesn't untap during its controller's untap step." Malfunction adds
Claustrophobia's enters-the-battlefield tap trigger. Encrust, Petrify and Stop Cold ship the same
artifact-or-creature target and untap lock; four reviewed Auras in the earlier tap-and-lock family
ship the same `AttachedModifier` field.

## Cards

| Card | Oracle ID | Cost | Type line | Oracle text |
|---|---|---|---|---|
| Coma Veil | `c062bd12-34cf-4177-92d4-8ce91206989d` | `{4}{U}` | Enchantment — Aura | Enchant artifact or creature / doesn't untap |
| Ice Over | `80f8a64e-b22e-413e-a143-f1943be3a574` | `{1}{U}` | Enchantment — Aura | Enchant artifact or creature / doesn't untap |
| Malfunction | `d2f98983-f395-4166-aa5a-309b4769baab` | `{3}{U}` | Enchantment — Aura | Enchant artifact or creature / ETB tap / doesn't untap |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v146/families/q146-03-aura-permanent-lock/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned 2008-10-01
(Coma Veil) confirms the Aura may target and enchant an untapped artifact or creature; the pinned
2017-02-09 Ice Over ruling says it may target and enchant an untapped creature. Malfunction has no
pinned ruling.

## The stable typed shape

1. `spell_effect == [AuraAttach { target: any_of([AnyPermanent + permanent_types: [Artifact],
   Creature]) }]` (CR 303.4a). The target union is the shipped Encrust/Petrify shape.
2. `static_abilities[0].definition == AttachedModifier { doesnt_untap_during_untap_step: true }`
   (CR 502.3, 611.3). Other untap effects remain legal.
3. Malfunction's `triggered_abilities[0]` is `WhenSelfEntersBattlefield` with
   `Tap(subject: AttachedObject)` (CR 603.6a), copied from Claustrophobia and Stop Cold.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Ice Over | Encrust attach + untap lock | removes the activated-ability prohibition; body only |
| Coma Veil | Ice Over | mana cost 5 |
| Malfunction | Ice Over + Claustrophobia ETB tap | mana cost 4; taps on entry |

## Canaries and tests

- Simplest canary: **Ice Over** — attaches to a creature without tapping it, keeps it tapped
  through its controller's untap step, and also attaches to an artifact.
- Hardest canary: **Malfunction** — the enters trigger taps the enchanted creature and the untap
  lock survives the untap step.
- Shared coverage: `q146_aura_lock_cards_share_the_printed_restriction` (all three attach to an
  already-tapped own artifact and the artifact stays tapped through its controller's next untap
  step, advancing to that controller's upkeep rather than ending its turn).
- Interaction coverage: `q146_aura_lock_rejects_a_land_target` (atomic rejection),
  `q146_aura_lock_other_untap_effects_still_untap` (Aim High untaps the enchanted creature),
  and `q146_aura_lock_stale_artifact_target_does_not_enter` (an illegal target at resolution
  leaves the Aura in the graveyard).
- Scenario: `tricerules-core/tests/scenario/q146_batch_a.rs`; registry:
  `tricerules-cards/tests/q146_batch_a.rs` (identity, fingerprints, attach union, untap lock and
  entry trigger).
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`.

## Evidence

- Intended red with the simplest canary absent: `MissingCard("ice_over")`, exit 101 —
  `build/campaign/queue-v146/evidence/q146-canary-red.log`.
- Focused green after implementation: scenario **9/9**, registry **4/4**
  (`q146-scenario-green.log`, `q146-registry-green.log`).
- Preflight: formatting check, focused Clippy, direct-RON/map evidence, metadata Check and
  `git diff --check` all exit 0 (`q146-fmt.log`, `q146-clippy.log`, `q146-map-evidence.log`,
  `q146-metadata-check.log`, `q146-diff-check.log`). `revalidation.tsv`'s `impl_now=FAIL;
  map_now=FAIL` columns are pre-implementation selection facts.
- Metadata Refresh added exactly 9 fingerprint rows and 9 checklist flips for the batch; no
  unrelated drift (`build/verification-logs/card-data-c11d28ad-68d2-4d86-be7b-eef02afc9dc9/`).

## Review

Round 1 on frozen bundle `review-bundle-q146-03-aura-permanent-lock`
(`9c63d439c7b00ddc9c6d662ab6f3a312ee7a9ad0e7831005f70526fd5ff90a28`): **changes required,
test/evidence only**. The shared Coma Veil fixture ended its controller's turn while targeting
that controller's own artifact, so the artifact would have stayed tapped even without the lock.
The fixture now pre-taps an own artifact, casts the Aura, and advances to that controller's next
upkeep before asserting the lock. The revision also adds the land-target rejection, already-tapped
target, other-untap-effect and stale-target paths. Round 2 delta review on the final bundle
(`{hash_}`) approved the revised fixtures with no blocking defects; optional polish was deferred.

## Batch

Queue-v146 consolidated full gate `verify-865ba493-7516-4c33-864a-2e2bc3a6964c`, exit 0: **13,498 passed / 0 failed / 1 ignored across
21 suites**, covering the three Aura permanent-lock cards of families 01 and 03. Family 02 was ejected for issue #555
before admission. The gate included CardData, the dependency boundary, every package format check,
all-target Clippy and the full Rust suite.

## Blockers and gaps

No blocked card and no partial admission. The artifact-or-creature attach union, attached untap
lock and entry tap are shipped typed entries; the only changes are card data, review maps,
dedicated tests, their two module registrations and the expected generated metadata (nine
fingerprint rows and nine checklist flips).
