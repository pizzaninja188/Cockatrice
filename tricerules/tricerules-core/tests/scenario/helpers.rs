//! Shared helpers for scenario tests.
// Each scenario crate uses only part of these.
#![allow(dead_code, unused_imports)]

use prost::Message;

#[path = "helpers/authoring_actions.rs"]
pub(crate) mod authoring_actions;
#[path = "helpers/authoring_fixture.rs"]
pub(crate) mod authoring_fixture;
#[path = "helpers/authoring_rows.rs"]
pub(crate) mod authoring_rows;
#[path = "helpers/common.rs"]
mod common;
pub(crate) use common::*;
#[path = "helpers/semantic.rs"]
pub(crate) mod semantic;

pub use tricerules_cards::primitives::HandCardAction;

/// The typed path a published `PresentationRef` names.
pub fn published_presentation_path(
    presentation: &tricerules_proto::ruled::v1::PresentationRef,
) -> tricerules_cards::PresentationPath {
    use tricerules_cards::PresentationPathKind as Kind;
    use tricerules_proto::ruled::v1::PresentationPathKind as Wire;
    tricerules_cards::PresentationPath::new(presentation.path.iter().map(|component| {
        let kind = match Wire::try_from(component.kind).expect("known presentation path kind") {
            Wire::Spell => Kind::Spell,
            Wire::Ability => Kind::Ability,
            Wire::Mode => Kind::Mode,
            Wire::CastCostGroup => Kind::CastCostGroup,
            Wire::CastCostOption => Kind::CastCostOption,
            Wire::ResolutionBranch => Kind::ResolutionBranch,
            Wire::SearchSlot => Kind::SearchSlot,
            Wire::ManaRestriction => Kind::ManaRestriction,
            other => panic!("the engine never publishes {other:?}"),
        };
        tricerules_cards::PresentationPathComponent::from_parts(kind, &component.id)
            .expect("published path components are stable ids")
    }))
}

/// Asserts that a published presentation names an authored node: its typed path is one the
/// authoring visitor (and so the presentation audit and its exception rows) yields for that face.
pub fn assert_authored_presentation_path(
    presentation: &tricerules_proto::ruled::v1::PresentationRef,
) {
    let path = published_presentation_path(presentation);
    let face = tricerules_cards::registry::global()
        .get(&presentation.card_id)
        .and_then(|card| {
            card.faces
                .iter()
                .find(|face| face.face_id.as_str() == presentation.face_id)
        })
        .expect("published presentation names an authored face");
    let authored = tricerules_cards::face_presentation_paths(face);
    assert!(
        authored.contains(&path),
        "{} / {} publishes {path}, which the audit does not name; authored paths: {}",
        presentation.card_id,
        presentation.face_id,
        authored
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    );
}

fn fixture_token_origin(card_id: &str) -> Option<tricerules_core::state::CopiableValues> {
    let registry = tricerules_cards::registry::global();
    if !registry.is_token(card_id) {
        return None;
    }
    let definition = registry.get(card_id).unwrap();
    Some(tricerules_core::state::CopiableValues {
        prototyped: false,
        source_card_id: card_id.into(),
        source_face_index: 0,
        face: definition.primary_face().clone(),
        room_faces: None,
        display_name: definition.name.clone(),
    })
}

use tricerules_cards::mana::{ColorPip, ManaCost, ManaSymbol};
pub(crate) use tricerules_core::state::{
    PendingLibraryLookStage, PendingLibraryPartitionKind, PendingLibraryPartitionStage,
    ResolutionContinuation,
};
pub(crate) use tricerules_core::{AttachmentRecipient, GameEngine};
use tricerules_proto::ruled::v1 as rv1;
pub(crate) use tricerules_proto::ruled::v1::ruled_command::Cmd;
pub(crate) use tricerules_proto::ruled::v1::ruled_event::Ev;
pub(crate) use tricerules_proto::ruled::v1::{
    ActivateAbility, AssignCombatDamage, AttackAssignment, BlockPair, CastCostGroupSelection,
    CastMethod, CastSource, CastSpell, ChoiceKind, ChooseTriggerTarget, CostSelection, DamagePair,
    DeclareAttackers, DeclareBlockers, DiscardToHandSize, ExecutePermanentAction, FaceUpProcedure,
    FlexPipPayment, LandSource, ManaSpendSelection, PassPriority, PermanentActionKind, PlayLand,
    PreviewDeclareAttackers, PreviewDeclareBlockers, PrimitiveYieldStructured,
    ResolutionChoiceDecision, ResolutionChoiceRequired, RuledCommand, RuledEventBatch,
    SelectedSpellMode, SubmitResolutionChoice, SubmitTriggerOrder, TargetRef, TargetRefKind,
    UndoManaAbility,
};

/// Fill an omitted choice ID from an already-assigned engine prompt for a scenario fixture.
///
/// Foreign-actor cases still carry the active ID so they exercise authorization after freshness
/// validation. Explicit nonzero IDs are preserved, and raw missing/stale-ID tests call the
/// engine's `apply_command` entrypoint directly.
fn stamp_scenario_choice_prompt_id(command: &mut RuledCommand, prompt_id: u64) {
    if prompt_id == 0 {
        return;
    }
    match command.cmd.as_mut() {
        Some(Cmd::SubmitResolutionChoice(answer)) if answer.resolution_prompt_id == 0 => {
            answer.resolution_prompt_id = prompt_id;
        }
        Some(Cmd::CanonicalGameplay(canonical)) => {
            let Ok(mut inner) = rv1::RuledCommand::decode(canonical.command.as_slice()) else {
                return;
            };
            let Some(Cmd::SubmitResolutionChoice(answer)) = inner.cmd.as_mut() else {
                return;
            };
            if answer.resolution_prompt_id == 0 {
                answer.resolution_prompt_id = prompt_id;
                canonical.command = inner.encode_to_vec();
            }
        }
        _ => {}
    }
}

/// Scenario-only adapter for pre-correlation positive-path fixtures.
///
/// It fills only a zero ID from an already-assigned pending offer. Ordinary land plays are never
/// rewritten; explicit stale/nonzero handles and raw missing-ID tests remain engine-authoritative.
pub(crate) trait ScenarioCommandExt {
    fn apply_scenario_command(
        &mut self,
        player: i32,
        command: &RuledCommand,
    ) -> Result<RuledEventBatch, tricerules_core::EngineError>;

    fn preview_payment_scenario(
        &self,
        player: i32,
        request: &rv1::PreviewPayment,
    ) -> rv1::PaymentPreview;
}

impl ScenarioCommandExt for GameEngine {
    fn apply_scenario_command(
        &mut self,
        player: i32,
        command: &RuledCommand,
    ) -> Result<RuledEventBatch, tricerules_core::EngineError> {
        let mut adapted = command.clone();
        let Some(pending) = self.state.pending_resolution.as_ref() else {
            return self.apply_command(player, &adapted);
        };
        let prompt_id = pending.resolution_prompt_id.get();
        if prompt_id != 0 {
            stamp_scenario_choice_prompt_id(&mut adapted, prompt_id);
        }
        if pending.deciding_player == player && prompt_id != 0 {
            if let Some(cmd) = adapted.cmd.as_mut() {
                match cmd {
                    Cmd::PlayLand(land)
                        if land.resolution_prompt_id == 0
                            && matches!(
                                &pending.continuation,
                                tricerules_core::state::ResolutionContinuation::SpecialCast {
                                    permission_scope: Some(
                                        tricerules_core::state::ExilePlayPermissionScope::PlayCard
                                    ),
                                    ..
                                }
                            ) =>
                    {
                        land.resolution_prompt_id = prompt_id;
                    }
                    _ => {}
                }
            }
        }
        self.apply_command(player, &adapted)
    }

    fn preview_payment_scenario(
        &self,
        player: i32,
        request: &rv1::PreviewPayment,
    ) -> rv1::PaymentPreview {
        let mut adapted = request.clone();
        if let Some(answer) = adapted.resolution_choice.as_mut() {
            if answer.resolution_prompt_id == 0 {
                if let Some(pending) = self.state.pending_resolution.as_ref() {
                    if pending.deciding_player == player && pending.resolution_prompt_id.get() != 0
                    {
                        answer.resolution_prompt_id = pending.resolution_prompt_id.get();
                    }
                }
            }
        }
        self.preview_payment(player, &adapted)
    }
}

pub(crate) fn pass() -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::PassPriority(PassPriority {})),
    }
}

