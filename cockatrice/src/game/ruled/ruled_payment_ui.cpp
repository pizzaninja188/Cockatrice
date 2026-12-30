#include "ruled_client_host.h"
#include "ruled_game_controller.h"
#include <libcockatrice/game/player/player_manager.h>
#include <libcockatrice/game/board/counter_state.h>
#include "ruled_client_ui.h"
#include "ruled_payment_ui.h"

#include "../../interface/widgets/tabs/tab_game.h"
#include <libcockatrice/game/abstract_game.h>
#include "../../game_graphics/board/abstract_counter.h"
#include "../../game_graphics/board/card_item.h"
#include <libcockatrice/game/game_event_handler.h>
#include <libcockatrice/game/player/player_logic.h>
#include "ruled_player_actions.h"
#include <libcockatrice/game/player/player_event_handler.h>
#include <libcockatrice/game/player/player_info.h>
#include <libcockatrice/game/zones/card_zone_logic.h>
#include "ruled_actions.h"
#include "ruled_activation.h"
#include "ruled_diagnostic_values.h"

#include <QCursor>
#include <QDialog>
#include <QDialogButtonBox>
#include <QFormLayout>
#include <QLabel>
#include <QMenu>
#include <QPainter>
#include <QPointer>
#include <QPushButton>
#include <QScopedValueRollback>
#include <QSpinBox>
#include <QTimer>
#include <algorithm>
#include <libcockatrice/utility/zone_names.h>

namespace
{
bool hasCounterGroupOffers(const PendingActivatedAbility &ability)
{
    return std::any_of(ability.costChoices.cbegin(), ability.costChoices.cend(), [](const auto &choice) {
        return choice.kind == RuledCostChoiceKind::RemoveCountersFromPermanents ||
               choice.counterRemovalGroup.has_value();
    });
}

bool hasCounterGroupPayment(const ruled::v1::PendingAbilityActivation &activation)
{
    return std::any_of(activation.cost_selections().begin(), activation.cost_selections().end(), [](const auto &choice) {
        return choice.has_counter_removal_group();
    });
}

bool isAcceptedCounterGroupPayment(const RuledClientState *state,
                                   const PendingActivatedAbility &ability,
                                   int actorPlayerId)
{
    if (!state || !ability.valid || ability.ownedBegin() || !ability.counterGroupConfirmed ||
        !ability.hasInitializedPayment() || ability.transactionId() == 0 || actorPlayerId < 0 ||
        ability.stage() != PendingActivatedAbility::Stage::Paying || ability.counterGroupContributions.isEmpty() ||
        !state->pendingAbilityActivation) {
        return false;
    }
    const auto &activation = *state->pendingAbilityActivation;
    return activation.transaction_id() == ability.transactionId() && activation.actor_player_id() == actorPlayerId &&
           activation.deciding_player_id() == actorPlayerId &&
           activation.stage() == ruled::v1::ABILITY_ACTIVATION_STAGE_PAYMENT && hasCounterGroupPayment(activation) &&
           ruledActivationCanPay(*state, actorPlayerId);
}

bool isUnacceptedCounterGroupActivation(const RuledClientState *state,
                                        const PendingActivatedAbility &ability,
                                        int actorPlayerId)
{
    if (ability.ownedBegin()) {
        return true;
    }
    if (!hasCounterGroupOffers(ability) && !ability.counterGroupConfirmed) {
        return false;
    }
    return !isAcceptedCounterGroupPayment(state, ability, actorPlayerId);
}

/// Asks how many counters each chosen creature gets. Empty when the player cancels.
std::optional<QVector<int>>
askCounterDivision(const RuledClientHost *host, const QString &cardName, int total, const QVector<quint32> &targetOids)
{
    QDialog dialog;
    dialog.setWindowTitle(cardName.isEmpty() ? RuledPlayerActions::tr("Distribute counters")
                                             : RuledPlayerActions::tr("Distribute counters — %1").arg(cardName));
    auto *layout = new QFormLayout(&dialog);
    layout->addRow(new QLabel(
        RuledPlayerActions::tr("Distribute %1 counters. Each chosen creature gets at least one.").arg(total), &dialog));
    QVector<QSpinBox *> rows;
    for (const quint32 oid : targetOids) {
        QString name = host->battlefieldCardName(oid);
        if (name.isEmpty())
            name = RuledPlayerActions::tr("Creature %1").arg(rows.size() + 1);
        auto *quantity = new QSpinBox(&dialog);
        quantity->setRange(1, total);
        quantity->setValue(1);
        layout->addRow(name, quantity);
        rows.append(quantity);
    }
    auto *buttons = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel, &dialog);
    layout->addRow(buttons);
    const auto updateTotal = [rows, buttons, total]() {
        qint64 sum = 0;
        for (const auto *row : rows)
            sum += row->value();
        buttons->button(QDialogButtonBox::Ok)->setEnabled(sum == total);
    };
    for (auto *row : rows)
        QObject::connect(row, qOverload<int>(&QSpinBox::valueChanged), &dialog, updateTotal);
    QObject::connect(buttons, &QDialogButtonBox::accepted, &dialog, &QDialog::accept);
    QObject::connect(buttons, &QDialogButtonBox::rejected, &dialog, &QDialog::reject);
    updateTotal();
    if (dialog.exec() != QDialog::Accepted)
        return std::nullopt;
    QVector<int> amounts;
    for (const auto *row : rows)
        amounts.append(row->value());
    return amounts;
}
} // namespace

bool RuledPaymentUi::resolvePendingAbilityCounterAllocation()
{
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    auto &pending = actions->pendingActivatedAbility;
    const auto data = state ? currentRuledPendingAbilityTargetData(pending, *state) : std::nullopt;
    const bool hasAmounts = std::any_of(pending.selectedTargets.cbegin(), pending.selectedTargets.cend(),
                                        [](const auto &target) { return target.ref.counter_amount() != 0; });
    if (!data || !data->counterAllocation) {
        if (hasAmounts) {
            cancelPendingActivatedAbility();
            return false;
        }
        return true;
    }
    if (!RuledPendingCast::sameAbilityCounterPrompt(pending, *data, pending, *data, *state)) {
        cancelPendingActivatedAbility();
        return false;
    }
    const auto step = actions->ruledPendingCast->prepareAbilityCounterAllocation(*data);
    if (step == RuledPendingCast::CounterAllocationStep::Invalid) {
        cancelPendingActivatedAbility();
        return false;
    }
    if (step == RuledPendingCast::CounterAllocationStep::Ready)
        return true;

    const PendingActivatedAbility captured = pending;
    QPointer<RuledPlayerActions> actionsGuard(actions);
    QVector<quint32> targetOids;
    for (const auto &target : captured.selectedTargets) {
        if (target.ref.group_index() == static_cast<quint32>(data->counterAllocation->groupIndex))
            targetOids.append(target.ref.object_id());
    }
    const auto amounts =
        askCounterDivision(RuledActions::host(actions->player->getGame()), captured.cardName,
                           data->counterAllocation->fixedTotal, targetOids);
    if (!actionsGuard)
        return false;
    auto *latestState = actionsGuard->player->getGame()->getGameEventHandler()->ruled();
    if (!latestState)
        return false;
    return actionsGuard->ruledPendingCast->applyAbilityCounterChoiceAfterPrompt(
        *latestState, captured, *data, amounts, [this]() { cancelPendingActivatedAbility(); });
}

