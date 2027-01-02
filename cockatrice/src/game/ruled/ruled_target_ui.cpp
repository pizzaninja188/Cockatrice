#include "../../game_graphics/game_scene.h"
#include "ruled_client_ui.h"
#include <libcockatrice/game/abstract_game.h>
#include "../../game_graphics/board/card_item.h"
#include <libcockatrice/game/game_event_handler.h>
#include <libcockatrice/game/player/player_logic.h>
#include "ruled_player_actions.h"
#include <libcockatrice/game/player/player_info.h>
#include <libcockatrice/game/zones/card_zone_logic.h>
#include "ruled_actions.h"
#include "ruled_activation.h"
#include "ruled_payment_ui.h"
#include "ruled_pending_cast.h"
#include "ruled_interaction_selection.h"

#include <libcockatrice/utility/zone_names.h>
#include <optional>

void RuledTargetUi::emitPendingAbilityTargetSelectionCount(RuledPlayerActions *actions, const RuledClientState &state)
{
    const auto &ability = actions->pendingActivatedAbility;
    const auto data = currentRuledPendingAbilityTargetData(ability, state);
    const auto *group = data ? ruledPendingAbilityTargetGroup(ability, *data) : nullptr;
    if (!group) {
        emit actions->ruledMultiTargetSelectionUpdated(0, 0, -1);
        return;
    }
    emit actions->ruledMultiTargetSelectionUpdated(
        ruledActivatedTargetSelectionCount(ability, group->groupIndex), group->minTargets,
        ruledTargetSelectionDisplayMaximum(*group));
}

/// Shared card/player click staging. Each surface has already resolved its ID domain and current
/// incarnation before calling here; legality remains checked against the engine's current offer.
bool RuledTargetUi::stageActivatedAbilityTargetClick(RuledPlayerActions *actions,
                                                     RuledClientState *state,
                                                     RuledTargetCandidateKind kind,
                                                     quint32 targetOid,
                                                     quint64 zoneChangeGeneration)
{
    auto &ability = actions->pendingActivatedAbility;
    if (!ability.valid || !ability.waitingForTarget) {
        return false;
    }

    const auto data = currentRuledPendingAbilityTargetData(ability, *state);
    const auto *group = data ? ruledPendingAbilityTargetGroup(ability, *data) : nullptr;
    if (!group) {
        return true;
    }

    const int localPlayerId = actions->player->getPlayerInfo()->getId();
    const auto refKind = ruledTargetCandidateRefKind(kind);
    if (ruledPendingAbilityTargetClickEligibility(actions->pendingRuledSpellCast, ability, *state, kind, targetOid,
                                                  localPlayerId) != RuledTargetClickEligibility::Legal) {
        return true;
    }

    PendingActivatedAbility::Target target;
    target.ref.set_object_id(targetOid);
    target.ref.set_group_index(static_cast<quint32>(group->groupIndex));
    target.ref.set_kind(refKind);
    if (group->hasXTargetChoices) {
        const auto generation = ruledXTargetCandidateGeneration(*group, ability.xValue, targetOid);
        if (!generation) {
            return true;
        }
        target.ref.set_expected_zone_change_generation(*generation);
        target.zoneChangeGeneration = *generation;
    } else if ((ability.selectedMode || data->counterAllocation) &&
               refKind == ruled::v1::TARGET_REF_KIND_PERMANENT) {
        const auto generation = group->validPermanentGenerations.constFind(targetOid);
        if (generation == group->validPermanentGenerations.cend() ||
            generation.value() != zoneChangeGeneration || !state->battlefieldGenerationByOid.contains(targetOid) ||
            state->battlefieldGenerationByOid.value(targetOid) != generation.value()) {
            return true;
        }
        target.ref.set_expected_zone_change_generation(generation.value());
        target.zoneChangeGeneration = generation.value();
    } else {
        target.zoneChangeGeneration = zoneChangeGeneration;
    }

    const auto staged = ruledStageActivatedAbilityTarget(ability, *group, target);
    if (staged == RuledActivatedTargetStageResult::AtMaximum) {
        state->emitLocalLog(RuledPlayerActions::tr("That target group has reached its maximum of %1.")
                                .arg(group->maxTargets));
        return true;
    }
    if (staged == RuledActivatedTargetStageResult::Invalid) {
        return true;
    }

    state->emitSpellTargetSelectionChanged();
    if (staged == RuledActivatedTargetStageResult::Selected && group->minTargets == 1 && group->maxTargets == 1) {
        const auto advance = ruledAdvancePendingActivatedTargetGroup(ability, *data, false);
        if (advance == RuledActivatedTargetAdvanceResult::Invalid) {
            return true;
        }
        if (advance == RuledActivatedTargetAdvanceResult::NextGroup) {
            const QString prompt = ruledPendingAbilityTargetPrompt(ability, *state);
            emit actions->ruledActivatedAbilityTargetPendingChanged(true, prompt);
            emitPendingAbilityTargetSelectionCount(actions, *state);
            state->emitLocalLog(prompt);
        } else {
            emit actions->ruledActivatedAbilityTargetPendingChanged(false, {});
            emit actions->ruledMultiTargetSelectionUpdated(0, 0, -1);
            actions->ruledPayment->continuePendingActivatedAbilityAfterChoice();
        }
        return true;
    }

    emit actions->ruledMultiTargetSelectionUpdated(
        ruledActivatedTargetSelectionCount(ability, group->groupIndex), group->minTargets,
        ruledTargetSelectionDisplayMaximum(*group));
    return true;
}

void RuledTargetUi::ensureRefreshConnection(RuledPlayerActions *actions)
{
    if (!actions || !actions->player || !actions->player->getGame()) {
        return;
    }
    RuledClientState *state = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!state) {
        return;
    }
    QObject::connect(state, &RuledClientState::legalActionsChanged, actions,
                     &RuledPlayerActions::reconcilePendingRuledTargetSelections, Qt::UniqueConnection);
}