fn exact_mana_from_cost(
    engine: &GameEngine,
    player: i32,
    cost: &ManaCost,
    extra_generic: u32,
) -> rv1::PaymentMana {
    fn add_color(payment: &mut rv1::PaymentMana, color: ColorPip) {
        match color {
            ColorPip::W => payment.w += 1,
            ColorPip::U => payment.u += 1,
            ColorPip::B => payment.b += 1,
            ColorPip::R => payment.r += 1,
            ColorPip::G => payment.g += 1,
        }
    }
    let pool = engine.state.players[engine.state.player_idx(player).unwrap()]
        .mana_pool
        .unrestricted();
    let mut payment = rv1::PaymentMana::default();
    let mut generic = extra_generic;
    for pip in &cost.pips {
        match pip {
            ManaSymbol::W => payment.w += 1,
            ManaSymbol::U => payment.u += 1,
            ManaSymbol::B => payment.b += 1,
            ManaSymbol::R => payment.r += 1,
            ManaSymbol::G => payment.g += 1,
            ManaSymbol::C => payment.c += 1,
            ManaSymbol::Generic(amount) | ManaSymbol::MonoHybrid(amount, _) => generic += *amount,
            ManaSymbol::Hybrid(color, _) | ManaSymbol::Phyrexian(color) => {
                add_color(&mut payment, *color)
            }
            ManaSymbol::HybridPhyrexian(_, _) => {
                panic!("hybrid Phyrexian payment needs an explicit announced branch and exact selection")
            }
            // {S} needs snow mana; scenarios that pay it stage snow mana as generic-like.
            ManaSymbol::X => {}
            ManaSymbol::S => generic += 1,
        }
    }
    let available = [
        pool.colorless.saturating_sub(payment.c),
        pool.white.saturating_sub(payment.w),
        pool.blue.saturating_sub(payment.u),
        pool.black.saturating_sub(payment.b),
        pool.red.saturating_sub(payment.r),
        pool.green.saturating_sub(payment.g),
    ];
    for (index, available) in available.into_iter().enumerate() {
        let amount = generic.min(available);
        generic -= amount;
        match index {
            0 => payment.c += amount,
            1 => payment.w += amount,
            2 => payment.u += amount,
            3 => payment.b += amount,
            4 => payment.r += amount,
            _ => payment.g += amount,
        }
    }
    payment
}

pub(crate) fn submit_mana_resolution(
    engine: &mut GameEngine,
    player: i32,
    mut answer: SubmitResolutionChoice,
) -> Result<RuledEventBatch, tricerules_core::EngineError> {
    if answer.decision == rv1::ResolutionChoiceDecision::PayMana as i32 && answer.payment.is_none()
    {
        let pending = engine
            .state
            .pending_resolution
            .as_ref()
            .expect("pending resolution payment");
        let pending_payment = pending
            .continuation
            .mana_payment()
            .expect("pending mana payment");
        let source_object_id = pending.presentation.source_object_id;
        answer.payment = Some(rv1::PaymentSelection {
            expected_state_revision: engine.state.command_index,
            source: Some(rv1::CostObjectRef {
                object_id: source_object_id,
                zone_change_generation: engine
                    .state
                    .zone_change_generation
                    .get(&source_object_id)
                    .copied()
                    .unwrap_or(0),
            }),
            mana: Some(exact_mana_from_cost(
                engine,
                player,
                &pending_payment.mana_cost,
                pending_payment.generic_mana_cost,
            )),
            ..Default::default()
        });
    }
    engine.apply_scenario_command(
        player,
        &RuledCommand {
            cmd: Some(Cmd::SubmitResolutionChoice(answer)),
        },
    )
}

pub(crate) fn submit_mana_resolution_decision(
    engine: &mut GameEngine,
    player: i32,
    decision: rv1::ResolutionChoiceDecision,
) -> Result<RuledEventBatch, tricerules_core::EngineError> {
    submit_mana_resolution(
        engine,
        player,
        SubmitResolutionChoice {
            resolution_prompt_id: 0,
            decision: decision as i32,
            ..Default::default()
        },
    )
}

/// Answers a payment whose amount the payer chooses: a Join Forces contribution or a cost of {X}.
pub(crate) fn variable_resolution_payment(
    engine: &GameEngine,
    mana: rv1::PaymentMana,
) -> SubmitResolutionChoice {
    let source_object_id = engine
        .state
        .pending_resolution
        .as_ref()
        .expect("a variable payment is pending")
        .presentation
        .source_object_id;
    SubmitResolutionChoice {
        decision: rv1::ResolutionChoiceDecision::PayMana as i32,
        payment: Some(rv1::PaymentSelection {
            expected_state_revision: engine.state.command_index,
            source: Some(rv1::CostObjectRef {
                object_id: source_object_id,
                zone_change_generation: engine
                    .state
                    .zone_change_generation
                    .get(&source_object_id)
                    .copied()
                    .unwrap_or(0),
            }),
            mana: Some(mana),
            ..Default::default()
        }),
        ..Default::default()
    }
}

pub(crate) fn submit_card_name(name: &str) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            chosen_card_name: name.into(),
            ..Default::default()
        })),
    }
}

pub(crate) fn preview_permanent_action_payment(
    engine: &GameEngine,
    player: i32,
    action: &mut ExecutePermanentAction,
) -> rv1::PaymentPreview {
    let mut preview = engine.preview_payment(
        player,
        &rv1::PreviewPayment {
            transaction_id: 1,
            revision: 1,
            execute_permanent_action: Some(action.clone()),
            ..Default::default()
        },
    );
    if preview.valid && !preview.complete {
        if let Ok(cost) = ManaCost::parse(&preview.remaining_cost) {
            if let Some(selection) = preview.selection.as_mut() {
                selection.mana = Some(exact_mana_from_cost(engine, player, &cost, 0));
            }
            action.payment = preview.selection.clone();
            preview = engine.preview_payment(
                player,
                &rv1::PreviewPayment {
                    transaction_id: 1,
                    revision: 2,
                    execute_permanent_action: Some(action.clone()),
                    ..Default::default()
                },
            );
        }
    }
    if preview.valid {
        action.restricted_mana = preview.restricted_mana.clone();
    }
    action.payment = preview.selection.clone().or_else(|| {
        Some(rv1::PaymentSelection {
            expected_state_revision: engine.state.command_index,
            source: Some(rv1::CostObjectRef {
                object_id: action.object_id,
                zone_change_generation: action.expected_zone_change_generation,
            }),
            mana: Some(Default::default()),
            ..Default::default()
        })
    });
    preview
}

pub(crate) fn execute_permanent_action_with_payment(
    engine: &mut GameEngine,
    player: i32,
    mut command: RuledCommand,
) -> Result<RuledEventBatch, tricerules_core::EngineError> {
    let Some(Cmd::ExecutePermanentAction(action)) = command.cmd.as_mut() else {
        panic!("expected permanent action command");
    };
    preview_permanent_action_payment(engine, player, action);
    engine.apply_scenario_command(player, &command)
}

pub(crate) fn cast_modal_spell(
    hand_card_index: usize,
    modes: Vec<(u32, Vec<TargetRef>)>,
) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Normal as i32,
            source: Some(hand_cast_source(hand_card_index)),
            selected_modes: modes
                .into_iter()
                .map(|(mode_index, targets)| SelectedSpellMode {
                    mode_index,
                    targets,
                })
                .collect(),
            ..Default::default()
        })),
    }
}

pub(crate) fn primitive_yield() -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::PrimitiveYieldStructured(PrimitiveYieldStructured {})),
    }
}

pub(crate) fn concede() -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::Concede(tricerules_proto::ruled::v1::Concede {})),
    }
}

pub(crate) fn discard_cleanup(hand_card_index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::DiscardToHandSize(DiscardToHandSize {
            hand_card_indices: vec![hand_card_index],
        })),
    }
}

pub(crate) fn discard_cleanup_batch(indices: Vec<u32>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::DiscardToHandSize(DiscardToHandSize {
            hand_card_indices: indices,
        })),
    }
}

/// After leaving the end step, the engine may stop in cleanup for 514.1 discards.
pub(crate) fn resolve_cleanup_discards_if_any(e: &mut GameEngine) {
    while e.state.turn_step == tricerules_core::TurnStep::Cleanup {
        let Some(cp) = e.state.cleanup_discard_player else {
            break;
        };
        let idx = e.state.player_idx(cp).expect("cleanup discard player");
        assert!(
            e.state.players[idx].hand.len() > 7,
            "cleanup without over-max hand"
        );
        let count = e.state.players[idx].hand.len() - 7;
        e.apply_scenario_command(cp, &discard_cleanup_batch((0..count as u32).collect()))
            .expect("discard during cleanup");
    }
}

