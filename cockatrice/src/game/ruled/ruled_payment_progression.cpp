#include <libcockatrice/game/game_state.h>
#include "../../interface/widgets/tabs/tab_game.h"
#include <libcockatrice/game/abstract_game.h>
#include "../../game_graphics/board/abstract_counter.h"
#include "../../game_graphics/board/card_item.h"
#include <libcockatrice/game/game_event_handler.h>
#include <libcockatrice/game/player/player_logic.h>
#include "ruled_player_actions.h"
#include <libcockatrice/game/player/player_info.h>
#include <libcockatrice/game/player/player_manager.h>
#include <libcockatrice/game/zones/card_zone_logic.h>
#include "ruled_actions.h"
#include "ruled_activation.h"
#include "ruled_alternative_cost_source_hover.h"
#include "ruled_payment_ui.h"

#include <QComboBox>
#include <QDialogButtonBox>
#include <QHBoxLayout>
#include <QInputDialog>
#include <QLabel>
#include <QLineEdit>
#include <QMenu>
#include <QMessageBox>
#include <QPushButton>
#include <QPointer>
#include <QVBoxLayout>
#include <algorithm>
#include <libcockatrice/utility/zone_names.h>
#include <limits>
#include <optional>

namespace
{
bool isSpecialCastCandidate(const RuledClientState *state, quint32 oid)
{
    return state && state->hasPendingChoiceOfKind(RuledClientState::ChoiceKind::SpecialCast) &&
           state->isPendingChoiceCandidate(RuledClientState::ChoiceKind::SpecialCast, oid);
}

quint64 captureSpecialCastPromptId(const RuledClientState *state, quint32 oid)
{
    if (!isSpecialCastCandidate(state, oid) || !state->pendingChoice.has_value())
        return 0;
    const quint64 promptId = state->pendingChoice->resolutionPromptId;
    return state->isCurrentResolutionPrompt(promptId) ? promptId : 0;
}

bool isCapturedSpecialCastPromptCurrent(const RuledClientState *state, quint64 promptId, quint32 oid)
{
    return promptId != 0 && state && state->isCurrentResolutionPrompt(promptId) && state->pendingChoice.has_value() &&
           state->pendingChoice->resolutionPromptId == promptId && isSpecialCastCandidate(state, oid);
}

bool hasCounterGroupOffers(const PendingActivatedAbility &ability)
{
    return std::any_of(ability.costChoices.cbegin(), ability.costChoices.cend(), [](const auto &choice) {
        return choice.kind == RuledCostChoiceKind::RemoveCountersFromPermanents ||
               choice.counterRemovalGroup.has_value();
    });
}

bool hasCounterGroupCostData(const QVector<RuledCostChoice> &choices)
{
    return std::any_of(choices.cbegin(), choices.cend(), [](const auto &choice) {
        return choice.kind == RuledCostChoiceKind::RemoveCountersFromPermanents ||
               choice.counterRemovalGroup.has_value();
    });
}

QVector<RuledFlexPip> unresolvedPhyrexianPips(const PendingActivatedAbility &ability)
{
    QVector<RuledFlexPip> result;
    for (const auto &pip : ability.flexPips) {
        if (pip.phyrexian) {
            result.append(pip);
        }
    }
    return result;
}

bool fixedFlexPaymentsMatch(const PendingActivatedAbility &ability, const QVector<RuledFlexPip> &pips)
{
    if (ability.fixedFlexPayments.size() != pips.size()) {
        return false;
    }
    QSet<quint32> expected;
    for (const auto &pip : pips) {
        if (expected.contains(pip.pipIndex)) {
            return false;
        }
        expected.insert(pip.pipIndex);
    }
    QSet<quint32> actual;
    for (const auto &payment : ability.fixedFlexPayments) {
        if (actual.contains(payment.pip_index()) || !expected.contains(payment.pip_index())) {
            return false;
        }
        const auto pip = std::find_if(pips.cbegin(), pips.cend(), [&payment](const auto &entry) {
            return entry.pipIndex == payment.pip_index();
        });
        if (pip == pips.cend() || !RuledPendingCast::isFlexPaymentForPip(payment, *pip))
            return false;
        actual.insert(payment.pip_index());
    }
    return actual == expected;
}

bool hasExactCastOffer(const RuledClientState *state,
                       quint32 oid,
                       RuledCastSource source,
                       quint64 promptId,
                       const RuledFaceOption &captured)
{
    if (!state)
        return false;
    if (promptId != 0 && !isCapturedSpecialCastPromptCurrent(state, promptId, oid))
        return false;
    const auto offers = state->zoneActionFaceOptions(oid, source);
    return std::any_of(offers.cbegin(), offers.cend(), [&](const auto &current) {
        return current.faceIndex == captured.faceIndex && current.castMethod == captured.castMethod &&
               current.castingPermissionId == captured.castingPermissionId &&
               current.prototyped == captured.prototyped &&
               current.alternativeCostSource == captured.alternativeCostSource &&
               current.zoneChangeGeneration == captured.zoneChangeGeneration;
    });
}

std::optional<quint32> promptMultikickerCount(const QString &cardName, quint32 maximum)
{
    if (maximum == 0 || maximum > static_cast<quint32>(std::numeric_limits<int>::max()))
        return std::nullopt;
    QInputDialog dialog;
    dialog.setWindowTitle(QObject::tr("Multikicker"));
    dialog.setLabelText(QObject::tr("Number of kicks for %1:").arg(cardName));
    dialog.setInputMode(QInputDialog::IntInput);
    dialog.setIntRange(1, static_cast<int>(maximum));
    dialog.setIntValue(1);
    dialog.setOkButtonText(QObject::tr("Accept"));
    bool skipped = false;
    auto *buttons = dialog.findChild<QDialogButtonBox *>();
    if (!buttons)
        return std::nullopt;
    auto *skip = buttons->addButton(QObject::tr("Skip"), QDialogButtonBox::ActionRole);
    QObject::connect(skip, &QPushButton::clicked, &dialog, [&]() {
        skipped = true;
        dialog.accept();
    });
    if (dialog.exec() != QDialog::Accepted)
        return std::nullopt;
    return skipped ? 0u : static_cast<quint32>(dialog.intValue());
}

/// CR 702.174a: name the opponent a gift is promised to, from the engine-published candidates.
std::optional<quint32> promptGiftRecipient(PlayerLogic *caster, const QString &cardName, const QVector<quint32> &players)
{
    QStringList names;
    for (const quint32 id : players) {
        PlayerLogic *player = caster && caster->getGame() && caster->getGame()->getPlayerManager()
                                  ? caster->getGame()->getPlayerManager()->getPlayers().value(static_cast<int>(id))
                                  : nullptr;
        names.append(player ? player->getPlayerInfo()->getName() : QObject::tr("Player %1").arg(id));
    }
    bool accepted = false;
    const QString chosen = QInputDialog::getItem(nullptr, QObject::tr("Gift"),
                                                 QObject::tr("Promise the gift of %1 to:").arg(cardName), names, 0,
                                                 false, &accepted);
    if (!accepted)
        return std::nullopt;
    const qsizetype index = names.indexOf(chosen);
    return index < 0 ? std::nullopt : std::optional<quint32>(players.at(index));
}

/// CR 601.2b: the X a cast-cost option announces, bounded by the engine; nullopt when cancelled.
std::optional<int> promptCastCostX(const QString &cardName, const RuledCastCostOption &option)
{
    const quint32 maximum = std::min(*option.maximumX, static_cast<quint32>(std::numeric_limits<int>::max()));
    bool accepted = false;
    const int chosen = QInputDialog::getInt(nullptr, QObject::tr("Choose X"),
                                            QObject::tr("%1 for %2. Value of X:").arg(option.label, cardName), 0, 0,
                                            static_cast<int>(maximum), 1, &accepted);
    return accepted ? std::optional<int>(chosen) : std::nullopt;
}

std::optional<quint32>
promptBoundedManaCount(QWidget *parent, const QString &title, const QString &label, quint32 maximum)
{
    if (maximum <= static_cast<quint32>(std::numeric_limits<int>::max())) {
        bool accepted = false;
        const int selected = QInputDialog::getInt(parent, title, label, 0, 0, static_cast<int>(maximum), 1, &accepted);
        if (!accepted)
            return std::nullopt;
        return static_cast<quint32>(selected);
    }

    bool accepted = false;
    const QString text = QInputDialog::getText(parent, title, label, QLineEdit::Normal, QStringLiteral("0"), &accepted);
    if (!accepted)
        return std::nullopt;
    bool valid = false;
    const quint32 selected = text.toUInt(&valid);
    if (!valid || selected > maximum) {
        QMessageBox::warning(parent, title, QObject::tr("Enter a whole number from 0 to %1.").arg(maximum));
        return std::nullopt;
    }
    return selected;
}
} // namespace

bool RuledPaymentUi::tryHandlePriorityCostClick(CardItem *card)
{
    auto *handler = actions->player->getGame()->getGameEventHandler()->ruled();
    // Untargeted resolution-cost objects are toggled as one bounded cohort and confirmed through
    // the shared cost prompt. The engine owns the candidate set and revalidates its generation.
    if (handler && handler->hasPendingChoiceOfKind(RuledClientState::ChoiceKind::CostObjects)) {
        if (!card || !card->getZone() || card->getZone()->getName() != ZoneNames::TABLE) {
            handler->emitLocalLog(RuledPlayerActions::tr("Choose a permanent from the battlefield for this cost."));
            return true;
        }
        const int ownerPlayerId = card->getOwner() ? card->getOwner()->getPlayerInfo()->getId() : -1;
        const quint32 oid = handler->engineOidForCardId(ownerPlayerId, card->getId());
        if (oid == 0 || !handler->isPendingChoiceCandidate(RuledClientState::ChoiceKind::CostObjects, oid)) {
            handler->emitLocalLog(RuledPlayerActions::tr("That permanent cannot pay this resolution cost."));
            return true;
        }
        handler->toggleResolutionCostObject(oid);
        card->update();
        return true;
    }

    if (actions->pendingRuledSpellCast.valid && actions->pendingRuledSpellCast.waitingForCastCostObject) {
        if (!handler || !card || !card->getZone() ||
            actions->pendingRuledSpellCast.nextCastCostGroup >= actions->pendingRuledSpellCast.castCostGroups.size()) {
            return true;
        }
        const auto &group =
            actions->pendingRuledSpellCast.castCostGroups.at(actions->pendingRuledSpellCast.nextCastCostGroup);
        const auto option = std::find_if(group.options.cbegin(), group.options.cend(), [this](const auto &entry) {
            return entry.optionIndex == actions->pendingRuledSpellCast.activeCastCostOption;
        });
        if (option == group.options.cend() || !ruledCastCostUsesObjectChoice(option->kind)) {
            cancelPendingRuledSpellCast();
            return true;
        }
        RuledPendingCastCostSelection::ObjectKind objectKind = RuledPendingCastCostSelection::ObjectKind::None;
        quint32 candidateId = 0;
        quint32 stableId = 0;
        quint64 expectedGeneration = 0;
        int genericReduction = 0;
        if (card->getZone()->getName() == ZoneNames::HAND) {
            PlayerLogic *const handPlayer = card->getZone()->getPlayer();
            const int handPlayerId = handPlayer ? handPlayer->getPlayerInfo()->getId() : -1;
            const int handSlot = handler->engineHandSlotForServerCard(handPlayerId, card->getId());
            if (handPlayer == actions->player && handSlot >= 0 &&
                ruledCastCostObjectEligibility(actions->pendingRuledSpellCast, RuledCastCostCandidateKind::Hand,
                                               static_cast<quint32>(handSlot)) == RuledTargetClickEligibility::Legal) {
                objectKind = RuledPendingCastCostSelection::ObjectKind::Hand;
                candidateId = static_cast<quint32>(handSlot);
                stableId = static_cast<quint32>(card->getId());
            }
        } else if (card->getZone()->getName() == ZoneNames::TABLE) {
            const int ownerPlayerId = card->getOwner() ? card->getOwner()->getPlayerInfo()->getId() : -1;
            candidateId = handler->engineOidForCardId(ownerPlayerId, card->getId());
            if (candidateId != 0 &&
                ruledCastCostObjectEligibility(actions->pendingRuledSpellCast, RuledCastCostCandidateKind::Permanent,
                                               candidateId) == RuledTargetClickEligibility::Legal) {
                objectKind = RuledPendingCastCostSelection::ObjectKind::Permanent;
                stableId = candidateId;
                expectedGeneration = option->validPermanentGenerations.value(candidateId);
                genericReduction = option->validPermanentGenericReductions.value(candidateId);
            }
        } else if (card->getZone()->getName() == ZoneNames::GRAVE ||
                   card->getZone()->getName() == ZoneNames::EXILE) {
            const bool graveyard = card->getZone()->getName() == ZoneNames::GRAVE;
            const int ownerPlayerId = card->getOwner() ? card->getOwner()->getPlayerInfo()->getId() : -1;
            candidateId = graveyard ? handler->graveyardEngineOidForOwnedCard(ownerPlayerId, card->getId())
                                    : handler->exileEngineOidForOwnedCard(ownerPlayerId, card->getId());
            if (candidateId != 0 &&
                ruledCastCostObjectEligibility(actions->pendingRuledSpellCast,
                                               graveyard ? RuledCastCostCandidateKind::Graveyard
                                                         : RuledCastCostCandidateKind::Exile,
                                               candidateId) == RuledTargetClickEligibility::Legal) {
                objectKind = graveyard ? RuledPendingCastCostSelection::ObjectKind::Graveyard
                                       : RuledPendingCastCostSelection::ObjectKind::Exile;
                stableId = candidateId;
                expectedGeneration = graveyard ? option->validPermanentGenerations.value(candidateId)
                                               : option->validExileGenerations.value(candidateId);
            }
        }
        if (objectKind == RuledPendingCastCostSelection::ObjectKind::None) {
            actions->pendingRuledSpellCast.castCostObjectError =
                RuledPlayerActions::tr("That card cannot be used for %1.").arg(option->label);
            emit actions->ruledSpellCastPendingChanged(true);
            return true;
        }
        if (ruledCastCostUsesObjectCohort(option->kind)) {
            auto selection = std::find_if(
                actions->pendingRuledSpellCast.castCostSelections.begin(),
                actions->pendingRuledSpellCast.castCostSelections.end(), [&](const auto &entry) {
                    return entry.groupIndex == group.groupIndex && entry.optionIndex == option->optionIndex;
                });
            if (selection == actions->pendingRuledSpellCast.castCostSelections.end()) {
                cancelPendingRuledSpellCast();
                return true;
            }
            const int selectedIndex = selection->selectedObjectIds.indexOf(candidateId);
            if (selectedIndex >= 0) {
                selection->selectedObjectIds.removeAt(selectedIndex);
                selection->selectedObjectGenerations.remove(candidateId);
                selection->selectedObjectContributions.remove(candidateId);
            } else if (selection->selectedObjectIds.size() < option->objectMax) {
                selection->selectedObjectIds.append(candidateId);
                selection->selectedObjectGenerations.insert(candidateId, expectedGeneration);
                selection->selectedObjectContributions.insert(candidateId,
                                                              option->candidateContributions.value(candidateId));
            }
            actions->pendingRuledSpellCast.castCostObjectError.clear();
            if (ruledCastCostObjectSelectionCompletesImmediately(*option, selection->selectedObjectIds.size(),
                                                                 actions->pendingRuledCastCostObjectCanConfirm())) {
                confirmPendingRuledCastCostGroup();
            } else {
                emit actions->ruledSpellCastPendingChanged(true);
            }
            card->update();
            return true;
        }
        actions->pendingRuledSpellCast.castCostObjectError.clear();
        actions->pendingRuledSpellCast.castCostSelections.append(
            {group.groupIndex, option->optionIndex, objectKind, stableId, expectedGeneration, genericReduction});
        actions->pendingRuledSpellCast.castCostGenericReduction += genericReduction;
        actions->pendingRuledSpellCast.waitingForCastCostObject = false;
        actions->pendingRuledSpellCast.activeCastCostOption = -1;
        const QPair<int, int> coordinate{group.groupIndex, option->optionIndex};
        if (!actions->pendingRuledSpellCast.selectedModeLinkedCastCosts.contains(coordinate)) {
            if (ruledCastCostGroupSelectionCompletesImmediately(actions->pendingRuledSpellCast, group)) {
                confirmPendingRuledCastCostGroup();
            } else {
                emit actions->ruledSpellCastPendingChanged(true);
            }
            return true;
        }
        if (!promptForNextRuledCastCostGroup())
            return true;
        if (ruledCastCostGroupsComplete(actions->pendingRuledSpellCast))
            continuePendingSpellAfterCastCostGroups();
        return true;
    }

    return false;
}

bool RuledPaymentUi::tryHandleCounterGroupCostClick(CardItem *card)
{
    if (!card || !card->getZone() || card->getZone()->getName() != ZoneNames::TABLE || !card->getOwner()) {
        return true;
    }
    auto *handler = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!handler) {
        return true;
    }

    PendingActivatedAbility capturedPending;
    {
        const auto &current = actions->pendingActivatedAbility;
        if (!current.valid || !current.waitingForCost || current.nextCostChoice < 0 ||
            current.nextCostChoice >= current.costChoices.size() ||
            !current.costChoices.at(current.nextCostChoice).counterRemovalGroup) {
            return true;
        }
        capturedPending = current;
    }
    if (!ruledPendingAbilitySourceStillCurrent(*handler, capturedPending)) {
        cancelPendingActivatedAbility();
        return true;
    }

    const int ownerPlayerId = card->getOwner()->getPlayerInfo()->getId();
    const quint32 objectId = handler->engineOidForCardId(ownerPlayerId, card->getId());
    const quint64 generation = objectId == 0 ? 0 : handler->abilitySourceGeneration(objectId);
    const QString displayName = card->getName();
    struct OfferedComponent
    {
        int costIndex = -1;
        int menuNumber = 0;
        quint64 required = 0;
        quint64 selected = 0;
    };
    QVector<OfferedComponent> components;
    for (int choiceIndex = 0; choiceIndex < capturedPending.costChoices.size(); ++choiceIndex) {
        const auto &choice = capturedPending.costChoices.at(choiceIndex);
        if (!choice.counterRemovalGroup) {
            continue;
        }
        const auto candidate = std::find_if(choice.counterRemovalGroup->candidates.cbegin(),
                                            choice.counterRemovalGroup->candidates.cend(),
                                            [objectId, generation](const auto &entry) {
                                                return objectId != 0 && entry.objectId == objectId &&
                                                       entry.zoneChangeGeneration == generation;
                                            });
        if (candidate == choice.counterRemovalGroup->candidates.cend()) {
            continue;
        }
        quint64 selected = 0;
        bool selectedValid = true;
        for (const auto &row : capturedPending.counterGroupContributions) {
            if (row.costIndex != choice.costIndex) {
                continue;
            }
            if (row.count > std::numeric_limits<quint64>::max() - selected) {
                selectedValid = false;
                break;
            }
            selected += row.count;
        }
        components.append({choice.costIndex, choiceIndex + 1, choice.counterRemovalGroup->requiredCount,
                           selectedValid ? selected : std::numeric_limits<quint64>::max()});
    }
    if (components.isEmpty()) {
        handler->emitLocalLog(RuledPlayerActions::tr("That permanent is not offered for any counter cost component."));
        return true;
    }

    // Only value receipts survive the modal loops. They are checked against the current owner
    // and fresh engine offers after each loop before quantity rows can replace staged data.
    card = nullptr;
    handler = nullptr;
    std::optional<int> selectedCostIndex;
    QPointer<RuledPlayerActions> actionsGuard(actions);
    if (components.size() == 1) {
        selectedCostIndex = components.constFirst().costIndex;
    } else {
        QMenu menu;
        menu.setTitle(RuledPlayerActions::tr("Choose counter cost component"));
        for (const auto &component : components) {
            auto *entry = menu.addAction(RuledPlayerActions::tr("Component %1: %2 / %3 counters")
                                             .arg(component.menuNumber)
                                             .arg(static_cast<qulonglong>(component.selected))
                                             .arg(static_cast<qulonglong>(component.required)));
            entry->setData(component.costIndex);
        }
        components.clear();
        QAction *chosen = menu.exec(QCursor::pos());
        if (!actionsGuard || !chosen) {
            return true;
        }
        bool validCostIndex = false;
        const int costIndex = chosen->data().toInt(&validCostIndex);
        if (!validCostIndex) {
            return true;
        }
        selectedCostIndex = costIndex;
    }
    if (!selectedCostIndex || !actionsGuard) {
        return true;
    }

    auto *currentState = actionsGuard->player->getGame()->getGameEventHandler()->ruled();
    if (!currentState || !actionsGuard->ruledPendingCast->selectCounterGroupAfterPrompt(
                             *currentState, capturedPending, *selectedCostIndex, objectId, generation)) {
        return true;
    }
    const PendingActivatedAbility quantityPending = actionsGuard->pendingActivatedAbility;
    const auto capturedContext = ruledCounterQuantityContext(
        *currentState, quantityPending, *selectedCostIndex, objectId, generation, displayName);
    if (!capturedContext) {
        return true;
    }

    currentState = nullptr;
    RuledCounterQuantityDialog dialog(*capturedContext);
    dialog.exec();
    const auto result = dialog.acceptedQuantityResult();
    if (!actionsGuard || !result) {
        return true;
    }
    auto *latestState = actionsGuard->player->getGame()->getGameEventHandler()->ruled();
    if (!latestState) {
        return true;
    }
    const auto latestContext = ruledCounterQuantityContext(
        *latestState, actionsGuard->pendingActivatedAbility, *selectedCostIndex, objectId, generation, displayName);
    if (!latestContext || !RuledCounterQuantityDialog::isResultCurrent(*capturedContext, *latestContext, *result)) {
        return true;
    }
    const auto replacementRows = ruledCounterQuantityRows(*capturedContext, *result);
    if (!replacementRows || !actionsGuard->ruledPendingCast->stageCounterContributionsAfterPrompt(
                                *latestState, quantityPending, *selectedCostIndex, objectId, generation,
                                *replacementRows)) {
        return true;
    }
    emit actionsGuard->ruledAbilityCostPromptChanged();
    latestState->emitSpellTargetSelectionChanged();
    return true;
}