void RuledTargetUi::reconcile(RuledPlayerActions *actions)
{
    if (!actions || !actions->player || !actions->player->getGame()) {
        return;
    }
    RuledClientState *state = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!state) {
        return;
    }
    const int localPlayerId = actions->player->getPlayerInfo()->getId();
    const bool spellHadTargets = !actions->pendingRuledSpellCast.selectedTargetOids.isEmpty();
    const int abilityTargetCountBefore = actions->pendingActivatedAbility.selectedTargets.size();
    const bool abilityWasTargeting = actions->pendingActivatedAbility.valid &&
                                     actions->pendingActivatedAbility.waitingForTarget;
    if (!reconcileRuledPendingTargets(actions->pendingRuledSpellCast, actions->pendingActivatedAbility, *state,
                                      localPlayerId)) {
        return;
    }

    if (actions->pendingActivatedAbility.restartAfterTargetInvalidation) {
        actions->ruledPayment->cancelPendingActivatedAbility();
        return;
    }

    auto &spell = actions->pendingRuledSpellCast;
    if (spell.valid && spell.waitingForTarget) {
        spell.inDamageAllocationMode = false;
        const auto group = currentRuledSpellTargetGroup(spell, *state);
        const QString prompt = ruledPendingSpellTargetPrompt(spell, *state);
        emit actions->ruledSpellTargetingChanged(true, prompt);
        if (group.has_value()) {
            emit actions->ruledMultiTargetSelectionUpdated(spell.selectedTargetOids.size(), group->minTargets,
                                                           ruledTargetSelectionDisplayMaximum(*group));
        }
        if (spellHadTargets) {
            state->emitLocalLog(actions->tr("A selected target is no longer legal. %1").arg(prompt));
        }
    }
    auto &ability = actions->pendingActivatedAbility;
    if (abilityWasTargeting && ability.valid && ability.waitingForTarget) {
        ability.waitingForTarget = true;
        ability.waitingForMana = false;
        const QString prompt = ruledPendingAbilityTargetPrompt(ability, *state);
        emit actions->ruledActivatedAbilityTargetPendingChanged(true, prompt);
        emitPendingAbilityTargetSelectionCount(actions, *state);
        if (ability.selectedTargets.size() < abilityTargetCountBefore) {
            state->emitLocalLog(actions->tr("The selected target is no longer legal. %1").arg(prompt));
        }
    }
    state->emitSpellTargetSelectionChanged();
    state->emitSpellDamageAllocationUiChanged();
}

RuledTargetClickEligibility RuledPlayerActions::ruledCardCostEligibility(CardItem *card) const
{
    auto *state = RuledActions::stateFor(player->getGame());
    if (!state || !card || !card->getZone() || !card->getOwner()) {
        return RuledTargetClickEligibility::NotTargeting;
    }
    const int owner = card->getOwner()->getPlayerInfo()->getId();
    const auto &zoneName = card->getZone()->getName();
    const auto zone = zoneName == ZoneNames::HAND    ? RuledCostChoiceZone::Hand
                      : zoneName == ZoneNames::GRAVE ? RuledCostChoiceZone::Graveyard
                                                     : RuledCostChoiceZone::Battlefield;
    quint32 id = 0;
    quint32 stableId = 0;
    std::optional<quint64> generation;
    if (zoneName == ZoneNames::HAND && owner == player->getPlayerInfo()->getId()) {
        const int slot = state->engineHandSlotForServerCard(owner, card->getId());
        if (slot >= 0) {
            id = static_cast<quint32>(slot);
            stableId = static_cast<quint32>(card->getId());
        } else {
            return isAwaitingRuledSpellCostSelection() || isAwaitingRuledAbilityCostSelection()
                       ? RuledTargetClickEligibility::Illegal
                       : RuledTargetClickEligibility::NotTargeting;
        }
    } else if (zoneName == ZoneNames::GRAVE && owner == player->getPlayerInfo()->getId()) {
        // The graveyard map is current, but carries no generation; the engine revalidates on submit.
        id = state->graveyardEngineOidForOwnedCard(owner, card->getId());
        stableId = id;
    } else if (zoneName == ZoneNames::TABLE) {
        id = state->engineOidForCardId(owner, card->getId());
        stableId = id;
        generation = state->abilitySourceGeneration(id);
    } else {
        return isAwaitingRuledSpellCostSelection() || isAwaitingRuledAbilityCostSelection()
                   ? RuledTargetClickEligibility::Illegal
                   : RuledTargetClickEligibility::NotTargeting;
    }
    if (isAwaitingRuledCounterGroupSelection()) {
        for (const auto &choice : pendingActivatedAbility.costChoices) {
            if (!choice.counterRemovalGroup || zoneName != ZoneNames::TABLE) {
                continue;
            }
            for (const auto &candidate : choice.counterRemovalGroup->candidates) {
                if (id != 0 && candidate.objectId == id && candidate.zoneChangeGeneration == generation) {
                    return RuledTargetClickEligibility::Legal;
                }
            }
        }
        return RuledTargetClickEligibility::Illegal;
    }
    const auto spell = ruledPendingCostCandidateEligibility(pendingRuledSpellCast, zone, id, stableId, generation);
    return spell != RuledTargetClickEligibility::NotTargeting
               ? spell
               : ruledPendingCostCandidateEligibility(pendingActivatedAbility, zone, id, stableId, generation);
}

RuledTargetClickEligibility RuledTargetUi::cardEligibility(const RuledPlayerActions *actions, CardItem *card)
{
    if (!actions || !actions->player || !actions->player->getGame()) {
        return RuledTargetClickEligibility::NotTargeting;
    }
    RuledClientState *state = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!state || !RuledActions::isRuledGame(actions->player->getGame())) {
        return RuledTargetClickEligibility::NotTargeting;
    }
    if (RuledActions::isPhasedOutCard(card)) {
        return RuledTargetClickEligibility::Illegal;
    }
    if (actions->pendingRuledSpellCast.valid && actions->pendingRuledSpellCast.waitingForCastCostObject) {
        if (!card || !card->getZone()) {
            return RuledTargetClickEligibility::Illegal;
        }
        const QString zoneName = card->getZone()->getName();
        if (zoneName == ZoneNames::HAND) {
            PlayerLogic *const handPlayer = card->getZone()->getPlayer();
            if (handPlayer != actions->player || !handPlayer->getPlayerInfo()) {
                return RuledTargetClickEligibility::Illegal;
            }
            const int handSlot =
                state->engineHandSlotForServerCard(handPlayer->getPlayerInfo()->getId(), card->getId());
            return handSlot < 0
                       ? RuledTargetClickEligibility::Illegal
                       : ruledCastCostObjectEligibility(actions->pendingRuledSpellCast,
                                                        RuledCastCostCandidateKind::Hand,
                                                        static_cast<quint32>(handSlot));
        }
        if (zoneName == ZoneNames::TABLE) {
            const int ownerPlayerId = card->getOwner() ? card->getOwner()->getPlayerInfo()->getId() : -1;
            const quint32 oid = state->engineOidForCardId(ownerPlayerId, card->getId());
            return oid == 0 ? RuledTargetClickEligibility::Illegal
                            : ruledCastCostObjectEligibility(actions->pendingRuledSpellCast,
                                                             RuledCastCostCandidateKind::Permanent, oid);
        }
        if (zoneName == ZoneNames::GRAVE || zoneName == ZoneNames::EXILE) {
            const quint32 oid = RuledActions::resolvePublicZoneObjectId(state, card);
            return oid == 0 ? RuledTargetClickEligibility::Illegal
                            : ruledCastCostObjectEligibility(actions->pendingRuledSpellCast,
                                                             zoneName == ZoneNames::GRAVE
                                                                 ? RuledCastCostCandidateKind::Graveyard
                                                                 : RuledCastCostCandidateKind::Exile,
                                                             oid);
        }
        return RuledTargetClickEligibility::Illegal;
    }
    RuledTargetCandidateKind kind = RuledTargetCandidateKind::Battlefield;
    quint32 oid = 0;
    if (card && card->getZone()) {
        const QString zoneName = card->getZone()->getName();
        const int ownerPlayerId = card->getOwner() ? card->getOwner()->getPlayerInfo()->getId() : -1;
        if (zoneName == ZoneNames::TABLE) {
            kind = RuledTargetCandidateKind::Battlefield;
            oid = state->engineOidForCardId(ownerPlayerId, card->getId());
        } else if (zoneName == ZoneNames::STACK) {
            kind = RuledTargetCandidateKind::Stack;
            oid = state->engineOidForCardId(ownerPlayerId, card->getId());
        } else if (zoneName == ZoneNames::GRAVE) {
            kind = RuledTargetCandidateKind::Graveyard;
            oid = RuledActions::resolvePublicZoneObjectId(state, card);
        } else if (zoneName == ZoneNames::EXILE) {
            kind = RuledTargetCandidateKind::Exile;
            oid = RuledActions::resolvePublicZoneObjectId(state, card);
        }
    }
    const auto eligibility = ::ruledPendingAbilityTargetClickEligibility(
        actions->pendingRuledSpellCast, actions->pendingActivatedAbility, *state, kind, oid,
        actions->player->getPlayerInfo()->getId());
    return oid == 0 && eligibility != RuledTargetClickEligibility::NotTargeting
               ? RuledTargetClickEligibility::Illegal
               : eligibility;
}