RuledPaymentUi::RuledPaymentUi(RuledPlayerActions *value) : actions(value)
{
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    QObject::connect(state, &RuledClientState::triggerCounterDivisionRequested, actions, [this, state]() {
        if (!actions->player->getPlayerInfo()->getLocal())
            return;
        const auto division = state->pendingTriggerCounterDivision();
        if (!division)
            return;
        QPointer<RuledClientState> stateGuard(state);
        const auto amounts = askCounterDivision(RuledActions::host(actions->player->getGame()), {},
                                                division->total, division->targetOids);
        // The trigger is mandatory: cancelling only returns to choosing its targets.
        if (stateGuard && amounts)
            stateGuard->submitPendingTriggerCounterDivision(*division, *amounts);
    });
    QObject::connect(state, &RuledClientState::specialCastRequested, actions,
                     [this, state](quint32 oid, quint64 promptId) {
        if (!actions->player->getPlayerInfo()->getLocal())
            return;
        if (!state->isCurrentResolutionPrompt(promptId) || !state->pendingChoice.has_value() ||
            state->pendingChoice->resolutionPromptId != promptId)
            return;
        if (!state->hasPendingChoiceOfKind(RuledClientState::ChoiceKind::SpecialCast) ||
            !state->isPendingChoiceCandidate(RuledClientState::ChoiceKind::SpecialCast, oid))
            return;

        const auto sourceBinding = state->specialCastSourceForObject(oid);
        if (!sourceBinding)
            return;
        const auto source = sourceBinding->source;
        const int sourceIndex = sourceBinding->sourceIndex;
        struct SpecialOffer
        {
            RuledFaceOption face;
            bool isLand = false;
        };
        QVector<SpecialOffer> options;
        const auto castFaces = source == RuledCastSource::Hand
            ? state->handActionFaceOptions(ruled::v1::HAND_ACTION_CAST_SPELL, sourceIndex)
            : state->zoneActionFaceOptions(oid, source);
        for (const auto &face : castFaces)
            options.append({face, false});
        if (source == RuledCastSource::Exile) {
            for (const auto &face : state->zoneLandFaceOptions(oid, source))
                options.append({face, true});
        }
        std::sort(options.begin(), options.end(), [](const SpecialOffer &left, const SpecialOffer &right) {
            return std::tie(left.face.faceIndex, left.isLand) < std::tie(right.face.faceIndex, right.isLand);
        });
        if (options.isEmpty()) {
            state->emitLocalLog(RuledPlayerActions::tr("No legal cast or land play is available for that card."));
            return;
        }

        std::optional<SpecialOffer> selected;
        if (options.size() == 1) {
            selected = options.constFirst();
        } else {
            QMenu menu(RuledActions::tab(actions->player->getGame()));
            menu.setTitle(RuledPlayerActions::tr("Choose how to play the card"));
            QVector<QAction *> actionsByOption;
            actionsByOption.reserve(options.size());
            for (const auto &option : options) {
                actionsByOption.append(menu.addAction(
                    option.isLand ? RuledPlayerActions::tr("Play %1").arg(option.face.faceName)
                                  : RuledPendingCast::castMenuLabel(option.face, castFaces)));
            }
            const int index = actionsByOption.indexOf(menu.exec(QCursor::pos()));
            if (index < 0)
                return;
            selected = options.at(index);
        }

        if (!selected.has_value())
            return;
        if (!state->isCurrentResolutionPrompt(promptId) || !state->pendingChoice.has_value() ||
            state->pendingChoice->resolutionPromptId != promptId ||
            !state->isPendingChoiceCandidate(RuledClientState::ChoiceKind::SpecialCast, oid))
            return;
        const auto currentSource = state->specialCastSourceForObject(oid);
        if (!currentSource || currentSource->source != source || currentSource->sourceIndex != sourceIndex)
            return;
        const auto &offer = selected->face;
        if (!selected->isLand) {
            beginRuledSpellCast(nullptr, sourceIndex, offer.faceIndex, offer.faceName, offer.manaCost,
                                offer.genericCostReduction, source, offer.castMethod,
                                offer.castingPermissionId, offer.prototyped, promptId,
                                offer.zoneChangeGeneration, offer.alternativeCostSource);
            return;
        }

        const auto currentLandOffers = state->zoneLandFaceOptions(oid, RuledCastSource::Exile);
        if (std::none_of(currentLandOffers.cbegin(), currentLandOffers.cend(), [&offer](const auto &current) {
                return current.faceIndex == offer.faceIndex &&
                       current.zoneChangeGeneration == offer.zoneChangeGeneration;
            }))
            return;
        const RuledClientState::RuledPendingChoice restore = *state->pendingChoice;
        state->clearPendingChoiceOfKind(RuledClientState::ChoiceKind::SpecialCast);
        const auto submittedRevision = state->pendingChoiceRevision;
        ruled::v1::RuledCommand command;
        auto *play = command.mutable_play_land();
        play->mutable_source()->set_exile_object_id(oid);
        play->mutable_source()->set_expected_zone_change_generation(offer.zoneChangeGeneration);
        play->set_face_index(static_cast<quint32>(offer.faceIndex));
        play->set_resolution_prompt_id(promptId);
        RuledActions::sendRuledCommandExpectingAck(
            actions->player->getGame(), command,
            [clientState = QPointer<RuledClientState>(state), restore, submittedRevision](bool accepted) {
                if (clientState && !accepted && clientState->pendingChoiceRevision == submittedRevision &&
                    !clientState->pendingChoice.has_value()) {
                    clientState->setPendingChoice(restore);
                    emit clientState->combatStateChanged();
                }
            });
    });
    QObject::connect(state, &RuledClientState::paymentPreviewReceived, actions, [this] { received(); });
    QObject::connect(state, &RuledClientState::legalActionsChanged, actions, [this] {
        if (actions->player->getPlayerInfo()->getLocal()) {
            reconcileEnginePendingSpellCast();
            reconcileEnginePendingAbilityActivation();
            resumeAfterManaAbility();
            startOrRefresh();
        }
    });
    QObject::connect(state, &RuledClientState::sessionReset, actions, [this] {
        suspendedPayments.clear();
        actions->ruledPendingCast->clearSpell();
        actions->ruledPendingCast->clearAbility();
        clear();
    });
    QObject::connect(state, &RuledClientState::localActionAuthorityRevoked, actions, [this] {
        if (!actions->player->getPlayerInfo()->getLocal())
            return;
        suspendedPayments.clear();
        actions->manaPaymentCounterIds.clear();
        actions->midCastLandTapStack.clear();
        clearRestrictedManaPaymentSelections();
        actions->ruledPendingCast->clearAbility();
        clearPendingRuledSpellCast();
        emit actions->ruledActivatedAbilityTargetPendingChanged(false, {});
        emit actions->ruledAbilityActivationPendingChanged(false);
        emit actions->ruledAbilityCostPromptChanged();
        emit actions->ruledGraveyardCostSelectionChanged(false, 0, 0);
        emit actions->landTapUndoAvailableChanged(actions->landTapUndoCurrentlyAvailable());
    });
}

void RuledPaymentUi::reconcileEnginePendingSpellCast()
{
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    auto &local = actions->pendingRuledSpellCast;
    if (!state->pendingSpellCast.has_value()) {
        if (local.valid && (local.stage == PendingRuledSpellCast::Stage::Paying ||
                            local.stage == PendingRuledSpellCast::Stage::CommitPending ||
                            local.stage == PendingRuledSpellCast::Stage::CancelPending)) {
            clearPendingRuledSpellCast();
        }
        return;
    }

    const auto &engine = *state->pendingSpellCast;
    const auto suspended = std::find_if(suspendedPayments.begin(), suspendedPayments.end(), [&engine](auto &frame) {
        return frame.spell && frame.spell->engineTransactionId == engine.transaction_id();
    });
    if (suspended != suspendedPayments.end()) {
        suspended->spell->reservedObjectId = engine.reserved_object_id();
        suspended->spell->resolutionTimeOffer = engine.resolution_time_offer();
        suspended->spell->stage = PendingRuledSpellCast::Stage::Paying;
        return;
    }
    if (local.valid && local.engineTransactionId == engine.transaction_id()) {
        local.reservedObjectId = engine.reserved_object_id();
        local.resolutionTimeOffer = engine.resolution_time_offer();
        local.stage = PendingRuledSpellCast::Stage::Paying;
        local.submissionPending = false;
        return;
    }

    bool announcedHere = false;
    if (local.valid && local.stage == PendingRuledSpellCast::Stage::BeginPending && engine.has_announcement()) {
        const auto proposed = buildCommand(actions);
        announcedHere = proposed && proposed->has_begin_spell_cast() &&
                        proposed->begin_spell_cast().has_announcement() &&
                        proposed->begin_spell_cast().announcement().SerializeAsString() ==
                            engine.announcement().SerializeAsString();
    }
    if (!announcedHere) {
        clearPendingRuledSpellCast();
        auto &rebuilt = actions->ruledPendingCast->beginSpell();
        const auto &announcement = engine.announcement();
        rebuilt.faceIndex = static_cast<int>(announcement.face_index());
        rebuilt.xValue = static_cast<int>(announcement.x_value());
        rebuilt.castMethod = announcement.cast_method();
        rebuilt.prototyped = announcement.prototyped();
        if (announcement.has_alternative_cost_source()) {
            rebuilt.alternativeCostSource = RuledAlternativeCostSource{announcement.alternative_cost_source().object_id(),
                                                           announcement.alternative_cost_source().zone_change_generation()};
        }
        rebuilt.castingPermissionId =
            announcement.has_casting_permission_id() ? announcement.casting_permission_id() : 0;
        rebuilt.sourceZoneChangeGeneration =
            announcement.has_source() ? announcement.source().expected_zone_change_generation() : 0;
        if (announcement.has_source()) {
            switch (announcement.source().location_case()) {
                case ruled::v1::CastSource::kHandIndex:
                    rebuilt.source = RuledCastSource::Hand;
                    rebuilt.handIndex = static_cast<int>(announcement.source().hand_index());
                    break;
                case ruled::v1::CastSource::kGraveyardObjectId:
                    rebuilt.source = RuledCastSource::Graveyard;
                    rebuilt.handIndex = static_cast<int>(announcement.source().graveyard_object_id());
                    break;
                case ruled::v1::CastSource::kExileObjectId:
                    rebuilt.source = RuledCastSource::Exile;
                    rebuilt.handIndex = static_cast<int>(announcement.source().exile_object_id());
                    break;
                case ruled::v1::CastSource::kLibraryObjectId:
                    rebuilt.source = RuledCastSource::Library;
                    rebuilt.handIndex = static_cast<int>(announcement.source().library_object_id());
                    break;
                case ruled::v1::CastSource::kCommandZoneObjectId:
                    rebuilt.source = RuledCastSource::Command;
                    rebuilt.handIndex = static_cast<int>(announcement.source().command_zone_object_id());
                    break;
                default:
                    break;
            }
        }
        for (const auto &target : announcement.targets())
            rebuilt.selectedTargetOids.append(static_cast<quint32>(target.object_id()));
        for (const auto &mode : announcement.selected_modes()) {
            PendingRuledSpellCast::SelectedMode selected;
            selected.modeIndex = static_cast<int>(mode.mode_index());
            for (const auto &target : mode.targets())
                selected.selectedTargetOids.append(static_cast<quint32>(target.object_id()));
            rebuilt.selectedModes.append(std::move(selected));
        }
        for (const auto &flex : announcement.flex_payments())
            rebuilt.flexPayments.append(flex);
        rebuilt.remainingCost =
            RuledPendingCast::parseSimpleManaCost(QString::fromStdString(engine.locked_total_cost()));
        if (CardItem *card = RuledActions::findStackCardItemByEngineOid(
                actions->player->getGame(), static_cast<quint32>(engine.reserved_object_id()))) {
            rebuilt.cardName = card->getName();
        } else {
            rebuilt.cardName = RuledPlayerActions::tr("spell");
        }
    }

    local.engineTransactionId = static_cast<quint64>(engine.transaction_id());
    local.reservedObjectId = static_cast<quint32>(engine.reserved_object_id());
    local.resolutionTimeOffer = engine.resolution_time_offer();
    local.stage = PendingRuledSpellCast::Stage::Paying;
    local.submissionPending = false;
    emit actions->ruledSpellCastPendingChanged(true);
    emit actions->ruledSpellManaPromptChanged();
}