bool RuledPaymentUi::tryHandleAdditionalCostClick(CardItem *card)
{
    auto *handler = actions->player->getGame()->getGameEventHandler()->ruled();
    // Explicit spell-cost choices use the same engine-authored candidates as activated costs.
    if (actions->pendingRuledSpellCast.valid && actions->pendingRuledSpellCast.waitingForCost) {
        if (!card || !card->getZone() ||
            actions->pendingRuledSpellCast.nextCostChoice >= actions->pendingRuledSpellCast.costChoices.size()) {
            return true;
        }
        const auto &choice =
            actions->pendingRuledSpellCast.costChoices.at(actions->pendingRuledSpellCast.nextCostChoice);
        const int ownerPlayerId = card->getOwner() ? card->getOwner()->getPlayerInfo()->getId() : -1;
        quint32 candidateId = 0;
        quint32 stableId = 0;
        if (choice.zone == RuledCostChoiceZone::Hand) {
            if (card->getZone()->getName() != ZoneNames::HAND ||
                ownerPlayerId != actions->player->getPlayerInfo()->getId()) {
                handler->emitLocalLog(choice.kind == RuledCostChoiceKind::Exile
                                          ? RuledPlayerActions::tr("Choose a card from your hand to exile.")
                                          : RuledPlayerActions::tr("Choose a card from your hand to discard."));
                return true;
            }
            const int handSlot = handler->engineHandSlotForServerCard(ownerPlayerId, card->getId());
            if (handSlot < 0) {
                handler->emitLocalLog(RuledPlayerActions::tr("That hand card is not selectable yet."));
                return true;
            }
            candidateId = static_cast<quint32>(handSlot);
            stableId = static_cast<quint32>(card->getId());
        } else if (choice.zone == RuledCostChoiceZone::Graveyard ||
                   (choice.zone == RuledCostChoiceZone::BattlefieldOrGraveyard &&
                    card->getZone()->getName() == ZoneNames::GRAVE)) {
            if (card->getZone()->getName() != ZoneNames::GRAVE ||
                ownerPlayerId != actions->player->getPlayerInfo()->getId()) {
                handler->emitLocalLog(RuledPlayerActions::tr("Choose a card from your graveyard."));
                return true;
            }
            candidateId = handler->graveyardEngineOidForOwnedCard(ownerPlayerId, card->getId());
            stableId = candidateId;
        } else {
            if (card->getZone()->getName() != ZoneNames::TABLE) {
                handler->emitLocalLog(ruledCostSelectionPrompt(choice, actions->pendingRuledSpellCast.cardName));
                return true;
            }
            candidateId = handler->engineOidForCardId(ownerPlayerId, card->getId());
            stableId = candidateId;
        }
        if (!choice.candidateIds.contains(candidateId)) {
            handler->emitLocalLog(RuledPlayerActions::tr("That object cannot pay this spell cost."));
            return true;
        }
        for (const auto &already : actions->pendingRuledSpellCast.costSelections) {
            if (ruledCostSelectionConflicts(choice, actions->pendingRuledSpellCast.costChoices, already, stableId)) {
                handler->emitLocalLog(RuledPlayerActions::tr("One object cannot pay two cost components."));
                return true;
            }
        }
        if (ruledCostUsesObjectRefs(choice)) {
            auto existing = std::find_if(actions->pendingRuledSpellCast.costSelections.begin(),
                                         actions->pendingRuledSpellCast.costSelections.end(),
                                         [&choice](const auto &entry) { return entry.costIndex == choice.costIndex; });
            if (existing == actions->pendingRuledSpellCast.costSelections.end()) {
                const quint32 counterOptionId = choice.kind == RuledCostChoiceKind::RemoveCounters &&
                                                        choice.counterSourceId == 0 && choice.counterOptions.size() == 1
                                                    ? choice.counterOptions.front().optionId
                                                    : 0;
                actions->pendingRuledSpellCast.costSelections.append({choice.costIndex,
                                                                      choice.zone,
                                                                      {stableId},
                                                                      {choice.candidateGenerations.value(stableId)},
                                                                      counterOptionId});
            } else if (const int index = existing->selectedIds.indexOf(stableId); index >= 0) {
                existing->selectedIds.removeAt(index);
                existing->selectedGenerations.removeAt(index);
            } else if (existing->selectedIds.size() < choice.max) {
                existing->selectedIds.append(stableId);
                existing->selectedGenerations.append(choice.candidateGenerations.value(stableId));
            }
            card->update();
            const auto progress = ruledPendingGraveyardCostSelectionProgress(actions->pendingRuledSpellCast);
            emit actions->ruledGraveyardCostSelectionChanged(
                progress && ruledCostZoneAccepts(progress->zone, RuledCostChoiceZone::Graveyard),
                static_cast<int>(progress ? progress->required : choice.min),
                static_cast<int>(progress ? progress->selected : 0));
            return true;
        }
        actions->pendingRuledSpellCast.costSelections.append({choice.costIndex, choice.zone, {stableId}});
        ++actions->pendingRuledSpellCast.nextCostChoice;
        actions->pendingRuledSpellCast.waitingForCost = false;
        continuePendingSpellAfterChoice();
        return true;
    }

    // Explicit nonmana activated-cost choices are engine-authored. Hand candidates are concealed
    // hand slots and battlefield candidates are ObjectIds; never infer legality from card text.
    if (actions->pendingActivatedAbility.valid && actions->pendingActivatedAbility.waitingForCost) {
        bool counterGroupClick = false;
        {
            const auto &currentAbility = actions->pendingActivatedAbility;
            counterGroupClick = currentAbility.nextCostChoice >= 0 &&
                                currentAbility.nextCostChoice < currentAbility.costChoices.size() &&
                                currentAbility.costChoices.at(currentAbility.nextCostChoice).counterRemovalGroup;
        }
        if (counterGroupClick) {
            handler = nullptr;
            return tryHandleCounterGroupCostClick(card);
        }
        auto &pending = actions->pendingActivatedAbility;
        ruledDispatchPendingAbilityCostOperation(
            *handler, pending, [this]() { cancelPendingActivatedAbility(); }, [this, card, handler]() {
                if (!card || !card->getZone() ||
                    actions->pendingActivatedAbility.nextCostChoice >= actions->pendingActivatedAbility.costChoices.size()) {
                    return;
                }
                auto &pending = actions->pendingActivatedAbility;
                const auto &choice = pending.costChoices.at(pending.nextCostChoice);
                const int ownerPlayerId = card->getOwner() ? card->getOwner()->getPlayerInfo()->getId() : -1;
                quint32 selectedId = 0;
                quint32 stableId = 0;
                if (choice.zone == RuledCostChoiceZone::Hand) {
                    if (card->getZone()->getName() != ZoneNames::HAND ||
                        ownerPlayerId != actions->player->getPlayerInfo()->getId()) {
                        handler->emitLocalLog(choice.kind == RuledCostChoiceKind::Exile
                                                  ? RuledPlayerActions::tr("Choose a card from your hand to exile.")
                                                  : RuledPlayerActions::tr("Choose a card from your hand to discard."));
                        return;
                    }
                    const int handSlot = handler->engineHandSlotForServerCard(ownerPlayerId, card->getId());
                    if (handSlot < 0) {
                        handler->emitLocalLog(RuledPlayerActions::tr("That hand card is not selectable yet."));
                        return;
                    }
                    selectedId = static_cast<quint32>(handSlot);
                    stableId = static_cast<quint32>(card->getId());
                } else if (choice.zone == RuledCostChoiceZone::Graveyard ||
                   (choice.zone == RuledCostChoiceZone::BattlefieldOrGraveyard &&
                    card->getZone()->getName() == ZoneNames::GRAVE)) {
                    if (card->getZone()->getName() != ZoneNames::GRAVE ||
                        ownerPlayerId != actions->player->getPlayerInfo()->getId()) {
                        handler->emitLocalLog(RuledPlayerActions::tr("Choose a card from your graveyard."));
                        return;
                    }
                    selectedId = handler->graveyardEngineOidForOwnedCard(ownerPlayerId, card->getId());
                    stableId = selectedId;
                } else {
                    if (card->getZone()->getName() != ZoneNames::TABLE) {
                        handler->emitLocalLog(ruledCostSelectionPrompt(choice, pending.cardName));
                        return;
                    }
                    selectedId = handler->engineOidForCardId(ownerPlayerId, card->getId());
                    stableId = selectedId;
                }
                if (selectedId == 0 && ruledCostZoneAccepts(choice.zone, RuledCostChoiceZone::Battlefield)) {
                    handler->emitLocalLog(RuledPlayerActions::tr("That permanent is not selectable yet."));
                    return;
                }
                if (!choice.candidateIds.contains(selectedId)) {
                    handler->emitLocalLog(RuledPlayerActions::tr("That object cannot pay this ability cost."));
                    return;
                }
                for (const auto &already : pending.costSelections) {
                    if (ruledCostSelectionConflicts(choice, pending.costChoices, already, stableId)) {
                        handler->emitLocalLog(RuledPlayerActions::tr("One object cannot pay two cost components."));
                        return;
                    }
                }
                if (ruledCostUsesObjectRefs(choice)) {
                    auto existing =
                        std::find_if(pending.costSelections.begin(), pending.costSelections.end(),
                                     [&choice](const auto &entry) {
                                         return entry.costIndex == choice.costIndex && entry.zone == choice.zone;
                                     });
                    int selectedCount = 0;
                    if (existing == pending.costSelections.end()) {
                        const quint32 counterOptionId = choice.kind == RuledCostChoiceKind::RemoveCounters &&
                                                                choice.counterSourceId == 0 &&
                                                                choice.counterOptions.size() == 1
                                                            ? choice.counterOptions.front().optionId
                                                            : 0;
                        pending.costSelections.append(
                            {choice.costIndex,
                             choice.zone,
                             {stableId},
                             ruledCostUsesObjectRefs(choice) ? QVector<quint64>{choice.candidateGenerations.value(stableId)}
                                                             : QVector<quint64>{},
                             counterOptionId});
                        selectedCount = 1;
                    } else if (existing->selectedIds.contains(stableId)) {
                        const int selectedIndex = existing->selectedIds.indexOf(stableId);
                        existing->selectedIds.removeAt(selectedIndex);
                        if (selectedIndex < existing->selectedGenerations.size()) {
                            existing->selectedGenerations.removeAt(selectedIndex);
                        }
                        selectedCount = existing->selectedIds.size();
                    } else if (existing->selectedIds.size() < choice.max) {
                        existing->selectedIds.append(stableId);
                        if (ruledCostUsesObjectRefs(choice)) {
                            existing->selectedGenerations.append(choice.candidateGenerations.value(stableId));
                        }
                        selectedCount = existing->selectedIds.size();
                    } else {
                        selectedCount = existing->selectedIds.size();
                    }
                    card->update();
                    const auto progress = ruledPendingGraveyardCostSelectionProgress(pending);
                    emit actions->ruledGraveyardCostSelectionChanged(
                        progress && ruledCostZoneAccepts(progress->zone, RuledCostChoiceZone::Graveyard),
                        static_cast<int>(progress ? progress->required : choice.min),
                        static_cast<int>(progress ? progress->selected : selectedCount));
                    return;
                } else {
                    pending.costSelections.append({choice.costIndex, choice.zone, {stableId}});
                }
                ++pending.nextCostChoice;
                pending.waitingForCost = false;
                continuePendingActivatedAbilityAfterChoice();
            });
        return true;
    }

    return false;
}

void RuledPaymentUi::installProgressionConnections()
{
    if (auto *state = actions->player->getGame()->getGameEventHandler()->ruled()) {
        actions->restrictedManaTracker.observe(
            state->restrictedManaForPlayer(actions->player->getPlayerInfo()->getId()));
        QObject::connect(state, &RuledClientState::restrictedManaChanged, actions, [this, state](int playerId) {
            if (playerId == actions->player->getPlayerInfo()->getId()) {
                const auto produced = actions->restrictedManaTracker.observe(state->restrictedManaForPlayer(playerId));
                if (actions->player->getPlayerInfo()->getLocal()) {
                    for (const auto &contribution : produced) {
                        autoApplyRestrictedManaToPendingCost(contribution.groupId, contribution.symbol,
                                                             contribution.amount);
                    }
                }
                if (!actions->pendingRuledSpellCast.valid && !actions->pendingActivatedAbility.valid) {
                    clearRestrictedManaPaymentSelections();
                }
            }
        });
        QObject::connect(state, &RuledClientState::legalActionsChanged, actions, [this] {
            if (!actions->pendingRuledSpellCast.valid && !actions->pendingActivatedAbility.valid) {
                clearRestrictedManaPaymentSelections();
            }
        });
        QObject::connect(state, &RuledClientState::sessionReset, actions, [this] {
            actions->restrictedManaTracker.reset();
            clearRestrictedManaPaymentSelections();
        });
    }
}

void RuledPaymentUi::reconcilePendingRuledTargetSelections()
{
    RuledTargetUi::reconcile(actions);
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!state)
        return;
    const int localPlayerId = actions->player->getPlayerInfo()->getId();
    if (!actions->ruledPendingCast->reconcileSpellCosts(*state, localPlayerId))
        cancelPendingRuledSpellCast();
    if (!actions->ruledPendingCast->reconcileAbilityCosts(*state, localPlayerId)) {
        cancelPendingActivatedAbility();
        return;
    }
    if (actions->isAwaitingRuledCounterGroupSelection()) {
        emit actions->ruledAbilityCostPromptChanged();
        state->emitSpellTargetSelectionChanged();
    }
}

bool RuledPaymentUi::promptFlexiblePipChoices(const QString &fullCost,
                                              const QString &cardName,
                                              const QVector<RuledFlexPip> &flex,
                                              QVector<int> &choices)
{
    QDialog dialog;
    dialog.setWindowTitle(RuledPlayerActions::tr("Pay hybrid/Phyrexian mana for %1").arg(cardName));
    auto *layout = new QVBoxLayout(&dialog);
    layout->addWidget(new QLabel(RuledPlayerActions::tr("Cost: %1").arg(fullCost), &dialog));

    QVector<QComboBox *> combos;
    combos.reserve(flex.size());
    for (const RuledFlexPip &pip : flex) {
        QString pipLabel;
        QString primary; // pay the color (colorA)
        QString alternative;
        if (pip.phyrexian) {
            pipLabel = pip.colorB.isNull() ? QStringLiteral("{%1/P}").arg(pip.colorA)
                                          : QStringLiteral("{%1/%2/P}").arg(pip.colorA).arg(pip.colorB);
            primary = RuledPlayerActions::tr("Pay {%1}").arg(pip.colorA);
            alternative = pip.colorB.isNull() ? RuledPlayerActions::tr("Pay 2 life")
                                              : RuledPlayerActions::tr("Pay {%1}").arg(pip.colorB);
        } else if (pip.generic > 0) {
            // CR 107.4e: mono-hybrid — the color OR N generic.
            pipLabel = QStringLiteral("{%1/%2}").arg(pip.generic).arg(pip.colorA);
            primary = RuledPlayerActions::tr("Pay {%1}").arg(pip.colorA);
            alternative = RuledPlayerActions::tr("Pay {%1} generic").arg(pip.generic);
        } else {
            // CR 107.4d: hybrid — either color.
            pipLabel = QStringLiteral("{%1/%2}").arg(pip.colorA).arg(pip.colorB);
            primary = RuledPlayerActions::tr("Pay {%1}").arg(pip.colorA);
            alternative = RuledPlayerActions::tr("Pay {%1}").arg(pip.colorB);
        }
        auto *row = new QHBoxLayout;
        row->addWidget(new QLabel(pipLabel, &dialog));
        auto *combo = new QComboBox(&dialog);
        combo->addItem(primary);     // index 0 -> primary color
        combo->addItem(alternative); // index 1 -> alternative
        if (pip.phyrexian && !pip.colorB.isNull())
            combo->addItem(RuledPlayerActions::tr("Pay 2 life"));
        row->addWidget(combo, 1);
        layout->addLayout(row);
        combos.append(combo);
    }

    auto *buttons = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel, &dialog);
    QObject::connect(buttons, &QDialogButtonBox::accepted, &dialog, &QDialog::accept);
    QObject::connect(buttons, &QDialogButtonBox::rejected, &dialog, &QDialog::reject);
    layout->addWidget(buttons);

    if (dialog.exec() != QDialog::Accepted) {
        return false;
    }
    choices.clear();
    choices.reserve(combos.size());
    for (QComboBox *combo : combos) {
        choices.append(combo->currentIndex());
    }
    return true;
}

void RuledPaymentUi::clearPendingRuledSpellCast()
{
    clear();
    const bool hadTargeting = actions->pendingRuledSpellCast.valid && actions->pendingRuledSpellCast.waitingForTarget;
    const bool hadAllocation =
        actions->pendingRuledSpellCast.valid && actions->pendingRuledSpellCast.inDamageAllocationMode;
    const bool hadPending = actions->pendingRuledSpellCast.valid;
    actions->ruledPendingCast->clearSpell();
    if (hadTargeting) {
        emit actions->ruledSpellTargetingChanged(false, {});
        emit actions->ruledMultiTargetSelectionUpdated(0, 0, -1);
    }
    if (hadAllocation) {
        actions->player->getGame()->getGameEventHandler()->ruled()->emitSpellDamageAllocationUiChanged();
    }
    if (hadPending) {
        emit actions->ruledSpellCastPendingChanged(false);
        actions->player->getGame()->getGameEventHandler()->ruled()->emitSpellTargetSelectionChanged();
    }
}

bool RuledPaymentUi::promptForRuledSpellXIfNeeded()
{
    // No X pips, or X already chosen (xPips zeroed below): nothing to do.
    if (actions->pendingRuledSpellCast.xPips <= 0) {
        return true;
    }
    bool ok = false;
    const int chosenX = QInputDialog::getInt(
        nullptr, RuledPlayerActions::tr("Choose X"),
        RuledPlayerActions::tr("Value of X for %1:").arg(actions->pendingRuledSpellCast.cardName),
        actions->pendingRuledSpellCast.minimumX, actions->pendingRuledSpellCast.minimumX, 99, 1, &ok);
    if (!ok) {
        clearPendingRuledSpellCast();
        return false; // user cancelled the cast at the X prompt
    }
    if (std::any_of(actions->pendingRuledSpellCast.castCostGroups.cbegin(),
                    actions->pendingRuledSpellCast.castCostGroups.cend(), [](const auto &group) {
                        return std::any_of(group.options.cbegin(), group.options.cend(),
                                           [](const auto &option) { return option.maximumRepetitions.has_value(); });
                    })) {
        if (!actions->ruledPendingCast->expandRepeatedCastX(chosenX)) {
            actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(
                RuledPlayerActions::tr("The combined cost exceeds the supported numeric range."));
            clearPendingRuledSpellCast();
            return false;
        }
        return true;
    }
    actions->pendingRuledSpellCast.xValue = chosenX;
    // Each X pip already contributed 1 to the generic bucket; convert that to chosenX.
    actions->pendingRuledSpellCast.remainingCost[QChar('X')] += actions->pendingRuledSpellCast.xPips * (chosenX - 1);
    if (actions->pendingRuledSpellCast.remainingCost.value(QChar('X'), 0) <= 0) {
        actions->pendingRuledSpellCast.remainingCost.remove(QChar('X'));
    }
    actions->pendingRuledSpellCast.xPips = 0; // guard against double-prompting
    return true;
}

bool RuledPaymentUi::resolvePendingSpellFlexiblePips()
{
    const auto captured = actions->pendingRuledSpellCast;
    if (captured.flexPips.isEmpty())
        return true;
    QPointer<RuledPlayerActions> actionsGuard(actions);
    const QString fullCost = RuledPendingCast::formatRemainingCost(captured.remainingCost, captured.flexPips);
    QVector<int> choices;
    const bool accepted = promptFlexiblePipChoices(fullCost, captured.cardName, captured.flexPips, choices);
    if (!actionsGuard || !RuledPendingCast::sameSpellFlexiblePrompt(captured, actionsGuard->pendingRuledSpellCast))
        return false;
    auto &pending = actionsGuard->pendingRuledSpellCast;
    if (!accepted || !RuledPendingCast::applyFlexChoicesToCost(pending.remainingCost, pending.flexPayments,
                                                             pending.flexPips, choices)) {
        clearPendingRuledSpellCast();
        return false;
    }
    return true;
}

bool RuledPaymentUi::resolvePendingAbilityFlexiblePips()
{
    const auto captured = actions->pendingActivatedAbility;
    if (captured.flexPips.isEmpty())
        return true;
    QPointer<RuledPlayerActions> actionsGuard(actions);
    const QString fullCost = RuledPendingCast::formatRemainingCost(captured.remainingCost, captured.flexPips);
    QVector<int> choices;
    const bool accepted = promptFlexiblePipChoices(fullCost, captured.cardName, captured.flexPips, choices);
    if (!actionsGuard || !RuledPendingCast::sameAbilityFlexiblePrompt(captured, actionsGuard->pendingActivatedAbility))
        return false;
    auto &pending = actionsGuard->pendingActivatedAbility;
    if (!accepted || !RuledPendingCast::applyFlexChoicesToCost(pending.remainingCost, pending.flexPayments,
                                                             pending.flexPips, choices)) {
        cancelPendingActivatedAbility();
        return false;
    }
    return true;
}