pub(crate) fn play_land(hand_card_index: usize) -> RuledCommand {
    play_land_face(hand_card_index, 0)
}

pub(crate) fn play_land_face(hand_card_index: usize, face_index: usize) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::PlayLand(PlayLand {
            resolution_prompt_id: 0,
            source: Some(LandSource {
                location: Some(rv1::land_source::Location::HandIndex(
                    hand_card_index as u32,
                )),
                ..Default::default()
            }),
            face_index: face_index as u32,
        })),
    }
}

pub(crate) fn cast_spell(hand_card_index: usize, targets: Vec<TargetRef>) -> RuledCommand {
    cast_spell_x(hand_card_index, targets, 0)
}

pub(crate) fn cast_spell_with_costs(
    hand_card_index: usize,
    targets: Vec<TargetRef>,
    cost_selections: Vec<CostSelection>,
) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Normal as i32,
            source: Some(hand_cast_source(hand_card_index)),
            targets,
            cost_selections,
            ..Default::default()
        })),
    }
}

pub(crate) fn cast_spell_with_cast_cost_groups(
    hand_card_index: usize,
    targets: Vec<TargetRef>,
    cast_cost_group_selections: Vec<CastCostGroupSelection>,
) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Normal as i32,
            source: Some(hand_cast_source(hand_card_index)),
            targets,
            cast_cost_group_selections,
            ..Default::default()
        })),
    }
}

pub(crate) fn cast_spell_x(
    hand_card_index: usize,
    targets: Vec<TargetRef>,
    x_value: u32,
) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Normal as i32,
            source: Some(hand_cast_source(hand_card_index)),
            targets,
            x_value,
            ..Default::default()
        })),
    }
}

pub(crate) fn cast_spell_flex(
    hand_card_index: usize,
    targets: Vec<TargetRef>,
    flex_payments: Vec<FlexPipPayment>,
) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Normal as i32,
            source: Some(hand_cast_source(hand_card_index)),
            targets,
            x_value: 0,
            flex_payments,
            ..Default::default()
        })),
    }
}

/// Cast a specific face of a multi-face card (CR 709/712/715): split half / MDFC face index.
pub(crate) fn cast_spell_face(
    hand_card_index: usize,
    targets: Vec<TargetRef>,
    face_index: u32,
) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Normal as i32,
            source: Some(hand_cast_source(hand_card_index)),
            targets,
            face_index,
            ..Default::default()
        })),
    }
}

/// A bag of mana to drop straight into a player's pool for test setup. Mana production is now
/// engine-owned (CR 605 mana abilities); there is no client command to mint mana, so tests fund
/// the pool directly (mirroring `conformance.rs::grant_ample_mana`) rather than tapping lands.
#[derive(Clone, Copy, Default)]
pub(crate) struct ManaGift {
    pub(crate) w: u32,
    pub(crate) u: u32,
    pub(crate) b: u32,
    pub(crate) r: u32,
    pub(crate) g: u32,
    pub(crate) c: u32,
}

pub(crate) fn give_mana(e: &mut GameEngine, player: i32, m: ManaGift) {
    let idx = e.state.player_idx(player).expect("known player");
    let pool = &mut e.state.players[idx].mana_pool.ordinary_mut();
    pool.white += m.w;
    pool.blue += m.u;
    pool.black += m.b;
    pool.red += m.r;
    pool.green += m.g;
    pool.colorless += m.c;
}

pub(crate) fn activate_ability(
    permanent_id: u32,
    ability_index: u32,
    targets: Vec<TargetRef>,
) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: permanent_id,
            ability_index,
            targets,
            ..Default::default()
        })),
    }
}

pub(crate) fn activate_ability_for(
    engine: &GameEngine,
    permanent_id: u32,
    ability_index: u32,
    targets: Vec<TargetRef>,
) -> RuledCommand {
    let mut command = activate_ability(permanent_id, ability_index, targets);
    let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
        unreachable!()
    };
    ability.expected_zone_change_generation = engine
        .state
        .zone_change_generation
        .get(&permanent_id)
        .copied()
        .unwrap_or(0);
    command
}

pub(crate) fn apply_ability(
    engine: &mut GameEngine,
    player: i32,
    permanent_id: u32,
    ability_index: u32,
    targets: Vec<TargetRef>,
) -> Result<RuledEventBatch, tricerules_core::EngineError> {
    let command = activate_ability_for(engine, permanent_id, ability_index, targets);
    engine.apply_scenario_command(player, &command)
}

pub(crate) fn activate_ability_with_costs(
    permanent_id: u32,
    ability_index: u32,
    targets: Vec<TargetRef>,
    cost_selections: Vec<CostSelection>,
) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: permanent_id,
            ability_index,
            targets,
            cost_selections,
            ..Default::default()
        })),
    }
}

pub(crate) fn hand_cost_selection(cost_index: u32, hand_index: u32) -> CostSelection {
    CostSelection {
        cost_index,
        selection: Some(rv1::cost_selection::Selection::HandIndex(hand_index)),
    }
}

pub(crate) fn permanent_cost_selection(cost_index: u32, permanent_id: u32) -> CostSelection {
    CostSelection {
        cost_index,
        selection: Some(rv1::cost_selection::Selection::PermanentId(permanent_id)),
    }
}

pub(crate) fn undo_mana_ability() -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::UndoManaAbility(UndoManaAbility::default())),
    }
}

/// Place a card from `player`'s library directly onto the battlefield (untapped, not
/// summoning-sick unless `tapped`), returning its object id. Used to set up board states that
/// would otherwise take many turns of legal play to reach.
pub(crate) fn deploy_to_battlefield(
    e: &mut GameEngine,
    player: usize,
    card_id: &str,
    tapped: bool,
) -> u32 {
    let pos = e.state.players[player]
        .library
        .iter()
        .position(|oid| e.state.objects.get(oid).map(|o| o.card_id.as_str()) == Some(card_id))
        .unwrap_or_else(|| panic!("missing card {card_id} in P{player} library"));
    let oid = e.state.players[player]
        .library
        .remove(pos)
        .expect("index from position()");
    e.state.players[player].battlefield.push(oid);
    let obj = e.state.objects.get_mut(&oid).expect("object");
    obj.zone = tricerules_core::Zone::Battlefield;
    obj.tapped = tapped;
    obj.summoning_sick = false;
    e.initial_response_batch();
    oid
}

/// Player targets for `DamageTarget` spells use `TargetRef.object_id == player_id` (see engine).
pub(crate) fn target_player(pid: i32) -> Vec<TargetRef> {
    vec![TargetRef {
        counter_amount: 0,
        expected_zone_change_generation: None,
        object_id: pid as u32,
        damage_amount: 0,
        group_index: 0,
        kind: 0,
    }]
}

pub(crate) fn target_object(oid: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: oid,
        ..Default::default()
    }]
}

/// Player target with explicit damage allocation, for `DamageTargets` spells (Fireball, Fire).
pub(crate) fn target_player_damage(pid: i32, damage: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        counter_amount: 0,
        expected_zone_change_generation: None,
        object_id: pid as u32,
        damage_amount: damage,
        group_index: 0,
        kind: 0,
    }]
}

/// Multiple targets with explicit damage allocations for `DamageTargets`.
pub(crate) fn targets_with_damage(pairs: Vec<(u32, u32)>) -> Vec<TargetRef> {
    pairs
        .into_iter()
        .map(|(oid, dmg)| TargetRef {
            counter_amount: 0,
            expected_zone_change_generation: None,
            object_id: oid,
            damage_amount: dmg,
            group_index: 0,
            kind: 0,
        })
        .collect()
}

pub(crate) fn declare_attackers(creature_ids: Vec<u32>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::DeclareAttackers(DeclareAttackers {
            assignments: creature_ids
                .into_iter()
                .map(|attacker_object_id| AttackAssignment {
                    attacker_object_id,
                    ..Default::default()
                })
                .collect(),
        })),
    }
}

pub(crate) fn declare_blockers(block_pairs: Vec<BlockPair>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::DeclareBlockers(DeclareBlockers { block_pairs })),
    }
}

pub(crate) fn hand_index_for_card(e: &GameEngine, player: usize, card_id: &str) -> usize {
    e.state.players[player]
        .hand
        .iter()
        .enumerate()
        .find_map(|(i, oid)| {
            e.state
                .objects
                .get(oid)
                .filter(|o| o.card_id == card_id)
                .map(|_| i)
        })
        .unwrap_or_else(|| panic!("missing card {card_id} in hand"))
}