void RuledPaymentUi::reconcileEnginePendingAbilityActivation()
{
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    auto &local = actions->pendingActivatedAbility;
    const int actor = actions->player->getPlayerInfo()->getId();
    const auto &engine = state->pendingAbilityActivation;
    for (int i = suspendedPayments.size() - 1; i >= 0; --i) {
        auto &frame = suspendedPayments[i];
        if (!frame.ability || frame.ability->transactionId() == 0)
            continue;
        if (!engine || engine->actor_player_id() != actor ||
            engine->transaction_id() != frame.ability->transactionId()) {
            restoreOptimisticManaCounters(frame.payment.takeAllOptimisticManaCounterIds());
            suspendedPayments.removeAt(i);
        } else {
            ruledApplyActivationView(*frame.ability, *engine);
            return;
        }
    }
    if (local.ownedBegin()) {
        const auto update = actions->ruledPendingCast->reconcileCounterGroupBegin(
            engine ? &*engine : nullptr);
        if (update != RuledOwnedCounterGroupBeginUpdate::Accepted) {
            // A local Begin marker is an ownership fence. Even an ignored or stale helper result
            // cannot fall through to generic snapshot reconstruction.
            return;
        }
    }
    if (!engine || engine->actor_player_id() != actor) {
        if (local.valid && local.transactionId() != 0) {
            actions->ruledPendingCast->clearAbility();
            clear();
            emit actions->ruledActivatedAbilityTargetPendingChanged(false, {});
            emit actions->ruledAbilityActivationPendingChanged(false);
        }
        return;
    }
    if (local.valid && local.transactionId() == 0 && local.stage() != PendingActivatedAbility::Stage::BeginPending)
        return; // An inner mana ability owns this local draft while the outer payment is parked.
    if (!local.valid || (local.transactionId() != engine->transaction_id() &&
                         local.stage() != PendingActivatedAbility::Stage::BeginPending)) {
        clear();
        actions->ruledPendingCast->beginAbility();
        local.cardName = QString::fromStdString(engine->source_description());
    }
    ruledApplyActivationView(local, *engine);
    emit actions->ruledActivatedAbilityTargetPendingChanged(false, {});
    emit actions->ruledAbilityActivationPendingChanged(true);
    emit actions->ruledAbilityManaPromptChanged();
}

bool RuledPaymentUi::beginAbilityActivation()
{
    auto &local = actions->pendingActivatedAbility;
    if (hasCounterGroupOffers(local)) {
        if (local.ownedBegin()) {
            return true;
        }
        if (!local.valid || !local.counterGroupConfirmed || local.waitingForCost || local.waitingForTarget ||
            local.waitingForMana || local.stage() != PendingActivatedAbility::Stage::Announcing ||
            RuledActions::gameplayInputLocked(actions->player->getGame())) {
            return false;
        }
        auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
        if (!state) {
            return false;
        }
        const int actor = actions->player->getPlayerInfo()->getId();
        const auto owned = actions->ruledPendingCast->prepareCounterGroupBegin(
            *state, actor, local.fixedFlexPayments);
        if (!owned) {
            return false;
        }

        ruled::v1::RuledCommand command;
        command.mutable_begin_ability_activation()->CopyFrom(owned->announcement);
        const auto captured = *owned;
        const QPointer<RuledPlayerActions> actionsGuard(actions);
        RuledActions::sendRuledCommandExpectingAck(
            actions->player->getGame(), command, [this, actionsGuard, captured](bool accepted) {
                if (!actionsGuard) {
                    return;
                }
                auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
                auto *current = state && state->pendingAbilityActivation ? &*state->pendingAbilityActivation : nullptr;
                const auto update = actions->ruledPendingCast->acknowledgeCounterGroupBegin(captured, accepted, current);
                if (update == RuledOwnedCounterGroupBeginUpdate::Rejected) {
                    auto &retry = actions->pendingActivatedAbility;
                    if (retry.valid && retry.stage() == PendingActivatedAbility::Stage::Announcing &&
                        hasCounterGroupOffers(retry)) {
                        retry.waitingForCost = true;
                        retry.waitingForMana = false;
                    }
                    if (state) {
                        state->emitLocalLog(RuledPlayerActions::tr(
                            "The counter cost activation could not start. Its staged choices were kept; confirm again to retry."));
                    }
                    emit actions->ruledAbilityCostPromptChanged();
                    if (state) {
                        state->emitSpellTargetSelectionChanged();
                    }
                    return;
                }
                if (update == RuledOwnedCounterGroupBeginUpdate::Accepted) {
                    reconcileEnginePendingAbilityActivation();
                    startOrRefresh();
                }
                // Waiting and Ignored retain the owned marker and fence generic reconstruction.
                emit actions->ruledAbilityCostPromptChanged();
            });
        return true;
    }
    if (!local.valid || !local.chosenOpponentTargets || local.stage() != PendingActivatedAbility::Stage::Announcing ||
        !local.selectedTargets.isEmpty() ||
        RuledActions::gameplayInputLocked(actions->player->getGame()))
        return false;
    // CR 118.13a: choose the Phyrexian branch before sending the announcement.
    if (!resolvePendingAbilityFlexiblePips())
        return false;
    ruled::v1::RuledCommand command;
    auto *begin = command.mutable_begin_ability_activation();
    begin->set_source_object_id(local.permanentOid);
    begin->set_expected_zone_change_generation(local.expectedZoneChangeGeneration);
    begin->set_ability_index(static_cast<quint32>(local.abilityIndex));
    begin->set_source_zone(local.sourceZone);
    for (const auto &payment : local.flexPayments)
        *begin->add_flex_payments() = payment;
    local.beginOrdinaryAnnouncement();
    const auto source = local.permanentOid;
    const auto generation = local.expectedZoneChangeGeneration;
    const auto slot = local.abilityIndex;
    const auto draftId = local.draftId;
    RuledActions::sendRuledCommandExpectingAck(
        actions->player->getGame(), command, [this, source, generation, slot, draftId](bool accepted) {
            auto &current = actions->pendingActivatedAbility;
            if (!current.valid || current.permanentOid != source ||
                current.expectedZoneChangeGeneration != generation || current.abilityIndex != slot ||
                current.draftId != draftId)
                return;
            if (accepted) {
                reconcileEnginePendingAbilityActivation();
                startOrRefresh();
            } else if (current.stage() == PendingActivatedAbility::Stage::BeginPending &&
                       actions->ruledPendingCast->rejectOrdinaryAbilityBegin(draftId)) {
                actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(
                    RuledPlayerActions::tr("This activation could not start. Choose the ability again."));
                cancelPendingActivatedAbility();
            }
        });
    return true;
}

bool RuledPaymentUi::isStagingSpecialCast(const RuledClientState &state) const
{
    if (actions->pendingRuledSpellCast.valid && actions->pendingRuledSpellCast.resolutionTimeOffer)
        return true;
    if (RuledPendingCast::matchesSpecialCastOffer(actions->pendingRuledSpellCast, state))
        return true;
    return std::any_of(suspendedPayments.cbegin(), suspendedPayments.cend(), [&state](const auto &frame) {
        return frame.spell && RuledPendingCast::matchesSpecialCastOffer(*frame.spell, state);
    });
}

bool RuledPlayerActions::isStagingRuledSpecialCast(const RuledClientState &state) const
{
    return ruledPayment->isStagingSpecialCast(state);
}

RuledPaymentUi::Context RuledPaymentUi::context() const
{
    if (!RuledActions::isRuledGame(actions->player->getGame()) || !actions->player->getPlayerInfo()->getLocal())
        return Context::None;
    const auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    const auto &ability = actions->pendingActivatedAbility;
    if (ability.valid) {
        if (ability.ownedBegin()) {
            return Context::None;
        }
        if (hasCounterGroupOffers(ability) || ability.counterGroupConfirmed) {
            return isAcceptedCounterGroupPayment(state, ability, actions->player->getPlayerInfo()->getId())
                       ? Context::Ability
                       : Context::None;
        }
        if (ability.chosenOpponentTargets)
            return ability.stage() == PendingActivatedAbility::Stage::Paying && state->pendingAbilityActivation &&
                           state->pendingAbilityActivation->transaction_id() == ability.transactionId() &&
                           !ability.waitingForCost && !ability.waitingForTarget &&
                           ruledActivationCanPay(*state, actions->player->getPlayerInfo()->getId())
                       ? Context::Ability
                       : Context::None;
        if (state->pendingAbilityActivation && ruledActivationNestedChoice(*state))
            return Context::None;
        return !ability.waitingForTarget && !ability.waitingForCost ? Context::Ability : Context::None;
    }
    if (state->isResolutionPaymentActive())
        return Context::Resolution;
    if (state->pendingAttackDeclaration)
        return Context::Attack;
    const auto &p = actions->pendingRuledSpellCast;
    return p.valid && p.stage == PendingRuledSpellCast::Stage::Paying && p.engineTransactionId != 0 &&
                   !p.waitingForTarget && !p.waitingForCost && !p.waitingForCastCostObject &&
                   p.nextCastCostGroup >= p.castCostGroups.size()
               ? Context::Spell
               : Context::None;
}

bool RuledPaymentUi::applicable() const
{
    return context() != Context::None;
}

bool RuledPaymentUi::canRetryCounterGroupPayment() const
{
    const auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    const auto &ability = actions->pendingActivatedAbility;
    if (!state || !state->pendingAbilityActivation || !ability.valid || !ability.counterGroupConfirmed ||
        !ability.paymentFailed() || ability.ownedBegin() || !ability.hasInitializedPayment() ||
        ability.stage() != PendingActivatedAbility::Stage::Paying || ability.transactionId() == 0 ||
        state->isEngineCommandPending() || ruledActivationNestedChoice(*state) || !state->payment.active ||
        state->payment.pending || state->payment.submitting) {
        return false;
    }

    const auto &activation = *state->pendingAbilityActivation;
    const int localPlayerId = actions->player->getPlayerInfo()->getId();
    return localPlayerId >= 0 && activation.actor_player_id() == localPlayerId &&
           activation.deciding_player_id() == localPlayerId &&
           activation.stage() == ruled::v1::ABILITY_ACTIVATION_STAGE_PAYMENT &&
           activation.transaction_id() == ability.transactionId() && activation.revision() == ability.revision() &&
           hasCounterGroupPayment(activation);
}

std::optional<ruled::v1::RuledCommand> RuledPaymentUi::buildPaymentCommand() const
{
    switch (context()) {
        case Context::Spell:
            return buildCommand(actions);
        case Context::Ability:
            return buildActivationCommand(actions);
        case Context::Resolution: {
            const auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
            if (!state || !state->pendingChoice.has_value() ||
                !state->isCurrentResolutionPrompt(state->pendingChoice->resolutionPromptId))
                return std::nullopt;
            return state->payment.resolutionCommand(state->pendingChoice->resolutionPromptId);
        }
        case Context::Attack: {
            const auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
            if (!state->pendingAttackDeclaration)
                return std::nullopt;
            ruled::v1::RuledCommand command;
            auto *commit = command.mutable_commit_attack_declaration();
            commit->set_transaction_id(state->pendingAttackDeclaration->transaction_id());
            commit->set_expected_revision(state->pendingAttackDeclaration->revision());
            return command;
        }
        case Context::None:
            return std::nullopt;
    }
    return std::nullopt;
}