RuledTargetClickEligibility RuledTargetUi::playerEligibility(const RuledPlayerActions *actions, PlayerLogic *target)
{
    if (!actions || !actions->player || !actions->player->getGame()) {
        return RuledTargetClickEligibility::NotTargeting;
    }
    RuledClientState *state = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!state || !RuledActions::isRuledGame(actions->player->getGame())) {
        return RuledTargetClickEligibility::NotTargeting;
    }
    const int targetPlayerId = target ? target->getPlayerInfo()->getId() : -1;
    const auto eligibility = ::ruledPendingAbilityTargetClickEligibility(
        actions->pendingRuledSpellCast, actions->pendingActivatedAbility, *state, RuledTargetCandidateKind::Player,
        targetPlayerId >= 0 ? static_cast<quint32>(targetPlayerId) : 0,
        actions->player->getPlayerInfo()->getId());
    return targetPlayerId < 0 && eligibility != RuledTargetClickEligibility::NotTargeting
               ? RuledTargetClickEligibility::Illegal
               : eligibility;
}

bool RuledTargetUi::tryHandleRuledSpellTargetClick(RuledPlayerActions *actions, CardItem *card)
{
    if (!actions->pendingRuledSpellCast.valid || !actions->pendingRuledSpellCast.waitingForTarget) {
        return false;
    }
    if (RuledActions::isPhasedOutCard(card)) {
        return true;
    }
    if (RuledActions::gameplayInputLocked(actions->player->getGame())) {
        return true;
    }
    if (!card || !card->getZone()) {
        return true;
    }
    if (!RuledActions::isRuledGame(actions->player->getGame())) {
        actions->ruledPayment->clearPendingRuledSpellCast();
        return false;
    }

    const QString zoneName = card->getZone()->getName();
    const bool isOnBattlefield = (zoneName == ZoneNames::TABLE);
    const bool isOnStack = (zoneName == ZoneNames::STACK);
    const bool isOnGraveyard = (zoneName == ZoneNames::GRAVE);
    const bool isInExile = (zoneName == ZoneNames::EXILE);
    if (!isOnBattlefield && !isOnStack && !isOnGraveyard && !isInExile) {
        actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(RuledPlayerActions::tr(
            "Select a target on the battlefield or stack, or in a graveyard or exile, or press Cancel."));
        return true;
    }

    RuledClientState *handler = actions->player->getGame()->getGameEventHandler()->ruled();

    const int ownerPlayerId = card && card->getOwner() ? card->getOwner()->getPlayerInfo()->getId() : -1;
    quint32 targetOid = 0;
    if (isOnGraveyard) {
        // Graveyard cards are tracked via the GraveyardObjectMap (not the battlefield OID map),
        // and that map is keyed by owner: Server_Card ids repeat across players' zones, so a
        // spell that can read any graveyard (Reanimate) needs the owner to disambiguate.
        targetOid = handler ? handler->graveyardEngineOidForOwnedCard(ownerPlayerId, card->getId()) : 0;
    } else if (isInExile) {
        targetOid = handler ? handler->exileEngineOidForOwnedCard(ownerPlayerId, card->getId()) : 0;
    } else {
        targetOid = handler ? handler->engineOidForCardId(ownerPlayerId, card->getId()) : 0;
    }
    if (targetOid == 0) {
        actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(
            RuledPlayerActions::tr("That target is not selectable yet. Select another target or cancel %1.")
                .arg(actions->pendingRuledSpellCast.cardName));
        return true;
    }
    const auto activeGroup = currentRuledSpellTargetGroup(actions->pendingRuledSpellCast, *handler);
    const bool valid =
        activeGroup.has_value() && ruledTargetClickEligibility(actions->pendingRuledSpellCast,
                                                           actions->pendingActivatedAbility, *handler,
                                                           isOnBattlefield ? RuledTargetCandidateKind::Battlefield
                                                           : isOnGraveyard ? RuledTargetCandidateKind::Graveyard
                                                           : isInExile     ? RuledTargetCandidateKind::Exile
                                                                           : RuledTargetCandidateKind::Stack,
                                                           targetOid, actions->player->getPlayerInfo()->getId()) ==
                                      RuledTargetClickEligibility::Legal;
    if (!valid) {
        actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(
            RuledPlayerActions::tr("That is not a legal target for %1.").arg(actions->pendingRuledSpellCast.cardName));
        return true;
    }
    for (const int otherGroup : activeGroup->distinctFromGroupIndices) {
        if (actions->pendingRuledSpellCast.selectedTargetOidsByGroup.value(otherGroup).contains(targetOid)) {
            handler->emitLocalLog(RuledPlayerActions::tr("That object is already selected in a distinct target group."));
            return true;
        }
    }

    if (actions->ruledPayment->tryRequireSpellTargetCost(isOnBattlefield ? ruled::v1::TARGET_REF_KIND_PERMANENT
                                                         : isOnGraveyard ? ruled::v1::TARGET_REF_KIND_GRAVEYARD
                                                         : isInExile     ? ruled::v1::TARGET_REF_KIND_EXILE
                                                                         : ruled::v1::TARGET_REF_KIND_STACK,
                                                         targetOid, activeGroup->groupIndex))
        return true;

    if (actions->pendingRuledSpellCast.selectedTargetOids.contains(targetOid)) {
        actions->pendingRuledSpellCast.selectedTargetOids.removeOne(targetOid);
        const int chosen = actions->pendingRuledSpellCast.selectedTargetOids.size();
        actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(
            RuledPlayerActions::tr("Target deselected. %1 target(s) chosen for %2.")
                .arg(chosen)
                .arg(actions->pendingRuledSpellCast.cardName));
        emit actions->ruledMultiTargetSelectionUpdated(chosen, actions->pendingRuledSpellCast.minTargets,
                                                       actions->ruledPendingCast->effectiveDamageTargetsMax());
        actions->player->getGame()->getGameEventHandler()->ruled()->emitSpellTargetSelectionChanged();
        return true;
    }

    actions->pendingRuledSpellCast.selectedTargetOids.append(targetOid);

    // For DamageTargets with room for more targets, stay in targeting mode.
    // CR 601.2d: each target must receive >= 1 damage, so the true cap is the total damage (or
    // the engine's max_targets, whichever is smaller). Reaching it auto-advances to damage
    // allocation — matching Fire's fixed 2-target cap, so Fireball no longer needs a re-click.
    const int effMax = actions->ruledPendingCast->effectiveDamageTargetsMax();
    const int chosen = actions->pendingRuledSpellCast.selectedTargetOids.size();
    // effMax == 0 means "no cap" — reachable only for evenly-divided damage, where no per-target
    // minimum bounds the count. There is nothing to auto-advance on, so the player confirms
    // explicitly (click the spell again, or the Confirm Targets button).
    if (actions->pendingRuledSpellCast.maxTargets != 1 && (effMax <= 0 || chosen < effMax)) {
        actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(
            RuledPlayerActions::tr("Target %1%2 chosen for %3. Click another target, or click %3 again to confirm.")
                .arg(chosen)
                .arg(effMax > 0 ? QStringLiteral("/%1").arg(effMax) : QString())
                .arg(actions->pendingRuledSpellCast.cardName));
        emit actions->ruledMultiTargetSelectionUpdated(chosen, actions->pendingRuledSpellCast.minTargets, effMax);
        actions->player->getGame()->getGameEventHandler()->ruled()->emitSpellTargetSelectionChanged();
        return true;
    }

    return RuledTargetUi::finalizeTargetSelectionAndContinue(actions);
}