/// Remove a battlefield permanent the way the engine does, bumping its incarnation so a stale
/// object reference is genuinely detectable rather than silently still-alive.
pub(crate) fn move_permanent_to_graveyard(e: &mut GameEngine, player: usize, object: u32) {
    e.state.players[player]
        .battlefield
        .retain(|candidate| *candidate != object);
    e.state.players[player].graveyard.push(object);
    e.state.objects.get_mut(&object).expect("object").zone = tricerules_core::Zone::Graveyard;
    *e.state.zone_change_generation.entry(object).or_default() += 1;
}

pub(crate) fn count_card_id_in_graveyard(e: &GameEngine, player: usize, card_id: &str) -> usize {
    e.state.players[player]
        .graveyard
        .iter()
        .filter(|oid| e.state.objects.get(oid).map(|o| o.card_id.as_str()) == Some(card_id))
        .count()
}

/// Ensures `card_id` is in the player's hand — no-op if already there, otherwise moves it from library.
pub(crate) fn ensure_card_in_hand(e: &mut GameEngine, player: usize, card_id: &str) {
    let already_in_hand = e.state.players[player]
        .hand
        .iter()
        .any(|oid| e.state.objects.get(oid).map(|o| o.card_id.as_str()) == Some(card_id));
    if !already_in_hand {
        take_card_from_library_to_hand(e, player, card_id);
    }
}

pub(crate) fn take_card_from_library_to_hand(e: &mut GameEngine, player: usize, card_id: &str) {
    let pos = e.state.players[player]
        .library
        .iter()
        .position(|oid| e.state.objects.get(oid).map(|o| o.card_id.as_str()) == Some(card_id))
        .unwrap_or_else(|| panic!("missing card {card_id} in P{player} library"));
    let oid = e.state.players[player]
        .library
        .remove(pos)
        .expect("index from position()");
    e.state.players[player].hand.push(oid);
    e.state.objects.get_mut(&oid).expect("object").zone = tricerules_core::Zone::Hand;
}

pub(crate) fn battlefield_object_for_card(e: &GameEngine, player: usize, card_id: &str) -> u32 {
    e.state.players[player]
        .battlefield
        .iter()
        .copied()
        .find(|oid| {
            e.state
                .objects
                .get(oid)
                .map(|o| o.card_id == card_id)
                .unwrap_or(false)
        })
        .unwrap_or_else(|| panic!("missing card {card_id} on battlefield"))
}

pub(crate) fn end_active_turn(e: &mut GameEngine, player: i32) {
    e.apply_scenario_command(player, &primitive_yield())
        .expect("main1 to begin combat");
    e.apply_scenario_command(player, &primitive_yield())
        .expect("begin combat advance");
    // If eligible attackers exist, BeginCombat enters DeclareAttackers; skip them.
    if e.state.turn_step == tricerules_core::TurnStep::DeclareAttackers {
        e.apply_scenario_command(player, &primitive_yield())
            .expect("skip attackers to end combat");
    }
    e.apply_scenario_command(player, &primitive_yield())
        .expect("end combat to main2");
    e.apply_scenario_command(player, &primitive_yield())
        .expect("main2 to end step");
    e.apply_scenario_command(player, &primitive_yield())
        .expect("end step to cleanup or next upkeep");
    resolve_cleanup_discards_if_any(e);
}

pub(crate) fn priority_changes_in(
    batch: &tricerules_proto::ruled::v1::RuledEventBatch,
) -> Vec<i32> {
    batch
        .events
        .iter()
        .filter_map(|ev| match &ev.ev {
            Some(Ev::PriorityChanged(pc)) => Some(pc.player_id),
            _ => None,
        })
        .collect()
}

/// Answer an outstanding CR 603.3b ordering prompt by accepting the engine's own APNAP order.
///
/// Most scenarios don't care about trigger order — they just need the game to keep moving — so the
/// pass helpers call this first. Tests that *are* about ordering pick their own trigger instead and
/// never reach here. Returns whether any prompt was answered.
///
/// Loops because the prompt is per-pick, not per-block: answering one re-raises it for the rest
/// (until one is left, which the engine places itself). Stops at a parked target choice, since that
/// blocks the next pick and only the caller knows what to target.
pub(crate) fn answer_trigger_order_in_engine_order(e: &mut GameEngine) -> bool {
    let mut answered = false;
    while let Some(pending) = e.state.pending_trigger_order.as_ref() {
        if !e.state.pending_triggers.is_empty() {
            break;
        }
        let player = pending.deciding_player;
        let first = pending.candidates[0].object_id;
        e.apply_scenario_command(player, &submit_trigger_order(first))
            .expect("submit trigger order");
        answered = true;
    }
    answered
}

/// Answer simultaneous-entry timestamp choices in the engine's candidate order.
///
/// Most scenarios are about the entered permanents' effects, not CR 613.7m ordering, so shared
/// resolution helpers choose the presented order. Dedicated timestamp-order tests submit their
/// own order directly.
pub(crate) fn answer_simultaneous_entry_order_in_engine_order(
    e: &mut GameEngine,
) -> Vec<(i32, RuledCommand, RuledEventBatch)> {
    let mut answers = Vec::new();
    while let Some(pending) = e.state.pending_resolution.as_ref() {
        if pending.presentation.choice_kind != ChoiceKind::SimultaneousEntryOrder {
            break;
        }
        let player = pending.deciding_player;
        let command = submit_resolution_choice(pending.presentation.candidates.clone());
        let batch = e
            .apply_scenario_command(player, &command)
            .expect("submit simultaneous-entry timestamp order");
        answers.push((player, command, batch));
    }
    answers
}

pub(crate) fn submit_trigger_order(trigger_object_id: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitTriggerOrder(SubmitTriggerOrder {
            trigger_object_id,
        })),
    }
}

/// Whether a published group carries the engine's "all chosen targets share one key" relation,
/// the wire form of a "from a single graveyard" group.
pub(crate) fn all_equal_relation(group: &rv1::LegalTargetGroup) -> bool {
    group
        .relation
        .as_ref()
        .is_some_and(|relation| relation.mode == rv1::TargetRelationMode::AllEqual as i32)
}

pub(crate) fn pass_both_players(e: &mut GameEngine) {
    let _ = pass_both_players_with_batch(e);
}

/// Pass both players while retaining the most recently published batch for assertions that must
/// answer with the exact wire offer that was shown to the chooser.
pub(crate) fn pass_both_players_with_batch(e: &mut GameEngine) -> RuledEventBatch {
    // A pending ordering prompt blocks every command, `pass` included — clear it the boring way so
    // scenarios about something else don't have to know this mechanic exists.
    answer_simultaneous_entry_order_in_engine_order(e);
    answer_trigger_order_in_engine_order(e);
    let first = e.state.priority_player_id();
    let second = if first == e.state.players[0].id {
        e.state.players[1].id
    } else {
        e.state.players[0].id
    };
    e.apply_scenario_command(first, &pass())
        .expect("first player pass");
    let batch = e
        .apply_scenario_command(second, &pass())
        .expect("second player pass");
    let order_answers = answer_simultaneous_entry_order_in_engine_order(e);
    order_answers
        .last()
        .map(|(_, _, latest)| latest.clone())
        .unwrap_or(batch)
}

/// After each stack resolution the active player receives priority (CR-style);
/// repeat a full two-player pass cycle until the stack is empty.
pub(crate) fn resolve_entire_stack_two_player(e: &mut GameEngine) {
    loop {
        answer_simultaneous_entry_order_in_engine_order(e);
        answer_trigger_order_in_engine_order(e);
        if e.state.stack.is_empty() {
            break;
        }
        pass_both_players(e);
    }
}

pub(crate) fn answer_optional_triggered_ability_choice(
    e: &mut GameEngine,
    decision: rv1::ResolutionChoiceDecision,
) -> RuledEventBatch {
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("optional triggered ability is awaiting its resolution choice");
    assert!(matches!(
        &pending.continuation,
        ResolutionContinuation::OptionalTriggeredAbility { .. }
    ));
    assert_eq!(
        pending.presentation.choice_kind,
        ChoiceKind::ResolutionBranch
    );
    let deciding_player = pending.deciding_player;
    let command = RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            resolution_prompt_id: 0,
            decision: decision as i32,
            selected_branch_index: 0,
            ..Default::default()
        })),
    };
    e.apply_scenario_command(deciding_player, &command)
        .expect("answer optional triggered ability resolution choice")
}

pub(crate) fn hand_cast_source(hand_card_index: usize) -> CastSource {
    CastSource {
        expected_zone_change_generation: None,
        location: Some(rv1::cast_source::Location::HandIndex(
            hand_card_index as u32,
        )),
    }
}

