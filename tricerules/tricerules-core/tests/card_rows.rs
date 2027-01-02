//! Card scenarios written as data. Every `card_rows/*.ron` file is a list of [`Row`]s, read when
//! the test runs, so adding or editing one compiles nothing. `card_rows/README.md` has the format.

#[path = "scenario/helpers.rs"]
mod helpers;

use helpers::*;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use tricerules_cards::{CastCostOptionDef, CounterKind, Keyword};
use tricerules_core::state::{BlockingChoice, TurnStep, Zone};
use tricerules_proto::ruled::v1::cast_cost_group_selection::SelectedObject;
use tricerules_proto::ruled::v1::cost_selection::Selection;
use tricerules_proto::ruled::v1::{
    AbilitySourceZone, CostChoiceZone, CostObjectRef, CostObjectRefs, CounterRemovalSelection,
    FaceUpProcedure, PaymentMana, PaymentSelection, TargetRefKind,
};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    name: String,
    #[serde(default = "default_seed")]
    seed: u64,
    #[serde(default)]
    setup: Vec<Setup>,
    play: Vec<Step>,
}

fn default_seed() -> u64 {
    1
}

/// Puts one card straight into a zone; nothing triggers. Later steps refer to it by `name`, which
/// defaults to the card ID.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Place {
    card: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    player: usize,
}

#[derive(Debug, Deserialize)]
enum Setup {
    Battlefield(Place),
    Hand(Place),
    Graveyard(Place),
    /// Face up, with nothing linked to it.
    Exile(Place),
    /// Goes on top, so the last one listed is the top card.
    LibraryTop(Place),
}