bool RuledTargetUi::isPlayerSelectedAsPendingSpellTarget(const RuledPlayerActions *actions, int playerId)
{
    return actions->ruledPendingCast->isTargetSelectedForPendingSpell(static_cast<quint32>(playerId));
}

void RuledTargetUi::confirmMultiTargetSelection(RuledPlayerActions *actions)
{
    if (ruledPendingTargetSelectionCanConfirm(actions->pendingRuledSpellCast)) {
        RuledTargetUi::finalizeTargetSelectionAndContinue(actions);
        return;
    }
    auto &ability = actions->pendingActivatedAbility;
    if (!ability.valid || !ability.waitingForTarget || !actions->player || !actions->player->getGame()) {
        return;
    }
    RuledClientState *state = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!state) {
        return;
    }
    const auto data = currentRuledPendingAbilityTargetData(ability, *state);
    if (!data || !ruledPendingActivatedTargetGroupCanConfirm(ability, *data)) {
        return;
    }
    const auto advance = ruledAdvancePendingActivatedTargetGroup(ability, *data, true);
    if (advance == RuledActivatedTargetAdvanceResult::Invalid) {
        return;
    }
    state->emitSpellTargetSelectionChanged();
    if (advance == RuledActivatedTargetAdvanceResult::NextGroup) {
        const QString prompt = ruledPendingAbilityTargetPrompt(ability, *state);
        emit actions->ruledActivatedAbilityTargetPendingChanged(true, prompt);
        emitPendingAbilityTargetSelectionCount(actions, *state);
        state->emitLocalLog(prompt);
        RuledActions::scene(actions->player)->update();
        return;
    }
    emit actions->ruledActivatedAbilityTargetPendingChanged(false, {});
    emit actions->ruledMultiTargetSelectionUpdated(0, 0, -1);
    RuledActions::scene(actions->player)->update();
    actions->ruledPayment->continuePendingActivatedAbilityAfterChoice();
}

bool RuledTargetUi::isAwaitingRuledPlayerTargetSelection(const RuledPlayerActions *actions)
{
    if (!actions->pendingRuledSpellCast.valid || !actions->pendingRuledSpellCast.waitingForTarget) {
        return false;
    }
    RuledClientState *handler = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!handler) {
        return false;
    }
    const auto group = currentRuledSpellTargetGroup(actions->pendingRuledSpellCast, *handler);
    return group.has_value() && !group->validPlayerIds.isEmpty();
}

bool RuledTargetUi::isAwaitingRuledAbilityOrTriggerPlayerTarget(const RuledPlayerActions *actions)
{
    if (actions->pendingActivatedAbility.valid && actions->pendingActivatedAbility.waitingForTarget) {
        return true;
    }
    RuledClientState *handler = actions->player->getGame()->getGameEventHandler()->ruled();
    return handler && (handler->hasPendingTriggerTarget() ||
                       handler->hasPendingChoiceOfKind(RuledClientState::ChoiceKind::CopyTarget));
}