void RuledPaymentUi::changed()
{
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    emit actions->ruledSpellManaPromptChanged();
    emit actions->ruledAbilityManaPromptChanged();
    emit actions->ruledResolutionManaPromptChanged();
    state->emitSpellTargetSelectionChanged();
}

bool RuledPaymentUi::startOrRefresh()
{
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    const int localPlayerId = actions->player->getPlayerInfo()->getId();
    auto &ability = actions->pendingActivatedAbility;
    auto &model = state->payment;
    if (ability.paymentFailed()) {
        if (ruledInvalidateCounterGroupPaymentForRefresh(*state, ability, localPlayerId)) {
            schedule();
        }
        return true;
    }
    const bool acceptedGroupCandidate = ability.counterGroupConfirmed && ability.hasInitializedPayment();
    if (acceptedGroupCandidate && model.active) {
        if (ruledInvalidateCounterGroupPaymentForRefresh(*state, ability, localPlayerId)) {
            schedule();
        }
        return true;
    }
    if (!acceptedGroupCandidate && isUnacceptedCounterGroupActivation(state, ability, localPlayerId)) {
        return false;
    }
    if (actions->player->getPlayerInfo()->getLocal() && actions->pendingRuledSpellCast.valid &&
        actions->ruledPendingCast->resolutionChoiceBlocksSpell(*state)) {
        cancelPendingRuledSpellCast();
        return true;
    }
    const auto nextContext = context();
    if (nextContext == Context::None) {
        if (suspendedPayments.isEmpty() && !state->pendingAbilityActivation && !state->isResolutionPaymentActive() &&
            !state->pendingAttackDeclaration && activeContext != Context::None)
            clear();
        return false;
    }
    if (choosingLifePayment)
        return true;
    if (activeContext != nextContext) {
        // A rejected resolution command restores its parked model before emitting the prompt.
        if (!(activeContext == Context::None && nextContext == Context::Resolution && model.active))
            clear();
        model.queuedMana.clear();
        activeContext = nextContext;
    }
    if (nextContext == Context::Ability) {
        actions->pendingActivatedAbility.waitingForMana = true;
        emit actions->ruledAbilityActivationPendingChanged(true);
    }
    if (!model.active) {
        model.begin(nextContext != Context::Spell);
        if (nextContext == Context::Resolution) {
            const auto captured = *state->pendingChoice;
            const auto transaction = model.transaction();
            const auto cost = state->resolutionPaymentManaCost();
            QVector<RuledFlexPip> pips;
            for (const auto &pip : RuledPendingCast::parseFlexPips(cost))
                if (pip.phyrexian)
                    pips.append(pip);
            QVector<ruled::v1::FlexPipPayment> payments;
            if (!pips.isEmpty()) {
                QPointer<RuledPlayerActions> actionsGuard(actions);
                QScopedValueRollback<bool> guard(choosingLifePayment, true);
                QVector<int> alternatives;
                const bool accepted = promptFlexiblePipChoices(cost, captured.promptText, pips, alternatives);
                if (!actionsGuard)
                    return true;
                if (!model.active || model.transaction() != transaction ||
                    !state->isCurrentResolutionPrompt(captured.resolutionPromptId) || !state->pendingChoice ||
                    state->pendingChoice->resolutionPromptSemantics != captured.resolutionPromptSemantics) {
                    // A replacement offer may have arrived while the modal suppressed refresh.
                    QTimer::singleShot(0, actionsGuard, [this] { startOrRefresh(); });
                    return true;
                }
                if (!accepted) {
                    model.clear();
                    declineRuledResolutionPayment();
                    return true;
                }
                QMap<QChar, int> unusedCost;
                if (!RuledPendingCast::applyFlexChoicesToCost(unusedCost, payments, pips, alternatives)) {
                    model.clear();
                    declineRuledResolutionPayment();
                    return true;
                }
            }
            if (!model.bindResolutionChoices(captured.resolutionPromptId, payments))
                return true;
        }
        // Reuse the existing life-payment announcement. Hybrid mana remains flexible in the
        // authoritative preview; only Phyrexian life choices must be fixed before payment.
        QVector<RuledFlexPip> lifeChoices;
        const auto flexPips = nextContext == Context::Spell     ? actions->pendingRuledSpellCast.flexPips
                              : nextContext == Context::Ability ? actions->pendingActivatedAbility.flexPips
                                                                : QVector<RuledFlexPip>{};
        for (const auto &pip : flexPips)
            if (pip.phyrexian)
                lifeChoices.append(pip);
        if (!lifeChoices.isEmpty()) {
            const auto transaction = model.transaction();
            const auto capturedSpell = actions->pendingRuledSpellCast;
            const auto capturedAbility = actions->pendingActivatedAbility;
            QPointer<RuledPlayerActions> actionsGuard(actions);
            QScopedValueRollback<bool> guard(choosingLifePayment, true);
            QVector<int> alternatives;
            const bool accepted = promptFlexiblePipChoices(
                nextContext == Context::Spell
                    ? RuledPendingCast::formatRemainingCost(actions->pendingRuledSpellCast.remainingCost,
                                                            actions->pendingRuledSpellCast.flexPips)
                    : RuledPendingCast::formatRemainingCost(actions->pendingActivatedAbility.remainingCost,
                                                            actions->pendingActivatedAbility.flexPips),
                nextContext == Context::Spell ? actions->pendingRuledSpellCast.cardName
                                              : actions->pendingActivatedAbility.cardName,
                lifeChoices, alternatives);
            if (!actionsGuard || !applicable() || !model.active || model.transaction() != transaction ||
                (nextContext == Context::Spell
                    ? !RuledPendingCast::sameSpellFlexiblePrompt(capturedSpell, actionsGuard->pendingRuledSpellCast)
                    : !RuledPendingCast::sameAbilityFlexiblePrompt(capturedAbility, actionsGuard->pendingActivatedAbility)))
                return true;
            if (!accepted) {
                if (nextContext == Context::Spell)
                    cancelPendingRuledSpellCast();
                else
                    cancelPendingActivatedAbility();
                return true;
            }
            auto &fixed = nextContext == Context::Spell ? actions->pendingRuledSpellCast.remainingCost
                                                        : actions->pendingActivatedAbility.remainingCost;
            auto &payments = nextContext == Context::Spell ? actions->pendingRuledSpellCast.flexPayments
                                                           : actions->pendingActivatedAbility.flexPayments;
            auto chosenPips = lifeChoices;
            if (!RuledPendingCast::applyFlexChoicesToCost(fixed, payments, chosenPips, alternatives)) {
                if (nextContext == Context::Spell)
                    cancelPendingRuledSpellCast();
                else
                    cancelPendingActivatedAbility();
                return true;
            }
            auto &remaining = nextContext == Context::Spell ? actions->pendingRuledSpellCast.flexPips
                                                            : actions->pendingActivatedAbility.flexPips;
            remaining.erase(std::remove_if(remaining.begin(), remaining.end(), [&lifeChoices](const auto &pip) {
                return std::any_of(lifeChoices.cbegin(), lifeChoices.cend(), [&pip](const auto &selected) {
                    return selected.pipIndex == pip.pipIndex;
                });
            }), remaining.end());
        }
    }
    if (!model.submitting) {
        model.invalidate();
        schedule();
    }
    return true;
}

void RuledPaymentUi::schedule()
{
    if (queued)
        return;
    queued = true;
    QTimer::singleShot(0, actions, [this] {
        queued = false;
        query();
    });
}

void RuledPaymentUi::query()
{
    auto *game = actions->player->getGame();
    auto *state = game->getGameEventHandler()->ruled();
    const auto &ability = actions->pendingActivatedAbility;
    if (!state || ability.paymentFailed() ||
        isUnacceptedCounterGroupActivation(state, ability, actions->player->getPlayerInfo()->getId())) {
        return;
    }
    auto &model = state->payment;
    if (!applicable() || !model.active || model.submitting || RuledActions::gameplayInputLocked(game))
        return;
    const auto proposed = buildPaymentCommand();
    if (!proposed) {
        if (context() == Context::Ability)
            cancelPendingActivatedAbility();
        else if (context() == Context::Spell)
            cancelPendingRuledSpellCast();
        return;
    }
    ruled::v1::RuledCommand queryCommand;
    *queryCommand.mutable_preview_payment() = model.requestAction(*proposed);
    const auto transaction = queryCommand.preview_payment().transaction_id();
    const auto revision = queryCommand.preview_payment().revision();
    RuledActions::sendRuledCommandExpectingAck(game, queryCommand, [this, transaction, revision](bool accepted) {
        if (accepted)
            return;
        auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
        if (!state) {
            return;
        }
        auto &ability = actions->pendingActivatedAbility;
        ruled::v1::PaymentPreview failure;
        failure.set_transaction_id(transaction);
        failure.set_revision(revision);
        const bool groupedCandidate =
            ability.paymentFailed() || (ability.counterGroupConfirmed && ability.hasInitializedPayment());
        failure.set_error(groupedCandidate ? "Payment preview was rejected. Retry or cancel this activation."
                                           : "Payment preview was rejected. Cancel and try again.");
        if (groupedCandidate) {
            if (!ruledRecordCounterGroupPreviewFailure(*state, ability,
                                                       actions->player->getPlayerInfo()->getId(), &failure)) {
                return;
            }
            auto &current = state->payment;
            restoreOptimisticManaCounters(current.takeRetiredOptimisticManaCounterIds());
            changed();
            return;
        }
        if (!applicable())
            return;
        auto &current = state->payment;
        if (current.apply(failure)) {
            restoreOptimisticManaCounters(current.takeRetiredOptimisticManaCounterIds());
            changed();
        }
    });
    changed();
}

