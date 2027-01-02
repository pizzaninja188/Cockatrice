# Card authoring guide

This is the canonical workflow for adding or changing cards in the ruled `tricerules` registry.
It covers source research, implementation-tier selection, RON and typed engine authoring,
presentation metadata, partial-card tracking, generation, and completion checks.

Repository-level authority, architecture, and verification rules still apply. Follow
[`tricerules/AGENTS.md`](../../AGENTS.md) and use
[`docs/AGENT-VERIFICATION.md`](../../../docs/AGENT-VERIFICATION.md) as the command source of truth.

Execution order lives in [AUTHORING-WORKFLOW.md](../../../docs/AUTHORING-WORKFLOW.md).
This document is the card-specific reference. Routine authoring starts from a shipped analogue and
its assertions; consult only sections needed for unfamiliar rules or the new card's differences.
Do not reload opening sections, recipes or examples for every card. Current campaign policy owns
model settings; this reference does not start or resume a migration.

## 1. Research before editing

Never implement a card from memory. Reuse saved exact Oracle records, rulings (including an empty
list) and official CR evidence when their provenance, freshness and applicability are established
for the current task. Do not refetch or rebuild that research solely for a handoff or another card
in the same batch. Fetch missing/stale records and resolve changed rules or uncertain applicability
before relying on them. For source research not already covered:

1. Fetch the exact Scryfall card with a descriptive `User-Agent`.
2. Fetch the card's `rulings_uri`, even when no ruling is expected to change the implementation.
3. Verify `name`, layout and faces, `mana_cost`, `type_line`, power/toughness or loyalty/defense,
   complete Oracle text, and relevant rulings.
4. Verify exact Comprehensive Rules numbers and quotations against the current official rules.
5. If the name is ambiguous, the lookup fails, or authoritative sources disagree, stop before
   writing RON or Rust.

PowerShell lookup:

```powershell
$headers = @{ 'User-Agent' = 'CockatriceFork/1.0'; 'Accept' = 'application/json' }
$card = Invoke-RestMethod `
  -Uri 'https://api.scryfall.com/cards/named?exact=Howling%20Mine' `
  -Headers $headers
$rulings = Invoke-RestMethod -Uri $card.rulings_uri -Headers $headers
```

Oracle governs card-specific behavior; the Comprehensive Rules govern the mechanics. Record the
governing concepts and any intentional simplification or deferral in the implementation or its
verification evidence. Do not substitute Oracle Tagger classifications for reading the card.

### Find implemented analogues