bool RuledTargetUi::tryHandleRuledSpellTargetPlayerClick(RuledPlayerActions *actions, PlayerLogic *targetPlayer)
{
    if (!actions->pendingRuledSpellCast.valid || !actions->pendingRuledSpellCast.waitingForTarget) {
        return false;
    }
    if (RuledActions::gameplayInputLocked(actions->player->getGame())) {
        return true;
    }
    if (!targetPlayer || !RuledActions::isRuledGame(actions->player->getGame())) {
        actions->ruledPayment->clearPendingRuledSpellCast();
        return false;
    }

    if (!RuledTargetUi::isAwaitingRuledPlayerTargetSelection(actions)) {
        actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(
            RuledPlayerActions::tr("%1 does not target players.").arg(actions->pendingRuledSpellCast.cardName));
        return true;
    }

    const int targetPlayerId = targetPlayer->getPlayerInfo()->getId();
    if (targetPlayerId < 0) {
        return true;
    }

    RuledClientState *handler = actions->player->getGame()->getGameEventHandler()->ruled();
    const auto activeGroup = currentRuledSpellTargetGroup(actions->pendingRuledSpellCast, *handler);
    const bool legal =
        activeGroup.has_value() && activeGroup->validPlayerIds.contains(static_cast<quint32>(targetPlayerId));
    if (!legal) {
        actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(
            RuledPlayerActions::tr("%1 cannot target that player.").arg(actions->pendingRuledSpellCast.cardName));
        return true;
    }

    const quint32 targetOid = static_cast<quint32>(targetPlayerId);
    if (ruledTargetClickEligibility(actions->pendingRuledSpellCast, actions->pendingActivatedAbility, *handler,
                                    RuledTargetCandidateKind::Player, targetOid,
                                    actions->player->getPlayerInfo()->getId()) != RuledTargetClickEligibility::Legal) {
        return true;
    }
    for (const int otherGroup : activeGroup->distinctFromGroupIndices) {
        if (actions->pendingRuledSpellCast.selectedTargetOidsByGroup.value(otherGroup).contains(targetOid)) {
            handler->emitLocalLog(RuledPlayerActions::tr("That player is already selected in a distinct target group."));
            return true;
        }
    }
    if (actions->pendingRuledSpellCast.selectedTargetOids.contains(targetOid)) {
        actions->pendingRuledSpellCast.selectedTargetOids.removeOne(targetOid);
        const int chosen = actions->pendingRuledSpellCast.selectedTargetOids.size();
        actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(
            RuledPlayerActions::tr("Target deselected. %1 target(s) chosen for %2.")
                .arg(chosen)
                .arg(actions->pendingRuledSpellCast.cardName));
        emit actions->ruledMultiTargetSelectionUpdated(chosen, actions->pendingRuledSpellCast.minTargets,
                                                       actions->ruledPendingCast->effectiveDamageTargetsMax());
        actions->player->getGame()->getGameEventHandler()->ruled()->emitSpellTargetSelectionChanged();
        return true;
    }

    actions->pendingRuledSpellCast.selectedTargetOids.append(targetOid);

    // CR 601.2d: each target must receive >= 1 damage, so the true cap is the total damage (or
    // the engine's max_targets, whichever is smaller). Reaching it auto-advances to damage
    // allocation — matching Fire's fixed 2-target cap, so Fireball no longer needs a re-click.
    const int effMax = actions->ruledPendingCast->effectiveDamageTargetsMax();
    const int chosen = actions->pendingRuledSpellCast.selectedTargetOids.size();
    // effMax == 0 means "no cap" — reachable only for evenly-divided damage, where no per-target
    // minimum bounds the count. There is nothing to auto-advance on, so the player confirms
    // explicitly (click the spell again, or the Confirm Targets button).
    if (actions->pendingRuledSpellCast.maxTargets != 1 && (effMax <= 0 || chosen < effMax)) {
        actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(
            RuledPlayerActions::tr("Target %1%2 chosen for %3. Click another target, or click %3 again to confirm.")
                .arg(chosen)
                .arg(effMax > 0 ? QStringLiteral("/%1").arg(effMax) : QString())
                .arg(actions->pendingRuledSpellCast.cardName));
        emit actions->ruledMultiTargetSelectionUpdated(chosen, actions->pendingRuledSpellCast.minTargets, effMax);
        actions->player->getGame()->getGameEventHandler()->ruled()->emitSpellTargetSelectionChanged();
        return true;
    }

    return RuledTargetUi::finalizeTargetSelectionAndContinue(actions);
}

void RuledTargetUi::loadCurrentTargetGroup(RuledPlayerActions *actions)
{
    const auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    if (state)
        actions->ruledPendingCast->loadCurrentTargetGroup(*state);
}

bool RuledTargetUi::storeCurrentTargetGroupAndAdvance(RuledPlayerActions *actions)
{
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!state || !actions->ruledPendingCast->storeCurrentTargetGroupAndAdvance(*state))
        return false;
    const auto data = currentRuledSpellTargetData(actions->pendingRuledSpellCast, *state);
    const auto &next = data->groups.at(actions->pendingRuledSpellCast.activeTargetGroupPosition);
    const QString prompt = ruledPendingSpellTargetPrompt(actions->pendingRuledSpellCast, *state);
    emit actions->ruledSpellTargetingChanged(true, prompt);
    emit actions->ruledMultiTargetSelectionUpdated(actions->pendingRuledSpellCast.selectedTargetOids.size(),
                                                   next.minTargets, ruledTargetSelectionDisplayMaximum(next));
    state->emitLocalLog(prompt);
    state->emitSpellTargetSelectionChanged();
    RuledActions::scene(actions->player)->update();
    return true;
}

bool RuledTargetUi::storeCurrentModalTargetsAndAdvance(RuledPlayerActions *actions)
{
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!state || !actions->ruledPendingCast->storeCurrentModalTargetsAndAdvance(*state))
        return false;
    const auto &nextMode =
        actions->pendingRuledSpellCast.selectedModes.at(actions->pendingRuledSpellCast.activeModePosition);
    const QString prompt = ruledPendingSpellTargetPrompt(actions->pendingRuledSpellCast,
                                                         *actions->player->getGame()->getGameEventHandler()->ruled());
    emit actions->ruledSpellTargetingChanged(true, prompt);
    if (!nextMode.targets.groups.isEmpty()) {
        const auto &group = nextMode.targets.groups.first();
        emit actions->ruledMultiTargetSelectionUpdated(actions->pendingRuledSpellCast.selectedTargetOids.size(),
                                                       group.minTargets, ruledTargetSelectionDisplayMaximum(group));
    }
    actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(prompt);
    actions->player->getGame()->getGameEventHandler()->ruled()->emitSpellTargetSelectionChanged();
    RuledActions::scene(actions->player)->update();
    return true;
}