void RuledPaymentUi::received()
{
    auto *currentState = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!currentState)
        return;
    auto &ability = actions->pendingActivatedAbility;
    auto &model = currentState->payment;
    const bool groupedCandidate =
        ability.paymentFailed() || (ability.counterGroupConfirmed && ability.hasInitializedPayment());
    if (groupedCandidate && !model.view.valid()) {
        if (ruledRecordCounterGroupPreviewFailure(*currentState, ability,
                                                  actions->player->getPlayerInfo()->getId())) {
            restoreOptimisticManaCounters(model.takeRetiredOptimisticManaCounterIds());
            changed();
        }
        return;
    }
    if ((!groupedCandidate && isUnacceptedCounterGroupActivation(currentState, ability,
                                                                  actions->player->getPlayerInfo()->getId())) ||
        !applicable())
        return;
    auto *game = actions->player->getGame();
    restoreOptimisticManaCounters(model.takeRetiredOptimisticManaCounterIds());
    changed();
    if (model.pending || model.submitting || !model.view.valid())
        return;
    if (ability.paymentFailed()) {
        return;
    }
    if (model.view.selection_changed())
        game->getGameEventHandler()->ruled()->emitLocalLog(QString::fromStdString(model.view.error()));
    const auto action = model.nextPreviewAction(
        context() != Context::Resolution || !game->getGameEventHandler()->ruled()->isVariableManaContribution());
    if (action == RuledPayment::PreviewAction::Submit) {
        restoreOptimisticManaCounters(model.takeRetiredOptimisticManaCounterIds());
        const auto submittingContext = context();
        auto &ability = actions->pendingActivatedAbility;
        if (submittingContext == Context::Ability && ability.deferredReturnTappedCreature &&
            !ruledReturnTappedCreatureSelection(ability)) {
            if (!ability.costSelections.isEmpty()) {
                ability.costSelections.clear();
                ability.nextCostChoice = 0;
            }
            if (ability.costChoices.isEmpty() || ability.costChoices.first().candidateIds.isEmpty()) {
                ability.waitingForReturnTappedCreatureCandidate = true;
                ability.waitingForCost = false;
                ability.waitingForMana = true;
                const QString prompt = actions->pendingRuledAbilityCostPromptText();
                game->getGameEventHandler()->ruled()->emitLocalLog(prompt);
                emit actions->ruledAbilityCostPromptChanged();
                emit actions->ruledAbilityManaPromptChanged();
            } else {
                ability.waitingForReturnTappedCreatureCandidate = false;
                ability.waitingForCost = true;
                ability.waitingForMana = false;
                ability.nextCostChoice = 0;
                const auto &choice = ability.costChoices.first();
                const QString prompt = actions->pendingRuledAbilityCostPromptText();
                game->getGameEventHandler()->ruled()->emitLocalLog(prompt);
                emit actions->ruledAbilityCostPromptChanged();
                emit actions->ruledGraveyardCostSelectionChanged(
                    ruledCostZoneAccepts(choice.zone, RuledCostChoiceZone::Graveyard), choice.min, 0);
            }
            return;
        }
        if (submittingContext == Context::Resolution) {
            game->getGameEventHandler()->ruled()->payResolutionMana();
            return;
        }
        auto command = buildPaymentCommand();
        if (!command) {
            model.submitting = false;
            startOrRefresh();
            return;
        }
        if (submittingContext == Context::Ability && actions->pendingActivatedAbility.valid &&
            !actions->pendingActivatedAbility.beginCommit()) {
            model.submitting = false;
            schedule();
            return;
        }
        model.writePayment(*command);
        const auto transaction = model.transaction();
        if (submittingContext == Context::Spell && actions->pendingRuledSpellCast.valid)
            actions->pendingRuledSpellCast.stage = PendingRuledSpellCast::Stage::CommitPending;
        RuledActions::sendRuledCommandExpectingAck(
            game, *command, [this, transaction, submittingContext](bool accepted) {
                auto &current = actions->player->getGame()->getGameEventHandler()->ruled()->payment;
                if (current.transaction() != transaction)
                    return;
                if (accepted) {
                    if (submittingContext == Context::Spell) {
                        clearPendingRuledSpellCast();
                    } else if (submittingContext == Context::Ability) {
                        actions->ruledPendingCast->clearAbility();
                        clear();
                        emit actions->ruledAbilityActivationPendingChanged(false);
                        emit actions->ruledAbilityCostPromptChanged();
                        resumeAfterManaAbility();
                        changed();
                    } else if (submittingContext == Context::Attack) {
                        clear();
                        resumeAfterManaAbility();
                        changed();
                    }
                    actions->clearLandTapUndoStack();
                } else if (current.active) {
                    if (submittingContext == Context::Spell && actions->pendingRuledSpellCast.valid)
                        actions->pendingRuledSpellCast.stage = PendingRuledSpellCast::Stage::Paying;
                    current.submitting = false;
                    if (submittingContext == Context::Ability) {
                        auto &ability = actions->pendingActivatedAbility;
                        if (!ability.valid)
                            return;
                        auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
                        if (!state)
                            return;
                        const bool retryableCounterGroup =
                            ability.counterGroupConfirmed && ability.hasInitializedPayment();
                        ability.rejectCommit(retryableCounterGroup);
                        if (retryableCounterGroup) {
                            current.submitting = false;
                            current.view.set_error(
                                "Payment commit was rejected. Retry or cancel this activation.");
                            changed();
                            return;
                        }
                        if (ability.chosenOpponentTargets) {
                            if (!ruledPendingAbilitySourceStillCurrent(*state, ability)) {
                                cancelPendingActivatedAbility();
                                return;
                            }
                        } else {
                            if (!ruledPendingAbilitySourceStillCurrent(*state, ability)) {
                                cancelPendingActivatedAbility();
                                return;
                            }
                            reconcilePendingRuledTargetSelections();
                            if (!ability.valid)
                                return;
                            if (!ruledRejectedActivationCanRetry(ability)) {
                                cancelPendingActivatedAbility();
                                return;
                            }
                        }
                    }
                    schedule();
                }
            });
        return;
    }
    if (action == RuledPayment::PreviewAction::DrainQueuedMana) {
        const auto contribution = model.queuedMana.takeFirst();
        if (!model.payMana(contribution.symbol, contribution.groupId, contribution.counterId))
            restoreOptimisticManaCounters({contribution.counterId});
        schedule();
    }
}

bool RuledPaymentUi::payMana(const QString &name, quint32 groupId)
{
    if (!applicable())
        return false;
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    auto &model = state->payment;
    if (!model.active)
        model.begin(context() != Context::Spell);
    if (model.submitting)
        return true;
    const bool staged = stageMana(model, name, groupId);
    if (staged) {
        noteManualAcceptedCounterGroupPaymentEdit();
        schedule();
    }
    return staged;
}

void RuledPaymentUi::noteManualAcceptedCounterGroupPaymentEdit()
{
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    auto &ability = actions->pendingActivatedAbility;
    if (ability.paymentFailed() &&
        isAcceptedCounterGroupPayment(state, ability, actions->player->getPlayerInfo()->getId())) {
        ability.manualEdit();
    }
}

bool RuledPaymentUi::autoPayMana(const QString &name, int amount, quint32 groupId)
{
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!state)
        return false;
    auto &current = state->payment;
    auto *recipient =
        current.producedManaRecipient(suspendedPayments.isEmpty() ? nullptr : &suspendedPayments.last().payment);
    const PendingActivatedAbility *recipientAbility = nullptr;
    if (recipient == &current) {
        recipientAbility = &actions->pendingActivatedAbility;
    } else if (!suspendedPayments.isEmpty() && recipient == &suspendedPayments.last().payment &&
               suspendedPayments.last().ability) {
        recipientAbility = &*suspendedPayments.last().ability;
    }
    if (recipientAbility && recipientAbility->paymentFailed()) {
        return true;
    }
    if (!applicable() && suspendedPayments.isEmpty())
        return false;
    if (recipient)
        for (int i = 0; i < amount; ++i)
            if (!stageMana(*recipient, name, groupId))
                break;
    schedule();
    return true;
}

bool RuledPaymentUi::stageMana(RuledPayment &model, const QString &name, quint32 groupId)
{
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    QString symbol = name.trimmed().toUpper();
    if (symbol == QLatin1String("X"))
        symbol = QStringLiteral("C");
    if (symbol.size() != 1 || !QStringLiteral("WUBRGC").contains(symbol.at(0)))
        return false;
    int counterId = -1;
    if (groupId == 0) {
        for (auto it = actions->player->getCounters().constBegin(); it != actions->player->getCounters().constEnd();
             ++it) {
            if (it.value() && it.value()->getName().trimmed().compare(name.trimmed(), Qt::CaseInsensitive) == 0) {
                counterId = it.key();
                break;
            }
        }
        auto *counter = actions->player->getCounters().value(counterId, nullptr);
        if (!counter || counter->getValue() <= 0)
            return false;
        counter->setValue(counter->getValue() - 1);
    }
    if (!model.stageMana(symbol.at(0), groupId, counterId)) {
        restoreOptimisticManaCounters({counterId});
        return false;
    }
    return true;
}

bool RuledPaymentUi::click(CardItem *card, bool leftClick)
{
    if (!card || !applicable() || !card->getZone() || card->getZone()->getName() != ZoneNames::TABLE)
        return false;
    auto *currentState = actions->player->getGame()->getGameEventHandler()->ruled();
    const auto options = contributionOptions(card);
    if (options.isEmpty())
        return false;
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    const auto oid = state->engineOidForCardId(card->getOwner()->getPlayerInfo()->getId(), card->getId());
    const auto abilities = state->activatedAbilitiesForOid(oid);
    const bool hasManaAbility = std::any_of(abilities.cbegin(), abilities.cend(),
                                            [](const auto &ability) { return ability && ability->isManaAbility(); });
    // A candidate with a mana ability needs one combined menu on either mouse button. Candidates
    // without that ambiguity retain the fast left-click contribution toggle.
    if (!leftClick || hasManaAbility)
        return false;
    if (options.size() == 1)
        return contribute(card, options.constFirst().first);

    QMenu menu;
    for (const auto &[kind, label] : options) {
        auto *action = menu.addAction(label);
        action->setData(kind);
    }
    if (const auto *choice = menu.exec(QCursor::pos()))
        contribute(card, choice->data().toInt());
    return true;
}