void RuledPaymentUi::cancelPendingRuledSpellCast()
{
    if (!actions->pendingRuledSpellCast.valid) {
        return;
    }
    const QString cardName = actions->pendingRuledSpellCast.cardName;
    const quint64 engineTransactionId = actions->pendingRuledSpellCast.engineTransactionId;

    // Restore the display counters drained pip-by-pip toward this spell. Even after BeginSpellCast,
    // the engine has not spent the staged selection; its authoritative pool changes only for mana
    // abilities and a successful CommitSpellCast. Any lands tapped to float mana stay
    // tapped/floated and remain undoable through UndoManaAbility, not unwound here.
    for (int i = actions->manaPaymentCounterIds.size() - 1; i >= 0; --i) {
        if (auto *counter = actions->player->getCounters().value(actions->manaPaymentCounterIds[i], nullptr)) {
            counter->setValue(counter->getValue() + 1);
        }
    }
    actions->manaPaymentCounterIds.clear();
    clearRestrictedManaPaymentSelections();
    actions->midCastLandTapStack.clear();

    if (engineTransactionId != 0) {
        clear();
        actions->pendingRuledSpellCast.stage = PendingRuledSpellCast::Stage::CancelPending;
        actions->pendingRuledSpellCast.submissionPending = true;
        emit actions->ruledSpellCastPendingChanged(true);
        ruled::v1::RuledCommand cancel;
        cancel.mutable_cancel_spell_cast()->set_transaction_id(engineTransactionId);
        RuledActions::sendRuledCommandExpectingAck(
            actions->player->getGame(), cancel, [this, engineTransactionId](bool accepted) {
                auto &pending = actions->pendingRuledSpellCast;
                if (!pending.valid || pending.engineTransactionId != engineTransactionId)
                    return;
                pending.submissionPending = false;
                if (accepted) {
                    clearPendingRuledSpellCast();
                } else {
                    pending.stage = PendingRuledSpellCast::Stage::Paying;
                    emit actions->ruledSpellCastPendingChanged(true);
                    startOrRefresh();
                }
            });
        actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(
            RuledPlayerActions::tr("Canceling casting %1.").arg(cardName));
        return;
    }

    clearPendingRuledSpellCast();
    emit actions->landTapUndoAvailableChanged(actions->landTapUndoCurrentlyAvailable());
    actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(
        RuledPlayerActions::tr("Canceled casting %1.").arg(cardName));
}

bool RuledPaymentUi::completePendingRuledSpellCast()
{
    if (startOrRefresh())
        return true;
    if (RuledActions::gameplayInputLocked(actions->player->getGame())) {
        return false;
    }
    reconcilePendingRuledTargetSelections();
    if (!actions->pendingRuledSpellCast.valid || actions->pendingRuledSpellCast.handIndex < 0) {
        clearPendingRuledSpellCast();
        return false;
    }
    if (actions->pendingRuledSpellCast.submissionPending) {
        return true;
    }
    if (actions->pendingRuledSpellCast.waitingForTarget || actions->pendingRuledSpellCast.waitingForCost ||
        actions->pendingRuledSpellCast.waitingForCastCostObject ||
        actions->pendingRuledSpellCast.nextCastCostGroup < actions->pendingRuledSpellCast.castCostGroups.size()) {
        return false;
    }

    auto built = RuledPaymentUi::buildCommand(actions);
    if (!built) {
        cancelPendingRuledSpellCast();
        return false;
    }
    actions->pendingRuledSpellCast.submissionPending = true;
    actions->pendingRuledSpellCast.stage = PendingRuledSpellCast::Stage::BeginPending;
    emit actions->ruledSpellCastPendingChanged(true);
    RuledActions::sendRuledCommandExpectingAck(actions->player->getGame(), *built, [this](bool accepted) {
        if (!actions->pendingRuledSpellCast.valid || !actions->pendingRuledSpellCast.submissionPending) {
            return;
        }
        actions->pendingRuledSpellCast.submissionPending = false;
        if (accepted) {
            reconcileEnginePendingSpellCast();
            startOrRefresh();
        } else {
            actions->pendingRuledSpellCast.stage = PendingRuledSpellCast::Stage::Announcing;
            emit actions->ruledSpellCastPendingChanged(true);
        }
    });
    return true;
}

bool RuledPaymentUi::completeActivateAbility()
{
    auto &pending = actions->pendingActivatedAbility;
    if (hasCounterGroupOffers(pending) || pending.counterGroupConfirmed) {
        if (pending.ownedBegin() || pending.transactionId() != 0 ||
            pending.stage() != PendingActivatedAbility::Stage::Announcing || !pending.counterGroupConfirmed ||
            RuledActions::gameplayInputLocked(actions->player->getGame())) {
            return false;
        }
        return beginAbilityActivation();
    }
    if (actions->pendingActivatedAbility.chosenOpponentTargets)
        return startOrRefresh(); // Only shared preview/payment may commit an engine announcement.
    if (RuledActions::gameplayInputLocked(actions->player->getGame())) {
        return false;
    }
    reconcilePendingRuledTargetSelections();
    if (!actions->pendingActivatedAbility.valid || actions->pendingActivatedAbility.waitingForTarget ||
        actions->pendingActivatedAbility.waitingForCost || actions->pendingActivatedAbility.waitingForMana) {
        return false;
    }

    auto built = RuledPaymentUi::buildActivationCommand(actions);
    if (!built) {
        cancelPendingActivatedAbility();
        return false;
    }
    auto &cmd = *built;
    std::string payload;
    if (!cmd.SerializeToString(&payload)) {
        actions->ruledPendingCast->clearAbility();
        resumeAfterManaAbility();
        return false;
    }
    Command_RuledPayload ruledPayload;
    ruledPayload.set_payload(payload);
    actions->sendGameCommand(ruledPayload);

    actions->manaPaymentCounterIds.clear();
    actions->midCastLandTapStack.clear();
    actions->clearLandTapUndoStack();
    emit actions->ruledAbilityActivationPendingChanged(false);
    emit actions->ruledAbilityCostPromptChanged();
    actions->ruledPendingCast->clearAbility();
    resumeAfterManaAbility();
    return true;
}

bool RuledPaymentUi::promptForNextRuledCastCostGroup()
{
    while (actions->pendingRuledSpellCast.valid &&
           actions->pendingRuledSpellCast.nextCastCostGroup < actions->pendingRuledSpellCast.castCostGroups.size()) {
        const auto &group =
            actions->pendingRuledSpellCast.castCostGroups.at(actions->pendingRuledSpellCast.nextCastCostGroup);
        for (const auto &coordinate : actions->pendingRuledSpellCast.selectedModeLinkedCastCosts) {
            if (coordinate.first != group.groupIndex ||
                ruledCastCostOptionAlreadySelected(actions->pendingRuledSpellCast, coordinate.first,
                                                   coordinate.second)) {
                continue;
            }
            const auto linked =
                std::find_if(group.options.cbegin(), group.options.cend(),
                             [&coordinate](const auto &o) { return o.optionIndex == coordinate.second; });
            if (linked == group.options.cend() || !linked->selectable) {
                cancelPendingRuledSpellCast();
                return false;
            }
            if (ruledCastCostUsesObjectChoice(linked->kind)) {
                actions->ruledPendingCast->awaitCastCostObject(*linked);
                emit actions->ruledSpellCastPendingChanged(true);
                return true;
            }
            if (ruledCastCostAddsMana(linked->kind)) {
                const auto additional = RuledPendingCast::parseSimpleManaCost(linked->additionalManaCost);
                for (auto it = additional.constBegin(); it != additional.constEnd(); ++it) {
                    actions->pendingRuledSpellCast.remainingCost[it.key()] += it.value();
                }
            }
            actions->pendingRuledSpellCast.castCostSelections.append(
                {group.groupIndex, linked->optionIndex, RuledPendingCastCostSelection::ObjectKind::None, 0, 0, 0});
        }
        const int selected = ruledCastCostGroupSelectionCount(actions->pendingRuledSpellCast, group.groupIndex);
        const bool hasSelectableOption =
            selected < group.max &&
            std::any_of(
                group.options.cbegin(), group.options.cend(),
                [&](const auto &option) {
                    const QPair<int, int> coordinate{group.groupIndex, option.optionIndex};
                    return option.selectable &&
                           !actions->pendingRuledSpellCast.modeLinkedCastCosts.contains(coordinate) &&
                           !ruledCastCostOptionAlreadySelected(actions->pendingRuledSpellCast, group.groupIndex,
                                                               option.optionIndex);
                });
        if (!hasSelectableOption && ruledCastCostGroupCanConfirm(actions->pendingRuledSpellCast, group)) {
            ++actions->pendingRuledSpellCast.nextCastCostGroup;
            continue;
        }
        if (!hasSelectableOption) {
            cancelPendingRuledSpellCast();
            return false;
        }
        emit actions->ruledSpellCastPendingChanged(true);
        actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(group.prompt);
        return true;
    }
    // The last group was completed or skipped. `pending` is still true, but the prompt owner has
    // changed to targeting or mana payment, so consumers must discard the cast-cost controls.
    if (actions->pendingRuledSpellCast.valid) {
        emit actions->ruledSpellCastPendingChanged(true);
    }
    return actions->pendingRuledSpellCast.valid;
}

/// CR 702.174a: the gift cost is choosing one opponent. With a single opponent there is nothing to
/// ask; otherwise the caster names one in a modal list. False when no gift was promised.
bool RuledPaymentUi::promiseGift(const RuledCastCostOption &option)
{
    const int optionIndex = option.optionIndex;
    const auto players = option.validPlayerIds;
    if (players.size() <= 1)
        return actions->ruledPendingCast->stageGift(optionIndex, players.value(0));
    const auto beforePrompt = actions->pendingRuledSpellCast;
    const auto chosen = promptGiftRecipient(actions->player, beforePrompt.cardName, players);
    // exec() can reconcile legal offers, cancel this announcement, or begin another.
    return chosen && actions->ruledPendingCast->giftPromptStillCurrent(beforePrompt, optionIndex, *chosen) &&
           actions->ruledPendingCast->stageGift(optionIndex, *chosen);
}

void RuledPaymentUi::selectPendingRuledCastCostOption(int optionIndex)
{
    if (optionIndex < 0) {
        if (!actions->ruledPendingCast->declineCastCostGroup())
            return;
        if (!promptForNextRuledCastCostGroup())
            return;
        if (ruledCastCostGroupsComplete(actions->pendingRuledSpellCast))
            continuePendingSpellAfterCastCostGroups();
        return;
    }
    if (!actions->isAwaitingRuledCastCostOption()) {
        return;
    }
    const auto group =
        actions->pendingRuledSpellCast.castCostGroups.at(actions->pendingRuledSpellCast.nextCastCostGroup);
    {
        const auto option = std::find_if(group.options.cbegin(), group.options.cend(),
                                         [optionIndex](const auto &entry) { return entry.optionIndex == optionIndex; });
        const QPair<int, int> coordinate{group.groupIndex, optionIndex};
        const auto selected = std::find_if(
            actions->pendingRuledSpellCast.castCostSelections.cbegin(),
            actions->pendingRuledSpellCast.castCostSelections.cend(), [&coordinate](const auto &selection) {
                return selection.groupIndex == coordinate.first && selection.optionIndex == coordinate.second;
            });
        if (selected != actions->pendingRuledSpellCast.castCostSelections.cend() &&
            !actions->pendingRuledSpellCast.modeLinkedCastCosts.contains(coordinate)) {
            if (option == group.options.cend())
                return;
            if (option->maximumX)
                actions->pendingRuledSpellCast.xValue = 0;
            if (ruledCastCostAddsMana(option->kind)) {
                const auto additional =
                    selected->repetitions
                        ? RuledPendingCast::repeatedCastCostFee(*option, *selected->repetitions)
                              .value_or(QMap<QChar, int>{})
                        : RuledPendingCast::parseSimpleManaCost(option->additionalManaCost);
                for (auto it = additional.constBegin(); it != additional.constEnd(); ++it)
                    actions->pendingRuledSpellCast.remainingCost[it.key()] -= it.value();
            }
            actions->pendingRuledSpellCast.castCostGenericReduction -= selected->genericCostReduction;
            actions->pendingRuledSpellCast.castCostSelections.erase(selected);
            emit actions->ruledSpellCastPendingChanged(true);
            return;
        }
        if (option == group.options.cend() || !option->selectable ||
            actions->pendingRuledSpellCast.modeLinkedCastCosts.contains(coordinate) ||
            ruledCastCostGroupSelectionCount(actions->pendingRuledSpellCast, group.groupIndex) >= group.max) {
            return;
        }
        if (option->maximumX) {
            const auto beforePrompt = actions->pendingRuledSpellCast;
            const auto chosenX = promptCastCostX(beforePrompt.cardName, *option);
            // exec() can reconcile legal offers, cancel this announcement, or begin another.
            if (!chosenX || !actions->ruledPendingCast->stageCastCostX(beforePrompt, optionIndex, *chosenX))
                return;
            if (actions->pendingRuledSpellCast.waitingForCastCostObject) {
                emit actions->ruledSpellCastPendingChanged(true);
                return;
            }
        } else if (ruledCastCostAddsMana(option->kind)) {
            if (option->maximumRepetitions) {
                const auto beforePrompt = actions->pendingRuledSpellCast;
                const auto count =
                    promptMultikickerCount(actions->pendingRuledSpellCast.cardName, *option->maximumRepetitions);
                // exec() can reconcile legal offers, cancel this announcement, or begin another.
                if (!actions->ruledPendingCast->repeatedCastCostPromptStillCurrent(beforePrompt, optionIndex))
                    return;
                if (!count) {
                    cancelPendingRuledSpellCast();
                    return;
                }
                if (*count == 0) {
                    selectPendingRuledCastCostOption(-1);
                    return;
                }
                if (!actions->ruledPendingCast->stageRepeatedCastCost(optionIndex, *count)) {
                    QMessageBox::warning(nullptr, RuledPlayerActions::tr("Multikicker"),
                                         RuledPlayerActions::tr("The combined cost exceeds the supported numeric range."));
                    return;
                }
            } else {
                const auto additional = RuledPendingCast::parseSimpleManaCost(option->additionalManaCost);
                for (auto it = additional.constBegin(); it != additional.constEnd(); ++it)
                    actions->pendingRuledSpellCast.remainingCost[it.key()] += it.value();
                actions->pendingRuledSpellCast.castCostSelections.append(
                    {group.groupIndex, option->optionIndex, RuledPendingCastCostSelection::ObjectKind::None, 0, 0, 0});
            }
        } else if (option->kind == RuledCastCostOptionKind::Gift) {
            if (!promiseGift(*option))
                return;
        } else if (ruledCastCostUsesObjectChoice(option->kind)) {
            actions->ruledPendingCast->awaitCastCostObject(*option);
            emit actions->ruledSpellCastPendingChanged(true);
            return;
        } else {
            actions->pendingRuledSpellCast.castCostSelections.append(
                {group.groupIndex, option->optionIndex, RuledPendingCastCostSelection::ObjectKind::None, 0, 0, 0});
        }
    }
    const auto &currentGroup =
        actions->pendingRuledSpellCast.castCostGroups.at(actions->pendingRuledSpellCast.nextCastCostGroup);
    if (ruledCastCostGroupSelectionCompletesImmediately(actions->pendingRuledSpellCast, currentGroup)) {
        confirmPendingRuledCastCostGroup();
        return;
    }
    emit actions->ruledSpellCastPendingChanged(true);
}

void RuledPaymentUi::confirmPendingRuledCastCostGroup()
{
    if (actions->isAwaitingRuledCastCostObject()) {
        const auto &group =
            actions->pendingRuledSpellCast.castCostGroups.at(actions->pendingRuledSpellCast.nextCastCostGroup);
        const auto option = std::find_if(group.options.cbegin(), group.options.cend(), [&](const auto &entry) {
            return entry.optionIndex == actions->pendingRuledSpellCast.activeCastCostOption;
        });
        auto selection =
            std::find_if(actions->pendingRuledSpellCast.castCostSelections.begin(),
                         actions->pendingRuledSpellCast.castCostSelections.end(), [&](const auto &entry) {
                             return entry.groupIndex == group.groupIndex &&
                                    entry.optionIndex == actions->pendingRuledSpellCast.activeCastCostOption;
                         });
        if (option == group.options.cend() || selection == actions->pendingRuledSpellCast.castCostSelections.end())
            return;
        const qint64 total = std::accumulate(
            selection->selectedObjectIds.cbegin(), selection->selectedObjectIds.cend(), qint64{0},
            [&](qint64 value, quint32 oid) { return value + selection->selectedObjectContributions.value(oid); });
        if (selection->selectedObjectIds.size() < option->objectMin ||
            selection->selectedObjectIds.size() > option->objectMax ||
            (option->aggregateMinimum > 0 && total < option->aggregateMinimum)) {
            actions->pendingRuledSpellCast.castCostObjectError =
                RuledPlayerActions::tr("The selected objects do not satisfy %1.").arg(option->label);
            emit actions->ruledSpellCastPendingChanged(true);
            return;
        }
        actions->pendingRuledSpellCast.waitingForCastCostObject = false;
        actions->pendingRuledSpellCast.activeCastCostOption = -1;
        actions->pendingRuledSpellCast.castCostObjectError.clear();
        const QPair<int, int> coordinate{group.groupIndex, option->optionIndex};
        if (!actions->pendingRuledSpellCast.selectedModeLinkedCastCosts.contains(coordinate)) {
            if (ruledCastCostGroupSelectionCompletesImmediately(actions->pendingRuledSpellCast, group)) {
                confirmPendingRuledCastCostGroup();
            } else {
                emit actions->ruledSpellCastPendingChanged(true);
            }
            return;
        }
        if (!promptForNextRuledCastCostGroup())
            return;
        if (ruledCastCostGroupsComplete(actions->pendingRuledSpellCast))
            continuePendingSpellAfterCastCostGroups();
        return;
    }
    if (!actions->isAwaitingRuledCastCostOption())
        return;
    const auto &group =
        actions->pendingRuledSpellCast.castCostGroups.at(actions->pendingRuledSpellCast.nextCastCostGroup);
    if (!ruledCastCostGroupCanConfirm(actions->pendingRuledSpellCast, group))
        return;
    ++actions->pendingRuledSpellCast.nextCastCostGroup;
    if (!promptForNextRuledCastCostGroup())
        return;
    if (!actions->pendingRuledSpellCast.waitingForCastCostObject && !actions->isAwaitingRuledCastCostOption())
        continuePendingSpellAfterCastCostGroups();
}

void RuledPaymentUi::backPendingRuledCastCostObject()
{
    if (!actions->pendingRuledSpellCast.valid || !actions->pendingRuledSpellCast.waitingForCastCostObject) {
        return;
    }
    const auto &group =
        actions->pendingRuledSpellCast.castCostGroups.at(actions->pendingRuledSpellCast.nextCastCostGroup);
    if (actions->pendingRuledSpellCast.selectedModeLinkedCastCosts.contains(
            {group.groupIndex, actions->pendingRuledSpellCast.activeCastCostOption})) {
        cancelPendingRuledSpellCast();
        return;
    }
    const auto selection =
        std::find_if(actions->pendingRuledSpellCast.castCostSelections.begin(),
                     actions->pendingRuledSpellCast.castCostSelections.end(), [&](const auto &entry) {
                         return entry.groupIndex == group.groupIndex &&
                                entry.optionIndex == actions->pendingRuledSpellCast.activeCastCostOption;
                     });
    if (selection != actions->pendingRuledSpellCast.castCostSelections.end())
        actions->pendingRuledSpellCast.castCostSelections.erase(selection);
    const auto option = std::find_if(group.options.cbegin(), group.options.cend(), [&](const auto &entry) {
        return entry.optionIndex == actions->pendingRuledSpellCast.activeCastCostOption;
    });
    if (option != group.options.cend() && option->maximumX)
        actions->pendingRuledSpellCast.xValue = 0;
    actions->pendingRuledSpellCast.waitingForCastCostObject = false;
    actions->pendingRuledSpellCast.activeCastCostOption = -1;
    actions->pendingRuledSpellCast.castCostObjectError.clear();
    emit actions->ruledSpellCastPendingChanged(true);
}

void RuledPaymentUi::continuePendingSpellAfterCastCostGroups()
{
    if (!ruledCastCostGroupsComplete(actions->pendingRuledSpellCast)) {
        return;
    }
    RuledClientState *const geh = actions->player->getGame()->getGameEventHandler()->ruled();
    if (actions->pendingRuledSpellCast.waitingForTarget && actions->ruledPendingCast->enterActiveTargetGroup(*geh)) {
        const auto activeGroup = currentRuledSpellTargetGroup(actions->pendingRuledSpellCast, *geh);
        const QString effectText = ruledPendingSpellTargetPrompt(actions->pendingRuledSpellCast, *geh);
        emit actions->ruledSpellTargetingChanged(true, effectText);
        if (activeGroup.has_value()) {
            emit actions->ruledMultiTargetSelectionUpdated(0, actions->pendingRuledSpellCast.minTargets,
                                                           ruledTargetSelectionDisplayMaximum(*activeGroup));
        }
        geh->emitLocalLog(effectText);
        return;
    }
    finalizePendingSpellManaCost();
    continuePendingSpellAfterChoice();
}

