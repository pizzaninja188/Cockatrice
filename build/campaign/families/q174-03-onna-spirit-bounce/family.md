# q174-03-onna-spirit-bounce (5 cards)

## Selection

Queue-v174 family 3, five cards. The stable typed shape is a Spirit creature with two
triggered abilities: a mandatory `WhenSelfEntersBattlefield` ETB ability matching its printed
payload and a second optional `WheneverPlayerCastsSpell(caster: Controller, filter: any_of
[required_subtypes: ["Spirit"], required_subtypes: ["Arcane"]])` ability whose effect is
`ReturnToOwnersHand(subject: Source)` with `may: true`. Printed ETB payloads: Haru-Onna draws
one card, Kemuri-Onna makes target player discard a card, Kiri-Onna returns target creature to
its owner's hand, Nikko-Onna destroys target enchantment and Yuki-Onna destroys target artifact.
Shipped analogues: Scholar of Stars ETB draw, Mind Ravel target-player discard, Separatist
Voidmage creature bounce, Druid Lyrist enchantment destroy, Verdigris artifact destroy, and
Guardian of Solitude's Spirit-or-Arcane cast filter with optional self return. No new typed
contract, engine, protobuf, relay or client change.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v174/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v174/families/q174-03-onna-spirit-bounce/`.

## Exact cards

| Oracle ID | Card | Mana | Type line | P/T | Oracle text |
|---|---|---|---|---|---|
| fead5048-3ce5-46d9-9c04-0a52f1554030 | Haru-Onna | {3}{G} | Creature — Spirit | 2/1 | When this creature enters, draw a card. / Whenever you cast a Spirit or Arcane spell, you may return this creature to its owner's hand. |
| 54db986e-cf8a-4d2c-8ce9-13da11b11464 | Kemuri-Onna | {4}{B} | Creature — Spirit | 3/3 | When this creature enters, target player discards a card. / Whenever you cast a Spirit or Arcane spell, you may return this creature to its owner's hand. |
| e09661d4-858b-43a8-b6a4-ba76f7a69777 | Kiri-Onna | {4}{U} | Creature — Spirit | 2/2 | When this creature enters, return target creature to its owner's hand. / Whenever you cast a Spirit or Arcane spell, you may return this creature to its owner's hand. |
| f5cf3f74-e497-46d0-acfb-3b57ee27a314 | Nikko-Onna | {2}{W} | Creature — Spirit | 2/2 | When this creature enters, destroy target enchantment. / Whenever you cast a Spirit or Arcane spell, you may return this creature to its owner's hand. |
| 8f867a2c-f17b-4608-bca7-5b49d1387bc7 | Yuki-Onna | {3}{R} | Creature — Spirit | 3/1 | When this creature enters, destroy target artifact. / Whenever you cast a Spirit or Arcane spell, you may return this creature to its owner's hand. |

Pinned inputs: bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Haru-Onna 0, Kemuri-Onna 0, Kiri-Onna 1 (2005-06-01: if there are no other creatures on the
battlefield as Kiri-Onna enters, you must target Kiri-Onna with its own ability), Nikko-Onna 0,
Yuki-Onna 0.

## Rulings and rules

CR 603.6a (enters-the-battlefield trigger), CR 603.2/603.3 (trigger on cast is put on the stack
and resolves independently of the spell), CR 601.2i (cast event), CR 115.1/115.4 (targeting a
creature or player), CR 608.2b (stale illegal target), CR 121.1 (draw a card), CR 701.9a-b
(a player discards a card they choose), CR 701.8a (destroy), CR 400.3 (return to owner's hand),
CR 400.7 (a returned card becomes a new object) and CR 205.3 (Spirit creature and Arcane spell
subtypes used by the cast filter).

Every printed clause is **EXERCISED** by actual-card scenario evidence:

- All five cast at their exact printed costs (`{3}{G}`, `{4}{B}`, `{4}{U}`, `{2}{W}`, `{3}{R}`),
  leave no mana in the pool, and enter with their printed 2/1, 3/3, 2/2, 2/2 and 3/1 bodies.
- Every ETB trigger is mandatory and matches the printed payload: Haru draws exactly one;
  Kemuri targets a player (controller or opponent) who chooses and discards exactly one card
  from their own hand while keeping the other (private choice, no public reveal); Kiri returns
  any target creature (self or opponent's) to its owner's hand and with no other creature must
  target Kiri-Onna itself (pinned ruling); Nikko destroys target enchantment to its owner's
  graveyard; Yuki destroys target artifact to its owner's graveyard. Restricted ETB targets
  reject a non-player/non-creature/non-enchantment/non-artifact atomically, and stale ETB
  targets do nothing.
- Each Onna's optional cast trigger fires on its controller's Spirit spell (Child of Thorns) and
  Arcane spell (Rend Flesh), returns the source to its owner's hand if accepted, keeps it on the
  battlefield if declined, and is a no-op if the source already left before resolution.
  (Arcane/non-type/opponent-cast/stale-source scenarios execute on Haru-Onna; the registry test
  pins the identical filter/source shape for all five.)
- The optional return does not trigger on non-Spirit/non-Arcane spells or on an opponent's
  Spirit cast.

## The stable typed shape

Each card has no keywords, spell effects, spell keywords, cost modifiers, additional costs,
static abilities or activated abilities, and exactly two `triggered_abilities` in printed line
order. Line 1 maps to `/faces/0/triggered_abilities/0` with `trigger: WhenSelfEntersBattlefield`
and `may: false`; line 2 maps to `/faces/0/triggered_abilities/1` with
`trigger: WheneverPlayerCastsSpell(caster: Controller, filter: any_of(Spirit, Arcane))`,
`effect: [ReturnToOwnersHand(subject: Source)]`, `may: true` and no targeting. Kemuri's ETB
uses `ChooseHandCards(action: Discard, count: 1, target: AnyPlayer)` with a mandatory 1..1
player target group and `chooser: AffectedPlayer`; Kiri's ETB uses `ReturnToOwnersHand(subject:
Chosen(AnyPermanent with kind Creature))` with a 1..1 creature target group; Nikko and Yuki use
`Destroy(subject: Chosen(AnyPermanent with permanent_types Enchantment / Artifact))` with a
1..1 target group; Haru's draw has no target. Each review map covers both printed lines,
including the ETB `targeting` path where present, and declares the exact primitive symbols.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Haru-Onna | Scholar of Stars ETB draw + Guardian of Solitude cast trigger | `{3}{G}` 2/1 Spirit; ETB draws one; optional self return on Spirit/Arcane cast |
| Kemuri-Onna | Mind Ravel target-player discard + Guardian of Solitude cast trigger | `{4}{B}` 3/3 Spirit; ETB target player discards one; optional self return |
| Kiri-Onna | Separatist Voidmage targeted bounce + Guardian of Solitude cast trigger | `{4}{U}` 2/2 Spirit; ETB returns target creature; optional self return; pinned self-target ruling |
| Nikko-Onna | Druid Lyrist enchantment destroy + Guardian of Solitude cast trigger | `{2}{W}` 2/2 Spirit; ETB destroys target enchantment; optional self return |
| Yuki-Onna | Verdigris artifact destroy + Guardian of Solitude cast trigger | `{3}{R}` 3/1 Spirit; ETB destroys target artifact; optional self return |

## Canaries and tests

- Simplest canary: **Haru-Onna** — casts `{3}{G}`, is a 2/1 Spirit, draws one on entry and
  returns itself to hand when accepting the optional trigger on a Spirit cast.
- Hardest canary: **Kiri-Onna** — casts `{4}{U}`, is a 2/2 Spirit and, with no other creatures,
  must target itself for its ETB return (rejecting a player target, accepting self, returning to
  hand).
- Remaining three cards: Kemuri-Onna, Nikko-Onna and Yuki-Onna.
- `scenario q174_batch_a::q174_canary_onnas_simplest_haru_onna_draws_and_bounces_on_spirit_cast`
- `scenario q174_batch_a::q174_canary_onnas_hardest_kiri_onna_targets_itself_when_alone`
- `scenario q174_batch_a::q174_onnas_cast_at_printed_costs_bodies_and_etb_effects`
- `scenario q174_batch_a::q174_onnas_etb_targets_allow_self_or_opponent_scope_and_stale_targets`
- `scenario q174_batch_a::q174_onnas_spirit_or_arcane_cast_returns_each_creature_optional`
- `scenario q174_batch_a::q174_onnas_arcane_triggers_and_other_spells_do_not`
- `scenario q174_batch_a::q174_onnas_trigger_only_for_their_controllers_casts`
- `scenario q174_batch_a::q174_onnas_optional_bounce_is_a_noop_when_source_already_left`
- `mechanic_registry::q174_batch_a::q174_batch_identity_matches_the_pinned_bulk`
- `mechanic_registry::q174_batch_a::q174_onnas_match_printed_etb_and_cast_triggers`
- `mechanic_registry::q174_batch_a::q174_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary red (`../../queue-v174/evidence/q174-red-canaries.log`, exit 101): all six
  simplest/hardest canaries failed with `MissingCard` before any q174 definition existed.
