//! Conservative negative proofs complement the bounded positive payment witnesses.
//! An omitted choice or a state-dependent mana engine is unknown, never an unavailable action.
use super::*;
use crate::engine::payment::transaction::PreparedPaymentCosts;
use crate::engine::read_memo::TapManaBoard;

pub(super) fn announcements_complete(
    engine: &GameEngine,
    mana: &ManaCost,
    costs: &rv1::LegalCostChoices,
    targets: Option<&rv1::SpellTargets>,
    modes: &[rv1::LegalSpellMode],
) -> bool {
    // The positive search samples X and caps products, modes and object-cost cohorts. Only
    // this finite subset supplies negative evidence. Grizzly Bears and Lightning Bolt fit it.
    !mana.has_x()
        && !mana.pips.iter().any(|pip| {
            matches!(
                pip,
                ManaSymbol::Phyrexian(_) | ManaSymbol::HybridPhyrexian(_, _)
            )
        })
        && costs.choices.is_empty()
        && costs.cast_cost_groups.is_empty()
        && modes.is_empty()
        && targets.is_none_or(|targets| {
            !targets.is_damage_targets
                && targets.counter_allocation.is_none()
                && targets.groups.len() <= 1
                && targets.groups.iter().all(|group| {
                    group.max <= 1
                        && group.x_target_choices.is_none()
                        && group.valid_permanent_ids.len()
                            + group.valid_stack_ids.len()
                            + group.valid_graveyard_ids.len()
                            + group.valid_exile_ids.len()
                            + engine.state.players.len()
                            < 128
                })
        })
}

fn ordinary_tap_mana(ability: &ActivatedAbilityDef) -> bool {
    ability.costs == [AbilityCost::Tap]
        && ability.is_mana_ability()
        && matches!(
            ability.effect.as_slice(),
            [SpellEffectKind::ProduceMana {
                conditional: None,
                ..
            } | SpellEffectKind::ProduceManaOfChosenColor { .. }]
        )
}

pub(in crate::engine) fn tap_mana_board(engine: &GameEngine) -> TapManaBoard {
    engine.memoized_tap_mana_board(|| {
        let effects_inert = engine
            .state
            .continuous_effects
            .iter()
            .all(|effect| mana_inert(&effect.kind))
            && engine.state.static_emblems.is_empty();
        let mut board = TapManaBoard {
            stable: effects_inert,
            output_bounded: effects_inert,
            cost_statics: false,
            intervening_if: false,
            tap_observers: false,
        };
        for &oid in engine.state.players.iter().flat_map(|p| &p.battlefield) {
            let Some(face) = engine.effective_face(oid) else {
                // Unknown characteristics: assume the worst on every count.
                return TapManaBoard {
                    stable: false,
                    output_bounded: false,
                    cost_statics: true,
                    intervening_if: true,
                    tap_observers: true,
                };
            };
            let statics = engine.active_static_abilities(oid);
            // Unlocked Class levels and Room doors add abilities the face alone doesn't list, so
            // read the effective lists. Statics count even where removed (conservative).
            board.stable &= face.static_abilities.is_empty() && statics.is_empty();
            board.output_bounded &= face
                .static_abilities
                .iter()
                .chain(&statics)
                .all(|ability| static_output_bounded(&ability.definition));
            board.cost_statics |= face
                .static_abilities
                .iter()
                .chain(&statics)
                .any(|ability| changes_costs(&ability.definition));
            // The same list the tap snapshot matches: the face's triggers plus unlocked Class
            // levels, unlocked Room doors and granted triggers.
            let (card_id, face_index) = engine
                .effective_card_identity(oid)
                .map(|(card_id, face_index)| (card_id.to_string(), face_index))
                .unwrap_or_else(|| {
                    let object = &engine.state.objects[&oid];
                    (object.card_id.clone(), object.face_up_index)
                });
            for (_, ability, _) in engine.effective_triggered_abilities(oid, &card_id, face_index) {
                board.intervening_if |=
                    ability.intervening_if.is_some() || ability.while_condition.is_some();
                board.tap_observers |= observes_tapping(&ability.trigger);
            }
        }
        board
    })
}