void RuledPaymentUi::continuePendingSpellAfterChoice()
{
    if (!actions->pendingRuledSpellCast.valid || actions->pendingRuledSpellCast.waitingForTarget ||
        actions->pendingRuledSpellCast.waitingForCost) {
        return;
    }
    if (actions->pendingRuledSpellCast.nextCostChoice < actions->pendingRuledSpellCast.costChoices.size()) {
        actions->pendingRuledSpellCast.waitingForCost = true;
        actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(
            actions->pendingRuledSpellPromptText());
        emit actions->ruledSpellCastPendingChanged(true);
        return;
    }
    actions->pendingRuledSpellCast.waitingForCost = false;
    if (!resolvePendingSpellFlexiblePips()) {
        return;
    }
    completePendingRuledSpellCast();
}

void RuledPaymentUi::continuePendingActivatedAbilityAfterChoice()
{
    if (!actions->pendingActivatedAbility.valid || actions->pendingActivatedAbility.waitingForTarget) {
        return;
    }
    RuledClientState *const state = actions->player->getGame()->getGameEventHandler()->ruled();
    auto &pending = actions->pendingActivatedAbility;
    if (!state) {
        return;
    }
    if (!resolvePendingAbilityCounterAllocation())
        return;
    if (hasCounterGroupOffers(pending)) {
        if (pending.ownedBegin() || pending.stage() != PendingActivatedAbility::Stage::Announcing ||
            pending.transactionId() != 0) {
            return;
        }
        if (!pending.counterGroupConfirmed) {
            const auto activeGroup = std::find_if(pending.costChoices.cbegin(), pending.costChoices.cend(),
                                                  [](const auto &choice) {
                                                      return choice.kind ==
                                                                 RuledCostChoiceKind::RemoveCountersFromPermanents &&
                                                             choice.counterRemovalGroup.has_value();
                                                  });
            if (activeGroup == pending.costChoices.cend()) {
                cancelPendingActivatedAbility();
                return;
            }
            pending.nextCostChoice = static_cast<int>(std::distance(pending.costChoices.cbegin(), activeGroup));
            pending.waitingForCost = true;
            pending.waitingForMana = false;
            emit actions->ruledAbilityCostPromptChanged();
            state->emitLocalLog(actions->pendingRuledAbilityCostPromptText());
            state->emitSpellTargetSelectionChanged();
            return;
        }

        pending.waitingForCost = false;
        pending.waitingForMana = false;
        const auto phyrexianPips = unresolvedPhyrexianPips(pending);
        if (!fixedFlexPaymentsMatch(pending, phyrexianPips)) {
            const PendingActivatedAbility captured = pending;
            QPointer<RuledPlayerActions> actionsGuard(actions);
            const QString fullCost = RuledPendingCast::formatRemainingCost(pending.remainingCost, pending.flexPips);
            const QString cardName = pending.cardName;
            QVector<int> selectedBranches;
            const bool accepted = promptFlexiblePipChoices(fullCost, cardName, phyrexianPips, selectedBranches);
            if (!actionsGuard) {
                return;
            }
            std::optional<QVector<ruled::v1::FlexPipPayment>> fixedPayments;
            if (accepted) {
                if (selectedBranches.size() != phyrexianPips.size()) {
                    return;
                }
                QVector<ruled::v1::FlexPipPayment> choices;
                choices.reserve(phyrexianPips.size());
                for (int index = 0; index < phyrexianPips.size(); ++index) {
                    const auto payment = RuledPendingCast::flexPipPaymentForChoice(
                        phyrexianPips.at(index), selectedBranches.at(index));
                    if (!payment)
                        return;
                    choices.append(*payment);
                }
                fixedPayments = std::move(choices);
            }
            auto *latestState = actionsGuard->player->getGame()->getGameEventHandler()->ruled();
            if (!latestState ||
                !actionsGuard->ruledPendingCast->applyCounterGroupFlexibleChoiceAfterPrompt(
                    *latestState, captured, fixedPayments)) {
                return;
            }
            if (!accepted) {
                cancelPendingActivatedAbility();
                return;
            }
        }
        beginAbilityActivation();
        return;
    }
    ruledDispatchPendingAbilityCostOperation(
        *state, pending, [this]() { cancelPendingActivatedAbility(); }, [this, state]() {
            auto &pending = actions->pendingActivatedAbility;
            if (pending.chosenOpponentTargets) {
                if (pending.stage() == PendingActivatedAbility::Stage::Announcing)
                    beginAbilityActivation();
                else
                    startOrRefresh();
                return;
            }
            if (!RuledPendingCast::chooseCounterCosts(nullptr, pending)) {
                cancelPendingActivatedAbility();
                return;
            }
            if (!pending.targetingCostApplied && !pending.selectedTargets.isEmpty()) {
                const auto data = currentRuledPendingAbilityTargetData(pending, *state);
                if (!data) {
                    cancelPendingActivatedAbility();
                    return;
                }
                QVector<QVector<quint32>> grouped;
                for (const auto &target : pending.selectedTargets) {
                    while (grouped.size() <= static_cast<int>(target.ref.group_index()))
                        grouped.append(QVector<quint32>{});
                    grouped[static_cast<int>(target.ref.group_index())].append(target.ref.object_id());
                }
                const int increase =
                    ruledTargetingCostForSelection(*data, grouped, {}, actions->player->getPlayerInfo()->getId());
                if (increase > 0) {
                    pending.remainingCost[QChar('X')] += increase;
                }
                pending.targetingCostApplied = true;
            }
            if (pending.nextCostChoice < pending.costChoices.size()) {
                pending.waitingForCost = true;
                const auto &choice = pending.costChoices.at(pending.nextCostChoice);
                emit actions->ruledAbilityCostPromptChanged();
                state->emitLocalLog(actions->pendingRuledAbilityCostPromptText());
                if (ruledCostUsesObjectRefs(choice)) {
                    const auto progress = ruledPendingGraveyardCostSelectionProgress(pending);
                    emit actions->ruledGraveyardCostSelectionChanged(
                        progress && ruledCostZoneAccepts(progress->zone, RuledCostChoiceZone::Graveyard),
                        static_cast<int>(progress ? progress->required : choice.min), 0);
                }
                return;
            }
            pending.waitingForCost = false;
            if (startOrRefresh())
                return;
            emit actions->ruledGraveyardCostSelectionChanged(false, 0, 0);
            emit actions->ruledAbilityCostPromptChanged();
            if (!resolvePendingAbilityFlexiblePips()) {
                return;
            }
            ruledApplyFlooredGenericReduction(pending);
            if (RuledPendingCast::totalRemainingForCost(pending.remainingCost, pending.flexPips) > 0) {
                pending.waitingForMana = true;
                emit actions->ruledAbilityActivationPendingChanged(true);
                emit actions->ruledAbilityManaPromptChanged();
            } else {
                completeActivateAbility();
            }
        });
}

bool RuledPaymentUi::tryReducePendingAbilityRemainingCostOnePip(bool colorlessMana, QChar coloredMana)
{
    if (!actions->pendingActivatedAbility.valid || !actions->pendingActivatedAbility.waitingForMana) {
        return false;
    }
    return RuledPendingCast::applyManaPipToFlexibleCost(actions->pendingActivatedAbility.remainingCost,
                                                        actions->pendingActivatedAbility.flexPips, colorlessMana,
                                                        coloredMana);
}

void RuledPaymentUi::finishPendingAbilityManaPaymentStep()
{
    if (RuledPendingCast::totalRemainingForCost(actions->pendingActivatedAbility.remainingCost,
                                                actions->pendingActivatedAbility.flexPips) == 0) {
        actions->pendingActivatedAbility.waitingForMana = false;
        completeActivateAbility();
        return;
    }
    emit actions->ruledAbilityManaPromptChanged();
    actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(
        RuledPlayerActions::tr("Pay mana for %1: %2 remaining (click mana counters).")
            .arg(actions->pendingActivatedAbility.cardName,
                 RuledPendingCast::formatRemainingCost(actions->pendingActivatedAbility.remainingCost,
                                                       actions->pendingActivatedAbility.flexPips)));
}

bool RuledPaymentUi::tryReducePendingSpellRemainingCostOnePip(bool colorlessMana, QChar coloredMana)
{
    if (!actions->pendingRuledSpellCast.valid ||
        actions->pendingRuledSpellCast.stage != PendingRuledSpellCast::Stage::Paying ||
        actions->pendingRuledSpellCast.waitingForTarget || actions->pendingRuledSpellCast.waitingForCost) {
        return false;
    }
    return RuledPendingCast::applyManaPipToFlexibleCost(actions->pendingRuledSpellCast.remainingCost,
                                                        actions->pendingRuledSpellCast.flexPips, colorlessMana,
                                                        coloredMana);
}

void RuledPaymentUi::finishPendingSpellManaPaymentStep()
{
    if (startOrRefresh())
        return;
    if (RuledPendingCast::totalRemainingForCost(actions->pendingRuledSpellCast.remainingCost,
                                                actions->pendingRuledSpellCast.flexPips) == 0) {
        completePendingRuledSpellCast();
        return;
    }
    emit actions->ruledSpellManaPromptChanged();
    actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(
        RuledPlayerActions::tr("Pay mana for %1: %2 remaining (click mana counters).")
            .arg(actions->pendingRuledSpellCast.cardName,
                 RuledPendingCast::formatRemainingCost(actions->pendingRuledSpellCast.remainingCost,
                                                       actions->pendingRuledSpellCast.flexPips)));
}

bool RuledPaymentUi::tryPayRuledAbilityWithCounter(const QString &counterName)
{
    if (payMana(counterName))
        return true;
    if (!actions->pendingActivatedAbility.valid || !actions->pendingActivatedAbility.waitingForMana) {
        return false;
    }
    const QString rawLower = counterName.trimmed().toLower();
    const bool colorlessOnly = (rawLower == QLatin1String("x") || rawLower == QLatin1String("c"));
    QChar sym;
    if (!colorlessOnly) {
        const QString n = counterName.trimmed().toUpper();
        if (n.size() != 1 || !QStringLiteral("WUBRGC").contains(n.at(0))) {
            return false;
        }
        sym = n.at(0);
    } else {
        sym = QChar();
    }

    int counterId = -1;
    for (auto it = actions->player->getCounters().constBegin(); it != actions->player->getCounters().constEnd(); ++it) {
        if (it.value() && it.value()->getName().trimmed().compare(counterName.trimmed(), Qt::CaseInsensitive) == 0) {
            counterId = it.key();
            break;
        }
    }
    if (counterId < 0) {
        return false;
    }

    if (!tryReducePendingAbilityRemainingCostOnePip(colorlessOnly, sym)) {
        return false;
    }

    actions->manaPaymentCounterIds.append(counterId);
    // CR 106/605: the mana pool is engine-owned and the server rejects client IncCounter on pool
    // counters; the real deduction lands engine-side when the activation is sent (echoed back as
    // ManaPoolUpdated). Reflect the pending spend immediately by decrementing the displayed counter
    // locally so the player sees their pool drain pip-by-pip and can't over-click mana they lack;
    // cancelPendingActivatedAbility restores it if the activation is abandoned.
    if (auto *counter = actions->player->getCounters().value(counterId, nullptr)) {
        counter->setValue(counter->getValue() - 1);
    }
    finishPendingAbilityManaPaymentStep();
    return true;
}

bool RuledPaymentUi::tryPayRuledRestrictedMana(quint32 groupId, QChar symbol)
{
    if (payMana(QString(symbol), groupId))
        return true;
    if (!actions->player->getPlayerInfo()->getLocal() ||
        RuledActions::gameplayInputLocked(actions->player->getGame())) {
        return false;
    }
    const QChar normalized = symbol.toUpper() == QLatin1Char('X') ? QLatin1Char('C') : symbol.toUpper();
    if (!QStringLiteral("WUBRGC").contains(normalized)) {
        return false;
    }

    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!state) {
        return false;
    }
    const auto groups = state->restrictedManaForPlayer(actions->player->getPlayerInfo()->getId());
    const auto group =
        std::find_if(groups.cbegin(), groups.cend(), [groupId](const auto &entry) { return entry.groupId == groupId; });
    if (group == groups.cend() ||
        group->countForSymbol(normalized) <= ruledRestrictedManaOptimisticSpendCount(groupId, normalized)) {
        return false;
    }

    bool reduced = false;
    if (actions->pendingActivatedAbility.valid && actions->pendingActivatedAbility.waitingForMana &&
        eligibleRestrictedManaForPendingAbility().contains(groupId)) {
        reduced = tryReducePendingAbilityRemainingCostOnePip(normalized == QLatin1Char('C'), normalized);
        if (reduced) {
            actions->restrictedManaPaymentSelections[groupId][normalized] += 1;
            emit actions->ruledRestrictedManaStagingChanged();
            finishPendingAbilityManaPaymentStep();
        }
        return reduced;
    }
    if (actions->pendingRuledSpellCast.valid && !actions->pendingRuledSpellCast.waitingForTarget &&
        !actions->pendingRuledSpellCast.waitingForCost &&
        state
            ->eligibleRestrictedManaForCast(
                actions->pendingRuledSpellCast.handIndex, actions->pendingRuledSpellCast.faceIndex,
                actions->pendingRuledSpellCast.source, actions->pendingRuledSpellCast.castMethod,
                actions->pendingRuledSpellCast.castingPermissionId, actions->pendingRuledSpellCast.prototyped)
            .contains(groupId)) {
        reduced = tryReducePendingSpellRemainingCostOnePip(normalized == QLatin1Char('C'), normalized);
        if (reduced) {
            actions->restrictedManaPaymentSelections[groupId][normalized] += 1;
            emit actions->ruledRestrictedManaStagingChanged();
            finishPendingSpellManaPaymentStep();
        }
    }
    return reduced;
}

void RuledPaymentUi::cancelPendingActivatedAbility()
{
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    auto &local = actions->pendingActivatedAbility;
    const int actorPlayerId = actions->player->getPlayerInfo()->getId();
    if (local.paymentFailed() || (local.counterGroupConfirmed && local.hasInitializedPayment())) {
        auto command = ruledCancelCounterGroupPayment(*state, local, actorPlayerId);
        if (!command) {
            return;
        }
        const auto transaction = command->cancel_ability_activation().transaction_id();
        RuledActions::sendRuledCommandExpectingAck(
            actions->player->getGame(), *command, [this, transaction](bool accepted) {
                auto &current = actions->pendingActivatedAbility;
                if (!current.valid || current.transactionId() != transaction)
                    return;
                if (!accepted) {
                    current.rejectCancel();
                    reconcileEnginePendingAbilityActivation();
                    startOrRefresh();
                } else {
                    actions->ruledPendingCast->clearAbility();
                    clear();
                    emit actions->ruledActivatedAbilityTargetPendingChanged(false, {});
                    emit actions->ruledAbilityActivationPendingChanged(false);
                }
            });
        return;
    }
    if (state->pendingAbilityActivation && local.chosenOpponentTargets) {
        const auto &engine = *state->pendingAbilityActivation;
        if (engine.actor_player_id() != actions->player->getPlayerInfo()->getId() ||
            !engine.can_cancel() || ruledActivationNestedChoice(*state) || state->isEngineCommandPending())
            return;
        ruled::v1::RuledCommand command;
        command.mutable_cancel_ability_activation()->set_transaction_id(engine.transaction_id());
        command.mutable_cancel_ability_activation()->set_expected_revision(engine.revision());
        const auto transaction = engine.transaction_id();
        if (!actions->pendingActivatedAbility.beginCancel())
            return;
        RuledActions::sendRuledCommandExpectingAck(
            actions->player->getGame(), command, [this, transaction](bool accepted) {
                auto &local = actions->pendingActivatedAbility;
                if (!local.valid || local.transactionId() != transaction)
                    return;
                if (!accepted) {
                    local.rejectCancel();
                    reconcileEnginePendingAbilityActivation();
                    startOrRefresh();
                } else {
                    actions->ruledPendingCast->clearAbility();
                    clear();
                    emit actions->ruledActivatedAbilityTargetPendingChanged(false, {});
                    emit actions->ruledAbilityActivationPendingChanged(false);
                }
            });
        return;
    }
    if (actions->pendingActivatedAbility.stage() == PendingActivatedAbility::Stage::BeginPending)
        return;
    if (!actions->pendingActivatedAbility.valid) {
        return;
    }
    const bool restartAfterTargetInvalidation = actions->pendingActivatedAbility.restartAfterTargetInvalidation;
    const QString abilityText = actions->pendingActivatedAbility.abilityText;
    const QString cardName = actions->pendingActivatedAbility.cardName;

    // Restore the mana counters drained pip-by-pip toward this activation. The activation was never
    // sent, so the engine never spent the mana (the pool is engine-owned; the display was only
    // decremented locally — see tryPayRuledAbilityWithCounter). Any lands tapped to float mana stay
    // floated and remain undoable via the engine's UndoManaAbility (the Undo button).
    for (int i = actions->manaPaymentCounterIds.size() - 1; i >= 0; --i) {
        if (auto *counter = actions->player->getCounters().value(actions->manaPaymentCounterIds[i], nullptr)) {
            counter->setValue(counter->getValue() + 1);
        }
    }
    actions->manaPaymentCounterIds.clear();
    clearRestrictedManaPaymentSelections();
    actions->midCastLandTapStack.clear();

    actions->ruledPendingCast->clearAbility();
    startOrRefresh();
    actions->player->getGame()->getGameEventHandler()->ruled()->emitSpellTargetSelectionChanged();
    emit actions->ruledActivatedAbilityTargetPendingChanged(false, {});
    emit actions->ruledAbilityActivationPendingChanged(false);
    emit actions->ruledAbilityCostPromptChanged();
    emit actions->ruledGraveyardCostSelectionChanged(false, 0, 0);
    resumeAfterManaAbility();
    emit actions->landTapUndoAvailableChanged(actions->landTapUndoCurrentlyAvailable());
    if (restartAfterTargetInvalidation) {
        actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(
            RuledPlayerActions::tr("Canceled activating %1 because its target changed during payment. Choose the ability again.")
                .arg(cardName.isEmpty() ? abilityText : cardName));
    } else {
        actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(
            RuledPlayerActions::tr("Canceled activating %1.").arg(cardName.isEmpty() ? abilityText : cardName));
    }
}

Command_RuledPayload *RuledPaymentUi::newRuledPayloadActivateManaAbilityForLand(CardItem *card, QChar desiredColor)
{
    if (!card || !RuledActions::isRuledGame(actions->player->getGame()) ||
        RuledActions::gameplayInputLocked(actions->player->getGame())) {
        return nullptr;
    }
    RuledClientState *handler = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!handler) {
        return nullptr;
    }
    const int ownerPlayerId = card->getOwner() ? card->getOwner()->getPlayerInfo()->getId() : -1;
    const quint32 oid = handler->engineOidForCardId(ownerPlayerId, card->getId());
    if (oid == 0) {
        return nullptr;
    }
    // CR 605: pick this permanent's first mana ability and, when it offers multiple options,
    // preserve the requested color choice even if its current output is zero.
    const auto abilities = handler->activatedAbilitiesForOid(oid);
    int abilityIndex = -1;
    int optionIndex = 0;
    for (int i = 0; i < abilities.size(); ++i) {
        if (!abilities.at(i) || !abilities.at(i)->isManaAbility()) {
            continue;
        }
        abilityIndex = i;
        if (!desiredColor.isNull()) {
            const QStringList options = abilities.at(i)->manaOptionsForSelection();
            for (int o = 0; o < options.size(); ++o) {
                if (options.at(o).contains(desiredColor.toUpper())) {
                    optionIndex = o;
                    break;
                }
            }
        }
        break;
    }
    if (abilityIndex < 0) {
        return nullptr; // not a mana source
    }

    ruled::v1::RuledCommand rc;
    auto *aa = rc.mutable_activate_ability();
    aa->set_source_object_id(oid);
    aa->set_source_zone(ruled::v1::ABILITY_SOURCE_ZONE_BATTLEFIELD);
    aa->set_expected_zone_change_generation(handler->abilitySourceGeneration(oid));
    aa->set_ability_index(static_cast<uint32_t>(abilityIndex));
    aa->set_mana_option_index(static_cast<uint32_t>(optionIndex));
    std::string payload;
    if (!rc.SerializeToString(&payload)) {
        return nullptr;
    }
    auto *cmd = new Command_RuledPayload;
    cmd->set_payload(payload);
    return cmd;
}

