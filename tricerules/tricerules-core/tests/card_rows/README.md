# Card rows

Each `.ron` file here is a list of short games. `tests/card_rows.rs` reads them when it runs, so
adding or editing a row compiles nothing.

```powershell
cd tricerules
cargo test -p tricerules-core --test card_rows
# Only rows whose file or name contains the text:
$env:CARD_ROWS = "soul manipulation"; cargo test -p tricerules-core --test card_rows card_rows
```

## When a card needs a row, and when it needs Rust

- **A row** is enough when every ability has a shape the engine already runs and tests: add one row
  per ability, choice or mode, with results worked out from the Oracle text.
- **A Rust scenario** in `tests/scenario/` is needed for a new ability shape, any engine change, a
  ruling or an interaction between cards that no test covers, or something a row cannot say: hidden
  information, prompts, undo and replay, or more than two players.

Do not write tests that repeat what already runs for every card. `tests/conformance.rs` plays every
card and activates every ability, and checks that each is rejected, with nothing changed, when it
has one mana too few. `card-author identity` compares every printed field. Rules that apply to all
cards (an only target that left, summoning sickness, another player's permanent) are tested once per
rule, not once per card. Do test the limits a card sets itself, such as "nonartifact creature".

## Format

```ron
[
  (
    name: "lightning bolt needs red mana and hits any target",
    setup: [Hand(card: "lightning_bolt"), Battlefield(card: "grizzly_bears", player: 1)],
    play: [
      Rejected(Cast(card: "lightning_bolt", mana: "{G}", targets: [Object("grizzly_bears")])),
      Cast(card: "lightning_bolt", targets: [Object("grizzly_bears")]),
      ResolveAll,
      Expect([InZone("grizzly_bears", "Graveyard"), Life(1, 20)]),
    ],
  ),
]
```

The game has two players, 0 and 1, and starts in player 0's first main phase with Forests in the
libraries and opening hands. `player` defaults to 0. Give two copies of a card different `name`s;
steps use the `name`, which defaults to the card ID. A name follows its card between zones.

- **Setup:** `Battlefield`, `Hand`, `Graveyard`, `Exile` (face up), `LibraryTop`. Nothing triggers, and permanents can
  attack and tap at once. Planeswalkers have their printed loyalty. To test an enters trigger, cast the card.
  Cast a permanent whose static ability counts things too: a placed one starts counting only once it has entered properly.
- **Play:** `Cast(card, player, mana, x, face, targets, modes, costs, discard, waterbend, gift, face_down)`, `Activate(source, player, ability, mana,
  targets, x, costs, tap, modes, mana_option)`, `TurnFaceUp(card, player, mana, x)`, `PlayLand`, `Pass`, `ResolveAll`, `Choose`, `ChoosePlayers`, `ChooseName`, `ChooseBranch`, `Decline`, `Pay`,
  `TriggerTargets`, `TriggerModes([(0, []), (1, [Player(1)])])`, `Attack`, `Block`, `AdvanceTo(player, "Upkeep")`, `Rejected(step)`, `Expect`.
  `Attack` is the active player's, from their main phase or beginning of combat: `AdvanceTo(1, "Main1")` lets player 1 attack.
  With no creature able to attack, combat is skipped, so `Rejected(Attack(..))` needs another creature that can.
  `Cast` adds the printed mana cost unless `mana` says otherwise. `face: 1` casts an Omen or Adventure face. Modes carry their own targets:
  `modes: [(0, [Player(1)]), (2, [])]`. `costs: [(0, 0, ["treasure"])]` chooses option 0 of cost
  group 0 (bargain, kicker) and pays it with those objects, which may be in any zone the cost names.
  `waterbend: ["ornithopter"]` taps those for a waterbend cost, and `mana` then pays exactly the rest. `gift: 1` promises the gift to player 1.
  `face_down: true` casts a disguise card face down for `{3}`, and `TurnFaceUp` later pays exactly
  `mana` for its disguise cost, with `x` for an {X} in it.
  On `Activate`, `costs: [(1, "grizzly_bears")]` pays the cost printed second with that permanent,
  or with that hand card (discard) or graveyard card (exile), and naming the source itself removes its counters;
  a source in a graveyard or hand uses its ability there (cycling). `tap: ["a", "b"]` taps those
  creatures together for the first printed cost (saddle, crew).
  `modes` chooses the modes of a modal activated ability, as on `Cast`.
  `mana_option: 3` takes the fourth output a mana ability offers: red, for "any color".
  `discard: ["shock"]` pays a printed "discard a card". `Pay("{1}")` adds that mana and pays the
  mana cost a resolving ability offers, after `ChooseBranch` where it asks first; for an offered {X} it pays exactly that much,
  `Pay("{0}")` for an X of 0.
- **Targets:** `Object("name")`, `Player(1)`, `Group(1, Object("name"))` for a second group, and
  `Counters(2, Object("name"))` for that many of the counters being distributed.
- **Expect:** `InZone`, `Life`, `LibraryLost`, `HandChange`, `PowerToughness`, `Has`, `Lacks`,
  `Counters`, `Tapped`, `Untapped`, `Attached`, `AttachedToPlayer`, `Controller`, `Tokens`, `Mana`,
  `StackSize`.

The types in `tests/card_rows.rs` are the full definition; a misspelled field is an error. A row
fails if it expects nothing, or ends with a spell or a choice still waiting.

Work the results out from the Oracle text and rulings, never from the card's RON. Check a new row by
making one expectation wrong once and watching it fail. Name the file after the mechanic or batch.