/// Effects that cannot change what a source produces, which sources have mana abilities, land
/// types, colored costs or how mana may be spent: P/T, combat keywords, protection, evasion and
/// names. Combat pumps and keyword grants (an Ajani turn, Overrun) are the common long-game
/// leftovers. Every other kind keeps the conservative path, including any added later.
fn mana_inert(kind: &ContinuousEffectKind) -> bool {
    matches!(
        kind,
        ContinuousEffectKind::PtModify { .. }
            | ContinuousEffectKind::PtModifyByCount { .. }
            | ContinuousEffectKind::Layer7bSetPt { .. }
            | ContinuousEffectKind::Layer7bSetPower { .. }
            | ContinuousEffectKind::Layer7bSetToughness { .. }
            | ContinuousEffectKind::Layer6AddKeyword(_)
            | ContinuousEffectKind::Layer6AddKeywordFromStatic { .. }
            | ContinuousEffectKind::Layer6AddCantBeBlocked
            | ContinuousEffectKind::Layer6AddProtection(_)
            | ContinuousEffectKind::CombatRestriction(_)
            | ContinuousEffectKind::Layer3SetName(_)
    )
}

/// Static abilities that cannot raise what any mana source produces, or let it be used again,
/// however tapping, sacrificing or paying changes the board during a payment. Cost changes are
/// included because they do not make mana; [`cost_is_settled`] covers them. Anything that grants or removes
/// abilities, haste, card types or colors is not, and neither is any kind added later.
fn static_output_bounded(ability: &StaticAbilityDef) -> bool {
    use StaticAbilityDef as S;
    match ability {
        S::MaximumHandSize { .. }
        | S::WinControllerInsteadOfEmptyLibraryDraw
        | S::DoubleControllerDraws { .. }
        | S::LimitDrawsPerTurn { .. }
        | S::ReplaceControllerLifeGain(_)
        | S::ProhibitLifeGain { .. }
        | S::ReplaceMill { .. }
        | S::PreventDamage { .. }
        | S::ModifyDamage { .. }
        | S::AsEntersChoose { .. }
        | S::EntersAsCopy { .. }
        | S::EntersTapped { .. }
        | S::EntersWithCounters { .. }
        | S::DoubleTokensCreatedUnderYourControl
        | S::AdditionalTriggeredAbilityInstances { .. }
        | S::EnteringDoesntCauseTriggers { .. }
        | S::SpellCannotBeCountered
        | S::SpellCannotBeCopied
        | S::ControllerSpellsCannotBeCountered { .. }
        | S::SpellsAndAbilitiesCannotBeCountered
        | S::ProhibitSpellCasts(_)
        | S::MayCastSelfFromGraveyard
        | S::MayCastSelfAsThoughFlash
        | S::ControllerMayCastSpellsAsThoughFlash { .. }
        | S::LibraryTopPermission(_)
        | S::Madness { .. }
        | S::ExtraLandPlays { .. }
        | S::GraveyardPlayPermission(_)
        | S::LinkedExileCastPermission(_)
        | S::SpellGenericReduction { .. }
        | S::SpellManaReduction { .. }
        | S::SpecialActionGenericReduction { .. }
        | S::TargetingCostIncrease { .. }
        | S::ControllerSpellAlternativeCost { .. }
        | S::AnthemPt { .. }
        | S::CountScaledSelfPt { .. }
        | S::SelfCombatRestriction { .. }
        | S::CreatureScopeCombatRestriction { .. }
        | S::LimitAttackers { .. }
        | S::AttackTax { .. }
        | S::UntapsDuringOtherPlayersUntapSteps
        | S::UntapControlledPermanentsDuringOtherPlayersUntapSteps { .. }
        | S::SelfDoesntUntapDuringUntapStep
        | S::SelfDoesntUntapDuringUntapStepUnless { .. } => true,
        S::AnthemKeyword { keyword, .. } | S::GrantKeywordToPermanents { keyword, .. } => {
            *keyword != Keyword::Haste
        }
        _ => false,
    }
}