bool RuledPaymentUi::tryPayRuledSpellWithCounter(const QString &counterName)
{
    if (payMana(counterName))
        return true;
    if (!actions->pendingRuledSpellCast.valid) {
        return false;
    }
    // Cast flow picks targets before mana (see tryStartRuledSpellCast). Paying mana here while
    // still waiting for a target would complete the cast with no targets and burn pool counters.
    if (actions->pendingRuledSpellCast.waitingForTarget || actions->pendingRuledSpellCast.waitingForCost) {
        actions->player->getGame()->getGameEventHandler()->ruled()->emitLocalLog(
            RuledPlayerActions::tr("Finish choosing targets and additional costs for %1 before paying mana.")
                .arg(actions->pendingRuledSpellCast.cardName));
        return false;
    }
    const QString rawLower = counterName.trimmed().toLower();
    const bool colorlessOnly = (rawLower == QLatin1String("x") || rawLower == QLatin1String("c"));
    QChar sym;
    if (!colorlessOnly) {
        const QString n = counterName.trimmed().toUpper();
        if (n.size() != 1 || !QStringLiteral("WUBRGC").contains(n.at(0))) {
            return false;
        }
        sym = n.at(0);
    } else {
        sym = QChar();
    }

    int counterId = -1;
    for (auto it = actions->player->getCounters().constBegin(); it != actions->player->getCounters().constEnd(); ++it) {
        if (it.value() && it.value()->getName().trimmed().compare(counterName.trimmed(), Qt::CaseInsensitive) == 0) {
            counterId = it.key();
            break;
        }
    }
    if (counterId < 0) {
        return false;
    }

    if (!tryReducePendingSpellRemainingCostOnePip(colorlessOnly, sym)) {
        return false;
    }

    actions->manaPaymentCounterIds.append(counterId);
    // CR 106/605: the mana pool is engine-owned and the server rejects client IncCounter on pool
    // counters; the real deduction lands engine-side when the cast is sent (echoed back as
    // ManaPoolUpdated). Reflect the pending spend immediately by decrementing the displayed counter
    // locally so the player sees their pool drain pip-by-pip and can't over-click mana they lack;
    // cancelPendingRuledSpellCast restores it if the cast is abandoned.
    if (auto *counter = actions->player->getCounters().value(counterId, nullptr)) {
        counter->setValue(counter->getValue() - 1);
    }
    finishPendingSpellManaPaymentStep();
    return true;
}

bool RuledPaymentUi::tryPayRuledResolutionWithCounter(const QString &counterName)
{
    if (payMana(counterName))
        return true;
    if (!actions->resolutionPaymentActive || actions->resolutionPaymentSubmissionPending ||
        actions->resolutionPaymentRemaining <= 0) {
        return false;
    }
    const QString normalized = counterName.trimmed().toUpper();
    if (normalized.size() != 1 || !QStringLiteral("WUBRGCX").contains(normalized.at(0))) {
        return false;
    }

    int counterId = -1;
    for (auto it = actions->player->getCounters().constBegin(); it != actions->player->getCounters().constEnd(); ++it) {
        if (it.value() && it.value()->getName().trimmed().compare(counterName.trimmed(), Qt::CaseInsensitive) == 0) {
            counterId = it.key();
            break;
        }
    }
    if (counterId < 0) {
        return false;
    }

    actions->resolutionPaymentCounterIds.append(counterId);
    --actions->resolutionPaymentRemaining;
    if (auto *counter = actions->player->getCounters().value(counterId, nullptr)) {
        counter->setValue(counter->getValue() - 1);
    }
    emit actions->ruledResolutionManaPromptChanged();

    if (actions->resolutionPaymentRemaining == 0 && !RuledActions::gameplayInputLocked(actions->player->getGame())) {
        if (auto *handler = actions->player->getGame()->getGameEventHandler()->ruled();
            handler && handler->resolutionPaymentCurrentlyLegal()) {
            actions->resolutionPaymentSubmissionPending = true;
            handler->payResolutionMana();
        }
    }
    return true;
}

void RuledPaymentUi::syncRuledResolutionPayment(bool active, int genericCost)
{
    Q_UNUSED(active);
    Q_UNUSED(genericCost);
    actions->resolutionPaymentActive = false;
    startOrRefresh();
}

int RuledPaymentUi::ruledManaCounterOptimisticSpendCount(int counterId) const
{
    // Once submitted, the incoming pool snapshot already includes the resolution payment.
    // Retain the staged IDs for rejection recovery, but do not deduct them from that snapshot.
    return actions->manaPaymentCounterIds.count(counterId) + optimisticManaCounterSpendCount(counterId) +
           (actions->resolutionPaymentSubmissionPending ? 0 : actions->resolutionPaymentCounterIds.count(counterId));
}

int RuledPaymentUi::ruledRestrictedManaOptimisticSpendCount(quint32 groupId, QChar symbol) const
{
    const QChar normalized = symbol.toUpper() == QLatin1Char('X') ? QLatin1Char('C') : symbol.toUpper();
    return actions->restrictedManaPaymentSelections.value(groupId).value(normalized) +
           restrictedManaSpendCount(groupId, normalized);
}

bool RuledPaymentUi::ruledRestrictedManaPaymentPending() const
{
    return !actions->restrictedManaPaymentSelections.isEmpty() || !actions->pendingRuledSpellPromptText().isEmpty() ||
           !actions->pendingRuledAbilityPromptText().isEmpty();
}

bool RuledPaymentUi::ruledRestrictedManaGroupEligible(quint32 groupId) const
{
    if (actions->restrictedManaPaymentSelections.contains(groupId)) {
        return true;
    }
    const auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!state) {
        return false;
    }
    if (actions->pendingActivatedAbility.valid && actions->pendingActivatedAbility.waitingForMana) {
        return eligibleRestrictedManaForPendingAbility().contains(groupId);
    }
    if (actions->pendingRuledSpellCast.valid && !actions->pendingRuledSpellCast.waitingForTarget &&
        !actions->pendingRuledSpellCast.waitingForCost) {
        if (actions->pendingRuledSpellCast.engineTransactionId != 0) {
            return state->eligibleRestrictedManaForPendingCast().contains(groupId);
        }
        return state
            ->eligibleRestrictedManaForCast(
                actions->pendingRuledSpellCast.handIndex, actions->pendingRuledSpellCast.faceIndex,
                actions->pendingRuledSpellCast.source, actions->pendingRuledSpellCast.castMethod,
                actions->pendingRuledSpellCast.castingPermissionId, actions->pendingRuledSpellCast.prototyped)
            .contains(groupId);
    }
    return true;
}

void RuledPaymentUi::clearRestrictedManaPaymentSelections()
{
    if (actions->restrictedManaPaymentSelections.isEmpty()) {
        return;
    }
    actions->restrictedManaPaymentSelections.clear();
    emit actions->ruledRestrictedManaStagingChanged();
}

QSet<quint32> RuledPaymentUi::eligibleRestrictedManaForPendingAbility() const
{
    const auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!state || !actions->pendingActivatedAbility.valid) {
        return {};
    }
    if (actions->pendingActivatedAbility.transactionId() != 0 && state->pendingAbilityActivation &&
        state->pendingAbilityActivation->transaction_id() == actions->pendingActivatedAbility.transactionId()) {
        QSet<quint32> eligible;
        for (const auto id : state->pendingAbilityActivation->eligible_restricted_mana_group_ids())
            eligible.insert(id);
        return eligible;
    }
    if (actions->pendingActivatedAbility.permanentAction) {
        const auto action = state->permanentActionFor(actions->pendingActivatedAbility.permanentOid,
                                                      actions->pendingActivatedAbility.expectedZoneChangeGeneration,
                                                      actions->pendingActivatedAbility.permanentActionKind,
                                                      actions->pendingActivatedAbility.permanentActionFaceIndex,
                                                      actions->pendingActivatedAbility.permanentActionFaceUpProcedure,
                                                      actions->pendingActivatedAbility.permanentActionPlotForManaCost);
        return action.has_value() ? action->eligibleRestrictedManaGroupIds : QSet<quint32>{};
    }
    return state->eligibleRestrictedManaForAbility(actions->pendingActivatedAbility.permanentOid,
                                                   actions->pendingActivatedAbility.abilityIndex);
}

void RuledPaymentUi::declineRuledResolutionPayment()
{
    if (auto *state = actions->player->getGame()->getGameEventHandler()->ruled(); state->isResolutionPaymentActive()) {
        if (!state->payment.submitting)
            state->declineResolutionMana();
        return;
    }
    if (!actions->resolutionPaymentActive || actions->resolutionPaymentSubmissionPending) {
        return;
    }
    for (int i = actions->resolutionPaymentCounterIds.size() - 1; i >= 0; --i) {
        if (auto *counter = actions->player->getCounters().value(actions->resolutionPaymentCounterIds[i], nullptr)) {
            counter->setValue(counter->getValue() + 1);
        }
    }
    actions->resolutionPaymentCounterIds.clear();
    actions->resolutionPaymentAutoAppliedGroups.clear();
    actions->resolutionPaymentAutoAppliedPendingGroup = 0;
    actions->resolutionPaymentSubmissionPending = true;
    if (auto *handler = actions->player->getGame()->getGameEventHandler()->ruled()) {
        handler->declineResolutionMana();
    }
}

void RuledPaymentUi::cancelAttackDeclaration()
{
    auto *game = actions->player->getGame();
    auto *state = game->getGameEventHandler()->ruled();
    if (context() != Context::Attack || !state->pendingAttackDeclaration || state->payment.submitting ||
        RuledActions::gameplayInputLocked(game))
        return;

    const auto transactionId = state->pendingAttackDeclaration->transaction_id();
    ruled::v1::RuledCommand command;
    auto *cancel = command.mutable_cancel_attack_declaration();
    cancel->set_transaction_id(transactionId);
    cancel->set_expected_revision(state->pendingAttackDeclaration->revision());
    RuledActions::sendRuledCommandExpectingAck(game, command, [this, transactionId](bool accepted) {
        auto *current = actions->player->getGame()->getGameEventHandler()->ruled();
        if (accepted) {
            current->finishAttackDeclarationCancellation(transactionId);
            return;
        }
        if (current->pendingAttackDeclaration &&
            current->pendingAttackDeclaration->transaction_id() == transactionId) {
            startOrRefresh();
            changed();
        }
    });
}

void RuledPaymentUi::clearVariableManaContributionSelection()
{
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!state || !state->isVariableManaContribution()) {
        return;
    }
    auto &model = state->payment;
    restoreOptimisticManaCounters(model.takeAllOptimisticManaCounterIds());
    model.clear();
    startOrRefresh();
}

void RuledPaymentUi::finishRuledResolutionPaymentSubmission(bool accepted)
{
    if (!accepted) {
        for (int i = actions->resolutionPaymentCounterIds.size() - 1; i >= 0; --i) {
            if (auto *counter =
                    actions->player->getCounters().value(actions->resolutionPaymentCounterIds[i], nullptr)) {
                counter->setValue(counter->getValue() + 1);
            }
        }
    }
    actions->resolutionPaymentActive = false;
    actions->resolutionPaymentSubmissionPending = false;
    actions->resolutionPaymentRemaining = 0;
    actions->resolutionPaymentCounterIds.clear();
    actions->resolutionPaymentAutoAppliedGroups.clear();
    actions->resolutionPaymentAutoAppliedPendingGroup = 0;
    emit actions->ruledResolutionManaPromptChanged();
}

void RuledPaymentUi::autoApplyFloatedManaToPendingCost(const QString &counterName, int amount)
{
    const auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    if (state && state->isVariableManaContribution() && !actions->pendingRuledSpellCast.valid &&
        !(actions->pendingActivatedAbility.valid && actions->pendingActivatedAbility.waitingForMana)) {
        // Mana produced while the contribution prompt is open remains in the pool until the player
        // explicitly confirms how much to spend. This keeps an empty contribution selectable.
        return;
    }
    if (autoPayMana(counterName, amount))
        return;
    if (amount <= 0) {
        return;
    }
    // CR 605/106: mana produced while a spell or ability is mid-payment is applied straight to that
    // pending cost (it goes "toward the spell", not into the pool) — the pre-engine-owned behavior the
    // player expects when they tap a land after clicking a spell. Each produced pip is routed through
    // the same pay step a pool-counter click uses (reduce the remaining cost AND decrement the displayed
    // counter), so the just-floated mana never lingers visibly in the pool and producing/spending can't
    // double-count. A spell waiting on a target is skipped (mana comes after targets). Pips the pending
    // cost cannot use (wrong color, nothing left to pay) are left floating for later use.
    const int resolutionCounterCountBefore = actions->resolutionPaymentCounterIds.size();
    for (int i = 0; i < amount; ++i) {
        if (actions->pendingRuledSpellCast.valid && !actions->pendingRuledSpellCast.waitingForTarget) {
            if (tryPayRuledSpellWithCounter(counterName)) {
                continue;
            }
        }
        if (actions->pendingActivatedAbility.valid && actions->pendingActivatedAbility.waitingForMana) {
            if (tryPayRuledAbilityWithCounter(counterName)) {
                continue;
            }
        }
        if (tryPayRuledResolutionWithCounter(counterName)) {
            continue;
        }
        break;
    }
    const int autoAppliedToResolution = actions->resolutionPaymentCounterIds.size() - resolutionCounterCountBefore;
    if (autoAppliedToResolution > 0) {
        // One mana ability can update several coloured pool counters. Collect every pip from this
        // engine command into one Undo group; resumePendingRuledPaymentAfterEngineCommand closes it.
        actions->resolutionPaymentAutoAppliedPendingGroup += autoAppliedToResolution;
    }
}

void RuledPaymentUi::confirmRuledGraveyardCostSelection()
{
    if (!actions->isAwaitingRuledGraveyardCostSelection()) {
        return;
    }
    reconcilePendingRuledTargetSelections();
    if (!actions->isAwaitingRuledGraveyardCostSelection()) {
        return;
    }
    const bool spellTap = actions->isAwaitingRuledSpellCostSelection() &&
                          ruledCostUsesObjectRefs(actions->pendingRuledSpellCast.costChoices.at(
                              actions->pendingRuledSpellCast.nextCostChoice));
    const auto progress = spellTap ? ruledPendingGraveyardCostSelectionProgress(actions->pendingRuledSpellCast)
                                   : ruledPendingGraveyardCostSelectionProgress(actions->pendingActivatedAbility);
    if (!progress.has_value() || !progress->confirmable) {
        return;
    }
    emit actions->ruledGraveyardCostSelectionChanged(false, 0, 0);
    if (spellTap) {
        ++actions->pendingRuledSpellCast.nextCostChoice;
        actions->pendingRuledSpellCast.waitingForCost = false;
        continuePendingSpellAfterChoice();
    } else {
        ++actions->pendingActivatedAbility.nextCostChoice;
        actions->pendingActivatedAbility.waitingForCost = false;
        continuePendingActivatedAbilityAfterChoice();
    }
}

void RuledPaymentUi::confirmRuledCounterGroupSelection()
{
    if (!actions->isAwaitingRuledCounterGroupSelection() ||
        RuledActions::gameplayInputLocked(actions->player->getGame())) {
        return;
    }
    const quint64 capturedDraftId = actions->pendingActivatedAbility.draftId;
    reconcilePendingRuledTargetSelections();
    auto &pending = actions->pendingActivatedAbility;
    if (!pending.valid || pending.draftId != capturedDraftId ||
        !actions->isAwaitingRuledCounterGroupSelection() ||
        !actions->ruledPendingCast->ruledCounterGroupSelectionConfirmable()) {
        return;
    }
    if (!ruledConfirmCounterContributions(pending)) {
        return;
    }
    pending.waitingForCost = false;
    pending.waitingForMana = false;
    emit actions->ruledAbilityCostPromptChanged();
    if (auto *state = actions->player->getGame()->getGameEventHandler()->ruled()) {
        state->emitSpellTargetSelectionChanged();
    }
    continuePendingActivatedAbilityAfterChoice();
}

void RuledPaymentUi::cancelRuledCounterGroupSelection()
{
    const auto &ability = actions->pendingActivatedAbility;
    if (actions->isAwaitingRuledCounterGroupSelection() || hasCounterGroupOffers(ability) ||
        ability.counterGroupConfirmed || ability.paymentFailed()) {
        cancelPendingActivatedAbility();
    }
}

bool RuledPaymentUi::retryCounterGroupPayment(quint64 transactionId, quint64 revision)
{
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!state || !ruledRetryCounterGroupPayment(*state,
                                                actions->pendingActivatedAbility,
                                                actions->player->getPlayerInfo()->getId(),
                                                transactionId,
                                                revision)) {
        return false;
    }
    schedule();
    changed();
    return true;
}

void RuledPaymentUi::cancelRuledGraveyardCostSelection()
{
    if (actions->isAwaitingRuledGraveyardCostSelection()) {
        if (actions->isAwaitingRuledSpellCostSelection()) {
            cancelPendingRuledSpellCast();
        } else {
            cancelPendingActivatedAbility();
        }
    }
}

void RuledPaymentUi::resumePendingRuledPaymentAfterEngineCommand()
{
    resumeAfterManaAbility();
    if (startOrRefresh())
        return;
    if (RuledActions::gameplayInputLocked(actions->player->getGame())) {
        return;
    }
    if (actions->resolutionPaymentAutoAppliedPendingGroup > 0) {
        actions->resolutionPaymentAutoAppliedGroups.append(actions->resolutionPaymentAutoAppliedPendingGroup);
        actions->resolutionPaymentAutoAppliedPendingGroup = 0;
    }
    switch (readyRuledPendingPaymentAction(actions->pendingRuledSpellCast, actions->pendingActivatedAbility)) {
        case RuledPendingPaymentAction::CastSpell:
            completePendingRuledSpellCast();
            break;
        case RuledPendingPaymentAction::ActivateAbility:
            actions->pendingActivatedAbility.waitingForMana = false;
            completeActivateAbility();
            break;
        case RuledPendingPaymentAction::None:
            break;
    }
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    if (actions->resolutionPaymentActive && !(state && state->isVariableManaContribution()) &&
        !actions->resolutionPaymentSubmissionPending &&
        actions->resolutionPaymentRemaining == 0) {
        if (state && state->resolutionPaymentCurrentlyLegal()) {
            actions->resolutionPaymentSubmissionPending = true;
            state->payResolutionMana();
        }
    }
}

void RuledPaymentUi::beginPermanentAction(const RuledPermanentAction &action, const QString &cardName)
{
    actions->manaPaymentCounterIds.clear();
    clearRestrictedManaPaymentSelections();
    actions->midCastLandTapStack.clear();
    if (actions->pendingRuledSpellCast.valid) {
        cancelPendingRuledSpellCast();
    }
    actions->ruledPendingCast->beginAbility();
    auto &pending = actions->pendingActivatedAbility;
    pending.permanentAction = true;
    pending.permanentActionKind = action.kind;
    pending.permanentActionFaceIndex = action.faceIndex;
    pending.permanentActionFaceUpProcedure = action.faceUpProcedure;
    pending.permanentActionPlotForManaCost = action.plotForManaCost;
    pending.expectedZoneChangeGeneration = action.zoneChangeGeneration;
    pending.permanentOid = action.objectId;
    pending.abilityIndex = -1;
    pending.abilityText = action.label;
    pending.cardName = cardName;
    pending.remainingCost = RuledPendingCast::parseSimpleManaCost(action.manaCost);
    pending.flexPips = RuledPendingCast::parseFlexPips(action.manaCost);
    // CR 107.3 / 702.168d: X in a disguise cost is announced before it is paid.
    if (const int xPips = ruledActivatedManaXPipCount(action.manaCost, false); xPips > 0) {
        const auto chosenX = promptBoundedManaCount(
            RuledActions::tab(actions->player->getGame()), RuledPlayerActions::tr("Choose X"),
            RuledPlayerActions::tr("Value of X for %1:").arg(cardName), ruledActivatedXChoiceMaximum(pending, xPips));
        if (!ruledApplyActivatedXChoice(pending, xPips, chosenX)) {
            cancelPendingActivatedAbility();
            return;
        }
    }
    continuePendingActivatedAbilityAfterChoice();
}

bool RuledPaymentUi::beginLibraryTopPermanentAction(const RuledPrivateLibraryTop &top,
                                                    const RuledPermanentAction &offer)
{
    const RuledClientState *const state = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!state || state->privateLibraryTop != top || offer.objectId != top.objectId ||
        offer.zoneChangeGeneration != top.zoneChangeGeneration) {
        return false;
    }
    // A special action is not a mana ability, so it cannot interrupt a payment or a target choice.
    if (state->isResolutionManaWindow() || applicable() || state->pendingAbilityActivation ||
        state->hasPendingTriggerTarget() ||
        state->hasPendingChoiceOfKind(RuledClientState::ChoiceKind::CopySource) ||
        actions->pendingActivatedAbility.valid || actions->pendingRuledSpellCast.waitingForTarget) {
        return false;
    }
    const auto current = state->permanentActionFor(offer.objectId, offer.zoneChangeGeneration, offer.kind,
                                                   offer.faceIndex, offer.faceUpProcedure, offer.plotForManaCost);
    if (!current) {
        return false;
    }
    beginPermanentAction(*current, top.cardName);
    return true;
}