bool RuledTargetUi::finalizeTargetSelectionAndContinue(RuledPlayerActions *actions)
{
    auto *const handler = actions->player->getGame()->getGameEventHandler()->ruled();
    const bool counters =
        handler && RuledPendingCast::activeGroupDividesCounters(actions->pendingRuledSpellCast, *handler);
    const bool divides = counters || actions->pendingRuledSpellCast.isDamageTargets;
    if (!divides && RuledTargetUi::storeCurrentTargetGroupAndAdvance(actions)) {
        return true;
    }

    actions->pendingRuledSpellCast.waitingForTarget = false;
    emit actions->ruledSpellTargetingChanged(false, {});
    emit actions->ruledMultiTargetSelectionUpdated(0, 0, -1);
    RuledActions::scene(actions->player)->update();

    // CR 601.2f cost increases are finalized after every group and selected mode is stored below.
    // Divide damage or counters among the chosen targets interactively.
    if (counters) {
        const auto allocation = actions->ruledPendingCast->prepareSpellCounterAllocation(*handler);
        if (allocation == RuledPendingCast::DamageAllocationStep::Invalid) {
            handler->emitLocalLog(
                RuledPlayerActions::tr("Cannot put at least 1 counter on each target. Cast cancelled."));
            actions->ruledPayment->clearPendingRuledSpellCast();
            return true;
        }
        handler->emitSpellDamageAllocationUiChanged();
        if (allocation == RuledPendingCast::DamageAllocationStep::Allocating) {
            handler->emitLocalLog(RuledPlayerActions::tr("Distribute %1 counters among %2 targets (min 1 each). "
                                                         "Click to add, right-click to reduce. Confirm when done.")
                                      .arg(actions->pendingRuledSpellCast.damageAllocationTotal)
                                      .arg(actions->pendingRuledSpellCast.selectedTargetOids.size()));
            return true; // wait for the player to confirm via the prompt button
        }
        if (RuledTargetUi::storeCurrentTargetGroupAndAdvance(actions)) {
            return true;
        }
    } else if (actions->pendingRuledSpellCast.isDamageTargets) {
        const int total = actions->pendingRuledSpellCast.fixedDamage > 0 ? actions->pendingRuledSpellCast.fixedDamage
                                                                         : actions->pendingRuledSpellCast.xValue;
        const int numTargets = actions->pendingRuledSpellCast.selectedTargetOids.size();
        const auto allocation = actions->ruledPendingCast->prepareSpellDamageAllocation();
        if (allocation == RuledPendingCast::DamageAllocationStep::Invalid) {
            actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(
                RuledPlayerActions::tr(
                    "Cannot assign at least 1 damage to each target (%1 targets, %2 total). Cast cancelled.")
                    .arg(numTargets)
                    .arg(total));
            actions->ruledPayment->clearPendingRuledSpellCast();
            return true;
        }
        if (allocation == RuledPendingCast::DamageAllocationStep::Allocating) {
            actions->player->getGame()->getGameEventHandler()->ruled()->emitSpellDamageAllocationUiChanged();
            actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(
                RuledPlayerActions::tr("Assign %1 damage among %2 targets (min 1 each). "
                                  "Click to add, right-click to reduce. Confirm when done.")
                    .arg(total)
                    .arg(numTargets));
            return true; // wait for the player to confirm via the prompt button
        }
        if (RuledTargetUi::storeCurrentTargetGroupAndAdvance(actions)) {
            return true;
        }
    }

    actions->pendingRuledSpellCast.activeTargetGroupPosition = -1;

    if (RuledTargetUi::storeCurrentModalTargetsAndAdvance(actions)) {
        return true;
    }

    // CR 107.4d–f: front-load hybrid/Phyrexian choices.
    actions->ruledPayment->finalizePendingSpellManaCost();
    actions->ruledPayment->continuePendingSpellAfterChoice();
    return true;
}

int RuledTargetUi::spellDamageAllocationForPlayerId(const RuledPlayerActions *actions, int playerId)
{
    return actions->ruledPendingCast->spellDamageAllocationForOid(static_cast<quint32>(playerId));
}

bool RuledTargetUi::tryBumpSpellDamageAllocationForOid(RuledPlayerActions *actions, quint32 oid, int delta)
{
    const auto change = actions->ruledPendingCast->bumpSpellDamageAllocation(oid, delta);
    if (change == RuledPendingCast::DamageAllocationChange::Changed)
        actions->player->getGame()->getGameEventHandler()->ruled()->emitSpellDamageAllocationUiChanged();
    return change != RuledPendingCast::DamageAllocationChange::Unavailable;
}

bool RuledTargetUi::tryBumpSpellDamageAllocationForCard(RuledPlayerActions *actions, CardItem *card, int delta)
{
    if (!actions->ruledPendingCast->isInSpellDamageAllocationMode() || !card)
        return false;
    if (RuledActions::isPhasedOutCard(card)) {
        return true;
    }
    RuledClientState *handler = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!handler)
        return false;
    const int ownerPlayerId = card->getOwner() ? card->getOwner()->getPlayerInfo()->getId() : -1;
    const quint32 oid = handler->engineOidForCardId(ownerPlayerId, card->getId());
    if (oid == 0)
        return false;
    return RuledTargetUi::tryBumpSpellDamageAllocationForOid(actions, oid, delta);
}

bool RuledTargetUi::tryBumpSpellDamageAllocationForPlayer(RuledPlayerActions *actions, PlayerLogic *targetPlayer, int delta)
{
    if (!actions->ruledPendingCast->isInSpellDamageAllocationMode() || !targetPlayer)
        return false;
    return RuledTargetUi::tryBumpSpellDamageAllocationForOid(
        actions, static_cast<quint32>(targetPlayer->getPlayerInfo()->getId()), delta);
}

void RuledTargetUi::confirmSpellDamageAllocation(RuledPlayerActions *actions)
{
    if (!actions->ruledPendingCast->confirmSpellDamageAllocation())
        return;
    actions->player->getGame()->getGameEventHandler()->ruled()->emitSpellDamageAllocationUiChanged();

    if (RuledTargetUi::storeCurrentTargetGroupAndAdvance(actions))
        return;
    actions->pendingRuledSpellCast.activeTargetGroupPosition = -1;
    if (RuledTargetUi::storeCurrentModalTargetsAndAdvance(actions))
        return;
    actions->ruledPayment->finalizePendingSpellManaCost();
    actions->ruledPayment->continuePendingSpellAfterChoice();
}