fn changes_costs(ability: &StaticAbilityDef) -> bool {
    use StaticAbilityDef as S;
    matches!(
        ability,
        S::SpellGenericReduction { .. }
            | S::SpellManaReduction { .. }
            | S::SpecialActionGenericReduction { .. }
            | S::ActivatedAbilityGenericReduction { .. }
            | S::TargetingCostIncrease { .. }
            | S::ControllerSpellAlternativeCost { .. }
            | S::ControllerFirstEquipAlternativeCost { .. }
    )
}

/// Whether an action not yet announced would still cost the same after its player first made
/// mana. A cost is locked only on announcement (CR 601.2f), so tapping or sacrificing a source
/// beforehand can enable a reduction: Banish from Edoras counts a tapped target, Ghoultree the
/// creature cards in a graveyard. Then an unpayable cost does not prove the action unavailable.
pub(super) fn cost_is_settled(engine: &GameEngine, has_own_modifiers: bool) -> bool {
    !has_own_modifiers && !tap_mana_board(engine).cost_statics
}

/// The conditions the `BecameTapped` arm of trigger collection can match.
pub(in crate::engine) fn observes_tapping(condition: &TriggerCondition) -> bool {
    matches!(
        condition,
        TriggerCondition::WheneverPlayerTapsCreature { .. }
            | TriggerCondition::WheneverSelfBecomesTapped
            | TriggerCondition::WheneverSelfTappedForCastCost { .. }
            | TriggerCondition::WheneverAttachedObjectBecomesTapped
    )
}

/// None means tapping may matter beyond paying for a current action. Pure tap mana from
/// Forest and Llanowar Elves is ignorable; pain, sacrifice and tap triggers are not.
pub(super) fn mana_only(
    engine: &GameEngine,
    player: PlayerId,
    oid: ObjectId,
    ability: &ActivatedAbilityDef,
) -> Option<bool> {
    if !ordinary_tap_mana(ability) {
        return Some(false);
    }
    // Past the ability check, the answer depends only on the state and the tapped source.
    engine.memoized_tap_mana_only(player, oid, || ordinary_tap_mana_only(engine, player, oid))
}

fn ordinary_tap_mana_only(engine: &GameEngine, player: PlayerId, oid: ObjectId) -> Option<bool> {
    let board = tap_mana_board(engine);
    // Source/attached trigger conditions can care about remaining untapped even when the tap
    // does not trigger immediately (e.g. Howling Mine with a granted mana ability).
    if !board.stable || board.intervening_if {
        return None;
    }
    // In a stable context the battlefield's printed triggers are the only observers, and a
    // tap event can only match the tap conditions. With none of them, no probe is needed.
    if !board.tap_observers {
        return Some(true);
    }
    crate::engine::read_memo::count_probe(crate::engine::read_memo::Probe::TapCheckClone);
    let mut probe = engine.clone();
    let taps = probe.tap_permanents(player, &[oid]);
    Some(probe.collect_event_triggers(&taps).is_empty())
}

/// A mana ability usable at most once per payment, because nothing in a bounded context untaps a
/// permanent or returns a sacrificed one, with an output the payment cannot raise.
fn single_use_mana(ability: &ActivatedAbilityDef) -> bool {
    (ability.costs.contains(&AbilityCost::Tap) || ability.costs.contains(&AbilityCost::SacrificeSelf))
        // {Q} and "untap a permanent" costs are the ways to reuse a tapped source.
        && !ability
            .costs
            .iter()
            .any(|cost| matches!(cost, AbilityCost::Untap | AbilityCost::UntapPermanents { .. }))
        && ability.mana_options().is_some()
        && matches!(
            ability.effect.first(),
            Some(
                SpellEffectKind::ProduceMana {
                    conditional: None,
                    ..
                } | SpellEffectKind::ProduceManaOfChosenColor { .. }
            )
        )
}