QVector<QPair<int, QString>> RuledPaymentUi::contributionOptions(CardItem *card) const
{
    if (!card || !applicable() || !card->getOwner() || !card->getZone() ||
        card->getZone()->getName() != ZoneNames::TABLE)
        return {};
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    const auto oid = state->engineOidForCardId(card->getOwner()->getPlayerInfo()->getId(), card->getId());
    const auto &model = state->payment;
    if (model.selected(oid)) {
        for (const auto &object : model.selection.waterbend())
            if (object.object_id() == oid)
                return {{ruled::v1::OBJECT_PAYMENT_KIND_UNSPECIFIED, QObject::tr("Remove Waterbend contribution")}};
        return {{ruled::v1::OBJECT_PAYMENT_KIND_UNSPECIFIED, QObject::tr("Remove Convoke contribution")}};
    }
    const auto *candidate = model.candidate(oid);
    if (!candidate)
        return {};
    QVector<QPair<int, QString>> result;
    for (const int kind : candidate->options()) {
        const QString label = kind == ruled::v1::OBJECT_PAYMENT_KIND_WATERBEND
                                  ? QObject::tr("Waterbend — pay {1}")
                                  : QObject::tr("Convoke — pay %1").arg(RuledPayment::contributionLabel(kind));
        result.append({kind, label});
    }
    return result;
}

bool RuledPaymentUi::contribute(CardItem *card, int kind)
{
    if (!card || !card->getOwner() || !applicable())
        return false;
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    auto &model = state->payment;
    if (model.pending || model.submitting)
        return true;
    const auto oid = state->engineOidForCardId(card->getOwner()->getPlayerInfo()->getId(), card->getId());
    const bool changedSelection =
        kind == ruled::v1::OBJECT_PAYMENT_KIND_UNSPECIFIED ? model.remove(oid) : model.select(oid, kind);
    if (changedSelection) {
        noteManualAcceptedCounterGroupPaymentEdit();
        schedule();
        changed();
    }
    return true;
}

int RuledPaymentUi::optimisticManaCounterSpendCount(int counterId) const
{
    const auto &model = actions->player->getGame()->getGameEventHandler()->ruled()->payment;
    int count = model.optimisticManaCounterSpendCount(counterId);
    for (const auto &frame : suspendedPayments)
        count += frame.payment.optimisticManaCounterSpendCount(counterId);
    return count;
}

int RuledPaymentUi::restrictedManaSpendCount(quint32 groupId, QChar symbol) const
{
    const auto &model = actions->player->getGame()->getGameEventHandler()->ruled()->payment;
    int count = model.restrictedManaSpendCount(groupId, symbol);
    for (const auto &frame : suspendedPayments)
        count += frame.payment.restrictedManaSpendCount(groupId, symbol);
    return count;
}

void RuledPaymentUi::restoreOptimisticManaCounters(const QVector<int> &counterIds)
{
    for (const int counterId : counterIds)
        if (auto *counter = actions->player->getCounters().value(counterId, nullptr))
            counter->setValue(RuledActions::controller(actions->player->getGame())->restoreManaCounterDebit(
                actions->player->getPlayerInfo()->getId(), counterId, counter->getValue(), actions->ruledManaCounterOptimisticSpendCount(counterId)));
}

QString RuledPaymentUi::prompt() const
{
    if (!applicable())
        return {};
    const auto &model = actions->player->getGame()->getGameEventHandler()->ruled()->payment;
    if (!model.active)
        return {};
    const bool spell = context() == Context::Spell;
    const auto name = spell                           ? actions->pendingRuledSpellCast.cardName
                      : context() == Context::Ability ? actions->pendingActivatedAbility.cardName
                      : context() == Context::Attack  ? QObject::tr("attack declaration")
                                                      : QObject::tr("resolution payment");
    QString text =
        QObject::tr("Pay for %1: %2 remaining. ").arg(name, QString::fromStdString(model.view.remaining_cost()));
    if (model.view.candidates_size() > 0)
        text += spell ? QObject::tr("Click eligible creatures to contribute, or pay mana.")
                      : QObject::tr("Click eligible permanents to contribute, or pay mana.");
    else
        text += QObject::tr("Click mana counters to choose the exact payment.");
    if (model.pending)
        text += QObject::tr(" Checking payment…");
    if (!model.view.error().empty())
        text += QStringLiteral("\n") + QString::fromStdString(model.view.error());
    const auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    const auto &ability = actions->pendingActivatedAbility;
    if (context() == Context::Ability &&
        isAcceptedCounterGroupPayment(state, ability, actions->player->getPlayerInfo()->getId())) {
        const QString description = ability.abilityText.isEmpty() ? ability.cardName : ability.abilityText;
        const QString lockedLabel = ability.engineLockedCostLabel.isEmpty()
                                        ? QObject::tr("unavailable")
                                        : ability.engineLockedCostLabel;
        if (ability.paymentFailed()) {
            text = QObject::tr("%1\nLocked cost: %2\nPreview remaining: %3\nPayment did not complete. Confirm to retry or cancel this activation.")
                       .arg(description)
                       .arg(lockedLabel)
                       .arg(QString::fromStdString(model.view.remaining_cost()));
            if (!model.view.error().empty()) {
                text += QStringLiteral("\n") + QString::fromStdString(model.view.error());
            }
        } else {
            text = QObject::tr("%1\nLocked cost: %2\n%3").arg(description).arg(lockedLabel).arg(text);
        }
    }
    return text;
}

void RuledPaymentUi::clear()
{
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    auto &model = state->payment;
    QVector<int> optimisticCounterIds = model.takeAllOptimisticManaCounterIds();
    if (!model.submitting)
        restoreOptimisticManaCounters(optimisticCounterIds);
    activeContext = Context::None;
    if (!actions->player->getPlayerInfo()->getLocal())
        return;
    model.clear();
    state->emitSpellTargetSelectionChanged();
}

void RuledPaymentUi::suspendForManaAbility(quint32 oid, int abilityIndex)
{
    // Capture the live parent before moving its model. activeContext is reset while suspended,
    // but context() still identifies the engine's ResolutionPayment offer.
    const Context parentContext = context();
    if (parentContext == Context::None)
        return;
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    const auto ability = state->activatedAbilityForOid(oid, abilityIndex);
    if (!ability || !ability->isManaAbility())
        return;
    SuspendedPayment frame;
    frame.context = parentContext;
    if (parentContext == Context::Resolution) {
        frame.resolutionParent.promptId = state->resolutionPromptId;
        frame.resolutionParent.answerSemantics = state->resolutionPromptSemantics;
    }
    if (parentContext == Context::Spell) {
        frame.spell = actions->pendingRuledSpellCast;
        actions->pendingRuledSpellCast.valid = false;
    } else if (parentContext == Context::Ability) {
        frame.ability = actions->pendingActivatedAbility;
        actions->pendingActivatedAbility.valid = false;
    }
    frame.payment = state->payment.suspend();
    suspendedPayments.append(std::move(frame));
    activeContext = Context::None;
}

void RuledPaymentUi::resumeAfterManaAbility()
{
    if (suspendedPayments.isEmpty())
        return;
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    auto &top = suspendedPayments.last();
    if (top.context == Context::Resolution) {
        const auto decision = ruledResolutionPaymentResumeDecision(
            *state, top.resolutionParent, actions->pendingActivatedAbility.valid, top.payment.submitting);
        if (decision == RuledPaymentResumeDecision::Wait)
            return;
        if (decision == RuledPaymentResumeDecision::Discard) {
            const auto staleParent = top.resolutionParent;
            QVector<int> staleCounterIds;
            const auto hasSameReceipt = [&staleParent](const SuspendedPayment &frame) {
                return frame.context == Context::Resolution &&
                       frame.resolutionParent.promptId == staleParent.promptId &&
                       frame.resolutionParent.answerSemantics == staleParent.answerSemantics;
            };
            while (!suspendedPayments.isEmpty() && hasSameReceipt(suspendedPayments.last())) {
                auto stale = std::move(suspendedPayments.last());
                suspendedPayments.removeLast();
                staleCounterIds.append(stale.payment.takeAllOptimisticManaCounterIds());
                if (suspendedPayments.isEmpty() || !hasSameReceipt(suspendedPayments.last()))
                    break;
                const auto nextDecision = ruledResolutionPaymentResumeDecision(
                    *state, suspendedPayments.last().resolutionParent, actions->pendingActivatedAbility.valid,
                    suspendedPayments.last().payment.submitting);
                if (nextDecision != RuledPaymentResumeDecision::Discard)
                    break;
            }

            // Remove stale frames before recalculating optimistic debits. This preserves foreign
            // frames and prevents stale mana from being applied to the next payment offer.
            clear();
            restoreOptimisticManaCounters(staleCounterIds);
            if (suspendedPayments.isEmpty()) {
                startOrRefresh();
                changed();
                return;
            }

            const auto &remaining = suspendedPayments.last();
            if (remaining.context != Context::Resolution ||
                ruledResolutionPaymentResumeDecision(
                    *state, remaining.resolutionParent, actions->pendingActivatedAbility.valid,
                    remaining.payment.submitting) != RuledPaymentResumeDecision::Resume) {
                changed();
                return;
            }
            resumeAfterManaAbility();
            return;
        }
    } else if (ruledActivationNestedChoice(*state) || state->isEngineCommandPending() || state->payment.submitting ||
               actions->pendingActivatedAbility.valid) {
        // Preserve the existing suspension rules for spell, ability, and attack frames.
        return;
    }
    // Retire only the inner model's unpaid counter debits while the outer frame is still
    // present in the optimistic-spend accounting. Then restore that exact parked selection.
    clear();
    auto frame = suspendedPayments.takeLast();
    state->payment = std::move(frame.payment);
    state->payment.submitting = false;
    activeContext = frame.context;
    if (frame.spell) {
        actions->ruledPendingCast->spell = *frame.spell;
        emit actions->ruledSpellCastPendingChanged(true);
    }
    if (frame.ability) {
        actions->ruledPendingCast->ability = *frame.ability;
        emit actions->ruledAbilityActivationPendingChanged(true);
    }
    const auto &restoredAbility = actions->pendingActivatedAbility;
    if (!restoredAbility.paymentFailed() &&
        !(restoredAbility.counterGroupConfirmed && restoredAbility.hasInitializedPayment())) {
        state->payment.invalidate();
    }
    startOrRefresh();
    changed();
}