#[derive(Debug, Deserialize)]
enum Target {
    Object(String),
    Player(u32),
    /// The same in a later target group, counted from 0.
    Group(u32, Box<Target>),
    /// The same with this many of the counters being distributed (CR 601.2d).
    Counters(u32, Box<Target>),
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cast {
    card: String,
    #[serde(default)]
    player: usize,
    /// Added to the pool first. Defaults to the printed mana cost.
    #[serde(default)]
    mana: Option<String>,
    #[serde(default)]
    x: u32,
    /// Casts this face, counted from 0: 1 is the Omen or Adventure.
    #[serde(default)]
    face: usize,
    #[serde(default)]
    targets: Vec<Target>,
    #[serde(default)]
    modes: Vec<(u32, Vec<Target>)>,
    /// Chosen cast costs: the cost group, its option, and the objects that pay it, from any zone.
    #[serde(default)]
    costs: Vec<(u32, u32, Vec<String>)>,
    /// The hand cards that pay a printed "discard a card", in order.
    #[serde(default)]
    discard: Vec<String>,
    /// Permanents tapped for a waterbend cost. `mana` then pays exactly the rest.
    #[serde(default)]
    waterbend: Vec<String>,
    /// Promises the gift (cost group 0) to this player.
    #[serde(default)]
    gift: Option<u32>,
    /// Casts a disguise card face down. `mana` then defaults to `{3}`.
    #[serde(default)]
    face_down: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TurnFaceUp {
    card: String,
    #[serde(default)]
    player: usize,
    /// Pays exactly this for the disguise cost.
    mana: String,
    #[serde(default)]
    x: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Activate {
    source: String,
    #[serde(default)]
    player: usize,
    #[serde(default)]
    ability: u32,
    #[serde(default)]
    mana: String,
    #[serde(default)]
    targets: Vec<Target>,
    #[serde(default)]
    x: u32,
    /// Objects that pay a cost, each with that cost's position in the printed cost: a permanent,
    /// a discarded hand card or an exiled graveyard card. The source itself pays with its one
    /// kind of removable counter.
    #[serde(default)]
    costs: Vec<(u32, String)>,
    /// Creatures tapped together for the first printed cost (saddle, crew).
    #[serde(default)]
    tap: Vec<String>,
    /// The modes of a modal ability, each with its targets.
    #[serde(default)]
    modes: Vec<(u32, Vec<Target>)>,
    /// Which of a mana ability's offered outputs to take, in printed order (WUBRG for any color).
    #[serde(default)]
    mana_option: u32,
}

#[derive(Debug, Deserialize)]
enum Step {
    Cast(Cast),
    Activate(Activate),
    /// The special action that turns a face-down permanent face up for its disguise cost.
    TurnFaceUp(TurnFaceUp),
    PlayLand(String),
    /// Every player passes once: the top of the stack resolves, or the step ends.
    Pass,
    /// Passes until the stack is empty. Stops with an error at a choice the row does not answer.
    ResolveAll,
    /// Answers the pending choice with these objects.
    Choose(Vec<String>),
    ChoosePlayers(Vec<i32>),
    /// Answers "choose a card name".
    ChooseName(String),
    ChooseBranch(u32),
    Decline,
    /// Adds this mana for the deciding player, then pays the offered mana cost, or pays exactly
    /// this mana for an offered {X}.
    Pay(String),
    TriggerTargets(Vec<Target>),
    /// The modes chosen for a waiting triggered ability, each with its targets.
    TriggerModes(Vec<(u32, Vec<Target>)>),
    /// From the active player's main phase or beginning of combat, declares these attackers.
    Attack(Vec<String>),
    /// Declares `(attacker, blocker)` pairs; an empty list declares no blocks.
    Block(Vec<(String, String)>),
    /// Passes until this player's next such step, such as `(1, "Upkeep")`.
    AdvanceTo(i32, String),
    /// The step is illegal and changes nothing. Mana it names is added first.
    Rejected(Box<Step>),
    Expect(Vec<Expect>),
}

#[derive(Debug, Deserialize)]
enum Expect {
    InZone(String, String),
    Life(usize, i32),
    /// Cards that left this player's library since setup.
    LibraryLost(usize, usize),
    /// Change in this player's hand size since setup.
    HandChange(usize, i64),
    PowerToughness(String, u32, u32),
    Has(String, Keyword),
    Lacks(String, Keyword),
    Counters(String, CounterKind, u32),
    Tapped(String),
    Untapped(String),
    /// The Aura or Equipment, then the permanent it is attached to.
    Attached(String, String),
    /// The Aura, then the player it enchants.
    AttachedToPlayer(String, i32),
    Controller(String, i32),
    /// How many tokens with this token ID the player controls.
    Tokens(usize, String, usize),
    /// The player's whole mana pool, as `{G}{G}`; `{2}` is two colorless.
    Mana(usize, String),
    StackSize(usize),
}

struct Run {
    engine: GameEngine,
    names: BTreeMap<String, u32>,
    libraries: Vec<usize>,
    hands: Vec<usize>,
}

impl Run {
    fn new(row: &Row) -> Self {
        let mut run = Self {
            engine: engine_at_main1(
                row.seed,
                Some([deck_with("forest", &[]), deck_with("forest", &[])]),
            ),
            names: BTreeMap::new(),
            libraries: vec![],
            hands: vec![],
        };
        for setup in &row.setup {
            run.place(setup);
        }
        let players = &run.engine.state.players;
        run.libraries = players.iter().map(|p| p.library.len()).collect();
        run.hands = players.iter().map(|p| p.hand.len()).collect();
        run
    }

    fn place(&mut self, setup: &Setup) {
        type Inject = fn(&mut GameEngine, usize, &str) -> u32;
        let (place, inject): (_, Inject) = match setup {
            Setup::Battlefield(place) => (place, inject_permanent_on_battlefield),
            Setup::Hand(place) => (place, inject_card_into_hand),
            Setup::Graveyard(place) => (place, inject_graveyard_card),
            Setup::Exile(place) => (place, inject_exiled_card),
            Setup::LibraryTop(place) => (place, put_on_library_top),
        };
        assert!(
            tricerules_cards::registry::global()
                .get(&place.card)
                .is_some(),
            "unknown card {}",
            place.card
        );
        let object = inject(&mut self.engine, place.player, &place.card);
        let loyalty = tricerules_cards::registry::global()
            .get(&place.card)
            .and_then(|definition| definition.primary_face().loyalty);
        if let (Setup::Battlefield(_), Some(loyalty)) = (setup, loyalty) {
            let permanent = self.engine.state.objects.get_mut(&object).unwrap();
            permanent.set_counter(CounterKind::Loyalty, loyalty);
        }
        let name = place.name.as_ref().unwrap_or(&place.card);
        assert!(
            self.names.insert(name.clone(), object).is_none(),
            "two objects are named {name}"
        );
    }

    fn object(&self, name: &str) -> u32 {
        *self
            .names
            .get(name)
            .unwrap_or_else(|| panic!("no object is named {name}"))
    }

    fn objects(&self, names: &[String]) -> Vec<u32> {
        names.iter().map(|name| self.object(name)).collect()
    }

    fn target(&self, target: &Target) -> TargetRef {
        match target {
            Target::Object(name) => {
                let object = self.object(name);
                let mut target = target_object(object).remove(0);
                // As a client does; a group that takes cards from both zones tells them apart.
                let card_zone = match self.engine.state.objects[&object].zone {
                    Zone::Graveyard => Some(TargetRefKind::Graveyard),
                    Zone::Exile => Some(TargetRefKind::Exile),
                    _ => None,
                };
                if let Some(kind) = card_zone {
                    target.kind = kind as i32;
                    // A target bound to X names the exact card.
                    target.expected_zone_change_generation =
                        Some(self.reference(object).zone_change_generation);
                }
                target
            }
            Target::Player(player) => target_player(*player as i32).remove(0),
            Target::Group(group_index, inner) => TargetRef {
                group_index: *group_index,
                ..self.target(inner)
            },
            Target::Counters(counter_amount, inner) => {
                let target = self.target(inner);
                TargetRef {
                    counter_amount: *counter_amount,
                    kind: TargetRefKind::Permanent as i32,
                    expected_zone_change_generation: Some(
                        self.reference(target.object_id).zone_change_generation,
                    ),
                    ..target
                }
            }
        }
    }

    fn targets(&self, targets: &[Target]) -> Vec<TargetRef> {
        targets.iter().map(|target| self.target(target)).collect()
    }

    fn selected_modes(&self, modes: &[(u32, Vec<Target>)]) -> Vec<SelectedSpellMode> {
        // A modal activated ability names the exact permanent.
        let exact = |target: TargetRef| {
            let object = self.engine.state.objects.get(&target.object_id);
            let permanent = target.kind == TargetRefKind::Unspecified as i32
                && object.is_some_and(|object| object.zone == Zone::Battlefield);
            TargetRef {
                expected_zone_change_generation: permanent
                    .then(|| self.reference(target.object_id).zone_change_generation)
                    .or(target.expected_zone_change_generation),
                ..target
            }
        };
        let mode = |(mode_index, targets): &(u32, Vec<Target>)| SelectedSpellMode {
            mode_index: *mode_index,
            targets: self.targets(targets).into_iter().map(exact).collect(),
        };
        modes.iter().map(mode).collect()
    }

    fn reference(&self, object_id: u32) -> CostObjectRef {
        let generations = &self.engine.state.zone_change_generation;
        CostObjectRef {
            object_id,
            zone_change_generation: generations.get(&object_id).copied().unwrap_or(0),
        }
    }

    /// Each option takes its objects in the field its kind and their zone call for.
    fn cast_costs(
        &self,
        spell: u32,
        costs: &[(u32, u32, Vec<String>)],
    ) -> Vec<CastCostGroupSelection> {
        let state = &self.engine.state;
        let card = tricerules_cards::registry::global()
            .get(&state.objects[&spell].card_id)
            .unwrap();
        costs
            .iter()
            .map(|(group_index, option_index, paid)| {
                let mut selection = CastCostGroupSelection {
                    group_index: *group_index,
                    option_index: *option_index,
                    ..Default::default()
                };
                let objects: Vec<_> = self
                    .objects(paid)
                    .into_iter()
                    .map(|id| self.reference(id))
                    .collect();
                let Some(first) = objects.first().copied() else {
                    return selection;
                };
                let option = card
                    .primary_face()
                    .cast_cost_groups
                    .get(*group_index as usize)
                    .and_then(|group| group.options.get(*option_index as usize));
                let object = &state.objects[&first.object_id];
                match object.zone {
                    Zone::Graveyard => {
                        selection.graveyard_objects = Some(CostObjectRefs { objects })
                    }
                    Zone::Exile => selection.exile_object = Some(first),
                    Zone::Hand => {
                        let hand = &state.players[state.player_idx(object.owner).unwrap()].hand;
                        let slot = hand.iter().position(|id| *id == first.object_id).unwrap();
                        selection.selected_object = Some(SelectedObject::HandIndex(slot as u32));
                    }
                    _ if matches!(
                        option,
                        Some(
                            CastCostOptionDef::Behold { .. }
                                | CastCostOptionDef::Blight { .. }
                                | CastCostOptionDef::BlightX { .. }
                                | CastCostOptionDef::ChooseObject { .. }
                        )
                    ) =>
                    {
                        selection.selected_object =
                            Some(SelectedObject::PermanentId(first.object_id));
                        selection.expected_zone_change_generation = first.zone_change_generation;
                    }
                    _ => selection.battlefield_objects = Some(CostObjectRefs { objects }),
                }
                selection
            })
            .collect()
    }

    /// Pays an ability's cost with this object in the field its zone calls for.
    fn ability_cost(
        &self,
        source: u32,
        counter_option: u32,
        cost_index: u32,
        object: u32,
    ) -> CostSelection {
        let state = &self.engine.state;
        let selection = match state.objects[&object].zone {
            Zone::Hand => {
                let owner = state.player_idx(state.objects[&object].owner).unwrap();
                let hand = &state.players[owner].hand;
                Selection::HandIndex(hand.iter().position(|id| *id == object).unwrap() as u32)
            }
            Zone::Graveyard => Selection::GraveyardObjects(CostObjectRefs {
                objects: vec![self.reference(object)],
            }),
            _ if object == source => Selection::CounterRemoval(CounterRemovalSelection {
                source: Some(self.reference(object)),
                option_id: counter_option,
            }),
            _ => return permanent_cost_selection(cost_index, object),
        };
        CostSelection {
            cost_index,
            selection: Some(selection),
        }
    }

    /// The player a pending choice waits for, or whoever has priority.
    fn actor(&self) -> i32 {
        let state = &self.engine.state;
        match state.blocking_choice() {
            Some(BlockingChoice::Resolution) => {
                state.pending_resolution.as_ref().unwrap().deciding_player
            }
            Some(BlockingChoice::TriggerTarget) => state.pending_triggers[0].controller,
            _ => state.priority_player_id(),
        }
    }

    /// The single command a step sends, after adding the mana it names.
    fn command(&mut self, step: &Step) -> (i32, RuledCommand) {
        match step {
            Step::Cast(cast) => {
                let object = self.object(&cast.card);
                let player = &self.engine.state.players[cast.player];
                let slot = player
                    .hand
                    .iter()
                    .position(|id| *id == object)
                    .unwrap_or_else(|| panic!("{} is not in hand", cast.card));
                let discards = cast.discard.iter().enumerate().map(|(index, name)| {
                    let card = self.object(name);
                    let slot = player.hand.iter().position(|id| *id == card);
                    CostSelection {
                        cost_index: index as u32,
                        selection: Some(Selection::HandIndex(
                            slot.expect("the discarded card is in hand") as u32,
                        )),
                    }
                });
                let discards: Vec<_> = discards.collect();
                let printed = || {
                    let card = &self.engine.state.objects[&object].card_id;
                    let card = tricerules_cards::registry::global().get(card).unwrap();
                    if cast.face_down {
                        "{3}".to_string()
                    } else {
                        card.faces[cast.face].mana_cost.to_string()
                    }
                };
                let mana = mana_from(&cast.mana.clone().unwrap_or_else(printed));
                let mut command = if cast.modes.is_empty() {
                    cast_spell_x(slot, self.targets(&cast.targets), cast.x)
                } else {
                    assert!(cast.targets.is_empty(), "modes carry the targets");
                    let modes = cast.modes.iter();
                    let mut modal =
                        cast_modal_spell(slot, modes.map(|(i, t)| (*i, self.targets(t))).collect());
                    if let Some(Cmd::CastSpell(spell)) = &mut modal.cmd {
                        spell.x_value = cast.x;
                    }
                    modal
                };
                if let Some(Cmd::CastSpell(spell)) = &mut command.cmd {
                    spell.face_index = cast.face as u32;
                    if cast.face_down {
                        spell.cast_method = CastMethod::Disguise as i32;
                    }
                    spell.cost_selections = discards;
                    spell.cast_cost_group_selections = self.cast_costs(object, &cast.costs);
                    let gift = cast.gift.map(|player| CastCostGroupSelection {
                        selected_object: Some(SelectedObject::PlayerId(player)),
                        ..Default::default()
                    });
                    spell.cast_cost_group_selections.extend(gift);
                    if !cast.waterbend.is_empty() {
                        let taps = self.objects(&cast.waterbend);
                        spell.payment = Some(PaymentSelection {
                            expected_state_revision: self.engine.state.command_index,
                            source: Some(self.reference(object)),
                            waterbend: taps.into_iter().map(|id| self.reference(id)).collect(),
                            mana: Some(PaymentMana {
                                w: mana.w,
                                u: mana.u,
                                b: mana.b,
                                r: mana.r,
                                g: mana.g,
                                c: mana.c,
                            }),
                            ..Default::default()
                        });
                    }
                }
                let player = player.id;
                give_mana(&mut self.engine, player, mana);
                (player, command)
            }
            Step::Activate(activate) => {
                let player = self.engine.state.players[activate.player].id;
                give_mana(&mut self.engine, player, mana_from(&activate.mana));
                let targets = self.targets(&activate.targets);
                let source = self.object(&activate.source);
                let ability_key = (u64::from(source) << 32) | u64::from(activate.ability);
                let offer = self
                    .engine
                    .initial_response_batch()
                    .legal_by_player
                    .get(&player)
                    .and_then(|legal| legal.cost_choices_by_ability.get(&ability_key))
                    .cloned()
                    .unwrap_or_default();
                let counter_option = offer
                    .choices
                    .iter()
                    .find_map(|choice| choice.counter_removal.as_ref()?.options.first())
                    .map_or(0, |option| option.option_id);
                let mut command =
                    activate_ability_for(&self.engine, source, activate.ability, targets);
                if let Some(Cmd::ActivateAbility(ability)) = &mut command.cmd {
                    ability.source_zone = match self.engine.state.objects[&source].zone {
                        Zone::Graveyard => AbilitySourceZone::Graveyard,
                        Zone::Hand => AbilitySourceZone::Hand,
                        _ => AbilitySourceZone::Battlefield,
                    } as i32;
                    ability.x_value = activate.x;
                    ability.mana_option_index = activate.mana_option;
                    ability.selected_modes = self.selected_modes(&activate.modes);
                    let costs = activate.costs.iter();
                    ability.cost_selections = costs
                        .map(|(index, name)| {
                            let object = self.object(name);
                            let either_zone = offer.choices.iter().any(|choice| {
                                choice.cost_index == *index
                                    && choice.zone() == CostChoiceZone::BattlefieldOrGraveyard
                            });
                            if either_zone {
                                return CostSelection {
                                    cost_index: *index,
                                    selection: Some(Selection::PublicObjects(CostObjectRefs {
                                        objects: vec![self.reference(object)],
                                    })),
                                };
                            }
                            self.ability_cost(source, counter_option, *index, object)
                        })
                        .collect();
                    if !activate.tap.is_empty() {
                        let objects = activate.tap.iter();
                        let objects = objects
                            .map(|name| self.reference(self.object(name)))
                            .collect();
                        ability.cost_selections.push(CostSelection {
                            cost_index: 0,
                            selection: Some(Selection::BattlefieldObjects(CostObjectRefs {
                                objects,
                            })),
                        });
                    }
                }
                (player, command)
            }
            Step::TurnFaceUp(turn) => {
                let player = self.engine.state.players[turn.player].id;
                let mana = mana_from(&turn.mana);
                let paid = PaymentMana {
                    w: mana.w,
                    u: mana.u,
                    b: mana.b,
                    r: mana.r,
                    g: mana.g,
                    c: mana.c,
                };
                give_mana(&mut self.engine, player, mana);
                let source = self.reference(self.object(&turn.card));
                let action = ExecutePermanentAction {
                    kind: PermanentActionKind::TurnFaceUp as i32,
                    object_id: source.object_id,
                    expected_zone_change_generation: source.zone_change_generation,
                    face_up_procedure: FaceUpProcedure::Disguise as i32,
                    x_value: turn.x,
                    payment: Some(PaymentSelection {
                        expected_state_revision: self.engine.state.command_index,
                        source: Some(source),
                        mana: Some(paid),
                        ..Default::default()
                    }),
                    ..Default::default()
                };
                let cmd = Some(Cmd::ExecutePermanentAction(action));
                (player, RuledCommand { cmd })
            }
            Step::PlayLand(name) => {
                let object = self.object(name);
                let player = self.actor();
                let index = self.engine.state.player_idx(player).unwrap();
                let hand = &self.engine.state.players[index].hand;
                let slot = hand.iter().position(|id| *id == object);
                (player, play_land(slot.expect("the land is in hand")))
            }
            Step::Choose(names) => (self.actor(), submit_resolution_choice(self.objects(names))),
            Step::ChoosePlayers(ids) => {
                // An Aura that enchants a player offers its players as ordinary candidates.
                let aura = self
                    .engine
                    .state
                    .pending_resolution
                    .as_ref()
                    .is_some_and(|choice| {
                        choice.presentation.choice_kind == ChoiceKind::AuraPlayer
                    });
                let command = if aura {
                    submit_resolution_choice(ids.iter().map(|id| *id as u32).collect())
                } else {
                    submit_resolution_player_choice(ids.clone())
                };
                (self.actor(), command)
            }
            Step::ChooseName(name) => (self.actor(), submit_card_name(name)),
            Step::ChooseBranch(index) => (self.actor(), select_resolution_branch(*index)),
            Step::Decline => (
                self.actor(),
                submit_resolution_decision(
                    tricerules_proto::ruled::v1::ResolutionChoiceDecision::Decline,
                ),
            ),
            Step::TriggerTargets(targets) => {
                (self.actor(), choose_trigger_targets(self.targets(targets)))
            }
            Step::TriggerModes(modes) => {
                let choice = ChooseTriggerTarget {
                    selected_modes: self.selected_modes(modes),
                    ..Default::default()
                };
                let cmd = Some(Cmd::ChooseTriggerTarget(choice));
                (self.actor(), RuledCommand { cmd })
            }
            Step::Attack(names) => (self.actor(), declare_attackers(self.objects(names))),
            Step::Block(pairs) => {
                let pair = |(attacker, blocker): &(String, String)| BlockPair {
                    attacker_id: self.object(attacker),
                    blocker_id: self.object(blocker),
                };
                let defender = 1 - self.engine.state.active_player_id();
                (defender, declare_blockers(pairs.iter().map(pair).collect()))
            }
            other => panic!("{other:?} is not one command"),
        }
    }

    /// A rejected attack leaves the declaration open for the next step.
    fn reach_attacks(&mut self) {
        match self.engine.state.turn_step {
            TurnStep::DeclareAttackers => {}
            // An added combat phase may follow another combat phase, with no main phase between.
            TurnStep::BeginCombat => pass_priority_round(&mut self.engine),
            _ => advance_main1_to_declare_attackers(&mut self.engine),
        }
    }

    /// A rejected block leaves the declaration open for the next step.
    fn reach_blocks(&mut self) {
        if self.engine.state.turn_step != TurnStep::DeclareBlockers {
            pass_priority_round(&mut self.engine);
        }
    }

    fn step(&mut self, step: &Step) {
        match step {
            Step::Pass => {
                pass_priority_round(&mut self.engine);
                answer_trigger_order_in_engine_order(&mut self.engine);
            }
            Step::ResolveAll => {
                for _ in 0..64 {
                    answer_simultaneous_entry_order_in_engine_order(&mut self.engine);
                    answer_trigger_order_in_engine_order(&mut self.engine);
                    if let Some(choice) = self.engine.state.blocking_choice() {
                        panic!("the row must answer a pending {choice:?} choice");
                    }
                    if self.engine.state.stack.is_empty() {
                        return;
                    }
                    pass_priority_round(&mut self.engine);
                }
                panic!("the stack did not empty");
            }
            Step::AdvanceTo(player, step) => {
                let start = (self.engine.state.turn_instance, self.engine.state.turn_step);
                for _ in 0..400 {
                    resolve_cleanup_discards_if_any(&mut self.engine);
                    let state = &self.engine.state;
                    if (state.turn_instance, state.turn_step) != start
                        && state.active_player_id() == *player
                        && format!("{:?}", state.turn_step) == *step
                    {
                        return;
                    }
                    assert!(
                        state.blocking_choice().is_none(),
                        "a choice is pending in {:?}",
                        state.turn_step
                    );
                    let priority = state.priority_player_id();
                    semantic::accepted(&mut self.engine, priority, &pass());
                }
                panic!("never reached {step} of player {player}");
            }
            Step::Pay(mana) => {
                let player = self.actor();
                let gift = mana_from(mana);
                let variable = self
                    .engine
                    .state
                    .pending_resolution
                    .as_ref()
                    .and_then(|pending| pending.continuation.mana_payment())
                    .is_some_and(|payment| payment.variable_mana_contribution);
                if variable {
                    let paid = PaymentMana {
                        w: gift.w,
                        u: gift.u,
                        b: gift.b,
                        r: gift.r,
                        g: gift.g,
                        c: gift.c,
                    };
                    give_mana(&mut self.engine, player, gift);
                    let answer = variable_resolution_payment(&self.engine, paid);
                    submit_mana_resolution(&mut self.engine, player, answer)
                        .expect("pay the chosen X");
                    return;
                }
                give_mana(&mut self.engine, player, gift);
                submit_mana_resolution_decision(
                    &mut self.engine,
                    player,
                    tricerules_proto::ruled::v1::ResolutionChoiceDecision::PayMana,
                )
                .expect("pay the offered cost");
            }
            Step::Rejected(inner) => {
                match **inner {
                    Step::Attack(_) => self.reach_attacks(),
                    Step::Block(_) => self.reach_blocks(),
                    _ => {}
                }
                let (player, command) = self.command(inner);
                reject_unchanged(&mut self.engine, player, &command);
                // The mana the illegal step named must not pay for a later one.
                for player in &mut self.engine.state.players {
                    player.mana_pool = Default::default();
                }
            }
            Step::Expect(expectations) => {
                for expectation in expectations {
                    self.check(expectation);
                }
            }
            Step::Attack(_) | Step::Block(_) => {
                if matches!(step, Step::Attack(_)) {
                    self.reach_attacks();
                } else {
                    self.reach_blocks();
                }
                let (player, command) = self.command(step);
                semantic::accepted(&mut self.engine, player, &command);
                answer_trigger_order_in_engine_order(&mut self.engine);
            }
            _ => {
                let (player, command) = self.command(step);
                semantic::accepted(&mut self.engine, player, &command);
                answer_trigger_order_in_engine_order(&mut self.engine);
            }
        }
    }

    fn check(&self, expectation: &Expect) {
        let state = &self.engine.state;
        let counters = |name: &String, kind| state.objects[&self.object(name)].counter_count(kind);
        match expectation {
            Expect::InZone(name, zone) => {
                let object = state.objects.get(&self.object(name));
                let actual = object.map(|object| format!("{:?}", object.zone));
                assert_eq!(actual.as_ref(), Some(zone), "zone of {name}");
            }
            Expect::Life(player, life) => {
                assert_eq!(
                    state.players[*player].life, *life,
                    "life of player {player}"
                );
            }
            Expect::LibraryLost(player, count) => assert_eq!(
                self.libraries[*player] - state.players[*player].library.len(),
                *count,
                "cards that left the library of player {player}"
            ),
            Expect::HandChange(player, change) => assert_eq!(
                state.players[*player].hand.len() as i64 - self.hands[*player] as i64,
                *change,
                "change in the hand of player {player}"
            ),
            Expect::PowerToughness(name, power, toughness) => {
                let object = self.object(name);
                assert_eq!(
                    (
                        self.engine.effective_power(object),
                        self.engine.effective_toughness(object)
                    ),
                    (Some(*power), Some(*toughness)),
                    "power and toughness of {name}"
                );
            }
            Expect::Has(name, keyword) => assert!(
                self.engine
                    .effective_has_keyword(self.object(name), *keyword),
                "{name} lacks {keyword:?}"
            ),
            Expect::Lacks(name, keyword) => assert!(
                !self
                    .engine
                    .effective_has_keyword(self.object(name), *keyword),
                "{name} has {keyword:?}"
            ),
            Expect::Counters(name, kind, count) => {
                assert_eq!(counters(name, *kind), *count, "{kind:?} counters on {name}");
            }
            Expect::Tapped(name) => assert!(state.objects[&self.object(name)].tapped, "{name}"),
            Expect::Untapped(name) => assert!(!state.objects[&self.object(name)].tapped, "{name}"),
            Expect::Attached(name, host) => assert_eq!(
                state.objects[&self.object(name)].attached_to,
                Some(AttachmentRecipient::Object(self.object(host))),
                "{name} is attached to {host}"
            ),
            Expect::AttachedToPlayer(name, player) => assert_eq!(
                state.objects[&self.object(name)].attached_to,
                Some(AttachmentRecipient::Player(*player)),
                "{name} enchants player {player}"
            ),
            Expect::Controller(name, player) => {
                let actual = state.objects[&self.object(name)].controller;
                assert_eq!(actual, *player, "controller of {name}");
            }
            Expect::Tokens(player, token, count) => assert_eq!(
                battlefield_token_oids(&self.engine, *player, token)
                    .iter()
                    .filter(|id| state.objects[id].is_token())
                    .count(),
                *count,
                "{token} tokens of player {player}"
            ),
            Expect::Mana(player, mana) => {
                let ManaGift { w, u, b, r, g, c } = mana_from(mana);
                let actual = player_mana(&self.engine, *player);
                assert_eq!(actual, (w, u, b, r, g, c), "mana of player {player}");
            }
            Expect::StackSize(size) => assert_eq!(state.stack.len(), *size, "stack size"),
        }
    }
}

/// Reads `{2}{G}`. Refuses symbols whose payment the row would have to choose.
fn mana_from(cost: &str) -> ManaGift {
    for symbol in cost.split_inclusive('}') {
        let inner = symbol.trim_start_matches('{').trim_end_matches('}');
        assert!(
            matches!(inner, "W" | "U" | "B" | "R" | "G" | "X") || inner.parse::<u32>().is_ok(),
            "write the mana for {cost} in the row"
        );
    }
    gift_for(cost)
}

fn run_row(row: &Row) -> Result<(), String> {
    if !row
        .play
        .iter()
        .any(|step| matches!(step, Step::Expect(list) if !list.is_empty()))
    {
        return Err("expects nothing".into());
    }
    let mut run = catch(|| Run::new(row)).map_err(|error| format!("setup: {error}"))?;
    for (index, step) in row.play.iter().enumerate() {
        catch(|| run.step(step)).map_err(|error| format!("step {}: {error}", index + 1))?;
    }
    let state = &run.engine.state;
    if !state.stack.is_empty() || state.blocking_choice().is_some() {
        return Err("ends with an unresolved stack or choice".into());
    }
    Ok(())
}

fn catch<T>(action: impl FnOnce() -> T) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(action)).map_err(|panic| {
        panic
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| panic.downcast_ref::<&str>().map(|text| text.to_string()))
            .unwrap_or_else(|| "panicked".into())
    })
}