pub(crate) fn graveyard_cast_source(object_id: u32, generation: u64) -> CastSource {
    CastSource {
        expected_zone_change_generation: Some(generation),
        location: Some(rv1::cast_source::Location::GraveyardObjectId(object_id)),
    }
}

pub(crate) fn exile_cast_source(object_id: u32, generation: u64) -> CastSource {
    CastSource {
        expected_zone_change_generation: Some(generation),
        location: Some(rv1::cast_source::Location::ExileObjectId(object_id)),
    }
}

pub(crate) fn advance_to_main1_from_game_start(e: &mut GameEngine) {
    assert_eq!(e.state.turn_step, tricerules_core::TurnStep::Upkeep);
    pass_priority_round(e); // upkeep -> draw
    pass_priority_round(e); // draw -> main1
    assert_eq!(e.state.turn_step, tricerules_core::TurnStep::Main1);
}

/// Complete the current priority round, respecting already recorded passes.
/// This settles one stack item or advances one step; it does not choose targets/payments.
pub(crate) fn pass_priority_round(e: &mut GameEngine) {
    answer_simultaneous_entry_order_in_engine_order(e);
    answer_trigger_order_in_engine_order(e);
    let count = e
        .state
        .players
        .iter()
        .filter(|p| !p.has_lost)
        .count()
        .checked_sub(e.state.passes_since_stack_change as usize)
        .expect("consistent priority pass count");
    for _ in 0..count {
        let actor = e.state.priority_player_id();
        e.apply_scenario_command(actor, &pass())
            .expect("current priority holder passes");
    }
    answer_simultaneous_entry_order_in_engine_order(e);
}

pub(crate) fn put_creature_on_battlefield(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let idx = hand_index_for_card(e, player, card_id);
    let oid = e.state.players[player].hand.remove(idx);
    e.state.players[player].battlefield.push(oid);
    if let Some(obj) = e.state.objects.get_mut(&oid) {
        obj.zone = tricerules_core::Zone::Battlefield;
        obj.summoning_sick = false;
        obj.tapped = false;
    }
    e.initial_response_batch();
    oid
}

/// Inject a creature directly onto the battlefield without consuming a card from hand or library.
/// Use this when you need an eligible attacker/blocker but the deck budget is already spent.
pub(crate) fn inject_creature_on_battlefield(
    e: &mut GameEngine,
    player: usize,
    card_id: &str,
) -> u32 {
    let id = e.state.next_object_id;
    e.state.next_object_id += 1;
    let player_id = e.state.players[player].id;
    e.state.objects.insert(
        id,
        tricerules_core::state::GameObject {
            prototyped: false,
            id,
            owner: player_id,
            base_controller: player_id,
            controller: player_id,
            card_id: card_id.to_string(),
            token_origin: fixture_token_origin(card_id),
            token_faces: None,
            copiable_values: None,
            copy_revision: 0,
            active_copy_occurrence: None,
            phase_status: None,
            zone: tricerules_core::Zone::Battlefield,
            tapped: false,
            summoning_sick: false,
            power: Some(2),
            toughness: Some(2),
            damage: 0,
            deathtouch_damage: false,
            counters: std::collections::BTreeMap::new(),
            counter_timestamps: std::collections::BTreeMap::new(),
            attached_to: None,
            regeneration_shields: 0,
            face_up_index: 0,
            face_down: false,
            face_down_effect: None,
        },
    );
    e.state.players[player].battlefield.push(id);
    // Direct fixture insertion bypasses accepted command settlement. Publish it explicitly so
    // identity-bearing ability slots exist before the scenario reads offers or rejects commands.
    e.initial_response_batch();
    id
}

/// Inject a non-creature permanent (e.g. a land) onto the battlefield, untapped and not
/// summoning-sick, without consuming a hand/library card. Returns its object id.
pub(crate) fn inject_permanent_on_battlefield(
    e: &mut GameEngine,
    player: usize,
    card_id: &str,
) -> u32 {
    let id = e.state.next_object_id;
    e.state.next_object_id += 1;
    let player_id = e.state.players[player].id;
    e.state.objects.insert(
        id,
        tricerules_core::state::GameObject {
            prototyped: false,
            id,
            owner: player_id,
            base_controller: player_id,
            controller: player_id,
            card_id: card_id.to_string(),
            token_origin: fixture_token_origin(card_id),
            token_faces: None,
            copiable_values: None,
            copy_revision: 0,
            active_copy_occurrence: None,
            phase_status: None,
            zone: tricerules_core::Zone::Battlefield,
            tapped: false,
            summoning_sick: false,
            power: None,
            toughness: None,
            damage: 0,
            deathtouch_damage: false,
            counters: std::collections::BTreeMap::new(),
            counter_timestamps: std::collections::BTreeMap::new(),
            attached_to: None,
            regeneration_shields: 0,
            face_up_index: 0,
            face_down: false,
            face_down_effect: None,
        },
    );
    e.state.players[player].battlefield.push(id);
    e.initial_response_batch();
    id
}

/// Inject a known registry card into a player's hand for scenarios that need exact cast identity
/// without depending on opening-hand shuffle order.
pub(crate) fn inject_card_into_hand(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let id = e.state.next_object_id;
    e.state.next_object_id += 1;
    let player_id = e.state.players[player].id;
    e.state.objects.insert(
        id,
        tricerules_core::state::GameObject {
            prototyped: false,
            id,
            owner: player_id,
            base_controller: player_id,
            controller: player_id,
            card_id: card_id.to_string(),
            token_origin: fixture_token_origin(card_id),
            token_faces: None,
            copiable_values: None,
            copy_revision: 0,
            active_copy_occurrence: None,
            phase_status: None,
            zone: tricerules_core::Zone::Hand,
            tapped: false,
            summoning_sick: false,
            power: None,
            toughness: None,
            damage: 0,
            deathtouch_damage: false,
            counters: std::collections::BTreeMap::new(),
            counter_timestamps: std::collections::BTreeMap::new(),
            attached_to: None,
            regeneration_shields: 0,
            face_up_index: 0,
            face_down: false,
            face_down_effect: None,
        },
    );
    e.state.players[player].hand.push(id);
    id
}

/// Inject a card directly onto the bottom of a player's library (so e.g. a draw effect has
/// something to draw when the opening hand consumed the whole deck). Returns its object id.
pub(crate) fn inject_library_card(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let id = e.state.next_object_id;
    e.state.next_object_id += 1;
    let player_id = e.state.players[player].id;
    e.state.objects.insert(
        id,
        tricerules_core::state::GameObject {
            prototyped: false,
            id,
            owner: player_id,
            base_controller: player_id,
            controller: player_id,
            card_id: card_id.to_string(),
            token_origin: fixture_token_origin(card_id),
            token_faces: None,
            copiable_values: None,
            copy_revision: 0,
            active_copy_occurrence: None,
            phase_status: None,
            zone: tricerules_core::Zone::Library,
            tapped: false,
            summoning_sick: false,
            power: None,
            toughness: None,
            damage: 0,
            deathtouch_damage: false,
            counters: std::collections::BTreeMap::new(),
            counter_timestamps: std::collections::BTreeMap::new(),
            attached_to: None,
            regeneration_shields: 0,
            face_up_index: 0,
            face_down: false,
            face_down_effect: None,
        },
    );
    e.state.players[player].library.push_back(id);
    id
}

/// Inject a creature onto `controller`'s battlefield that is **owned by someone else** — the
/// shape a reanimated permanent has (CR 108.3 owner vs CR 110.2 controller). Untapped and not
/// summoning sick, so combat tests can use it immediately.
pub(crate) fn inject_creature_under_foreign_control(
    e: &mut GameEngine,
    owner: usize,
    controller: usize,
    card_id: &str,
) -> u32 {
    let id = e.state.next_object_id;
    e.state.next_object_id += 1;
    let owner_id = e.state.players[owner].id;
    let controller_id = e.state.players[controller].id;
    e.state.objects.insert(
        id,
        tricerules_core::state::GameObject {
            prototyped: false,
            id,
            owner: owner_id,
            base_controller: controller_id,
            controller: controller_id,
            card_id: card_id.to_string(),
            token_origin: fixture_token_origin(card_id),
            token_faces: None,
            copiable_values: None,
            copy_revision: 0,
            active_copy_occurrence: None,
            phase_status: None,
            zone: tricerules_core::Zone::Battlefield,
            tapped: false,
            summoning_sick: false,
            power: None,
            toughness: None,
            damage: 0,
            deathtouch_damage: false,
            counters: std::collections::BTreeMap::new(),
            counter_timestamps: std::collections::BTreeMap::new(),
            attached_to: None,
            regeneration_shields: 0,
            face_up_index: 0,
            face_down: false,
            face_down_effect: None,
        },
    );
    // The battlefield list is the control index, so the permanent goes on the *controller's*.
    e.state.players[controller].battlefield.push(id);
    e.initial_response_batch();
    id
}