bool RuledPaymentUi::beginRuledSpellCast(CardItem *card,
                                         int ruledHandIndex,
                                         int faceIndex,
                                         const QString &castName,
                                         const QString &castCost,
                                         int genericCostReduction,
                                         RuledCastSource source,
                                         ruled::v1::CastMethod castMethod,
                                         quint64 castingPermissionId,
                                         bool prototyped,
                                         quint64 resolutionPromptId,
                                         quint64 expectedSourceZoneChangeGeneration,
                                         std::optional<RuledAlternativeCostSource> alternativeCostSource)
{
    RuledClientState *const geh = actions->player->getGame()->getGameEventHandler()->ruled();
    const quint32 specialCastOid = geh->specialCastObjectForSource(ruledHandIndex, source);
    const bool isResolutionSpecialCast = specialCastOid != 0;
    if (isResolutionSpecialCast && resolutionPromptId == 0)
        return false;
    std::optional<quint64> expectedGeneration;
    if (source == RuledCastSource::Library) {
        if (!geh->privateLibraryTop || geh->privateLibraryTop->objectId != static_cast<quint32>(ruledHandIndex)) {
            return false;
        }
        expectedGeneration = geh->privateLibraryTop->zoneChangeGeneration;
    }
    if (source == RuledCastSource::Hand
            ? !geh->isHandCastActionLegal(ruledHandIndex, faceIndex, castMethod, prototyped, alternativeCostSource)
            : !geh->isZoneCastActionLegal(static_cast<quint32>(ruledHandIndex), faceIndex, source, castMethod,
                                          castingPermissionId, expectedGeneration, prototyped, alternativeCostSource)) {
        return false;
    }
    if (actions->pendingRuledSpellCast.valid && actions->pendingRuledSpellCast.waitingForTarget &&
        actions->pendingRuledSpellCast.handIndex == ruledHandIndex &&
        actions->pendingRuledSpellCast.faceIndex == faceIndex && actions->pendingRuledSpellCast.source == source &&
        actions->pendingRuledSpellCast.castMethod == castMethod &&
        actions->pendingRuledSpellCast.castingPermissionId == castingPermissionId &&
        actions->pendingRuledSpellCast.prototyped == prototyped &&
        actions->pendingRuledSpellCast.alternativeCostSource == alternativeCostSource) {
        // Target ranges with an explicit confirmation surface may also be confirmed by clicking
        // the spell again. In particular, 0-1 means "skip this target", not "cancel the cast".
        if (ruledTargetRangeUsesExplicitConfirmation(actions->pendingRuledSpellCast.minTargets,
                                                     actions->pendingRuledSpellCast.maxTargets) &&
            actions->pendingRuledSpellCast.selectedTargetOids.size() >= actions->pendingRuledSpellCast.minTargets) {
            return RuledTargetUi::finalizeTargetSelectionAndContinue(actions);
        }
        cancelPendingRuledSpellCast();
        return true;
    }

    const auto actionIt = geh->handActions.constFind(ruled::v1::HAND_ACTION_CAST_SPELL);
    const auto castKey =
        source == RuledCastSource::Hand
            ? RuledClientState::handCastActionKey(ruledHandIndex, faceIndex, castMethod, prototyped)
            : RuledClientState::zoneCastActionKey(ruledHandIndex, faceIndex, source, castMethod, castingPermissionId,
                                                  prototyped);
    QVector<PendingRuledSpellCast::SelectedMode> selectedModes;
    const RuledHandActionSet *actionSet = source == RuledCastSource::Hand ? nullptr : &geh->zoneCastActions;
    if (source == RuledCastSource::Hand && actionIt != geh->handActions.constEnd()) {
        actionSet = &actionIt.value();
    }
    if (actionSet && actionSet->modalOptionsByCastKey.contains(castKey)) {
        const auto &modeOptions = actionSet->modalOptionsByCastKey.value(castKey);
        const auto selected = RuledPendingCast::chooseModes(RuledActions::tab(actions->player->getGame()), castName, modeOptions,
                                                            actionSet->modalAllowanceByCastKey.value(castKey));
        if (!selected.has_value()) {
            return true;
        }
        for (const int modeIndex : *selected) {
            const auto option = std::find_if(modeOptions.cbegin(), modeOptions.cend(),
                                             [modeIndex](const auto &mode) { return mode.modeIndex == modeIndex; });
            if (option != modeOptions.cend()) {
                PendingRuledSpellCast::SelectedMode selectedMode;
                selectedMode.modeIndex = option->modeIndex;
                selectedMode.label = option->label;
                selectedMode.needsTarget = option->needsTarget;
                selectedMode.targets = option->targets;
                selectedMode.linkedCastCostGroupIndex = option->linkedCastCostGroupIndex;
                selectedMode.linkedCastCostOptionIndex = option->linkedCastCostOptionIndex;
                selectedModes.append(std::move(selectedMode));
            }
        }
    }

    if (resolutionPromptId != 0) {
        if (specialCastOid == 0 || !geh->isCurrentResolutionPrompt(resolutionPromptId) ||
            !geh->pendingChoice.has_value() || geh->pendingChoice->resolutionPromptId != resolutionPromptId ||
            !geh->isPendingChoiceCandidate(RuledClientState::ChoiceKind::SpecialCast,
                                           specialCastOid))
            return false;
        const auto currentOffers = source == RuledCastSource::Hand
            ? geh->handActionFaceOptions(ruled::v1::HAND_ACTION_CAST_SPELL, ruledHandIndex)
            : geh->zoneActionFaceOptions(ruledHandIndex, source);
        const bool exactOfferStillLegal = std::any_of(
            currentOffers.cbegin(), currentOffers.cend(), [&](const auto &offer) {
                return offer.faceIndex == faceIndex && offer.castMethod == castMethod &&
                       offer.castingPermissionId == castingPermissionId && offer.prototyped == prototyped &&
                       offer.alternativeCostSource == alternativeCostSource &&
                       (source == RuledCastSource::Hand || offer.zoneChangeGeneration == expectedSourceZoneChangeGeneration);
            });
        if (!exactOfferStillLegal)
            return false;
    }

    // Timing legality (sorcery vs. instant speed, flash, combat-declaration locks, priority) is
    // decided by the engine and surfaced via the CastSpell legality check above — the single
    // source of truth. We deliberately do NOT re-gate by card type here: doing so would block
    // flash creatures (CR 702.8b) and any future card that grants instant speed to a non-instant
    // spell. If the engine offered this hand index as castable, the click is allowed.

    actions->manaPaymentCounterIds.clear();
    clearRestrictedManaPaymentSelections();
    actions->midCastLandTapStack.clear();
    if (actions->pendingActivatedAbility.valid) {
        cancelPendingActivatedAbility();
    }
    clearPendingRuledSpellCast();
    actions->ruledPendingCast->beginSpell();
    RuledTargetUi::ensureRefreshConnection(actions);
    actions->pendingRuledSpellCast.handIndex = ruledHandIndex;
    actions->pendingRuledSpellCast.source = source;
    actions->pendingRuledSpellCast.castMethod = castMethod;
    actions->pendingRuledSpellCast.castingPermissionId = castingPermissionId;
    actions->pendingRuledSpellCast.resolutionPromptId = resolutionPromptId;
    actions->pendingRuledSpellCast.prototyped = prototyped;
    actions->pendingRuledSpellCast.alternativeCostSource = alternativeCostSource;
    actions->pendingRuledSpellCast.faceIndex = faceIndex;
    const auto paymentFaces = source == RuledCastSource::Hand
                                  ? geh->handActionFaceOptions(ruled::v1::HAND_ACTION_CAST_SPELL, ruledHandIndex)
                                  : geh->zoneActionFaceOptions(ruledHandIndex, source);
    for (const auto &face : paymentFaces)
        if (face.faceIndex == faceIndex && face.castMethod == castMethod &&
            face.castingPermissionId == castingPermissionId && face.prototyped == prototyped &&
            face.alternativeCostSource == alternativeCostSource) {
            actions->pendingRuledSpellCast.hasConvoke = face.hasConvoke;
            actions->pendingRuledSpellCast.minimumX = face.minimumX;
            actions->pendingRuledSpellCast.typedCostReduction = face.typedCostReduction;
            actions->pendingRuledSpellCast.sourceZoneChangeGeneration = face.zoneChangeGeneration;
        }

    actions->pendingRuledSpellCast.selectedTargetOids.clear();
    actions->pendingRuledSpellCast.selectedTargetOidsByGroup.clear();
    actions->pendingRuledSpellCast.selectedTargetDamagesByGroup.clear();
    actions->pendingRuledSpellCast.xValue = 0;
    actions->pendingRuledSpellCast.cardName = castName;
    actions->pendingRuledSpellCast.genericCostReduction = genericCostReduction;
    const auto costData =
        geh->spellCostData(ruledHandIndex, faceIndex, source, castMethod, castingPermissionId, prototyped);
    actions->pendingRuledSpellCast.costChoices = costData.choices;
    actions->pendingRuledSpellCast.castCostGroups = costData.castCostGroups;
    if (std::any_of(costData.castCostGroups.cbegin(), costData.castCostGroups.cend(), [](const auto &group) {
            return std::any_of(group.options.cbegin(), group.options.cend(),
                               [](const auto &option) { return option.maximumRepetitions.has_value(); });
        })) {
        const auto parsed = RuledPendingCast::parseRepresentableManaCost(castCost);
        if (!parsed) {
            clearPendingRuledSpellCast();
            geh->emitLocalLog(RuledPlayerActions::tr("The combined cost exceeds the supported numeric range."));
            return true;
        }
        actions->pendingRuledSpellCast.remainingCost = *parsed;
    } else {
        actions->pendingRuledSpellCast.remainingCost = RuledPendingCast::parseSimpleManaCost(castCost);
    }
    actions->pendingRuledSpellCast.selectedModes = selectedModes;
    if (actionSet && actionSet->modalOptionsByCastKey.contains(castKey)) {
        for (const auto &mode : actionSet->modalOptionsByCastKey.value(castKey)) {
            if (mode.linkedCastCostGroupIndex >= 0 && mode.linkedCastCostOptionIndex >= 0)
                actions->pendingRuledSpellCast.modeLinkedCastCosts.insert(
                    {mode.linkedCastCostGroupIndex, mode.linkedCastCostOptionIndex});
        }
    }
    if (actionSet && actionSet->allModesCastCostByCastKey.contains(castKey)) {
        const auto coordinate = actionSet->allModesCastCostByCastKey.value(castKey);
        actions->pendingRuledSpellCast.modeLinkedCastCosts.insert(coordinate);
        if (!selectedModes.isEmpty() &&
            selectedModes.size() == actionSet->modalOptionsByCastKey.value(castKey).size()) {
            actions->pendingRuledSpellCast.selectedModeLinkedCastCosts.append(coordinate);
        }
    }
    for (const auto &mode : selectedModes) {
        if (mode.linkedCastCostGroupIndex >= 0 && mode.linkedCastCostOptionIndex >= 0)
            actions->pendingRuledSpellCast.selectedModeLinkedCastCosts.append(
                {mode.linkedCastCostGroupIndex, mode.linkedCastCostOptionIndex});
    }

    // CR 107.3: record how many X pips the cost has; X is chosen before target selection
    // (see promptForRuledSpellXIfNeeded). parseSimpleManaCost folds each X pip
    // into the generic bucket as a single pip, so once X is chosen we top that bucket up to
    // xPips * X generic. The cost may be unbraced ("XR", Oracle single-face) or braced ("{X}{R}",
    // split faces), so count the X symbol directly — X is only ever the variable pip in a cost.
    const QString rawCost = castCost;
    actions->pendingRuledSpellCast.xPips = rawCost.count(QLatin1Char('X'), Qt::CaseInsensitive);

    // CR 107.4d–f: keep flexible pips (hybrid {G/U}, mono-hybrid {2/W}, Phyrexian {B/P}) live
    // rather than prompting. They resolve as the player taps mana — a tapped color claims a pip
    // whose alternative it matches, off-color/colorless mana funds a mono-hybrid generic
    // alternative — and a Phyrexian pip can be paid with 2 life by clicking the player's portrait.
    actions->pendingRuledSpellCast.flexPips = RuledPendingCast::parseFlexPips(rawCost);

    actions->pendingRuledSpellCast.activeModePosition = -1;
    if (!selectedModes.isEmpty()) {
        for (int i = 0; i < selectedModes.size(); ++i) {
            if (selectedModes.at(i).needsTarget) {
                actions->pendingRuledSpellCast.activeModePosition = i;
                break;
            }
        }
    }
    actions->pendingRuledSpellCast.waitingForTarget =
        actions->pendingRuledSpellCast.activeModePosition >= 0 ||
        (selectedModes.isEmpty() &&
         (source == RuledCastSource::Hand
              ? geh->handActionNeedsTarget(ruled::v1::HAND_ACTION_CAST_SPELL, ruledHandIndex, faceIndex)
              : geh->zoneActionNeedsTarget(castKey)));
    actions->pendingRuledSpellCast.activeTargetGroupPosition = actions->pendingRuledSpellCast.waitingForTarget ? 0 : -1;
    if (actions->pendingRuledSpellCast.activeModePosition >= 0) {
        const auto &targetData = selectedModes.at(actions->pendingRuledSpellCast.activeModePosition).targets;
        actions->pendingRuledSpellCast.isDamageTargets = targetData.isDamageTargets;
        actions->pendingRuledSpellCast.damageDivision = targetData.damageDivision;
        actions->pendingRuledSpellCast.maxTargets = targetData.maxTargets;
        actions->pendingRuledSpellCast.minTargets = targetData.minTargets;
        actions->pendingRuledSpellCast.fixedDamage = targetData.fixedDamage;
    } else {
        actions->pendingRuledSpellCast.isDamageTargets = geh->spellIsDamageTargets(ruledHandIndex, faceIndex, source);
        actions->pendingRuledSpellCast.damageDivision =
            geh->spellTargetData(ruledHandIndex, faceIndex, source).damageDivision;
        actions->pendingRuledSpellCast.maxTargets = geh->spellMaxTargets(ruledHandIndex, faceIndex, source);
        actions->pendingRuledSpellCast.minTargets = geh->spellTargetData(ruledHandIndex, faceIndex, source).minTargets;
        actions->pendingRuledSpellCast.fixedDamage = geh->spellFixedDamage(ruledHandIndex, faceIndex, source);
    }
    if (actions->pendingRuledSpellCast.waitingForTarget) {
        const auto targetData = currentRuledSpellTargetData(actions->pendingRuledSpellCast, *geh);
        const int groupCount = targetData.has_value() ? targetData->groups.size() : 0;
        for (int i = 0; i < groupCount; ++i) {
            actions->pendingRuledSpellCast.selectedTargetOidsByGroup.append(QVector<quint32>{});
            actions->pendingRuledSpellCast.selectedTargetDamagesByGroup.append(QVector<quint32>{});
        }
        RuledTargetUi::loadCurrentTargetGroup(actions);
    }
    emit actions->landTapUndoAvailableChanged(false);
    emit actions->ruledSpellCastPendingChanged(true);

    // CR 601.2b: choose X before selecting targets and before paying mana.
    if (!promptForRuledSpellXIfNeeded()) {
        return true; // cancelled at the X prompt; cast aborted
    }

    if (!promptForNextRuledCastCostGroup()) {
        return true;
    }
    if (ruledCastCostGroupsComplete(actions->pendingRuledSpellCast)) {
        continuePendingSpellAfterCastCostGroups();
    }
    return true;
}

void RuledPaymentUi::autoApplyRestrictedManaToPendingCost(quint32 groupId, QChar symbol, int amount)
{
    const auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    if (state && state->isVariableManaContribution() && !actions->pendingRuledSpellCast.valid &&
        !(actions->pendingActivatedAbility.valid && actions->pendingActivatedAbility.waitingForMana)) {
        return;
    }
    if (autoPayMana(QString(symbol), amount, groupId))
        return;
    if (amount <= 0) {
        return;
    }
    const QChar normalized = symbol.toUpper() == QLatin1Char('X') ? QLatin1Char('C') : symbol.toUpper();
    if (!QStringLiteral("WUBRGC").contains(normalized)) {
        return;
    }
    if (payMana(QString(normalized), groupId)) {
        for (int i = 1; i < amount; ++i)
            payMana(QString(normalized), groupId);
        return;
    }
    if (!state) {
        return;
    }

    bool appliedToSpell = false;
    bool appliedToAbility = false;
    for (int i = 0; i < amount; ++i) {
        bool reduced = false;
        if (actions->pendingRuledSpellCast.valid && !actions->pendingRuledSpellCast.waitingForTarget &&
            !actions->pendingRuledSpellCast.waitingForCost &&
            state
                ->eligibleRestrictedManaForCast(
                    actions->pendingRuledSpellCast.handIndex, actions->pendingRuledSpellCast.faceIndex,
                    actions->pendingRuledSpellCast.source, actions->pendingRuledSpellCast.castMethod,
                    actions->pendingRuledSpellCast.castingPermissionId, actions->pendingRuledSpellCast.prototyped)
                .contains(groupId)) {
            reduced = tryReducePendingSpellRemainingCostOnePip(normalized == QLatin1Char('C'), normalized);
            appliedToSpell = appliedToSpell || reduced;
        } else if (actions->pendingActivatedAbility.valid && actions->pendingActivatedAbility.waitingForMana &&
                   eligibleRestrictedManaForPendingAbility().contains(groupId)) {
            reduced = tryReducePendingAbilityRemainingCostOnePip(normalized == QLatin1Char('C'), normalized);
            appliedToAbility = appliedToAbility || reduced;
        }
        if (!reduced) {
            break;
        }
        actions->restrictedManaPaymentSelections[groupId][normalized] += 1;
    }

    if (!appliedToSpell && !appliedToAbility) {
        return;
    }
    emit actions->ruledRestrictedManaStagingChanged();
    if (appliedToSpell) {
        finishPendingSpellManaPaymentStep();
    } else {
        finishPendingAbilityManaPaymentStep();
    }
}

void RuledPaymentUi::finalizePendingSpellManaCost()
{
    if (!actions->pendingRuledSpellCast.valid || actions->pendingRuledSpellCast.manaCostFinalized) {
        return;
    }
    RuledClientState *const state = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!state) {
        return;
    }
    const int localPlayerId = actions->player->getPlayerInfo()->getId();
    qint64 increases = 0;
    QString extraTargetCost;
    qint64 reductions = ruledChosenCastCostGenericReduction(actions->pendingRuledSpellCast);
    if (actions->pendingRuledSpellCast.selectedModes.isEmpty()) {
        const auto data =
            state->spellTargetData(actions->pendingRuledSpellCast.handIndex, actions->pendingRuledSpellCast.faceIndex,
                                   actions->pendingRuledSpellCast.source);
        increases += ruledTargetingCostForSelection(data, actions->pendingRuledSpellCast.selectedTargetOidsByGroup,
                                                    actions->pendingRuledSpellCast.selectedTargetOids, localPlayerId);
        reductions +=
            ruledTargetedCostReductionForSelection(data, actions->pendingRuledSpellCast.selectedTargetOidsByGroup,
                                                   actions->pendingRuledSpellCast.selectedTargetOids, localPlayerId);
        extraTargetCost = data.extraTargetCost;
    } else {
        increases += ruledModalSpellTargetingCost(actions->pendingRuledSpellCast, localPlayerId);
        reductions += ruledModalSpellTargetedCostReduction(actions->pendingRuledSpellCast, localPlayerId);
        extraTargetCost = actions->pendingRuledSpellCast.selectedModes.first().targets.extraTargetCost;
    }
    increases += ruledAddExtraTargetCost(actions->pendingRuledSpellCast, extraTargetCost);
    reductions += RuledPendingCast::applyTypedCostReduction(actions->pendingRuledSpellCast.remainingCost,
                                                            actions->pendingRuledSpellCast.flexPips,
                                                            actions->pendingRuledSpellCast.typedCostReduction);
    if (std::any_of(actions->pendingRuledSpellCast.castCostGroups.cbegin(),
                    actions->pendingRuledSpellCast.castCostGroups.cend(), [](const auto &group) {
                        return std::any_of(group.options.cbegin(), group.options.cend(),
                                           [](const auto &option) { return option.maximumRepetitions.has_value(); });
                    })) {
        if (!actions->ruledPendingCast->finalizeRepeatedCastManaCost(
                increases, static_cast<qint64>(actions->pendingRuledSpellCast.genericCostReduction) +
                               actions->pendingRuledSpellCast.castCostGenericReduction + reductions)) {
            state->emitLocalLog(RuledPlayerActions::tr("The combined cost exceeds the supported numeric range."));
            cancelPendingRuledSpellCast();
        }
        return;
    }
    const int reducedGeneric =
        ruledFinalGenericCost(actions->pendingRuledSpellCast.remainingCost.value(QChar('X'), 0), increases,
                              actions->pendingRuledSpellCast.genericCostReduction +
                                  actions->pendingRuledSpellCast.castCostGenericReduction + reductions);
    if (reducedGeneric == 0) {
        actions->pendingRuledSpellCast.remainingCost.remove(QChar('X'));
    } else {
        actions->pendingRuledSpellCast.remainingCost[QChar('X')] = reducedGeneric;
    }
    actions->pendingRuledSpellCast.manaCostFinalized = true;
}