bool RuledTargetUi::tryHandleRuledAbilityTargetClick(RuledPlayerActions *actions, CardItem *card)
{
    RuledClientState *handler = actions->player->getGame()->getGameEventHandler()->ruled();
    if (handler && handler->isEngineCommandPending()) {
        return true;
    }
    if (RuledActions::isPhasedOutCard(card)) {
        return true;
    }

    if (handler && handler->hasPendingChoiceOfKind(RuledClientState::ChoiceKind::Proliferate)) {
        if (!card || !card->getZone()) {
            return false;
        }
        if (card->getZone()->getName() != ZoneNames::TABLE) {
            handler->emitLocalLog(RuledPlayerActions::tr("Choose a highlighted permanent with counters."));
            return true;
        }
        const int ownerPlayerId = card->getOwner() ? card->getOwner()->getPlayerInfo()->getId() : -1;
        const quint32 objectId = handler->engineOidForCardId(ownerPlayerId, card->getId());
        if (objectId == 0 || !handler->isPendingChoiceCandidate(RuledClientState::ChoiceKind::Proliferate, objectId)) {
            handler->emitLocalLog(RuledPlayerActions::tr("That permanent is not an eligible Proliferate choice."));
            return true;
        }
        handler->toggleProliferateObject(objectId);
        return true;
    }

    if (actions->ruledPayment->tryHandlePriorityCostClick(card))
        return true;

    // CR 614.12 / 707.5: Clone's entering-as-copy choice is untargeted but uses the existing
    // engine-authoritative board click path.
    if (handler && handler->hasPendingChoiceOfKind(RuledClientState::ChoiceKind::PermanentChoice)) {
        if (!card || !card->getZone()) {
            return false;
        }
        if (card->getZone()->getName() != ZoneNames::TABLE) {
            handler->emitLocalLog(RuledPlayerActions::tr("Choose a permanent on the battlefield."));
            return true;
        }
        const int ownerPlayerId = card->getOwner() ? card->getOwner()->getPlayerInfo()->getId() : -1;
        const quint32 chosenOid = handler->engineOidForCardId(ownerPlayerId, card->getId());
        if (chosenOid == 0 ||
            !handler->isPendingChoiceCandidate(RuledClientState::ChoiceKind::PermanentChoice, chosenOid)) {
            handler->emitLocalLog(RuledPlayerActions::tr("That permanent is not a legal choice."));
            return true;
        }
        handler->submitPendingChoiceObject(chosenOid);
        return true;
    }

    if (handler && handler->hasPendingChoiceOfKind(RuledClientState::ChoiceKind::CopySource)) {
        if (!card || !card->getZone()) {
            return false;
        }
        if (card->getZone()->getName() != ZoneNames::TABLE) {
            handler->emitLocalLog(RuledPlayerActions::tr("Choose a creature on the battlefield for Clone to copy."));
            return true;
        }
        const int ownerPlayerId = card->getOwner() ? card->getOwner()->getPlayerInfo()->getId() : -1;
        const quint32 sourceOid = handler->engineOidForCardId(ownerPlayerId, card->getId());
        if (sourceOid == 0 || !handler->isPendingChoiceCandidate(RuledClientState::ChoiceKind::CopySource, sourceOid)) {
            handler->emitLocalLog(RuledPlayerActions::tr("That is not a creature Clone can copy."));
            return true;
        }
        handler->submitPendingChoiceObject(sourceOid);
        return true;
    }

    if (handler && handler->hasPendingChoiceOfKind(RuledClientState::ChoiceKind::AuraPermanent)) {
        if (!card || !card->getZone()) {
            return false;
        }
        if (card->getZone()->getName() != ZoneNames::TABLE) {
            handler->emitLocalLog(RuledPlayerActions::tr("Choose a permanent on the battlefield for the Aura to enchant."));
            return true;
        }
        const int ownerPlayerId = card->getOwner() ? card->getOwner()->getPlayerInfo()->getId() : -1;
        const quint32 recipientOid = handler->engineOidForCardId(ownerPlayerId, card->getId());
        if (recipientOid == 0 ||
            !handler->isPendingChoiceCandidate(RuledClientState::ChoiceKind::AuraPermanent, recipientOid)) {
            handler->emitLocalLog(RuledPlayerActions::tr("That permanent cannot be enchanted by the returning Aura."));
            return true;
        }
        handler->submitPendingChoiceObject(recipientOid);
        return true;
    }

    // Check pending copy target choice first (CR 707.10c: redirect targets for a spell copy).
    if (handler && handler->hasPendingChoiceOfKind(RuledClientState::ChoiceKind::CopyTarget)) {
        if (!card || !card->getZone()) {
            return false;
        }
        const QString zoneName = card->getZone()->getName();
        const bool isPublicPile = zoneName == ZoneNames::GRAVE || zoneName == ZoneNames::EXILE;
        if (zoneName != ZoneNames::TABLE && zoneName != ZoneNames::STACK && !isPublicPile) {
            handler->emitLocalLog(
                RuledPlayerActions::tr("Select a new target on the battlefield, stack, graveyard, or exile."));
            return true;
        }
        const int ownerPlayerId = card->getOwner() ? card->getOwner()->getPlayerInfo()->getId() : -1;
        const quint32 targetOid = isPublicPile ? RuledActions::resolvePublicZoneObjectId(handler, card)
                                               : handler->engineOidForCardId(ownerPlayerId, card->getId());
        if (targetOid == 0 || !handler->isPendingChoiceCandidate(RuledClientState::ChoiceKind::CopyTarget, targetOid)) {
            handler->emitLocalLog(RuledPlayerActions::tr("That is not a valid new target."));
            return true;
        }
        handler->submitPendingChoiceObject(targetOid);
        return true;
    }

    // Check pending legend-rule keep choice (CR 704.5j: click the legend to keep on the battlefield).
    if (handler && handler->hasPendingChoiceOfKind(RuledClientState::ChoiceKind::LegendKeep)) {
        if (!card || !card->getZone()) {
            return false;
        }
        if (card->getZone()->getName() != ZoneNames::TABLE) {
            handler->emitLocalLog(RuledPlayerActions::tr("Click the legendary permanent to keep on the battlefield."));
            return true;
        }
        const int ownerPlayerId = card->getOwner() ? card->getOwner()->getPlayerInfo()->getId() : -1;
        const quint32 keepOid = handler->engineOidForCardId(ownerPlayerId, card->getId());
        if (keepOid == 0 || !handler->isPendingChoiceCandidate(RuledClientState::ChoiceKind::LegendKeep, keepOid)) {
            handler->emitLocalLog(RuledPlayerActions::tr("That is not one of the legends you must choose between."));
            return true;
        }
        handler->submitPendingChoiceObject(keepOid);
        return true;
    }

    // Check pending trigger first (higher priority).
    if (handler && handler->hasPendingTriggerTarget()) {
        if (!card || !card->getZone()) {
            return false;
        }
        const QString zoneName = card->getZone()->getName();
        const bool triggerIsGraveyard = (zoneName == ZoneNames::GRAVE);
        const bool triggerIsExile = (zoneName == ZoneNames::EXILE);
        if (zoneName != ZoneNames::TABLE && zoneName != ZoneNames::STACK && !triggerIsGraveyard && !triggerIsExile) {
            return false;
        }
        const int ownerPlayerId = card->getOwner() ? card->getOwner()->getPlayerInfo()->getId() : -1;
        quint32 targetOid = 0;
        if (triggerIsGraveyard) {
            targetOid = handler->graveyardEngineOidForOwnedCard(ownerPlayerId, card->getId());
        } else if (triggerIsExile) {
            targetOid = handler->exileEngineOidForOwnedCard(ownerPlayerId, card->getId());
        } else {
            targetOid = handler->engineOidForCardId(ownerPlayerId, card->getId());
        }
        if (targetOid == 0) {
            return false;
        }
        const auto kind = triggerIsGraveyard             ? ruled::v1::TARGET_REF_KIND_GRAVEYARD
                          : triggerIsExile               ? ruled::v1::TARGET_REF_KIND_EXILE
                          : zoneName == ZoneNames::STACK ? ruled::v1::TARGET_REF_KIND_STACK
                                                         : ruled::v1::TARGET_REF_KIND_PERMANENT;
        if (!handler->stagePendingTriggerTarget(kind, targetOid, ownerPlayerId)) {
            handler->emitLocalLog(RuledPlayerActions::tr("That is not a legal target for the current target group."));
        }
        return true;
    }

    if (actions->ruledPayment->tryHandleAdditionalCostClick(card))
        return true;

    // Both choosers answer the same engine-owned target-group offer.
    if (handler->pendingAbilityActivation && !ruledActivationNestedChoice(*handler)) {
        const auto &pending = *handler->pendingAbilityActivation;
        if (pending.stage() == ruled::v1::ABILITY_ACTIVATION_STAGE_TARGET_SELECTION &&
            pending.deciding_player_id() == actions->player->getPlayerInfo()->getId()) {
            if (card && card->getZone() && card->getOwner() && card->getZone()->getName() == ZoneNames::TABLE) {
                const auto oid = handler->engineOidForCardId(card->getOwner()->getPlayerInfo()->getId(), card->getId());
                handler->stageAbilityActivationTarget(ruled::v1::TARGET_REF_KIND_PERMANENT, oid);
            }
            return true;
        }
    }
    // Check pending activated ability target.
    if (!actions->pendingActivatedAbility.valid || !actions->pendingActivatedAbility.waitingForTarget) {
        return false;
    }
    if (!card || !card->getZone()) {
        return false;
    }
    const QString zoneName = card->getZone()->getName();
    const bool isGraveyard = zoneName == ZoneNames::GRAVE;
    const bool isExile = zoneName == ZoneNames::EXILE;
    if (zoneName != ZoneNames::TABLE && zoneName != ZoneNames::STACK && !isGraveyard && !isExile) {
        return true;
    }
    const int ownerPlayerId = card->getOwner() ? card->getOwner()->getPlayerInfo()->getId() : -1;
    const quint32 targetOid = isGraveyard ? handler->graveyardEngineOidForOwnedCard(ownerPlayerId, card->getId())
                              : isExile   ? handler->exileEngineOidForOwnedCard(ownerPlayerId, card->getId())
                                          : handler->engineOidForCardId(ownerPlayerId, card->getId());
    if (targetOid == 0) {
        return true;
    }
    const RuledTargetCandidateKind kind = isGraveyard                    ? RuledTargetCandidateKind::Graveyard
                                          : isExile                      ? RuledTargetCandidateKind::Exile
                                          : zoneName == ZoneNames::STACK ? RuledTargetCandidateKind::Stack
                                                                         : RuledTargetCandidateKind::Battlefield;
    const quint64 generation = handler->battlefieldGenerationByOid.value(targetOid, 0);
    return RuledTargetUi::stageActivatedAbilityTargetClick(actions, handler, kind, targetOid, generation);
}