/// Put a fresh card object straight into `player`'s graveyard, bypassing the game (no dies
/// trigger, no zone-change events) — the graveyard equivalent of [`inject_library_card`], for
/// setting up reanimation and graveyard-targeting scenarios.
pub(crate) fn inject_graveyard_card(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let id = e.state.next_object_id;
    e.state.next_object_id += 1;
    let player_id = e.state.players[player].id;
    e.state.objects.insert(
        id,
        tricerules_core::state::GameObject {
            prototyped: false,
            id,
            owner: player_id,
            base_controller: player_id,
            controller: player_id,
            card_id: card_id.to_string(),
            token_origin: fixture_token_origin(card_id),
            token_faces: None,
            copiable_values: None,
            copy_revision: 0,
            active_copy_occurrence: None,
            phase_status: None,
            zone: tricerules_core::Zone::Graveyard,
            tapped: false,
            summoning_sick: false,
            power: None,
            toughness: None,
            damage: 0,
            deathtouch_damage: false,
            counters: std::collections::BTreeMap::new(),
            counter_timestamps: std::collections::BTreeMap::new(),
            attached_to: None,
            regeneration_shields: 0,
            face_up_index: 0,
            face_down: false,
            face_down_effect: None,
        },
    );
    e.state.players[player].graveyard.push(id);
    id
}

pub(crate) fn advance_to_declare_attackers(e: &mut GameEngine) {
    advance_to_main1_from_game_start(e);
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    // Inject an eligible attacker (no hand/library consumed) so BeginCombat enters DeclareAttackers.
    inject_creature_on_battlefield(e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &pass())
        .expect("ap pass begin combat");
    e.apply_scenario_command(1, &pass())
        .expect("nap pass begin combat");
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::DeclareAttackers
    );
}

pub(crate) fn life_changes_in(
    batch: &tricerules_proto::ruled::v1::RuledEventBatch,
) -> Vec<tricerules_proto::ruled::v1::LifeChanged> {
    batch
        .events
        .iter()
        .filter_map(|ev| match &ev.ev {
            Some(Ev::LifeChanged(lc)) => Some(*lc),
            _ => None,
        })
        .collect()
}

pub(crate) fn permanents_moved_in(
    batch: &tricerules_proto::ruled::v1::RuledEventBatch,
) -> Vec<tricerules_proto::ruled::v1::PermanentMoved> {
    batch
        .events
        .iter()
        .filter_map(|ev| match &ev.ev {
            Some(Ev::PermanentMoved(pm)) => Some(pm.clone()),
            _ => None,
        })
        .collect()
}

pub(crate) fn attackers_declared_in(
    batch: &tricerules_proto::ruled::v1::RuledEventBatch,
) -> Vec<tricerules_proto::ruled::v1::AttackersDeclared> {
    batch
        .events
        .iter()
        .filter_map(|ev| match &ev.ev {
            Some(Ev::AttackersDeclared(ad)) => Some(ad.clone()),
            _ => None,
        })
        .collect()
}

pub(crate) fn blockers_declared_in(
    batch: &tricerules_proto::ruled::v1::RuledEventBatch,
) -> Vec<tricerules_proto::ruled::v1::BlockersDeclared> {
    batch
        .events
        .iter()
        .filter_map(|ev| match &ev.ev {
            Some(Ev::BlockersDeclared(bd)) => Some(bd.clone()),
            _ => None,
        })
        .collect()
}

pub(crate) fn assign_combat_damage_cmd(attacker_id: u32, pairs: Vec<(u32, u32)>) -> RuledCommand {
    assign_combat_damage_cmd_with_player(attacker_id, pairs, 0)
}

pub(crate) fn assign_combat_damage_cmd_with_player(
    attacker_id: u32,
    pairs: Vec<(u32, u32)>,
    defending_player_damage: u32,
) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::AssignCombatDamage(AssignCombatDamage {
            source_id: attacker_id,
            assignments: pairs
                .into_iter()
                .map(|(blocker_id, damage)| DamagePair {
                    recipient_id: blocker_id,
                    damage,
                })
                .collect(),
            defending_player_damage,
        })),
    }
}

/// Ensure `card_id` is in the player's hand, pulling from library if needed.
pub(crate) fn ensure_in_hand(e: &mut GameEngine, player: usize, card_id: &str) {
    let in_hand = e.state.players[player].hand.iter().any(|oid| {
        e.state
            .objects
            .get(oid)
            .map(|o| o.card_id == card_id)
            .unwrap_or(false)
    });
    if !in_hand {
        take_card_from_library_to_hand(e, player, card_id);
    }
}

/// Two blockers on one 2-power attacker, both passes done → assign_combat_damage_phase.
pub(crate) fn setup_two_blockers_assign_phase(
    seed: u64,
) -> (
    GameEngine,
    u32, // attacker
    u32, // blocker_a (savannah_lions)
    u32, // blocker_b (grizzly_bears)
) {
    let decks = Some(vec![
        std::iter::repeat_n("grizzly_bears".to_string(), 10).collect::<Vec<_>>(),
        {
            let mut d: Vec<String> = std::iter::repeat_n("savannah_lions".to_string(), 5).collect();
            d.extend(std::iter::repeat_n("grizzly_bears".to_string(), 5));
            d
        },
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("new");
    advance_to_declare_attackers(&mut e);
    ensure_in_hand(&mut e, 0, "grizzly_bears");
    ensure_in_hand(&mut e, 1, "savannah_lions");
    ensure_in_hand(&mut e, 1, "grizzly_bears");
    let attacker = put_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let blocker_a = put_creature_on_battlefield(&mut e, 1, "savannah_lions");
    let blocker_b = put_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare attacker");
    e.apply_scenario_command(0, &pass()).expect("active pass");
    e.apply_scenario_command(1, &pass()).expect("defender pass");
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![
            BlockPair {
                attacker_id: attacker,
                blocker_id: blocker_a,
            },
            BlockPair {
                attacker_id: attacker,
                blocker_id: blocker_b,
            },
        ]),
    )
    .expect("declare two blockers");
    e.apply_scenario_command(0, &pass())
        .expect("active pass declare blockers");
    e.apply_scenario_command(1, &pass()).expect("defender pass");
    assert!(e.state.combat.as_ref().unwrap().assign_combat_damage_phase);
    (e, attacker, blocker_a, blocker_b)
}

// ----------------------------------------------------------------------------
// New M2 primitives: GainLife, LoseLife, Exile, ReturnToHand, Mill.
// ----------------------------------------------------------------------------

pub(crate) fn forest_only_deck() -> Vec<String> {
    vec!["forest".into(); 30]
}

pub(crate) fn island_only_deck() -> Vec<String> {
    vec!["island".into(); 30]
}

// ── Deathtouch Keyword Tests ──────────────────────────────────────────────────
//
// Tests for CR 702.2b / CR 704.5h: any amount of damage dealt by a deathtouch
// source to a creature is enough to destroy it via SBA.

/// Helper: inject a creature with explicit power and toughness (unlike the
/// default 2/2 of `inject_creature_on_battlefield`).
pub(crate) fn inject_creature_with_stats(
    e: &mut GameEngine,
    player: usize,
    card_id: &str,
    power: u32,
    toughness: u32,
) -> u32 {
    let id = e.state.next_object_id;
    e.state.next_object_id += 1;
    let player_id = e.state.players[player].id;
    e.state.objects.insert(
        id,
        tricerules_core::state::GameObject {
            prototyped: false,
            id,
            owner: player_id,
            base_controller: player_id,
            controller: player_id,
            card_id: card_id.to_string(),
            token_origin: fixture_token_origin(card_id),
            token_faces: None,
            copiable_values: None,
            copy_revision: 0,
            active_copy_occurrence: None,
            phase_status: None,
            zone: tricerules_core::Zone::Battlefield,
            tapped: false,
            summoning_sick: false,
            power: Some(i32::try_from(power).unwrap()),
            toughness: Some(i32::try_from(toughness).unwrap()),
            damage: 0,
            deathtouch_damage: false,
            counters: std::collections::BTreeMap::new(),
            counter_timestamps: std::collections::BTreeMap::new(),
            attached_to: None,
            regeneration_shields: 0,
            face_up_index: 0,
            face_down: false,
            face_down_effect: None,
        },
    );
    e.state.players[player].battlefield.push(id);
    e.initial_response_batch();
    id
}