fn row_files() -> Vec<PathBuf> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/card_rows");
    let mut files: Vec<PathBuf> = std::fs::read_dir(directory)
        .expect("card_rows directory")
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "ron"))
        .collect();
    files.sort();
    files
}

fn parse(text: &str) -> Vec<Row> {
    ron::Options::default()
        .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
        .with_default_extension(ron::extensions::Extensions::UNWRAP_VARIANT_NEWTYPES)
        .from_str(text)
        .unwrap_or_else(|error| panic!("{error}"))
}

/// `CARD_ROWS=text` runs only the rows whose file or name contains the text.
#[test]
fn card_rows() {
    let filter = std::env::var("CARD_ROWS").unwrap_or_default();
    let (mut names, mut failures, mut ran) = (BTreeSet::new(), vec![], 0);
    for path in row_files() {
        let file = path.file_name().unwrap().to_string_lossy().into_owned();
        let rows = match catch(|| parse(&std::fs::read_to_string(&path).unwrap())) {
            Ok(rows) => rows,
            Err(error) => {
                failures.push(format!("{file}: {error}"));
                continue;
            }
        };
        for row in rows {
            if !names.insert(row.name.clone()) {
                failures.push(format!("{file}: two rows are named {}", row.name));
            }
            if !file.contains(&filter) && !row.name.contains(&filter) {
                continue;
            }
            ran += 1;
            if let Err(error) = run_row(&row) {
                failures.push(format!("{file}: {}: {error}", row.name));
            }
        }
    }
    assert!(ran > 0, "no row matches {filter:?}");
    assert!(
        failures.is_empty(),
        "{} of {ran} rows failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

fn bolt(play: &str) -> Result<(), String> {
    let rows = parse(&format!(
        r#"[(name: "bolt", setup: [Hand(card: "lightning_bolt")], play: [{play}])]"#
    ));
    run_row(&rows[0])
}

#[test]
fn a_correct_row_passes() {
    bolt(
        r#"Cast(card: "lightning_bolt", targets: [Player(1)]), ResolveAll, Expect([Life(1, 17)])"#,
    )
    .unwrap();
}

#[test]
fn wrong_or_incomplete_rows_fail() {
    let cast = r#"Cast(card: "lightning_bolt", targets: [Player(1)])"#;
    for (play, message) in [
        (format!("{cast}, ResolveAll, Expect([Life(1, 18)])"), "life of player 1"),
        (format!("{cast}, Expect([Life(1, 20)])"), "unresolved stack"),
        (format!("{cast}, ResolveAll"), "expects nothing"),
        (format!("Rejected({cast}), Expect([Life(1, 20)])"), "step 1"),
        (
            r#"Cast(card: "lightning_bolt", mana: "{G}", targets: [Player(1)]), Expect([Life(1, 20)])"#.into(),
            "expected accepted command",
        ),
    ] {
        let error = bolt(&play).expect_err(&play);
        assert!(error.contains(message), "{play}: {error}");
    }
}