/// An upper bound on the mana one player can have for a single payment: for each set of mana
/// types, the most units of those types the pool and every source together can supply.
///
/// Costs other than mana, and the mana a filter ability costs, only lower the real amount, and
/// restrictions are ignored, so exceeding the bound proves a payment impossible. Triggers never
/// raise it: they wait for a priority the payment does not give, and card validation rejects the
/// triggered mana abilities (CR 605.1b) that would not wait.
pub(in crate::engine) struct ManaCeiling([u64; 64]);

impl ManaCeiling {
    /// None when the board has a source or effect this bound does not cover.
    pub(in crate::engine) fn new(
        engine: &GameEngine,
        player: PlayerId,
        inventory: &AbilityInventory,
    ) -> Option<Self> {
        if !tap_mana_board(engine).output_bounded {
            return None;
        }
        let idx = engine.state.player_idx(player)?;
        let pool = engine.state.players[idx]
            .mana_pool
            .total()
            .as_array()
            .map(u64::from);
        let units = |set: usize, amounts: &[u64; 6]| -> u64 {
            (0..6)
                .filter(|slot| set & (1 << slot) != 0)
                .map(|slot| amounts[slot])
                .sum()
        };
        let mut supply = std::array::from_fn(|set| units(set, &pool));
        for (oid, abilities) in inventory {
            // One {T} ability, then one that only sacrifices the source.
            let mut choices: [Vec<[u64; 6]>; 2] = Default::default();
            for effective in abilities {
                let ability = &effective.definition;
                if !ability.is_mana_ability() {
                    continue;
                }
                if !single_use_mana(ability) {
                    return None;
                }
                let taps = ability.costs.contains(&AbilityCost::Tap);
                if taps && engine.check_tappable(*oid, "").is_err() {
                    continue;
                }
                choices[usize::from(!taps)].extend(
                    engine
                        .active_mana_options(*oid, ability)?
                        .iter()
                        .map(|a| [a.w, a.u, a.b, a.r, a.g, a.c].map(u64::from)),
                );
            }
            for options in choices.iter().filter(|options| !options.is_empty()) {
                for (set, total) in supply.iter_mut().enumerate() {
                    *total += options.iter().map(|o| units(set, o)).max().unwrap_or(0);
                }
            }
        }
        Some(Self(supply))
    }

    /// Whether no normalized demand of this cost fits under the bound.
    pub(in crate::engine) fn excludes(
        &self,
        engine: &GameEngine,
        cost: &PreparedPaymentCosts,
        convoke: bool,
    ) -> bool {
        if convoke || cost.waterbend_limit.is_some() {
            return false;
        }
        let Ok(demands) = crate::engine::payment::demand::normalize(
            &cost.mana,
            cost.x_value,
            cost.extra_mana,
            cost.reduction,
            &cost.flex_payments,
        ) else {
            return false;
        };
        let permission =
            cost.combined_permission(engine.mana_spend_permission(cost.transaction.player()));
        demands.iter().all(|demand| {
            let total: u64 = demand.amounts.iter().map(|&n| u64::from(n)).sum();
            total > self.0[63]
                || self.0.iter().enumerate().any(|(set, &supply)| {
                    // A type the permission covers can be paid with any mana.
                    (0..6)
                        .filter(|slot| set & (1 << slot) != 0 && !permission.covers(*slot))
                        .map(|slot| u64::from(demand.amounts[slot]))
                        .sum::<u64>()
                        > supply
                })
        })
    }
}

/// Even the most mana the player could make cannot pay this cost.
pub(in crate::engine) fn payment_impossible(
    engine: &GameEngine,
    cost: &PreparedPaymentCosts,
    convoke: bool,
    inventory: &AbilityInventory,
) -> bool {
    ManaCeiling::new(engine, cost.transaction.player(), inventory)
        .is_some_and(|ceiling| ceiling.excludes(engine, cost, convoke))
}