bool RuledPaymentUi::tryRuledActivateAbilityMenu(CardItem *card, bool leftClick)
{
    if (RuledActions::isPhasedOutCard(card)) {
        return leftClick;
    }
    if (click(card, leftClick))
        return true;
    if (!card || !card->getZone()) {
        return false;
    }
    const QString zoneName = card->getZone()->getName();
    const bool battlefieldSource = zoneName == ZoneNames::TABLE;
    const bool handSource = zoneName == ZoneNames::HAND;
    const bool graveyardSource = zoneName == ZoneNames::GRAVE;
    if (!battlefieldSource && !handSource && !graveyardSource) {
        return false;
    }
    if (!RuledActions::isRuledGame(actions->player->getGame())) {
        return false;
    }
    if (RuledActions::gameplayInputLocked(actions->player->getGame())) {
        return leftClick; // left-click is consumed; right-click still opens inspection
    }
    RuledClientState *handler = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!handler) {
        return false;
    }
    if (handler->pendingAbilityActivation &&
        !ruledActivationCanPay(*handler, actions->player->getPlayerInfo()->getId()))
        return leftClick;
    // Resolution-time payments grant no priority, but the engine explicitly permits the deciding
    // player's mana abilities. Every other activation keeps the normal priority gate.
    {
        const int localId = actions->player->getPlayerInfo()->getId();
        const int priorityId = actions->player->getGame()->getGameState()->getPriorityPlayer();
        if (!handler->isResolutionManaWindow() && (priorityId < 0 || localId != priorityId)) {
            return false;
        }
    }

    // Suppress the menu while the player is actively declaring attackers/blockers or choosing a target.
    // After submission the step enters a priority window where abilities are legal, so only block
    // during the live declaration window (before the player hits Done).
    {
        using Phase = RuledClientState::RuledCombatPhase;
        const auto phase = handler->getCombatPhase();
        if (phase == Phase::DeclareAttackers && handler->localPlayerIsActive() &&
            !handler->hasAttackersSubmittedThisStep()) {
            return false;
        }
        if (phase == Phase::DeclareBlockers && handler->localPlayerIsDefender() &&
            !handler->hasBlockersSubmittedThisStep()) {
            return false;
        }
        // Block starting a new activation while choosing a target. Paying mana (a pending spell or
        // ability waiting on mana) is intentionally NOT blocked here: tapping a mana land floats mana
        // that autoApplyFloatedManaToPendingCost routes into the pending cost. The full ability menu is
        // still suppressed during ability payment further below, to avoid clobbering it.
        if (handler->hasPendingTriggerTarget() ||
            handler->hasPendingChoiceOfKind(RuledClientState::ChoiceKind::CopySource) ||
            actions->pendingActivatedAbility.waitingForTarget || actions->pendingRuledSpellCast.waitingForTarget) {
            return false;
        }
    }

    // Determine engine ObjectId for this card.
    const int ownerPlayerId = card->getOwner() ? card->getOwner()->getPlayerInfo()->getId() : -1;
    quint32 oid = 0;
    if (battlefieldSource) {
        oid = handler->engineOidForCardId(ownerPlayerId, card->getId());
    } else if (handSource) {
        const int handSlot = handler->engineHandSlotForServerCard(ownerPlayerId, card->getId());
        oid = handler->zoneAbilityOidForHandSlot(handSlot);
        if (oid == 0) {
            // CR 116.2k: a hand card whose only menu entry beyond casting is a special action (Plot).
            oid = handler->permanentActionOidForHandSlot(handSlot);
        }
    } else {
        oid = handler->graveyardEngineOidForOwnedCard(ownerPlayerId, card->getId());
        if (handler->abilitySourceZone(oid) != ruled::v1::ABILITY_SOURCE_ZONE_GRAVEYARD) {
            oid = 0;
        }
    }
    if (oid == 0) {
        return false;
    }

    const auto abilities = handler->activatedAbilitiesForOid(oid);
    const bool manaAbilitiesOnly = handler->isResolutionManaWindow() || applicable();
    const auto paymentContributions = contributionOptions(card);
    // Battlefield special actions (unlock, turn face up) and hand special actions (CR 702.170a Plot)
    // share the permanent-action channel and its payment flow.
    const auto permanentActions = (battlefieldSource || handSource) && !manaAbilitiesOnly
                                      ? handler->permanentActionsForOid(oid)
                                      : QVector<RuledPermanentAction>{};
    std::optional<quint32> preparationCopy = std::nullopt;
    if (battlefieldSource && !manaAbilitiesOnly) {
        preparationCopy = handler->preparationCastCopy(oid);
    }
    if (abilities.isEmpty() && permanentActions.isEmpty() && paymentContributions.isEmpty() && !preparationCopy) {
        return false;
    }

    // CR 605: a permanent whose *only* activated ability is a mana ability gets the fast path —
    // no pending-ability state, just send activate_ability. Two sub-cases:
    //   • Single option (basic land): left-click auto-activates; right-click falls through to the
    //     full menu (keeps the existing "right-click = see text" behavior).
    //   • Multiple options (dual land): both left and right click show a compact color-picker menu
    //     so the player can choose which color to produce.
    const auto firstAbility = abilities.value(0);
    // A tapped (or summoning-sick) mana source has nothing to offer: skip the fast path rather
    // than firing an activation the engine will reject.
    if (battlefieldSource && !preparationCopy && paymentContributions.isEmpty() && abilities.size() == 1 &&
        firstAbility && firstAbility->usesDirectManaActivation() && handler->abilityActivatable(oid, 0) &&
        handler->abilityCostChoices(oid, 0).isEmpty()) {
        const QStringList colorOptions = firstAbility->manaOptionsForSelection();
        if (colorOptions.size() > 1) {
            // Dual land: show a compact color-picker on both left and right click.
            const QString costPrefix = firstAbility->costLabel;
            QMenu colorMenu;
            colorMenu.setTitle(card->getName());
            for (const QString &opt : colorOptions) {
                const QString action = firstAbility->manaProduced.isEmpty() ? RuledPlayerActions::tr("Choose {%1}").arg(opt)
                                                                            : RuledPlayerActions::tr("Add {%1}").arg(opt);
                const QString label =
                    costPrefix.isEmpty() ? action : RuledPlayerActions::tr("%1: %2").arg(costPrefix, action);
                colorMenu.addAction(label);
            }
            QAction *chosen = colorMenu.exec(QCursor::pos());
            if (!chosen) {
                return true; // player dismissed the picker
            }
            const int sel = colorMenu.actions().indexOf(chosen);
            const QChar desiredColor = (sel >= 0 && sel < colorOptions.size() && !colorOptions.at(sel).isEmpty())
                                           ? colorOptions.at(sel).at(0).toUpper()
                                           : QChar();
            Command_RuledPayload *activate = newRuledPayloadActivateManaAbilityForLand(card, desiredColor);
            if (!activate) {
                return false;
            }
            actions->sendGameCommand(*activate);
            delete activate;
            return true;
        }
        // Single-option mana ability: left-click auto-activates, right-click falls through.
        if (leftClick) {
            Command_RuledPayload *activate = newRuledPayloadActivateManaAbilityForLand(card, QChar());
            if (!activate) {
                return false; // not a mana source the engine recognizes; let normal handling continue
            }
            actions->sendGameCommand(*activate);
            delete activate;
            return true;
        }
    }

    // Shared payment can suspend its activation for a nested mana ability. Other pending abilities
    // still require the direct mana-float path above to avoid overwriting their local transaction.
    if (actions->pendingActivatedAbility.valid && !applicable()) {
        return false;
    }

    // Build one card-action menu. A card with a hand-zone ability (cycling/typecycling) keeps its
    // ordinary engine-authored cast options alongside that ability on both mouse buttons.
    QMenu menu;
    menu.setTitle(card->getName());
    QHash<QAction *, RuledPermanentAction> permanentMenuActions;
    for (const auto &permanentAction : permanentActions) {
        QAction *action = menu.addAction(permanentAction.label);
        permanentMenuActions.insert(action, permanentAction);
    }
    int castHandIndex = -1;
    RuledCastSource castSource = RuledCastSource::Hand;
    QVector<RuledFaceOption> castFaces;
    if (preparationCopy) {
        castSource = RuledCastSource::Exile;
        castHandIndex = static_cast<int>(*preparationCopy);
        castFaces = handler->zoneActionFaceOptions(*preparationCopy, castSource);
    }
    if (handSource && !manaAbilitiesOnly) {
        castHandIndex = RuledActions::resolveHandActionIndex(handler, ruled::v1::HAND_ACTION_CAST_SPELL, card);
        if (castHandIndex >= 0) {
            castFaces = handler->handActionFaceOptions(ruled::v1::HAND_ACTION_CAST_SPELL, castHandIndex);
        }
    }

    const auto cardOptions =
        RuledPendingCast::cardActionMenuOptions(castFaces, *handler, oid, manaAbilitiesOnly, paymentContributions);
    AlternativeCostSourceHover sourceHover(actions->player->getGame());
    QObject::connect(&menu, &QMenu::hovered, &menu, [&](QAction *action) {
        const int index = menu.actions().indexOf(action) - permanentActions.size();
        sourceHover.show(index >= 0 && index < cardOptions.size() ? cardOptions.at(index).alternativeCostSource
                                                               : std::nullopt);
    });
    QVector<QAction *> cardMenuActions;
    cardMenuActions.reserve(cardOptions.size());
    for (const auto &option : cardOptions) {
        QAction *action = menu.addAction(option.label);
        // Disable rather than omit so the player can still see an engine-published but currently
        // unavailable zone ability.
        action->setEnabled(option.enabled);
        cardMenuActions.append(action);
    }
    if (menu.actions().isEmpty()) {
        return false;
    }

    // A grouped-cost activation starts from the exact offer that opened this menu. Capture the
    // engine receipt and display value before entering the nested event loop; the CardItem may be
    // removed or replaced while QMenu::exec() is active.
    QPointer<RuledPlayerActions> actionsGuard(actions);
    QPointer<CardItem> sourceCardGuard(card);
    const quint32 originalSourceOid = oid;
    const auto originalSourceZone = handler->abilitySourceZone(originalSourceOid);
    const quint64 originalZoneChangeGeneration = handler->abilitySourceGeneration(originalSourceOid);
    const QString originalDisplayValue = card->getName();
    QSet<int> menuCounterGroupAbilityIndices;
    QSet<int> examinedAbilityIndices;
    for (const auto &option : cardOptions) {
        if (option.kind != RuledCardActionMenuOption::Kind::ActivateAbility ||
            examinedAbilityIndices.contains(option.index)) {
            continue;
        }
        examinedAbilityIndices.insert(option.index);
        if (hasCounterGroupCostData(handler->abilityCostChoices(originalSourceOid, option.index))) {
            menuCounterGroupAbilityIndices.insert(option.index);
        }
    }

    QAction *chosen = menu.exec(QCursor::pos());
    sourceHover.show(std::nullopt);
    if (!actionsGuard) {
        return true;
    }
    if (!chosen) {
        return true; // menu was shown, player cancelled
    }

    if (permanentMenuActions.contains(chosen)) {
        if (!sourceCardGuard) {
            return true;
        }
        const RuledPermanentAction permanentAction = permanentMenuActions.value(chosen);
        QString cardName = card->getName();
        if (permanentAction.kind == ruled::v1::PERMANENT_ACTION_KIND_TURN_FACE_UP) {
            PlayerLogic *const zonePlayer = card->getZone() ? card->getZone()->getPlayer() : nullptr;
            const int zonePlayerId = zonePlayer ? zonePlayer->getPlayerInfo()->getId() : -1;
            cardName = handler->privateFaceDownNameForCard(zonePlayerId, card->getId());
            if (cardName.isEmpty()) {
                cardName = RuledPlayerActions::tr("face-down permanent");
            }
        }
        beginPermanentAction(permanentAction, cardName);
        return true;
    }

    const int menuIndex = cardMenuActions.indexOf(chosen);
    if (menuIndex < 0 || menuIndex >= cardOptions.size()) {
        return true;
    }
    const auto selectedOption = cardOptions.at(menuIndex);
    if (selectedOption.kind == RuledCardActionMenuOption::Kind::PaymentContribution) {
        if (!sourceCardGuard) {
            return true;
        }
        contribute(card, selectedOption.index);
        return true;
    }
    if (selectedOption.kind == RuledCardActionMenuOption::Kind::CastFace) {
        if (!sourceCardGuard) {
            return true;
        }
        for (const auto &face : castFaces) {
            if (face.faceIndex == selectedOption.index && face.castMethod == selectedOption.castMethod &&
                face.castingPermissionId == selectedOption.castingPermissionId &&
                face.prototyped == selectedOption.prototyped &&
                face.alternativeCostSource == selectedOption.alternativeCostSource) {
                beginRuledSpellCast(card, castHandIndex, face.faceIndex, face.faceName, face.manaCost,
                                    face.genericCostReduction, castSource, face.castMethod, face.castingPermissionId,
                                    face.prototyped, 0, face.zoneChangeGeneration, face.alternativeCostSource);
                return true;
            }
        }
        return true;
    }
    const int abilityIndex = selectedOption.index;
    if (!actionsGuard->player || !actionsGuard->player->getGame()) {
        return true;
    }
    auto *liveState = actionsGuard->player->getGame()->getGameEventHandler()->ruled();
    if (!liveState) {
        return true;
    }
    const auto currentCostChoices = liveState->abilityCostChoices(originalSourceOid, abilityIndex);
    const bool menuHadCounterGroupOffer = menuCounterGroupAbilityIndices.contains(abilityIndex);
    const bool currentHasCounterGroupOffer = hasCounterGroupCostData(currentCostChoices);
    if (menuHadCounterGroupOffer || currentHasCounterGroupOffer) {
        const bool sourceReceiptCurrent =
            liveState->abilitySourceZone(originalSourceOid) == originalSourceZone &&
            liveState->abilitySourceGeneration(originalSourceOid) == originalZoneChangeGeneration &&
            liveState->activatedAbilityIndicesForOid(originalSourceOid).contains(abilityIndex);
        const bool currentTypedGroupOffer =
            ruledCounterRemovalGroupChoicesWellFormed(currentCostChoices) &&
            std::any_of(currentCostChoices.cbegin(), currentCostChoices.cend(), [](const auto &choice) {
                return choice.kind == RuledCostChoiceKind::RemoveCountersFromPermanents &&
                       choice.counterRemovalGroup.has_value();
            });
        if (!menuHadCounterGroupOffer || !currentHasCounterGroupOffer || !currentTypedGroupOffer ||
            !sourceReceiptCurrent || !liveState->abilityActivatable(originalSourceOid, abilityIndex)) {
            liveState->emitLocalLog(
                actionsGuard->tr("The ability's counter cost changed before activation. Choose the ability again."));
            return true;
        }
        // Downstream activation setup reads offers from this state. Reacquire it after the modal
        // loop, after the full ObjectId/generation/zone receipt has been validated.
        handler = liveState;
    } else if (!sourceCardGuard) {
        return true;
    }

    std::optional<RuledModalSpellOption> selectedMode;
    const quint64 abilityKey = RuledClientState::abilityTargetKey(oid, abilityIndex);
    const auto offeredModePosition = handler->activatedAbilityModesByAbility.constFind(abilityKey);
    if (offeredModePosition != handler->activatedAbilityModesByAbility.cend()) {
        const auto offeredModes = offeredModePosition.value();
        const auto sourceZone = handler->abilitySourceZone(oid);
        const quint64 sourceGeneration = handler->abilitySourceGeneration(oid);
        if (offeredModes.minModes != 1 || offeredModes.maxModes != 1 || offeredModes.modes.isEmpty()) {
            handler->emitLocalLog(actions->tr("This ability's current mode choices cannot be activated."));
            return true;
        }
        const auto modeSelection = RuledPendingCast::chooseModes(
            RuledActions::tab(actions->player->getGame()), originalDisplayValue, offeredModes.modes, RuledModeAllowance{1, 1},
            RuledPendingCast::ModeChoicePurpose::ActivatedAbility);
        if (!modeSelection) {
            return true;
        }
        if (modeSelection->size() != 1 || handler->abilitySourceZone(oid) != sourceZone ||
            handler->abilitySourceGeneration(oid) != sourceGeneration ||
            !handler->activatedAbilityIndicesForOid(oid).contains(abilityIndex) ||
            !handler->abilityActivatable(oid, abilityIndex)) {
            handler->emitLocalLog(
                actions->tr("The ability's mode choices changed before activation. Choose the ability again."));
            return true;
        }

        const auto currentOffer = handler->activatedAbilityModesByAbility.constFind(abilityKey);
        if (currentOffer == handler->activatedAbilityModesByAbility.cend() || currentOffer->minModes != 1 ||
            currentOffer->maxModes != 1) {
            handler->emitLocalLog(
                actions->tr("The ability's mode choices changed before activation. Choose the ability again."));
            return true;
        }
        const RuledModalSpellOption *currentMode = nullptr;
        bool duplicateModeIndex = false;
        for (const auto &candidate : currentOffer->modes) {
            if (candidate.modeIndex != modeSelection->first()) {
                continue;
            }
            if (currentMode) {
                duplicateModeIndex = true;
                break;
            }
            currentMode = &candidate;
        }
        if (duplicateModeIndex || !currentMode || !currentMode->selectable ||
            std::any_of(currentMode->targets.groups.cbegin(), currentMode->targets.groups.cend(),
                        [](const auto &group) { return group.chosenByOpponent; })) {
            handler->emitLocalLog(
                actions->tr("The ability's selected mode is no longer available. Choose the ability again."));
            return true;
        }
        selectedMode = *currentMode;
    }
    suspendForManaAbility(oid, abilityIndex);

    // Engine-authoritative: ability slot key present in valid_targets_by_ability means it needs a target.
    const bool needsTarget = selectedMode ? selectedMode->needsTarget : handler->abilityNeedsTarget(oid, abilityIndex);

    // Look up the mana cost from the engine-supplied cost string (e.g. "4", "R", "").
    // This comes directly from AbilityCost in the tricerules registry — no text parsing.
    const auto selectedAbility = handler->activatedAbilityForOid(oid, abilityIndex);
    const auto loyaltyXChoice = selectedAbility ? selectedAbility->loyaltyXChoice
                                                : std::optional<RuledLoyaltyXChoice>{};
    if (loyaltyXChoice && (!loyaltyXChoice->isValid() ||
                           (selectedAbility && selectedAbility->hasConflictingLoyaltyXCost()) ||
                           !handler->abilityActivatable(oid, abilityIndex))) {
        handler->emitLocalLog(actions->tr("This ability's current Loyalty X offer is invalid. Choose another ability."));
        return true;
    }
    const QString manaCostStr = selectedAbility ? selectedAbility->manaCost : QString{};
    const QMap<QChar, int> manaCost = RuledPendingCast::parseSimpleManaCost(manaCostStr);
    // CR 107.4d–f: flexible pips ({G/U}, {2/W}, {B/P}) in the ability cost are front-loaded via
    // the choice dialog before mana payment, just like a spell cast (see resolvePendingAbility...).
    const QVector<RuledFlexPip> flexPips = RuledPendingCast::parseFlexPips(manaCostStr);

    actions->manaPaymentCounterIds.clear();
    clearRestrictedManaPaymentSelections();
    actions->midCastLandTapStack.clear();

    if (actions->pendingRuledSpellCast.valid) {
        cancelPendingRuledSpellCast();
    }
    actions->ruledPendingCast->beginAbility();
    RuledTargetUi::ensureRefreshConnection(actions);
    actions->pendingActivatedAbility.permanentOid = oid;
    actions->pendingActivatedAbility.sourceZone = handler->abilitySourceZone(oid);
    actions->pendingActivatedAbility.expectedZoneChangeGeneration = handler->abilitySourceGeneration(oid);
    actions->pendingActivatedAbility.abilityIndex = abilityIndex;
    actions->pendingActivatedAbility.manaOptionIndex = selectedOption.manaOptionIndex;
    actions->pendingActivatedAbility.loyaltyXChoice = loyaltyXChoice;
    actions->pendingActivatedAbility.abilityText = chosen->text();
    actions->pendingActivatedAbility.cardName = originalDisplayValue;
    actions->pendingActivatedAbility.selectedMode = selectedMode;
    actions->pendingActivatedAbility.needsTarget = needsTarget;
    actions->pendingActivatedAbility.waitingForTarget = needsTarget;
    actions->pendingActivatedAbility.selectedTargets.clear();
    const RuledSpellTargetData activationTargets =
        selectedMode ? selectedMode->targets : handler->abilityTargetData(oid, abilityIndex);
    actions->pendingActivatedAbility.costChoices = handler->abilityCostChoices(oid, abilityIndex);
    actions->pendingActivatedAbility.deferredReturnTappedCreature =
        actions->pendingActivatedAbility.sourceZone == ruled::v1::ABILITY_SOURCE_ZONE_HAND &&
        std::any_of(actions->pendingActivatedAbility.costChoices.cbegin(),
                    actions->pendingActivatedAbility.costChoices.cend(), [](const auto &choice) {
                        return choice.kind == RuledCostChoiceKind::ReturnTappedCreature;
                    });
    actions->pendingActivatedAbility.chosenOpponentTargets =
        actions->pendingActivatedAbility.deferredReturnTappedCreature ||
        std::any_of(activationTargets.groups.cbegin(), activationTargets.groups.cend(),
                    [](const auto &group) { return group.chosenByOpponent; });
    actions->pendingActivatedAbility.nextCostChoice = 0;
    actions->pendingActivatedAbility.waitingForCost = false;
    actions->pendingActivatedAbility.waitingForReturnTappedCreatureCandidate = false;
    actions->pendingActivatedAbility.waitingForMana = false;
    actions->pendingActivatedAbility.remainingCost = manaCost;
    actions->pendingActivatedAbility.flexPips = flexPips;
    actions->pendingActivatedAbility.flooredGenericReduction =
        selectedAbility ? selectedAbility->flooredGenericReduction : 0;

    const int xPips =
        ruledActivatedManaXPipCount(manaCostStr, selectedAbility && selectedAbility->xCounterManaChoice.has_value());
    if (xPips > 0 && !loyaltyXChoice) {
        const auto xTargetGroup = std::find_if(activationTargets.groups.cbegin(), activationTargets.groups.cend(),
                                               [](const auto &group) { return group.hasXTargetChoices; });
        std::optional<quint32> chosenX;
        if (xTargetGroup != activationTargets.groups.cend()) {
            QStringList choices;
            const quint32 maximum = ruledActivatedXChoiceMaximum(actions->pendingActivatedAbility, xPips);
            for (const quint32 value : ruledAvailableXTargetValues(*xTargetGroup)) {
                if (value <= maximum) {
                    choices.append(QString::number(value));
                }
            }
            if (choices.isEmpty()) {
                cancelPendingActivatedAbility();
                return true;
            }
            bool accepted = false;
            const QString selected = QInputDialog::getItem(
                RuledActions::tab(actions->player->getGame()), RuledPlayerActions::tr("Choose X"),
                RuledPlayerActions::tr("Choose X and a matching target for %1:").arg(actions->pendingActivatedAbility.cardName),
                choices, 0, false, &accepted);
            bool parsed = false;
            const quint32 value = selected.toUInt(&parsed);
            if (accepted && parsed) {
                chosenX = value;
            }
        } else {
            chosenX = promptBoundedManaCount(
                RuledActions::tab(actions->player->getGame()), RuledPlayerActions::tr("Choose X"),
                RuledPlayerActions::tr("Value of X for %1:").arg(actions->pendingActivatedAbility.cardName),
                ruledActivatedXChoiceMaximum(actions->pendingActivatedAbility, xPips));
        }
        if (!ruledApplyActivatedXChoice(actions->pendingActivatedAbility, xPips, chosenX)) {
            cancelPendingActivatedAbility();
            return true;
        }
    }

    if (selectedAbility && selectedAbility->xCounterManaChoice) {
        const auto &choice = *selectedAbility->xCounterManaChoice;
        const QString counterName = choice.counterLabel;
        const auto selection = ruledPromptXCounterManaSplit(
            choice.maxX, [&](RuledXCounterManaPromptStep step, quint32 maximum) -> std::optional<quint32> {
                if (step == RuledXCounterManaPromptStep::ChooseX) {
                    return promptBoundedManaCount(RuledActions::tab(actions->player->getGame()), RuledPlayerActions::tr("Choose X"),
                                                  RuledPlayerActions::tr("Number of %1 counters to remove from %2 (0–%3):")
                                                      .arg(counterName, actions->pendingActivatedAbility.cardName)
                                                      .arg(maximum),
                                                  maximum);
                }
                return promptBoundedManaCount(
                    RuledActions::tab(actions->player->getGame()), RuledPlayerActions::tr("Choose Mana Split"),
                    RuledPlayerActions::tr("How many of the %1 mana should be {%2}? The rest will be {%3}.")
                        .arg(maximum)
                        .arg(choice.firstColor, choice.secondColor),
                    maximum);
            });
        if (!selection) {
            cancelPendingActivatedAbility();
            return true;
        }
        actions->pendingActivatedAbility.xValue = selection->xValue;
        actions->pendingActivatedAbility.manaSplitFirstColorCount = selection->firstColorCount;
    }

    if (loyaltyXChoice) {
        const auto &choice = *loyaltyXChoice;
        if (!ruledPendingLoyaltyXOfferStillCurrent(*handler, actions->pendingActivatedAbility)) {
            handler->emitLocalLog(
                actions->tr("This ability's Loyalty X offer changed before activation. Choose it again."));
            cancelPendingActivatedAbility();
            return true;
        }
        const bool selected = ruledApplyLoyaltyXChoice(
            actions->pendingActivatedAbility, choice, [&](quint32 minX, quint32 maxX) -> std::optional<quint32> {
                bool accepted = false;
                const int value = QInputDialog::getInt(
                    RuledActions::tab(actions->player->getGame()), RuledPlayerActions::tr("Choose Loyalty X"),
                    RuledPlayerActions::tr("Value of X for %1 (%2–%3):")
                        .arg(actions->pendingActivatedAbility.cardName)
                        .arg(minX)
                        .arg(maxX),
                    static_cast<int>(minX), static_cast<int>(minX), static_cast<int>(maxX), 1, &accepted);
                return accepted ? std::optional<quint32>(static_cast<quint32>(value)) : std::nullopt;
            });
        if (!selected || (xPips > 0 &&
                          !ruledApplyActivatedXChoice(actions->pendingActivatedAbility, xPips,
                                                      actions->pendingActivatedAbility.xValue))) {
            cancelPendingActivatedAbility();
            return true;
        }
        if (!ruledPendingLoyaltyXOfferStillCurrent(*handler, actions->pendingActivatedAbility)) {
            handler->emitLocalLog(
                actions->tr("This ability's Loyalty X offer changed while you were choosing. Choose it again."));
            cancelPendingActivatedAbility();
            return true;
        }
    }

    if (actions->pendingActivatedAbility.chosenOpponentTargets) {
        actions->pendingActivatedAbility.waitingForTarget = false;
        beginAbilityActivation();
        return true;
    }

    if (needsTarget) {
        // Target first, then mana payment after target is chosen.
        const QString prompt = ruledPendingAbilityTargetPrompt(actions->pendingActivatedAbility, *handler);
        emit actions->ruledActivatedAbilityTargetPendingChanged(true, prompt);
        const auto *activeGroup = ruledPendingAbilityTargetGroup(actions->pendingActivatedAbility, activationTargets);
        emit actions->ruledMultiTargetSelectionUpdated(
            activeGroup ? ruledActivatedTargetSelectionCount(actions->pendingActivatedAbility, activeGroup->groupIndex)
                        : 0,
            activeGroup ? activeGroup->minTargets : 0,
            activeGroup ? ruledTargetSelectionDisplayMaximum(*activeGroup) : -1);
        handler->emitLocalLog(prompt);
    } else {
        continuePendingActivatedAbilityAfterChoice();
    }
    return true;
}