- Focused scenario green (`scenario-tests.log`, exit 0): **32/32**; focused registry green
  (`registry-tests.log`, exit 0): **5/5**.
- Preparation (`../../queue-v174/evidence/evidence-preparation.log`, exit 0): all workspace
  formatting checks, canonical card IDs, card conformance baseline, all 37 exact focused tests,
  authoring lint with `-D warnings`, 19 direct-RON review maps with executable test references,
  and idempotent metadata Refresh. Earlier attempts are retained
  (`evidence-preparation-attempt1..3.log` / `.exit`).
- Metadata Refresh (`metadata-refresh.log`, exit 0): 19 fingerprint rows and 19 checklist flips
  across the batch; no unrelated fingerprint, fragment or checklist drift.
- Presentation audit (`presentation-audit.log`, exit 0): PASS `problems: 0`; `git diff --check`
  PASS (`diff-check.log`, exit 0); map-evidence subset PASS for the 19 maps
  (`map-evidence-subset.log`, exit 0).
- Round 1 independent review required actual-card evidence additions (no definition, identity,
  map-identity or metadata defect): restricted ETB wrong-kind target rejections, exact cast-cost
  pool assertions for all five Onna, two-card private Kemuri discard with an unchosen card kept,
  and owner-graveyard assertions for Nikko/Yuki destroys. Focused/preparation rerun green; delta
  review and combined batch gate pending.