// ── Trample scenarios ─────────────────────────────────────────────────────────

/// Helper: advance a Colossal Dreadmaw (6/6 Trample) to the assign-combat-damage phase
/// with one blocker (grizzly_bears 2/2). Returns (engine, attacker_oid, blocker_oid).
pub(crate) fn setup_trample_single_blocker_assign_phase() -> (GameEngine, u32, u32) {
    let decks = Some(vec![
        std::iter::repeat_n("colossal_dreadmaw".to_string(), 10).collect::<Vec<_>>(),
        std::iter::repeat_n("grizzly_bears".to_string(), 10).collect::<Vec<_>>(),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        5001,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("new");
    advance_to_declare_attackers(&mut e);
    ensure_in_hand(&mut e, 0, "colossal_dreadmaw");
    ensure_in_hand(&mut e, 1, "grizzly_bears");
    let attacker = put_creature_on_battlefield(&mut e, 0, "colossal_dreadmaw");
    let blocker = put_creature_on_battlefield(&mut e, 1, "grizzly_bears");

    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare dreadmaw attacker");
    e.apply_scenario_command(0, &pass())
        .expect("active pass declare attackers");
    e.apply_scenario_command(1, &pass())
        .expect("defender pass declare attackers");

    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: attacker,
            blocker_id: blocker,
        }]),
    )
    .expect("declare single blocker");

    // Trample + 1 blocker must require explicit assignment.
    // Pass priority in declare-blockers to open assign-combat-damage phase.
    e.apply_scenario_command(0, &pass())
        .expect("active pass declare blockers");
    let batch = e
        .apply_scenario_command(1, &pass())
        .expect("defender pass → assign phase");
    assert!(
        e.state.combat.as_ref().unwrap().assign_combat_damage_phase,
        "assign_combat_damage_phase must be open"
    );
    let active_legal = batch
        .legal_by_player
        .get(&0)
        .expect("legal actions for active player");
    assert_eq!(
        active_legal.labels,
        vec!["Assign combat damage for Colossal Dreadmaw".to_string()],
        "single-blocked trample attacker must have an assignment prompt"
    );
    let defending_legal = batch
        .legal_by_player
        .get(&1)
        .expect("legal actions for defending player");
    assert_eq!(
        defending_legal.labels,
        vec!["Waiting: opponent assigning combat damage".to_string()],
        "defending player must retain the waiting prompt"
    );
    (e, attacker, blocker)
}

/// A started two-player game, before the first priority pass. `None` uses the default decks.
pub(crate) fn engine_at_start(seed: u64, decks: Option<[Vec<String>; 2]>) -> GameEngine {
    GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks.map(Vec::from),
        true,
    )
    .expect("engine")
}

/// [`engine_at_start`] advanced to the first player's main phase.
pub(crate) fn engine_at_main1(seed: u64, decks: Option<[Vec<String>; 2]>) -> GameEngine {
    let mut engine = engine_at_start(seed, decks);
    advance_to_main1_from_game_start(&mut engine);
    engine
}

/// [`engine_at_start`] advanced to the first player's declare attackers step.
pub(crate) fn engine_at_attack(seed: u64, decks: Option<[Vec<String>; 2]>) -> GameEngine {
    let mut engine = engine_at_start(seed, decks);
    advance_to_declare_attackers(&mut engine);
    engine
}

/// Build a 20-card deck: `specials` (once each) plus enough `basic` lands to fill out.
pub(crate) fn deck_with(basic: &str, specials: &[&str]) -> Vec<String> {
    let mut d: Vec<String> = specials.iter().map(|s| s.to_string()).collect();
    while d.len() < 20 {
        d.push(basic.to_string());
    }
    d
}

/// Remove the first object of `card_id` from `player`'s library or hand (wherever it landed
/// after the random opening draw) and return its id. Lets a test place specific cards without
/// depending on shuffle order.
pub(crate) fn take_oid_from_library_or_hand(
    e: &mut GameEngine,
    player: usize,
    card_id: &str,
) -> u32 {
    if let Some(pos) = e.state.players[player]
        .library
        .iter()
        .position(|oid| e.state.objects.get(oid).map(|o| o.card_id.as_str()) == Some(card_id))
    {
        return e.state.players[player]
            .library
            .remove(pos)
            .expect("library idx");
    }
    if let Some(pos) = e.state.players[player]
        .hand
        .iter()
        .position(|oid| e.state.objects.get(oid).map(|o| o.card_id.as_str()) == Some(card_id))
    {
        return e.state.players[player].hand.remove(pos);
    }
    panic!("missing card {card_id} for P{player}");
}

/// Enter through the engine so static abilities, replacements and generation bookkeeping run.
pub(crate) fn move_ready_to_battlefield(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    use tricerules_proto::ruled::v1::{dev_command, DevCommand, DevMoveCard, DevZone};
    let before = e.state.players[player].battlefield.clone();
    let player_id = e.state.players[player].id;
    let name = tricerules_cards::registry::global()
        .get(card_id)
        .unwrap()
        .name
        .clone();
    e.enable_dev_commands();
    e.apply_scenario_command(
        player_id,
        &RuledCommand {
            cmd: Some(Cmd::DevCommand(DevCommand {
                target_player_id: player_id,
                dev: Some(dev_command::Dev::MoveCard(DevMoveCard {
                    card_name: name,
                    zone: DevZone::Battlefield as i32,
                    ready: true,
                })),
            })),
        },
    )
    .expect("move ready permanent through engine entry");
    *e.state.players[player]
        .battlefield
        .iter()
        .find(|oid| !before.contains(oid))
        .expect("entered permanent")
}

pub(crate) fn relocate_to_battlefield(
    e: &mut GameEngine,
    player: usize,
    card_id: &str,
    tapped: bool,
) -> u32 {
    let oid = take_oid_from_library_or_hand(e, player, card_id);
    e.state.players[player].battlefield.push(oid);
    let o = e.state.objects.get_mut(&oid).expect("object");
    o.zone = tricerules_core::Zone::Battlefield;
    o.tapped = tapped;
    o.summoning_sick = false;
    e.initial_response_batch();
    oid
}

pub(crate) fn relocate_to_hand(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let oid = take_oid_from_library_or_hand(e, player, card_id);
    e.state.players[player].hand.push(oid);
    e.state.objects.get_mut(&oid).expect("object").zone = tricerules_core::Zone::Hand;
    oid
}

// ---------------------------------------------------------------------------
// Tokens (CR 111)
// ---------------------------------------------------------------------------

/// Refill P0's pool so a cast in the middle of a scenario never starves for mana.
pub(crate) fn grant_pool(e: &mut GameEngine, player: usize) {
    let pool = &mut e.state.players[player].mana_pool.ordinary_mut();
    pool.white = 9;
    pool.blue = 9;
    pool.black = 9;
    pool.red = 9;
    pool.green = 9;
    pool.colorless = 9;
}

pub(crate) fn battlefield_token_oids(e: &GameEngine, player: usize, token_id: &str) -> Vec<u32> {
    e.state.players[player]
        .battlefield
        .iter()
        .copied()
        .filter(|oid| e.state.objects.get(oid).map(|o| o.card_id.as_str()) == Some(token_id))
        .collect()
}

pub(crate) fn token_created_events(
    batch: &tricerules_proto::ruled::v1::RuledEventBatch,
) -> Vec<&tricerules_proto::ruled::v1::TokenCreated> {
    batch
        .events
        .iter()
        .filter_map(|ev| match &ev.ev {
            Some(Ev::TokenCreated(t)) => Some(t),
            _ => None,
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Shared choice helpers for resumable custom and authored-program resolution.
// ---------------------------------------------------------------------------

pub(crate) fn submit_resolution_choice(chosen: Vec<u32>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            flex_payments: vec![],
            resolution_prompt_id: 0,
            chosen_object_ids: chosen,
            decision: 0,
            selected_branch_index: 0,
            cast_spell: None,
            spell_cast_announcement: None,
            chosen_combat_defender: None,
            payment: None,
            restricted_mana: vec![],
            chosen_player_ids: vec![],
            ..Default::default()
        })),
    }
}

pub(crate) fn submit_resolution_player_choice(chosen: Vec<i32>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            chosen_player_ids: chosen,
            ..Default::default()
        })),
    }
}