bool RuledPaymentUi::tryRequireSpellTargetCost(ruled::v1::TargetRefKind kind, quint32 targetOid, int activeGroupIndex)
{
    auto *handler = actions->player->getGame()->getGameEventHandler()->ruled();
    if (const auto targetData = currentRuledSpellTargetData(actions->pendingRuledSpellCast, *handler)) {
        for (const auto &requirement : targetData->castCostRequirements) {
            if (requirement.groupIndex != activeGroupIndex)
                continue;
            const bool affected = std::any_of(requirement.affectedTargets.cbegin(), requirement.affectedTargets.cend(),
                                              [kind, targetOid](const auto &candidate) {
                                                  return candidate.kind == kind && candidate.oid == targetOid;
                                              });
            if (!affected ||
                ruledCastCostOptionAlreadySelected(actions->pendingRuledSpellCast, requirement.costGroupIndex,
                                                   requirement.costOptionIndex))
                continue;
            const auto groupPosition =
                std::find_if(actions->pendingRuledSpellCast.castCostGroups.cbegin(),
                             actions->pendingRuledSpellCast.castCostGroups.cend(),
                             [&](const auto &group) { return group.groupIndex == requirement.costGroupIndex; });
            if (groupPosition == actions->pendingRuledSpellCast.castCostGroups.cend()) {
                cancelPendingRuledSpellCast();
                return true;
            }
            const auto requiredOption =
                std::find_if(groupPosition->options.cbegin(), groupPosition->options.cend(),
                             [&](const auto &option) { return option.optionIndex == requirement.costOptionIndex; });
            if (requiredOption == groupPosition->options.cend()) {
                cancelPendingRuledSpellCast();
                return true;
            }
            const int costGroupPosition =
                static_cast<int>(std::distance(actions->pendingRuledSpellCast.castCostGroups.cbegin(), groupPosition));
            if (requiredOption->kind == RuledCastCostOptionKind::Gift) {
                // The gift names a player, so it is promised here instead of being linked. Closing
                // the prompt keeps the announcement as it was, with its unpromised targets.
                const quint64 draftId = actions->pendingRuledSpellCast.draftId;
                const int previousGroup = actions->pendingRuledSpellCast.nextCastCostGroup;
                const RuledCastCostOption gift = *requiredOption;
                actions->pendingRuledSpellCast.nextCastCostGroup = costGroupPosition;
                if (!promiseGift(gift)) {
                    if (actions->pendingRuledSpellCast.valid && actions->pendingRuledSpellCast.draftId == draftId) {
                        actions->pendingRuledSpellCast.nextCastCostGroup = previousGroup;
                        emit actions->ruledSpellCastPendingChanged(true);
                    }
                    return true;
                }
                if (promptForNextRuledCastCostGroup())
                    handler->emitLocalLog(RuledPlayerActions::tr("The gift is promised. Select the target again."));
                return true;
            }
            const QString requiredLabel = requiredOption->label;
            const QPair<int, int> coordinate{requirement.costGroupIndex, requirement.costOptionIndex};
            actions->pendingRuledSpellCast.modeLinkedCastCosts.insert(coordinate);
            if (!actions->pendingRuledSpellCast.selectedModeLinkedCastCosts.contains(coordinate))
                actions->pendingRuledSpellCast.selectedModeLinkedCastCosts.append(coordinate);
            actions->pendingRuledSpellCast.nextCastCostGroup = costGroupPosition;
            if (!promptForNextRuledCastCostGroup())
                return true;
            handler->emitLocalLog(
                RuledPlayerActions::tr("That target requires %1; choose its payment objects, then select the target again.")
                    .arg(requiredLabel));
            return true;
        }
    }

    return false;
}

bool RuledPaymentUi::tryUndoManaAbility()
{
    // In ruled mode the engine owns tap state, mana and payment receipts, so Undo is an engine
    // command. During an attack payment the affordance is driven by its exact reversible receipts;
    // ordinary payment windows use the legacy float-only count.
    if (RuledActions::isRuledGame(actions->player->getGame())) {
        if (RuledActions::gameplayInputLocked(actions->player->getGame()) || actions->ruledUndoableManaCount <= 0) {
            return true;
        }
        if (actions->resolutionPaymentActive && !actions->resolutionPaymentAutoAppliedGroups.isEmpty()) {
            const int restoredPips = actions->resolutionPaymentAutoAppliedGroups.takeLast();
            actions->resolutionPaymentRemaining += restoredPips;
            for (int i = 0; i < restoredPips && !actions->resolutionPaymentCounterIds.isEmpty(); ++i) {
                actions->resolutionPaymentCounterIds.removeLast();
            }
            emit actions->ruledResolutionManaPromptChanged();
        }
        auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
        const auto *pendingAttack =
            state->pendingAttackDeclaration ? &*state->pendingAttackDeclaration : nullptr;
        std::optional<quint64> pendingAttackTransactionId;
        std::optional<quint64> selectedActivationCommandIndex;
        if (pendingAttack) {
            pendingAttackTransactionId = pendingAttack->transaction_id();
            QMenu menu;
            menu.setTitle(QObject::tr("Choose a mana ability to undo"));
            QVector<QAction *> undoActions;
            for (const auto &option : pendingAttack->mana_ability_undo_options()) {
                if (!option.reversible())
                    continue;
                const QString sourceLabel = option.source_label().empty()
                                                ? QObject::tr("Mana ability")
                                                : QString::fromStdString(option.source_label());
                auto *action = menu.addAction(QObject::tr("Undo %1 (activation %2)")
                                                  .arg(sourceLabel)
                                                  .arg(option.activation_command_index()));
                action->setData(QVariant::fromValue<qulonglong>(option.activation_command_index()));
                undoActions.append(action);
            }
            if (undoActions.isEmpty())
                return true;
            if (undoActions.size() == 1) {
                selectedActivationCommandIndex = undoActions.constFirst()->data().toULongLong();
            } else {
                const auto *choice = menu.exec(QCursor::pos());
                if (!choice)
                    return true;
                bool valid = false;
                const auto selected = choice->data().toULongLong(&valid);
                if (!valid)
                    return true;
                selectedActivationCommandIndex = selected;
            }
        }
        if (pendingAttackTransactionId) {
            const auto &currentPendingAttack = state->pendingAttackDeclaration;
            if (!currentPendingAttack || currentPendingAttack->transaction_id() != *pendingAttackTransactionId)
                return true;
            pendingAttack = &*currentPendingAttack;
        }
        const auto ruledCommand = RuledPayment::undoManaAbilityCommand(
            pendingAttack, selectedActivationCommandIndex, pendingAttackTransactionId);
        if (!ruledCommand)
            return true;
        std::string payload;
        if (!ruledCommand->SerializeToString(&payload)) {
            return true;
        }
        Command_RuledPayload cmd;
        cmd.set_payload(payload);
        actions->sendGameCommand(cmd);
        return true;
    }

    return false;
}

bool RuledPaymentUi::startPublicZoneCast(RuledPlayerActions *actions, CardItem *card, bool contextMenu)
{
    auto *state = actions->player->getGame()->getGameEventHandler()->ruled();
    const auto source = card->getZone()->getName() == ZoneNames::COMMAND ? RuledCastSource::Command
                        : card->getZone()->getName() == ZoneNames::EXILE ? RuledCastSource::Exile
                                                                         : RuledCastSource::Graveyard;
    const quint32 oid = RuledActions::resolvePublicZoneObjectId(state, card);
    const auto options = state->zoneActionFaceOptions(oid, source);
    if (options.isEmpty()) {
        return false;
    }
    // CR 712.11: a card may be playable as a land and castable as a spell. Both are one choice.
    const auto lands = state->zoneLandFaceOptions(oid, source);
    if (!contextMenu && lands.isEmpty()) {
        return actions->ruledPayment->tryStartRuledSpellCast(card);
    }
    const bool hasSpecialOffer = state->specialCastObjectForSource(static_cast<int>(oid), source) != 0;
    const quint64 promptId = hasSpecialOffer ? captureSpecialCastPromptId(state, oid) : 0;
    if (hasSpecialOffer && promptId == 0)
        return true;
    AlternativeCostSourceHover sourceHover(actions->player->getGame());
    const auto choice = RuledPendingCast::choosePublicPlay(RuledActions::tab(actions->player->getGame()), card->getName(),
                                                          RuledPendingCast::publicPlayChoices(lands, options),
                                                          [&](auto source) { sourceHover.show(source); });
    if (!choice) {
        return true;
    }
    const RuledFaceOption &face = choice->face;
    if (choice->isLand) {
        actions->sendRuledPlayLand(static_cast<int>(oid), face.faceIndex, source, face.zoneChangeGeneration, promptId);
    } else if (hasExactCastOffer(state, oid, source, promptId, face)) {
        actions->ruledPayment->beginRuledSpellCast(card, static_cast<int>(oid), face.faceIndex, face.faceName, face.manaCost,
                                                   face.genericCostReduction, source, face.castMethod,
                                                   face.castingPermissionId, face.prototyped, promptId,
                                                   face.zoneChangeGeneration, face.alternativeCostSource);
    }
    return true;
}

bool RuledPaymentUi::tryStartRuledSpellCast(CardItem *card)
{
    if (!card || !RuledActions::isRuledGame(actions->player->getGame())) {
        return false;
    }
    if (RuledActions::gameplayInputLocked(actions->player->getGame())) {
        return true;
    }
    const bool fromHand = card->getZone()->getName() == ZoneNames::HAND;
    const bool fromPublicZone = card->getZone()->getName() == ZoneNames::GRAVE ||
                                card->getZone()->getName() == ZoneNames::EXILE ||
                                card->getZone()->getName() == ZoneNames::COMMAND;
    if (!fromHand && !fromPublicZone) {
        return false;
    }
    RuledClientState *const geh = actions->player->getGame()->getGameEventHandler()->ruled();
    if (fromPublicZone) {
        const RuledCastSource source = card->getZone()->getName() == ZoneNames::COMMAND ? RuledCastSource::Command
                                       : card->getZone()->getName() == ZoneNames::GRAVE ? RuledCastSource::Graveyard
                                                                                        : RuledCastSource::Exile;
        const quint32 objectId = RuledActions::resolvePublicZoneObjectId(geh, card);
        if (objectId == 0 || !geh->isZoneActionLegal(objectId, source)) {
            return false;
        }
        const bool hasSpecialOffer = geh->specialCastObjectForSource(static_cast<int>(objectId), source) != 0;
        const quint64 promptId = hasSpecialOffer ? captureSpecialCastPromptId(geh, objectId) : 0;
        if (hasSpecialOffer && promptId == 0)
            return true;
        const QVector<RuledFaceOption> options = geh->zoneActionFaceOptions(objectId, source);
        if (options.isEmpty()) {
            return false;
        }
        RuledFaceOption option = options.first();
        if (options.size() > 1) {
            AlternativeCostSourceHover sourceHover(actions->player->getGame());
            const auto chosen =
                RuledPendingCast::chooseFace(RuledActions::tab(actions->player->getGame()), card->getName(), options,
                                             [&](auto source) { sourceHover.show(source); });
            if (!chosen.has_value()) {
                return true;
            }
            option = *chosen;
        }
        if (!hasExactCastOffer(geh, objectId, source, promptId, option))
            return true;
        const QString cost = option.manaCost;
        if (cost.isEmpty()) {
            return false;
        }
        return beginRuledSpellCast(card, static_cast<int>(objectId), option.faceIndex, option.faceName, cost,
                                   option.genericCostReduction, source, option.castMethod, option.castingPermissionId,
                                   option.prototyped, promptId, option.zoneChangeGeneration, option.alternativeCostSource);
    }

    const int ruledHandIndex = RuledActions::resolveHandActionIndex(geh, ruled::v1::HAND_ACTION_CAST_SPELL, card);
    if (ruledHandIndex < 0) {
        return false;
    }
    const QVector<RuledFaceOption> faces =
        geh->handActionFaceOptions(ruled::v1::HAND_ACTION_CAST_SPELL, ruledHandIndex);
    if (faces.size() > 1) {
        return tryRuledSpellCastFaceMenu(card);
    }
    if (faces.isEmpty()) {
        return false;
    }
    const auto &face = faces.first();
    return beginRuledSpellCast(card, ruledHandIndex, face.faceIndex, face.faceName, face.manaCost,
                               face.genericCostReduction, RuledCastSource::Hand, face.castMethod,
                               face.castingPermissionId, face.prototyped, 0, 0, face.alternativeCostSource);
}

bool RuledPaymentUi::tryRuledSpellCastFaceMenu(CardItem *card)
{
    if (!card || !card->getZone()) {
        return false;
    }
    if (!RuledActions::isRuledGame(actions->player->getGame())) {
        return false;
    }
    if (RuledActions::gameplayInputLocked(actions->player->getGame())) {
        return false; // preserve the ordinary right-click inspection menu
    }
    const bool fromHand = card->getZone()->getName() == ZoneNames::HAND;
    const bool fromPublicZone = card->getZone()->getName() == ZoneNames::GRAVE ||
                                card->getZone()->getName() == ZoneNames::EXILE ||
                                card->getZone()->getName() == ZoneNames::COMMAND;
    if (!fromHand && !fromPublicZone) {
        return false;
    }
    RuledClientState *const geh = actions->player->getGame()->getGameEventHandler()->ruled();
    if (!geh) {
        return false;
    }
    const int sourceIndex = fromHand
                                ? RuledActions::resolveHandActionIndex(geh, ruled::v1::HAND_ACTION_CAST_SPELL, card)
                                : static_cast<int>(RuledActions::resolvePublicZoneObjectId(geh, card));
    const RuledCastSource publicSource = card->getZone()->getName() == ZoneNames::COMMAND ? RuledCastSource::Command
                                         : card->getZone()->getName() == ZoneNames::GRAVE ? RuledCastSource::Graveyard
                                                                                          : RuledCastSource::Exile;
    if (sourceIndex < 0 ||
        (fromPublicZone &&
         (sourceIndex == 0 || !geh->isZoneActionLegal(static_cast<quint32>(sourceIndex), publicSource)))) {
        return false;
    }
    const quint32 sourceOid = static_cast<quint32>(sourceIndex);
    const bool hasSpecialOffer = !fromHand && geh->specialCastObjectForSource(sourceIndex, publicSource) != 0;
    const quint64 promptId = hasSpecialOffer ? captureSpecialCastPromptId(geh, sourceOid) : 0;
    if (hasSpecialOffer && promptId == 0)
        return true;
    const QVector<RuledFaceOption> faces =
        fromHand ? geh->handActionFaceOptions(ruled::v1::HAND_ACTION_CAST_SPELL, sourceIndex)
                 : geh->zoneActionFaceOptions(static_cast<quint32>(sourceIndex), publicSource);
    if (faces.isEmpty()) {
        return false;
    }
    if (faces.size() == 1) {
        const auto actionIt = geh->handActions.constFind(ruled::v1::HAND_ACTION_CAST_SPELL);
        const int faceIndex = faces.first().faceIndex;
        const auto castKey =
            fromHand ? RuledClientState::handCastActionKey(sourceIndex, faceIndex, faces.first().castMethod,
                                                           faces.first().prototyped)
                     : RuledClientState::zoneCastActionKey(sourceIndex, faceIndex, publicSource,
                                                           faces.first().castMethod, faces.first().castingPermissionId,
                                                           faces.first().prototyped);
        const RuledHandActionSet *actionSet = fromHand && actionIt != geh->handActions.constEnd() ? &actionIt.value()
                                              : fromPublicZone ? &geh->zoneCastActions
                                                               : nullptr;
        if (!actionSet || !actionSet->modalOptionsByCastKey.contains(castKey)) {
            return false;
        }
        const auto &face = faces.first();
        if (fromPublicZone && !hasExactCastOffer(geh, sourceOid, publicSource, promptId, face))
            return true;
        return beginRuledSpellCast(card, sourceIndex, face.faceIndex, face.faceName, face.manaCost,
                                   face.genericCostReduction, fromHand ? RuledCastSource::Hand : publicSource,
                                   face.castMethod, face.castingPermissionId, face.prototyped, promptId,
                                   face.zoneChangeGeneration, face.alternativeCostSource);
    }
    AlternativeCostSourceHover sourceHover(actions->player->getGame());
    const auto chosen = RuledPendingCast::chooseFace(RuledActions::tab(actions->player->getGame()), card->getName(), faces,
                                                    [&](auto source) { sourceHover.show(source); });
    if (!chosen.has_value()) {
        return true; // menu was shown, player cancelled
    }
    if (fromPublicZone && !hasExactCastOffer(geh, sourceOid, publicSource, promptId, *chosen))
        return true;
    beginRuledSpellCast(card, sourceIndex, chosen->faceIndex, chosen->faceName, chosen->manaCost,
                        chosen->genericCostReduction, fromHand ? RuledCastSource::Hand : publicSource,
                        chosen->castMethod, chosen->castingPermissionId, chosen->prototyped, promptId,
                        chosen->zoneChangeGeneration, chosen->alternativeCostSource);
    return true;
}