void RuledPaymentUi::paint(CardItem *card, QPainter *painter)
{
    if (!card || !card->getOwner() || !card->getZone() || card->getZone()->getName() != ZoneNames::TABLE)
        return;
    auto *game = card->getOwner()->getGame();
    if (!RuledActions::isRuledGame(game))
        return;
    auto *state = game->getGameEventHandler()->ruled();
    if (!state)
        return;
    const auto &model = state->payment;
    const auto oid = state->engineOidForCardId(card->getOwner()->getPlayerInfo()->getId(), card->getId());
    const quint64 generation = oid == 0 ? 0 : state->abilitySourceGeneration(oid);
    auto *manager = game->getPlayerManager();
    auto *localPlayer = manager ? manager->getPlayers().value(manager->getLocalPlayerId(), nullptr) : nullptr;
    if (!localPlayer || !RuledActions::actions(localPlayer))
        return;
    const auto &ability = RuledActions::actions(localPlayer)->pendingActivatedAbility;
    const int localActorId = localPlayer->getPlayerInfo()->getId();
    const bool acceptedGroup = ability.valid && ability.counterGroupConfirmed && ability.hasInitializedPayment() &&
                               ability.transactionId() != 0 && state->pendingAbilityActivation &&
                               state->pendingAbilityActivation->transaction_id() == ability.transactionId() &&
                               state->pendingAbilityActivation->actor_player_id() == localActorId &&
                               hasCounterGroupPayment(*state->pendingAbilityActivation);
    const bool draftGroup = ability.valid && ability.stage() == PendingActivatedAbility::Stage::Announcing &&
                            hasCounterGroupOffers(ability);
    if (oid != 0 && (acceptedGroup || draftGroup)) {
        QStringList contributionLabels;
        bool selected = false;
        for (const auto &row : ability.counterGroupContributions) {
            if (row.objectId != oid || row.zoneChangeGeneration != generation) {
                continue;
            }
            selected = true;
            const QString quantity = row.counterLabel.isEmpty()
                                         ? QObject::tr("%1 counters — type unavailable")
                                               .arg(static_cast<qulonglong>(row.count))
                                         : QObject::tr("%1 × %2")
                                               .arg(static_cast<qulonglong>(row.count))
                                               .arg(row.counterLabel);
            contributionLabels.append(QObject::tr("Component %1: %2").arg(row.costIndex + 1).arg(quantity));
        }

        bool candidate = false;
        if (draftGroup) {
            for (const auto &choice : ability.costChoices) {
                if (!choice.counterRemovalGroup) {
                    continue;
                }
                const auto offered = std::find_if(choice.counterRemovalGroup->candidates.cbegin(),
                                                  choice.counterRemovalGroup->candidates.cend(),
                                                  [oid, generation](const auto &entry) {
                                                      return entry.objectId == oid &&
                                                             entry.zoneChangeGeneration == generation;
                                                  });
                if (offered != choice.counterRemovalGroup->candidates.cend()) {
                    candidate = true;
                    break;
                }
            }
        }
        if (selected || candidate) {
            painter->save();
            painter->setPen(QPen(QColor(0, 190, 210), selected ? 4 : 2,
                                 selected ? Qt::SolidLine : Qt::DashLine));
            painter->setBrush(Qt::NoBrush);
            const auto rect = card->boundingRect().adjusted(5, 5, -5, -5);
            painter->drawRoundedRect(rect, 4, 4);
            if (selected) {
                const QString annotation = contributionLabels.join(QStringLiteral(" · "));
                const qreal labelHeight = std::min<qreal>(rect.height(), 18.0 * contributionLabels.size());
                const auto labelRect = QRectF(rect.left(), rect.bottom() - labelHeight, rect.width(), labelHeight);
                painter->setPen(Qt::white);
                painter->fillRect(labelRect, QColor(0, 80, 90, 230));
                painter->drawText(labelRect, Qt::AlignLeft | Qt::AlignVCenter | Qt::TextWordWrap, annotation);
            }
            painter->restore();
        }
    }
    if (!model.active)
        return;
    const bool selected = model.selected(oid);
    if (!selected && !model.candidate(oid))
        return;
    painter->save();
    painter->setPen(QPen(QColor(0, 190, 210), selected ? 4 : 2, selected ? Qt::SolidLine : Qt::DashLine));
    painter->setBrush(Qt::NoBrush);
    const auto rect = card->boundingRect().adjusted(5, 5, -5, -5);
    painter->drawRoundedRect(rect, 4, 4);
    if (selected)
        for (const auto &c : model.selection.convoke()) {
            if (c.object().object_id() != oid)
                continue;
            painter->setPen(Qt::white);
            const auto labelRect = QRectF(rect.left(), rect.bottom() - 20, rect.width(), 20);
            painter->fillRect(labelRect, QColor(0, 80, 90, 230));
            painter->drawText(labelRect, Qt::AlignCenter,
                              QObject::tr("Convoke %1").arg(RuledPayment::contributionLabel(c.kind())));
        }
    for (const auto &object : model.selection.waterbend()) {
        if (object.object_id() != oid)
            continue;
        painter->setPen(Qt::white);
        const auto labelRect = QRectF(rect.left(), rect.bottom() - 20, rect.width(), 20);
        painter->fillRect(labelRect, QColor(0, 80, 90, 230));
        painter->drawText(labelRect, Qt::AlignCenter, QObject::tr("Waterbend {1}"));
    }
    painter->restore();
}

std::optional<ruled::v1::RuledCommand> RuledPaymentUi::buildCommand(RuledPlayerActions *actions)
{
    const auto &pendingRuledSpellCast = actions->pendingRuledSpellCast;
    auto *player = actions->player;
    ruled::v1::RuledCommand ruledCommand;
    if (pendingRuledSpellCast.engineTransactionId != 0) {
        ruledCommand.mutable_commit_spell_cast()->set_transaction_id(pendingRuledSpellCast.engineTransactionId);
        return ruledCommand;
    }
    auto *cast = ruledCommand.mutable_begin_spell_cast()->mutable_announcement();
    cast->set_cast_method(pendingRuledSpellCast.castMethod);
    cast->set_prototyped(pendingRuledSpellCast.prototyped);
    if (pendingRuledSpellCast.alternativeCostSource) {
        cast->mutable_alternative_cost_source()->set_object_id(pendingRuledSpellCast.alternativeCostSource->objectId);
        cast->mutable_alternative_cost_source()->set_zone_change_generation(
            pendingRuledSpellCast.alternativeCostSource->zoneChangeGeneration);
    }
    if (pendingRuledSpellCast.castingPermissionId != 0) {
        cast->set_casting_permission_id(pendingRuledSpellCast.castingPermissionId);
    }
    auto *source = cast->mutable_source();
    if (pendingRuledSpellCast.source != RuledCastSource::Hand)
        source->set_expected_zone_change_generation(pendingRuledSpellCast.sourceZoneChangeGeneration);
    switch (pendingRuledSpellCast.source) {
        case RuledCastSource::Hand:
            source->set_hand_index(static_cast<quint32>(pendingRuledSpellCast.handIndex));
            break;
        case RuledCastSource::Graveyard:
            source->set_graveyard_object_id(static_cast<quint32>(pendingRuledSpellCast.handIndex));
            break;
        case RuledCastSource::Exile:
            source->set_exile_object_id(static_cast<quint32>(pendingRuledSpellCast.handIndex));
            break;
        case RuledCastSource::Library:
            source->set_library_object_id(static_cast<quint32>(pendingRuledSpellCast.handIndex));
            break;
        case RuledCastSource::Command:
            source->set_command_zone_object_id(static_cast<quint32>(pendingRuledSpellCast.handIndex));
            break;
    }
    cast->set_x_value(static_cast<quint32>(pendingRuledSpellCast.xValue));
    // CR 709/712/715: which face of a multi-face card to cast (0 for single-face cards).
    cast->set_face_index(static_cast<quint32>(pendingRuledSpellCast.faceIndex));
    RuledClientState *const handler = player->getGame()->getGameEventHandler()->ruled();
    const int localPlayerId = player->getPlayerInfo()->getId();
    if (pendingRuledSpellCast.selectedModes.isEmpty()) {
        const auto targetData =
            handler ? handler->spellTargetData(pendingRuledSpellCast.handIndex, pendingRuledSpellCast.faceIndex,
                                               pendingRuledSpellCast.source)
                    : RuledSpellTargetData{};
        for (int groupIndex = 0; groupIndex < pendingRuledSpellCast.selectedTargetOidsByGroup.size(); ++groupIndex) {
            const auto &oids = pendingRuledSpellCast.selectedTargetOidsByGroup.at(groupIndex);
            const auto &damages = pendingRuledSpellCast.selectedTargetDamagesByGroup.value(groupIndex);
            const auto group = targetData.groups.value(groupIndex);
            for (int i = 0; i < oids.size(); ++i) {
                auto *target = cast->add_targets();
                target->set_object_id(oids.at(i));
                target->set_group_index(static_cast<quint32>(groupIndex));
                target->set_kind(ruledTargetRefKind(group, oids.at(i), localPlayerId));
                if (i < damages.size()) {
                    target->set_damage_amount(damages.at(i));
                }
            }
        }
    } else {
        for (const auto &mode : pendingRuledSpellCast.selectedModes) {
            auto *selectedMode = cast->add_selected_modes();
            selectedMode->set_mode_index(static_cast<quint32>(mode.modeIndex));
            for (int groupIndex = 0; groupIndex < mode.selectedTargetOidsByGroup.size(); ++groupIndex) {
                const auto &oids = mode.selectedTargetOidsByGroup.at(groupIndex);
                const auto &damages = mode.selectedTargetDamagesByGroup.value(groupIndex);
                for (int i = 0; i < oids.size(); ++i) {
                    auto *target = selectedMode->add_targets();
                    target->set_object_id(oids.at(i));
                    target->set_group_index(static_cast<quint32>(groupIndex));
                    target->set_kind(
                        ruledTargetRefKind(mode.targets.groups.value(groupIndex), oids.at(i), localPlayerId));
                    if (i < damages.size()) {
                        target->set_damage_amount(damages.at(i));
                    }
                }
            }
        }
    }
    // CR 107.4f: exact announced Phyrexian color/life branches.
    for (const auto &payment : pendingRuledSpellCast.flexPayments)
        *cast->add_flex_payments() = payment;
    for (const auto &selection : pendingRuledSpellCast.costSelections) {
        auto *costSelection = cast->add_cost_selections();
        costSelection->set_cost_index(static_cast<quint32>(selection.costIndex));
        if (selection.zone == RuledCostChoiceZone::Hand) {
            const int handSlot = handler ? handler->engineHandSlotForServerCard(
                                               localPlayerId, static_cast<int>(selection.selectedIds.value(0)))
                                         : -1;
            if (handSlot < 0) {
                return std::nullopt;
            }
            costSelection->set_hand_index(static_cast<quint32>(handSlot));
        } else if (selection.zone == RuledCostChoiceZone::Graveyard) {
            ruledWriteCostObjectRefs(selection, *costSelection);
        } else if (const auto choice = std::find_if(
                       pendingRuledSpellCast.costChoices.cbegin(), pendingRuledSpellCast.costChoices.cend(),
                       [&selection](const auto &entry) { return entry.costIndex == selection.costIndex; });
                   choice != pendingRuledSpellCast.costChoices.cend() && ruledCostUsesObjectRefs(*choice)) {
            ruledWriteCostObjectRefs(selection, *costSelection);
        } else {
            costSelection->set_permanent_id(selection.selectedIds.value(0));
        }
    }
    for (const auto &selection : pendingRuledSpellCast.castCostSelections) {
        auto *castSelection = cast->add_cast_cost_group_selections();
        castSelection->set_group_index(static_cast<quint32>(selection.groupIndex));
        castSelection->set_option_index(static_cast<quint32>(selection.optionIndex));
        if (selection.repetitions)
            castSelection->set_repetitions(*selection.repetitions);
        if (selection.objectKind == RuledPendingCastCostSelection::ObjectKind::Hand) {
            const int handSlot =
                handler ? handler->engineHandSlotForServerCard(localPlayerId, static_cast<int>(selection.selectedId))
                        : -1;
            if (handSlot < 0) {
                return std::nullopt;
            }
            castSelection->set_hand_index(static_cast<quint32>(handSlot));
        } else if (selection.objectKind == RuledPendingCastCostSelection::ObjectKind::Permanent) {
            if (!selection.selectedObjectIds.isEmpty()) {
                auto *objects = castSelection->mutable_battlefield_objects();
                for (const quint32 oid : selection.selectedObjectIds) {
                    auto *object = objects->add_objects();
                    object->set_object_id(oid);
                    object->set_zone_change_generation(selection.selectedObjectGenerations.value(oid));
                }
            } else {
                castSelection->set_permanent_id(selection.selectedId);
                castSelection->set_expected_zone_change_generation(selection.expectedZoneChangeGeneration);
            }
        } else if (selection.objectKind == RuledPendingCastCostSelection::ObjectKind::Graveyard) {
            auto *objects = castSelection->mutable_graveyard_objects();
            for (const quint32 oid : selection.selectedObjectIds) {
                auto *object = objects->add_objects();
                object->set_object_id(oid);
                object->set_zone_change_generation(selection.selectedObjectGenerations.value(oid));
            }
        } else if (selection.objectKind == RuledPendingCastCostSelection::ObjectKind::Exile) {
            auto *object = castSelection->mutable_exile_object();
            object->set_object_id(selection.selectedId);
            object->set_zone_change_generation(selection.expectedZoneChangeGeneration);
        } else if (selection.objectKind == RuledPendingCastCostSelection::ObjectKind::Player) {
            castSelection->set_player_id(selection.selectedId);
        }
    }
    return ruledCommand;
}