pub(crate) fn submit_resolution_decision(decision: rv1::ResolutionChoiceDecision) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            flex_payments: vec![],
            resolution_prompt_id: 0,
            chosen_object_ids: Vec::new(),
            decision: decision as i32,
            selected_branch_index: 0,
            cast_spell: None,
            spell_cast_announcement: None,
            chosen_combat_defender: None,
            payment: None,
            restricted_mana: vec![],
            chosen_player_ids: vec![],
            ..Default::default()
        })),
    }
}

pub(crate) fn find_resolution_choice(batch: &RuledEventBatch) -> Option<ResolutionChoiceRequired> {
    batch.events.iter().find_map(|e| match &e.ev {
        Some(Ev::ResolutionChoiceRequired(r)) => Some(r.clone()),
        _ => None,
    })
}

/// Cast the instant `card_id` for `mana` and pass both players so it resolves; returns the
/// resolving batch (which parks a custom resolution for tier-3 cards).
pub(crate) fn cast_instant_and_resolve(
    e: &mut GameEngine,
    caster: i32,
    card_id: &str,
    mana: ManaGift,
) -> RuledEventBatch {
    ensure_in_hand(e, caster as usize, card_id);
    give_mana(e, caster, mana);
    let idx = hand_index_for_card(e, caster as usize, card_id);
    e.apply_scenario_command(caster, &cast_spell(idx, vec![]))
        .expect("cast");
    e.apply_scenario_command(caster, &pass())
        .expect("caster pass");
    e.apply_scenario_command(1 - caster, &pass())
        .expect("other pass")
}

pub(crate) fn cast_targeted_instant_and_resolve(
    e: &mut GameEngine,
    caster: i32,
    card_id: &str,
    mana: ManaGift,
    targets: Vec<TargetRef>,
) -> RuledEventBatch {
    ensure_in_hand(e, caster as usize, card_id);
    give_mana(e, caster, mana);
    let idx = hand_index_for_card(e, caster as usize, card_id);
    e.apply_scenario_command(caster, &cast_spell(idx, targets))
        .expect("cast targeted instant");
    e.apply_scenario_command(caster, &pass())
        .expect("caster pass");
    e.apply_scenario_command(1 - caster, &pass())
        .expect("other pass")
}

// ===========================================================================
// Card-coverage expansion — P1 (static anthems / lords, one-shot mass pump)
// and P2 (target-filter widening). See docs/plan-card-coverage-expansion.md.
// ===========================================================================

/// Build a two-player engine at Main 1 with P0 holding `p0_card` (deck padded with mountains)
/// and P1 a vanilla island deck. The named card is in P0's opening hand.
pub(crate) fn anthem_engine(seed: u64, p0_card: &str) -> GameEngine {
    let decks = Some(vec![
        vec![
            p0_card.into(),
            "mountain".into(),
            "mountain".into(),
            "mountain".into(),
            "mountain".into(),
            "mountain".into(),
            "mountain".into(),
        ],
        vec![
            "island".into(),
            "island".into(),
            "island".into(),
            "island".into(),
            "island".into(),
            "island".into(),
            "island".into(),
        ],
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("new");
    advance_to_main1_from_game_start(&mut e);
    e
}

/// `AbilityInfo.activatable` for every activated ability of `oid`, read out of the zone-view
/// snapshot the engine broadcasts. This is exactly what the client greys its activation menu from,
/// so asserting on it is asserting on what the UI will actually offer.
pub(crate) fn zone_view_ability_flags(e: &mut GameEngine, player: usize, oid: u32) -> Vec<bool> {
    e.initial_response_batch()
        .events
        .iter()
        .find_map(|event| match &event.ev {
            Some(Ev::ZoneView(view)) => Some(view),
            _ => None,
        })
        .and_then(|view| view.per_player.get(player))
        .into_iter()
        .flat_map(|p| p.battlefield_objects.iter())
        .find(|object| object.object_id == oid)
        .map(|object| {
            object
                .activated_abilities
                .iter()
                .map(|ability| ability.activatable)
                .collect()
        })
        .unwrap_or_default()
}

/// Engine-authored display labels for nonintrinsic rules state on `oid`.
pub(crate) fn zone_view_rules_annotation_labels(
    e: &mut GameEngine,
    player: usize,
    oid: u32,
) -> Vec<String> {
    e.initial_response_batch()
        .events
        .iter()
        .find_map(|event| match &event.ev {
            Some(Ev::ZoneView(view)) => Some(view),
            _ => None,
        })
        .and_then(|view| view.per_player.get(player))
        .into_iter()
        .flat_map(|p| p.battlefield_objects.iter())
        .find(|object| object.object_id == oid)
        .map(|object| object.rules_annotation_labels.clone())
        .unwrap_or_default()
}

/// Engine-authored effective name for battlefield object `oid` in a recipient's zone view.
pub(crate) fn zone_view_effective_display_name(
    e: &mut GameEngine,
    player: usize,
    oid: u32,
) -> Option<String> {
    e.initial_response_batch()
        .events
        .iter()
        .find_map(|event| match &event.ev {
            Some(Ev::ZoneView(view)) => Some(view),
            _ => None,
        })
        .and_then(|view| view.per_player.get(player))
        .into_iter()
        .flat_map(|p| p.battlefield_objects.iter())
        .find(|object| object.object_id == oid)
        .map(|object| object.effective_display_name.clone())
        .filter(|name| !name.is_empty())
}

/// Asserts the newest stack item's engine-owned text (#528): the legacy annotation and the
/// primary presentation's fallback both carry `expected`, with no Oracle line mapped.
pub(crate) fn assert_top_stack_engine_text(e: &GameEngine, expected: &str) {
    let item = e.state.stack.last().expect("a stack item");
    assert_eq!(item.ability_text.as_deref(), Some(expected));
    let presentation = e
        .state
        .stack_presentations
        .get(&item.id)
        .and_then(|stack| stack.primary.as_ref())
        .expect("primary presentation");
    assert_eq!(presentation.fallback_text, expected);
    assert!(presentation.oracle_spans.is_empty());
}

/// Impose a CR 508.1d / 509.1c combat requirement on one creature as an indefinite rules
/// effect, read through the same combined [`tricerules_cards::primitives::CombatRestriction`] as printed
/// and granted requirements.
pub(crate) fn impose_combat_restriction(
    engine: &mut GameEngine,
    oid: u32,
    restriction: tricerules_cards::primitives::CombatRestriction,
) {
    engine
        .state
        .continuous_effects
        .push(tricerules_core::ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: tricerules_core::AffectedScope::Single(oid),
            kind: tricerules_cards::ContinuousEffectKind::CombatRestriction(restriction),
            condition: None,
            duration: tricerules_cards::EffectDuration::Indefinite,
            timestamp: engine.state.command_index,
        });
}

/// CR 508.1d: "attacks each combat if able".
pub(crate) fn require_attack(engine: &mut GameEngine, oid: u32) {
    impose_combat_restriction(
        engine,
        oid,
        tricerules_cards::primitives::CombatRestriction {
            must_attack: true,
            ..Default::default()
        },
    );
}

/// CR 509.1c: "blocks each combat if able".
pub(crate) fn require_block(engine: &mut GameEngine, oid: u32) {
    impose_combat_restriction(
        engine,
        oid,
        tricerules_cards::primitives::CombatRestriction {
            must_block: true,
            ..Default::default()
        },
    );
}

/// Turn a battlefield permanent face down as if it had been manifested (CR 701.40a), so the
/// CR 701.40b mana-cost face-up procedure applies.
pub(crate) fn manifest_face_down(e: &mut GameEngine, object_id: u32) {
    let object = e
        .state
        .objects
        .get_mut(&object_id)
        .expect("manifested object");
    object.face_down = true;
    object.face_down_effect = Some(tricerules_core::state::FaceDownEffect::Manifest);
}

/// Move a declared commander from the command zone to its owner's hand without an event.
pub(crate) fn put_declared_commander_in_hand(
    engine: &mut GameEngine,
    player_index: usize,
    commander_index: usize,
) -> (u32, u64) {
    let commander =
        engine.state.players[player_index].declared_commander_object_ids[commander_index];
    let player_id = engine.state.players[player_index].id;
    engine.state.players[player_index]
        .command_zone
        .retain(|object_id| *object_id != commander);
    engine.state.players[player_index].hand.push(commander);
    let object = engine
        .state
        .objects
        .get_mut(&commander)
        .expect("commander object");
    assert_eq!(object.owner, player_id);
    object.zone = tricerules_core::Zone::Hand;
    let generation = engine
        .state
        .zone_change_generation
        .get(&commander)
        .copied()
        .unwrap_or(0)
        + 1;
    engine
        .state
        .zone_change_generation
        .insert(commander, generation);
    (commander, generation)
}