bool RuledTargetUi::tryHandleRuledAbilityTargetPlayerClick(RuledPlayerActions *actions, PlayerLogic *targetPlayer)
{
    RuledClientState *handler = actions->player->getGame()->getGameEventHandler()->ruled();
    if (handler && handler->isEngineCommandPending()) {
        return true;
    }

    if (handler && handler->hasPendingChoiceOfKind(RuledClientState::ChoiceKind::Proliferate)) {
        if (!targetPlayer) {
            return false;
        }
        const int playerId = targetPlayer->getPlayerInfo()->getId();
        if (playerId < 0 || !handler->isProliferatePlayerCandidate(static_cast<quint32>(playerId))) {
            handler->emitLocalLog(RuledPlayerActions::tr("That player is not an eligible Proliferate choice."));
            return true;
        }
        handler->toggleProliferatePlayer(static_cast<quint32>(playerId));
        return true;
    }

    if (handler && handler->hasPendingChoiceOfKind(RuledClientState::ChoiceKind::AttackingTokenDefender)) {
        if (!targetPlayer) {
            return false;
        }
        const int playerId = targetPlayer->getPlayerInfo()->getId();
        if (!handler->isLegalAttackPlayerDefender(playerId)) {
            handler->emitLocalLog(RuledPlayerActions::tr("That player is not a legal defender for the entering token."));
            return true;
        }
        handler->chooseAttackPlayerDefender(playerId);
        return true;
    }

    // Check pending copy target choice first (CR 707.10c: redirect targets for a spell copy).
    if (handler && handler->hasPendingChoiceOfKind(RuledClientState::ChoiceKind::CopyTarget)) {
        if (!targetPlayer) {
            return false;
        }
        const quint32 targetPlayerId = static_cast<quint32>(targetPlayer->getPlayerInfo()->getId());
        if (!handler->isPendingCopyTargetPlayerCandidate(targetPlayerId)) {
            handler->emitLocalLog(RuledPlayerActions::tr("That player is not a valid new target."));
            return true;
        }
        handler->submitPendingCopyTargetPlayer(targetPlayerId);
        return true;
    }

    if (handler && handler->hasPendingChoiceOfKind(RuledClientState::ChoiceKind::AuraPlayer)) {
        if (!targetPlayer) {
            return false;
        }
        const quint32 playerId = static_cast<quint32>(targetPlayer->getPlayerInfo()->getId());
        if (!handler->isPendingChoiceCandidate(RuledClientState::ChoiceKind::AuraPlayer, playerId)) {
            handler->emitLocalLog(RuledPlayerActions::tr("That player cannot be enchanted by the returning Aura."));
            return true;
        }
        handler->submitPendingChoiceObject(playerId);
        return true;
    }

    if (handler && handler->hasPendingChoiceOfKind(RuledClientState::ChoiceKind::BattleProtector)) {
        if (!targetPlayer) {
            return false;
        }
        const quint32 playerId = static_cast<quint32>(targetPlayer->getPlayerInfo()->getId());
        if (!handler->isPendingChoiceCandidate(RuledClientState::ChoiceKind::BattleProtector, playerId)) {
            handler->emitLocalLog(RuledPlayerActions::tr("That player cannot protect this Battle."));
            return true;
        }
        handler->submitPendingChoiceObject(playerId);
        return true;
    }

    if (handler && handler->hasPendingTriggerTarget()) {
        if (!targetPlayer) {
            return false;
        }
        const quint32 targetOid = static_cast<quint32>(targetPlayer->getPlayerInfo()->getId());
        if (!handler->stagePendingTriggerTarget(ruled::v1::TARGET_REF_KIND_PLAYER, targetOid,
                                                targetPlayer->getPlayerInfo()->getId())) {
            handler->emitLocalLog(RuledPlayerActions::tr("That player is not a legal target for the current target group."));
        }
        return true;
    }

    if (handler && handler->pendingAbilityActivation && !ruledActivationNestedChoice(*handler) &&
        handler->pendingAbilityActivation->stage() == ruled::v1::ABILITY_ACTIVATION_STAGE_TARGET_SELECTION &&
        handler->pendingAbilityActivation->deciding_player_id() == actions->player->getPlayerInfo()->getId()) {
        if (targetPlayer)
            handler->stageAbilityActivationTarget(ruled::v1::TARGET_REF_KIND_PLAYER,
                                                  static_cast<quint32>(targetPlayer->getPlayerInfo()->getId()));
        return true;
    }

    if (!actions->pendingActivatedAbility.valid || !actions->pendingActivatedAbility.waitingForTarget) {
        return false;
    }
    if (!targetPlayer) {
        return false;
    }
    const quint32 targetOid = static_cast<quint32>(targetPlayer->getPlayerInfo()->getId());
    return RuledTargetUi::stageActivatedAbilityTargetClick(actions, handler, RuledTargetCandidateKind::Player,
                                                           targetOid, 0);
}