std::optional<ruled::v1::RuledCommand> RuledPaymentUi::buildActivationCommand(RuledPlayerActions *actions)
{
    auto &pendingActivatedAbility = actions->pendingActivatedAbility;
    const auto &restrictedManaPaymentSelections = actions->restrictedManaPaymentSelections;
    auto *player = actions->player;
    const auto *state = player->getGame()->getGameEventHandler()->ruled();
    if (!state) {
        return std::nullopt;
    }
    ruled::v1::RuledCommand cmd;
    if (pendingActivatedAbility.ownedBegin()) {
        return std::nullopt;
    }
    if (hasCounterGroupOffers(pendingActivatedAbility) || pendingActivatedAbility.counterGroupConfirmed) {
        if (!isAcceptedCounterGroupPayment(state,
                                           pendingActivatedAbility,
                                           player->getPlayerInfo()->getId())) {
            return std::nullopt;
        }
        auto *commit = cmd.mutable_commit_ability_activation();
        commit->set_transaction_id(pendingActivatedAbility.transactionId());
        commit->set_expected_revision(pendingActivatedAbility.revision());
        return cmd; // The accepted group and original indexed Phi choices are immutable in this Commit.
    }
    if (pendingActivatedAbility.chosenOpponentTargets) {
        if (pendingActivatedAbility.stage() != PendingActivatedAbility::Stage::Paying ||
            !ruledActivationCanPay(*state, player->getPlayerInfo()->getId()) ||
            state->pendingAbilityActivation->transaction_id() != pendingActivatedAbility.transactionId())
            return std::nullopt;
        auto *commit = cmd.mutable_commit_ability_activation();
        commit->set_transaction_id(pendingActivatedAbility.transactionId());
        commit->set_expected_revision(pendingActivatedAbility.revision());
        if (const auto selected = ruledReturnTappedCreatureSelection(pendingActivatedAbility))
            *commit->mutable_return_tapped_creature() = *selected;
        return cmd; // Shared RuledPayment appends the authoritative payment selection.
    }
    ruled::v1::ActivateAbility *aa = nullptr;
    ruled::v1::ExecutePermanentAction *permanentAction = nullptr;
    if (pendingActivatedAbility.permanentAction) {
        permanentAction = cmd.mutable_execute_permanent_action();
        permanentAction->set_kind(pendingActivatedAbility.permanentActionKind);
        permanentAction->set_object_id(pendingActivatedAbility.permanentOid);
        permanentAction->set_expected_zone_change_generation(pendingActivatedAbility.expectedZoneChangeGeneration);
        if (pendingActivatedAbility.permanentActionFaceIndex.has_value()) {
            permanentAction->set_face_index(*pendingActivatedAbility.permanentActionFaceIndex);
        }
        permanentAction->set_face_up_procedure(pendingActivatedAbility.permanentActionFaceUpProcedure);
        permanentAction->set_plot_for_mana_cost(pendingActivatedAbility.permanentActionPlotForManaCost);
        permanentAction->set_x_value(pendingActivatedAbility.xValue);
    } else {
        aa = cmd.mutable_activate_ability();
        pendingActivatedAbility.writeActivationHeader(*aa);
    }
    // CR 107.4f: exact announced Phyrexian color/life branches.
    for (const auto &payment : pendingActivatedAbility.flexPayments)
        *(permanentAction ? permanentAction->add_flex_payments() : aa->add_flex_payments()) = payment;
    for (const auto &selection : pendingActivatedAbility.costSelections) {
        if (!aa) {
            break;
        }
        auto *costSelection = aa->add_cost_selections();
        costSelection->set_cost_index(static_cast<quint32>(selection.costIndex));
        if (selection.counterOptionId != 0) {
            ruledWriteCounterRemoval(selection, *costSelection);
        } else if (selection.zone == RuledCostChoiceZone::Hand) {
            RuledClientState *const handler = player->getGame()->getGameEventHandler()->ruled();
            const int handSlot =
                handler ? handler->engineHandSlotForServerCard(player->getPlayerInfo()->getId(),
                                                               static_cast<int>(selection.selectedIds.value(0)))
                        : -1;
            if (handSlot < 0) {
                return std::nullopt;
            }
            costSelection->set_hand_index(static_cast<quint32>(handSlot));
        } else if (selection.zone == RuledCostChoiceZone::Graveyard) {
            ruledWriteCostObjectRefs(selection, *costSelection);
        } else if (const auto choice = std::find_if(
                       pendingActivatedAbility.costChoices.cbegin(), pendingActivatedAbility.costChoices.cend(),
                       [&selection](const auto &entry) { return entry.costIndex == selection.costIndex; });
                   choice != pendingActivatedAbility.costChoices.cend() && ruledCostUsesObjectRefs(*choice)) {
            ruledWriteCostObjectRefs(selection, *costSelection);
        } else {
            costSelection->set_permanent_id(selection.selectedIds.value(0));
        }
    }
    for (auto groupIt = restrictedManaPaymentSelections.constBegin();
         groupIt != restrictedManaPaymentSelections.constEnd(); ++groupIt) {
        auto *selection = permanentAction ? permanentAction->add_restricted_mana() : aa->add_restricted_mana();
        selection->set_restriction_group_id(groupIt.key());
        const auto &counts = groupIt.value();
        selection->set_w(static_cast<quint32>(counts.value(QLatin1Char('W'))));
        selection->set_u(static_cast<quint32>(counts.value(QLatin1Char('U'))));
        selection->set_b(static_cast<quint32>(counts.value(QLatin1Char('B'))));
        selection->set_r(static_cast<quint32>(counts.value(QLatin1Char('R'))));
        selection->set_g(static_cast<quint32>(counts.value(QLatin1Char('G'))));
        selection->set_c(static_cast<quint32>(counts.value(QLatin1Char('C'))));
    }
    return cmd;
}

QJsonObject RuledPaymentUi::diagnosticSnapshot() const
{
    const auto contextName = [](Context v) {
        switch (v) {
            case Context::None:
                return "None";
            case Context::Spell:
                return "Spell";
            case Context::Ability:
                return "Ability";
            case Context::Resolution:
                return "Resolution";
            case Context::Attack:
                return "Attack";
        }
        return "Unknown";
    };
    QJsonArray suspended;
    for (const auto &entry : suspendedPayments)
        suspended.append(QJsonObject{{"context", contextName(entry.context)},
                                     {"spell", RuledDiagnosticValues::value(entry.spell)},
                                     {"ability", RuledDiagnosticValues::value(entry.ability)},
                                     {"payment", entry.payment.diagnosticSnapshot()}});
    return {{"active_context", contextName(activeContext)},
            {"queued", queued},
            {"choosing_life_payment", choosingLifePayment},
            {"suspended_payments", suspended}};
}