Routine authoring defaults to copying and adapting the closest shipped card or ability, preferably
a complete matching composition, with its relevant test assertions. Keep its valid
representation; copying does not require converting primitive lists to Programs or the reverse.
Search local definitions and tests by card name, effect, cost or target shape. When
the analogue is not obvious, use [Scryfall](https://scryfall.com/) Oracle-text searches or
[Scryfall Tagger](https://tagger.scryfall.com/) functional categories to discover candidates, then
match those candidates against the implemented registry. Search across formats for examples;
this does not authorize admitting cards outside the campaign's scope. External discovery is useful
when it fills a gap, not a mandatory extra search after a suitable implemented example is found.

Inspect the analogue's exact typed definition and the assertions in its cited tests before copying
the relevant structure. Compare every face and clause, costs, targets and player scope, quantities,
timing, choices, identity, tokens and presentation requirements against the new card's Oracle and
rulings. Tag membership, similar wording, a registry entry or a nearby test name is a discovery
lead, not proof that these details match. `card-author search` and `prepare` rank nearby
definitions as another navigation aid, not mechanical-equivalence evidence.

Keep routine preflight concise: **copy from; differences; reused evidence; distinguishing tests;
remaining gaps**, once in the existing task/batch record. Reuse supplied exact source, analogue,
test and command paths instead of repeating discovery or preparation. Inspect relevant assertions,
not entire test suites or API files. Reuse reviewed evidence for unchanged behavior; investigate
differences and material uncertainty. Check copied identity, mappings and source comments as well
as mechanics. A missing new-card definition or scenario is ordinary authoring work, not by itself
a runtime blocker; identify a concrete missing semantic contract. An unassessed composition still
needs assessment, actual-card execution evidence and independent review before admission.

## 2. Authority boundary

There are two card databases, and they must not be mixed:

| Database | Owner | Purpose |
|---|---|---|
| `cards.xml` and external Oracle/Scryfall data | Cockatrice client and freeform | Display, images, names, type lines, and search |
| `tricerules-cards` data and typed primitives | Rules engine | Costs, legality, targets, characteristics, abilities, and effects |

- RON and Rust are authoritative for every ruled mechanical decision.
- External Oracle data supplies presentation wording only. The engine, relay, and client must not
  infer legality or resolution from it.
- Decks cross IPC by Oracle name, but `CardRegistry` resolves them to engine-owned card identity.
  Keep the card definition ID, face ID, Oracle name, physical object ID, and client card ID distinct.
- Rules RON contains no copied Oracle display prose.
- An unimplemented mainboard card must continue to block ruled game start through `ValidateDeck`;
  never add a silent casual fallback.

### Format scope and rules correctness

Format legality controls campaign selection, not engine semantics. Implement reusable primitives
according to the rules behavior they represent, without format-specific assumptions. Verify
relevant interactions beyond the selected cohort when they could expose an incomplete
implementation. Passing the selected cards' tests does not establish correctness for every
consumer of a primitive. Use concrete non-Standard examples or regressions when they reveal a
relevant distinction; this does not require authoring unrelated cards or exhaustively searching
the corpus. Preserve format-specific rules where the rules themselves require them.

Campaign instructions set the coverage priority and permission to include additional cards.
Any admitted card still requires complete-card preflight, review, and applicable semantic evidence.
When a campaign admits cards outside its target format, report target-format and broader coverage
separately; broader additions do not satisfy missing target-format coverage.

## 3. Choose the lowest implementation tier

Use the lowest tier that completely expresses the behavior:

1. **Generated data:** supported vanilla and french-vanilla cards from the pinned Scryfall bulk
   input.
2. **Hand-authored data:** RON under `tricerules-cards/data/`, using existing typed primitives.
3. **Generic primitive:** widen or add a typed effect, trigger, cost, condition, filter, or keyword
   when static parameters can describe the behavior.
4. **Engine capability:** add typed rules semantics only when the existing data model cannot
   express the required behavior; do not add card-specific resolution handlers.

Before adding a primitive, name at least two real cards or two distinct mechanics it supports.
Generalize only for demonstrated uses. If only the motivating card fits, justify the necessary
specialized behavior rather than adding speculative parameters. A second real use is evidence that
the primitive should be reusable, while unique behavior needs a narrow, explicit contract.

`SpellEffectKind` is shared by spells, activated abilities, and triggered abilities. Prefer a
reusable typed effect over a card-specific path. `TargetKind::Self_` binds the source without
targeting under CR 115 and is invalid in spell effects; do not treat every effect subject as a
chosen target.

Activated and triggered abilities share `source_zone` (CR 113.6), defaulting to `Battlefield`. A
printed triggered ability that returns "this card from your graveyard" uses `source_zone: Graveyard`
(CR 113.6k/m): it observes its trigger only while the card is in its owner's graveyard, its owner
controls it (CR 108.4a), and the battlefield copy never fires it. Graveyard triggers admit
phase-beginning, crime, `WheneverControllerAttacks` and `WhenSelfCycled` conditions and reject trigger limits.
`source_zone: Exile` is only for a becomes-plotted trigger (see Plot below).
`PutAbilitySourceOntoBattlefield()` returns the exact source if it has not changed zones since it
triggered or was activated (CR 400.7), as a flat effect or, for a trigger, in a `Choose` payment
branch. `entry_counters: [(counter: Finality, count: 1)]` is "with a finality counter on it"
(CR 614.1c): Balustrade Wurm, Resurrected Cultist and Uchbenbak use it on an activated ability with
`source_zone: Graveyard`, their delirium or descend check in `conditions`, and `SorcerySpeed`;
`PutAbilitySourceOntoBattlefieldTappedAndAttacking` does the same tapped and attacking, with its
controller choosing the player, planeswalker or battle as it enters (CR 508.4). "Whenever you attack
with one or more Rats" is `WheneverControllerAttacks(min_attackers: Some(1), attacker_filter: ...)`;
the bounds count only matching attackers. Flamewake Phoenix, Darklight Phoenix, Forsaken Miner and
Persistent Marshstalker are the shipped examples. Granted, delayed and emblem abilities keep the
battlefield default.

"Whenever you attack a player with one or more creatures with power 4 or greater" is
`WheneverControllerAttacks(min_attackers: Some(1), attacker_filter: Some((power: Some(AtLeast(4)))),
each_attacked_player: true)` (Bitter Work). It triggers once for each player attacked, counts only the
creatures attacking that player, and supplies that player as the defending player. Creatures attacking
planeswalkers and battles don't count (CR 508.3e).

"Whenever this creature attacks for the first time each turn" is
`WheneverSelfAttacks(minimum_other_attackers: 0, first_time_each_turn: true)`. It matches only the
incarnation's first attack declaration of the turn, so a first attack whose intervening-if fails
(Delirium below four card types) still makes later attacks that turn ineligible. Never express it
with `max_triggers_per_turn` or `triggers_only_once`, which count resolved triggers instead.

Training (CR 702.149a) is `WheneverSelfAttacks(minimum_other_attackers: 1, others_have_greater_power:
true)` with a +1/+1 counter on `Source` (Vikya, Scorching Stalwart). The flag makes the minimum count
only other attackers whose power is greater than this creature's as attackers are declared.

"You may [do something]. Do this only once each turn" is `may: true, once_each_turn_action: true`
(Baron Strucker, HYDRA Overlord). Every trigger still goes on the stack; choosing to do it spends
the turn's use, and declining keeps it available for the next trigger. The action may have targets
(The Sensational She-Hulk) if at least one is required: they are chosen as the ability goes on the
stack, and the choice is still made on resolution (CR 603.5).

"Whenever you waterbend, earthbend, firebend, or airbend" is `WheneverPlayerBends(player:
Controller)`. The condition `ForPlayers(.., predicate: BentAllElementsThisTurn)` reads the turn
history, including actions from before the permanent entered (Avatar Aang). An airbend instruction
is `ExileWithOwnerCastPermission(.., airbend: true)`.

"If you cast it" on an enters trigger is `intervening_if: Some(TriggerObjectWasCastByController)`
(The Sibsig Ceremony).

Valiant ("whenever this creature becomes the target of a spell or ability you control for the first
time each turn") is `WheneverSelfBecomesTarget(source: SpellOrAbility, source_controller: Controller,
first_time_each_turn: true)`. Turn history keeps each committed targeting of a permanent, so only an
earlier targeting that matches the same `source` and `source_controller` uses up the turn: an
opponent's spell, a cancelled cast or a previous incarnation of the permanent does not. Flowerfoot
Swordmaster is the shipped example.

"Target creature you control other than that creature", in an ability whose trigger supplies that
creature, is the target filter's `excluded_objects: [TriggerObject]` (Pawpatch Recruit). It is
rejected where nothing supplies the object: spells, activated abilities, costs, untargeted choices
and triggers with no single trigger object.

"After this phase, there is an additional combat phase" is the effect `AdditionalCombatPhase()`
(CR 500.8): the engine adds the combat directly after the phase in which it resolves, most recent
first, and the turn's ordinary phases resume afterwards. An illegal-target ability adds nothing.
Fear of Missing Out and Aurelia, the Warleader are the shipped examples. "After this main phase"
is `after: ThisMainPhase`, which adds nothing when it resolves outside a main phase; "followed by
an additional main phase" is `followed_by_main_phase: true` (Seize the Day). An added main phase
is postcombat and counts toward `AtBeginningOfSecondMainPhase`, which fires only on the turn's
actual second main phase (CR 505.1b). "If it's the first combat phase of the turn" is
`CurrentPhase(phase: FirstCombatPhaseOfTurn)` (Genji Glove, Raph & Leo, Sibling Rivals); "if it's
a main phase" and "if it's your combat phase" are `CurrentPhase(phase: MainPhase | CombatPhase)`,
inside `AllOf` with `ActivePlayer(players: Controller)` for "your"; the same condition may wrap the
effect itself in a `Conditional` when the rest of the text applies anyway (Great Train Heist).
"After the second main phase this turn" is `after: SecondMainPhase` with a following main phase
(World at War); "there are two additional combat phases" is `count: 2` (Full Throttle).

"At the beginning of that combat, ..." is a subjectless `CreateDelayedTrigger` with the trigger
`AtBeginningOfThatCombat`, right after the one `AdditionalCombatPhase` it names (Moraug, World at
War). "At the beginning of each combat this turn, untap ..." is a `CreateRepeatingDelayedTrigger`
with `AtBeginningOfCombat(player: AnyPlayer)`; "when you next attack this turn" is a subjectless
`CreateDelayedTrigger` with an unfiltered `WheneverControllerAttacks` (All-Out Assault).

"Remove all attacking creatures from combat" is `RemoveAllFromCombat(filter: ...)`. Right after it,
`AdditionalCombatPhase(compels_removed_attackers: true)` makes exactly those creatures attack in the
added combat if able, but not you or your planeswalkers (Illusionist's Gambit).

"Creatures that attacked this turn" is the filter field `attacked_this_turn: Some(true)`.
`OpponentsAttacked(window: ThisTurn | ThisCombat)` counts the opponents you attacked (battlefront,
melee), and `AffectedCreatureAttacksThisTurn` is an `AnthemPt` count of each creature's own attacks
(Moraug). "A [filter] you control attacks alone" is `WheneverControllerAttacks(min_attackers:
Some(1), max_attackers: Some(1), attacker_filter: ...)`: the maximum counts every attacker, whether
it matches or not (Raiyuu).

"Whenever this creature becomes blocked, it gets +2/+2 until end of turn for each creature blocking
it" is `WheneverSelfBecomesBlocked` with a `PumpTarget` whose `scale` has the basis
`Amount(Count(CreaturesBlocking(object: Source)))` (Rabid Elephant). The blockers still in combat are
counted as the ability resolves. "Beyond the first" is an `Affine` with `constant: -1`. `TriggerObject`
counts the blockers of the creature a trigger observed, under the same trigger limits as
`ObjectCharacteristic`; no other object is admitted. A creature that has left combat or the battlefield
counts zero, so never use it for "when it dies, ... for each creature that was blocking it". No trigger
yet observes another creature becoming blocked ("whenever a creature you control becomes blocked"). Use
`WheneverSelfBecomesBlockedByCreature` for "becomes blocked by a creature", which triggers per blocker.

"Only land creatures can attack during that combat phase" is `only_attackers: Some((kind: Creature,
permanent_types: [Land]))` on `AdditionalCombatPhase` (Bumi, Unleashed). It restricts declaring
attackers in the added phase alone (CR 508.1c). The filter reads each creature's own characteristics,
so it can't name a controller or creatures chosen as the effect resolved.

"Activate only during your upkeep" is `conditions: [ActivePlayer(players: Controller),
CurrentPhase(phase: UpkeepStep)]` on the activated ability (Balduvian Hydra).

A printed "At end of combat" trigger is `AtEachEndOfCombat`, any player's (CR 511.2). `AtEndOfCombat`
is only for the delayed "at end of combat" an effect creates. "If this creature attacked or blocked
this combat" is `ObjectAttackedOrBlockedThisCombat(object: Source)`, which stays true after the
creature is removed from combat and is false for one put onto the battlefield attacking (Clockwork
Beast).

"Put up to X counters on this creature. This ability can't cause the total to be greater than N" is
`PutUpToCountersOnSource(counter: ..., count: "X", maximum_total: N)`. The limit holds after counter
replacements such as Doubling Season; other effects may exceed it.

`PreventNextDamage(amount: N, subject: ...)` shields a `Chosen` target or the ability's own `Source`.
Directly before a `CreateDelayedTrigger`, it lets that ability read `Count(DamagePreventedThisWay)`:
what this shield has prevented by the time the delayed ability resolves (Sacred Boon).

"Enchanted creature deals damage equal to its power to its controller" is
`SubjectDealsDamageEqualToPower(subject: AttachedObject, to: SubjectController)`. "If that creature has
three or more +1/+0 counters on it" is a `Quantity` over `AttachedObjectCounterKindCount(counter: ...)`
(Consuming Ferocity). If the Aura left, both use the creature it last enchanted; if that creature left
first, there is none.

"X is the exiled card's mana value", for a card exiled as the ability's cost, is
`CardResultCharacteristicSum(filter: (source: Payment, action: Exile, players: Controller),
characteristic: ManaValue)` (Necropolis).

"End the turn." is the instruction `EndTheTurn` (CR 725.1), in a spell's `spell_effect` or an
ability's `effect` (Time Stop, Ultima, Sundial of the Infinite). Author it where the card prints
it: abilities waiting to go on the stack when it resolves cease to exist, but the resolving object
still finishes its remaining instructions. The engine then exiles it and everything else on the
stack, checks state-based actions without priority, removes creatures from combat and skips to the
cleanup step, past the end step and any added phases. Abilities that trigger during that process
go on the stack in the cleanup step. Never approximate it with counters, phase skips or
`TakeExtraTurns`. "End the combat phase" (CR 725.2, Mandate of Peace) is not yet supported.

"You may play an additional land this turn." is `ExtraLandPlaysThisTurn(count: 1)` and "You may
play up to N additional lands this turn." is `count: N` (CR 305.2), in a spell's `spell_effect` or
an ability's `effect` (Explore, Summer Bloom, Plant Beans, Sword of Forge and Frontier, Hearthhull).
It gives the resolving controller a rule effect that ends in this turn's cleanup step and adds to
other grants and to the static `ExtraLandPlays` (Exploration). No land is played as it resolves,
and a grant made on another player's turn lets nobody play a land (CR 305.3). Author it in printed
order; never use the static form or put a land onto the battlefield for it (CR 305.4).

The [selected implementation examples](capabilities/README.md) are an optional navigation aid,
not a capability inventory or required research step. Use an entry when it helps find an analogue;
if it provides only a loose match, continue directly to definitions and tests. Ordinary authoring
requires neither index hit/miss reporting nor a pilot protocol. Absence from this narrow collection
does not imply lack of runtime support. When relying on an entry, check its boundaries and current
supporting evidence; unrelated freshness warnings do not create a catalogue-wide maintenance task.
Exact source checks and independent review of the new card remain required.

## 4. Author the card definition

For a hand-authored card:

1. Copy `mana_cost` verbatim in Scryfall brace syntax.
2. Represent the exact faces, type line, supertypes, subtypes, colors, and printed numeric
   characteristics.
3. Set the whole-card `id` to `slugify(name)` and give every face stable identity. When another
   game record shares the name (Red Herring and its Mystery Booster 2 playtest card), the
   definition also needs `oracle_id`, the implemented card's Scryfall Oracle id. Select that card
   by Oracle ID and `scaffold` or `clone` writes the pin. Presentation sources, format
   legality and the client's exact-face lookup then select only that identity; a stale pin fails
   metadata collection, and review rejects a map for another identity. Leave it out otherwise.
4. Express mechanics with typed costs, filters, targeting, conditions, abilities, and ordered
   effects. Do not encode rules in comments, labels, or presentation fields.
5. Add the `.ron` anywhere under `tricerules-cards/data/`; `build.rs` discovers it automatically.
   Do not edit a registry list. Name it `portable_file_stem(id)`: ids keep `"` and `:`
   (`kongming,_"sleeping_dragon"`), file names drop them (`kongming,_sleeping_dragon.ron`), and
   `build.rs` rejects non-portable file names.
6. Add a [card row](../../tricerules-core/tests/card_rows/README.md) with independently reviewed
   inputs and expectations. Write a Rust scenario only for a new ability shape, an engine change, an
   untested ruling or interaction, or something a row cannot say. Keep explicit zone, step, priority
   and state assertions; see [reusable semantic evidence](#reusable-semantic-evidence).

Stable IDs use canonical snake_case, remain stable when definitions are reordered, and are not
renumbered after release. Use the specific ID field for each surface:

Condition lists are conjunctive. Use `AnyOf([branch_a, branch_b, ...])` when Oracle gives
alternative conditions for the same effect, as on Hidden Lair and Gathering Place. `AnyOf`
requires at least two distinct, independently valid branches; do not duplicate the surrounding
ability to represent each branch.

| Surface | Stable ID |
|---|---|
| Card face | `face_id` |
| Activated, triggered, static, or characteristic ability | `ability_id` |
| Modal option | `mode_id` |
| Cast-cost group | `group_id` |
| Cast-cost option | `option_id` |
| Resolution branch | `branch_id` |
| Heterogeneous search slot | `slot_id` |
| Restricted-mana rule | `restriction_id` |
| Spell-program instruction | `id` (unique throughout the program tree) |

For Rust engine behavior, reject illegal input with `EngineError::Illegal` rather than panicking.
Keep steps, priority, event-time facts, new-object identity, hidden information, and player roles
explicit. Use player-set-generic logic rather than two-player arithmetic.

### Hybrid Phyrexian costs

`{G/W/P}` (Ajani, Sleeper Agent) and `{G/U/P}` (Tamiyo, Compleated Sage) parse as one
`HybridPhyrexian(ColorPip, ColorPip)` symbol. It is both colors and contributes one mana value.
The payment explicitly selects either component color or two life using the existing indexed
`FlexPipPayment`; mono-Phyrexian costs retain their omitted/default mana branch.
Reject missing hybrid choices, duplicates, incompatible colors, conflicting life/color fields,
and choices outside the active cost. Generic reductions retain indexed zero placeholders;
an alternative cost that removes a symbol accepts no stale printed-cost choice. Committed
life-symbol counts feed Compleated; unrelated life costs do not.

Casting and activation choices are announced before payment. This includes staged opponent-target
and hand-source tapped-creature-return activations: Begin retains the actor-private choice,
Payment uses the normalized locked cost, and Commit cannot replace that choice. Resolution
payments instead carry choices in the current prompt-bound answer and preview. Affordability may
consider all branches, but a payment must validate the explicit hybrid branch. The rules basis is
CR 107.4f, 118.13a-b and 119.4, as recorded in the
[November 6, 2026 rules](https://media.wizards.com/2026/downloads/MagicCompRules%2020261106.pdf).

The [hybrid payment tests](../../tricerules-core/src/engine/payment/hybrid_phyrexian_tests.rs)
exercise synthetic variants of Arena, Urban Retreat and Flameshadow Conjuring's existing
mechanics. Those real cards do not have hybrid Phyrexian costs, and the probes are not registered
cards or native GUI fixtures. Capability coverage does not admit a complete card.

### Finite authored programs

Use a `CardProgram` at one exact resolution owner when its supported ordered actions need explicit
results, nested conditional suspension, or a target group bound to an instruction. The owners are
the card face's `spell_program`, one modal mode's `program`, or one activated/triggered ability's
`program`. A program replaces that owner's legacy effect list. Modal spell and triggered modal
owners are all-authored or all-legacy: when any sibling declares a program, every sibling must
declare one; otherwise their effects stay on ordinary effect-list dispatch. Each authored mode keeps
its own targeting groups and group indices. Do not add a face-level `spell_program` to a modal spell.

At each family checkpoint, inventory its real RON and generator callers before reusing a legacy
signature, then retire that exact path when its last caller moves to the typed contract. Keep shared
rule-transaction state that still has live callers, and use one shared lookup or control-flow walk
when the validated semantics are the same; add specialized runtime state only for a concrete rule
need. Whole-card AST and Oracle-source checks belong in conformance tests unless the runtime
operation itself consumes that metadata. Report production-code changes separately from tests,
documentation and card data so necessary typed-state growth and retired code remain visible.

The exact triggered Equipment ETB profile used by Conductive Machete, Cursed Windbreaker, and
Killer's Mask is `ManifestDread` bound as an optional `ManifestedPermanent` result with cardinality
`0..1`, followed immediately by `AttachEquipment(input: manifested, equipment: Source,
creature: PreviousEffectObject)`. This binding carries the exact permanent incarnation produced by
the entry, so a skipped or empty manifest yields no attach target and a stale Equipment source is a
no-op. This admission does not generalize to other trigger shapes, attach recipients, or the legacy
`Attach` effect. Preserve each owner's printed Equipment modifier and equip cost in its owner
assertions. The runtime has a direct skipped-entry disposition, but the current admitted cards do
not provide a scenario that produces that disposition; report that evidence as deferred rather
than treating ordinary successful entry coverage as proof of it.

For token-cohort attachment, bind a `CreateTokens` result as `CreatedTokenBatch(0..*)` and consume
that exact same-block `CreateTokens` result with
`AttachEquipment(input: created_tokens, equipment: Source, creature: PreviousEffectObjects)`.
"Create a token, then put counters on that token" binds the same way with
`PutCounters(subject: PreviousEffectObjects, ...)` (Outlaw Stitcher).
"Create a token. It gains haste until end of turn" passes the same batch to
`ApplyPermanentModifier(subject: PreviousEffectObjects, modifier: GrantKeywords([Haste]), duration:
UntilEndOfTurn)` (Krenko, Baron of Tin Street).
An intervening resultless instruction is allowed. The receipt is the complete
replacement-expanded cohort, including a completed empty result, with each token's exact object
and generation. The compiler applies the existing `CreateTokens` validity checks and token
registration; token identity, amount, recipient, tapped state and sacrifice timing are not further
restricted by the Equipment-receipt profile. At resolution, an empty cohort does nothing, one legal
creature attaches automatically, and several legal creatures are offered to the current Equipment
controller through the generation-safe chooser. Kyoshi Battle Fan is one consumer of this
structural path. `ManifestDread -> ManifestedPermanent -> AttachEquipment` remains a different
typed receipt, while `AttachEquipment` also supports targeted-subject mechanics on Swordsman and
Sharp Scoundrel.

A `DamageTarget` in a Program has a second result for "excess damage dealt this way" (CR 120.10):
`bind: ["damaged", "excess"]`. It is a count, read with `Count(ProgramInputCount)`, of the damage
past what the permanent could still take: lethal damage after marked damage, 1 if the source has
deathtouch, loyalty, or defense, whichever is least. It is fixed as the damage is dealt, so the
consumer never looks at the creature again. Players take no excess damage. Archaic's Agony exiles
that many cards.

For "if a creature (permanent) dealt damage this way would die this turn, exile it instead", bind
a `DamageTarget` or `DamageAll` result as `DamagedPermanents` and consume it with
`ExileIfWouldDieThisTurn(input: damaged, subject: DealtDamageThisWay(filter))`, where the filter is
`(kind: Creature)` or `(kind: AnyPermanent)`. The receipt holds the exact permanent generations
actually dealt nonzero damage after replacement and prevention (CR 120.3), including through a
parked CR 616 prevention-order choice; players are never members. The consumer is not a target, so
any-target damage keeps its full target group, a fully prevented creature gains nothing, and a
member that already left the battlefield is skipped. Annihilating Fire, Pillar of Flame, Anger of
the Gods and Underworld Fires use this receipt. "If that creature would die this turn" (Lava Coil,
Scorching Dragonfire) is instead the target-bound `subject: Target(filter)` in the same group as
the damage, and survives full prevention; a flat effect list cannot use `DealtDamageThisWay`.

For selected-Equipment attachment, bind the same target group to
`AttachEquipment(equipment: PreviousEffectObject, creature: Chosen(creature))`. A same-block
`ChoosePermanents` instruction must declare `min: 0` or `1`, `max: 1`, and an Equipment filter; its
`EquipmentAttachableTo(ChosenTarget(group, 0))` constraint must reference that attachment's
single-target creature group. Its typed selection receipt remains cardinality `0..1` because no
legal candidate can complete empty. The creature target group may be optional or required and must
have `max: 1`; every bound role must be creature-only. The Equipment selection is not an
additional target (CR 115.10a, 608.2d). This optional-target admission applies to authored
Programs; legacy flat-effect target constraints retain their existing required-singleton rule. A
`GameCondition(ObjectMatches(ChosenTarget(...)))` guard can inspect
that same typed creature reference; target-group existence, index and creature-role checks remain
in `TargetSchema`, including when the target is optional. Card-specific guard logic belongs in the
Program: Vow to Erebor uses a live Dwarf check, while another owner may use a different guard or no
guard. The shared runtime still filters choices with current attachment legality and completes an
empty optional selection without repeating later instructions.

The finite tree has `Perform` leaves and nested `If`/`IfResult`/`Choose` blocks; no loops, jumps or
authored functions. `Choose` consumes no prior result and requires at least one branch; its chooser
is `Controller`, with `SourceController` also admitted for ability Programs and captured
`AffectedPlayer` for triggered ability Programs that supply the required input. An optional `Choose`
may instead ask a targeted opponent, with the costs given below. Its branches must be
either all free or all paid; supported costs are `None`, fixed
nonempty `Mana` without X, fixed nonempty `Waterbend` without X, the fixed one-card
`PutHandCardOnLibraryBottom` cost on a `Controller`-chosen spell branch, the
`ExileGraveyardCards` or `CollectEvidence` cost on an optional `Controller`-chosen spell or ability
branch, a fixed positive-count
`Blight` on a `Controller`-chosen ability branch, a filtered or unfiltered one-card `DiscardCard`
cost on an optional `Controller`-chosen spell or ability branch, one-permanent `SacrificePermanent`
on a `Controller`-chosen ability branch or on a `Controller`-chosen spell branch whose filter is
not `source_only` and has no source relation (`excluded_objects`, `tapped_for_source_keyword`; a
resolving spell has no permanent to name), and
one-permanent `TapPermanents` costs on a `Controller`-chosen ability branch. Blight selects one
creature that
player controls and that
can receive the counters; it is not admitted on spell programs or with other chooser shapes. The
hand-bottom cost is not admitted for ability programs. A Program
sacrifice filter requires every terminal leaf to select a `Creature` or `AnyPermanent` controlled
by `You`; `source_only: true` remains bound to the exact source and cannot use exclusions. With
`source_only: false`, flat filter-level `excluded_objects` remains supported, but exclusions on
`any_of` branches are rejected by typed Programs. The flat `ChooseResolutionBranch` syntax is
retired in full and rejected during deserialization; author resolution-time branches with typed
Program `Choose` instead. A Program tap-cost
filter must be flat, select a `Creature` or `AnyPermanent`
controlled by `You`, and cannot use `any_of` or filter-level `excluded_objects`. The cost-level
`exclude_source: true` instead omits the exact source incarnation (ObjectId plus zone-change
generation), as Gravelgill Scoundrel requires when it taps “another” creature. A candidate must be
untapped for the tap payment (CR 701.26a); this remains an untargeted resolution cost. `Always`, supported
controller-state `GameCondition`, and exact owning spell face/mode `CastCostReceipt` requirements
are admitted; flat-list applicability and card-result requirements are rejected. Branch and
Otherwise bodies use the same recursive finite-program subset, and a binding may join only
compatible explicit yields from every branch and Otherwise exit. Declining an optional choice or a
paid branch follows Otherwise. A cost-free branch whose first instruction is a `Draw` is omitted
when the current draw limit prevents that draw in full, whatever follows it (CR 121.2b); paid branches remain selectable and the
draw operation still applies normal draw limits when it resolves. Common targetless leaves include
`Draw`, `Discard`, `Blight`, `ChoosePermanents`,
`UntapChosenPermanents`, `SelectHandCards`, `PutSelectedHandCardsOnLibraryTop`, `Mill`, `ChooseCard`,
and `GainLife`,
plus ordinary
controller `CreateTokens` without delayed sacrifice. Their bounds, along with other
accepted targetless forms, are described below.

Program `GameCondition` checks used by `If`, `Choose`, and conditional library-search predicates
share one finite live-state validator. A bounded count is `Quantity(count: <CountExpression>,
min: Some(n), max: Some(m))` with signed inclusive bounds (at least one): the same quantity
vocabulary amounts use, read by the same evaluator. Programs admit any public quantity whose
player selectors are Controller, Opponents, or All at the root and every nested `any_of` node, for
example `BattlefieldCreatures`, `BattlefieldPermanents`, `BattlefieldPowerSum`,
`BattlefieldMaximum` and `GraveyardCards` (any `Maximum` aggregate needs a positive `min`; an
empty cohort has no greatest value). `TargetedPlayer`, `AffectedPlayer`, `ChosenTarget`, source-relative counts and
earlier results are unsupported because these conditions do not resolve those bindings.
A per-player fact that is quantified rather than summed is `ForPlayers(players: <ConditionPlayerSet>,
quantifier: Any | All, predicate: <PlayerPredicate>)`, for example raid
`ForPlayers(players: Relative(Controller), quantifier: Any, predicate: AttackedThisTurn)` and Beza's
`ForPlayers(players: Relative(Opponents), quantifier: Any, predicate:
HasMoreThanController(metric: LandCount))`. Predicates are `HasEnduringStory`, `AttackedThisTurn`,
`PermanentLeftBattlefieldThisTurn`, `LifeChangedThisTurn(change)`,
`HasMoreThanController(metric)` and `HasFewerThanController(metric)` (strict: a tie satisfies
neither), and `HasMost(metric)` / `HasFewest(metric)` (no player still in the game has a greater /
smaller value; every tied player qualifies). Only players still in the game are selected (CR 800.4a), each is
checked on their own, and an empty selection is false for both quantifiers.
"For each opponent who ..." counts the same facts instead of quantifying them:
`PlayersMatching(players: <RelativePlayerSet>, predicate: <PlayerPredicate>)`, a count leaf usable
in amounts and `Quantity` conditions. Wojek Investigator investigates
`Count(PlayersMatching(players: Opponents, predicate: HasMoreThanController(metric: HandSize)))`
times; Voice of Many and Birth of the Imperium compare `CreatureCount`, Great Unclean One
`LifeTotal`. It is evaluated when the instruction resolves, never counts a player who left the game
and rejects `TargetedPlayer` (use `ForPlayers` for one chosen player). Kaito's
`PlayersWhoLostLifeThisTurn` stays separate: it also counts players who have since left the game.
"Each player who ..." as an effect's recipient is
`EachPlayerWho(players: <RelativePlayerSet>, predicate: <PlayerPredicate>)`: the players still in
the game satisfying the predicate as the instruction begins to resolve, in APNAP order. No
Witnesses investigates for `EachPlayerWho(players: All, predicate: HasMost(metric: CreatureCount))`
and Tectonic Hellion's `ChooseAndSacrifice` uses `HasMost(metric: LandCount)`. Outpace Oblivion's
`DamagePlayer` uses `LacksMaxSpeed`. Only `Investigate`, `ChooseAndSacrifice` and `DamagePlayer`
admit it today (`SpellEffectKind::admits_each_player_who`); another
effect needs its resolution routed through the engine's shared recipient resolver first.
`validate_live()` performs structural validation; the compiler adds no card-shaped filter
restrictions. Every bounded battlefield count is `Quantity` over a cohort, distinct names included
(see "Cohort counts" below). "Other" relative to a trigger's entering object (Valakut's "five other
Mountains") is the `BattlefieldExcept(filter: .., except: ObservedObject)` cohort, admitted only with
`Count` in an intervening-if whose trigger observes a permanent entry; amounts, static readings and
Programs reject it. Trade Route Envoy is the reviewed
creature-count use:
its mandatory controller `Choose` has one free `Draw(1)` branch and a Source +1/+1-counter
`Otherwise`. Its live condition determines whether a countered controller creature exists; branch
availability also checks whether the free draw instruction can start under the current draw limit.
With that creature still present, Narset's exhausted opponent draw limit makes Envoy's draw branch
unavailable, so `Otherwise` places the counter (CR 101.2, 101.3, 118.3, 614.17b; this is a
reasoned application, not a card-specific ruling). This is not a general rule that every card that does not actually draw
selects `Otherwise`: an available draw with an empty library is still attempted and commits the
library-loss state, and an Abundance replacement suspends/resumes the started draw without
re-running `Choose` or counting as an actual card draw.

A spell Program also admits the resultless
`ExileTopWithPlayPermission` leaf only as `player: Controller`, with `count: 1` or
`count: Count(ProgramInputCount)` over a bound excess-damage count, and with either `duration` (the default until-the-end-of-your-next-turn
window, or `ThisTurn` as on Heroes for Hire). It uses the existing permission operation, keeps ordinary costs and
timing for playing the exiled card, and creates no permission when the library is empty. Impossible
Inferno uses this profile in its Delirium arm. Burning Curiosity and Clockwork
Percussionist remain effect-list consumers of the same operation; Burning Curiosity's `count` is a
`CastCost(...)` amount. Other Program recipients, counts, and ability contexts remain unsupported. Spell-face and modal-spell
programs limit draw/discard recipients to `Controller` or a bound `TargetedPlayer`. Triggered ability programs may also use
`AffectedPlayer` for a draw/discard recipient or as a `Choose` chooser when their trigger supplies
that captured event-time player. For `Draw`, ability programs also admit
`EachOtherPlayerThanAffectedPlayer`, anchored to the same required input; this recipient is not
admitted for other effect kinds. Activated programs do not have that trigger input. Standstill uses
this Program draw form; Zenith Chronicler and Heartwood Storyteller are existing effect-list
analogues. Ability programs admit `Discard(EachOpponent, Exact(1))` as a combined
opponent cohort and the narrow `Discard(EachPlayer, Exact(1))` shape used by Fanatic of the
Harrowing; neither has a fixed aggregate maximum. For an `EachPlayer` result, only an unfiltered
controller `DiscardCount` with `min: Some(1)` and `max: None` is admitted, so the condition tests
whether that ability's controller discarded at least one card. Other cohorts, contexts, quantities
and predicates remain unsupported for this `EachPlayer` projection; controller-produced results
retain their existing predicate rules. This pairs Burglar Rat's player-set discard mechanic with
Gristle Glutton's typed controller discard-count mechanic. A begun ability-owned mandatory
player-set discard continues if its controller leaves; departed rows and their selections are
retired together while the live accepted prefix and its generations remain fixed (CR 101.4, 608.2m,
800.4a). Observer restoration republishes that same transaction with a fresh prompt ID. This runtime
hardening does not admit new syntax; spell, optional and alternative-cost departure behavior is
unchanged. Permanent choosers must be `Controller`; hand-selection counts follow the live Program
amount rule below.
Spell and Ability Programs can author
`Count(BoundCardResultCount(aggregation: ..., card_type: ...))` when a consumer uses an explicitly
bound card-result slot. The compiler takes the producer action and
player set from that exact typed `input` slot, then lowers the marker to an existing
`CountExpression`; do not write a separate `PreviousEffect` filter for this form. A consumer may
name an earlier slot even when a later matching producer exists, and resultless siblings may
intervene.

`GainLife` accepts `aggregation: Total` directly or as the single positive term of
`Affine(constant: 0, ...)`. Its typed producer must have a finite result maximum, and the
coefficient times that maximum must fit in `u32`. `card_type` filters are currently permitted only
for Mill cohorts, target Discard cohorts, privacy-aware `DiscardResult` counts, linked Exile choices
returned to an owner's graveyard, the ability-owned face-up graveyard-to-Exile path, and the exact
chosen-Creature Exile Power profile described below. Hidden or
replacement-sensitive `Destroy` and `Sacrifice` cohorts cannot be filtered; `GainLife` also rejects
`CastPaymentCohort` because its hidden cast-cost discards cannot be safely typed. Gerrard's Verdict
counts only Land cards in its bound target Discard cohort (CR 608.2c, 701.9a–c).

`GainLife.who` defaults to `Controller`, preserving the legacy authored form. In a spell Program,
`ControllerOfTargetGroup(group_index: g)` may name the controller of a singleton group bound to any
one object-target role. It resolves that target's controller from the exact target incarnation's
last-known information if the object leaves or changes generation before the recipient is used
(CR 608.2h). This recipient does not add a target role or restrict the bound role to Creature.

The same authoring marker supports ordered Discard→Draw effects, but Draw must remain unfiltered and
match the bound `DiscardResult` producer and recipient: `Total` pairs a Controller discard with a
Controller draw; `ForAffectedPlayer` pairs an `EachPlayer` discard with an `EachPlayer` draw; and
`MaximumPerPlayer` pairs an `EachPlayer` discard with an `EachPlayer` draw of the greatest individual
discard count. Spell Programs admit `Discard(EachPlayer, AnyNumber)` and `Discard(EachPlayer, All)`
for these profiles. The count uses committed discard entries, including hidden Library-of-Leng
destinations when unfiltered, and never reconstructs physical card identity. A completed empty or
skipped Discard produces a present empty result; an unavailable bound slot is an invariant error.
Flux, Tolarian Winds and Windfall exercise the three count forms respectively (CR 121.2, 608.2c,
701.9a/c, 800.4a/i).

The marker is authoring-only: it requires a supported typed Program consumer and explicit input,
and fails closed in legacy effect lists or if it survives compilation. Existing unmarked
`PreviousEffect` count forms remain supported only under their existing exact typed-input checks;
they are compatibility syntax, not an ambient result lookup.

`GrantKeywordsAll`, and `PumpAll` without a `scale`, are also accepted resultless `Perform` leaves
when the ordinary effect validator accepts their complete `CreatureScopeFilter`. Every untargeted
validated scope can use them in a spell or ability Program. "Creatures target player controls" is a
`TargetedPlayer` controller scope, and each instruction then needs its own `Target` binding to that
player's `1..1` group (Grub's Command). The existing one-shot resolver
snapshots the matching creatures at resolution, grants the keywords in layer 6 for `duration`
(until end of turn by default; `UntilControllerNextTurn` for Elspeth, Storm Slayer), and does
not include later entrants (CR 611.2c, 613.1f, 702.111). Lord Skitter's Butcher uses the
ability Program form for its Menace mode; Overrun and Make a Stand are existing `GrantKeywordsAll`
effect-list analogues. This adds no card admission or runtime operation.

Modal spell modes also admit `GrantKeywords(subject: PreviousEffectObject, ...)` when it consumes an
explicit `ChoosePermanents` result typed as `PermanentSelection` with cardinality `0..1`. The
choice remains `min: 1, max: 1` when a candidate exists; an empty legal set produces no selected
object, so the grant is a no-op. This consumer is spell-only and does not generalize to other
contexts, result types, or cardinalities. Resultless `RemoveAbilitiesAll` and `DestroyAll` are
accepted `Perform` leaves through their ordinary effect validators. Final Showdown demonstrates
these forms with every modal sibling authored as a Program under the all-sibling rule above.

The Program discard cost `DiscardCard(filter: ...)` is admitted on an optional `Controller`-chosen
spell or ability branch with any `CardTypeFilter` or none; it selects one matching card from that
payer's hand, and the branch is unaffordable when no matching card remains. Its choice label and
prompt name the filter ("discard a nonland card"). Hypothesizzle uses `Some(Nonland)` on a spell
branch. Crypt Lurker uses it beside a creature-sacrifice branch, and either paid branch draws one
card. Its pinned Oracle line allows one of the two actions; the 2020-06-23 ruling confirms they
cannot both be performed to draw more than one card. This resolution-time payment follows CR
118.12, discard follows CR 701.9, sacrifice follows CR 701.21a, and a triggered ability on the
stack exists independently of its source (CR 113.7a).

"Target opponent loses 3 life unless they sacrifice a nonland permanent of their choice or discard a
card" is an optional `Choose` whose chooser is `TargetedPlayer(group_index: 0, kind:
OpponentPlayer)`, with a `SacrificePermanent` branch, a `DiscardCard` branch and the `LoseLife` in
`otherwise` (Thornplate Intimidator). The targeted player pays, so `controller: You` in the
sacrifice filter means that player. The filter cannot be `source_only` or name a source relation.
Those two costs are the only ones admitted for that chooser, and other chooser contexts for a
Program `DiscardCard` cost remain unsupported. The
`ResolutionCost::DiscardCard` type remains in use by Ward's separate
`CounterTriggeringStackObjectUnlessPays` Program leaf with `filter: None`; that does not restore
flat `ChooseResolutionBranch` discard support.

A Program `ExileGraveyardCards(count: n, filter: ...)` cost is admitted on an optional
`Controller`-chosen spell or ability branch. It exiles exactly `count` cards (default one, never
zero) that match the optional `ZoneCardFilter` from that controller's graveyard, and the branch is
unaffordable with fewer. The resolving object's controller remains the payer (CR 118.12). Heated
Argument uses the one-card form. "You may forage" (CR 701.61a) is an optional `Choose` with an
`ExileGraveyardCards(count: 3)` branch and a `SacrificePermanent` branch whose filter requires the
`Food` subtype, both performing the "if you do" part (Bushy Bodyguard).
The legacy flat `ChooseResolutionBranch` form of this cost is retired; author it only in the typed
Program `Choose` shape above.

Collect evidence N (CR 701.59a) is never written as an exile cost. Use its own typed cost wherever a
card collects evidence: `CastCostOptionDef::CollectEvidence` for an additional cost,
`AbilityCost::CollectEvidence(minimum: n)` for an activation cost, and
`ResolutionCost::CollectEvidence(minimum: n)` on an optional `Controller`-chosen Program branch for
"you may collect evidence N". All three exile any number of the player's graveyard cards with total
mana value N or more, are unavailable below that total, and fire `WheneverYouCollectEvidence` once.
Evidence Examiner uses the resolving form and the trigger.

`DamagePlayer(amount: Fixed(...), who: ControllerOfTargetGroup(g))` is a fixed-amount,
non-targeting spell-program input. It is admitted only when group `g` is a singleton bound to that
Program's `Creature` `DamageTarget` role. It adds no target role; while the exact target incarnation
remains on the battlefield at its expected generation, the recipient is its current controller;
after it leaves or changes generation, the recipient is its generation-specific last-known
controller (CR 608.2h). Heated Argument uses this rider. Chandra's Outrage is the exact
reference-only `DamagePlayer` leaf analogue (4 damage to a target creature, then 2 to that
creature's controller); it is not ported by this subset. The untargeted
`DamagePlayer(amount: Fixed(n), who: EachOpponent)` form is admitted on spell and ability Programs,
for positive `n`. It creates no target role and applies ordinary noncombat damage to the spell
controller's current opponents with normal replacement, trigger, and resume behavior (CR 101.4,
120.3a). Grab the Prize uses 2; this reuses the existing `DamagePlayer` operation also used by
Boltwave, Boggart Cursecrafter, and Guttersnipe on their current effect-list surfaces. Zero, X,
ability-owned, and other recipient forms are not admitted by this shape.

`ImportCastPayment` is a no-input spell-Program instruction that binds one typed
`CastPaymentCohort(Discard, 1..1)`. Registry admission requires a nonmodal instant or sorcery face
whose `additional_costs` is exactly `[DiscardCard]`, with no cast-cost groups, prototype,
flashback, harmonize, mayhem, warp, sneak, instant-speed cast cost, or cost modifier. It cannot be used by
ability or modal Programs or with another cost profile. At resolution start, input preflight checks
for exactly one canonical discard `ActionFacts` entry before instruction zero, even when the import
is nested. Its compiled slot retains the `CastPaymentCohort` descriptor while runtime stores the
cloned action-time receipt in the existing `ProgramValue::CardResultCohort`. It does not pay again,
re-read card characteristics, or require the original payer to remain live. A spell copy retains
the receipt, including when the original payer has left (CR 118.8, 601.2h, 707.10). Grab the Prize
uses this narrow import because its resolution condition reads the card paid for its mandatory
discard cost; other cast-payment profiles remain outside the admitted shape.
Ability-program `Choose` may also use `SourceController`. The chooser is captured from the exact
current source incarnation, or its last-known controller after it leaves, when the offer is made;
that captured player remains the original chooser throughout the occurrence. A paid branch keeps
that original chooser as its payer through payment and any counter-replacement prompts; payment
cannot be transferred to a delegate. If the payer leaves, `Otherwise` can run only when another
player's owning resolution survives. In the admitted `Controller`-chosen Blight shape, the payer
also controls the triggered stack object: departure removes it under CR 800.4a, without entering
either the paid body or `Otherwise`. A cost-payment choice is never delegated (CR 800.4f).

An ability-program `Choose` may use `AffectedPlayer` only when its triggering ability captures that
player. Registry validation requires `TriggerAffectedPlayer`; a missing value fails before
instruction zero. The captured actor remains the chooser unless that player has left before the
ability resolves or while its choice is parked. The engine then delegates only the pending decision
and publishes a fresh prompt for the selected live player (CR 800.4g). Resolution prompt IDs are
scoped to each deciding player, so stale-answer checks compare the submitting actor with that
actor's prompt ID. Delegation does not change the ability controller or any compiled cost payer.

For an ability `Choose` Blight payment,
counter replacements finish before the cost transaction commits. CR 614.16 governs when an
earlier replacement makes an effect-created-counter replacement apply; the affected permanent's
controller chooses applicable replacements one at a time, repeating the check after each (CR
616.1e-f). The selected body and the remainder of the resolving program finish before
state-based actions are checked (CR 704.4).
The ordinary `CreateTokens(..., who: SourceController)` leaf instead chooses its recipient when the
effect resolves, so a later source control change can make that recipient differ from the earlier
chooser. Ability Programs also admit fixed-positive `PutCounters` and `RemoveCounters` on `Source`
as ordinary effects, plus the existing resultless `RemoveAllCounters` shape, for validated counter
kinds. Replicating Ring and Lavabrink Floodgates use source-counter placement and threshold checks;
Replicating Ring and Lightning Coils use removal of all counters of one kind. Omitting
`RemoveAllCounters`'s `counter` removes every kind; Perfect Intimidation and Vampire Hexmage use
that form on an ordinary `Chosen` permanent target. `EffectsApplicable`
is still admitted only on an ability `Choose` branch whose complete body is one resultless,
positive fixed `PutCounters(counter, Source)` operation for a validated counter kind. The engine
checks whether that exact source incarnation can receive the counters both when the menu is offered
and when a branch answer is validated. A mandatory choice with exactly one live cost-free branch
enters it automatically and logs the selection; optional choices and paid branches still receive
prompts.
For `PutHandCardOnLibraryBottom`, the chooser privately
selects one current hand card; if it is a declared Commander, its owner chooses Command zone or Library.
For `SacrificePermanent` and the one-permanent `TapPermanents` cost, the parked occurrence retains
its original `Controller` payer and candidate ObjectIds with their zone-change generations. The
engine revalidates the selected candidate's incarnation, filter, and control before committing the
shared cost transaction; a source-only sacrifice or `exclude_source` tap remains tied to that exact
source incarnation. `Choose.optional` controls both branch selection and permanent-cost payment. A
mandatory (`optional: false`) permanent-cost offer requires its one object and rejects Decline or
an empty selection; an optional cost may be declined and then follows `Otherwise` once. A cost with
no current candidate is omitted; if no branch remains selectable, `Otherwise` runs once. A departed candidate
owner loses their objects under CR 800.4a, after which the
surviving payer receives a refreshed candidate offer. If the ability controller/payer leaves while
their triggered ability is resolving, CR 800.4a removes that stack object; neither the cost nor its
branch body or `Otherwise` resolves. A Finality counter can replace the graveyard destination with
Exile (CR 122.1h) without undoing the selected sacrifice payment or preventing its paid body. If a
declared Commander is sacrificed into a graveyard, the search branch and parent tail finish before
the CR 903.9a state-based action is checked (CR 704.4). If a hand-bound library search finds a
Commander, its owner makes the CR 903.9b Command-zone-or-Hand choice before movement, then the same
search continuation completes.
**Cohort counts.** Battlefield and graveyard counts share one model: `Cohort(cohort, aggregate)`.
A cohort is `Battlefield(<BattlefieldPermanentFilter>)`, `Graveyard(owners, filter)` or
`Union([<two or more single-zone cohorts>])`; an aggregate is `Count`, `DistinctNames`,
`DistinctCardTypes`, `DistinctPermanentTypes`, `DistinctColors` ("for each color among", Earthen Ally),
`CounterSum(<counter>)` ("the number of +1/+1 counters on lands you control", Toph, the Blind Bandit),
`Sum(<characteristic>)`, `Distinct(<characteristic>)` (coven's "three or more creatures with different
powers" is `Distinct(Power)` with `min: Some(3)`, Candletrap) or `Maximum(<characteristic>)`. Write the established
shorthand whenever one fits — `BattlefieldPermanents(filter)` (Count), `BattlefieldMaximum(filter,
characteristic)`, `BattlefieldPowerSum(filter)` (Sum(Power)) and `GraveyardCards(owners, filter,
aggregate)` — and they serialize back unchanged, so established definitions keep those names. Spell
`Cohort(..)` only for a shape no shorthand covers, such as Ambitious Dragonborn's "greatest power
among creatures you control and creature cards in your graveyard":
`Cohort(cohort: Union([Battlefield((controllers: Controller, matching: (kind: Creature))),
Graveyard(owners: Controller, filter: Some((card_type: Some(Creature))))]), aggregate:
Maximum(Power))`. Validation admits only pairs a named card uses: battlefield `Count`,
`DistinctNames`, `DistinctColors`, `CounterSum`, `Sum(Power)`, `Distinct(Power)`, `Maximum`;
graveyard `Count`, `DistinctCardTypes`, `DistinctPermanentTypes`, `Maximum`; union
`Maximum`. A union reads what each member reads, so a static consumer checks it against every zone.
A count that adds two zones is an `Affine` sum with one term per zone, in an amount (Calamitous Cave-In)
or bounded by `Quantity` ("the number of other Caves you control plus the number of Cave cards in your
graveyard is three or greater", Cavernous Maw).

Graveyard thresholds are `Quantity(count: GraveyardCards(owners, filter, aggregate))`. The
`aggregate` is `CardCount` (the default, omitted in RON), `DistinctCardTypes`,
`DistinctPermanentTypes` ("permanent types among cards", which leaves out instant, sorcery and kindred;
Matzalantli, the Great Door), or
`Maximum(characteristic: ManaValue | Power | Toughness)`: the greatest value in the cohort, 0 for
an empty cohort; a negative greatest value stays signed until the consumer's final amount, which
uses 0 for a negative result (CR 107.1b). Wick's Patrol reads mana value; Carrion
Grub reads `Power` with a `card_type: Some(Creature)` filter. Every aggregate reads each card's
derived characteristics in the graveyard: a split card or Room has both halves (CR 709.4, 202.3d), a
`*` power or toughness comes from the card's characteristic-defining ability (CR 604.3), and a card
without that characteristic contributes nothing. Membership, card counts and card-type aggregates
read each card only through layer 5, so a CDA may count cards in its own owner's graveyard and
still work while it is there (Enigma Drake, Haughty Djinn, Spellheart Chimera; CR 613.8). Use the authored filter to exclude noncreature
cards. A characteristic-defining ability cannot read a graveyard power or toughness maximum (see
[Battlefield count and condition filters](#battlefield-count-and-condition-filters)). The query
takes `owners: Controller`, `Opponents`, or `All` and an optional validated `ZoneCardFilter`. `AllOf` and
`AnyOf` remain recursive for these leaves. `TargetedPlayer` owners are unsupported because the
graveyard quantity does not resolve a target-group binding. Impossible Inferno continues to use its
Controller `DistinctCardTypes` quantity for Delirium; the compiler no longer specializes admission to that card's exact threshold
or filter shape. A direct top-level Program `If` may also test `Void`, which is sampled when that
instruction resolves before
the selected branch begins; a later draw-replacement suspension does not reevaluate the condition
(CR 608.2c, 608.2h). `Void` is not admitted inside `AllOf`/`AnyOf`, as a `Choose` requirement, or
as the predicate for a conditional top-of-library search. Ability Programs may use the closed
source-condition family in `If` at any nesting depth and in `Choose` requirements:
`SourceCounterCount` with ordinary bounds, and live `ObjectMatches(Source, AnyPermanent)`.
`AllOf` and `AnyOf` recursively combine these leaves using the ordinary nonempty and bounds
validation. Counter lookup keeps its existing source/LKI behavior; `ObjectMatches` separately
requires the exact source to be a live permanent. These source conditions remain unsupported in
spell Programs, conditional-search predicates, event conditions, and cross-object matching. Replicating
Ring and Lavabrink Floodgates use this family after preceding instructions; counter-replacement
choices finish and resume the same Program before a following threshold check (CR 608.2c, 608.2h,
616.1e-f, 122.2, 400.7). The graveyard test
also runs when its instruction resolves, after preceding steps, so Dawnhand Eulogist checks its
graveyard after milling and HYDRA Troopers checks before either its token creation or fallback mill
(CR 608.2c, 608.2h, 701.17a-b). `LoseLife` is resultless for a fixed amount applied to `EachOpponent`, or for a fixed
amount applied to `Controller` on a spell or ability program; neither form can bind or yield a
result. Dawnhand uses the EachOpponent form, which it shares with Acolyte of Aclazotz and Arbiter of
Woe. Decode Transmissions and Visions of Villainy use the fixed Controller form on spell programs.
An exact face-owned spell Program may use `If(condition: CastSnapshot(index: n))` only when `n`
references an existing entry in that face's `cast_conditions`. The cast origin is captured as the
spell is cast and the Program reads that snapshot when its instruction resolves (CR 601.2, 608.2c);
it does not reevaluate the cast condition. This remains unavailable to ability- or mode-owned
Programs and to `Choose` requirements. The Final Days uses the snapshot to select its graveyard
token count or its fixed fallback.
Program `Draw`, `GainLife`, `Investigate`, `CreateTokens`, `CreateTokenCopies`, `Scry`,
`SelectHandCards`, targeted `PutCounters`, the `DamagePlayer ControllerOfTargetGroup` rider and the
`CounterTargetSpell` payment share one amount rule: a fixed literal or any public quantity under
the same Program quantity rule as conditions (also inside `Conditional` and `DivideRoundedDown`).
A cast-time `X`, `EventCount` or cast-cost amount has no typed Program input there and is rejected. A dynamic `CreateTokens` count requires the
`Controller` recipient, because "your graveyard" is read relative to the resolving controller.
Each amount is read when its instruction resolves (CR 608.2h): The Final Days counts creature cards
in its controller's graveyard after the cast snapshot selects the graveyard branch; Peer Past the
Veil discards its controller's hand and then draws one card per distinct card type
(`GraveyardCards(aggregate: DistinctCardTypes)`) while it is still on the stack (CR 608.2n).
`Scry`, `SelectHandCards`, the target-group `DamagePlayer` rider and counter payments keep fixed
literals. Battlefield quantity conditions use live battlefield state when their instruction runs,
after preceding steps, with the player-set restrictions above. `AllOf` and `AnyOf` may recursively compose these conditions with other
admitted leaves. Hero in Training counts another controlled permanent with the Hero subtype,
including noncreature Kindred Heroes and a returned new generation of the same physical card.
Tend the Sprigs counts each controlled permanent once when it matches Land or Treefolk after its
Basic Land search. Trade Route Envoy checks for a countered controller creature. Scalestorm Summoner
uses `MaximumPower` in its triggered ability. Fanatic of Rhonas's mana condition and Drowsing
Tyrannodon's attack restriction are existing `MaximumPower` analogues. Mosswort Bridge checks
`TotalPower` for its linked-card choice. These Program conditions reuse current evaluators and add
no runtime operation. `DistinctNames` remains unsupported.
`ReturnAllToOwnersHand` is also an accepted resultless leaf. Its validated permanent filter defines
the simultaneous cohort; Commander owner-hand replacement choices suspend and resume that same
operation, and the leaf cannot bind or yield a result.
`Destroy` has two distinct Program shapes. An ability Program may use only resultless `Destroy` of
a `Chosen` permanent with exactly `kind: AnyPermanent`, `permanent_types: [Artifact]`, and all
other `ObjectFilter` fields at their defaults. Bind its `ProgramTargetRole::Subject` to the matching
target group owned by that ability or selected modal mode. Gearbane Orangutan uses this form for
its zero-or-one target artifact mode. It reuses the existing Destroy operation also used by Abrade
and Ancient Grudge; it does not admit another ability-side filter or subject, or
`DestroyPreventingRegeneration`.

A spell Program may bind the result of `Destroy(subject: Chosen(filter))` when the existing effect
and Program target-filter validators accept `filter`. Its producer must bind the result and have
exactly one `ProgramTargetRole::Subject` reference to that same instruction and target group, with
the group schema fixed to exactly `1..1`. The compiler represents the output as
`TargetCardResultCohort { action: Destroy, cardinality: 0..1, target_group_index }`; this is a
compiled slot type, not authored syntax, and `CardResultCount` is its only admitted consumer. The
existing runtime cohort keeps the successful `CardResultEntry`: target owner, ObjectId, post-move
generation, and `ActionFacts` provenance remain intact, while matched card types come from the
target's effective characteristics captured at the Destroy evaluation boundary before movement.
A successful Destroy still counts when a replacement changes its destination; indestructible and
regeneration produce no result. A stale or illegal target follows the normal target-legality gate,
so the spell does not resolve and produces neither result nor tail (CR 608.2b, 608.2h-i, 613.1,
613.1d, 701.8a-c, 701.19a-b, 702.12b, 614.1a, 616.1, 400.7). Shredder's Technique counts
Enchantment and makes its spell controller lose 2 life after a successful Destroy, even when
another player owns the target. Mortify has the same Creature-or-Enchantment chosen-Destroy
shape if migrated to this result form; its existing definition remains unchanged. Non-chosen
subjects, mass or attached Destroy, missing/repeated/mismatched Subject bindings, and target groups
other than exactly one remain unsupported. The target remains subject to the usual resolution-time
legality checks and destruction/replacement rules.

One separate spell-only profile binds a targeted hand discard. `ChooseHandCards` must use
`action: Discard`, a positive fixed count (a counted "discards X cards", Arcane Omens, stays in an
effect list), an exact default `target: AnyPlayer` or
`target: OpponentPlayer`, `chooser: AffectedPlayer`, no card filter, `optional: false`, and
private-look visibility. Bind its result once with
`ProgramTargetRole::Target` to that instruction's target group, whose schema is exactly one
matching player kind. The compiler emits `TargetCardResultCohort { action: Discard, cardinality: 0..count,
target_group_index }`; the range reflects a target with fewer cards than requested. `CardResultCount`
is its only consumer and may filter the captured `matched_card_types` snapshot. Gerrard's Verdict
uses this form to gain 6 life for two visible discarded Lands, otherwise 3 for one; it shares the
same target-origin cohort and count operation as Shredder's Technique's successful chosen Destroy
result, while each retains its own action and exact target-group origin. A target that leaves after
the hand choice begins contributes an empty result without delegation; a begun spell continues
after its caster leaves, but a departed caster receives no life gain (CR 608.2m, 800.4a). An
unrevealed Library of Leng discard has undefined characteristics and contributes no card-type match
(CR 701.9c); never recover those types from the server's hidden card identity. Other hand actions,
choosers, visibility, filters, optional choices, target-group sizes, and ability-owned forms remain
unsupported.

An ability Program may bind a `MoveGraveyardCards` result only with destination `Exile`, no linked Exile,
no entry modifiers, and an ordinary validated graveyard filter that does not depend on a trigger
object. It requires one explicit `ProgramTargetRole::Target` reference to the instruction and one
controller-chosen graveyard-card group with bounds `0..2`, `relation: Some(SameGraveyard)`, and empty
legacy `effect_indices`. The compiler derives `TargetCardResultCohort { action: Exile, cardinality: 0..2,
target_group_index }` from that validated group. Named `CardResultCount` consumes only successful
Exile receipts, including their captured card types and exact owner/ObjectId/generation facts.
Soul-Shackled Zombie uses this profile when at least one creature was exiled: each opponent loses
2 life and its controller gains 2 life once. Arashin Sunshield uses the same underlying targeted Exile
operation but remains on its existing path. Zero targets and a surviving noncreature alone cause
no life change. Illegal or stale targets contribute no receipt; an already-triggered ability
survives source departure. Spell-owned forms, other result-bearing destinations, multiple groups,
other group bounds, and event-dependent filters remain unsupported. This does not widen the separate Destroy
or targeted hand-discard profiles.

An ability Program also admits a resultless `MoveGraveyardCards` to the battlefield, untapped,
for exactly one target artifact card in the controller's graveyard. Bind its `Target` role to a
single required controller-chosen group with empty legacy `effect_indices`. Linked exile, entry
modifiers, event-dependent filters, other owners and card predicates are outside this profile.
Daretti, Scrap Savant uses it after a mandatory, resolution-time artifact sacrifice: a replaced
graveyard destination still counts as a sacrifice, while an illegal target prevents the ability
from resolving (CR 608.2b, 118.12, 701.21a). A parked battlefield-entry choice retains the exact
Program cursor and resumes its tail after completion; a skipped entry completes that instruction.

"You may [pay a cost]. If you do, return target instant or sorcery card from your graveyard to your
hand" is an ability Program: an optional `Choose` whose branch performs `MoveGraveyardCards(..,
destination: Hand)`, with its `Target` role bound to a required single-target group (Toph, Hardheaded
Teacher). The card is targeted as the ability goes on the stack, before the cost is offered.

`CreateTriggeredEmblem` currently admits only Daretti, Scrap Savant's untargeted, per-artifact
battlefield-to-controller-owned-graveyard trigger and its single next-end-step return. This
specialized profile is necessary because existing static emblems do not observe events and
permanent-granted triggers cannot represent an emblem. The initial and delayed abilities each use
the normal counterable trigger pipeline. The first captures the exact graveyard incarnation when
the zone change commits; the delayed return follows only that incarnation (CR 400.7e, 603.7).
Nested Programs, alternative trigger filters and other delayed effects are rejected.

Two additional leaves are restricted to ability-owned Programs: `Sacrifice` may use only
`subject: Source`, and source-scoped `ApplyCombatRestriction` may use only
`restriction: (cant_be_blocked: true)`; every other restriction field must remain at its default.
Spell Programs also admit a nonempty validated `ApplyCombatRestriction` on a chosen target whose
every terminal filter is `Creature`, bound as `Target` to one required single-target group.
"That token attacks this combat if able" is `scope: CreatedTokens` with
`restriction: (must_attack: true)` and `duration: UntilEndOfCombat`, in a step whose `input` is the
slot the `CreateTokens` step bound; it covers every token made and no later combat (Howlsquad Heavy).
Source sacrifice remains resultless for existing uses such as Command Bridge. When bound, the
ability Program exposes the existing `CardResultCohort` type with action `Sacrifice`, recipient
`Controller`, and cardinality 0..1. Its admitted consumer is an explicit input to a
`CreateReflexiveTrigger(when: Some(Performed))` in the same block (see "Bind 'when you do' to a
performed action"). An empty cohort creates no reflexive trigger; a successful
sacrifice remains successful if a replacement changes its destination (CR 701.21a, 400.7). The
existing `sacrificed_objects` receipt remains available to the normal resolver. Gravelgill Scoundrel
applies the source combat restriction only after its tap-payment branch is paid. These exact shapes
do not admit other sacrifice subjects, restriction scopes, or restriction fields.
`Scry` is a resultless Program leaf whose count is a live Program amount. A fixed count of zero is
accepted in Programs only; legacy effect lists retain their positive-count rule. The resolving card's controller
makes the normal library partition choice: zero does nothing (CR 701.22b), an empty library completes
without a choice, and multiple retained cards use the normal order choice (CR 701.22a). Scry accepts
no input result and binds or yields no output. The reviewed owners are Cavern Stomper's Scry 2 entry
trigger and Greedy Freebooter's Scry 1 followed by its Treasure creation. This bounded Program subset
does not add trigger-observer support for `Whenever you scry`, change who can see or answer the
existing private prompt, or admit additional card definitions.
A `Look` partition whose `top_min` equals its `count` ("look at the top N cards, then put them back in
any order", Sensei's Divining Top's `LibraryPartition(count: 3, top_min: 3, top_max: Some(3), kind:
Look)`) asks no graveyard question: two or more looked-at cards go straight to the shared ordering
choice, and a single card completes without a prompt.
Surveil (`LibraryPartition(top_min: 0, top_max: None, kind: Surveil)`) is a Program
leaf for any fixed positive count; Uncharted Voyage surveils 1 and Drag the Canal surveils 2. The
controller's private top-N partition uses the same continuation for every count (CR 701.25a).
`Investigate` is a `Perform` leaf for the controller with a fixed or public-quantity count. Each action
creates one Clue (CR 701.16a); a parked Clue
entry resumes through the same parked-stack completion as `CreateTokens`, and the instruction
publishes the same `CreatedTokenBatch` result. Other investigating players stay outside Programs.
Outside Programs, `who: TargetedPlayer(group_index: 0, kind: AnyPlayer)` has a target player
investigate (Panther Pounce).
`CounterTriggeringStackObjectUnlessPays` is a resultless `Perform` leaf only in a triggered ability
Program. Its cost must be either a fixed, nonempty `Mana` cost with no X or
`DiscardCard(filter: None)`. The exact trigger owner must provide both `TriggerAffectedPlayer` and
the retained `TriggerTargetingStackObject` inputs; registry admission checks those producers and the
runtime validates both before instruction zero. The captured `StackObjectRef` retains its optional
zone-change generation, preserving it whenever present; nonphysical abilities and copies may
legitimately have no generation. A missing outer reference is malformed and fails input validation;
it is distinct from a valid captured reference whose object is no longer live. The leaf cannot own a
target group or bind/yield a result. For example, a Ward `{2}` trigger has this direct leaf shape:

```ron
effect: [],
program: Some((body: (steps: [
  (id: "ward", kind: Perform(CounterTriggeringStackObjectUnlessPays(
    cost: Mana("{2}")
  ))),
], yields: []))),
```

Keep the operation on the exact triggered-ability owner whose Oracle text contains Ward, retaining
its ability ID when authoring or generating the definition. Other legacy Ward effect-list owners,
including nested or modal children and granted triggered abilities, are rejected so they cannot
bypass the captured-input contract.

Ward means “Whenever this permanent becomes the target of a spell or ability an opponent controls,
counter that spell or ability unless its controller pays [cost]” (CR 702.21a). The counter attempt
uses the captured stack-object reference's `ObjectId` and, when present, its generation, not Oracle
display text. If that exact spell or ability has already left the stack, the payer still receives
the payment option; the counter attempt then does nothing because the action is impossible. The
payment-before-counter order comes from CR 118.12a and applying CR 609.3 to the absent object is an
inference, not a direct ruling about this case. Once Ward begins resolving, its ability continues if its source or controller
leaves (CR 608.2m); a payer who leaves before answering has not paid (CR 800.4f). Saved mana/discard
choices retain the same Program cursor; observer restoration rebuilds current offers with a fresh
prompt ID and current card generations.

"Ward—Sacrifice a Food" is `cost: SacrificePermanent(filter: (kind: AnyPermanent, controller: You,
required_subtypes: ["Food"]))` (Ygra, Eater of All). "You" is the player who pays. The filter may not
name the source: the payer never controls the permanent with ward.

`LookChooseToHand` is a resultless leaf only for spell Programs with `filter: None`,
`reveal: false`, `bottom_order: Chosen`, and a fixed positive exact selection (`min == max`)
within the looked count. It offers the controller the existing private `LIBRARY_LOOK` choice,
then completes the chosen bottom-order prompt before resuming the same Program cursor. A zero- or
one-card remainder completes without the order prompt; an empty library continues without a choice
or draw. Moving a library card to its owner's hand without the word “draw” is not a draw (CR
121.5), and the owner may order cards placed at the same library position (CR 401.4). Flow State's
`ProgramIf` checks the controller's current graveyard for both card types when that instruction
resolves and keeps that branch through the private look (CR 608.2c, 608.2h). Filtered, revealed,
optional, random-bottom, and ability-owned `LookChooseToHand` forms remain available on the legacy
effect-list path only; this Program subset does not widen those forms or the existing private
candidate projection. `count` is an amount, read once as the instruction resolves, so the legacy
form also covers "look at the top X cards" (Pillage the Bog); looking at none asks nothing.
`Proliferate` is an accepted resultless leaf: Ezuri, Stalker of Spheres uses it twice in one
paid branch, with each instruction retaining its own recipient choice and trigger event.
`CreateReflexiveTrigger` without `when` is accepted as a resultless leaf in a spell- or
ability-owned Program, typically in a paid branch: paying the branch is the action, so the reflexive ability
triggers (CR 603.12). Icewrought Sentry taps a chosen opposing creature and Sparktongue Dragon deals
fixed 3 damage to `AnyTarget`. The child uses ordinary reflexive validation, the same rule as a
receipt-gated child: any reflexive effect list, explicit `targeting` (chosen as the trigger is put on
the stack, CR 603.3d) and an `intervening_if` (CR 603.4). The staged child has no trigger event, so
it cannot reference attack context, a trigger object or a defending player. A receipt-gated child
(`when: Some(Performed)`) is described under "Bind 'when you do' to a performed action". A
resolving spell is the source of the reflexive ability it creates and its controller controls it
(CR 603.7d); the engine records the spell's colors and types as last known information when it
leaves the stack, so a damage reflexive from a red spell is still prevented by protection from red
(CR 608.2h, 702.16). Lithobraking sacrifices an artifact in a paid spell branch and deals 2 damage
to each creature; Hypothesizzle discards a nonland card and deals 4 damage to a target creature.
The same staging also works in a legacy `spell_effect` list (Earth Rumble's earthbend then
optional fight).
Program `SearchLibrary` has bounded forms. The retained form uses fixed selection bounds and
`KeepInLibrary`, and produces a typed `FoundLibraryCohort`. Direct resultless `TopOfLibrary` and
`Hand` forms use the controller's fixed `Library`, count one, shuffle, no slots, selection
constraint, cast-cost sizing, conditional destination or result ID, and either a valid ordinary
`ZoneCardFilter` or no filter. Qualified searches use bounds 0..1 so they may fail to find; an
unrestricted search uses bounds 1..1 when candidates exist. Both preserve the authored reveal flag.
Fountainport Bell, Campus Guide and Spider-Bot use `TopOfLibrary`; Environmental Scientist,
Strixhaven Skycoach and Tempest Hawk use `Hand`. Demonic Tutor is an unrestricted private Hand
search, and Fierce Empath uses the Creature/minimum-mana-value filter. The unbound resultless direct `Battlefield` form is
limited to filters that prove a permanent card, tapped entry, and no reveal. It supports the existing bounds 0..1 used by
Lumbering Worldwagon's ETB and attack triggers and Solemn Simulacrum's ETB, and bounds 0..2 for
Larval Scoutlander's ETB search. For bounded searches, publish `min(bounds.max, count)` as the
maximum without shrinking it to the live eligible-candidate count; candidate generation and
submitted selections remain filter-validated. This prevents the eligible count from changing the
offer maximum, but does not establish full library-identity secrecy. Unbound direct forms yield no
search result, so finding no card, including when the library is empty, still
shuffles and continues the program (CR 701.23b, 701.24e). A declared Commander selected for the
Hand form stays in the library while its owner chooses Command zone or Hand, then the exact
selected incarnation moves, the remaining library shuffles once, and the caller resumes at its next
instruction (CR 903.9b). A selected Battlefield card follows the normal entry-replacement and
entry-trigger pipeline before the search resumes its caller (CR 614.12, 616.1, 608.2m).

"If you search your library this way, shuffle" is `ShuffleLibrary(if_searched: true)` after optional
`Battlefield` searches authored with `shuffle: false`. It does nothing if every search was declined
or prohibited, and is available only in Programs. A Program's searches before it shuffles that
library are one search (CR 701.23h), so an opponent's Wan Shi Tong, Librarian triggers once. Claim
Jumper writes "repeat this process once" as a second `Choose` inside an `If`, which reads the live
land counts after the first process, whether or not that search was made or found a card.

An explicitly bound, resultful direct `Battlefield` profile returns a typed `PermanentSelection`.
It requires a mandatory Controller search from fixed `Library`, a positive permanent card-type
predicate on every terminal query leaf (`BasicLand`, `Land`, `Enchantment`, `Creature`, `Artifact`,
`Planeswalker`, `Battle`, or `NonlandPermanent`), fixed `Battlefield` destination, selection bounds,
and no search slots, selection constraint, conditional destination, or optional flag. Valid query
refinements remain in the search. Each executable count branch must be positive and feasible under
the bounds, and its largest effective maximum must be one; static and cast-cost-dependent counts
are supported. The authored tapped, shuffle, and reveal settings are independent of result identity.
The result type uses chooser `Controller`, filter `AnyPermanent/You`, and cardinality 0..1, even if
the query is narrower or its minimum asks for one card. Only selected objects that commit to the
Battlefield are captured, after entry replacements, with their exact object ID, post-entry
generation, and destination controller; no selection produces an empty result. A consumer must
name the exact bound slot: `Untap(PreviousEffectObject)` can use it directly, while `MayBehold` can
use it only with its exact `if_beheld: [Untap(PreviousEffectObject)]` child. Elven Passage uses the
latter and keeps the result while Behold is parked; Fabled Passage evaluates its four-land condition
after the search and untaps only the captured entrant. No eligible Behold object means no prompt and
the Program tail continues. Behold of a battlefield Elf does not reveal it; choosing an Elf from
hand reveals that one card (CR 701.4a, 701.20, 701.23b, 701.26b, 608.2c). Both cast-cost
Behold and `MayBehold` author one `criterion: (required_subtype: "Elf")`; the engine derives the
existing subtype-only hand filter and `AnyPermanent`/`You` filter from it. This does not add a
Creature-card-type restriction, and the two operations keep their separate payment and resolution
timing.

Embermouth Sentinel's `triggered_01` is the current conditional-destination use: its optional
controller `Choose` has one free `Always` branch, whose resultless search checks one
`BasicLand` with bounds 0..1, reveals the selection, and
shuffles; the base destination is the top of the library, changing to tapped Battlefield when the
controller's battlefield contains at least one Dragon of any permanent type. The filter has no
Creature restriction, so a noncreature Kindred Dragon qualifies (CR 109.2, 205.3m). This conditional
search keeps that destination shape and accepts a predicate from the same live condition domain as
Program `If`; source/cast snapshots and other condition contexts remain excluded.

Private, non-revealing Hand searches do not emit an explicit `CardsRevealed` event. The relay
redacts library-search candidate details from non-deciders and removes the persistent movement
identity unless the engine authorizes public disclosure. Concealed physical moves also omit the
selected source identity and use an anonymous source slot for observers. These safeguards cover
the movement projection. A concealed-zone card emerging face down also receives a new public
presentation handle and projected generation, while trusted engine and physical bindings retain
its exact identity. These measures do not establish universal unlinkability for every authorized
private search or hidden-zone interaction. See
[`PermanentMoved`](../../../libcockatrice_protocol/libcockatrice/protocol/pb/ruled_v1.proto#L2337)
and the [participant redaction path](../../../libcockatrice_network/libcockatrice/network/server/remote/game/ruled_broadcast_router.cpp#L585).
Discard retains the existing validated `DiscardQuantity` choices. Permanent filters cannot use
`DefendingPlayer` or `AttachedObject`, including inside `any_of`, and `ChoosePermanents` constraints
must be empty.
`If` accepts `ControllerLibraryEmpty` and the public `Quantity` conditions described above,
including controller `CardsInHand`, `CreatureDeathsThisTurn`, `CreatureDeathsUnderControlThisTurn`,
`SpellsCastThisTurn`,
`CardsDrawnThisTurn`, `PermanentCardsEnteredGraveyardThisTurn`, `PermanentsSacrificedThisTurn`,
`SpellsCastLastTurn`, `CrimesCommittedThisTurn`, `PlayersInGame`, `PlayersMatching`, `Devotion`,
`UnlockedRoomDoorCount` and graveyard and battlefield quantities. It also accepts the remaining
relative-player turn-history predicates: `Quantity` over `DeclaredAttackers` (one creature that
attacked in two combats counts once; its filter is a `PermanentEventFilter`, and a static ability may
use `source_only` for "as long as this attacked this turn"), and `ForPlayers` with a
`Relative` player set and a `PermanentLeftBattlefieldThisTurn`, `AttackedThisTurn` or
`LifeChangedThisTurn` predicate, or the lasting designation `HasEnduringStory` (Balin, Loremaster). These read
only the condition controller and committed turn history, and are sampled when the instruction
resolves (CR 608.2c), so Drag the Canal checks for a death after creating its Detective.
`DamagePlayer(who: EachOpponent)` may use `Count(BoundCardResultCount(aggregation: Total))` over a
bound Controller `Discard` (Balin, Loremaster).
`PermanentsEnteredThisTurn` and `PermanentsLeftBattlefieldThisTurn` are admitted when their filter does
not read the source; the "another", source-only and source-chosen-type filters still need a source context and are rejected.
`ObjectCharacteristic(object: ..., characteristic: Power | Toughness | ManaValue)` is the one count
for "that object's power/toughness/mana value". The legacy `SourcePower`, `ChosenTargetPower` and
`ObjectManaValue` spellings still parse and are still written for those pairs; every other pair
serializes in the canonical form. On a `ChosenTarget` (or a lowered `TargetAlias`) it is admitted
only when the group is a singleton permanent target, checked against the TargetSchema. On
`TriggerObject` it is admitted only in a triggered ability whose trigger observes one battlefield
object entering (`WheneverPermanentEntersBattlefield`; Railway Brawler) or leaving (`WhenSelfDies`,
`WheneverCreatureDies`, `WheneverAttachedObjectDies`, or `WheneverPermanentLeavesBattlefield` per
object); in a Program that requirement compiles to the typed
`TriggerBattlefieldObject` input. A quantity in the `intervening_if` of a trigger that observes a
permanent entering may read it too (Sharp-Eyed Rookie). Spells, activated abilities, reflexive
triggers, other conditions, costs and statics reject it. Every form reads the object's derived value while that generation is
on the battlefield, or that generation's last-known battlefield value after it left; with neither
it reads as false in a predicate and as zero in an amount (CR 608.2h), and a negative value counts
as zero (CR 107.1b).
To compare such a value with another count, bound their difference: `Quantity(count: Affine(terms:
[...]), min: Some(0))` with coefficient 1 on the larger side and -1 on the smaller reads "its mana
value is less than or equal to the number of cards in your graveyard" (Quag Feast) and "has the
greatest power" (Getaway Glamer). Placed after a `Mill` step, the condition sees the milled cards.
`SourceTotalCounterCount` belongs to the ability-only source-condition family beside
`SourceCounterCount`. `TargetedPlayer`, `AffectedPlayer` and `ChosenTarget` player sets remain
unsupported. Those live-state and turn-history
conditions share the same validator in `Choose` requirements and conditional search predicates.
The ability-only source-condition family described above also applies in `Choose` requirements; it
does not extend to spell Programs, conditional-search predicates, event conditions, or cross-object
matching. `AllOf` and `AnyOf` recursively combine only admitted leaves with ordinary nonempty and
bounds validation. The direct `Void` form remains a separate global turn-history predicate.
Other contexts and leaf operations fail registration.

"With a +1/+1 counter on it" in an event is `required_counter: Some(PlusOnePlusOne)` in the trigger's
`PermanentEventFilter`, and "with a counter on it" is `requires_any_counter: true`; a filter with both
fails registration. They read the counters the permanent had at the event, so a dies or leaves trigger
reads them as they were immediately before the departure (CR 603.10a), even if state-based actions
cancel them at the same time: Meltstrider Eulogist, or Rayblade Trooper with `token: Some(false)`.

"Move a counter from this onto target creature" is `MoveCounter(counter: Some(PlusOnePlusOne), from:
Source, to: (kind: Creature))`. With `from: Chosen(<filter>)` the counter comes from a first target, and
the ability needs two mandatory groups that are `distinct_from` each other; without `counter`, its
controller chooses the kind on resolution (Nesting Grounds). Never write a move as `RemoveCounters` plus
`PutCounters`: when the counter cannot be put, nothing moves (CR 122.5). A Program does not admit it.

Use `Choose` for a resolution-time branch whose cost and body belong together. Give the node a
program-unique `choice` ID, give each branch a stable ID local to that choice, and put the branch
instructions in its nested `body`. The `otherwise` block runs after an optional decline or a
declined paid branch. All sibling branches must use costs of the same free/paid class. This covers
several Oracle patterns: Waterbending Lesson offers Waterbend `{2}` before its discard consequence;
Chaos Spewer offers `{2}` before Blight 2; Ezuri pays once before two Proliferate instructions;
Icewrought Sentry pays before creating its reflexive tap trigger; and Sparktongue Dragon pays before
creating its reflexive damage trigger. Keep each real card's ordered actions and fallback in its
source-backed program; do not flatten the payment into a legacy branch effect.

For a mandatory choice among contiguous draw quantities, `DrawCountChoice` is a source-only
shorthand for an ordinary `Choose` whose branches each perform one `Draw`. Supply a shared
`choice`, `chooser`, `presentation`, and draw recipient (`who`), followed by ordered
`(branch_id, count)` alternatives starting at zero and increasing by one through the largest
quantity. Keep the explicit zero-draw branch; each `branch_id` is also the generated Draw
instruction ID and remains subject to the compiler's ordinary ID-collision checks. The shorthand
cannot bind or consume Program results, and it expands before compilation, so runtime still sees
ordinary `Choose` and `Draw` instructions.

An unlinked `Exile(Chosen(filter))` may bind its exact post-move object as an `ExiledObject` result
when `filter.is_permanent_only()` succeeds and ordinary effect and target validation pass. Each
terminal filter leaf must be `Creature` or `AnyPermanent`, including every branch of a pure
`any_of`; player-capable and nonpermanent filters are rejected. Bind the `Subject` role to one
authored target group at any index. That group may be optional or required (`min: 0` or `1`) and
must be singleton (`max: 1`). The result keeps its exact object ID, zone-change generation, and
controller snapshot, with cardinality 0..1.

The same direct `Chosen` Exile may bind two outputs when it needs both the `ExiledObject` and a
typed `TargetCardResultCohort(action: Exile, target_group_index: g)` for its bound target group;
the object result is first and the typed cohort second. The typed cohort has cardinality 0..1 and
is empty when an optional target is declined. Existing one-output Exiles retain their original
result shape. Swords to Plowshares uses this second output as the explicitly named `GainLife.input`
for `CardResultCharacteristicSum(filter: (source: PreviousEffect, action: Exile, players: All,
card_type: None), characteristic: Power)`, with
`who: ControllerOfTargetGroup(group_index: g)` for the same Creature target group, which must be
required and singleton (`min: 1, max: 1`). The chosen Creature producer guarantees the card type,
so no result card-type filter is used. This exact profile reads Power from the moved object's
last-known characteristics at its Exile input generation. Missing expected movement provenance,
snapshot, or Power is a `ProgramInvariant`; the
consumer does not substitute current Exile-zone Power or zero. `GainLife` clamps a negative signed
Power amount to zero, producing no life-gain event (CR 119.3).

A `CreateDelayedTrigger` may consume that result only through an explicit input naming the exact
slot and `subject: Some(PreviousEffectObject)`, with no `affected_player` and an
`AtBeginningOfNextEndStep` child. This shape is available in Spell and Ability Programs without an
owner-ID exception; the input may flow from a parent block into a nested `If` or `Choose` child
while remaining subject to ordinary lexical scope. No guard is needed for an optional empty result:
a completed Exile with no target creates no observer, and a trigger that fizzles before Exile has no
completed result to consume. Resolution never searches the Exile zone for a substitute. These
identity and source-departure rules follow CR 400.7j, 113.7a, and 608.2h. The observer is created
before a declared commander owner receives the state-based command-zone choice (CR 704.6d, 903.9a);
once that choice moves the object to Command, the captured Exile incarnation cannot be returned
from there. Koya retains its authored Creature-excluding-Source filter and exact delayed child.

The same result may be returned at once, in the same Program, for "exile target ..., then return
it (that card) to the battlefield under its owner's (your) control":
`ReturnTriggeredCard(reference: PreviousEffectObject, from: [Exile])` with `input` naming the
`ExiledObject` slot, `controller: Owner` or `AbilityController`, untapped, and no entry counters or
type-setting. It is admitted in Spell and Ability Programs, including modal mode Programs and inside
`Choose` branches. Resolution returns only that exact incarnation while it is still in Exile with
its captured generation (CR 400.7); an empty result returns nothing, the movement layer keeps an
exiled token out (CR 111.8), and Exile is never searched for a substitute. A legacy effect list
cannot use this reference. Momentary Blink, Ephemerate, Cloudshift, Go Ninja Go, Settle Beyond
Reality, Teleportation Circle and Restoration Angel use it.

`may: true` gates only a legacy effect list. A triggered ability with an authored Program, or with
modal mode Programs, is rejected if it sets `may`, because resolution would never offer the choice.
Write "you may" as an optional `Choose` with one costless branch, as Restoration Angel and Borderland
Ranger do; a target binding may name an instruction inside that branch.

Separate from these Program forms, Vronos's delayed-phasing capability admits one direct legacy
`Loyalty(1)` activation with a sole `CreateDelayedTrigger` effect. Its `Chosen` filter is exactly
`AnyPermanent`, `You`, `permanent_types: [Planeswalker]`, and `excluded_objects: [Source]`; its
single controller-chosen target group is `min: 0`, `max: 2`, `effect_indices: [0]`. The child has
`AtBeginningOfNextEndStep` and the sole effect `PhaseOutObservedObjects`, with no targets, Program,
modes, optionality, condition, or trigger limit. Resolution captures legal object incarnations in
each delayed occurrence. Zero chosen targets still schedules one empty occurrence; all chosen
targets becoming illegal prevents resolution. At the end step the captured incarnations phase out
together, without rechecking their type, controller, or the source's presence (CR 603.7c). This
capability does not admit Vronos's other abilities or establish whole-card support.

The separate animation capability composes `ApplyPermanentModifier` with `Indefinite` duration:
`AddTypes` (Artifact and Creature), `SetCreatureTypes(["Construct"])`, base 9/9, Vigilance and
Indestructible keywords, and `GrantCantBeBlocked`. Bind all five effects to the same required
Artifact-you-control target group with `effect_indices: [0, 1, 2, 3, 4]`. `SetCreatureTypes` accepts
nonempty, distinct known creature subtypes and preserves other subtype families. The nonkeyword
unblockability grant participates in layer-six ability removal and later grants, then feeds the
existing engine combat restrictions and public annotation. The animation persists independently
of its source and cleanup, ends on zone change, and grants no haste. These modifiers also do not
establish complete Vronos support.

The child is compiled under the full parent-and-child ability identity. Its exact exiled object is
an inferred `CapturedTriggerObjectRef` input, distinct from the current/last-known copy snapshot
used by `CreateTokenCopies(TriggerObject)`; authors do not declare this input. The admitted child
leaf is exactly
`ReturnTriggeredCard(ExactTriggerObject, from: [Exile], destination: Battlefield, controller: Owner)`
with the default untapped entry behavior and no entry counters or type-setting replacement. Ordinary
supported program instructions may compose before, inside, or after that return; a registry-backed
`Return`→`GainLife` fixture verifies that a following instruction resumes. The child program retains
its cursor across Clone's entry-copy choice. `ReturnTriggeredCard`
also serves Abnormal Endurance's legacy graveyard return, but that different operation shape remains
on its existing legacy path. The exact-object Exile result above remains distinct from the
typed target-controller delayed child described below. Keep Koya's exact trigger, target filter, and
target bounds in its card definition and ordinary targeting validation.

`CounterTargetSpell` may bind one optional `TargetedSpellController` result in a finite spell Program
when both payment fields are `None` and the instruction has an explicit `Spell` target binding.
The result captures the exact legal stack spell's controller before the counter attempt, so a legal
uncounterable spell still produces `Some(controller)`. A target instruction skipped while another
target group keeps the spell resolving publishes typed `None`; if every target is illegal, CR 608.2b
stops the spell before its Program runs. The existing fixed-payment `CounterPaymentOutcome` contract
is unchanged, and this does not add a combined paid-counter/controller result.

`ProgramInputPlayer` is an explicit typed Program input supported only by `CreateTokens`,
`CreateDelayedTrigger` and fixed-amount `LoseLife` in spell Programs. The consuming instruction must
name the result slot with `input`; an ambient previous-effect lookup is not available. A `None`
receipt creates no tokens, delayed ability or life loss and never falls back to the spell's caster.
`An Offer You Can't Refuse` and `Swan Song` bind the receipt to token creation; `Countersquall`,
`Undermine`, `Psychic Barrier` and `Punish Ignorance` bind it to `LoseLife(amount: Fixed(n), who:
ProgramInputPlayer)`. `Arcane Denial` binds it to a subjectless
`CreateDelayedTrigger` for `AtBeginningOfNextTurnUpkeep`, preserving its child Program and separate
subjectless, no-input `delayed_02` caster draw.

The delayed child is compiled through the normal finite Program compiler under its exact face and
child ability identity. When its body needs `AffectedPlayer`, the child receives the private
`TriggerAffectedPlayer` owner input derived from the captured player; ordinary triggered abilities do
not gain this input. The child ID remains reserved against direct delayed siblings and same-face
printed or class-bar activated, triggered, and level-up owners; another face may use the same local
ID. No exact card identity, instruction adjacency, or Arcane-specific body whitelist is involved.
Arcane Denial's `delayed_01` and choice branches use `OracleLines([1])`, preserving the printed
choice-line presentation. Copies retain their own target spell's captured controller. The reviewed
behavior follows CR 503.1, 603.3b, 603.7a-b/d, 608.2b, 121.2, and copy rule 707.10; it adds no wire,
relay, or client operation.

`Blight` as a `Perform` leaf is resultless in a program. It may suspend for its normal controller creature choice and
for applicable counter-replacement choices, but it cannot bind or yield an output. Once those
choices finish, execution continues at the next instruction in the same program block. If the
controller has no creature, it records Blight without a creature prompt and continues immediately.

Targetful leaves currently accepted include `DamageTarget` with role `Target` (amount fixed, a live
`Count` read when the instruction runs such as Go Ninja Go's greatest power, or X on a spell; an
unbound `ProgramInputCount` is rejected), `CounterTargetSpell`
and `ReturnTargetSpellToOwnersHand` with role `Spell`, `CounterTargetAbility` with role `StackAbility`,
`CreateTokenCopies(Chosen(...))` with role `Source`, and `ReturnToOwnersHand(Chosen(...))` and
`PutInOwnersLibrary(Chosen(...))` with role `Subject`. Spell and Ability Programs additionally
admit `PutCounters` with any validated counter kind, a fixed count including zero, and a Creature-only
chosen filter, with role `Target`. They also admit chosen-creature `ApplyCombatRestriction` in
Spell Programs. Ability Programs additionally admit `Tap(Chosen(...))` and
`ShufflePermanentsIntoOwnersLibraries([Source, Chosen(...)])` with role `Target`; see their exact
profiles below. `CounterTargetAbility` has one explicit group with bounds `0..1` or `1..1`; its
optional bound result may be discarded. A copied permanent source requires exactly one target
(`min: 1`, `max: 1`).

Spell and Ability Programs may use resultless `PutCounters(counter, count, subject: Chosen(filter))`
when the counter kind is valid, `count` is a fixed nonnegative literal, every terminal target filter
is `Creature`, and the effect is bound as `Target` to one required single-target group
(`min: 1`, `max: 1`). Ability Programs also admit resultless `Tap(Chosen(filter))` under that same
singleton-target binding. These leaves use ordinary validated target filters, including additional
predicates and creature-only `any_of` branches. The same group may bind both instructions so they
resolve against the same selected permanent; Floodpits Drowner's ETB does this for its
opponent-controlled creature. These bindings reuse the existing target and Program-choice protocol;
no wire or client choice type is added.

Ability Programs also admit Teferi, Temporal Pilgrim's targeted-opponent profile: bind
`ChoosePermanents(chooser: TargetedPlayer(group_index: g, kind: OpponentPlayer),
filter: (kind: AnyPermanent, controller: You), min: 1, max: 1, constraints: [])` as role `Target`
to one explicit required single-target group with empty `effect_indices`. Its following
`ReturnToOwnersHand(PreviousEffectObject)` consumes that exact singleton `PermanentSelection`
result. `ShuffleNonlandPermanentsIntoOwnersLibraries(TargetedPlayer(group_index: g,
kind: OpponentPlayer))` is resultless and independently binds role `Target` to the same group; it has
no selection-result input. At resolution it uses the target's current control set while that player
is in the game, or the captured pre-cleanup control cohort when the player leaves during the pending
resolution (CR 800.4i). If the chooser has left, the existing delegated-choice rule applies (CR
800.4g). Keep this profile in an ability Program; the legacy flat-list shuffle form remains rejected.

`ReturnToOwnersHand(subject: PreviousEffectObjects)` returns every chosen permanent of a
`PermanentSelection` of any size at once, each to its owner's hand (Rambling Possum).

`ExilePermanents(subjects: [Source, PreviousEffectObjects])` exiles the ability's source and the
chosen permanents in one event, skipping any that already left. Bind its `ExiledCohort` and pass it
to `ReturnExiledCohort(controller: Owner)` for "then return those cards to the battlefield under
their owner's control" (Fortune, Loyal Steed). Only the exact exiled cards return, all at once; a
token never does (CR 111.8). A single exile still uses `Exile` and `ReturnTriggeredCard`.
`controller: OpponentOfYourChoice` returns them "under an opponent's control": with several opponents
the ability's controller chooses one as the cards return. `ExilePermanents(subjects: [Source])` alone
is "exile [this permanent], then return" it that way (Zuko, Conflicted).

"At end of combat, ..." inside an ability is `CreateDelayedTrigger(subject: None, ability: (trigger:
AtEndOfCombat, program: ..))` (Fortune, Loyal Steed; CR 511.2, 603.7). The child Program captures
nothing: its `Source` and `tapped_for_source_keyword` are the creating ability's source, even after
it left. If the end of combat step is skipped, it waits for the next one (CR 603.7b).

The ability-only `ShufflePermanentsIntoOwnersLibraries` profile requires exactly `Source` and one
`Chosen(filter)` permanent, bound with role `Target` to one required single-target group (`min: 1`,
`max: 1`). The Program group has an empty `effect_indices` list, and the ordinary effect and target
filter validators still apply. Floodpits Drowner's activated ability uses this shape. The engine
captures the exact source and chosen-object incarnations, gathers any declared-Commander
Command-zone decisions before moving the cohort, then commits the selected destinations together.
It shuffles each applicable live owner's library once, including when a named object is no longer
in its expected zone or a Commander is diverted to Command (CR 701.24c, 903.9b). Legacy
`ShufflePermanentsIntoOwnersLibraries` effect-list entries are rejected; author this operation in
an ability Program.

For `PutInOwnersLibrary(Chosen(filter), placement)`, in a spell Program (Griptide) or an activated or
triggered ability Program (Nightscape Apprentice), bind the instruction's `Subject` role to one
target group whose `min` and `max` are 1, and leave `effect_indices` empty for that group. The ordinary
effect validator checks the filter; the chosen permanent's owner makes any `OwnerChoiceTopOrBottom`
or `OwnerChoiceSecondFromTopOrBottom` placement choice. The resultless instruction resumes its
following Program step after the owner finishes that choice. The other existing placements remain
available: `Top`, `SecondFromTop`, `Bottom`, and `Shuffle`. These placements share the owner-zone
movement transaction: Commander destination choices precede position choices, and all required
choices finish before the exact object moves. When two or more of one owner's cards go to the top or
bottom of their library together, that owner then arranges them privately (CR 401.4), owners in
APNAP order, before anything moves; opponents see which cards moved but not their order.

An Aura that any effect puts onto the battlefield unattached needs no extra RON: the shared entry
pipeline asks the player it enters under what it enchants, or leaves it in its current zone when
nothing is legal (CR 303.4f-g). Triumphant Reckoning, Rescue Skiff and Banishing Light rely on this.

`MoveGraveyardCards` to `Hand`, `LibraryTop` or `LibraryBottom` uses this same transaction, so
Gravepurge and Bone Harvest get the arrangement and graveyard commanders get their CR 903.9b
choice. Second-from-top and owner-choice placements remain single-object instructions. Brainstorm's
private ordered hand-return transaction retains its separate selection and reveal boundary.
Keep this operation in the owning
Program, not in a legacy effect list; registry validation rejects flat
`PutInOwnersLibrary` entries. For example, an owner-choice mode is authored as:

```ron
spell_effect: [],
spell_program: Some((
  body: (steps: [
    (id: "return_to_library", kind: Perform(PutInOwnersLibrary(
      subject: Chosen((kind: Creature)), placement: OwnerChoiceTopOrBottom
    )))
  ], yields: []),
  target_bindings: [(instruction_id: "return_to_library", role: Subject, target_group_index: 0)],
)),
targeting: Some((groups: [(min: 1, max: 1, prompt: "Choose target creature", effect_indices: [])])),
```

Ability Programs also admit `PutInOwnersLibrary(Source, placement)` for every placement except
`Shuffle`: "put this permanent on top of its owner's library". It moves the exact source incarnation
the ability came from (CR 400.7, 608.2b) and does nothing once that object has left the battlefield,
so the rest of the ability still resolves and the departed card stays in its new zone (Sensei's
Divining Top ruling 2016-06-08). Order relative to earlier instructions is the Program's: Top's
`Draw(count: 1)` then the Source placement draws first. A Source `Shuffle` is rejected because
CR 701.24c would still shuffle a departed source's owner's library, which this single-object
placement does not express. Wayward Soul and Fencer Clique use the activated form; Shivan Wumpus
and Argothian Wurm gate it behind an `IfResult` on an optional sacrifice receipt (below). Spell
Programs and legacy effect lists still reject a Source subject.

`ChooseAndSacrifice(optional: true)` is "may sacrifice": each recipient, in APNAP order, chooses
from none up to `count` matching permanents they control, and a later recipient is still asked
after an earlier one sacrifices (CR 101.4; Shivan Wumpus ruling 2007-02-01). A player with no
candidate is not asked. All chosen permanents are then sacrificed at once, and the bound
`CardResultCohort(Sacrifice)` receipt holds exactly those permanents, completing empty when everyone
declines. Omit `count` for "sacrifice any number", which requires `optional: true`; a following
`Draw(count: Count(BoundCardResultCount(aggregation: Total)))` draws that many (Pitiless Carnage).
"If a player does" is `IfResult(CardResultCount(result: .., min: Some(1)))` over that
receipt. The flag defaults to `false` and is serialized only when set, so existing mandatory
definitions keep their shape.

`or_discard: true` makes that "may sacrifice a permanent of their choice or discard a card" (Osseous
Sticktwister). It requires `optional: true`, `count: 1` and no `restriction`. Each recipient in turn
order chooses to sacrifice, to discard or neither, sees only what they can do, and is skipped when
they can do nothing. The action is public and the card stays hidden until all chosen sacrifices and
discards happen as one event. The first binding holds only the sacrificed permanents, so read who
acted from the `PlayerOutcomes` second binding.

"Target opponent sacrifices ... of their choice" is `players: TargetedPlayer(group_index: 0, kind:
OpponentPlayer)`, bound to that effect's own target group. `count` is any `Amount` and may read that
player's permanents, so "half the creatures they control, rounded up" is `DivideRoundedDown` over an
`Affine` of the count plus one. `Count(PlayerLifeAggregate(players: TargetedPlayer(..), ..))` reads
the targeted player's life the same way (Rush of Dread). Both are rejected on an instruction that
does not target a player.

The other admitted ability-Program form is `PutInOwnersLibrary(AttachedObject, Shuffle)`. It uses the
ability source's current attachment when one remains, or the source incarnation's captured
departure last-known attachment when the Aura has left. That record retains the attached object's
owner, ObjectId, and zone-change generation: a stale target is never replaced by the same physical
card after it changes zones, while its known owner's library still shuffles as instructed. A live
Aura detached before it leaves has no attached-object choice. For a declared Commander, its owner
chooses Command zone or Library before the library placement is applied; choosing Command for a
Shuffle placement still shuffles that owner's library (CR 903.9b, 701.24c).

Ability programs use the ability context. A triggered program may use `AffectedPlayer` for a
draw/discard recipient or as a `Choose` chooser only when its trigger supplies that event-time
player; registry validation requires the captured input before instruction zero. For `Draw`, a
triggered program may also use `EachOtherPlayerThanAffectedPlayer` with that required captured
player. Activated programs have no trigger input and cannot use these event-player forms. If the
captured chooser has left, the pending decision delegates with a fresh per-deciding-player prompt
ID; this does not change the ability controller or a compiled payer. Effect-created activated or triggered
abilities cannot own authored programs (including modal program bodies) except for the exact-object
next-end-step child specified above and Arcane Denial's child shape. Do not author targetful
activated abilities with `ChosenOpponent` target
groups from Hand or Graveyard: the opponent-choice activation path is
available only for battlefield sources, and model/registry validation rejects this authored shape.
This boundary is specific to opponent-selected groups; direct controller-chosen target groups are
not rejected solely because an activated ability's source zone is Hand or Graveyard. Legacy
abilities retain their existing validation path.

`CreateTokenCopies(source: TriggerObject)` consumes the captured `TriggerObservedObject` input.
Flameshadow Conjuring uses it as the typed token-batch producer for its shared Haste and
delayed-exile cohort; Molten Echoes uses the same mandatory three-instruction body behind its
linked creature-type trigger filter. Mirrorworks uses the observed entry object but keeps its copy
result resultless. Registry admission requires the exact triggered ability owner to observe a
permanent entry; runtime checks the captured reference and its matching current or last-known copy
snapshot before instruction zero and each program-unit resume. Non-entry triggers and activated
ability owners do not supply this input.

`CreateTokenCopies(source: ExiledCards)` copies every card in the exile receipt of a spell Program's
targeted `MoveGraveyardCards(destination: Exile)`, creating all tokens at once.
`sacrifice_timing: Some(ControllerNextEndStep)` is "at the beginning of your next end step, sacrifice
those tokens"; only your own end step counts, including this turn's (Foggy Swamp Visions).

`CreateTokenCopies(source: LinkedExile(...))` is available to top-level ability Programs. The
compiler requires ability context and a top-level ability owner; registry validation resolves the
named producer ability and link to exactly one same-face `Exile` producer and its matching linked
consumer. Mimic Vat uses count 1 with `producer_ability_id: "imprint"` and
`linked_exile_id: "imprinted_card"`, then shares its `TokenCopyBatch` result with `Haste` and the
next-end-step delayed `Exile` consumer. A different fixed count or top-level ability owner can use
the same typed contract after its named pair passes registry validation. The producer result may
instead be discarded or bound under another local name, but consumers still require that typed
input. Empty linked exile yields no copy and registers no delayed observer. The matching flat-list
Haste and delayed-Exile consumers of `PreviousEffectObjects` are retired; ordinary flat token-copy
lists remain supported for noncohort consumers.

Declare each target role in `CardProgram.target_bindings` by its stable instruction `id`, role and
zero-based `target_group_index`. Target groups remain in the owner's `TargetingDef`; use an empty
`effect_indices` list for program groups. Every targeted instruction role must bind exactly once,
and every group must reference at least one role. A target group intersects its roles' filters just
as a legacy group intersects its effects; use separate groups when distinct instructions have
different requirements, including targetful leaves in separate conditional branches. All groups
for the owner are announced and revalidated even when a branch is not selected. Mode groups are
local to their mode, not flattened across sibling modes.

A group's optional `relation` relates its chosen targets to each other. `SameGraveyard` ("from a
single graveyard") requires graveyard-card roles and one owner for every chosen card.
`DifferentControllers` ("controlled by different players", Run Away Together) requires a
controller-chosen, permanent-only group with `max >= 2`; no two chosen permanents may share a
controller at cast time, and on resolution a target is illegal when another target of the group
has the same current or last-known controller (CR 608.2b). `SamePlayerAs(n)` ("...in that
player's graveyard", Goblin Welder) relates a group to one earlier group that declares no relation
of its own; each target's key is its group's domain player (a permanent's controller, a graveyard
card's owner) and both groups' keys must match. The engine publishes one opaque key per candidate
in `LegalTargetGroup.relation` on every covered group, with `related_group_indices` naming the
other group; clients compare keys and never derive owner or controller.

Omit `prompt` when the shared formatter can describe the target group from its validated roles,
filters, and bounds. It can describe filter alternatives, target distinctness, and chooser-relative
constraints in both legacy and Program groups. Supply a `prompt` override when the generated wording
needs additional guidance or validation requires one.

When several supported instructions share one target filter and group, `CardProgram.target_aliases`
can name that owner-local pair, for example `(name: "creature", group_index: 0,
filter: (kind: Creature, controller: You))`. Use `TargetAlias("creature")` in supported effect
subject and condition-object positions; the compiler lowers it to the existing `Chosen(filter)`,
generated instruction binding, and `ChosenTarget(group_index, target_index: 0)` forms. An alias
requires a singleton group with bounds `0..1` or `1..1`, retains that group's optionality, and must
be used by a supported effect target. Keep `target_bindings` for non-alias roles; one instruction
cannot combine an explicit binding with an alias-generated binding. Aliases belong only to their
declaring `CardProgram`; they do not resolve inside nested child definitions or sibling owners.
The source marker owns a `String`, so `ConditionObjectRef` and `ResolutionReceiptCondition` now
implement `Clone` rather than `Copy`.

For example, Calamitous Tide's return instruction uses its optional group 0; the following draw
and discard steps have no target binding:

```ron
spell_program: Some((body: (steps: [
  (id: "return_creature", kind: Perform(ReturnToOwnersHand(
    subject: Chosen((kind: Creature))))),
  (id: "draw_two", kind: Perform(Draw(who: Controller, count: 2))),
  (id: "discard_one", kind: Perform(Discard(who: Controller, quantity: Exact(1)))),
], yields: []), target_bindings: [
  (instruction_id: "return_creature", role: Subject, target_group_index: 0),
])),
targeting: Some((groups: [(min: 0, max: 2, prompt: "Choose up to two target creatures", effect_indices: [])])),
```

The current target-history profile is Face-only: only a nonmodal spell-face `ProgramOwnerId::Face`
may use it. Modal spell `FaceMode` Programs are unsupported because `ChosenTarget` history reads the
flattened stack `targets`, while mode-local targets live in `chosen_modes`; they fail the Program
condition allowlist with diagnostic prefix `If condition uses context outside`. For a face-owned
spell, the profile is intentionally specialized to a condition that reads the cast-time target after
a chosen-Creature Exile:
`If(ObjectWasDealtDamageThisTurn(ChosenTarget(0, 0)))` is admitted only with one required singleton
Creature group 0, exactly one unlinked `Exile(Chosen(Creature))` bound as its `Subject`, and the
condition after that Exile. The existing stack target record supplies the original ObjectId and
zone-change generation, so this profile adds no mutable capture state and does not re-resolve by
ObjectId after the zone change. Other condition shapes, target indices/groups, optional or
multi-target schemas, linked Exile, and mismatched or missing bindings remain unsupported.
`Shredder's Technique` and `Calamitous Tide` are real
spell-Program analogues for binding a chosen Subject to a target group; neither broadens this
history-condition profile. Sold Out is the current use of the history query, so keep this admission
narrow until another card has a reviewed mechanics case. Its direct `CreateTokens` rider retains the
ordinary token-operation admission.

`bind` names an operation's typed result. `input: Some("name")` consumes an earlier in-scope
result: untap requires a permanent selection; library-top placement requires an ordered hand
selection. There is no implicit "previous instruction" input. Bindings cannot be shadowed or
read forward/across sibling scopes. Each branch explicitly lists its `yields`; both arms must
yield compatible types, and an `If` binding exports their joined result to its parent.
Conditions are evaluated on entry and are not reevaluated after a private choice resumes.

`IfResult(Count(result: "name", min: ..., max: ...))` checks any typed count. `DamageTarget` binds up
to three results in order: the damaged permanents, the excess damage (CR 120.10), and the part of that
excess dealt to creatures. "If excess damage was dealt to a creature this way" reads the third with
`min: Some(1)` (Vikya, Scorching Stalwart).

A Surveil `LibraryPartition` binds one count: the cards it put on top of the library. "For each card
you put on top of your library, you draw a card and you lose 3 life" (Starving Revenant) repeats the
steps once per card, the second time inside an `IfResult` with `min: Some(2)`. Do not add them up into
one draw and one life loss: each loss is its own event (CR 608.2c). The count holds no cards, because
the cards on top are hidden.

`IfResult(CardResultCount(result: "name", min: ..., max: ..., card_type: ...))` checks a named,
earlier in-scope `CardResultCohort` or imported `CastPaymentCohort`. Without `card_type` it also reads
a `Draw` result, for "if you draw one or more cards this way" (Transcendent Archaic). It has ordinary optional
minimum/maximum bounds: at least one bound is required, and a bound cannot exceed the producer's
declared cardinality. Optional `card_type` matches the result's recorded `matched_card_types`;
runtime does not classify the current card after it moves. Discard-payment receipts retain their
action-time type knowledge. A bound `Sacrifice(Source)` receipt captures the source's effective
characteristics, including supertypes needed by `BasicLand`, before any selected permanent moves,
then keeps its committed Battlefield movement provenance, action, ObjectId, generation and
instructed player. The predicate has no ambient `PreviousEffect` or `Payment` source or
action/player selector. `Sacrifice(Source)` in an ability Program, `Mill`, and Grab the Prize's
imported discard are typed producer examples; this compiler surface does not establish complete-card
readiness for other owners. The flat `ChooseResolutionBranch` `CardResultCount` requirement was
retired; its card owners moved to typed Programs. Named Program
`ProgramResultCondition::CardResultCount` and `CountExpression` result-count consumers remain live;
this retirement covers that branch requirement only.

`ChooseLinkedExiledCard` has one authored Program shape: a mandatory (`optional: false`)
ability-owned `Perform` leaf with destination `OwnerGraveyard`. The result slot is a typed
`LinkedExileCardResultCohort` keyed to the exact `producer_ability_id` and `linked_exile_id`, with
cardinality 0..1. When a player accepts an offered card, the engine records that exact selected
object's pre-move `ActionFacts` and effective type snapshot, then attempts the move to its owner's
graveyard. A following `CardResultCount` reads the selection facts, not a guessed result from a
successful destination move; if a replacement changes the attempted destination, the selected
card's recorded type still drives the printed type condition. An empty eligible cohort completes with
an empty result. The linked key retains the physical source ObjectId and zone-change generation,
producer identity, link ID, and occurrence.
The chooser sees only current linked records that still match the filter and exact live generation.
For this Program profile, candidates must be face-up in Exile when first offered, when a saved offer
is refreshed, and when an answer is validated. A prior Hideaway viewer's private look permission
never grants a delegated chooser access; registry admission rejects a Hideaway producer for the
matching mandatory Program consumer.

In the handwritten [Currency Converter definition](../data/currency_converter.ron), the first triggered-ability owner, `discard_to_exile`, uses a separate finite
Program profile: the discard trigger supplies its exact captured event object to one optional,
free Controller `Choose`; its sole `EffectsApplicable` branch performs only linked
`Exile(TriggerObject, "exiled_cards")`, and its `Otherwise` block is empty. The compiled
`TriggerLinkedExileObject` requirement admits only an event that supplies that object (or an
explicitly captured trigger-object reference), and the choice checks the existing object-generation
and zone rules before offering the branch. For this Currency trigger, that means the exact discarded
card must still be the same graveyard incarnation. An empty/declined choice makes no linked record.
This does not migrate `draw_then_discard` or alter the later `return_linked_card` consumer. Its
compiler profile and exact linked subject are covered by
`currency_discard_to_exile_program_admits_only_its_exact_linked_exile_choice` and
`linked_exile_program_input_requires_an_exact_event_object_source`; actual-card tests cover
multi-card identity, replacement, decline, stale generation, and accepted-command replay. The
source-owner departure scenario has the Converter owner leave while the other player controls and
resolves the already-begun discard ability. CR 800.4a removes the departed owner's permanent; CR
608.2m lets the begun ability finish. This checks source removal and retained last-known trigger
context, not chooser delegation under CR 800.4g.

A top-level ability Program may use a linked-exile receipt only inside one optional Controller
`Choose` with one free `EffectsApplicable` branch and empty `Otherwise`. The branch binds a typed
0..1 `TriggerObjectLinkedExileReceipt` from `Exile(TriggerObject, link)` and passes that exact slot
to `ReturnOtherLinkedExiledCards` with the owner's top-level ability ID and same link. Any
intervening steps must be input-free, unbound `Perform` instructions; the receipt cannot escape the
branch or be consumed by another instruction. The registry requires the trigger to supply
`TriggerLinkedExileObject` and validates the matching Exile producer on the same face. The receipt
identifies the newly linked event incarnation so the return skips only that object. The compiler
also records a private optional-cost departure policy for this profile; although the choice has no
separate `ResolutionCost`, a departed Controller has not paid the optional action cost and takes
`Otherwise` under CR 800.4f (an inference from that rule). Ordinary non-cost Program choices
continue to delegate under CR 800.4g.

The begun mandatory choice keeps its original ability-controller attribution and
Program cursor through the narrow active/saved departure path for this profile. When that ability
has begun resolving, CR 800.4a makes its departed controller's noncard stack object cease to exist;
CR 608.2m requires the already-resolving ability to finish. The retained Program is execution state,
not a new stack object. A source leave does not rebind the begun occurrence to a later source
incarnation. If the chooser has left, CR 800.4g lets the ability controller choose a replacement
chooser. If that controller has also left, this runtime applies CR 800.4h so the next live player
makes that selector choice. This two-step selector policy is an explicit engine interpretation, not
an example stated by the rules.
Delegation changes who supplies the resolution choice, not the ability-controller attribution or
result's recorded card owner. If every offered card is no longer available, the instruction completes
with an empty cohort. A later `CreateTokens(..., who: Controller)` instruction does not create a
token for the departed original controller (CR 800.4b). This is specialized to the existing Currency
Converter return ability and does not widen other linked choices or general ability-departure
behavior. Nautiloid Ship's optional `ChooseLinkedExiledCard` return-to-controller-battlefield path
remains unchanged. An ability Program may use `PlayLinkedExiledCard` as a resultless leaf only
with `play_kind: Play`, `filter: None`, and no source return to its owner's hand if cast. The leaf
may be followed by later Program instructions; when its linked-play cohort finishes, the engine
resumes the saved Program cursor so that the remaining instructions resolve once. This profile
does not add `Cast`, filtered Play, or source-return forms to Programs. Mosswort Bridge's
`activated_02` uses this generic profile inside its optional Controller `Choose`; its card condition
checks that Controller creatures have total power of at least 10. Program `TotalPower` conditions
accept any model-valid inclusive bounds and battlefield filter, while rejecting observed-object
exclusion and `TargetedPlayer` cohorts. This optional non-cost choice uses
`DelegateNonCostChoice`; it does not
use Mimic Vat's optional-cost departure policy. Linked producer identity, card generation, and
choice visibility remain validated by the existing linked-Exile rules.

`Mill` may bind a typed `CardResultCohort`. In a spell or triggered-ability program, `ChooseCard`
accepts these exact source shapes: `WholeCurrentGraveyard`, which searches the controller's current
graveyard without an input, or `CardResultCohort(players: ...)`, which requires
`input: Some("earlier_mill")` bound to an earlier `Mill` in scope. The cohort form is exactly that
Mill instruction's committed output, including when empty; it does not fall back to cards already
in the graveyard. `ActionFacts` entries from other actions are not movement evidence and cannot
satisfy this selector. Current CardResult bindings for this source are limited to Mill.

`source: EveryGraveyard` is "a card from a graveyard": any player's, with no target. An empty
`filter: ()` is any card, and `destination: Exile` exiles one card. "Surveil 2, then exile a card
from a graveyard" is a Program of `LibraryPartition(.., kind: Surveil)` and that `ChooseCard` (Kaya,
Spirits' Justice).

The filtered picker considers only exact, still-live, face-up public output incarnations in the
graveyard, battlefield, exile, stack or command zone. Hidden destinations and `UnknownHidden`
outputs are ineligible and never appear in the candidate projection. The selector checks current
rules characteristics; battlefield continuous effects apply, while `printed_power` remains a
printed characteristic. A stack candidate must be the exact physical spell cast, not a copy or
ability. `ChooseCard` accepts `Hand`, `LibraryTop`, `LibraryBottom` or `Battlefield(tapped: ...)`
destinations in a spell or triggered-ability program. `Battlefield` requires a filter that proves
every match is a permanent card (CR 110.4), enters under the Program controller's control through
the ordinary zone-entry batch, and skips candidates already on the battlefield or on the stack. Commander replacement uses the commander's owner's choice
and the same movement path.

```ron
(id: "mill_four", bind: ["milled"], input: None,
  kind: Perform(Mill(count: 4, who: Controller))),
(id: "return_milled_land", bind: [], input: Some("milled"),
  kind: Perform(ChooseCard(
    source: CardResultCohort(players: Controller),
    filter: (card_type: Some(Land)),
    destination: Hand,
    optional: true,
  ))),
```

`ChooseCard` may bind one `CardResultCohort` with action `ChooseCard` and cardinality `0..1`: the
card its chooser picked, or a completed empty result after a decline or with no candidate. The
receipt is fixed when the choice is accepted, so "If you don't" checks the choice and not where the
card ended up (CR 118.12), for example when its owner puts a chosen commander into the command
zone. Read it with `IfResult`; the binding is optional. Ostrich-Horse and Ainok Wayfarer end with:

```ron
(id: "take_land", bind: ["taken"], input: Some("milled"), kind: Perform(ChooseCard(
  source: CardResultCohort(players: Controller), filter: (card_type: Some(Land)),
  destination: Hand, optional: true))),
(id: "if_you_dont", kind: IfResult(
  condition: CardResultCount(result: "taken", max: Some(0)),
  yes: (steps: [(id: "put_counter",
    kind: Perform(PutCounters(counter: PlusOnePlusOne, count: 1, subject: Source)))]),
  no: ())),
```

`count: 2` chooses up to that many cards (exactly that many, if able, without `optional`), which move
at the same time: "put up to two creature and/or land cards from among the milled cards into your
hand" (Smuggler's Surprise). A bound receipt then has cardinality `0..count`. From
`WholeCurrentGraveyard`, `max_total_mana_value: Some(4)` limits one or two cards by their combined
mana value, and may put them onto the battlefield together (Lively Dirge). Neither choice targets.

`WholeCurrentGraveyard` remains a separate, explicit source. Do not replace it with the Mill cohort
when an effect allows any currently matching graveyard card, or reverse that substitution when the
Oracle instruction limits the choice to cards moved by one specific instruction.

Combustible Gearhulk uses a deliberately narrower targeted-choice profile. `Choose` may use
`chooser: TargetedPlayer(OpponentPlayer)` only when it is optional; its branches are all free, or all
paid with the discard and sacrifice costs described above for Thornplate Intimidator. Its compiled
target binding pairs exactly one `DamagePlayer` or `LoseLife` with that same singleton opponent
target group. The group is resolved recursively through nested blocks and through the owning
ability or mode's local target context. In `Otherwise`, `Mill(who: Controller)` binds the named
`milled` result, and `DamagePlayer` reads that exact slot with `input: Some("milled")` and a
`CardResultCharacteristicSum` over its mana values. The previous-effect sum requires an explicitly
bound typed card-result cohort; its action, player scope, and optional card-type filter must match
the producer slot. A sibling instruction may intervene, a typed slot may be inherited into a nested
branch, and `DivideRoundedDown` may wrap the sum. Ambient previous-result reads, unbound or
mismatched input slots, mismatched filters, and affine wrappers are rejected. The sum primitive is
shared with other typed card-result consumers rather than being limited to Gearhulk. Delegating the
pending choice after target departure changes the chooser only. The original target remains the
damage recipient, and the resolving trigger retains Gearhulk source LKI after source departure
(CR 113.7a, 608.2b, 608.2h, 608.2m, 800.4a, 800.4g). Its actual-card scenarios cover the exact
Mill receipts, short-library draw branch, Narset's controller-scoped draw, target departure,
delegated replay, and ordered prevention. Compiler regressions also reject paid Mana and Waterbend
branches and mismatched target groups. The model tests
`program_compiler_accepts_gearhulk_targeted_choose_and_damage_group`,
`program_compiler_recursively_accepts_gearhulk_targeted_choose_in_otherwise`,
`program_compiler_accepts_generic_typed_mill_characteristic_sum`,
`program_compiler_accepts_non_controller_card_result_across_resultless_sibling`,
`program_compiler_requires_a_typed_input_for_previous_effect_characteristic_sums`,
`program_compiler_accepts_an_inherited_typed_mill_slot`,
`program_compiler_checks_generic_characteristic_sum_action_and_player_scope`,
`program_compiler_rejects_invalid_gearhulk_target_group_contracts`,
`program_compiler_rejects_paid_mana_targeted_optional_choose`, and
`program_compiler_rejects_paid_waterbend_targeted_optional_choose` cover the compiler contract.
The controller loses when the chosen draw-three instruction attempts to draw from a library with
fewer than three cards (CR 121.2, 104.3c).
This does not change existing `Controller`, `AffectedPlayer`, or `SourceController` chooser profiles;
other paid or targeted-player forms remain outside this subset. Ordinary Mill receipt coverage does
not establish a general Mill zone-replacement contract; Rest in Peace is not covered.

`Discard` produces a typed result containing committed discard batches, captured card-type
knowledge and a separate outcome. `IfResult` can inspect an earlier in-scope discard binding:
`DiscardCount(result: "discarded", players: Controller, card_type: Some(Nonland), min: Some(1))`
or `DiscardOutcome(result: "discarded", outcome: ChosenToPay)`. Counts use committed receipts;
an unrevealed discard into a hidden destination has unknown characteristics and cannot satisfy a
card-type predicate. A public madness exile retains known characteristics. Results become usable
only after the discard transaction, replacement choices and chosen ordering finish.

`Discard(quantity: OptionalExact(2))` offers either zero or exactly two eligible cards, with the
same rule for any positive literal. The server rejects a partial nonzero answer before mutation.
An empty answer yields `Declined`; too few eligible cards yields `Unpayable` without a prompt.
An exact choice yields `ChosenToPay` independently of replacement destinations or receipt count.
Use that outcome for a subsequent "if you do" instruction. Mandatory discard yields `Performed`;
do not infer optional payment from a nonempty receipt or an ordinary `UpTo` selection.

A spell leaving the stack without resolving names its card's destination. `CounterTargetSpell`
takes `destination: Graveyard` (default; omitted when serialized), `Exile` (Dissipate),
`OwnersHand` (Remand), `OwnersLibraryTop` (Lapse of Certainty) or `OwnersLibraryBottom` for the
card's own "if that spell is countered this way" text; an uncounterable spell stays on the stack.
`ReturnTargetSpellToOwnersHand` (Take It Back) is not a counter and also moves an uncounterable
spell. Flashback and harmonize still exile the card, a copy ceases to exist, and hand or library
destinations offer a declared commander's owner the CR 903.9b command zone before the move. A soft
counter (`unless_controller_pays*`) admits only the graveyard or exile destination.

`CounterTargetSpell(unless_controller_pays: Some(amount))` exposes one optional typed result only
for any live Program amount (a positive literal or a public quantity read as the counter
resolves). Bind it to consume the accepted payment outcome with
`IfResult(CounterPayment(result: "payment", outcome: Paid))`; the status type also supports
`Declined`, `NotOffered` and `ForcedUnpaid`. `Paid` is published only after the payer accepts and the payment
transaction commits. `Declined` records the accepted decline even when the target spell cannot be
countered. `ForcedUnpaid` records an already-offered payment whose payer leaves before answering;
after departure cleanup the engine consumes that standalone choice and resumes the retained
source's parked cursor without delegation or an accepted decline. `NotOffered` records a completed
counter instruction that begins without its captured
spell still on the stack, including when an earlier instruction removed it or its zone-change
generation no longer matches. It also records a target-group skip when another legal group keeps
the program resolving. A failed/unpayable Pay submission leaves the existing offer pending and
publishes no result, and the all-targets-illegal exit still bypasses the program. Binding is optional
so plain counter leaves and existing fixed-cost counter leaves that do not consume the result remain
valid; `unless_controller_pays: None` has no output. Programs continue
to reject `unless_controller_pays_by_cast_cost`, which needs cast-time receipt inputs outside this
typed result contract. Conditions must read a dominating in-scope binding of the matching result
type; missing, forward and wrong-type references fail compilation.

`CounterTargetAbility` can bind an optional `CounteredAbilitySource` result (`0..1`), which stores
the exact source ObjectId and zone-change generation only when the targeted stack ability was
actually countered and had a permanent source. `IfResult(CounteredAbilitySourceMatches(result:
"name"))` is false for a completed counter with no receipt; otherwise it checks that the captured
incarnation is still a battlefield permanent and currently an artifact, creature, or planeswalker.
This follows Tishana's Tidebinder's ruling that the source types are checked as its triggered ability
resolves. Its narrow typed consumer is `RemoveAllAbilities(subject: PreviousEffectObject, duration:
WhileSourceOnBattlefield)` in an ability Program, with `input: Some("name")` bound to that receipt.
The former implicit flat-list `PreviousEffectObject` route is rejected recursively; other flat
`RemoveAllAbilities` subjects remain valid, including The Wondrous Wasp's chosen-creature effect.
Teferi, Temporal Pilgrim's `activated_01` and The Wondrous Wasp's ETB exercise the reusable
`StackAbility` role with real activated and triggered abilities, respectively. The countered-source
receipt is a narrow composition for Tidebinder, not a general-purpose stack-object receipt.
The card's current-characteristic and duration behavior follows CR 608.2b-c and 611.2b; a returned
source is a new object under CR 400.7. No protocol or client targeting contract is introduced.

For example, the land-choice tail of Frantic Search is:

```ron
spell_program: Some((body: (
  steps: [
    (id: "choose_lands", bind: ["lands"], kind: Perform(ChoosePermanents(
      chooser: Controller,
      filter: (kind: AnyPermanent, permanent_types: [Land]),
      min: 0,
      max: 3,
    ))),
    (id: "untap_lands", input: Some("lands"), kind: Perform(UntapChosenPermanents)),
  ],
  yields: [],
))),
```

This fragment still needs the preceding draw/discard instructions and complete-card evidence.
[Brainstorm](../data/brainstorm.ron) demonstrates fixed draws followed by private ordered hand
selection and bound library-top placement; that body also fits Brainstone and Jace, the Mind
Sculptor's draw/put-back ability, without admitting their other mechanics or ability contexts.
Selection does not move cards; the placement instruction uses generation-bound selected identities.
The two hand-selection/placement leaves are program-only and are rejected in ordinary effect lists.
`DrawDiscard` and its legacy source-lowering path are not accepted. Express
an ordered sequence as separate `Draw` and `Discard` program instructions, adding a typed
`IfResult` branch when later actions depend on the discard outcome. The finite authored face, mode,
activated-ability and triggered-ability programs, including the target signatures described above,
are admitted.

### Connive

"[This creature] connives" is `Connive(subject: Source)`. "Target creature you control connives" is
`Connive(subject: Chosen((kind: Creature, controller: You)))` with a one-target group. "Connives N" or
"connives X" adds `count:` as an `Amount`, such as `count: 2` or Spymaster's Vault's
`count: Count(CreatureDeathsThisTurn)`. An omitted `count` is 1. The engine runs CR 701.50 as one
keyword action. The controller draws N, then discards exactly N chosen from the whole hand (fewer if
the hand is smaller). Then the subject gets one +1/+1 counter for each nonland card discarded this
way, counted from the discard receipt, so a hidden Library of Leng discard still counts. Draw
replacements, the discard choice and counter replacements can each pause the action. It resumes
through `ParkedStackResolution::leaf_action` without a new completion variant, and nobody receives
priority between the discard and the counter. A subject that has left the battlefield still makes its
controller draw and discard (CR 701.50b) but gets no counter. A count of 0 does nothing
(CR 701.50e), and an authored `count: 0` is rejected. `Source`, `Chosen` and `TriggerObject` ("have
it connive", Baron Strucker) subjects are accepted;
`Connive` is not yet in the resolution-program whitelist. The engine fires
`GameEvent::Connived` but no trigger observes it yet, so "whenever a creature you control connives"
cards still need that observer. The reviewed owners are the twelve issue #303 cards in
`tests/issue_303_connive.rs`.

`rounds: Some(amount)` repeats a one-permanent `optional: true, or_discard: true` choice that many
times (Rottenmouth Viper's "for each blight counter on it, each opponent loses 4 life unless that
player sacrifices a nonland permanent of their choice or discards a card"). Each player makes every
choice in turn order, never offering one object twice, and then everything happens at once. The second
bound result holds one outcome per player per round, so a following
`LoseLife(amount: Fixed(4), who: ProgramInputPlayers(DidNot))` applies once for each declined round.

### Distributing and doubling counters

"Distribute N counters among any number of [creatures]", without "target", is the Program or spell
effect `DistributeCountersAmong(counter: .., count: N, filter: ..)`. The controller divides them as it
resolves among the permanents that match then (Crashing Wave).

"Distribute N counters among one, two, or ... target creatures" is `DistributeCounters(counter: ...,
count: N, subject: Chosen((kind: Creature)))`. The player divides the counters while choosing
targets (CR 601.2d), so it is accepted only once, directly in an effect list: an instant's or
sorcery's `spell_effect` (Synchronized Charge, Biogenic Upgrade), one mode of a modal spell, or a
nonmodal activated or triggered ability of a battlefield permanent. Its target group's `max` cannot
exceed N. Modes of abilities, Programs and nested instructions do not support it yet.

"Double the number of +1/+1 counters on ..." is `DoubleCounters(counter: Some(PlusOnePlusOne),
subject: ...)`; omit `counter` to double every kind (Deepglow Skate). It may be the instruction of a
`Conditional`. For "on those creatures", bind it to the distribution's target group, as Omnivorous
Flytrap and Biogenic Upgrade do with `effect_indices: [0, 1]`.

### Endure

"[This creature] endures N" is the program instruction `Endure(subject: Source, amount: N)`, and
"it endures X" for an observed permanent (Warden of the Grove's entering creature) is
`Endure(subject: TriggerObject, amount: ...)`. `amount` is any program `Amount`, such as `2`,
`"X"` for an activation's announced X (write it quoted: a bare `X` parses as `EventCount`), or
`Count(SourceTotalCounterCount)`. `subject` defaults to `Source`. Do not author the two outcomes
as a `Choose` by hand. The compiler expands `Endure` into one nonoptional resolution choice made by
the enduring permanent's controller (last-known controller once it has left): exactly N +1/+1
counters on that permanent, or one N/N white Spirit creature token for that controller (CR 701.63a).
The counters branch is live only while the permanent can receive N counters, so a departed or
counter-prohibited permanent creates the Spirit without a prompt. Endure 0 does nothing
(CR 701.63b): an authored fixed 0 is rejected and a dynamic 0 offers no branch. The Spirit is the
single `spirit_w_x_x` token, sized by `CreateTokens.power_toughness` (CR 111.4), so there is no
per-size Spirit token. `TriggerObject` endure needs a trigger that observes a permanent entering or
leaving the battlefield. `Endure` is ability-only; it cannot consume or bind results, and its leaves
take the reserved ids `<id>_counters` and `<id>_spirit`. The reviewed owners are the issue #142/#459 cards and the
six issue #347 cards in `tests/issue_347_endure_cohort.rs`.

"Pay X life" in an activation cost is `PayXLife`, beside a `Mana` cost that contains `{X}`
(Krumar Initiate: `costs: [Mana("{X}{B}"), Tap, PayXLife]`). It pays life equal to the announced X
together with any other life cost (CR 119.4), pays nothing for X = 0, and is rejected without an
`{X}` mana cost or when repeated.

### Creature scopes

"Creatures you control get ...", "other Goblins have ..." and other untargeted creature sets use
`CreatureScopeFilter`. It holds only the scope-relative fields: `controller` (relative to the source's
current controller; `TargetedPlayer` is one-shot only) and `exclude_self` ("other"). Every
descriptive predicate goes in `matching`, which is the shared battlefield `ObjectFilter` vocabulary
and must say `kind: Creature`. Example: `(controller: Some(YouControl), exclude_self: true, matching:
(kind: Creature, tapped: Some(true), required_supertypes: ["Legendary"]))`. Omit `matching` for every
creature. A scope is not a target (CR 115). Hexproof, shroud and ward never apply to it, and validation
rejects the target-relative `controller`, `owner` and `excluded_objects` inside `matching`. Static
scopes are re-evaluated continuously (CR 611.3a). One-shot scopes are fixed at resolution (CR 611.2c).
Continuous scopes follow the per-layer read rule under "Battlefield count and condition filters"
below, as scopes: a keyword grant cannot select by keyword, and no continuous scope can select by
power or toughness. Retired flat fields (`subtype`, `color`,
`required_keyword`, `name`, `attacking`, counters) are rejected, never ignored.

### Damage to permanents and players at once

"Deals N damage to each creature and each player" and "to each opponent and each creature they
control" are one damage event (CR 120.2b, 120.4). Author them as one `DamageAll`, never as a
`DamageAll` followed by `DamagePlayer`. `players` scopes the damaged permanents' controllers, `kind`
selects the permanents, and `and_players` names the damaged players independently:
`DamageAll(amount: 2, kind: (kind: Creature), and_players: Some(All))` (Volcanic Fallout, Pestilence
Demon) and `DamageAll(amount: 1, players: Opponents, kind: (kind: Creature), and_players:
Some(Opponents))` (Tectonic Hazard). "Each creature and each opponent" keeps the default `players`
with `and_players: Some(Opponents)`. One batch means prevention and replacement see one event, and a
lifelink source gains its controller life once for the total (CR 120.3f, 702.15b), so "whenever you
gain life" triggers once. A targeted `and_players` must equal `players`. The `DamagedPermanents`
receipt still holds permanents only. A modal spell whose modes damage creatures or players
separately (Slagstorm) keeps one instruction per mode.

### Static "as long as" conditions

A layer-free "as long as X" (CR 604.1, 611.3a) goes on the static ability wrapper, beside
`ability_id` and `presentation`: `(ability_id: "static_01", presentation: OracleLines([2]),
condition: Some(ActivePlayer(players: Opponents)), definition: SpellGenericReduction(...))`. The
wrapper accepts it only on `MaximumHandSize`, `AdditionalTriggeredAbilityInstances`,
`SpellGenericReduction`, `SpecialActionGenericReduction`, `ActivatedAbilityGenericReduction`, `ProhibitPermanentChange`, `LibraryTopPermission`,
`GraveyardPlayPermission`, `LinkedExileCastPermission`, `DoubleControllerDraws`, `ProhibitSpellCasts`, `AttackTax` (Dáin, Lord of the Iron Hills),
`ControllerFirstEquipAlternativeCost`, `MayCastSelfAsThoughFlash` and
`ControllerMayCastSpellsAsThoughFlash` (`StaticAbilityDef::accepts_ability_condition`). It is validated once with `validate_live` and
checked live each time the rule is queried. Layer-dependent conditions (`AnthemPt`,
`AnthemKeyword`, `AttachedModifier`, `GrantTriggeredAbilityToPermanents`,
`PermanentTransformation`, `ConditionalSelfModifier`) stay on their variant, so the layer
pipeline evaluates them in CR 613.8 order. The registry rejects a wrapper condition on them. Entry
(`EntersTapped`), "unless" (`SelfDoesntUntapDuringUntapStepUnless`) and restriction
(`SelfCombatRestriction`) predicates are not "as long as" conditions and also stay on the variant.

A layered variant's condition is checked whenever characteristics are derived, with only the
static's own source to bind. The registry therefore rejects, at any `AllOf`/`AnyOf` depth, the
predicates that evaluator cannot define: `ObjectMatches` (an object's derived characteristics
would need CR 613.8 dependency order), `ObjectWasDealtDamageThisTurn`, and `ObjectTapped` or
`ObjectInCombat` on any object other than `Source`. Source status that is not a characteristic
(CR 109.3) reads through those two leaves. "As long as it's attacking" is
`ObjectInCombat(object: Source, role: Attacking)` (CR 508.1k, 506.4, 511.3): Kor Scythemaster has
first strike, Kitesail Corsair has flying and Grasping Scoundrel gets +1/+0 through
`ConditionalSelfModifier(condition: ObjectInCombat(object: Source, role: Attacking), keywords:
[FirstStrike])` or `delta_power: 1`. `Blocking` and `AttackingOrBlocking` use the same
`CombatRole` as `ObjectFilter.combat_role`. In resolution and intervening-if contexts the leaf may
also bind a chosen target; a bound object that left the battlefield, or a later incarnation of it,
is in no combat role.

### "If you controlled that permanent"

`ObjectControlledBy(object: ChosenTarget(group_index: 0, target_index: 0), players: Controller)`
asks who controls a chosen permanent as the instruction resolves: its current controller while it
is still on the battlefield, otherwise its last-known controller (CR 608.2h). Put it in a
`Conditional`, a Program `If` or a conditional amount after the instruction that moves the
permanent. It does not ask whether that instruction succeeded: Kellan, Inquisitive Prodigy still
draws for an indestructible artifact its controller controls. It is false when an optional target
was not chosen. `players: Opponents` is "if an opponent controls that permanent". The object must be
the single target of its group; trigger, while and static conditions reject it, because they have no
target. `ObjectMatches` with `controller: You` is false once the permanent has left. For "[do X] this
way", read the action's receipt instead.

### Spell-cast prohibitions

"[Players] can't cast [type] spells" (CR 101.2, 601.3) is one `SpellCastProhibition(players:
RelativePlayerSet, spell_type: Option<CardTypeFilter>)`, relative to the prohibition's controller.
A permanent carries it as `StaticAbilityDef::ProhibitSpellCasts(...)`; an emblem carries the same
value as `StaticEmblemEffect::ProhibitSpellCasts(...)`. Steel Golem is `ProhibitSpellCasts((players:
Controller, spell_type: Some(Creature)))`, Narset Transcendent's emblem `(players: Opponents,
spell_type: Some(Noncreature))`. "Your opponents can't cast spells during your turn" (Voice of
Victory, Dragonlord Dromoka, Kutzil, Jennifer Walters) is `(players: Opponents)` with the wrapper condition
`Some(ActivePlayer(players: Controller))`. The engine reads every functioning prohibition through
one query at each cast offer and each begin/commit, judging the face that would be cast (so a
face-down, Prototype or modal-face cast is judged by its own characteristics, CR 601.3a/601.3e).
An unbound `TargetedPlayer` is rejected. Not covered: "only during their own turn" (relative to
the caster rather than the controller), name, color or mana-value spell predicates, and
activation prohibitions.

### Casting as though it had flash

Two statics change when a spell may be cast (CR 601.3b, 601.3d, 609.4). Both take the wrapper
`condition` for "as long as" or "if", read live at each offer and as casting begins.

- "You may cast [type] spells as though they had flash" on a permanent is
  `ControllerMayCastSpellsAsThoughFlash()`, or with `spell_type: Some(Artifact)` for one card type
  (Shimmer Myr). High Fae Trickster has no condition; Captain Mar-Vell, Space-Born uses
  `Quantity(count: SpellsCastThisTurn(players: Relative(Opponents)), min: Some(1))`.
- "You may cast this spell as though it had flash" is `MayCastSelfAsThoughFlash` on the card itself
  (Serpent of the Pass). It works in every zone the card can be cast from (CR 113.6e).

The spell doesn't gain flash. Lands, activated abilities, prohibitions and plot's own timing are
unaffected. Printed flash stays `keywords: [Flash]`.

"You may cast this spell as though it had flash if you pay {2} more to cast it" (CR 601.3c) is an
optional cast-cost group plus the face's `instant_speed_cast_cost`, which names its option
(Harbinger of the Tides). Any cast-cost option works, such as beholding a Dragon (Molten Exhale):

```ron
cast_cost_groups: [(group_id: "flash", presentation: OracleLines([1]), min: 0, max: 1,
    options: [Mana(option_id: "pay", kind: AdditionalPayment, cost: "{2}")])],
instant_speed_cast_cost: Some((group_id: "flash", option_id: "pay", expected_selected: true)),
```

The engine offers the option as optional while the spell could be cast anyway, and as required while
only paying it allows the cast. Not covered: any player's spells (Vernal Equinox), color or
subtype filters (Yeva, Nature's Herald), and a permission that a spell or ability gives for a turn.

### Entering doesn't cause triggers

"[Permanents] entering don't cause abilities to trigger" is
`EnteringDoesntCauseTriggers(entering: <PermanentEventFilter>)`, optionally with
`ability_controllers` (default `All`, relative to the static's controller). Torpor Orb uses
`(permanent_type: Some(Creature))`; Doorkeeper Thrull uses an `any_of` of Artifact and Creature, so
an artifact creature matches once. It is applied where enters-the-battlefield triggers are created
(CR 603.2, 603.6a), so it stops the entrant's own entry abilities and every observer's, for every
player. The entrant is matched with its post-entry characteristics, and the statics come from the
post-entry battlefield, so a permanent entering with the suppressor is covered. Replacement and
"as enters" effects, triggers caused by another event of the same object (Ichor Wellspring's
graveyard half, a Saga's lore counter) and non-entry observers are unaffected. The filter cannot
read its source (`exclude_source`, `source_only`, linked choices) and the scope cannot target. A
dying or other departure clause (Hushbringer) would extend this static rather than reuse it,
because it looks back in time (CR 603.10a).

### Battlefield count and condition filters

`BattlefieldPermanentFilter` (`BattlefieldPermanents`, `BattlefieldMaximum`,
`BattlefieldPowerSum`, a `Battlefield` or `BattlefieldExcept` cohort, `BattlefieldCountGenericReduction`) and `BattlefieldCreatureCountFilter`
(`BattlefieldCreatures`) follow the same split. A bounded condition wraps any of these counts in
`Quantity`. The wrapper holds only the
relations: `controllers` (relative to the condition's controller), `exclude_source` ("another", the
exact source generation) and, for permanents, an outer `any_of` whose branches are whole filters
AND-ed with the outer node. Every descriptive predicate goes in `matching`, the shared `ObjectFilter`
vocabulary. Permanent filters use `kind: AnyPermanent` or `kind: Creature`; creature counts use
`kind: Creature`. Omit `matching` for every permanent or creature. Examples:
`(controllers: Controller, exclude_source: true, matching: (kind: AnyPermanent, permanent_types: [Land],
required_subtypes: ["Mountain"]))`; basic lands are `permanent_types: [Land], required_supertypes:
["Basic"]`; multicolored is `min_colors: Some(2)` (`max_colors` bounds the other side). Validation
rejects `controller`, `owner` and `excluded_objects` inside `matching`, and the retired flat fields
(`card_type`, `color`, `subtype`, `required_subtypes`, `name`, `token`, `tapped`, counters, color
bounds) are rejected. Counts read when an effect resolves or a condition is checked may use any
predicate, including keywords (Winged Words) and power. Continuous consumers are checked by one
read-dependency rule (`CountExpression::layered_reads`, `LayeredReads::validate_for`). Each count
or condition reports the deepest CR 613.1 layer it reads, per zone, from exactly what it selects
on: mana value (layer 1), controller (2), names (3), types including `kind: Creature` (4), colors
(5), keywords (6), power/toughness (7). Tapped status, counters, combat role, damage history and
tokenness are not characteristics. Devotion reads mana costs by controller (layer 2). Each static
consumer is checked against every layer it writes (CR 613.8):

- A read of layer R gating an effect that writes layer L is admitted when the engine has finished R
  before it evaluates the reading: R earlier than L and, for a condition, never past layer 5, the
  snapshot every layer 6/7 condition reads. It is also admitted when R is L and the engine dependency-orders L.
  Only layer 4 is: type-changing effects, their conditions included, are ordered by CR 613.8a.
- So a type change may be gated on devotion (Nylea, Purphoros) or on a count of creatures or
  artifacts, but not on colors. A color change may read types but not colors, and a name change may
  read only mana value and control. The conditions of P/T or keyword changes may read everything
  through layer 5: plain creature and permanent counts, distinct names, mana-value aggregates, and
  the per-player `HasMoreThanController` / `HasFewerThanController` land and creature comparisons,
  quantified by `ForPlayers` or counted by `PlayersMatching`. Their keyword and power reads are
  rejected, including `ControlsCreatureTiedForGreatestPower`.
- CDAs, `CountScaledSelfPt` and other static P/T counts are evaluated in layer 7, so they may also
  read finished layer 6: `required_keywords: [Shadow]` counts the creatures that have shadow now,
  granted or printed (Dauthi Warlord). Power and toughness reads are rejected.
- A modifier is checked once per layer it writes (`StaticAbilityDef::condition_gated_layers`): an
  attached modifier that sets colors and grants a keyword is checked as a layer-5 and a layer-6
  writer.
- A graveyard power/toughness maximum is a layer-7 read of graveyard cards, and through their CDAs
  a battlefield read through layer 5. A battlefield P/T modifier may use it (Carrion Grub), because it
  never changes a graveyard card. A characteristic-defining ability may not, because it works in
  every zone and could read itself (CR 604.3). A layered-effect condition may not either, because
  those CDAs read back into the battlefield layers it gates.
- A conditional self modifier whose only effect is an attack permission writes no layer, so its
  condition is not constrained (Bristlepack Sentry).
- Recipient scopes follow the same rule (`ObjectFilter::validate_layered_scope`, consumer
  `LayeredEffectScope`), with one difference: the engine matches each layer's scopes against that
  layer's own input, so a layer-7 scope also sees finished layer 6. A P/T anthem may pick creatures
  with flying, and so may a scoped base P/T setter (`SetBasePowerToughnessOfPermanents`; leave out
  `power` for "have base toughness 1", as on Maha, Its Feathers Night). A keyword, ability or trigger grant may read through colors but not keywords. A type
  grant (`AddTypesToPermanents`) may read types but not colors, and a color setter
  (`SetColorsOfPermanents`) may read types and colors set earlier. An effect spanning several layers
  fixes its recipients in its first layer (CR 613.6), so `PermanentTransformation` is
  checked as a layer-4 scope. `AnthemPt`, `AnthemKeyword`, `GrantKeywordToPermanents`,
  `GrantActivatedAbilityToPermanents`, `GrantTriggeredAbilityToPermanents` and static emblem P/T and
  keyword grants are checked the same way.
- "Creatures you control get +1/+1 for each ..." is `AnthemPt` with `count`: its deltas apply once
  per element. The count is a static P/T count, like `CountScaledSelfPt`'s, and is counted for the
  source's current controller (Cid, Timeless Artificer).

### Printed-card filters and graveyard targets

Use `ZoneCardFilter` for a card's characteristics outside the battlefield and stack: searches,
hand-reveal costs, graveyard choices, and graveyard counts share this predicate. In a game it reads
the card's derived characteristics in its zone through layer 5, so Changeling and color-defining
abilities apply (CR 604.3); no leaf reads current power or toughness, so evaluating it never runs a
P/T CDA. A split card or Room has both halves (CR 709.4). Other multiface cards have their
front or normal face (CR 710.2, 712.8a, 715.4), whatever face was up before. Copy effects and
battlefield effects do not carry over (CR 400.7). With no game object, the same predicate reads the
printed card (`PrintedOutsideStack`), and a registry-wide parity test keeps the two readings equal
when no effect applies. Leaves combine
with AND; `any_of` contains at least two distinct branches and cannot share a node with leaf fields.
Required subtypes all match, excluded subtypes/types must not match, and mana-value bounds are
inclusive. `has_adventure` tests the presence of Adventure characteristics, not which face was
last cast. `printed_power` inspects the normal/front printed numeric power; it does not evaluate
battlefield modifiers. `has_warp` is a card "with warp": it has the ability, however it reached its
zone. A "warped" card in exile (CR 702.185b) is only one its warp trigger exiled.

`MoveExiledCards` targets face-up cards in exile and puts them into their owners' hands or on the
bottom of their owners' libraries. Its `ExiledCardFilter` has an `owner` (`Any`, `You`, `NotYou`) and
a required `card` predicate; a face-down card never matches (CR 406.3a). Cards tied to the ability
that exiled them use `ReturnLinkedExiledCards`.

`GraveyardFilter` adds target context around an optional `card` predicate. Its `owner` and
generation-aware `excluded_objects` apply to every branch. Omit `card` for any card in the allowed
graveyards; `card: Some(())` is invalid. Do not use battlefield `ObjectFilter` for these predicates.
`entered_this_turn_from` limits it to cards put there this turn: `Some(Any)` is "from anywhere",
`Some(OneOf([Battlefield]))` "from the battlefield", and `Some(Except([Battlefield]))` "from
anywhere other than the battlefield". It asks about the card object now in the graveyard, so a card
that left and came back answers for its latest entry.
`max_mana_value_count` bounds the card's mana value by a live count (see `ManaColorsSpentToCast`).

```ron
// A land card with the Cave subtype in your graveyard.
filter: (owner: Controller, card: Some((card_type: Some(Land), required_subtypes: ["Cave"])))

// A non-targeting creature-or-land choice/search.
filter: (any_of: Some([(card_type: Some(Creature)), (card_type: Some(Land))]))
```

Exact names are rules names, not joined registry/deck names. Split cards and Rooms match either
half's name; Adventure, Omen, flip, and double-faced cards use their normal/front name here.
The removed graveyard characteristic fields and singular `ZoneCardFilter.subtype` are rejected;
author `card: Some(...)` and `required_subtypes: [...]` directly.

### Stack spells and permanent ownership

Use `StackSpellFilter` for counter/copy spell targets. `card_type`, `is_color`, and inclusive
mana-value bounds combine with AND. `any_of` follows the pure-OR validation of `ObjectFilter`:
at least two distinct terminal predicates and no leaf fields on an OR node. Annul and Get Out
use type alternatives; Flashfreeze uses red/green color alternatives. Stack colors use the
selected face and applicable current color effects, including for spell copies. `controller: You`
is "spell you control" (Slick Imitator), read against the player whose spell or ability uses the
filter. A copied permanent spell becomes a token (CR 707.10f), and a copied face-down spell stays
an unnamed 2/2 that shows nothing about the card.

`ObjectFilter.owner: You` means the effect controller owns the permanent, independently of
`controller`. The default `Any` preserves unrestricted ownership. Get Out combines `owner: You`
with `kind: AnyPermanent` and `permanent_types: [Creature, Enchantment]`. Owner restrictions
require permanent-only kinds and must appear within each leaf of an OR filter. Context-free
mass, combat, and entry-copy filters reject relative ownership rather than silently ignoring it.

### Face-down permanents and turning face up

Face up or face down is a status (CR 110.5), not a characteristic, so it reads no layer.

- `ObjectFilter.face_down: true` (`false` for face up) needs a permanent-only kind. "Target
  face-down creature an opponent controls" is `(kind: Creature, controller: Opponent,
  face_down: true)` (Break Open); Ixidor's "Face-down creatures get +1/+1" is
  `AnthemPt(filter: (matching: (kind: Creature, face_down: true)), ...)`.
- `TurnFaceUp(subject)` is the spell or ability instruction "turn ... face up" (CR 708.8). It takes
  the same subjects as `SetSuspected`. It pays no morph, disguise or mana cost and needs no
  creature card (2004-10-04 Break Open ruling), so a manifested land turns face up as a land.
  Skirk Alarmist pairs it with `CreateDelayedTrigger` on the same target group
  (`effect_indices: [0, 1]`) and `Sacrifice(subject: TriggerObject)`.
- The engine has one transition for turning face up, shared by this effect and the
  special action (CR 116.2b). It applies `ProhibitPermanentChange(change: TurnFaceUp, affected)`
  ("can't be turned face up": Unable to Scream, Karlov Watchdog) to every route. It also handles a
  manifested or cloaked instant or sorcery card, which is revealed and stays face down
  (CR 701.40g / 701.58g). Do not check either rule in a card or a new route.
- `trigger: WhenSelfTurnedFaceUp` is "When this creature is turned face up" (CR 708.8; Dog
  Walker, Alley Assailant, Exit Specialist). It fires from both the special action and
  `TurnFaceUp`. Turning face up is not entering (2024-02-02 rulings), so `WhenSelfEntersBattlefield`
  and `EntersTapped` never apply to it. "Turned face up this turn" history (Kaust, Eyes of the
  Glade) is not modeled yet.
- `trigger: WheneverPermanentTurnedFaceUp(controller, filter)` is the observer form ("whenever this
  creature or another creature you control is turned face up": Pyrotechnic Performer). The permanent
  is the `TriggerObject`. The source sees itself unless the filter excludes it.
- `TurnedFaceUpWithCounters(counter, amount)` is the static "as this creature is turned face up, put
  N counters on it" (CR 708.11; Bubble Smuggler). It uses the same counter-replacement route as
  entering with counters. Pair it with `EntersWithCounters` for "as this enters or is turned face
  up" (Crowd-Control Warden).
- `LookAtFaceDownCreaturesThisTurn` lets the controller look at face-down creatures they don't
  control until end of turn (Lumbering Laundry). It doesn't cover face-down spells.
- `ChoosePermanents` bound to `CloakChosenPermanents` is "exile any number of ... in a face-down
  pile, shuffle that pile, then cloak them" (CR 701.58; Expose the Culprit). It is untargeted and
  needs a Program. The engine shuffles and conceals which permanent became which card.

### A Saga that returns as its back face

"Exile this Saga, then return it to the battlefield transformed under your control" is one
instruction, `ExileSourceThenReturnTransformed(controller: AbilityController)`, on the final
`SagaChapter`. The returned card is a new object with no lore counters, and the engine already keeps
a Saga whose final chapter is on the stack (CR 714.4). A single-faced copy stays in exile
(CR 712.14a). Author each face's own abilities on that face (The Legend of Kuruk).

### Paying {X}, each player's choice, and a chosen name

- "You may pay {X}. When you do, ..." is an ability Program's optional `Controller` `Choose` whose
  branch costs exactly `Mana("{X}")` and performs `CreateReflexiveTrigger`. Paying {0} counts as
  paying; declining doesn't. The reflexive ability keeps X and "that player" (`AffectedPlayer`),
  and so do its copies.
- `total_mana_value_at_most: Some(X)` on a target group is "with total mana value X or less", for
  targets in graveyards chosen by the controller; `Some(Fixed(n))` prints a number. Give the group a
  `prompt` that states the limit. `X` needs the payment above, or a trigger that captures X.
- "Starting with you, each player chooses up to N ... Exile those permanents" is
  `ChoosePermanents(chooser: EachPlayer, filter: ..., min: 0, max: N)` bound to an
  `ExilePermanents(subjects: [PreviousEffectObjects])`. "You" and "your opponents" in the filter are
  the ability's controller for every chooser, and two players may choose the same permanent
  (The Legend of Yangchen). It takes no `constraints`.
- `ExileCardsWithChosenName(target: (kind: OpponentPlayer), max: 4)` is the whole of "Choose a card
  name. Search target opponent's graveyard, hand, and library for up to four cards with that name and
  exile them. Then that player shuffles" (The Rise of Sozin). The engine accepts the name of any face
  of a nontoken card it knows.
- "Exile a card from an opponent's graveyard. Then search its owner's graveyard, hand, and library for
  any number of cards with that name and exile them. That player shuffles, then draws a card for each
  card exiled from their hand this way" is `ChooseCard(source: OpponentGraveyards, destination: Exile,
  ..)`, whose result is the input of `ExileOwnersCardsWithSameName`. That binds one outcome for each
  card exiled from the hand, for `Draw(who: ProgramInputPlayers(Did), count: 1)` (Deadly Cover-Up).

### Transforming into a face

`trigger: WhenSelfTransformsIntoThisFace` is "when/whenever this creature transforms into [this
face]" (CR 701.27f). Put it on the face the text names. `ChangeSourceFace(action: Transform)` fires it
once that face is up, so the other face's ability never does. Entering with that face up is not
transforming, and flipping is not either: the registry rejects it outside `Transform` and `ModalDfc`
layouts. "Enters or transforms into [this face]" is two triggered abilities with the same
instructions, one per event, like "enters or attacks": `WhenSelfEntersBattlefield` and this one
(Trystan, Callous Cultivator). Observers of other permanents transforming are not modeled yet.

"At the beginning of your first main phase, you may pay {B}. If you do, transform [this]" is
`AtBeginningOfFirstMainPhase(player: Controller)` with an optional `Choose` whose branch costs
`Mana("{B}")` and performs `ChangeSourceFace(action: Transform)`. Leave the branch's `requirement` at
its default: the controller may still pay when the permanent has already transformed, and nothing
happens (CR 701.27g).

### Disguise (cast face down)

`disguise_cost: Some("{1}{U}")` on a single-face permanent card is Disguise (CR 702.168; Exit
Specialist). Author the printed card; do not author the face-down 2/2 or its ward. The engine
offers a `CAST_METHOD_DISGUISE` hand cast for {3} (an alternative cost). The spell and the
permanent it becomes are a colorless, nameless 2/2 with mana value 0 and ward {2} (CR 708.4). The
ward comes from the rules-owned `face_down_ward_2` definition. The engine records which effect
made an object face down, and that picks the special action that turns it face up
(`FaceUpProcedure`):

- a disguised permanent turns face up only for its disguise cost (CR 702.168c);
- a manifested card turns face up for its mana cost if it is a creature card (CR 701.40b), and
  also for its disguise cost if it has one (CR 701.40d); it has no ward.

The registry rejects `disguise_cost` on nonpermanent or multi-face cards. A permission to cast the
card from the top of the library or from exile also offers the face-down cast; permissions for the
graveyard and command zone do not yet.

- `{X}` in a disguise cost is announced with the special action. A `WhenSelfTurnedFaceUp` target
  group with `min: 0, count_from_x: Some(UpTo)` is "up to X target ..." (Aurelia's Vindicator).
- `disguise_cost_reduction: Some(amount)` is "this cost is reduced by {1} for each ..." and lowers
  only the generic mana (Fugitive Codebreaker).
- `ObjectFilter.has_disguise: true` is "with disguise". A face-down permanent, or one that lost its
  abilities, doesn't match.

### Enchanted permanents and damage sources

`ObjectFilter.enchanted: Some(true)` is "enchanted" (CR 303.4b): some Aura, whoever controls it, is
attached to the permanent; `Some(false)` is "that isn't enchanted". Layer 6 and 7 scopes accept it,
earlier layers reject it. "Enchanted creature" on an Aura is the attached object, never this filter.

A static `PreventDamage` that names sources sets `dealt_by`: `BlockingRecipient` for "by creatures
blocking it" (Armored Transport), or `Matching(<filter>)` for "by Walls" (Marble Priest) and "by
enchanted creatures" (Enchanted Being). `Matching` requires `damage: Combat`, because the source of
noncombat damage may have left the battlefield.

### Plot (exile now, cast free later)

`plot_cost: Some("{3}{U}")` on a nonland face is Plot (CR 702.170; Djinn of Fool's Fall). Author
only the printed card. The engine publishes Plot as a special action (CR 116.2k) on the hand card
through the permanent-action channel (`PERMANENT_ACTION_KIND_PLOT`, with `hand_index`), only
during its owner's main phase with an empty stack. Paying the plot cost exiles the card face up
and makes it *plotted*: its owner gets a generation-bound exile cast permission
(`ExilePlayPermissionOrigin::Plot`) that is unavailable the turn the card was plotted, then
allows a cast without paying its mana cost at sorcery timing on any later turn (CR 702.170d; X is
0, other alternative costs can't be combined, additional costs are still paid). If the card leaves
exile it is a new object and is no longer plotted (CR 400.7).

An effect that plots a card ("it becomes plotted") calls the engine's shared `make_plotted`, so
it fires the same `BecamePlotted` event as the special action. "When this card becomes plotted"
is `trigger: WhenSelfBecomesPlotted` with `source_zone: Exile` (CR 113.6): that pairing is
required both ways, it rejects trigger limits, and activated abilities don't yet function from
exile (Longhorn Sharpshooter, Aloe Alchemist). The registry rejects `plot_cost` on lands. Effects
that plot other cards (Kellan Joins Up, Lilah, Undefeated Slickshot) are not modeled yet.

"When you cycle this card" (CR 702.29c) is `trigger: WhenSelfCycled` with `source_zone: Graveyard`.
It fires only when the card is discarded to pay its own cycling or typecycling cost, from whatever
zone the discard put it in, and it goes on the stack above the cycling ability. `"X"` in its effects
is the X paid in the cycling cost (Valor's Flagship). The engine recognizes a cycling ability by its
meaning: a hand ability that discards its own card and only draws a card, or searches for a card,
reveals it and puts it into your hand. Triggers that watch other cards being cycled ("whenever you
cycle a card") and target groups that read X are not modeled yet.

"Plotting cards from your hand costs {2} less" is
`SpecialActionGenericReduction(action: Plot, amount: 2)` (Doc Aurlock). `action` is the special
action whose cost shrinks (plotting, turning a permanent face up, unlocking a Room door). It lowers
only the generic mana its controller pays, and the offered cost is already reduced. "Spells you cast
from your graveyard or from exile cost {2} less" is
`SpellGenericReduction(casters: Controller, cast_from: [Graveyard, Exile], amount: 2)`; without
`cast_from` the reduction applies wherever the spell is cast from. `amount` may be a `Count`
("{1} less for each creature you control with power 4 or greater", Temur Battlecrier; the power of
the equipped creature, Glamdring, Foe-hammer), read once as the total cost is determined. The
action `UnlockRoomDoor` covers "unlock costs you pay" (Inquisitive Glimmer).

"Spells you cast cost {W}{U}{B}{R}{G} less" is `SpellManaReduction(casters: Controller, mana:
"{W}{U}{B}{R}{G}")` (Aang, Master of Elements). Each colored symbol first removes mana of that color
from the cost; one that finds none removes generic mana instead (CR 118.7c). Use it only for
printed colored reductions.

### Costs that depend on targets, and cheaper activated abilities

"This spell costs {W}{U} more to cast for each target beyond the first" is
`cost_modifiers: [IncreasePerTargetBeyondFirst(cost: "{W}{U}")]` (Officious Interrogation; Fireball
with `"{1}"`). The cost is fixed mana. It counts every target the spell chose, applies to free and
alternative costs, and never changes the mana value.

"Activated abilities of artifacts you control cost {1} less to activate. This effect can't reduce
the mana in that cost to less than one mana" is `ActivatedAbilityGenericReduction(filter:
(controllers: Controller, matching: (kind: AnyPermanent, permanent_types: [Artifact])), amount: 1)`
(Forensic Gadgeteer). `controllers` is who controls the permanent, whoever activates the ability.
The engine applies the one-mana floor, and generic mana from X can be reduced.

"You may pay {0} rather than pay the equip cost of the first equip ability you activate each turn"
is `ControllerFirstEquipAlternativeCost(cost: "{0}")` (Kíli the Resourceful), with an "as long as"
or "during your turn" (Forge Anew) condition on the wrapper. The engine lists it as a second entry
beside each equip ability, so the player still may pay the printed cost. Any equip ability activated
this turn, at either cost and before the static arrived, uses it up.

### Damage dealt to a permanent at one time

"Whenever this creature is dealt 3 or more damage" is `WheneverSelfIsDealtDamage(minimum: 3)`
(Innocent Bystander); without a number, `minimum: 1`. Damage that several sources deal at the same
time is added together and triggers once. "That much" is `Amount::EventCount`, the whole total even
when it exceeds toughness: Barbed Servitor uses
`TargetPlayerLosesLife(amount: EventCount, target: (kind: OpponentPlayer))`. The enchanted or
equipped form, `WheneverAttachedObjectIsDealtDamage`, supplies it too.

"Whenever a creature you control is dealt damage" is `WheneverPermanentIsDealtDamage(controller:
Controller, filter: (permanent_type: Some(Creature)))` (The Sensational She-Hulk). It triggers once
for each damaged permanent, which is the `TriggerObject`, and supplies that permanent's own total.
Name the permanent type: without one, planeswalkers and battles match too.

### Putting counters on a permanent

"Whenever you put one or more +1/+1 counters on a creature" is `WheneverPlayerPutsCounters(counter:
PlusOnePlusOne, filter: (permanent_type: Some(Creature)))` (Earth Kingdom General). `player` defaults
to `Controller`; "on a creature you control" is `controller: Controller`, which defaults to any player.
It triggers once for each permanent, which is the `TriggerObject`, and `Amount::EventCount` is the
number put on it at once, after replacement effects. Counters a permanent enters with count too: its
controller puts them there unless the effect names another player (CR 122.6a).

### Which creatures deal combat damage, and base power

`WheneverCreatureDealsCombatDamageToPlayer` takes a `filter` for the damaging creature, read right
after the damage is dealt. "One or more creatures you control each with power greater than its base
power" is `filter: (power_above_base: true), cardinality: OneOrMorePerDamagedPlayer` (Kutzil, Malamet
Exemplar). Base power is the value after layer 7b, so an effect that sets power and a */* ability are
part of it, while counters and +X/+Y effects are not. `power_above_base` is rejected for graveyard
cards and entry replacements, and a repeating delayed trigger accepts no `filter`. "With power 4 or
greater" is `power: Some(AtLeast(4))`, with the same limits.

### Damage a source deals to a player

"Whenever a source you control deals noncombat damage to an opponent" is
`WheneverSourceDealsDamageToPlayer(damaged_player: Opponent, damage: Noncombat)` (Fear of Burning
Alive). `source_controller` defaults to `Controller`, and `damage` to `Any`. The source can be a
spell, a permanent or the source of an ability. It triggers once for each source and each damaged
player; "that much damage" is `Amount::EventCount`, after prevention and replacement.

"Target creature that player controls" is `(kind: Creature, controller: AffectedPlayer)`. It is
accepted only on a triggered ability with an `effect` list whose event names a player: damage dealt
to a player, an upkeep or draw step, a cast, or becoming a target. Programs, spells, and activated
and reflexive abilities reject it.

### Becoming a copy

"[A permanent] becomes a copy of ..." is
`BecomeCopy(subject: .., copied: .., duration: .., copy_exception: ..)`. The permanent keeps its
counters, attachments and status, and the copied values are read once, on resolution. The subject is
`Source` or one `Chosen(..)` target; the duration is `UntilEndOfTurn` or `Indefinite`.

| `copied` | Oracle text | Example |
| --- | --- | --- |
| `Permanent(filter)` | a target permanent | Shuri, Wakandan Inventor; The Mycosynth Gardens |
| `GraveyardCard(filter)` | a target permanent card in a graveyard | Likeness Looter |
| `LinkedExiledCard(producer_ability_id: .., linked_exile_id: .., filter: ..)` | "you may have it become a copy of a card exiled with it" | Lazav, Wearer of Faces |
| `TriggerExiledCard(filter: ..)` | "you may choose a creature card from among them" | Kaya, Spirits' Justice |
| `TriggeringSpell` | "that spell", in a flat `WheneverPlayerCastsSpell` trigger | The Myriad Pools |

- A targeted subject takes the first target group and a targeted `copied` the next, with
  `distinct_from: [0]` for "a second target". Nothing happens unless both are still legal.
- `LinkedExiledCard` and `TriggerExiledCard` choose on resolution, may decline, and offer only face-up cards still in exile. The
  linked producer is the ability on the same face that exiles with that `linked_exile_id`.
- `mana_value_is_x: true` is "with mana value X", for a `Source` subject and an activated ability with
  an {X} mana cost. The engine offers each X together with its targets. An {X} in the cost of a card
  in a graveyard is 0.
- `keeps_this_ability: true` is "except it has this ability" (CR 707.9a), for a `Source` subject and an
  ability printed on the permanent. Copies of the result have the ability too.
- `copy_exception` is the same record token copies use: `added_keywords: [Flying]`,
  `remove_legendary: true` ("except it isn't legendary"), `add_legendary: true` ("except it's
  legendary"; Adagia, Windswept Bastion). `added_triggered_abilities: [..]` gives the copy an
  untargeted trigger that sacrifices it or draws a fixed number of cards; use
  `AtBeginningOfEndStep(player: AnyPlayer)` for "At the beginning of the end step, sacrifice this
  token" (Choreographed Sparks).
- Every copy effect gives the permanent new abilities, so a copied "activate only once each turn"
  ability can be activated again after the same card is copied again.

"Whenever one or more creatures you control and/or creature cards in your graveyard are put into
exile" is `WheneverOneOrMorePutIntoExile(from: [Battlefield(controller: .., filter: ..),
Graveyard(owner: .., filter: ..)])`. It triggers once for everything exiled at the same time that
matches any entry. A token counts for `Battlefield`, but `TriggerExiledCard` never offers it.

### Mill replacements and cards from among those milled

"If an opponent would mill one or more cards, they mill that many plus four instead" is
`ReplaceMill(players: Opponents, modification: Plus(4))` (The Water Crystal); `Double` is "twice that
many" (Bruvac the Grandiloquent). The milling player orders an addition and a doubling (CR 616.1);
nobody is asked when only one kind applies.

"Mill six cards, then put all instant and sorcery cards from among them into your hand" binds the
`Mill` result and passes it to `PutMilledCardsIntoHand(filter: ..)` (Gleam of Death). Any card filter
works, there is no choice, and all the cards move together. The owner of a commander among them is
asked first whether it goes to the command zone (CR 903.9b).

"Target player mills five cards, then puts each Goblin card milled this way into their hand" (Grub's
Command) mills with `who: TargetedPlayer(group_index: 0, kind: AnyPlayer)` and one `Target` binding
for the `Mill`; the second instruction needs no binding, because each card goes to its owner's hand.

### Playing exiled cards, and a target player's discard

"Exile a card at random from your graveyard. You may play that card this turn" (Tersa Lightshatter)
binds `ExileRandomGraveyardCard` and passes the result to `AllowPlayingExiledCards(duration:
ThisTurn)`. Without `duration` it lasts until the end of your next turn. Both are Program
instructions. The permission does not yet read a targeted exile's result (Rooting Moloch).

"Target player discards any number of cards, then draws that many cards" (Steal the Show) gives
`Discard` and `Draw` the same `who: TargetedPlayer(..)`, with one `Target` binding each to that player
group. The draw counts `BoundCardResultCount(aggregation: Total)`.

### Casting without paying during resolution

"You may cast a spell from each opponent's graveyard without paying its mana cost. If a spell cast
this way would be put into a graveyard, exile it instead" is `CastSpellFromEachOpponentGraveyard`
(Jetsam). The controller casts at most one spell per graveyard, in any order, and declining ends
the offer. The effect asks nothing when those graveyards hold only lands.

"Exile cards from the top of your library until you exile cards with total mana value N or greater.
You may cast any number of spells from among them without paying their mana costs" is
`ExileTopUntilTotalManaValue(total: N)` directly followed by `CastAnyNumberOfExiledCards`
(Improvisation Capstone).

"You may cast target instant or sorcery card from your graveyard without paying its mana cost. If
that spell would be put into your graveyard, exile it instead" is `CastTargetGraveyardCard(filter:
(card: Some((card_type: Some(InstantOrSorcery)))))` (The Dawning Archaic; Torrential Gearhulk and
Daring Waverider have the same shape). The filter's `owner` and mana value name other graveyards and
limits. Do not also set `may`: the offer is the choice, and the target is chosen either way. It always
exiles the spell, so it does not fit a card without that sentence (Memory Plunder) or one that makes
you pay (Quistis Trepe).

Paradigm is `spell_keywords: [Paradigm]` on a face with a plain `spell_effect` list. The loader adds
its two instructions after the printed ones, so do not write an exile instruction or the trigger.

### Creatures controlled by target players

`Count(BattlefieldCreatures(filter: (controllers: TargetedPlayer(group_index: 0, kind:
AnyPlayer))))` counts over every player in that target group who is still a legal target (Officious
Interrogation). Only `Investigate` admits a group of more than one player.

### Discard, then use the discarded card's mana value

"Draw a card, then discard a card. That player loses life equal to the discarded card's mana value"
(Ninja's Blades) is a Program that binds the discard and sums its mana value:

```ron
(id: "discard", bind: ["discarded"], kind: Perform(Discard(who: Controller, quantity: Exact(1)))),
(id: "lose_life", input: Some("discarded"), kind: Perform(LoseLife(
  amount: Amount(Count(CardResultCharacteristicSum(
    filter: (source: PreviousEffect, action: Discard, players: Controller),
    characteristic: ManaValue,
  ))),
  who: AffectedPlayer,
))),
```

`GainLife` and `DamagePlayer` accept the same amount. The value is captured with the discard: X is 0,
and a card put into the library unrevealed (Library of Leng) counts 0 (CR 701.9c). The input must be
an untargeted `Discard`; targeted hand discards and power or toughness sums are rejected.
`AffectedPlayer` ("that player") is the damaged player in every "deals (combat) damage to a player"
trigger, and the player named by the event in the other triggers that supply one.

### Putting a card from your hand onto the battlefield

"You may put a land card from your hand onto the battlefield tapped" is one instruction in an
ordinary spell or ability effect list:

```ron
PutPermanentFromHand(filter: Some((card_type: Some(Land))), tapped: true)
```

Omit `tapped` for an untapped entry (PuPu UFO), `filter` for any permanent card, and `up_to_count`
(a literal from 1 to 7, or an `Amount` read as the instruction resolves) for one card. A count of 0
asks nothing. In a Program, `up_to_count` may be the bound characteristic sum of an earlier
sacrifice: "up to X land cards ..., where X is the sacrificed creature's power" (The Gitrog,
Ravenous Ride). The choice is always optional, private to the controller, and made from the
hand as it is after earlier instructions (Lessons from Life, Embrace the Paradox). The prompt also
appears when nothing qualifies, so opponents learn nothing. `max_mana_value: Some(TriggerObject)`
works only in a triggered ability. `tapped_and_attacking: Some(filter)` puts a chosen card matching
the filter in tapped and attacking (Summoner's Grimoire names enchantment cards); its controller
chooses what it attacks (CR 508.4). Repeat the instruction's own `filter` when every card enters that
way. It allows only one card. This is not playing a land (CR 305.4), and the card's own entry
replacements still apply. The instruction publishes no result, so "If you do" and "If you put a Cave
onto the battlefield this way" need another capability, and finite programs reject it.

### Shuffling hands and graveyards into libraries

"Each player may shuffle their hand and graveyard into their library. Each player who does draws
seven cards" is one instruction and its draw (Step Between Worlds):

```ron
(id: "shuffle", bind: ["shufflers"],
  kind: Perform(ShuffleHandAndGraveyardIntoLibrary(who: EachPlayer, optional: true))),
(id: "draw", input: Some("shufflers"), kind: Perform(Draw(who: ProgramInputPlayers(Did), count: 7))),
(id: "exile", kind: Perform(ExileResolvingSpell)),
```

Players answer in turn order before any card moves (CR 101.4), then all chosen cards move together.
A player with an empty hand and graveyard may still shuffle, and so draws. Hand cards stay hidden.
`who` is `Controller` or `EachPlayer`. The binding is a `PlayerOutcomes` receipt (next section).
`ExileResolvingSpell` must be a top-level instruction of the program.

### Players who did, didn't or can't

`PlayerOutcomes` records, for each player one instruction asked, whether they acted and whether they
could follow all of it. `ShuffleHandAndGraveyardIntoLibrary` publishes it as its only result;
`ChooseAndSacrifice` and `Discard(quantity: Exact(..))` publish it as an optional second result.
`ProgramInputPlayers(..)` then picks the players for a `Draw` with a fixed count, a `LoseLife` with a
fixed amount, a `Discard` with an exact quantity, or a `DamagePlayer`:

- `Did`: "each player who does". They took at least part of the action.
- `DidNot`: "each opponent who didn't". They declined or were unable to.
- `CouldNot`: "each opponent who can't". They lacked the cards or permanents for the whole
  instruction (CR 609.3); a player who could but declined is not included.

Entropic Battlecruiser, "each opponent discards a card. Each opponent who can't loses 3 life":

```ron
(id: "discard", bind: ["discarded", "outcomes"],
  kind: Perform(Discard(who: EachOpponent, quantity: Exact(1)))),
(id: "lose", input: Some("outcomes"),
  kind: Perform(LoseLife(amount: Fixed(3), who: ProgramInputPlayers(CouldNot)))),
```

- `DidNotDiscard(ManaValueAtLeast(4))`: "each of those opponents who didn't discard a card with mana
  value 4 or greater". No card they discarded matches, including when they discarded nothing. A card
  put into the library unrevealed matches nothing (CR 701.9c). Only a `Discard` can be the input.

To count the players instead, "for each opponent who didn't, draw a card" is `Draw(who: Controller,
count: Count(ProgramInputPlayerCount(outcome: ..)))` with the same input. A player who has left the
game is still counted (CR 800.4i), although `ProgramInputPlayers` no longer affects them.

"Any number of target opponents each discard a card" is `Discard(who: TargetedPlayer(group_index: 0,
kind: OpponentPlayer), quantity: Exact(1))` whose target group has `min: 0, max: 4294967295` (Hollow
Marauder). Each legal target chooses in turn order, then all the cards are discarded at once. Any
other quantity takes exactly one target.

A discard moved to the library or to exile by a replacement still counts as discarding. In an
ability, the `DamagePlayer` amount may also be `Count(SourcePower)` (Osseous Sticktwister).

### Entering as a copy

`EntersAsCopy(filter: .., add_types: ..)` is "you may have this enter as a copy of". The filter may
require `controller: You`, read for the player it enters under. `add_types` is the shared
type-line addition for "except it's a Shapeshifter Rogue in addition to its other types" (Visage
Bandit) or "an artifact in addition" (Phyrexian Metamorph); the added types are copiable.

### "Is all creature types"

"Is all creature types" and "is every creature type" are `all_creature_types: true` in the shared
type-line addition, wherever a static takes one: `add_types: (all_creature_types: true)` on
`ConditionalSelfModifier` (Undercover Skrull) or `AttachedModifier`, or the `addition` of
`AddTypesToPermanents`. List no `creature_types` beside it. It does nothing to an object that is
neither a creature nor kindred (CR 205.3d), and `EntersAsCopy` rejects it. A printed "Changeling"
stays the `Changeling` characteristic-defining ability.

### Mayhem

Author "Mayhem {1}{R}" as `mayhem_cost: Some("{1}{R}")` on the face (CR 702.187b; Electro's Bolt,
Spider-Islanders). The engine offers the graveyard cast only while the card is the exact object its
owner discarded this turn, as a cost, effect or cleanup discard. It keeps the face's normal timing
and target rules, applies additional costs and cost changes, and doesn't exile the spell. Don't add
a condition, permission or exile rider. For "each nonland card in your graveyard has mayhem", use
the [graveyard keyword grant](#granting-flashback-harmonize-embalm-or-mayhem-to-graveyard-cards).
Mayhem without a cost (CR 702.187c, on lands) and "if its mayhem cost was paid" are not modeled; a
land face with a `mayhem_cost` is rejected.

### Printed alternative costs, freerunning, retrace and casting windows

"You may [pay this] rather than pay this spell's mana cost" on the card itself is the face's
`alternative_cost: Some((mana_cost: "...", costs: [...], condition: Some(...)))` (CR 118.9). Omit
`mana_cost` when the cost has no mana part. Fury of the Horde's "exile two red cards from your hand"
is two `ExileHandCard(filter: (is_color: Some(Red)))` costs; one card never pays both. "Freerunning
{2}{R}" is that cost with `condition: Some(Freerunning)` (CR 702.173; Overpowering Attack). The cost
works wherever the ordinary cast is allowed, and additional costs still apply. It can't contain {X}.

Author the keyword "Retrace" as `retrace: true` (CR 702.81; Waves of Aggression). The engine adds
the land discard and offers the graveyard cast; don't add a permission or an additional cost.

"Cast this spell only [during a step or turn]" is `cast_only_if`, which can read only whose turn and
which phase it is: `ActivePlayer`, `CurrentPhase`, `AllOf` and `AnyOf` (Illusionist's Gambit).

### Having the activated abilities of graveyard cards

`HasActivatedAbilitiesOfGraveyardCards(players: Controller, filter: (required_subtypes: ["Elf"]))`
gives this permanent every activated ability of the matching cards (Thranduil, the Elvenking;
Necrotic Ooze uses `players: All`). It is read live, and `players` follows the permanent's current
controller. Each card gives its own abilities, so two copies have separate once-each-turn limits,
and a card that leaves and returns gives new ones. Costs and effects that name the source mean this
permanent. Abilities with another `source_zone`, such as cycling, are not offered, because they
can't be activated from the battlefield (CR 113.6). Two linked "exile" and "exiled with" abilities
of one card work together (CR 607.2a). Two cases are not modeled: that link should end if the
permanent loses the abilities and regains them while the card stays put, and a borrowed ability
can't target a card exiled with it. No registered card reaches either.

### Granting flashback, harmonize, embalm or mayhem to graveyard cards

`GrantGraveyardKeyword` gives a card in a graveyard `Flashback`, `Harmonize`, `Embalm` or `Mayhem`
(CR 702.34a, 702.180a, 702.128a, 702.187b). Its `cost` is `ManaCost` ("equal to its mana cost", read from
the card each time per CR 702.1b) or `Fixed("{1}")`. It has two forms:

- the effect `GrantGraveyardKeyword(filter: (card: Some(...)), keyword: Flashback, cost: ManaCost)`
  targets one graveyard card and lasts until end of turn, or until the card changes zones (CR 400.7;
  Flashback, Sphinx of Forgotten Lore, Songcrafter Mage, Cursecloth Wrappings);
- the static ability of the same name covers every matching card in its controller's graveyard while
  the source is on the battlefield. Put "during your turn" in the ability's
  `condition: Some(ActivePlayer(players: Controller))` (Iroh, Grand Lotus; Green Goblin grants
  mayhem with no condition).

The engine derives the rest, so don't author it on the card: a flashback, harmonize or mayhem grant is
offered as a graveyard cast beside any printed one, named by `casting_permission_id`; mayhem is
offered only for a card its owner discarded this turn and doesn't exile the spell; embalm is
never a cast but a sorcery-timed activated ability that exiles the card and creates the white
Zombie token with no mana cost. Each half or face uses its own mana cost, a face with no mana cost
gets no offer, and instances with the same keyword and cost are one offer (a printed embalm, authored as an
ordinary graveyard ability, stays separate from a granted one). Other durations
and other players' graveyards are not modeled by this primitive.

### Equipment that enters with its own creature (Job select, living weapon, For Mirrodin!)

Job select (CR 702.182a), living weapon (CR 702.92a) and For Mirrodin! (CR 702.163a) are one
triggered ability with different tokens: "When this Equipment enters, create a [token], then
attach this Equipment to it." Author it in expanded form, like every other keyword trigger, as
the token-cohort attachment Program above with `presentation: OracleLines([1])`:

```ron
trigger: WhenSelfEntersBattlefield,
program: Some((body: (steps: [
  (id: "create_tokens", bind: ["created_tokens"],
    kind: Perform(CreateTokens(token: "hero_c_1_1", count: 1))),
  (id: "attach_created_tokens", input: Some("created_tokens"),
    kind: Perform(AttachEquipment(equipment: Source, creature: PreviousEffectObjects))),
]))),
```

The tokens are `hero_c_1_1` (Job select), `phyrexian_germ_b_0_0` (living weapon) and
`rebel_r_2_2` (For Mirrodin!). No keyword-specific vocabulary is needed: the receipt already
attaches one token automatically, offers the Equipment's controller one of several (Doubling
Season, CR 301.5c), creates the token unequipped if the Equipment has left or can no longer equip,
and holds state-based actions until the choice is made, so a 0/0 Germ survives until it is
equipped. The equipped-creature text is an ordinary `AttachedModifier`: the Job type is
`add_types: (creature_types: [...])`, and a quoted ability is a granted triggered or activated
ability. Granted ward uses the same captured-input Program as printed ward on the granted
triggered ability (Paladin's Arms). Monk's Fist, Flayer Husk and Mirran Bardiche are analogues;
the shared evidence is `tricerules-core/tests/scenario/issue_325_equipment_entry_tokens.rs`.

### Aura tokens created already attached (Roles)

"Create a [Role] token attached to [permanent]" is one effect,
`CreateAttachedTokens(token: "royal_role", attached_to: ...)`. Never write it as `CreateTokens`
followed by an attachment: an Aura token that could not legally enchant its host is not created at
all (CR 303.4i), so a creature with protection from enchantments gets nothing and no entry trigger
fires. `attached_to` is one of:

- `Subject(...)`: a target (`Chosen(...)`), `Source` ("attached to it" on an entry trigger) or
  `TriggerObject` ("attached to that creature"). A target group with several members makes one
  token for each (Become Brutes). To reuse the target of an earlier instruction, list both effect
  indices in that group (Monstrous Rage).
- `Each((controller: ..., matching: ...))`: one token for each creature in the scope as the effect
  resolves, with no targets (Twisted Sewer-Witch).

"Up to one target" is `min: 0`; choosing nobody makes no token. In a Program, only a target, the
ability's source and `Each` are accepted.

The predefined Roles (CR 111.10j-r) are `cursed_role`, `monster_role`, `royal_role`,
`sorcerer_role`, `wicked_role` and `young_hero_role`; Virtuous has no card yet. An Aura token
definition declares its enchant ability as `enchant: Some((kind: Creature))`, required exactly
when the token is an Aura. The rule that only the newest Role each player controls on a permanent
stays (CR 303.7a / 704.5z) is a state-based action keyed on the Role subtype, so cards never author
the reminder text. With a token doubler, the existing simultaneous-entry order choice decides
which Role is newest (CR 613.7m).

Not modeled yet: attaching to a permanent that an earlier instruction returned to the battlefield
(Not Dead After All, Return Triumphant), and "enchanted creature you control" as a filter
(Ellivere, Syr Armont). Charmed Clothier, Cursed Courtier, Cut In and Merry Bards are analogues;
the shared evidence is `tricerules-core/tests/scenario/issue_304_roles.rs`.

### Beginning the game on the battlefield (Leylines, Gemstone Caverns)

"If this card is in your opening hand, you may begin the game with it on the battlefield" is the
CR 103.6a opening-hand action. Author it as the front-face static
`BeginGameOnBattlefield(())` with `presentation: OracleLines([1])`; the registry rejects it on a
back face, a nonpermanent card or a Class level. After every player has kept, the engine offers the
starting player each eligible hand card, then each other player in turn order (CR 103.6); a player
may take any number of these actions before choosing Finish, and the first turn starts once every
player has finished. The entry is an ordinary battlefield entry, so entry replacements apply, and
it is neither a cast nor a land play. Gemstone Caverns is the same action with its riders:

```ron
definition: BeginGameOnBattlefield((
  only_if_not_starting_player: true,
  counters: [(Luck, 1)],
  exile_card_from_hand: true,
)),
```

Leyline Axe and Gemstone Caverns are analogues; the shared evidence is
`tricerules-core/tests/scenario/issue_330_leylines.rs`. Opening-hand reveals (CR 103.6b, the
Chancellor cycle) are a different action and are not modeled yet.

### Life gain replacements and life thresholds (Leyline of Hope)

"If you would gain life, you gain that much life plus 1 instead" is the static
`ReplaceControllerLifeGain(Plus(1))`; "twice that much" is `ReplaceControllerLifeGain(Double)` (Boon
Reflection). Each applies once to each life-gain event. The player gaining the life
orders an addition and a doubling (CR 616.1); nobody is asked when only one kind applies.
"At least 7 life more than your starting life total" is
`Quantity(count: ControllerLifeAboveStartingTotal, min: Some(7))`. It reads the game's own starting
total, so it is right in Commander.

### Copying the spell that triggered (Leyline of Resonance)

"Whenever you cast [a spell], copy that spell. You may choose new targets for the copy" is an
ordinary spell-cast trigger with the flat effect `CopyTriggeringSpell()`; `count` makes more copies.
It copies the spell as it last existed on the stack if it has already left. "That targets only a
single creature you control" is the cast filter
`targets_only: Some((controllers: Controller, matching: (permanent_type: Some(Creature))))`: every
target must be the same object, and that object must match as the spell is cast (CR 115.9c).

"While [this] is attacking" is a [`while_condition`](#trigger-event-while-conditions) with
`combat_role: Some(Attacking)` on the source (Fire Lord Azula).

"When you next cast a Lesson spell this turn, copy it" is a one-shot delayed trigger with the same
effect. It lasts until end of turn, and only a spell that matches the filter uses it up (Jeong Jeong,
the Deserter; Doublecast):

```ron
CreateDelayedTrigger(subject: None, ability: (
  ability_id: "copy_next_lesson",
  presentation: OracleLines([2]),
  trigger: WheneverPlayerCastsSpell(filter: (required_subtypes: ["Lesson"])),
  effect: [CopyTriggeringSpell()],
)),
```

"Whenever you cast a spell, ... If that spell is a Lesson, ..." wraps only the second instruction in
`Conditional(condition: TriggeringSpellMatches(filter: (required_subtypes: ["Lesson"])), ..)` (Toph,
Hardheaded Teacher). It reads the spell as it was cast, even if it has left the stack. When the whole
ability needs a matching spell, filter the trigger instead.

### Mana produced by this permanent (The Myriad Pools)

"Whenever you cast a permanent spell using mana produced by [this]" is the cast filter
`mana_from_source: true` beside the printed spell filter, here `card_type: Some(NonlandPermanent)`.
Nothing is authored on the mana ability: mana from any mana ability of a permanent with such a trigger
gets its own pool group, which can pay any cost and which the player chooses to spend. A trigger
with an ordinal and a delayed trigger cannot use it. Mana a resolving spell or ability adds is not
tracked.

### Exile instead of a graveyard (Leyline of the Void, Rest in Peace)

"If [an object] would be put into a graveyard, exile it instead" is a CR 614.1a/614.6 replacement
that functions while its source is on the battlefield. Author it as the static
`ExileInsteadOfGraveyard(...)` with one of three subjects:

- `FromAnywhere(graveyards, include_tokens, filter)`: a card going to the graveyard of a player in
  `graveyards` (relative to the source's controller: `Opponents`, `Controller` or `All`), from
  any zone. Tokens are not cards, so they are covered only with `include_tokens: true` ("a card or token",
  Rest in Peace). `filter` is an optional `ZoneCardFilter` for "an instant or sorcery card"
  (Dryad Militant). Leyline of the Void is `FromAnywhere(graveyards: Opponents)`.
- `Dies(filter)`: a permanent matching the battlefield `ObjectFilter` would die ("a creature an
  opponent controls would die", Misery's Shadow, Stone of Erech). The kind is `Creature` or
  `AnyPermanent`; the only source relation is `excluded_objects: [Source]` ("another creature").
  `controller_gains_life: 2` is the rider "and you gain 2 life". `linked_exile_id: Some(..)` links
  the exiled cards to the source, and needs `token: Some(false)`. Another ability of the same face
  returns one with `ReturnLinkedExiledCards(producer_ability_id: .., linked_exile_id: .., targeted:
  true, ..)`, whose target is a card in exile (The Darkness Crystal); without `targeted` every
  matching linked card returns (Ghost Vacuum).
- `SelfDies`: "If this creature would die, exile it instead" (Possessed Skaab).

Every graveyard move, including sacrifice costs, discards, mill, a resolving spell and
state-based actions, passes through `prepare_zone_move`. A replaced object never reaches a
graveyard: it did not die (CR 700.4), so dies triggers don't fire, while a discard is still a
discard (CR 701.9a). Simultaneous moves (Wrath, Tranquility, state-based actions) prepare every
destination before anything moves, so a source destroyed in the same event still applies to the
rest. All these replacements exile. When several apply and one of them has a rider, the object's
controller (its owner outside the battlefield) chooses which one exiles it (CR 616.1); finality
counters and "if it would die this turn, exile it instead" are among the choices. Any other rider,
such as "put a counter on this", needs its own field.
The shared evidence is `tricerules-core/tests/scenario/issue_330_graveyard_replacement.rs` and
`issue_567_replacement_order.rs`.

### Permanent designations

A designation such as suspected (CR 701.60) or a solved Case (CR 719.3a) is a status, not an
ability or a copiable value. The engine keeps every designation in one store bound to the
permanent's zone-change generation, so it ends when the permanent leaves the battlefield
(CR 400.7) and copies never have it. `PermanentDesignation` names them; add a variant there rather
than a new per-mechanic flag.

- `ObjectFilter.required_designations` / `excluded_designations` mirror `required_keywords` /
  `excluded_keywords` and need a permanent-only kind: "target suspected creature" is
  `(kind: Creature, required_designations: [Suspected])`. They read the store, not a layer.
- `SetSuspected(subject, suspected)` suspects (`true`) or ends suspicion (`false`) for `Source`,
  `Chosen(filter)`, the attached object, a trigger object or an earlier result, like
  `SetPrepared`. Suspecting a suspected creature does nothing (CR 701.60d).
- `ClearSuspectedAll(players, filter)` ends suspicion for every matching permanent the scoped
  players control as it resolves, like `UntapAll`. Absolving Lammasu uses `players: All`;
  Eliminate the Impossible uses `players: Opponents`.
- An ability Program may branch on its own source's designation:
  `If(ObjectMatches(Source, (kind: AnyPermanent, required_designations: [Suspected])))` (Repeat
  Offender). Source conditions still reject every other characteristic. A trigger may use the same
  check as an intervening if (Rubblebelt Braggart).

A suspected permanent gets menace and "This creature can't block" in layer 6, with the timestamp of
when it became suspected. An earlier remove-all-abilities effect does not stop them. A later one
removes both, but the permanent stays suspected (2024-02-02 ruling). The client shows
"Suspected" and the granted abilities through the existing rules annotation labels. Person of
Interest, Rune-Brand Juggler and Agrus Kos, Spirit of Justice are the reference cards.

- "Can't become suspected" (Airtight Alibi) is
  `ProhibitPermanentChange(change: BecomeSuspected, affected: AttachedPermanent)`. It stops every
  way to suspect the permanent but doesn't end a suspicion it already has.
- "Return it to the battlefield and suspect it" is `suspected: true` on `ReturnTriggeredCard`
  (Presumed Dead's granted ability). In a spell Program, bind the graveyard return and suspect
  `PreviousEffectObject` (It Doesn't Add Up).
- `PermanentEventFilter.required_designations` and `required_keywords` read an event's permanent as
  it was then: Clandestine Meddler's "one or more suspected creatures you control attack" is
  `WheneverControllerAttacks(min_attackers: Some(1), attacker_filter:
  Some((required_designations: [Suspected])))`.
- "If the sacrificed creature was suspected" is `required_designations` on a `CardsMatchingResult`
  whose source is a sacrifice or tap `Payment`. Such a count may be one term of an `Affine` amount:
  Agency Coroner draws 1 plus the number of suspected creatures sacrificed.
- In a Program, `SetSuspected(.., suspected: true)` can bind the permanent that became suspected.
  `IfResult(condition: PermanentCount(result: .., min: Some(1)))` is then "if you do". An
  intervening `ObjectMatches(Source, required_designations)` uses last known information once the
  source has left (CR 608.2h).

"Whenever a creature you control [with menace] attacks" is
`WheneverCreatureAttacks(filter: (required_keywords: [Menace]))`, once for each such attacker, which
is the `TriggerObject` (J. Jonah Jameson). `controller` defaults to you. "A white creature" is
`filter: (is_color: Some(White))` (Linden, the Steadfast Queen).

"Whenever one or more other creatures you control enter" is `WheneverPermanentEntersBattlefield`
with `cardinality: OneOrMore`: one trigger for everything that entered at the same time (CR 603.2c).
It has no single `TriggerObject`. "One of the other creatures" is a Program `ChoosePermanents` with
the constraint `AmongTriggerObjects`, which offers only those that are still the same objects;
`CanBecomeSuspected` also leaves out any that suspecting wouldn't change (Frantic Scapegoat).

Saddled (CR 702.171b) is the one designation that also ends in the cleanup step
(`PermanentDesignation::ends_at_cleanup`). Author "Saddle N" exactly like Crew N, but with
`BecomeSaddled(subject: Source)` as the effect. Mark every Saddle N and Crew N ability with
`keyword: Some(Saddle)` or `keyword: Some(Crew)`. Validation requires the marked ability to be
exactly the expanded form, and a registry test requires every expanded form to be marked:

```ron
(ability_id: "saddle", keyword: Some(Saddle), presentation: OracleLines([2]),
 costs: [TapPermanents(constraint: AggregateMinimum(minimum: 2, contribution: CurrentPower),
     filter: (kind: Creature, controller: You), exclude_source: true)],
 effect: [BecomeSaddled(subject: Source)], timing: SorcerySpeed)
```

`BecomeSaddled(subject: Chosen(filter))` saddles a target Mount without paying its saddle cost
(Guidelight Matrix). This does not count as "saddles" (CR 702.171c). Saddling a saddled Mount
again keeps it saddled.

Paying a marked ability's cost records, for this turn, each creature tapped for it against the
Mount or Vehicle's current object (CR 702.171c, 702.122b-c). The record is bound to both objects'
zone-change generations (CR 400.7), so a creature that left and returned did not saddle it. Read
the record with `tapped_for_source_keyword: Some(Saddle)` (or `Crew`) in a targeted
`ObjectFilter` leaf: "target creature that saddled it this turn" (Giant Beaver) is
`Chosen((kind: Creature, tapped_for_source_keyword: Some(Saddle)))`. Mass and characteristic
filters reject the field, and so does any spell.

An ability Program can also choose among those creatures as it resolves:

- `ChoosePermanents(filter: (kind: Creature, tapped_for_source_keyword: Some(Saddle)), min, max)` is
  an untargeted choice: "any number of creatures that saddled it this turn" (Rambling Possum), "up
  to one" (Fortune, Loyal Steed) or exactly one (Calamity, Galloping Inferno). It offers a saddler
  whoever controls it now.
- `ChooseAndSacrifice(players: Controller, filter: (kind: Creature, tapped_for_source_keyword:
  Some(Saddle)), ..)` is "sacrifice a creature that saddled it this turn" (The Gitrog, Ravenous
  Ride). It offers only the saddlers the ability's controller still controls.

"If it was saddled by a blue creature this turn" is a count of the same record:
`Quantity(count: TappedForSourceKeywordThisTurn(keyword: Saddle, filter: (is_color: Some(Blue))),
min: Some(1))` (Rideable Mantis). The filter is a `PermanentEventFilter` and reads each creature as
it was when it was tapped, so it still counts one that has died or changed since.

Two triggers read these events:

- `WheneverSelfBecomesSaddled(first_time_each_turn: bool)` fires whenever its source becomes
  saddled, including by an effect such as Kolodin's, and also when an already saddled Mount
  becomes saddled again (Stubborn Burrowfiend).
- `WheneverSelfTappedForKeywordCost(keywords: [Saddle, Crew])` fires on the creature tapped to
  pay the cost, as the cost is paid. `TriggerObject` is the Mount or Vehicle (Canyon Vaulter,
  Reckless Velocitaur). A P/T bonus given to a Vehicle that is not yet a creature applies once it
  becomes one (CR 208.3a).

A creature that pays these costs with something other than its power uses the static
`ContributesToKeywordCosts((keywords, contribution))` (CR 609.4):

- `(keywords: [Saddle, Crew], contribution: PowerPlus(2))`: "This creature saddles Mounts and crews
  Vehicles as though its power were 2 greater" (Dynamite Diver, the `pilot_c_1_1` token).
- `(keywords: [Crew], contribution: Toughness)`: "This creature crews Vehicles using its toughness
  rather than its power" (Giant Ox; Interface Ace names both keywords).

List exactly the keywords the card prints. The Pilot token of Reckoner Bankbuster and Shorikai only
crews, so it needs its own token definition. The keyword travels with the payment from the ability's
`keyword` marker, so the offer, the validation and the commit agree. The creature's power never
changes, and any other total-power cost (Teamwork, Mossbridge Troll) reads its actual power. The
ability stops applying when the creature loses its abilities. "Can't crew Vehicles" (Bound in Gold)
and a multiplied power (Sulu, Heroic Helmsman) are not supported yet.

### As enters, choose a quality

Spell "As this permanent enters, choose a [quality]" as the static ability
`AsEntersChoose(quality: Color, link_id: "chosen_color")` (CR 614.12a, 607.2d). `quality` is
`Opponent`, `CreatureType`, `Color` or `ManaValueParity` ("choose odd or even"). The would-be controller chooses before the permanent enters.
Write "enters tapped" on the same line as a separate `EntersTapped(affected: Self_)`. The choice asks
no replacement-order question, because it commutes with every other entry replacement.

Printed abilities of the same face read the choice by its `link_id`. "Of the chosen color" and "of the
chosen type" are the field `source_chosen_quality: Some("chosen_color")` of an ordinary filter, so use
the ordinary ability around it:

- the `matching` filter of `AnthemPt` or `AnthemKeyword`: "Creatures you control of the chosen type
  get +1/+1" (Patchwork Banner; Heraldic Banner for a color);
- the filter of `WheneverPlayerCastsSpell`: "Whenever you cast a spell of the chosen color" (Diamond
  Mare), of the chosen type, or with "mana value of the chosen quality" (Gollum, Riddle Master). A
  printed "odd" or "even" is the filter's `mana_value_parity`;
- the filter of `WheneverPermanentEntersBattlefield`, for a creature type only (Molten Echoes).

Three readers name the link directly because no filter expresses them:

- `ProduceManaOfChosenColor(link_id, amount, restriction)` makes `amount` (default 1) mana of the
  color, optionally with the ordinary mana restriction (Sunken Citadel);
- `AtBeginningOfChosenPlayerUpkeep(link_id)` triggers in the chosen opponent's upkeep (Black Vise);
- `AddTypesToPermanents(filter, chosen_creature_type: Some(link_id))` adds the chosen creature type.
  With `also_spells_and_owned_cards: true` it is also true for "creature spells you control and
  creature cards you own that aren't on the battlefield" (Leyline of Transformation). That form takes
  only creature types and the plain filter "creatures you control".

A link has exactly one choice and any number of readers. The registry rejects a reader with no
matching choice, a choice with no reader, a quality the reader cannot use, a chosen color beside the
same filter's `is_color`, and a choice or reader in a granted, delayed, emblem or Class-level ability.
Every other use of these filters rejects the field. To admit one, bind it in
`engine/linked_choices.rs` and list it in `primitives/linked_choice.rs`.

With no recorded choice a filter that reads it matches nothing, and the mana ability still activates
and makes no mana (CR 607.5a). A trigger reads the choice as it was at event time. The choice stays
through control changes and lost abilities. It is not copiable, and a new object chooses again.

To add a quality, add it to `LinkedChoiceQuality`, `LinkedChoiceValue` and `LinkedChoiceOptions` with
its options and labels. The record, prompt, stale-answer check, departure and pruning are shared.

`ProduceManaForEachColorAmong(permanents)` is independent of the choice: it makes one mana of each
color among the matching battlefield permanents (Tarnation Vista). Its costs are `[Tap]` or
`[Mana(..), Tap]`.

### Permanents that become something else, or are put into a graveyard

"Other creatures are Food artifacts in addition to their other types and have '...'" is one effect in
layers 4 to 6, so author one `PermanentTransformation(filter, add_types, ...)`, not a type grant and
an ability grant: its recipients are fixed in layer 4 (CR 613.6). It takes `activated_abilities`,
`triggered_abilities`, `keywords` and base power and toughness. `condition` is optional and accepts only
"as long as it's your turn" (Bello, Bard of the Brambles). Say "other" with
`excluded_objects: [Source]`. Added artifact types go in `add_types.artifact_types` (Ygra, Eater of
All); they apply only while the object is an artifact, so add `card_types: [Artifact]` where the card
does.

"Whenever another artifact you control is put into a graveyard from the battlefield" is
`WheneverPermanentLeavesBattlefield(controller, filter, destination: OneOf([Graveyard]))`, with
`exclude_source` for "another" and `any_of` for "artifact or creature". "When this Aura is put into a
graveyard from the battlefield" is `WhenSelfDies`, which any permanent can use. Both look back at the
permanent as it left the battlefield (CR 603.10a).

`RevealTopPutRandomOntoBattlefield(count, filter)` reveals that many cards, puts a random matching one
onto the battlefield and the rest on the bottom in a random order (Getaway Barrel).

### Start your engines! and max speed

"Start your engines!" is the face keyword `StartYourEngines` (CR 702.179a). The keyword is all a
card authors: the state-based action (CR 704.5aa) and the once-a-turn increase (CR 702.179d) belong
to the engine, and the registry rejects the rules' own trigger, `InherentSpeed`, on a card. Speed is
a value of the player, not a counter, so proliferate and counter effects never touch it.

"Max speed — [Ability]" (CR 702.178a) is that one ability with the condition
`ForPlayers(players: Relative(Controller), quantifier: Any, predicate: HasMaxSpeed)`, placed where
the ability's kind already takes one:

- a P/T or keyword static: `ConditionalSelfModifier(condition: ...)` (Walking Sarcophagus);
- a layer-free static: the wrapper `condition: Some(...)` (Racers' Scoreboard, Vnwxt);
- a triggered ability: `while_condition: Some(...)`, not `intervening_if`. Without max speed the
  ability does not exist, and losing it later does not stop one that triggered (Embalmed Ascendant);
- an activated ability: `conditions: [...]`. An ability that works from the graveyard also sets
  `source_zone: Graveyard` (CR 702.178b; Goblin Surveyor).

"X is your speed" is `Count(ControllerSpeed)`, which is 0 with no speed (CR 702.179f). A static
P/T count reads it live: Samut, the Driving Force's anthem has `count: Some(ControllerSpeed)`. `LoseLife`
takes any such amount as `Amount(...)`: The Speed Demon's `LoseLife(amount:
Amount(Count(ControllerSpeed)))`. "Unless you have max speed" on a restriction is
`Quantity(count: ControllerSpeed, max: Some(3))` (Hazoret).

The shared pieces its last cards use work outside max speed too:

- `ModifyDamage(sources, recipients, modification)` is the static "deals double that damage" or
  "deals that much damage plus N" replacement. `sources` is `AnySource`, `SourceYouControl` or
  `CreatureYouControl`; `recipients` is `Any` (the default) or `OpponentOrTheirPermanent`;
  `modification` is `Double` (Gratuitous Violence) or `Plus(n)` (Far Fortune, End Boss). The
  affected player orders several (CR 616.1), and the change comes after damage is divided.
- `MayCastSelfFromGraveyard` is "you may cast this card from your graveyard": an ordinary cast for
  its mana cost at its ordinary timing, and nothing exiles the spell (Lightwheel Enhancements).
- `ProduceManaForEach(count, options)` makes the chosen one-mana option once per `count`, which is
  a counter on the source (Everflowing Chalice) or a public count (Howlsquad Heavy's Goblins, the
  permanent cards in your graveyard for The Core). Its costs are `[Tap]` or `[Mana(..), Tap]`
  (Evendo, Waking Haven). "Add X mana of any one color" lists the five one-mana options.
- `SearchLibrary(count: ...)` takes any `Amount` in an effect list; a Program search still needs a
  fixed count. "Up to X, where X is your speed" is `Count(ControllerSpeed)` (Point the Way), and a
  kicked search is `CastCost(...)` (Grow from the Ashes).
- `SearchLibrary(mana_value_x: Some(AtMost), ...)` is "with mana value X or less" for the X its spell
  announced, on any cast (Nature's Rhythm). It adds to `filter`; `Exactly` is "with mana value X".
  It works only in a spell's effect list, without `slots`.
- `ExileTopWithPlayPermission(player: Controller, count: "X")` exiles the top X cards (Zenith
  Festival).

Reducing a player's speed (Spikeshell Harrier) is not supported yet.

### A player's top card, and choices by a target's controller

- "Target opponent exiles the top card of their library. Until end of turn, you may play that card"
  is `ExileTopWithPlayPermission(player: TargetedPlayer(..), duration: ThisTurn, granted_to:
  Controller)` with one authored player target group (Knacksaw Clique). Without `granted_to`, each
  player may play the cards from their own library.
- "Look at the top card of your library. You may [move it]" is `LookTopCardMayMove(filter,
  destination)`: `RevealedToHand` (Narset Transcendent) or `Exile` (Puresight Merrow).
- "Look at the top card of your library. If it's a land card, you may put it onto the battlefield. If
  you don't, put it into your hand" is `LookChooseBattlefield(count: 1, filter: Land, max_selected:
  1, remainder: Hand)` (Wickerfolk Thresher). `Hand` takes every looked-at card that didn't enter,
  unrevealed, so it also covers "and the rest into your hand" for a larger `count`.
- "Protection from the color of its controller's choice" adds `chooser:
  ControllerOfTargetGroup(group_index: 0)` to a `GrantProtection` with a `Choose` list (Pale Wayfarer).

### Untap-symbol and untap costs

`{Q}` (CR 107.6) is `AbilityCost::Untap`: "Untap this permanent." It is the mirror of `Tap` and is
written beside the mana cost, `costs: [Mana("{1}{W}"), Untap]` (Patrol Signaler).

- The source must be tapped and able to untap. A continuous "can't untap" effect makes it
  unpayable; a stun counter does not, because CR 122.1d replaces the untap event and the cost is
  still paid (the permanent stays tapped and loses the counter).
- A creature's `{Q}` ability follows the same CR 302.6 / 602.5a control-since-turn-start rule as
  `{T}`, and haste ignores it (CR 702.10c).
- One ability cannot both tap and untap its source. That payment depends on order (CR 601.2h)
  and no supported card prints it, so the engine rejects it.
- `{Q}` untaps rather than taps for mana, so effects that apply when a permanent is tapped for mana
  (CR 106.12) don't apply to a `{Q}` mana ability (Pili-Pala ruling).
- Granted abilities use the same cost: Umbral Mantle's `AttachedModifier(activated_abilities: ...)`
  gives the equipped creature `[Mana("{3}"), Untap]`, which untaps that creature.

`UntapPermanents(count, filter)` is the inverse of `TapPermanents`: untap exactly `count` tapped
permanents you control that match `filter`. It is a selection cost, not a target, and has no
summoning-sickness rule. When the same ability also has `Untap`, the source is never offered for
the cohort, because it can't be untapped twice (Crackleburr's ruling: "Crackleburr plus two other
creatures"). The client receives it as `COST_CHOICE_KIND_UNTAP`. Halo Fountain is the other
corpus card with this cost.

`SelfDoesntUntapDuringUntapStep` is the unconditional CR 502.3 untap-step exclusion (Farmstead
Gleaner). Use `SelfDoesntUntapDuringUntapStepUnless(condition)` for "unless" exceptions.

### Craft

Craft (CR 702.167) is one activated ability with exactly this shape, on a `Transform` card with a
permanent back face:

```ron
(
  ability_id: "craft",
  presentation: OracleLines([2]),
  costs: [Mana("{3}{U}"), ExileSelf, CraftMaterials((required_subtype: Some("Island")))],
  effect: [ReturnCraftedSource],
  timing: SorcerySpeed,
)
```

`CraftMaterials` names a `card_type`, a `required_subtype` or both, and a `count` (default 1). The
player pays it from permanents they control and cards in their graveyard, in any mix, never with the
source. It covers materials named without the word "card" (CR 702.167b); "one or more", several
different materials, and back faces that mention the cards "used to craft" them (CR 702.167c) are not
supported yet. `ReturnCraftedSource` returns the card under its owner's control only while it is still
the object the cost exiled. Waterlogged Hulk is the analogue.

### Trigger-event "while" conditions

"Whenever this creature attacks while saddled" and "Whenever this creature attacks while you
control two or more artifacts" are conditions on the trigger event (CR 603.2). They are not an
intervening if (CR 603.4). Author such a condition as the trigger's `while_condition`. The engine
checks it once, when the event happens, and does not check it again on resolution. Brazen
Blademaster still gets +2/+1 if an artifact leaves before its trigger resolves (2023-11-10 ruling):

```ron
trigger: WheneverSelfAttacks(minimum_other_attackers: 0),
while_condition: Some(ObjectMatches(object: Source,
    filter: (kind: AnyPermanent, required_designations: [Saddled]))),
```

A `while_condition` reads public state and its own source only. It cannot name the event's
player, and delayed triggers reject it.

### Saga definitions

Author a Saga face with both `"Enchantment"` and `"Saga"` types and one
`SagaChapter(chapters: [...])` trigger per printed chapter ability. Chapter numbers must be
positive and strictly increasing; a combined ability such as “III, IV” uses one trigger with
`chapters: [3, 4]`. Do not author the ordinary one-lore-counter entry ability: the registry
materializes it from the Saga type. For read ahead, add `ReadAhead` to `keywords`; the engine then
uses the existing replacement-order and resolution-branch choice contracts to choose the entry
lore count and trigger only the resulting chapter.

## 5. Author presentation metadata

Ruled card data contains stable presentation references but no copied Oracle prose. Cockatrice
resolves those references against external Oracle data for prompts, context menus, choice labels,
and synthetic ability cards. If external data is missing or incompatible, the engine's
deterministic fallback remains usable.

Physical spells use their engine-authored face name as prompt and stack identity. They do not carry
a face-level Oracle presentation mapping: the rendered physical card already supplies its printed
text, and repeating the complete rules text inside `Choose a target for ...` obscures the action.
Nested spell choices still use stable paths beginning with the spell node, but that path component
does not require its own presentation mapping.

### Presentation paths

Every presentation node is identified by the exact `PresentationRef.path` the engine publishes for
it. The text form used by the audit, exception rows and review packets writes each component as
`kind:id`, joins the components with `/`, and writes the spell component as plain `spell`:

| Node | Path |
|---|---|
| Printed, class-level or characteristic-defining ability | `ability:activated_01` |
| Ability granted by a static ability | `ability:static_01/ability:triggered_01` |
| Spell mode / ability mode | `spell/mode:mode_02`, `ability:triggered_01/mode:mode_01` |
| Cast-cost group and option | `spell/cast_cost_group:kicker`, `spell/cast_cost_group:kicker/cast_cost_option:pay` |
| `Choose` branch (or each `DrawCountChoice` alternative) | `spell/resolution_branch:waterbend_2`, `ability:parent/resolution_branch:child` |
| Search slot / mana restriction | `spell/search_slot:slot_01`, `ability:activated_01/mana_restriction:restriction_01` |
| Delayed trigger created by a spell | `spell/ability:delayed_01` |
| Reflexive trigger, ability granted by a resolving effect | `ability:triggered_01/ability:granted_01`, `spell/ability:granted_01` |
| Emblem trigger | `ability:<creating ability>/ability:<emblem ability>` |

Program structure (step indexes, `Choose` ids, serde variant names) never appears in a path. A
mode's resolution children hang off the spell or ability that resolves, not off the mode. A
resolving grant publishes on the granting card's face, under the resolving spell or ability,
never on the permanent that receives it; its Oracle spans and fingerprint are the granting card's.
The audit reports a `DUPLICATE PRESENTATION PATH` when two different nodes on one face share a
path.

### Token and state-marker display prerequisites

`CreateTokenBatch(tokens: [...])` creates one of each distinct registered token simultaneously
for the resolving controller (Triplicate Titan, Bestial Menace). It requires at least two IDs.
Separate `CreateTokens` instructions
retain their separate event boundaries. Before entry commits, timestamp-order candidates carry
complete recipient-private token characteristics; the image picker keeps readable variant labels
when the external token artwork is unavailable. Public `TokenCreated` supplies physical identity
only after replacement and ordering choices finish.

Ruled-created token and state-marker artwork/details use the client's separately imported
Magic-Token database, normally `tokens.xml`. Updating `cards.xml` (including its ruled face text) or
engine RON does not refresh that database.

For a blank or incorrect token display:

1. Check the exact engine-emitted token/state name and the physical client's mapped identity.
2. Find the configured token database path in Cockatrice settings; do not assume the default path.
3. Inspect that file for the exact entry, its image references, and its source/version metadata.
   Compare against the current Magic-Token source used by Oracle's Tokens import.
4. If missing or stale, run Oracle's **Tokens import**, save to the configured path, and reload
   the database or restart the client. Updating the normal Cards import alone is insufficient.
5. Recheck the actual spawned object. If the data is current and the entry exists, trace the
   client token-display mapping instead of assuming every blank display is stale data.

Some state entries intentionally have no rules text. Validate the expected name, type, and art
against that entry. Do not add hardcoded image URLs or copied display prose to engine/relay code
to compensate for a stale external database.

### Presentation-bearing surfaces

Every authored display node needs stable identity. Printed nodes need an explicit `OracleLines`,
`OracleFragment` or `Fallback` decision. Interactive choice labels name one specific choice, so their
presentation defaults to the engine-generated label and is usually omitted.

| Surface | Presentation type | Default | Primary consumers |
|---|---|---|---|
| Identified ability | `AbilityPresentation` | required | Context-menu labels, ability target prompts, trigger choices, and synthetic stack cards |
| Modal option | `AbilityPresentation` | required | Mode picker, mode target prompt, and chosen-mode annotation |
| Cast-cost group | `AbilityPresentation` | required | Cast-cost prompt |
| Cast-cost option | `ChoicePresentation` | `Generated` | Cast-cost option label and chosen-cost annotation |
| Resolution branch | `ChoicePresentation` | `Generated` | Resolution option label |
| Heterogeneous search slot | `ChoicePresentation` | `Generated` | Search-choice label |
| Restricted-mana rule | `ChoicePresentation` | `Generated` | Mana restriction explanation |

`ChoicePresentation` is `Generated` or `OracleLines([..])`. Use `OracleLines` on a choice only when
the choice really is one or more whole printed lines (a bulleted option, a whole kicker line); it has
no `Fallback` variant and needs no exception row.

For a modal spell, map each mode separately. Map cast-cost groups and options independently as
well. A permanent's battlefield abilities are mapped on their identified ability entries, not by
treating all printed text as spell presentation.

### Map Oracle lines

`OracleLines([..])` contains one-based indices into the selected external face's normalized Oracle
text. Normalization converts line endings, trims each line, and removes blank lines. A bullet that
occupies one Scryfall Oracle line is one addressable line even if it contains several sentences.

Before recording a mapping:

1. Select the exact external face.
2. Split `oracle_text` on line breaks, remove blank lines, and number the remaining lines from one.
3. Select every line needed to present that node, in ascending order.
4. Check the mapping again after changing mechanics; a valid line number can still point at the
   wrong ability.

Example normalized text:

```text
1  Kicker {2} (...)
2  Search your library ...
3  You gain 2 life.
```

- The kicker group and option may both use `OracleLines([1])`.
- The physical spell itself needs no mapping; its face name remains the source identity.
- Reusing one Oracle line for multiple mechanical nodes is valid when one printed ability is
  implemented by multiple typed nodes.

`OracleLines` is all-or-fallback. If any selected line, face identity, fingerprint, or external
database face text is invalid, clients display the supplied deterministic fallback rather than a partial
selection.

### Map a fragment of one line

When a printed ability is only part of one line, select that part instead of falling back:

```ron
presentation: OracleFragment(line: 2, part: Quote(1))     // Trollhide's granted "{1}{G}: Regenerate this creature."
presentation: OracleFragment(line: 1, part: Keyword(2))   // Humpback Whales' "ward {2}" in "Vigilance, ward {2}"
presentation: OracleFragment(line: 1, part: Sentence(3))  // Ray of Command's delayed control-loss trigger
```

Ordinals are one-based, and parenthesized reminder text is never selectable:

- `Quote(n)` is the text inside the nth top-level double-quoted span, quote marks excluded.
- `Sentence(n)` is the nth top-level sentence including its period; periods inside quotes and
  reminder text do not end a sentence.
- `Keyword(n)` is the nth item of a keyword list: the whole line, or the clause after the last
  top-level `has`/`have`, split on commas and `and`, trailing period dropped.

Unbalanced quotes or parentheses make a selector ambiguous; an ordinal past the end is
unresolvable. Both fail the refresh and check. `update-card-data.ps1 -Mode Refresh` resolves every
selector against the pinned face into [oracle_fragments.tsv](../presentation/oracle_fragments.tsv),
which records only Unicode-scalar offsets, never prose. `-Mode Check` fails when a selector cannot be
resolved or the table is stale. The engine publishes the offsets as an Oracle span; clients slice
the fingerprinted line and fall back on any mismatch, exactly as for whole lines.

### Use `Fallback` deliberately

Use `Fallback` only on a printed node (ability, mode or cost group) after checking current Oracle
text and determining that neither whole lines nor a fragment selector present it exactly. Typical
cases are a token template ability, or a child whose printed text is not a quote, sentence or keyword
(Fire Nation Cadets' conditional "has firebending 2 as long as ...").

Do not use `Fallback` merely to avoid verifying line numbers. It is an explicit presentation
decision, not a TODO marker. Add a short RON comment when the reason is not obvious. A mechanical
implementation gap belongs in `partial-cards.tsv`; `Fallback` does not record partial support.

Record every intentional authored `Fallback` in [presentation-exceptions.tsv](presentation-exceptions.tsv)
with four tab-separated fields: card ID, face ID, presentation path, and a specific reason. Copy the
presentation path from the audit output, for example
`fire_nation_cadets	fire_nation_cadets	ability:static_01/ability:triggered_01	<reason>`. The path
is exactly the identity a client receives (see [Presentation paths](#presentation-paths)), and a row
whose path does not parse is rejected. Generated choice labels
never need a row; the audit rejects one. Token templates use
intentional fallback because they have no normal-card Oracle fingerprint. Their artwork matching
keeps stable identity markers separate from readable menu and stack labels.

### Inspect and check presentation

From the repository root, use the pinned, SHA-verified Oracle snapshot:

```powershell
./scripts/card-author.ps1 presentation-audit --card Forest
./scripts/card-author.ps1 presentation-audit --check
```

These commands are read-only. Inspection accepts a card name or ID and prints each face's
normalized numbered Oracle lines, fingerprint, and node mappings. The audit distinguishes mapped
nodes, intentional exceptions with reasons, and unresolved fallback nodes. For simple abilities,
an exact match between a complete generated description and an Oracle line produces an advisory
suggestion; the tool never applies mappings. Review the mechanics and current Oracle/rulings before
accepting a suggestion. Index validation cannot prove that a line describes the correct ability.

The audit rejects unresolved fallback, missing source
faces (a name shared by two game records reports both Oracle ids until the definition pins one), empty/out-of-range/duplicate/descending line indices, unresolvable or ambiguous fragment
selectors, and malformed, duplicate, stale or unneeded (generated-label) exceptions. After changing a
node, update or remove its exception and rerun the check.

Simple fallback descriptions include costs, effects, and supported timing restrictions. If any
piece cannot be described completely, the whole ability keeps its stable generic label; a
plausible but truncated phrase is never emitted.

Client resolution remains all-or-fallback. The `cockatrice.ruled.presentation` logging category
explains missing cards/faces, absent or invalid fingerprints, expected/loaded hash mismatches, and
invalid line or fragment spans. Identical warnings are emitted once per resolver, with a bounded cache.
Intentional fallback with no Oracle line selection is silent. Use these diagnostics to repair
metadata or the external card database; display text never determines legality.

### Playing cards from your graveyard

`GraveyardPlayPermission((...))` is a permanent's "you may play/cast ... from your graveyard" (CR 305.1,
601.3b), read live like the library-top permission below. Costs, timing and the land limit stay ordinary.

- `play_lands: true` plays lands (Crucible of Worlds), including a modal double-faced card's land face.
- `cast_filter: Some((...))` casts matching spells, read as they would be cast; `Some(())` is any spell.
- "Play cards" is both fields. "During your turn" is the wrapper `condition:
  Some(ActivePlayer(players: Controller))` (Hades, Sorcerer of Eld).

It has no once-each-turn limit. "Would be put into your graveyard from anywhere, exile it instead" is the
separate `ExileInsteadOfGraveyard(FromAnywhere(graveyards: Controller))`; "a card or token" adds
`include_tokens: true`. A card's own "you may cast this card" is `MayCastSelfFromGraveyard`.

### Casting cards exiled with a permanent

Both forms name the `producer_ability_id` and `linked_exile_id` of the ability on the same face that
exiles the cards (CR 607.2a). They read only cards that are still those face-up objects, exiled with this
exact permanent, and a spell pays its ordinary costs.

- `LinkedExileCastPermission((...))` is the static "you may cast cards exiled with this" (Azula, Cunning
  Usurper), whoever owns them. `as_though_flash: true` and `mana: AnyType` are its two riders, and "during
  your turn" is the wrapper `condition`. It is read live, so it follows the permanent's controller, and the
  mana rider ends with the ability even while the spell is being paid for.
- `CastLinkedExiledCard(..., spell_filter: (...))` is a triggered or activated "you may cast an Ally spell
  from among cards you own exiled with this" (Boiling Rock Rioter): one spell of your own cards, cast while
  the ability resolves (CR 608.2g). The filter reads the spell as it would be cast and can't limit mana
  value. `PlayLinkedExiledCard` is the form without paying the mana cost.

Several instructions of one ability may exile under its link. Azula's "target opponent exiles a creature,
then they exile a card from their graveyard" is `ChoosePermanents(chooser: TargetedPlayer(..))`, a linked
`Exile(subject: PreviousEffectObject)`, and `ChooseCard(chooser: TargetedPlayer(..), linked_exile_id: ..)`,
which chooses from that player's own graveyard. Both choosers need a `target_bindings` entry.

### The top card of your library

`LibraryTopPermission((...))` is one static for everything a permanent lets its controller do with
that card (CR 401.5, 601.3e). It is read live, so its wrapper `condition` or losing the ability ends
the permission at once. Printed sentences become separate statics with their own `ability_id`; the
usual pair is `(look_at_top: true)` and the cast sentence.

- `cast_filter: Some((...))` casts matching spells. The filter reads the spell as it would be cast: the
  chosen face, a face-down or prototyped one, and mana value with the chosen X. `Some(())` is any spell.
- `once_each_turn: true` limits that cast per source object (Johann, Apprentice Sorcerer).
- `creature_spells_enter_with: Some((PlusOnePlusOne, 1))` follows a creature spell cast this way
  (Mikey & Don, Party Planners).
- `play_lands: true` plays lands from there; `plot_nonland_cards: true` gives the card plot for its mana
  cost and allows plotting it there (Fblthp, Lost on the Range).

Each permission is its own offer and a library cast names the one it uses. "Reveal the top card. If
it's a [quality], ..." is `RevealTopCard(filter: ..., matched: PutIntoHand | Draw, unmatched: ...)`.

### Mana for particular spells

`ControllerMaySpendManaAsThoughAnyTypeOnSpells(spell_filter: ...)` is "you can spend mana of any type
to cast [those] spells" (CR 609.4b, Vizier of the Menagerie). It changes the payment, not the mana. A
`cast_spell` spending restriction may name `cast_from` zones: Mm'menon, the Right Hand lists every
origin but `Hand`.

### Additional triggers caused by a permanent entering

`AdditionalTriggeredAbilityInstances` takes `caused_by_entering: Some((controllers: ..., filter: ...))`
for "if a [permanent] entering causes a triggered ability ... to trigger" (CR 603.2d, Traveling
Chocobo). Without it every matching trigger is repeated.

### Alternative costs from a permanent

"You may pay [cost] rather than pay the mana cost for spells you cast" is the static
`ControllerSpellAlternativeCost(cost: "{W}{U}{B}{R}{G}")` (Leyline of Mutation, CR 118.9). An optional
`spell_filter` narrows the spells ("for Dragon spells you cast"); it reads the proposed spell's
current characteristics. The cost is mana without X. It replaces only the base cost: additional costs,
increases and reductions still apply, X is 0, and it does not combine with another alternative cost.
The caster picks the exact source permanent, and nothing limits its uses. The offers, the
announcement and the client are shared with As Foretold in `engine/alternative_costs.rs`; a permanent
offers one such cost.

`AsForetoldAlternativeCost` is intentionally specialized to As Foretold: its live Time-counter
threshold supplies a zero alternative base cost, without a new cast origin or timing permission.
The current controller selects an exact source incarnation. Its use is shared across controllers
for one actual turn, as explicitly accepted from Forge/XMage implementation behavior; this is
not a newly sourced official controller-change ruling. Announcement captures the source receipt;
successful cast completion consumes it even when paying costs removed that source. Cancellation
and failed payment preserve the use. Independent normal-cost Adventure and library permissions
compose; other alternative costs do not. Prototype uses its selected characteristics and X is zero.
Private legal hand/zone actions publish finite source/cost options. `base_cost_unpayable` suppresses
an ordinary paid choice for an absent mana cost while retaining those explicit alternatives;
printed `{0}` remains payable. The client preserves exact source selection through Begin/reconnect
and trusts accepted locked payment costs. It does not derive eligibility from Oracle text.

### Keep target prompts narrow

`TargetGroupDef.for_each_opponent: true` expands one optional controller-chosen target slot
for each opponent: "for each other player, exile up to one target creature that player controls"
(Kaya, Spirits' Justice) and Vronos, Masked Inquisitor's return. It is admitted for a flat battlefield
activated ability, as the last target group, after any ordinary groups. The group has `min: 0`,
`max: 1` and exactly one effect index, naming `ReturnToOwnersHand(subject: Chosen(..))` or
`ExilePermanents(subjects: [Chosen(..)])` with a permanent filter whose `controller` is `Opponent`.
Do not combine it with cast-cost expansion, delegated choices, Programs, modes, spell/trigger owners
or resolving-created ability grants. Grasp of Fate's linked exile is not admitted by this profile.
Runtime slots retain stable roster order, including empty departed-opponent slots; selected
targets capture the required opponent. Same-controller copies preserve occupied/skipped slots,
allow keeping illegal originals, and change targets only within their original opponent role.
All legal targets leave at the same time; a return includes commander choices.
The generated slots are mutually distinct for the single printed target instance (CR 115.3),
including illegal targets retained on a copy. Distinctness compares full object incarnations.

`TargetGroupDef.prompt` is the narrow exception to the no-prose rule. It provides short,
effect-specific click guidance such as `Choose target creature you control`. It is combined with
the spell's face name, the selected mode's presentation, or the ability presentation and does not
replace that source context.

- Physical-spell target prompts use the engine-authored face name; a selected mode can replace that
  source context with its own presentation.
- Ability presentation supplies context-menu and target-prompt wording for activated and triggered
  abilities. Clients must not reconstruct it from mechanics or card names.
- Mode, cast-cost, branch, search-slot, and restriction presentations label their own choices.
  Parent presentation does not make child mappings complete.
- Do not add freeform cast-cost prompts or option labels.

### Complete presentation shapes

Targeted spell:

```ron
(
  id: "example_spell",
  name: "Example Spell",
  face_id: "example_spell",
  mana_cost: "{1}{U}",
  types: ["Instant"],
  spell_effect: [Tap(subject: Chosen((kind: Creature)))],
  targeting: Some((groups: [(
    min: 1,
    max: 1,
    prompt: "Choose target creature",
    effect_indices: [0],
  )])),
)
```

This prompt starts with `Choose a target for “Example Spell”` and appends the authored click
guidance.

Identified ability:

```ron
activated_abilities: [(
  ability_id: "activated_01",
  presentation: OracleLines([2]),
  costs: [Mana("{1}"), Tap],
  effect: [Draw(count: 1)],
)],
```

Nested granted, delayed, or reflexive abilities also need stable `ability_id` and presentation
metadata. Their IDs are scoped within their owning path but must remain stable.

Modal spell with cast-cost choices:

```ron
cast_cost_groups: [(
  group_id: "spree",
  presentation: OracleLines([1]),
  min: 1,
  max: 2,
  options: [
    Mana(option_id: "first_cost", presentation: OracleLines([2]), kind: AdditionalPayment, cost: "{1}"),
    Mana(option_id: "second_cost", presentation: OracleLines([3]), kind: AdditionalPayment, cost: "{2}"),
  ],
)],
modal_spell: (
  min_modes: 1,
  max_modes: 2,
  modes: [
    (mode_id: "first", presentation: OracleLines([2]), effects: [Draw(count: 1)]),
    (mode_id: "second", presentation: OracleLines([3]), effects: [GainLife(amount: 3)]),
  ],
),
```

`min_modes` and `max_modes` are the printed bounds; `min_modes: 0` is "choose up to". Three more
fields say how many modes may be chosen (CR 700.2), read while the spell is cast or as the triggered
ability is put on the stack:

- `mode_limit` lowers the maximum from game state. A threshold is a `Conditional` amount ("If there
  are eight or more permanent cards in your graveyard as you cast this spell, choose one or more
  instead", Wail of the Forgotten; Let's Play a Game), and "choose up to X" is a `Count` (Bumi, King of
  Three Trials). A spell being cast has already left the zone it was cast from (CR 601.2a), so it is
  never counted there. A triggered ability with no mode chosen leaves the stack (CR 603.3c).
- `mode_budget` with a `budget_cost` on every mode is "choose up to five {P} worth of modes" (the
  Season cycle). {P} is not a cost.
- `repeatable_modes` is "you may choose the same mode more than once" (CR 700.2d). Each choice has its
  own targets, and repeats resolve one after the other in the order they were chosen.

`mode_budget` and `repeatable_modes` belong to modal spells only. An activated modal ability has none
of the three.

"Choose one that hasn't been chosen" is `unchosen_modes` on the `modal` of a triggered or activated
ability that chooses exactly one mode: `Some(ThisTurn)` when the text says "this turn" (Monument to
Endurance), otherwise `Some(ThisObject)` (Demonic Pact, Three Bowls of Porridge). A mode counts as
chosen once the ability is on the stack, even if it is then countered. Each ability of each object has
its own memory: a control change keeps it, and a new object (CR 400.7) or a new copy effect starts
without one. With no mode left a trigger is removed (CR 603.3c) and an activated ability can't be
activated. An instruction printed beside the choice, such as "and you lose 2 life", is the first
instruction of every mode (Zuko, Conflicted).

`LoseGame` is "you lose the game" (CR 104.3e) for the ability's controller. Use it last in an ordinary
effect list; Programs reject it.

```ron
modal_spell: (
  min_modes: 0,
  max_modes: 5,
  mode_budget: Some(5),
  repeatable_modes: true,
  modes: [
    (mode_id: "draw", presentation: OracleLines([2]), budget_cost: 1, effects: [Draw(count: 1)]),
    (mode_id: "gain", presentation: OracleLines([3]), budget_cost: 3, effects: [GainLife(amount: 5)]),
  ],
),
```

Object-paid cast costs use the same group/option identity. `TapPermanents` accepts a
generation-bound cohort and may impose an aggregate current-power minimum; `SacrificePermanent`
accepts exactly one matching permanent, and `SacrificeAnyNumber(option_id: .., filter: ..)` accepts one
or more ("you may sacrifice any number of ..."; sacrificing none is declining the optional group).
`cost_modifiers: [CastCostObjectGenericReduction(amount_per_object: 1, option: (..))]` is "costs {1}
less to cast for each permanent sacrificed this way" (Rottenmouth Viper). The semantic `kind` is recorded on the committed cast-cost
receipt so triggers can distinguish Teamwork, Kicker, and ordinary additional payments without
matching labels. Copies retain the announced receipt but never pay the object cost or emit its tap
or sacrifice actions again.

For activated abilities, `SacrificePermanent(filter: ..., count: 3)` represents one simultaneous
three-permanent sacrifice instruction (Kuldotha Forgemaster). Count defaults to one, is omitted
when serializing singleton costs, and must be positive. Bolas's Citadel demonstrates the same
contract with ten nonland permanents. Use separate costs only for separate authored instructions;
repeating three singleton costs does not represent one sacrifice-three instruction. Plural
activation payments use the existing generation-bound battlefield cohort and explicit confirmation.

```ron
options: [
  TapPermanents(
    option_id: "teamwork_4",
    presentation: OracleLines([1]),
    kind: Teamwork,
    constraint: AggregateMinimum(minimum: 4, contribution: CurrentPower),
    filter: (kind: Creature, controller: You),
  ),
  SacrificePermanent(
    option_id: "sacrifice_kicker",
    presentation: OracleLines([2]),
    kind: Kicker,
    filter: (kind: Creature, controller: You),
  ),
],
```

Use `ConditionalCastCost` for a resolution instruction that applies only when a named cast-cost
option was announced. A target group whose shape depends on that option also needs
`cast_cost_expansion`: the group and its effect describe the shape when the option is chosen, and
`unpaid` describes the shape when it isn't. For modal spells that allow every
mode only after paying one option, set `all_modes_cast_cost` on `modal_spell`. These links are
validated by stable authored IDs and published to the client as engine-authored legality.

```ron
ConditionalCastCost(
  condition: (group_id: "teamwork", option_id: "teamwork_2", expected_selected: true),
  effect: GainLife(amount: 3),
)

cast_cost_expansion: Some((
  condition: (group_id: "teamwork", option_id: "teamwork_2", expected_selected: true),
  unpaid: Filter((kind: Creature, max_mana_value: Some(3))),
))

all_modes_cast_cost: Some((group_id: "teamwork", option_id: "teamwork_4")),
```

`unpaid` has five forms:

- Omitted: the spell has the target only if the option is chosen ("If this spell was bargained,
  target land you control becomes ...", Brave the Wilds; Mind Spiral). The group takes no targets
  without the option, and the option can't be chosen while the group has no legal target
  (CR 601.2c). Modal spells don't support this form.
- `Filter(...)`: the same number of permanents, matching another filter (Into the Flood Maw).
- `StackSpell(...)`: the same number of spells, matching another spell filter. Long River's Pull
  counters any spell when promised and has `unpaid: StackSpell((card_type: Some(Creature)))`.
- `GraveyardCard(...)`: the same number of graveyard cards, matching another graveyard filter. Too
  Evil to Stay Dead returns any creature card with teamwork and has `unpaid: GraveyardCard((card:
  Some((card_type: Some(Creature), max_mana_value: Some(4)))))`.
- `Count(min: 1, max: 1)`: another number of the same targets, for "instead destroy two target
  ..." (Wear Down, Peerless Recycling) and "instead return up to three" (Dewdrop Cure).

The two shapes are alternatives, so the unpaid one need not be narrower. The engine applies the
same shape when it checks targets again on resolution and when a copy chooses new targets.

### X announced by a cast cost, and targets counted by X

`Waterbend(option_id: "waterbend", presentation: .., cost: "{X}")` announces the spell's X although its
mana cost has none (CR 107.3a), like `PayLife` and `Blight` with X. `count_from_x` on a target group of
a spell, or of a triggered ability that captures X, then sets how many targets it takes:

- `min: 0, max: N, count_from_x: Some(UpTo)` is "up to X target ..." and never more than `max`
  (Crashing Wave, Aurelia's Vindicator).
- `min: 0, max: N, count_from_x: Some(Exactly)` is "X target ..." (Foggy Swamp Visions). With X = 0 the
  spell has no targets.

Bargain (CR 702.166) is one optional `SacrificePermanent` option with `kind: Bargain`. Besides
`ConditionalCastCost` and `CastCost` amounts, its text can use:

- `cost_modifiers: [CastCostGenericReduction(amount: 2, option: (group_id: "bargain", option_id:
  "bargain"))]` for "costs {2} less to cast if it's bargained" (Hamlet Glutton, Johann's Stopgap).
- `MoveGraveyardCards(destination: Hand, one_to_battlefield: Some((condition: ..., max_mana_value:
  4)))` for "you may put one of those cards onto the battlefield instead" (Back for Seconds). All the
  cards leave the graveyard in one event.
- `SearchLibrary(destination: ExileFaceDown, ...)` directly followed by
  `CastExiledSearchCardOrPutInHand(condition: ..., max_mana_value: 4)` (Beseech the Mirror). The two
  require each other. Only the searching player learns the card, and the cast is offered even when it
  isn't possible, so the offer itself reveals nothing.
- `LookChooseToHand(..., bottom_order: Unmoved)` or `LookChooseBattlefield(..., remainder:
  KeepPosition, reveal: true)`, then `ShuffleLibrary()`, when the cards not chosen stay in a library
  that is then shuffled (Thunderous Debut).

A permanent's own trigger that asks whether its spell paid a cost ("if it was bargained", "if its
offspring cost was paid") uses `SelfCastCostPaid` as the trigger's `intervening_if`. When a cast
spell becomes a permanent, the engine copies that spell's cast-cost receipts into a ledger keyed by
the permanent's object and zone-change generation. The condition therefore reads only the
incarnation that entered from that cast. A Clone copying the permanent, the same card after a
blink, or a token copy has no receipt. The registry rejects a `SelfCastCostPaid` whose group or
option is not declared on the same face. Offspring (CR 702.175) is one optional, single-option
group (the default `min: 0, max: 1`) with `kind: Offspring`, linked to a self-entry `CreateTokenCopies` with a 1/1 copy exception
(Intrepid Rabbit):

```ron
cast_cost_groups: [(
  group_id: "offspring",
  presentation: OracleLines([1]),
  options: [Mana(option_id: "offspring", presentation: OracleLines([1]), kind: Offspring, cost: "{1}")],
)],
triggered_abilities: [(
  ability_id: "offspring",
  presentation: OracleLines([1]),
  trigger: WhenSelfEntersBattlefield,
  intervening_if: Some(SelfCastCostPaid((group_id: "offspring", option_id: "offspring"))),
  effect: [CreateTokenCopies(count: 1, source: Source, copy_exception: Some((power: 1, toughness: 1)))],
)],
```

Gift (CR 702.174) is one optional, single-option group whose option is `Gift`: announcing it
names one current opponent, which the cast receipt keeps (a copy of the spell keeps the promise
and the player). `GiveGift(gift: ...)` gives that player the gift: `Card` (draw a card), `Food`,
`Treasure`, `TappedFish`, `Octopus` or `ExtraTurn`. An unpromised gift, or a chosen player who has
left the game, gets nothing. The registry admits exactly two shapes. An instant or sorcery has
`GiveGift` as its first spell effect, or as the first `Perform` step of its `spell_program`, because
the gift comes before every other effect (CR 702.174j). A permanent gives it from a trigger that is exactly "When this enters, if its gift
cost was paid" with no other effect. "If the gift was promised" in the rest of the text is the
ordinary cast-cost link: `CastCost` amounts, `ConditionalCastCost` (with `expected_selected: false`
for "wasn't promised"), `cast_cost_expansion` for a broader promised target (CR 702.174m), and
`SelfCastCostPaid` on the permanent's other enters triggers (Blooming Blast, Scrapshooter):

```ron
cast_cost_groups: [(
  group_id: "gift",
  presentation: OracleLines([1]),
  options: [Gift(option_id: "gift", presentation: OracleLines([1]))],
)],
spell_effect: [
  GiveGift(gift: Treasure),
  DamageTarget(amount: 2, target: (kind: Creature)),
  DamagePlayer(
    amount: CastCost(cast_cost: (group_id: "gift", option_id: "gift"), when_true: 3, otherwise: 0),
    who: ControllerOfTargetGroup(group_index: 0),
  ),
],
targeting: Some((groups: [(min: 1, max: 1, effect_indices: [1])])),
```

Primitives this family uses that other cards can share:

- `GainPlayerHexproofThisTurn` and `ProhibitSpellCastsThisTurn((players: All))` for "you gain
  hexproof" and "players can't cast spells" until the turn ends (Dawn's Truce, Bilbo's Gambit).
- `TargetPlayerSacrifices(..., restriction: GreatestPower)` (Consumed by Greed).
- `DamageAll(amount: 2, and_target: Some((amount: 1, target: (kind: AnyTarget))))` adds damage to
  one target in the same event (Wildfire Howl). A creature that is both the target and part of the
  sweep is dealt the sum.
- `ChooseHandCards(action: Exile, ..., cast_permission: Some((mana: AnyType, cast_cost: ...)))` lets
  the controller cast the exiled card for as long as it remains exiled, optionally only when a cast
  cost was paid (Cruelclaw's Heist).
- `ChooseHandCards(..., chooser: Controller, visibility: PublicReveal, reveals: Some(...))` is "target
  player reveals N cards from their hand. You choose one of them": the player picks which N cards to
  reveal, and you choose only among those (Klaw, Sonic Subjugator). Effect lists only, not Programs.
- `AttachedModifier(..., remove_keywords: [Flying])` for "loses flying" (Starforged Sword). A later
  effect can still grant the keyword.
- In a Program, a spell's `MoveGraveyardCards` to the battlefield binds the returned permanent.
  `CreateTokenCopies(source: PreviousEffectObject(matching: ...))` can copy it (Coiling Rebirth).
- `MoveGraveyardCards(destination: Battlefield(), attached_to: Some((kind: Creature, controller:
  You)), ...)` returns an Aura or Equipment attached to a creature chosen as it enters. The creature
  is not a target. An Aura with no legal creature stays in the graveyard; an Equipment enters
  unattached (One Last Job).
- `MoveGraveyardCards(destination: Battlefield(), entry_modifiers: [...], modified_cards: Some(...))`
  changes only the returned cards that match (Brilliance Unleashed: "Otherwise, return it to the
  battlefield and it's a 3/3 Robot artifact creature with flying"). For "it's a [creature type]
  artifact creature", pair `AddTypes` for the card types with `SetCreatureTypes`, since the new
  creature type replaces the old ones (CR 205.1b). Entry modifiers apply as the card enters, so they
  don't fit "it becomes ..." (CR 611.2e).
- `ExchangeControl(targets: ...)` with one group of exactly two targets exchanges control of them
  permanently, or does nothing if either is illegal or one player controls both (Shifting Grift).
- `PlayerGainsControl(player: ..., permanents: ...)` gives your target permanents to another player
  permanently. `player: Target((kind: OpponentPlayer))` is "target opponent gains control of ..."
  and puts the player's target group first (Coveted Falcon). `player: AnotherPlayerOfYourChoice` is
  "choose another player. That player gains control of ...": the player is chosen on resolution and
  has no target group (Discerning Financier).
- `ApplyPermanentModifier(modifier: SetColors([White]), ...)` replaces every color; `[]` makes the
  permanent colorless (Metamorphic Blast).
- `CopyTargetSpellOrAbility(spell_filter: ...)` copies a targeted spell, activated ability or
  triggered ability, and its controller may choose new targets for the copy; `spell_filter` limits
  only spells. `ChangeTargetOfSpellOrAbility` targets a spell or ability with a single target and
  makes the controller choose a different legal one if there is one (Return the Favor).
- `CopyTargetSpell(copy_exception: Some((..)))` is "copy target spell, except ..." or "the copy gains
  ...", with the record described under [becoming a copy](#becoming-a-copy). A permanent spell's copy
  keeps the changes as a token, and so do copies of it (CR 707.9a). "You may choose new targets" needs
  nothing. "This spell can't be copied" is the static `SpellCannotBeCopied`; the spell stays a legal
  target (Choreographed Sparks).
- `CreateRepeatingDelayedTrigger(damaged_player: Some(TargetedPlayer(..)), ...)` watches combat damage
  to the targeted player only; the trigger itself keeps `damaged_player: AnyPlayer` (Great Train
  Heist). With `duration: UntilEndOfYourNextTurn` it lasts past this turn, and its trigger may be
  `WheneverPlayerCastsSpell(caster: Controller)` (Season of the Bold).
- `Scry(who: TargetedPlayer(..), count: 3)` has the target scry its own library (Bumi, King of Three
  Trials). `CreatureDeathsUnderControlThisTurn(players: Controller)` counts creatures by who
  controlled them last (Season of Loss).
- `PermanentsLeftBattlefieldThisTurn(controllers: Controller, filter: (permanent_type: Some(Creature)))`
  counts "each creature that left the battlefield under your control this turn", whatever zone it went
  to, as it last existed there (Kutzil's Flanker). With `min: Some(1)` it is "if a creature left ...".
  "Exile target player's graveyard" is `ExileGraveyards(players: TargetedPlayer(..))` (Stone of Erech).
- A Program's one-card `SearchLibrary` may end in `Hand` or `Graveyard`. In a modal object with one
  Program mode every mode needs one, so `PutPermanentFromHand` and `GrantKeywordsAllPermanents` are
  Program leaves too (Lively Dirge, Smuggler's Surprise). Each mode reads only its own targets.
- "Search for X. If [condition], instead search for Y" is a Program `If(condition, yes, no)` with a
  complete `SearchLibrary` in each branch (Demonic Counsel). Only one runs, so there is one search
  and one shuffle, and each keeps its own filter, bounds and `reveal`.
- In a Program, `DestroyAll` binds the cards it destroyed, and `ChooseCard(source:
  CardResultCohort(players: Controller), ...)` returns one that was put into your graveyard
  (Starfall Invocation).

The same ledger records the distinct colors of mana the spell actually spent (CR 601.2h).
`Count(ManaColorsSpentToCast)` reads that receipt wherever the cast is in scope: the object's own
`EntersWithCounters(affected: Self_)` (sunburst, converge "enters with": Pentad Prism, Rancorous
Archaic), the resolving spell's own effects (Together as One), and the abilities of the permanent
that spell became, keyed by that incarnation. It reads zero for a free cast, an uncast copy
(CR 707.10) and a permanent that was never that cast. Costs, statics and another object's entry
replacement have no cast in scope and are rejected. A spell-cast trigger reads the triggering
spell's colors with `Count(TriggeringSpellManaColorsSpent)` (Magmablood Archaic), captured as it
triggers, so it still counts a spell that is countered first; any other ability rejects it:

```ron
trigger: WheneverPlayerCastsSpell(filter: (card_type: Some(InstantOrSorcery))),
effect: [PumpAll(filter: (controller: YouControl), power: 0, toughness: 0, scale: Some((
  basis: Amount(Count(TriggeringSpellManaColorsSpent)), power_per_unit: 1, toughness_per_unit: 0,
)))],
```

"That creature enters with X additional counters on it" is
`TriggeringSpellEntersWithCounters(counter: PlusOnePlusOne, count: ...)` in the same kind of trigger
(Wildgrowth Archaic). It follows that exact spell: a countered spell loses the counters, a copy never
gets them, and each such effect is its own placement for counter replacements.

"Target ... with mana value less than or equal to the number of ..." is `max_mana_value_count` on a
target's `ObjectFilter` or `GraveyardFilter`. It is counted when the target is chosen and again on
resolution, also after the source has left. It takes a public count, such as the permanent cards in
your graveyard (Squirming Emergence), or on an ability `ManaColorsSpentToCast` (Sundering Archaic). A
spell's own targets reject the mana counts, because they are chosen before mana is paid. An Aura's
enchant restriction and filters that aren't targets reject every such limit.

`Count(ManaSpentToCast)` is the amount of mana spent on the same cast, with the same scope. "If it
wasn't cast or no mana was spent to cast it" is a quantity of at most zero (Freestrider Commando).
Mana paid to plot or foretell the card was not spent to cast it; mana paid for a tax on a free cast
was. Entry counters that depend on a condition use a conditional amount, and `also` adds further
kinds of counter to the same replacement, each kind once (Dust Animus):

```ron
EntersWithCounters(
  counter: PlusOnePlusOne,
  amount: Conditional(condition: Quantity(count: ManaSpentToCast, max: Some(0)), when_true: 2, otherwise: 0),
)
```

Resolution-time branches use typed Program `Choose` steps, with each branch's `presentation`
mapped to the printed line. See [Finite authored programs](#finite-authored-programs).

If line 2 describes only the parent ability and would be misleading as the branch label, omit the
branch's `presentation`; it then uses its generated choice label.

### Bind "when you do" to a performed action

Use a spell- or ability-owned `CardProgram` when a reflexive trigger depends on an action this
resolution just took (CR 603.12, 603.7d-e). Bind the action's typed receipt and pass that named slot to
`CreateReflexiveTrigger(when: Some(Performed))`; do not use an ambient previous-effect lookup. The
receipt's own type says what was done, so one gate serves every receipt-bearing action:

- `PutCounters(counter, count, Source)` binds one optional `CounterPlacementReceipt` (`0..1`); it is
  performed when at least one counter was placed (Earthbender Ascension).
- `Sacrifice(Source)` binds a `CardResultCohort` with action `Sacrifice`; it is performed when the
  source was sacrificed (Lavabrink Floodgates).
- `Mill` binds a `CardResultCohort` with action `Mill`; it is performed only when every requested
  card was milled. A mill from a short library moves what it can but was not done (CR 609.3;
  Wick's Patrol, Yathan Roadwatcher).
- `CreateTokens` binds a `CreatedTokenBatch`; it is performed when at least one token was created,
  so a replacement that creates none means it was not done (Faebloom Trick).
- `Discard(who: Controller)` binds a `DiscardResult`; it is performed when at least one card was
  discarded, including one a replacement put into a hidden zone (CR 701.9c; The Ancient One). Use
  `Exact(1)`, `OptionalExact`, `UpTo` or `AnyNumber`: the receipt does not record how far a
  mandatory discard of several cards fell short, so those are rejected.

"When you discard a nonland card this way" after an unrestricted discard uses
`when: Some(DiscardedCard(card_type: Nonland))` on the same bound discard (Glacial Dragonhunt, Fiery
Encore). It needs at least one discarded card of that type; a card put into a hidden zone unrevealed
has no type and never matches. Don't filter the discard instead: the player may discard a land.
Use a filtered `DiscardCard` cost only where the printed discard is itself restricted (Hypothesizzle).

The reflexive child's amounts read a card receipt with `CardResultFilter` source `PerformedAction`,
as a total count or a `CardResultCharacteristicSum`. A discard and a mill supply mana value, a
sacrifice supplies power and toughness as the permanent last existed (CR 608.2h). The engine keeps
the receipt with the ability, so it reads the same action after its source leaves, and so does a
copy. The filter must match the bound receipt, and the source is rejected everywhere else, including
in abilities the child creates and in divided damage:

```ron
effect: [MillTargetPlayer(
  count: Count(CardResultCharacteristicSum(
    filter: (source: PerformedAction, action: Discard, players: Controller),
    characteristic: ManaValue,
  )),
  target: (kind: AnyPlayer),
)],
```

The producer must be a direct, input-free `Perform` in the same block; resultless siblings may
intervene, and joined `Choose` outputs or other result types are rejected. Adding another action
requires its runtime receipt to report completion. The reflexive child uses ordinary reflexive
validation, shared with the resultless form, so it may carry `targeting` (chosen as the trigger is
put on the stack, CR 603.3d) and an `intervening_if`, but not a defending-player reference. `ProgramInputCount` keeps its existing direct-consumer restriction, and implicit
card-result amounts still require a typed input.

A counter receipt follows the named slot across intervening instructions, identifies the exact source
object generation, and records the actual committed delta (`count`, `before`, and `after`), including
replacement-expanded placements. A completed placement with no counters has a typed empty result
and creates no reflexive trigger.

```ron
program: Some((body: (steps: [
  (id: "place_quest", bind: ["placed"], kind: Perform(
    PutCounters(counter: Quest, count: 1, subject: Source),
  )),
  (id: "create_counter_reflexive", input: Some("placed"), kind: Perform(
    CreateReflexiveTrigger(
      when: Some(Performed),
      ability: (
        ability_id: "reflexive_01",
        presentation: OracleLines([2]),
        intervening_if: Some(Quantity(count: SourceCounterCount(counter: Quest), min: Some(4))),
        effect: [GainLife(amount: 1)],
      ),
    ),
  )),
], yields: []), target_bindings: [])),
```

`Earthbender Ascension` uses this profile for its landfall ability. Omit `when` for a reflexive
trigger created unconditionally by a successful paid branch. Put an `intervening_if` condition on
the nested ability only for an actual CR 603.4 clause; the engine checks it both before staging the
reflexive trigger and again when that trigger resolves.

## 6. Add a generic primitive or keyword

Only add vocabulary after confirming existing data cannot express the behavior.

The following list examples describe existing `spell_effect` syntax. Within a supported
`spell_program`, use explicit `Perform` instructions and typed bindings as described in
[the current program subset](#finite-authored-programs); do not insert `DrawDiscard`
as a program leaf.

Use `Discard(quantity: Exact(2))` for a fixed untargeted discard and
`Discard(quantity: All)` for an entire hand, as on Stoke Genius. Whole-hand discard selects
the complete hand automatically while preserving discard replacements and madness. Follow it
with `Draw(count: 2)` for a mandatory discard-then-draw sequence, including an empty hand.

Use `Discard(quantity: UnlessOne(count: 2, filter: (card_type: Some(Creature))))`
after `Draw(count: 3)` for Winternight Stories. The same shape with `Artifact` expresses
Thirst for Knowledge. The count must be at least two and the printed-card filter must be valid.
The player selects either one matching card or the ordinary count, clamped to the remaining
hand. This uses the private hand picker and discard continuation, not `ChooseResolutionBranch`.
The one-card alternative is a resolution-time cost (CR 118.12a); Library of Leng cannot replace
it, while madness still applies. The ordinary discard instruction retains effect replacements.

Use a direct Program `Perform(LookChooseToHand(count: 2, filter: None, min: 1, max: 1,
reveal: false, bottom_order: Chosen))` for Sleight of Hand's mandatory private selection.
Flow State uses a `ProgramIf` to select the exact two-card or one-card pick after checking the
controller's graveyard for both card types at resolution. The Program-only shape and its limits
are specified above. These cards are put into hand, not drawn; the owner orders any multi-card
remainder. Existing effect-list callers retain filtered, revealed, optional, and random-bottom
forms, which are not admitted as Program leaves.

1. Name two real cards or two mechanics supported by the proposed shape.
2. Put the variant in the appropriate `tricerules-card-model/src/primitives/` module.
3. Add registry validation for authoring constraints and reject ambiguous or invalid shapes.
4. Implement behavior in the matching engine domain rather than a card-specific dispatch path.
5. Add focused primitive/registry coverage plus happy and illegal scenarios for real card consumers.

Keywords carry their CR citation and behavior in the appropriate engine subsystem. Battlefield
keywords already cross the wire as strings; do not add protobuf solely to publish a new keyword.
Append a new `Keyword` variant at the end of the enum (keyword-counter choice IDs follow its
declaration order). Two exhaustive matches then make you classify it: `permanent_presentation_rank`
decides whether and where a permanent publishes it, and combat's `keyword_permits_block` decides,
for the attacker's copy and the blocker's copy separately, whether it restricts a block (Flying,
Intimidate and Fear restrict who may block their holder; Shadow restricts both sides, so a creature
with shadow also can't block one without it; count rules such as Menace live in the block graph
instead). Also decide `can_be_keyword_counter` from the CR 122.1b list.
Power/toughness counters other than +1/+1 and -1/-1 are one kind, `PowerToughness((power: X,
toughness: Y))` (CR 122.1a): Lightning Serpent's +1/+0 is `(power: 1, toughness: 0)` and Wall of
Roots' -0/-1 is `(power: 0, toughness: -1)`. Every such counter applies in layer 7c. Loading rejects
0/0, mixed signs and the two canonical kinds, which stay `PlusOnePlusOne`/`MinusOneMinusOne`
because only they annihilate (CR 122.3). Filters, costs and placements need nothing else.
If a primitive changes protocol, relay, or UI contracts for a separate reason, follow the full
cross-component workflow and rules interaction checklist.

Attachment-scoped combat rules belong in the typed `restriction` field of `AttachedModifier`, so
they share validation, legality, and public rules annotations with self- and creature-scope
restrictions. Pacifism and Meltstrider's Resolve are representative forms:

```ron
AttachedModifier(restriction: (cant_attack: true, cant_block: true))
AttachedModifier(delta_toughness: 2, restriction: (maximum_blockers: Some(1)))
```

Do not put combat restrictions on a conditioned `AttachedModifier`; conditions there are limited
to characteristic modifiers. Add a separate typed restriction primitive if a future mechanic
needs a conditional combat rule.

The same value carries combat *requirements* (CR 508.1d, 509.1c): `must_attack` ("attacks each
combat if able"), `must_block` ("blocks each combat if able") and `must_be_blocked` ("must be
blocked if able"). Author printed requirements as statics, never as face fields, so ability loss
and copy effects treat them like every other ability. Crazed Goblin and Fear of Being Hunted:

```ron
SelfCombatRestriction(restriction: (must_attack: true))
SelfCombatRestriction(restriction: (must_be_blocked: true))
```

Attack and block declarations must obey the maximum number of requirements possible without
disobeying a restriction or paying a cost; the engine's declaration solvers count blocker and
attacker requirements together. `must_be_blocked_by_all` lists the creatures that must each block this
one: "all creatures able to block this creature do so" (Lure) is `[(kind: Creature)]`, and Marble
Priest's Walls are `[(kind: Creature, required_subtypes: ["Wall"])]`.

## 7. Keep card behavior data-driven

Do not add card-specific Rust resolution handlers. Describe behavior with supported
`spell_effect`, `modal_spell`, or typed `spell_program` data and widen an engine primitive when a
second real card or mechanic needs it. The legacy `custom_effect` field remains parseable only so
registry validation can name the unsupported key; any non-empty value rejects that card before
registry admission.

## 8. Author supported cards directly

The checked-in RON files are the source of truth. Fetch the pinned Oracle bulk input when needed with
`scripts/fetch-scryfall-bulk.ps1`; its adjacent metadata sidecar binds the exact download and SHA.
Author a complete definition directly in `data/`, using supported typed primitives and stable card,
face, ability, mode, and choice IDs. Do not add card-specific Rust handlers or a rules-text parser.
If a card requires unsupported mechanics or composition, record a scoped blocker rather than
admitting a partial definition.

### Check the direct-RON presentation

From the repository root, use the offline authoring CLI:

```powershell
./scripts/card-author.ps1 presentation-audit --input oracle-cards.jsonl.gz --card Forest
./scripts/card-author.ps1 presentation-audit --input oracle-cards.jsonl.gz --check
```

Inspection prints normalized numbered Oracle lines, fingerprints, node mappings, intentional
exceptions, and unresolved fallback nodes. Suggestions are advisory; the command never changes
mappings. Review the exact Oracle record and current rulings before accepting a mapping.

`scripts/update-card-data.ps1 -Mode Check` runs the [identity check](#card-identity-check) and verifies
source metadata and SHA, presentation audit, fingerprints and fragment offsets, and the card checklist without
changing tracked files. Presentation exceptions need a specific reason. Do not use `Fallback`
to avoid checking line numbers; it is an explicit presentation choice, not a TODO marker. When
a node changes, update or remove its exception and rerun the check.

Client resolution remains all-or-fallback. The `cockatrice.ruled.presentation` logging category
reports missing cards or faces, absent or invalid fingerprints, hash mismatches, and invalid line
selections. Display text never determines legality.

### Scaffold source-backed authoring

When a scaffold helps with clerical fields, select one exact whole-card name or a file of exact
names from the same SHA-verified Oracle input. An Oracle ID works in place of a name, and is the
only way to select a card that shares its name or card ID with another:

```powershell
./scripts/card-author.ps1 scaffold --name "Black Lotus" --input oracle-cards.jsonl.gz
./scripts/card-author.ps1 scaffold --name 62411ced-843e-4b63-bdf6-dafb2ac27047 # Fast // Furious
./scripts/card-author.ps1 scaffold --names selected-cards.txt --input oracle-cards.jsonl.gz --out build/scaffolds
```

Without `--out`, the command prints a JSON bundle. With `--out`, it writes a manifest and
deterministic `*.ron.scaffold` files. It refuses output under `data/` and refuses to overwrite
existing files. Reprints collapse by Oracle ID; unknown, ambiguous, colliding, unsupported-layout,
and already-implemented selections are reported separately. A draft carries the `oracle_id` pin only
when another game record shares the card's name or card ID. Use `--inspect-existing` to report an
implemented match without emitting a replacement.

Scaffolds carry source identity, faces, printed characteristics, normalized numbered Oracle
lines, candidate ability and choice IDs, presentation prompts, and a research checklist. They
leave all mechanics unresolved. Never type or edit a printed field: name, layout, mana cost, types,
power, toughness, loyalty, defense and color indicator come from the pinned file through `scaffold`
or `clone`, and the [identity check](#card-identity-check) rejects a different value. Confirm the
mechanics and IDs, remove both unresolved sentinels only
after the complete definition and presentation have been reviewed, then save the authored file as
`.ron` under `data/`. A scaffold is never evidence that the card is implemented.

### Card identity check

```powershell
./scripts/card-author.ps1 identity
```

The check compares every card file under `data/` with its record in the pinned Scryfall file: name,
card ID, layout, face count, and for each face the name, mana cost, supertypes, types, power,
toughness, loyalty, defense and color indicator. It reads the files on disk, loads the source once,
prints every mismatch and exits nonzero on any. Card data Check runs it first. No card is exempt:

- A card with no source record, or with several records of the same name and no `oracle_id`, is a
  mismatch.
- A source value without a number (`*`, `1+*`, `X`) needs the authored field to be absent. Power and
  toughness also need a characteristic-defining ability on that face.
- Token templates are not cards and have no pinned record. The check does not cover them.

It checks printed fields only. It says nothing about whether the abilities are right: the author and
an independent reviewer must still check Oracle text and current rulings against actual-card tests.

Keep incomplete drafts outside `data/`. To promote one, save the reviewed RON under `data/`, preserve
stable IDs, refresh and inspect source fingerprints and `CARDS.md`, add the applicable tests, then run
the applicable final card-data gate. Refresh changes metadata and the checklist only; it never
rewrites card RON.

### Preflight and blocker lane

Before authoring, verify the exact Oracle identity, all faces and clauses, costs, targets, choices,
tokens, presentation, and required tests. A recognized phrase or parsed effect is not proof that a
complete card is supported. Prefer existing typed primitives and complete-card semantic evidence.
When required behavior is missing, record a scoped engine blocker and keep the card out of the
registry until its full behavior is supported.

## 9. Track partial implementations

Record a genuine implementation gap as one `card_id<TAB>note` row in
[`partial-cards.tsv`](partial-cards.tsv). Do not put `partial`, checklist metadata, or other tracking
fields in rules RON; the runtime registry must not load project-management state.

Presentation `Fallback` is not automatically a partial implementation. Conversely, accurate
presentation metadata does not make missing mechanics complete.

## 10. Verify and review

Follow the [execution path](../../../docs/AUTHORING-WORKFLOW.md) for preparation, frozen semantic
review and delivery. Commands, worker settings, metadata Refresh/Check and final affected-side
gates are owned by [AGENT-VERIFICATION.md](../../../docs/AGENT-VERIFICATION.md).
Use focused red/green checks during iteration and the applicable final gate on stable reviewed content;
reuse valid evidence. Reusing mechanics does not waive actual-card semantics or applicable acceptance.

### Reusable semantic evidence

Keep four contracts separate: primitive behavior, composition (for example, an ETB draw or a
selected modal effect), each card's reviewed semantic mapping, and unusual interaction regressions.
Registry shape checks alone do not execute effects; successful command admission alone does not
prove resolution. New successful generic conformance cases need no baseline entry. Unclassified
fixture gaps, execution failures and changes to existing reviewed baseline rows still fail.

Reusing mechanics does not require a new bespoke scenario function for every card. For the same
tested pattern with different parameters, add a
[card row](../../tricerules-core/tests/card_rows/README.md) with independent expected values; it
runs without compiling anything. Its README says when a card needs Rust instead, and which checks
already run for every card and must not be repeated. Reuse existing primitive and unchanged interaction regressions rather
than duplicating their full test matrix. For new combinations or meaningful differences, add focused
coverage of the affected behavior; a dedicated scenario is needed only where the shared fixture
cannot prove it. A new card must still execute with all relevant clauses asserted: copying a RON
definition or passing registry-shape checks alone does not satisfy this requirement.

This reduces repeated test authoring, not the required verification gates. Keep focused red/green
checks, independent semantic review, applicable illegal-path coverage and the final affected-side
gate. Do not remove existing regression coverage without naming the test that still covers the
behavior, and do not manufacture a generic test abstraction for
hypothetical future cards.

Use [`scenario/helpers/semantic.rs`](../../tricerules-core/tests/scenario/helpers/semantic.rs)
for deterministic main-phase setup, accepted commands, explicit object assertions, and bounded
completion. `complete` counts individual commands, including priority passes and supplied choice
answers. It consults the engine's blocking-choice state as well as the stack and pending cast.
Supply explicit, reviewed choice commands through its callback; it never guesses an answer.
Its result proves only completion. Check the expected state before reporting semantic evidence.
`exercise_draw` demonstrates that sequence for its registered consumers.

- **Exercised:** every listed card ran accepted commands, finished all relevant choices/effects,
  and passed independent state expectations. Require `require_exercised()` for each required case.
- **N/A:** name the inapplicable surface and reason (untargeted draw has no target-selection case).
  This does not count as exercised behavior. Cast timing/payment can still have illegal cases.
- **Fixture-blocked:** record the missing choice fixture or exhausted command bound. Do not skip
  the row, count it as support, or alter the conformance baseline to make the test pass.
  Rejected commands and incorrect assertions are failures, not fixture limitations.

A parameterized happy/illegal scenario satisfies a card's evidence only when that card actually
executes, all relevant clauses are asserted, and its inputs and expectations were independently
reviewed against its complete definition, Oracle, and rulings. Do not derive expected recipients,
counts, modes, or effects from the production recipe or registry. Capturing pre-command object IDs
and library order is fixture input, not deriving the expected mechanic. The registry
[`FaceExpectation`](../tests/common/mod.rs) checks reviewed face constants; effect mappings remain
explicit assertions beside it. Neither helper replaces complete-definition review.

Add a dedicated interaction scenario for new timing, replacement, trigger ordering, stale identity,
control/ownership, target revalidation, visibility, or resumable-choice behavior that the shared
fixture does not prove. Preserve existing unusual regressions. Internal state assertions do not
prove public offers or privacy; test those surfaces separately. Do not manufacture behavioral
tests for generated metadata, clerical edits, or illegal targeting of an untargeted effect.

### Offline authoring workbench

Use `scripts/card-author.ps1` for discovery and clerical preparation. It reads current RON through
the runtime validator, builds structural search features in memory, and searches the local pinned
Oracle bulk when requested. There is no hand-maintained feature catalogue to update. Output is
readable JSON with paths, structural features and source text when loaded. Scores are advisory; they do not prove complete support or replace rulings.

```powershell
# Structural analogues for an implemented card (actual effect/target/cost trees).
./scripts/card-author.ps1 search --like divination --limit 5
# Search typed vocabulary, or rank implemented cards against an exact local Oracle name.
./scripts/card-author.ps1 search --query "Destroy Creature" --limit 5
./scripts/card-author.ps1 search --name "Exact New Card Name" --limit 5

# Copy a reviewed analogue into a NEW directory outside embedded data/.
./scripts/card-author.ps1 clone --from divination --name "Exact New Card Name" --out build/new-card-draft
```

`--name` takes an Oracle ID here too, as do the lines of the `prepare` names file. Clone updates
identity, including the `oracle_id` pin where one is needed, and printed characteristics from the SHA-verified local source, preserves
the analogue's typed mechanics, and emits `.draft.ron`, `source.json` and `differences.json`. The
report includes source-field differences and the copied-file hash. No semantic expectations or approval are copied. Both unresolved sentinels prevent
normal validation until the author finishes mechanics and presentation. Review self-references,
costs, targets and all changed clauses; inherited presentation mappings may be wrong for the new
Oracle lines. Never interpret copying as approval. Output collisions and embedded-data destinations
are rejected. Clone supports every single-face card; use scaffold for multi-face layouts. A printed
value such as `*` is left out with a comment, because an ability has to define it.
Search itself includes multi-face definitions. `--bulk` selects a different already-local snapshot;
it must have matching adjacent metadata and does not download or update anything.

#### Reusable rows and draft execution

The checked-in [`authoring_rows.json`](../../tricerules-core/tests/scenario/authoring_rows.json)
demonstrates independently specified spell/ETB/modal draw and single-target destruction families.
Mana arrays are `[W,U,B,R,G,C]`. Draw rows assert exact hands/libraries, source destination and
generation, recipient, selected mode and Food count. Destruction rows prove illegal-target rejection
without state change, the chosen opposing object's destruction, unaffected bystanders and physical
identity. These families cover only their named behavior. Add a dedicated scenario for other clauses,
choices, unusual timing or interactions; do not broaden an assertion-free generic command DSL.

For a new card, edit its draft outside `data/`, resolve both sentinels, and write a batch JSON file:

```json
{
  "drafts": ["new_card.draft.ron"],
  "rows": [
    {"family":"draw", "card":"new_card", "mana":[0,1,0,0,0,2],
     "surface":"spell", "recipient":0, "count":2, "food":0}
  ]
}
```

Draft paths resolve relative to that JSON file. Expectations must be authored from reviewed source
semantics, never inferred from the draft. Then run:

```powershell
./scripts/test-card-drafts.ps1 -BatchPath build/new-card-draft/batch.json
```

This builds the optional authoring harness once and reads fresh draft RON and row JSON on each run.
Editing those external files does not recompile embedded card data. Each draft must have an executed
row; empty batches, malformed schemas, unresolved drafts and duplicate IDs fail. The explicit
authoring constructor uses the same engine/registry validators, without changing the global registry
or any production startup path. The harness does not prove client presentation or Oracle correctness.
New token definitions and replacements for already-implemented IDs are outside this initial overlay
path; use normal authoring/testing for those cases.

After review, promote the finished RON, add independently reviewed card rows (or dedicated
scenarios), and run preparation plus the applicable embedded Rust/CardData
final gate. A draft-only pass never substitutes for that gate or independent semantic review.

#### Small research queue

Save completed research notes with the actual source/rulings, analogue and fixture dependencies:

```powershell
./scripts/card-author.ps1 queue-save --name "Exact New Card Name" --note "Copy from X; differences Y; remaining checks Z" --depends build/new-card-draft/source.json --depends path/to/rulings.txt --depends path/to/analogue.ron --depends path/to/fixture.rs --out build/new-card-queue.json
./scripts/card-author.ps1 queue-check --entry build/new-card-queue.json
```

Entries fingerprint those inputs plus engine/schema/helper sources, Cargo.lock and local bulk
metadata. Directory dependencies include membership, so additions/deletions also invalidate them.
Missing inputs are stale. Unrelated commits and unrelated card additions do not invalidate research
merely by changing HEAD. Include every additional source/token/fixture dependency actually used.
`fresh: true` means only that recorded inputs match; it is not implementation readiness or semantic
approval. Recheck corpus membership, ownership and unrecorded assumptions before selecting a batch.
Keep just a few compatible prepared candidates; do not turn queue upkeep into a per-card gate.

For prepared multi-card packets, early structural readiness, expanded semantic row families,
frozen review bundles and phase timing, see [BATCH-WORKBENCH.md](BATCH-WORKBENCH.md).

Workbench wrappers honor ambient Cargo jobs and Rust test threads. Existing required gates remain
unchanged. Source availability, narrower clone/family support or a stale queue never authorize
guessing missing mechanics, broadening admissions or waiving verification.

### Batch evidence and review discipline

#### Short path for reuse-only batches

Use the [routine reuse-first execution path](../../../docs/AUTHORING-WORKFLOW.md#routine-cards-reuse-first).
Routine batches need no separate issue, narrative dossier, optional index upkeep or pre-review
generated packet. Do not add a tracking file per card. Successful new conformance cases require no manual baseline rows. Investigate exceptions rather than accepting them.

For pure reuse, unchanged protocol, client presentation and interaction paths need no repeated
GUI demonstration solely because a new card was added. Trace those surfaces and state N/A with a
reason; new or changed visible behavior still requires its relevant acceptance evidence. Never
claim that generic conformance, copied RON or a successful metadata refresh proves card semantics.

If source access fails with a sandbox socket denial, use the host's supported permission path for
the same narrow read. Distinguish that from a real HTTP response. Do not spend repeated research
attempts treating a local network restriction as a missing mechanic or external service outage.

Missing generator recognition is not a runtime blocker. Classify ready cards, unassessed cards,
generator limitations and genuine runtime blockers separately. Routine selection may be tracked
by the single active batch and generated audit without an issue. Deferred blockers require explicit
issues with per-identity evidence; keep one primary owner and link capability dependencies.
Update partially delivered issue
bodies, not only comments; retain useful research while removing obsolete parser deliverables.
Do not build recipes that admit no complete cards merely because an old issue asks for them.
Campaign instructions set batch-size targets; reduce scope for semantic risk. Before editing a
routine batch, state a short semantic preflight in the task: selected Oracle identities and complete
readiness, source/rulings reviewed, reused primitives and important semantic distinctions, tests
that distinguish plausible wrong implementations, and exclusions. This replaces a mandatory routine
issue, not source research or complete-card review. No separate plan file or approval is required.
Use decision-complete issues when work needs design decisions (new primitives, complex/ambiguous
compositions or cross-component changes) and for deferred blockers. Reuse existing inventories;
do not create retrospective issues for completed routine batches. Capability links and historical
delivered-card mentions are not duplicate ownership. Lack of an issue is not proof of blockage.

Card registry tests share five explicit Cargo suites under `tests/suites/`:
`deck_registry`, `generated_registry`, `batch_registry`, `mechanic_registry`, and
`standard_registry`. Add a new test source to exactly one suite with a `#[path]` module;
the suite-membership regression rejects omitted or duplicated sources. Keep card assertions
in their existing source modules rather than adding another executable per card.
Load shared helpers once in the suite harness; cases import `crate::common` rather than
declaring `mod common` repeatedly inside the same executable.
For example, run one exact registry regression with
`cargo test -p tricerules-cards --test deck_registry deck_coverage_mimic_vat::mimic_vat_typed_copy_batch_checks_consumer_input_and_result_type -- --exact`.
Review must confirm the cases exercise the named cards and clauses.

Use the current campaign model/effort policy for implementation and independent review. Run formatting and focused lint before freezing the patch.
Resolve blocking defects and missing required evidence before the final gate. Optional polish
may be deferred without another review cycle. Changes after a passing gate require affected
reverification; avoid optional changes after that gate. Reuse unchanged passing evidence.
Use focused/package checks during iteration, then the applicable final gate on stable content.
Do not routinely run the full suite before review and again inside the final gate. Broaden testing
early only when failures, changed contracts or concrete unresolved risks justify it. Keep all
required final checks; a later delivery request alone does not invalidate passing evidence.

The root owns all command execution that can write artifacts, including tests, builds, Cargo,
formatting, verification, generators and metadata checks. Independent reviewers
inspect the frozen patch and existing evidence using the [reviewer contract](../../../docs/CARD-REVIEW.md).
They request missing commands from the root rather than rerunning gates themselves. Independence
means independent semantic judgment; it does not require duplicate test execution.

Request follow-up review when a fix changes mechanics, targets, costs, choices, identity, timing,
visibility, or semantic assertions needed to close a required evidence gap, or otherwise invalidates
the prior verdict. Supply the exact delta and preserve prior review artifacts. The follow-up reviews
that delta and affected interactions, not the entire batch by default.

Do not routinely request follow-up review for a successful planned final gate, formatting,
clerical corrections, or evidence wording narrowed to match already-reviewed tests. The root
checks those changes and runs any affected validation. A wording change that hides missing required
behavior is not clerical: fix the evidence gap and seek material-delta review. Defer optional
assertions or polish rather than creating another edit/review/gate cycle; if an optional change is
made, assess its actual semantic impact and reverify accordingly. These rules do not waive required
coverage or permit delivery with outstanding correctness defects.

Extend shared semantic fixtures incrementally for repeated setup and assertions demonstrated by
the selected batch. Preserve independent expectations, actual-card execution, applicable illegal
paths and dedicated interaction regressions. Extend the card-row steps only when several cards need
the same new one. Never derive expected behavior from production RON. Keep routine authoring separate from new engine primitives.

### Completion checklist

- [ ] Exact Oracle data and `rulings_uri` were fetched; relevant official CR text was verified.
- [ ] The lowest complete implementation tier was used.
- [ ] Whole-card, face, ability, mode, and choice identities are correct and stable.
- [ ] Printed fields came from `scaffold` or `clone` and the identity check passes.
- [ ] Mechanics are typed and engine-authoritative; no legality is encoded in presentation.
- [ ] Every ability and choice-bearing child has stable identity and presentation.
- [ ] Every `OracleLines` mapping matches the correct face's normalized current lines.
- [ ] Every non-obvious `Fallback` has a deliberate reason.
- [ ] New token/state-marker displays have the correct exact identity and external database entry; any hands-on acceptance is recorded separately.
- [ ] Target prompts contain only short, effect-specific click guidance.
- [ ] RON contains no copied Oracle display prose or freeform choice labels.
- [ ] The actual card executes in card rows or scenarios with independent expectations for every relevant clause, applicable illegal paths and prompt/choice behavior; unchanged primitive regressions are reused.
- [ ] Any optional index entry relied on was checked against current evidence and corrected or qualified if stale. No new entry, hit/miss report or unrelated catalogue upkeep is required for routine authoring.
- [ ] Genuine deferrals are recorded in `partial-cards.tsv`, not runtime RON.
- [ ] `CARDS.md`, generator checks, Rust gates, and `git diff --check` pass as applicable.
- [ ] The final report includes the governed MTG concepts and compliance or deferral note.

### Token copy sources

`CreateTokenCopies(count: 1, source: Chosen((kind: Creature, controller: You)))`
uses one chosen permanent target (Cackling Counterpart). `source: Source` is untargeted
and requires a battlefield ability source (Colorstorm Stallion). It uses the current
source generation or its last battlefield copy values after departure. Populate uses
the same owned snapshot and token-entry pipeline with a resolution-time choice.
`source: TriggerObject` is also untargeted; Mirrorworks uses the exact permanent observed by its
entry trigger, including that generation's last-known copy values if it has left the battlefield.
Actual Transform and ModalDfc sources produce tokens owning both faces and retaining
the active face. Copy provenance cannot turn a single-faced Clone into a double-faced
object. New copy-with-modification effects still require explicit implementation.
"Sacrifice it at the beginning of the next end step" is `sacrifice_timing: Some(NextEndStep)` (The
Fire Crystal). "Target player creates" is `who: TargetedPlayer(...)` with a `Chosen` source; the
player's target group comes first (Echocasting Symposium).

"Create a tapped and attacking token that's a copy of it" is `tapped_and_attacking: true` on a copy
of the `PreviousEffectObject` an ability Program chose (Calamity, Galloping Inferno). Its controller
chooses the player, planeswalker or battle each token attacks, as `CreateAttackingTokens` does (CR
508.4). A token with nobody to attack, or that isn't a creature, enters tapped and never attacks
(CR 508.4a).