## Presentation, privacy, targets and choices

All ten source-line mappings are in the review maps. ETB triggers use public target selection
where printed (player for Kemuri, public creature/permanent objects for Kiri/Nikko/Yuki) and
the shared stale-target recheck; Kemuri's discard is a private-to-target player choice among
that player's own hand cards with the discarded card publicly moved to the graveyard. The cast
trigger is a public optional resolution choice controlling only the source's return to its
owner's hand. No new interactive, networking, privacy or physical-identity surface exists
beyond these shared prompts; manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 603.6a, 603.2/603.3, 601.2i, 115.1/115.4, 608.2b,
121.1, 701.9a-b, 701.8a, 400.3, 400.7 and 205.3. No production engine, protobuf, relay or
client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q174-03-onna-spirit-bounce`, SHA-256
`341e3c88dbec08484f49c2de3660f7df49c4b3e47e2e67e80606de69ed3d161e`): **changes required
(evidence only)** — missing wrong-kind target rejection paths for Kemuri/Kiri/Nikko/Yuki ETB
triggers, missing exact cast-cost pool assertions for Kemuri/Nikko/Yuki, single-card hands unable
to prove Kemuri discards exactly one private card, and missing owner-graveyard assertions for
Nikko/Yuki destroys. No definition, identity, map-identity or metadata defect was found. Round 2
delta review (frozen bundle `round2-delta-review-bundle-q174-03-onna-spirit-bounce`, SHA-256
`c4c04ff21754d0170c30c4b2a279d28dfd205b51c8e50f31d9e28611dbd789c0`): **APPROVED for reviewed
semantics**, no blocking defects. The extended scenario assertions now reject wrong-kind targets
atomically (preserving the pending trigger), assert zero leftover mana for all five casts, use
two-card hands with `public_reveal.is_none()` and an unchosen card kept for Kemuri, and assert
owner-graveyard destinations; definitions, maps, registry tests, fingerprints and metadata were
unchanged across the delta. Accepted non-blocking observations (no product bytes changed): the
unused `payment` tuple / `let _ = payment;` in the optional-return scenario; shared
arcane/non-type/opponent-cast/stale-source branches execute on Haru-Onna while the registry test
pins the identical filter/source shape for all five; and the Onna map fixture `covers` text was
not expanded for the new illegal-target/exact-destination assertions (test references remain
valid and executable).

Batch gate `verify-344c4782-4be8-456a-86d7-c3acb846e4bb` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate covering
`q174-01-rebound-spells`..`q174-03-onna-spirit-bounce` (19 cards): CardData, the dependency
boundary, every package format check, all-target Clippy and the full Rust suite.
**14,105 passed / 0 failed / 1 ignored across 21 suites** (the 14,068 q173 baseline plus 37 new
q174 tests: 32 scenario, 5 registry). Logs:
`build/campaign/queue-v174/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-344c4782-4be8-456a-86d7-c3acb846e4bb/summary.json`. Product commit
`7e593d646e2c12805e8a2d52ff7f663918265ef2`; remote `origin/card-campaign` matched that SHA after
the push. Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or
physical-identity surface changed.
