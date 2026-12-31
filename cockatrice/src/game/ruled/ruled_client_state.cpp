#include "ruled_client_state.h"

#include "ruled_client_host.h"
#include "ruled_activation.h"

#include <QCoreApplication>
#include <QPointer>
#include <QTimer>
#include <algorithm>
#include <libcockatrice/protocol/pb/ruled_v1.pb.h>
#include <limits>
#include <numeric>

bool ruledTargetRelationCompatible(const RuledTargetGroupData &group,
                                   ruled::v1::TargetRefKind kind,
                                   quint32 oid,
                                   const QVector<ruled::v1::TargetRef> &selected)
{
    if (!group.relation) {
        return true;
    }
    const auto &relation = *group.relation;
    const auto candidateKey = relation.keys.constFind(qMakePair(static_cast<int>(kind), oid));
    if (candidateKey == relation.keys.cend()) {
        return false;
    }
    for (const auto &target : selected) {
        const int targetGroup = static_cast<int>(target.group_index());
        const bool sameGroup = targetGroup == group.groupIndex;
        if ((!sameGroup && !relation.relatedGroupIndices.contains(targetGroup)) ||
            (sameGroup && target.kind() == kind && target.object_id() == oid)) {
            continue;
        }
        const auto otherKey = relation.keys.constFind(qMakePair(static_cast<int>(target.kind()), target.object_id()));
        if (otherKey == relation.keys.cend()) {
            return false;
        }
        switch (relation.mode) {
            case ruled::v1::TARGET_RELATION_MODE_ALL_EQUAL:
                if (otherKey.value() != candidateKey.value()) {
                    return false;
                }
                break;
            case ruled::v1::TARGET_RELATION_MODE_ALL_DISTINCT:
                if (otherKey.value() == candidateKey.value()) {
                    return false;
                }
                break;
            default:
                return false;
        }
    }
    return true;
}

bool ruledTargetManaValueCompatible(const RuledTargetGroupData &group,
                                    quint32 oid,
                                    const QVector<ruled::v1::TargetRef> &selected)
{
    if (!group.maxTotalManaValue) {
        return true;
    }
    if (!group.graveyardManaValues.contains(oid)) {
        return false;
    }
    quint64 total = group.graveyardManaValues.value(oid);
    for (const auto &target : selected) {
        if (static_cast<int>(target.group_index()) == group.groupIndex && target.object_id() != oid) {
            total += group.graveyardManaValues.value(target.object_id());
        }
    }
    return total <= *group.maxTotalManaValue;
}

QString formatRuledTargetPrompt(const QString &sourceContext,
                                const RuledTargetGroupData &group,
                                int groupPosition,
                                int groupCount)
{
    const QString source = sourceContext.trimmed();
    const QString guidance = group.promptText.trimmed();
    if (source.isEmpty()) {
        return guidance;
    }

    const int totalGroups = std::max(groupCount, 1);
    const bool plural = totalGroups > 1 || group.maxTargets != 1;
    const char *sourceTemplate = plural ? "Choose targets for “%1”" : "Choose a target for “%1”";
    QString sourceLine = QCoreApplication::translate("RuledTargetPrompt", sourceTemplate).arg(source);
    if (!source.endsWith(QLatin1Char('.')) && !source.endsWith(QLatin1Char('?')) &&
        !source.endsWith(QLatin1Char('!'))) {
        sourceLine += QLatin1Char('.');
    }
    const bool genericSingleTarget = guidance.compare(QStringLiteral("Choose a target"), Qt::CaseInsensitive) == 0;

    if (totalGroups > 1) {
        const QString groupGuidance =
            guidance.isEmpty() ? QCoreApplication::translate("RuledTargetPrompt", "Choose a target.") : guidance;
        return QCoreApplication::translate("RuledTargetPrompt", "%1\nTarget %2 of %3: %4")
            .arg(sourceLine)
            .arg(std::clamp(groupPosition, 0, totalGroups - 1) + 1)
            .arg(totalGroups)
            .arg(groupGuidance);
    }
    if (guidance.isEmpty() || genericSingleTarget) {
        return sourceLine;
    }
    return sourceLine + QLatin1Char('\n') + guidance;
}

QString formatRuledPermanentChoicePrompt(const QString &enginePrompt)
{
    const QString prompt = enginePrompt.trimmed();
    const QString guidance =
        QCoreApplication::translate("RuledPermanentChoicePrompt", "Click a highlighted permanent on the battlefield.");
    return prompt.isEmpty() ? guidance : prompt + QLatin1Char('\n') + guidance;
}

RuledClientState::RuledClientState(RuledClientHost *_host, QObject *parent) : QObject(parent), host(_host)
{
}

bool RuledClientState::beginEngineCommand()
{
    if (engineCommandPending) {
        return false;
    }
    engineCommandPending = true;
    engineCommandIndicatorVisible = false;
    const quint64 generation = ++engineCommandGeneration;
    emit engineCommandPendingUiChanged();
    QTimer::singleShot(150, this, [this, generation] {
        if (engineCommandPending && engineCommandGeneration == generation) {
            showEngineCommandIndicator();
        }
    });
    return true;
}

void RuledClientState::showEngineCommandIndicator()
{
    if (!engineCommandPending || engineCommandIndicatorVisible) {
        return;
    }
    engineCommandIndicatorVisible = true;
    emit engineCommandPendingUiChanged();
}

void RuledClientState::finishEngineCommand()
{
    ++engineCommandGeneration;
    if (!engineCommandPending && !engineCommandIndicatorVisible) {
        return;
    }
    engineCommandPending = false;
    engineCommandIndicatorVisible = false;
    emit engineCommandPendingUiChanged();
}

// ---------------------------------------------------------------------------------------
// Identity
// ---------------------------------------------------------------------------------------

RuledClientState::TargetZoneOwners
RuledClientState::pendingTargetZoneOwners(const QSet<quint32> &localTargetOids) const
{
    TargetZoneOwners owners;
    const auto addOwners = [](const auto &oids, const QHash<quint32, int> &ownersByOid, QSet<int> &result) {
        for (const quint32 oid : oids) {
            const auto owner = ownersByOid.constFind(oid);
            if (owner != ownersByOid.cend()) {
                result.insert(owner.value());
            }
        }
    };
    if (hasPendingChoiceOfKind(ChoiceKind::CopyTarget) &&
        isCurrentResolutionPrompt(pendingChoice->resolutionPromptId)) {
        // The copy offer keeps object candidates separate from player IDs.
        addOwners(pendingChoice->candidateOids, graveyardOidToPlayerId, owners.graveyards);
        addOwners(pendingChoice->candidateOids, exileOidToPlayerId, owners.exiles);
    } else if (const auto group = pendingTriggerTargetGroupData()) {
        addOwners(group->validGraveyardIds, graveyardOidToPlayerId, owners.graveyards);
        addOwners(group->validExileIds, exileOidToPlayerId, owners.exiles);
    } else {
        addOwners(localTargetOids, graveyardOidToPlayerId, owners.graveyards);
        addOwners(localTargetOids, exileOidToPlayerId, owners.exiles);
    }
    return owners;
}

// ---------------------------------------------------------------------------------------
// Legal hand actions
// ---------------------------------------------------------------------------------------

bool RuledClientState::isHandActionLegal(RuledHandActionKind kind, int handIndex) const
{
    return handActionSet(kind).handIndices.contains(handIndex);
}

QList<int> RuledClientState::handActionLegalIndicesSorted(RuledHandActionKind kind) const
{
    QList<int> legal = handActionSet(kind).handIndices.values();
    std::sort(legal.begin(), legal.end());
    return legal;
}

QList<int> RuledClientState::handActionIndicesForCardName(RuledHandActionKind kind, const QString &cardName) const
{
    QList<int> matching = handActionSet(kind).indicesByCardName.values(cardName);
    std::sort(matching.begin(), matching.end());
    return matching;
}

QList<int> RuledClientState::handActionClickCandidates(RuledHandActionKind kind, const QString &cardName) const
{
    if (kind == ruled::v1::HAND_ACTION_CLEANUP_DISCARD || kind == ruled::v1::HAND_ACTION_OPENING_BOTTOM) {
        return handActionLegalIndicesSorted(kind);
    }
    return handActionIndicesForCardName(kind, cardName);
}

int RuledClientState::handActionIndexForCard(RuledHandActionKind kind,
                                             const QString &cardName,
                                             int preferredHandIndex) const
{
    const QList<int> matching = handActionIndicesForCardName(kind, cardName);
    if (matching.contains(preferredHandIndex)) {
        return preferredHandIndex;
    }
    if (matching.isEmpty()) {
        return -1;
    }
    return matching.first();
}

bool RuledClientState::handActionNeedsTarget(RuledHandActionKind kind, int handIndex, int faceIndex) const
{
    return handActionSet(kind).needsTargetCastKeys.contains(spellTargetKey(handIndex, faceIndex));
}

void RuledClientState::clearHandActions()
{
    handActions.clear();
    affordableHandSlots.clear();
    affordableObjectGenerations.clear();
}

bool RuledClientState::isAffordableObjectCurrent(quint32 oid) const
{
    if (battlefieldGenerationByOid.contains(oid)) {
        return hasAffordableAction(oid, battlefieldGenerationByOid.value(oid));
    }
    if (abilitySourceGenerationByOid.contains(oid)) {
        return hasAffordableAction(oid, abilitySourceGenerationByOid.value(oid));
    }
    if (privateLibraryTop && privateLibraryTop->objectId == oid) {
        return hasAffordableAction(oid, privateLibraryTop->zoneChangeGeneration);
    }
    for (const auto &offer : zoneCastActions.faceOptionsByIndex.value(static_cast<int>(oid))) {
        if (hasAffordableAction(oid, offer.zoneChangeGeneration)) {
            return true;
        }
    }
    for (const auto &offer : zoneLandFacesByOid.value(oid)) {
        if (hasAffordableAction(oid, offer.zoneChangeGeneration)) {
            return true;
        }
    }
    return false;
}

bool RuledClientState::localPlayerMustCleanupDiscard() const
{
    return !handActionSet(ruled::v1::HAND_ACTION_CLEANUP_DISCARD).handIndices.isEmpty();
}

int RuledClientState::cleanupDiscardRequiredCount() const
{
    const int n = handActionSet(ruled::v1::HAND_ACTION_CLEANUP_DISCARD).handIndices.size();
    if (n <= 7) {
        return 0;
    }
    return n - 7;
}

int RuledClientState::cleanupDiscardSelectedCount() const
{
    return cleanupDiscardSelectedIndices.size();
}

bool RuledClientState::isCleanupDiscardHandIndexSelected(int handIndex) const
{
    return cleanupDiscardSelectedIndices.contains(handIndex);
}

QList<int> RuledClientState::cleanupDiscardSelectedIndicesSorted() const
{
    QList<int> out;
    out.reserve(cleanupDiscardSelectedIndices.size());
    for (int x : cleanupDiscardSelectedIndices) {
        out.append(x);
    }
    std::sort(out.begin(), out.end());
    return out;
}

void RuledClientState::toggleCleanupDiscardHandIndex(int ruledHandIndex)
{
    if (!isHandActionLegal(ruled::v1::HAND_ACTION_CLEANUP_DISCARD, ruledHandIndex)) {
        return;
    }
    const int need = cleanupDiscardRequiredCount();
    if (need <= 0) {
        return;
    }
    if (cleanupDiscardSelectedIndices.contains(ruledHandIndex)) {
        cleanupDiscardSelectedIndices.remove(ruledHandIndex);
    } else if (cleanupDiscardSelectedIndices.size() < need) {
        cleanupDiscardSelectedIndices.insert(ruledHandIndex);
    }
    emit cleanupDiscardUiChanged(need, cleanupDiscardSelectedIndices.size());
    emit combatStateChanged();
}

void RuledClientState::clearCleanupDiscardSelection(bool emitUiChange)
{
    if (cleanupDiscardSelectedIndices.isEmpty()) {
        return;
    }
    cleanupDiscardSelectedIndices.clear();
    if (emitUiChange) {
        emit cleanupDiscardUiChanged(cleanupDiscardRequiredCount(), 0);
        emit combatStateChanged();
    }
}

void RuledClientState::pruneCleanupDiscardSelectionAndEmitUi()
{
    const QSet<int> &legal = handActionSet(ruled::v1::HAND_ACTION_CLEANUP_DISCARD).handIndices;
    if (legal.isEmpty()) {
        cleanupDiscardSelectedIndices.clear();
        emit cleanupDiscardUiChanged(0, 0);
        emit combatStateChanged();
        return;
    }
    for (auto it = cleanupDiscardSelectedIndices.begin(); it != cleanupDiscardSelectedIndices.end();) {
        if (!legal.contains(*it)) {
            it = cleanupDiscardSelectedIndices.erase(it);
        } else {
            ++it;
        }
    }
    emit cleanupDiscardUiChanged(cleanupDiscardRequiredCount(), cleanupDiscardSelectedIndices.size());
    emit combatStateChanged();
}

// ---------------------------------------------------------------------------------------
// Opening sequence
// ---------------------------------------------------------------------------------------

QVector<int> RuledClientState::getOpeningPickSeatIds() const
{
    auto seats = openingPickSeatIds;
    const auto local = std::find(seats.begin(), seats.end(), host->localPlayerId());
    if (local != seats.end())
        std::rotate(seats.begin(), local, seats.end());
    return seats;
}

int RuledClientState::openingBottomRequiredCount() const
{
    return openingBottomRemaining;
}

int RuledClientState::openingBottomSelectedCount() const
{
    return openingBottomSelectedIndices.size();
}

bool RuledClientState::isOpeningBottomHandIndexSelected(int handIndex) const
{
    return openingBottomSelectedIndices.contains(handIndex);
}

int RuledClientState::openingBottomClickOrderFor(int handIndex) const
{
    const int pos = openingBottomSelectedIndices.indexOf(handIndex);
    return pos + 1; // 1-based; returns 0 if not selected
}

void RuledClientState::toggleOpeningBottomHandIndex(int ruledHandIndex)
{
    if (!isHandActionLegal(ruled::v1::HAND_ACTION_OPENING_BOTTOM, ruledHandIndex)) {
        return;
    }
    const int need = openingBottomRequiredCount();
    if (need <= 0) {
        return;
    }
    if (openingBottomSelectedIndices.contains(ruledHandIndex)) {
        openingBottomSelectedIndices.removeOne(ruledHandIndex);
    } else if (openingBottomSelectedIndices.size() < need) {
        openingBottomSelectedIndices.append(ruledHandIndex);
    }
    emit openingBottomUiChanged(need, openingBottomSelectedIndices.size());
    emit combatStateChanged();
}

void RuledClientState::clearOpeningBottomSelection(bool emitUiChange)
{
    if (openingBottomSelectedIndices.isEmpty()) {
        return;
    }
    openingBottomSelectedIndices.clear();
    if (emitUiChange) {
        emit openingBottomUiChanged(openingBottomRequiredCount(), 0);
        emit combatStateChanged();
    }
}

// ---------------------------------------------------------------------------------------
// Pending choices — one holder, one teardown path, one submission path
// ---------------------------------------------------------------------------------------

void RuledClientState::teardownPendingChoice()
{
    if (!pendingChoice.has_value()) {
        return;
    }
    // A Revealed pick owns a popup window; tell the tab to close it before the state goes away.
    if (pendingChoice->kind == ChoiceKind::ResolutionPick && pendingChoice->pickZone == PickZone::Revealed &&
        !pendingChoice->publicReveal) {
        emit revealedPickChanged(false, {}, {}, 0, 0);
    }
    const bool wasCostSelection = pendingChoice->kind == ChoiceKind::CostObjects ||
                                  pendingChoice->kind == ChoiceKind::Proliferate || hasPermanentChoiceCohort();
    const bool wasTargetSelection = hasPendingTriggerTarget() || hasPendingChoiceOfKind(ChoiceKind::CopyTarget);
    pendingChoice.reset();
    ++pendingChoiceRevision;
    if (wasTargetSelection) {
        emit targetZoneViewsChanged();
    }
    if (wasCostSelection) {
        emit resolutionCostSelectionChanged();
        emit combatStateChanged();
    }
}

void RuledClientState::setPendingChoice(RuledPendingChoice choice)
{
    const bool isResolutionChoice = choice.kind != ChoiceKind::TriggerTarget && choice.kind != ChoiceKind::TriggerMode &&
                                    choice.kind != ChoiceKind::TriggerOrder;
    if (isResolutionChoice && resolutionPromptSnapshotValid && resolutionPromptActive && resolutionPromptId != 0 &&
        resolutionPromptDeciderPlayerId == host->localPlayerId()) {
        choice.resolutionPromptId = resolutionPromptId;
        choice.resolutionPromptSemantics = resolutionPromptSemantics;
    }
    const bool sameResolutionOffer = pendingChoice.has_value() && choice.resolutionPromptId != 0 &&
                                     pendingChoice->resolutionPromptId == choice.resolutionPromptId &&
                                     pendingChoice->resolutionPromptSemantics == choice.resolutionPromptSemantics;
    const bool abilityPaymentInProgress = pendingAbilityActivation &&
                                          pendingAbilityActivation->stage() ==
                                              ruled::v1::ABILITY_ACTIVATION_STAGE_PAYMENT;
    if (sameResolutionOffer) {
        const auto &previous = *pendingChoice;
        if (choice.kind == previous.kind) {
            if (choice.kind == ChoiceKind::ResolutionPick) {
                QList<int> rebasedSelections;
                bool canRebase = true;
                for (const int previousServerId : previous.selectedServerCardIds) {
                    const auto previousOid = previous.serverCardIdToOid.constFind(previousServerId);
                    if (previousOid == previous.serverCardIdToOid.cend()) {
                        canRebase = false;
                        break;
                    }
                    int replacementServerId = -1;
                    for (auto candidate = choice.serverCardIdToOid.cbegin(); candidate != choice.serverCardIdToOid.cend();
                         ++candidate) {
                        if (candidate.value() != previousOid.value())
                            continue;
                        if (replacementServerId >= 0) {
                            canRebase = false;
                            break;
                        }
                        replacementServerId = candidate.key();
                    }
                    if (!canRebase || replacementServerId < 0 ||
                        (choice.hasSelectableRestriction && !choice.selectableServerCardIds.contains(replacementServerId))) {
                        canRebase = false;
                        break;
                    }
                    rebasedSelections.append(replacementServerId);
                }
                if (canRebase && rebasedSelections.size() <= choice.max)
                    choice.selectedServerCardIds = std::move(rebasedSelections);
            } else if (choice.kind == ChoiceKind::PermanentChoice || choice.kind == ChoiceKind::CostObjects ||
                       choice.kind == ChoiceKind::Proliferate) {
                for (const quint32 oid : previous.selectedObjectOids) {
                    if (choice.candidateOids.contains(oid))
                        choice.selectedObjectOids.append(oid);
                }
                for (const quint32 playerId : previous.selectedPlayerIds) {
                    if (choice.candidatePlayerIds.contains(playerId))
                        choice.selectedPlayerIds.append(playerId);
                }
                choice.permanentChoiceSubmitting = previous.permanentChoiceSubmitting;
            } else if (choice.kind == ChoiceKind::ReplacementEffect) {
                choice.replacementSubmitting = previous.replacementSubmitting;
            }
        }
        // The engine has re-published the same semantic offer. Keep the picker and async
        // callbacks bound to this occurrence, while refreshing its transient server handles.
        pendingChoice = std::move(choice);
        if (pendingChoice->kind == ChoiceKind::CostObjects || pendingChoice->kind == ChoiceKind::Proliferate ||
            hasPermanentChoiceCohort()) {
            emit resolutionCostSelectionChanged();
            emit combatStateChanged();
        }
        return;
    }
    if (!abilityPaymentInProgress)
        payment.clear();
    teardownPendingChoice();
    if (choice.kind == ChoiceKind::TriggerTarget && choice.selectedTriggerTargetsByGroup.isEmpty()) {
        const int groupCount = std::max(1, static_cast<int>(choice.triggerTargets.groups.size()));
        choice.selectedTriggerTargetsByGroup.resize(groupCount);
        choice.activeTriggerTargetGroupPosition = 0;
    }
    pendingChoice = std::move(choice);
    ++pendingChoiceRevision;
    if (pendingChoice->kind == ChoiceKind::CostObjects || pendingChoice->kind == ChoiceKind::Proliferate ||
        hasPermanentChoiceCohort()) {
        emit resolutionCostSelectionChanged();
        emit combatStateChanged();
    }
}

void RuledClientState::clearPendingChoice()
{
    teardownPendingChoice();
}

void RuledClientState::clearResolutionPromptStaging()
{
    const quint64 previousRevision = pendingChoiceRevision;
    if (pendingChoice.has_value() && pendingChoice->resolutionPromptId != 0)
        clearPendingChoice();
    // A submitted choice has already emptied the holder, but its asynchronous ACK is still tied
    // to this prompt. Retiring the prompt must expire that callback even when there is no holder
    // left to tear down.
    if (pendingChoiceRevision == previousRevision)
        ++pendingChoiceRevision;
    const bool paymentOwnedByAbilityActivation = pendingAbilityActivation &&
                                                 pendingAbilityActivation->stage() ==
                                                     ruled::v1::ABILITY_ACTIVATION_STAGE_PAYMENT;
    if (!paymentOwnedByAbilityActivation) {
        payment.takeAllOptimisticManaCounterIds();
        payment.clear();
    }
    emit resolutionHandPickUiChanged(-1, -1);
    emit resolutionPaymentUiChanged(false);
    emit replacementEffectUiChanged();
    emit resolutionCostSelectionChanged();
    emit combatStateChanged();
}

void RuledClientState::revokeLocalActionAuthority()
{
    automation.Clear();
    affordableHandSlots.clear();
    affordableObjectGenerations.clear();
    clearPendingChoice();
    // Submitting a choice already empties the holder. Its outstanding ACK must still expire.
    ++pendingChoiceRevision;
    pendingSpellCast.reset();
    pendingAbilityActivation.reset();
    reconcileAbilityActivationTargets();
    payment.takeAllOptimisticManaCounterIds();
    payment.clear();
    emit localActionAuthorityRevoked();
    emit resolutionHandPickUiChanged(-1, -1);
    emit resolutionPaymentUiChanged(false);
    emit triggerOrderUiChanged(false, {});
    emit replacementEffectUiChanged();
    emit resolutionCostSelectionChanged();
    emit triggerTargetSelectionChanged();
    emit spellTargetSelectionChanged();
    emit combatStateChanged();
}

void RuledClientState::clearPendingChoiceOfKind(ChoiceKind kind)
{
    if (hasPendingChoiceOfKind(kind)) {
        teardownPendingChoice();
    }
}

QVector<RuledClientState::ReplacementImage> RuledClientState::replacementEffectImages() const
{
    QVector<ReplacementImage> images;
    if (!hasPendingReplacementEffect())
        return images;
    for (int i = 0; i < pendingChoice->replacementOptions.size(); ++i) {
        const auto &option = pendingChoice->replacementOptions[i];
        images.append({i,
                       option.source_card_name().empty() ? tr("Replacement effect")
                                                         : QString::fromStdString(option.source_card_name()),
                       QString::fromStdString(option.effect_summary())});
    }
    return images;
}

void RuledClientState::submitReplacementEffect(int tileIndex, quint64 choiceRevision)
{
    if (!hasPendingReplacementEffect() || pendingChoiceRevision != choiceRevision ||
        pendingChoice->replacementSubmitting || tileIndex < 0 || tileIndex >= pendingChoice->replacementOptions.size())
        return;
    const quint64 promptId = pendingChoice->resolutionPromptId;
    if (!isCurrentResolutionPrompt(promptId))
        return;
    ruled::v1::RuledCommand command;
    auto *submission = command.mutable_submit_resolution_choice();
    submission->add_chosen_object_ids(pendingChoice->replacementOptions.at(tileIndex).application_id());
    if (!stampCurrentResolutionPrompt(submission, promptId))
        return;
    pendingChoice->replacementSubmitting = true;
    emit replacementEffectUiChanged();
    host->sendRuledCommandExpectingAck(command, [self = QPointer<RuledClientState>(this),
                                                 choiceRevision](bool accepted) {
        // A later engine snapshot (or session teardown) supersedes this acknowledgement.
        if (!self || accepted || self->pendingChoiceRevision != choiceRevision || !self->hasPendingReplacementEffect())
            return;
        self->pendingChoice->replacementSubmitting = false;
        emit self->replacementEffectUiChanged();
    });
}

bool RuledClientState::stampCurrentResolutionPrompt(ruled::v1::SubmitResolutionChoice *submission,
                                                     quint64 promptId) const
{
    if (!submission || !isCurrentResolutionPrompt(promptId))
        return false;
    submission->set_resolution_prompt_id(promptId);
    return true;
}

void RuledClientState::sendResolutionChoice(const QVector<quint32> &chosenOids,
                                            ruled::v1::ResolutionChoiceDecision decision,
                                            const QVector<quint32> &chosenPlayerIds,
                                            quint64 promptId)
{
    ruled::v1::RuledCommand cmd;
    auto *sub = cmd.mutable_submit_resolution_choice();
    if (!stampCurrentResolutionPrompt(sub, promptId))
        return;
    for (const quint32 oid : chosenOids) {
        sub->add_chosen_object_ids(oid);
    }
    for (const quint32 playerId : chosenPlayerIds) {
        sub->add_chosen_player_ids(static_cast<int32_t>(playerId));
    }
    sub->set_decision(decision);
    host->sendRuledCommand(cmd);
}

void RuledClientState::payResolutionMana()
{
    if (resolutionPaymentCurrentlyLegal()) {
        submitResolutionPayment(ruled::v1::RESOLUTION_CHOICE_DECISION_PAY_MANA);
    }
}

void RuledClientState::declineResolutionMana()
{
    if (resolutionPaymentMayDecline()) {
        submitResolutionPayment(ruled::v1::RESOLUTION_CHOICE_DECISION_DECLINE);
    }
}

void RuledClientState::submitResolutionPayment(ruled::v1::ResolutionChoiceDecision decision)
{
    if (!isResolutionPaymentActive()) {
        return;
    }
    const quint64 promptId = pendingChoice->resolutionPromptId;
    if (!isCurrentResolutionPrompt(promptId))
        return;
    if (decision == ruled::v1::RESOLUTION_CHOICE_DECISION_PAY_MANA &&
        pendingChoice->variableManaContribution && !payment.beginSubmission()) {
        return;
    }
    const RuledPendingChoice restore = *pendingChoice;
    const auto restorePayment = payment;
    ruled::v1::RuledCommand command;
    auto *submission = command.mutable_submit_resolution_choice();
    submission->set_decision(decision);
    if (!stampCurrentResolutionPrompt(submission, promptId))
        return;
    if (decision == ruled::v1::RESOLUTION_CHOICE_DECISION_PAY_MANA)
        payment.writePayment(command);
    clearPendingChoiceOfKind(ChoiceKind::ResolutionPayment);
    emit resolutionPaymentUiChanged(false);
    emit combatStateChanged();

    const auto submittedRevision = pendingChoiceRevision;
    host->sendRuledCommandExpectingAck(
        command, [self = QPointer<RuledClientState>(this), restore, restorePayment, submittedRevision](bool accepted) {
            if (!self || self->pendingChoiceRevision != submittedRevision)
                return;
            emit self->resolutionPaymentSubmissionFinished(accepted);
            if (!accepted) {
                if (!self->pendingChoice.has_value())
                    self->setPendingChoice(restore);
                if (self->isResolutionPaymentActive() &&
                    self->pendingChoice->paymentSourceOid == restore.paymentSourceOid) {
                    self->payment = restorePayment;
                    self->payment.submitting = false;
                    self->payment.invalidate();
                }
                emit self->resolutionPaymentUiChanged(true);
                emit self->combatStateChanged();
            }
        });
}

void RuledClientState::submitCardName(const QString &name)
{
    const QString chosen = name.trimmed();
    if (!hasPendingChoiceOfKind(ChoiceKind::CardName) || chosen.isEmpty()) {
        return;
    }
    const RuledPendingChoice restore = *pendingChoice;
    ruled::v1::RuledCommand command;
    auto *submission = command.mutable_submit_resolution_choice();
    submission->set_chosen_card_name(chosen.toStdString());
    if (!stampCurrentResolutionPrompt(submission, restore.resolutionPromptId)) {
        return;
    }
    clearPendingChoiceOfKind(ChoiceKind::CardName);
    const auto submittedRevision = pendingChoiceRevision;
    // A name the engine doesn't know is refused, and the player types another one.
    host->sendRuledCommandExpectingAck(
        command, [self = QPointer<RuledClientState>(this), restore, submittedRevision](bool accepted) {
            if (self && !accepted && self->pendingChoiceRevision == submittedRevision && !self->pendingChoice) {
                self->setPendingChoice(restore);
                emit self->combatStateChanged();
            }
        });
}

void RuledClientState::submitPendingChoiceObject(quint32 oid)
{
    if (!pendingChoice.has_value() || !isCurrentResolutionPrompt(pendingChoice->resolutionPromptId))
        return;
    if (hasPermanentChoiceCohort()) {
        if (pendingChoice->permanentChoiceSubmitting || !pendingChoice->candidateOids.contains(oid))
            return;
        const int index = pendingChoice->selectedObjectOids.indexOf(oid);
        if (index >= 0)
            pendingChoice->selectedObjectOids.removeAt(index);
        else if (pendingChoice->selectedObjectOids.size() < pendingChoice->max)
            pendingChoice->selectedObjectOids.append(oid);
        else
            return;
        emit resolutionCostSelectionChanged();
        emit combatStateChanged();
        return;
    }
    const quint64 promptId = pendingChoice->resolutionPromptId;
    clearPendingChoice();
    sendResolutionChoice({oid}, ruled::v1::RESOLUTION_CHOICE_DECISION_UNSPECIFIED, {}, promptId);
}

void RuledClientState::submitPendingCopyTargetPlayer(quint32 playerId)
{
    if (!isPendingCopyTargetPlayerCandidate(playerId) || !pendingChoice.has_value())
        return;
    const quint64 promptId = pendingChoice->resolutionPromptId;
    if (!isCurrentResolutionPrompt(promptId))
        return;
    clearPendingChoiceOfKind(ChoiceKind::CopyTarget);
    sendResolutionChoice({}, ruled::v1::RESOLUTION_CHOICE_DECISION_UNSPECIFIED, {playerId}, promptId);
}

void RuledClientState::submitPermanentChoiceObjects()
{
    if (!hasPermanentChoiceCohort() || pendingChoice->permanentChoiceSubmitting)
        return;
    const quint64 promptId = pendingChoice->resolutionPromptId;
    if (!isCurrentResolutionPrompt(promptId))
        return;
    const int count = pendingChoice->selectedObjectOids.size();
    if (count < pendingChoice->min || count > pendingChoice->max)
        return;
    const quint64 revision = pendingChoiceRevision;
    ruled::v1::RuledCommand command;
    auto *choice = command.mutable_submit_resolution_choice();
    if (!stampCurrentResolutionPrompt(choice, promptId))
        return;
    for (quint32 oid : pendingChoice->selectedObjectOids)
        choice->add_chosen_object_ids(oid);
    pendingChoice->permanentChoiceSubmitting = true;
    emit resolutionCostSelectionChanged();
    host->sendRuledCommandExpectingAck(command, [self = QPointer<RuledClientState>(this), revision](bool accepted) {
        if (!self || self->pendingChoiceRevision != revision || !self->hasPermanentChoiceCohort())
            return;
        if (accepted) {
            self->clearPendingChoice();
        } else {
            self->pendingChoice->permanentChoiceSubmitting = false;
            emit self->resolutionCostSelectionChanged();
            emit self->combatStateChanged();
        }
    });
}

void RuledClientState::toggleResolutionCostObject(quint32 oid)
{
    if (!hasPendingChoiceOfKind(ChoiceKind::CostObjects) || !pendingChoice->candidateOids.contains(oid)) {
        return;
    }
    const int index = pendingChoice->selectedObjectOids.indexOf(oid);
    if (index >= 0) {
        pendingChoice->selectedObjectOids.removeAt(index);
    } else if (pendingChoice->selectedObjectOids.size() < pendingChoice->max) {
        pendingChoice->selectedObjectOids.append(oid);
    } else {
        return;
    }
    emit resolutionCostSelectionChanged();
    emit combatStateChanged();
}

void RuledClientState::submitResolutionCostObjects()
{
    if (!hasPendingChoiceOfKind(ChoiceKind::CostObjects)) {
        return;
    }
    const quint64 promptId = pendingChoice->resolutionPromptId;
    if (!isCurrentResolutionPrompt(promptId))
        return;
    const int count = pendingChoice->selectedObjectOids.size();
    if (count < pendingChoice->min || count > pendingChoice->max) {
        return;
    }
    const auto chosen = pendingChoice->selectedObjectOids;
    clearPendingChoiceOfKind(ChoiceKind::CostObjects);
    sendResolutionChoice(chosen, ruled::v1::RESOLUTION_CHOICE_DECISION_UNSPECIFIED, {}, promptId);
}

void RuledClientState::toggleProliferateObject(quint32 oid)
{
    if (!hasPendingChoiceOfKind(ChoiceKind::Proliferate) || !pendingChoice->candidateOids.contains(oid)) {
        return;
    }
    const int index = pendingChoice->selectedObjectOids.indexOf(oid);
    if (index >= 0) {
        pendingChoice->selectedObjectOids.removeAt(index);
    } else if (proliferateSelectionSelectedCount() < pendingChoice->max) {
        pendingChoice->selectedObjectOids.append(oid);
    } else {
        return;
    }
    emit resolutionCostSelectionChanged();
    emit combatStateChanged();
}

void RuledClientState::toggleProliferatePlayer(quint32 playerId)
{
    if (!isProliferatePlayerCandidate(playerId)) {
        return;
    }
    const int index = pendingChoice->selectedPlayerIds.indexOf(playerId);
    if (index >= 0) {
        pendingChoice->selectedPlayerIds.removeAt(index);
    } else if (proliferateSelectionSelectedCount() < pendingChoice->max) {
        pendingChoice->selectedPlayerIds.append(playerId);
    } else {
        return;
    }
    emit resolutionCostSelectionChanged();
    emit combatStateChanged();
}

void RuledClientState::submitProliferateChoice()
{
    if (!hasPendingChoiceOfKind(ChoiceKind::Proliferate)) {
        return;
    }
    const quint64 promptId = pendingChoice->resolutionPromptId;
    if (!isCurrentResolutionPrompt(promptId))
        return;
    const int count = proliferateSelectionSelectedCount();
    if (count < pendingChoice->min || count > pendingChoice->max) {
        return;
    }
    const auto chosenObjects = pendingChoice->selectedObjectOids;
    const auto chosenPlayers = pendingChoice->selectedPlayerIds;
    clearPendingChoiceOfKind(ChoiceKind::Proliferate);
    sendResolutionChoice(chosenObjects, ruled::v1::RESOLUTION_CHOICE_DECISION_UNSPECIFIED, chosenPlayers, promptId);
}

void RuledClientState::declinePendingClickChoice()
{
    if (!pendingClickChoiceMayDecline()) {
        return;
    }
    const ChoiceKind kind = pendingChoice->kind;
    const quint64 promptId = pendingChoice->resolutionPromptId;
    if (kind != ChoiceKind::TriggerTarget && kind != ChoiceKind::TriggerMode &&
        !isCurrentResolutionPrompt(promptId))
        return;
    if (hasPermanentChoiceCohort()) {
        if (!pendingChoice->permanentChoiceSubmitting) {
            pendingChoice->selectedObjectOids.clear();
            submitPermanentChoiceObjects();
        }
        return;
    }
    if (kind == ChoiceKind::ResolutionPick) {
        pendingChoice->selectedServerCardIds.clear();
        submitResolutionHandPick();
        return;
    }
    if (kind == ChoiceKind::CopySource || kind == ChoiceKind::CopyTarget || kind == ChoiceKind::ResolutionPick ||
        kind == ChoiceKind::CostObjects || kind == ChoiceKind::PermanentChoice || kind == ChoiceKind::AuraPermanent ||
        kind == ChoiceKind::AuraPlayer || kind == ChoiceKind::Proliferate) {
        clearPendingChoiceOfKind(kind);
        sendResolutionChoice({}, ruled::v1::RESOLUTION_CHOICE_DECISION_UNSPECIFIED, {}, promptId);
        return;
    }
    if (kind == ChoiceKind::ResolutionBranch) {
        const RuledPendingChoice restore = *pendingChoice;
        clearPendingChoiceOfKind(kind);
        ruled::v1::RuledCommand command;
        auto *submission = command.mutable_submit_resolution_choice();
        submission->set_decision(ruled::v1::RESOLUTION_CHOICE_DECISION_DECLINE);
        if (!stampCurrentResolutionPrompt(submission, promptId))
            return;
        const auto submittedRevision = pendingChoiceRevision;
        host->sendRuledCommandExpectingAck(
            command, [self = QPointer<RuledClientState>(this), restore, submittedRevision](bool accepted) {
                if (self && !accepted && self->pendingChoiceRevision == submittedRevision &&
                    !self->pendingChoice.has_value()) {
                    self->setPendingChoice(restore);
                    emit self->combatStateChanged();
                }
            });
        return;
    }
    if (kind != ChoiceKind::TriggerTarget && kind != ChoiceKind::TriggerMode) {
        return;
    }
    ruled::v1::RuledCommand command;
    command.mutable_choose_trigger_target()->set_decline(true);
    clearPendingChoiceOfKind(kind);
    host->sendRuledCommand(command);
}

void RuledClientState::reconcileAbilityActivationTargets()
{
    bool changed = false;
    if (!pendingAbilityActivation ||
        pendingAbilityActivation->transaction_id() != activationTargetTransaction ||
        pendingAbilityActivation->revision() != activationTargetRevision ||
        pendingAbilityActivation->stage() != ruled::v1::ABILITY_ACTIVATION_STAGE_TARGET_SELECTION ||
        !pendingAbilityActivation->has_target_group()) {
        changed = !activationTargetSelection.isEmpty();
        activationTargetSelection.clear();
    }
    activationTargetTransaction = pendingAbilityActivation ? pendingAbilityActivation->transaction_id() : 0;
    activationTargetRevision = pendingAbilityActivation ? pendingAbilityActivation->revision() : 0;
    if (changed)
        emit activationTargetSelectionChanged();
}

bool RuledClientState::stageAbilityActivationTarget(ruled::v1::TargetRefKind kind, quint32 oid)
{
    reconcileAbilityActivationTargets();
    if (!host || !pendingAbilityActivation || isEngineCommandPending() || ruledActivationNestedChoice(*this))
        return false;
    const auto &pending = *pendingAbilityActivation;
    if (pending.stage() != ruled::v1::ABILITY_ACTIVATION_STAGE_TARGET_SELECTION ||
        pending.deciding_player_id() != host->localPlayerId() || !pending.has_target_group())
        return false;
    const auto offered = std::find_if(pending.target_candidates().begin(), pending.target_candidates().end(),
                                     [kind, oid](const auto &entry) {
                                         return entry.kind() == kind && entry.object_id() == oid;
                                     });
    if (offered == pending.target_candidates().end() ||
        (kind == ruled::v1::TARGET_REF_KIND_PERMANENT &&
         battlefieldGenerationByOid.value(oid, 0) != offered->zone_change_generation()))
        return false;
    const auto selected = std::find_if(activationTargetSelection.begin(), activationTargetSelection.end(),
                                      [kind, oid](const auto &entry) {
                                          return entry.kind() == kind && entry.object_id() == oid;
                                      });
    if (selected != activationTargetSelection.end()) {
        activationTargetSelection.erase(selected);
    } else {
        if (activationTargetSelection.size() >= pending.target_group().max())
            return false;
        activationTargetSelection.append(*offered);
    }
    if (pending.target_group().min() == 1 && pending.target_group().max() == 1 &&
        activationTargetSelection.size() == 1) {
        submitAbilityActivationPromptChoice(ActivationConfirmTargets, pending.transaction_id(), pending.revision());
    }
    emit activationTargetSelectionChanged();
    emit legalActionsChanged();
    return true;
}

void RuledClientState::submitAbilityActivationPromptChoice(int option, quint64 transaction, quint64 revision)
{
    reconcileAbilityActivationTargets();
    if (!host || !pendingAbilityActivation || isEngineCommandPending() || ruledActivationNestedChoice(*this))
        return;
    const auto &pending = *pendingAbilityActivation;
    if (pending.transaction_id() != transaction || pending.revision() != revision ||
        pending.deciding_player_id() != host->localPlayerId())
        return;
    if (pending.stage() == ruled::v1::ABILITY_ACTIVATION_STAGE_CHOOSE_OPPONENT) {
        const auto command = ruledActivationChoice(*this, host->localPlayerId(), transaction, revision, option, std::nullopt);
        if (command)
            host->sendRuledCommandExpectingAck(*command, [](bool) {});
        return;
    }
    if (pending.stage() != ruled::v1::ABILITY_ACTIVATION_STAGE_TARGET_SELECTION || !pending.has_target_group())
        return;
    if (option == ActivationClearTargets) {
        activationTargetSelection.clear();
        emit activationTargetSelectionChanged();
        emit legalActionsChanged();
        return;
    }
    const auto count = activationTargetSelection.size();
    if (option != ActivationConfirmTargets || count < pending.target_group().min() || count > pending.target_group().max())
        return;
    for (const auto &target : activationTargetSelection) {
        const bool offered = std::any_of(pending.target_candidates().begin(), pending.target_candidates().end(),
                                         [&target](const auto &candidate) {
                                             return candidate.kind() == target.kind() &&
                                                    candidate.object_id() == target.object_id() &&
                                                    candidate.group_index() == target.group_index() &&
                                                    candidate.zone_change_generation() == target.zone_change_generation();
                                         });
        if (!offered || (target.kind() == ruled::v1::TARGET_REF_KIND_PERMANENT &&
                         battlefieldGenerationByOid.value(target.object_id(), 0) != target.zone_change_generation()))
            return;
    }
    ruled::v1::RuledCommand command;
    auto *choice = command.mutable_submit_ability_activation_choice();
    choice->set_transaction_id(transaction);
    choice->set_expected_revision(revision);
    for (const auto &target : activationTargetSelection)
        *choice->add_targets() = target;
    host->sendRuledCommandExpectingAck(command, [](bool) {});
}

QString RuledClientState::pendingChoiceOptionsText() const
{
    if (!pendingChoice.has_value()) {
        return {};
    }
    if (pendingChoice->kind != ChoiceKind::TriggerMode || pendingChoice->triggerMaxModes <= 1) {
        return pendingChoice->promptText;
    }
    return tr("%1\nModes chosen: %2 (%3–%4).")
        .arg(pendingChoice->promptText)
        .arg(pendingChoice->pickedTriggerModes.size())
        .arg(pendingChoice->triggerMinModes)
        .arg(pendingChoice->triggerMaxModes);
}

void RuledClientState::submitPendingChoiceOption(int optionIndex)
{
    if (!hasPendingChoiceOptions()) {
        return;
    }
    const quint64 capturedPromptId = pendingChoice->resolutionPromptId;
    if (pendingChoice->kind != ChoiceKind::TriggerMode && !isCurrentResolutionPrompt(capturedPromptId))
        return;
    const auto it =
        std::find_if(pendingChoice->choiceOptions.cbegin(), pendingChoice->choiceOptions.cend(),
                     [optionIndex](const RuledChoiceOption &option) { return option.index == optionIndex; });
    if (it == pendingChoice->choiceOptions.cend() || !it->enabled) {
        return;
    }
    if (pendingChoice->kind == ChoiceKind::TriggerMode) {
        if (it->needsTarget) {
            pendingChoice->kind = ChoiceKind::TriggerTarget;
            pendingChoice->selectedTriggerMode = optionIndex;
            const auto targets = it->targets;
            pendingChoice->triggerTargets = targets;
            pendingChoice->selectedTriggerTargetsByGroup.clear();
            pendingChoice->selectedTriggerTargetsByGroup.resize(
                std::max(1, static_cast<int>(targets.groups.size())));
            pendingChoice->activeTriggerTargetGroupPosition = 0;
            validTargetsByAbility.insert(
                abilityTargetKey(lastTriggerSourceOid, static_cast<int>(lastTriggerAbilityIndex)), targets);
            emit combatStateChanged();
            emit triggerTargetSelectionChanged();
            return;
        }
        if (optionIndex == TriggerModesDone) {
            continueTriggerModeChoice(true);
            return;
        }
        ruled::v1::SelectedSpellMode mode;
        mode.set_mode_index(static_cast<quint32>(optionIndex));
        pendingChoice->pickedTriggerModes.append(mode);
        continueTriggerModeChoice(false);
        return;
    }

    if (pendingChoice->kind == ChoiceKind::SpecialCast) {
        if (optionIndex != 0) {
            // Local targeting/payment can be cancelled without declining the engine offer.
            const int candidateIndex = optionIndex - 1;
            if (candidateIndex < 0 || candidateIndex >= pendingChoice->candidateOids.size())
                return;
            emit specialCastRequested(pendingChoice->candidateOids.at(candidateIndex), capturedPromptId);
            return;
        }
        const RuledPendingChoice restore = *pendingChoice;
        const quint64 promptId = pendingChoice->resolutionPromptId;
        clearPendingChoiceOfKind(ChoiceKind::SpecialCast);
        ruled::v1::RuledCommand command;
        auto *submission = command.mutable_submit_resolution_choice();
        submission->set_decision(ruled::v1::RESOLUTION_CHOICE_DECISION_DECLINE);
        if (!stampCurrentResolutionPrompt(submission, promptId))
            return;
        const auto submittedRevision = pendingChoiceRevision;
        host->sendRuledCommandExpectingAck(
            command, [self = QPointer<RuledClientState>(this), restore, submittedRevision](bool accepted) {
                if (self && !accepted && self->pendingChoiceRevision == submittedRevision &&
                    !self->pendingChoice.has_value()) {
                    self->setPendingChoice(restore);
                    emit self->combatStateChanged();
                }
            });
        return;
    }

    if (pendingChoice->kind == ChoiceKind::ReplacementOption) {
        const RuledPendingChoice restore = *pendingChoice;
        const quint64 promptId = pendingChoice->resolutionPromptId;
        clearPendingChoiceOfKind(ChoiceKind::ReplacementOption);
        ruled::v1::RuledCommand command;
        auto *submission = command.mutable_submit_resolution_choice();
        submission->add_chosen_object_ids(static_cast<quint32>(optionIndex));
        if (!stampCurrentResolutionPrompt(submission, promptId))
            return;
        const auto submittedRevision = pendingChoiceRevision;
        host->sendRuledCommandExpectingAck(
            command, [self = QPointer<RuledClientState>(this), restore, submittedRevision](bool accepted) {
                if (self && !accepted && self->pendingChoiceRevision == submittedRevision && !self->pendingChoice) {
                    self->setPendingChoice(restore);
                    emit self->combatStateChanged();
                }
            });
        return;
    }

    const RuledPendingChoice restore = *pendingChoice;
    const quint64 promptId = pendingChoice->resolutionPromptId;
    clearPendingChoiceOfKind(ChoiceKind::ResolutionBranch);
    ruled::v1::RuledCommand command;
    auto *submission = command.mutable_submit_resolution_choice();
    submission->set_decision(ruled::v1::RESOLUTION_CHOICE_DECISION_SELECT_BRANCH);
    submission->set_selected_branch_index(static_cast<quint32>(optionIndex));
    if (!stampCurrentResolutionPrompt(submission, promptId))
        return;
    const auto submittedRevision = pendingChoiceRevision;
    host->sendRuledCommandExpectingAck(command, [self = QPointer<RuledClientState>(this), restore,
                                                 submittedRevision](bool accepted) {
        if (self && !accepted && self->pendingChoiceRevision == submittedRevision && !self->pendingChoice.has_value()) {
            self->setPendingChoice(restore);
            emit self->combatStateChanged();
        }
    });
}

std::optional<RuledTargetGroupData> RuledClientState::pendingTriggerTargetGroupData() const
{
    if (!hasPendingTriggerTarget()) {
        return std::nullopt;
    }
    if (!pendingChoice->triggerTargets.groups.isEmpty()) {
        const int position = pendingChoice->activeTriggerTargetGroupPosition;
        return position >= 0 && position < pendingChoice->triggerTargets.groups.size()
                   ? std::optional<RuledTargetGroupData>{pendingChoice->triggerTargets.groups.at(position)}
                   : std::nullopt;
    }
    const quint64 key = abilityTargetKey(lastTriggerSourceOid, static_cast<int>(lastTriggerAbilityIndex));
    const auto published = validTargetsByAbility.constFind(key);
    if (published != validTargetsByAbility.constEnd()) {
        if (!published->groups.isEmpty()) {
            const int position = pendingChoice->activeTriggerTargetGroupPosition;
            return position >= 0 && position < published->groups.size()
                       ? std::optional<RuledTargetGroupData>{published->groups.at(position)}
                       : std::nullopt;
        }
        return static_cast<const RuledTargetGroupData &>(*published);
    }
    return static_cast<const RuledTargetGroupData &>(pendingChoice->triggerTargets);
}

bool RuledClientState::isPendingTriggerTargetCandidate(ruled::v1::TargetRefKind kind,
                                                       quint32 oid,
                                                       int targetPlayerId) const
{
    if (!hasPendingTriggerTarget() || pendingChoice->selectedTriggerTargetsByGroup.isEmpty()) {
        return false;
    }
    const auto group = pendingTriggerTargetGroupData();
    if (!group.has_value()) {
        return false;
    }
    bool candidate = false;
    switch (kind) {
        case ruled::v1::TARGET_REF_KIND_PERMANENT:
            candidate = group->validPermanentIds.contains(oid);
            break;
        case ruled::v1::TARGET_REF_KIND_STACK:
            candidate = group->validStackIds.contains(oid);
            break;
        case ruled::v1::TARGET_REF_KIND_GRAVEYARD:
            candidate = group->validGraveyardIds.contains(oid);
            break;
        case ruled::v1::TARGET_REF_KIND_EXILE:
            candidate = group->validExileIds.contains(oid);
            break;
        case ruled::v1::TARGET_REF_KIND_PLAYER:
            candidate = group->validPlayerIds.contains(static_cast<quint32>(targetPlayerId));
            break;
        default:
            break;
    }
    if (!candidate) {
        return false;
    }

    QVector<ruled::v1::TargetRef> allSelected;
    for (const auto &targets : pendingChoice->selectedTriggerTargetsByGroup) {
        allSelected += targets;
    }
    if (!ruledTargetSelectionCompatible(*group, kind, oid, allSelected)) {
        return false;
    }

    const auto &selected =
        pendingChoice->selectedTriggerTargetsByGroup.at(pendingChoice->activeTriggerTargetGroupPosition);
    const auto existing = std::find_if(selected.cbegin(), selected.cend(),
                                       [oid](const ruled::v1::TargetRef &target) { return target.object_id() == oid; });
    if (existing != selected.cend()) {
        return true;
    }
    if (selected.size() >= group->maxTargets) {
        return false;
    }
    for (const int otherGroup : group->distinctFromGroupIndices) {
        if (otherGroup < 0 || otherGroup >= pendingChoice->selectedTriggerTargetsByGroup.size()) {
            continue;
        }
        const auto &other = pendingChoice->selectedTriggerTargetsByGroup.at(otherGroup);
        if (std::any_of(other.cbegin(), other.cend(),
                        [oid](const ruled::v1::TargetRef &target) { return target.object_id() == oid; })) {
            return false;
        }
    }

    return true;
}

bool RuledClientState::stagePendingTriggerTarget(ruled::v1::TargetRefKind kind, quint32 oid, int targetPlayerId)
{
    if (!isPendingTriggerTargetCandidate(kind, oid, targetPlayerId)) {
        return false;
    }
    const auto group = pendingTriggerTargetGroupData();
    auto &selected = pendingChoice->selectedTriggerTargetsByGroup[pendingChoice->activeTriggerTargetGroupPosition];
    const auto existing = std::find_if(selected.cbegin(), selected.cend(),
                                       [oid](const ruled::v1::TargetRef &target) { return target.object_id() == oid; });
    if (existing != selected.cend()) {
        selected.erase(existing);
        emit combatStateChanged();
        emit triggerTargetSelectionChanged();
        return true;
    }
    ruled::v1::TargetRef target;
    target.set_object_id(oid);
    target.set_group_index(static_cast<quint32>(group->groupIndex));
    target.set_kind(kind);
    selected.append(target);
    emit combatStateChanged();
    emit triggerTargetSelectionChanged();
    if (group->minTargets == 1 && group->maxTargets == 1) {
        confirmPendingTriggerTargets();
    }
    return true;
}

void RuledClientState::confirmPendingTriggerTargets()
{
    if (!hasPendingTriggerTarget() || pendingChoice->selectedTriggerTargetsByGroup.isEmpty()) {
        return;
    }
    const auto group = pendingTriggerTargetGroupData();
    if (!group.has_value()) {
        return;
    }
    const auto &selected =
        pendingChoice->selectedTriggerTargetsByGroup.at(pendingChoice->activeTriggerTargetGroupPosition);
    if (selected.size() < group->minTargets || selected.size() > group->maxTargets) {
        return;
    }
    if (pendingChoice->activeTriggerTargetGroupPosition + 1 < pendingChoice->selectedTriggerTargetsByGroup.size()) {
        ++pendingChoice->activeTriggerTargetGroupPosition;
        emit combatStateChanged();
        emit triggerTargetSelectionChanged();
        return;
    }
    if (pendingChoice->triggerTargets.counterAllocation) {
        if (pendingTriggerCounterDivision()) {
            emit triggerCounterDivisionRequested();
            return;
        }
        const auto &allocation = *pendingChoice->triggerTargets.counterAllocation;
        if (!allocation.valid) {
            return;
        }
        // One creature gets every counter; no creatures get none.
        const bool any = !pendingChoice->selectedTriggerTargetsByGroup.value(allocation.groupIndex).isEmpty();
        sendPendingTriggerTargets(any ? QVector<int>{allocation.fixedTotal} : QVector<int>{});
        return;
    }
    sendPendingTriggerTargets({});
}

std::optional<RuledClientState::TriggerCounterDivision> RuledClientState::pendingTriggerCounterDivision() const
{
    if (!hasPendingTriggerTarget()) {
        return std::nullopt;
    }
    const auto &allocation = pendingChoice->triggerTargets.counterAllocation;
    if (!allocation || !allocation->valid) {
        return std::nullopt;
    }
    const auto targets = pendingChoice->selectedTriggerTargetsByGroup.value(allocation->groupIndex);
    if (targets.size() < 2 || targets.size() > allocation->fixedTotal) {
        return std::nullopt;
    }
    TriggerCounterDivision division;
    division.total = allocation->fixedTotal;
    division.choiceRevision = pendingChoiceRevision;
    for (const auto &target : targets) {
        division.targetOids.append(target.object_id());
    }
    return division;
}

bool RuledClientState::submitPendingTriggerCounterDivision(const TriggerCounterDivision &captured,
                                                           const QVector<int> &amounts)
{
    const auto current = pendingTriggerCounterDivision();
    if (!current || !(*current == captured) || amounts.size() != captured.targetOids.size() ||
        std::any_of(amounts.cbegin(), amounts.cend(), [](int amount) { return amount <= 0; }) ||
        std::accumulate(amounts.cbegin(), amounts.cend(), qint64{0}) != captured.total) {
        return false;
    }
    sendPendingTriggerTargets(amounts);
    return true;
}

void RuledClientState::sendPendingTriggerTargets(const QVector<int> &counterAmounts)
{
    const RuledTargetGroupData *counterGroup = nullptr;
    if (const auto &allocation = pendingChoice->triggerTargets.counterAllocation; allocation && allocation->valid) {
        counterGroup = &pendingChoice->triggerTargets.groups.at(allocation->groupIndex);
    }
    int counterIndex = 0;
    ruled::v1::RuledCommand command;
    auto *choice = command.mutable_choose_trigger_target();
    ruled::v1::SelectedSpellMode *mode = nullptr;
    if (pendingChoice->selectedTriggerMode >= 0) {
        mode = choice->add_selected_modes();
        mode->set_mode_index(static_cast<quint32>(pendingChoice->selectedTriggerMode));
    }
    for (const auto &targets : pendingChoice->selectedTriggerTargetsByGroup) {
        for (const auto &target : targets) {
            auto *submitted = mode ? mode->add_targets() : choice->add_targets();
            *submitted = target;
            if (counterGroup && target.group_index() == static_cast<quint32>(counterGroup->groupIndex)) {
                submitted->set_counter_amount(static_cast<quint32>(counterAmounts.value(counterIndex++)));
                submitted->set_expected_zone_change_generation(
                    counterGroup->validPermanentGenerations.value(target.object_id()));
            }
        }
    }
    if (mode && pendingChoice->triggerMaxModes > 1) {
        pendingChoice->pickedTriggerModes.append(*mode);
        continueTriggerModeChoice(false);
        return;
    }
    host->sendRuledCommandExpectingAck(command, [this](bool) {
        emit combatStateChanged();
        emit triggerTargetSelectionChanged();
    });
}

void RuledClientState::continueTriggerModeChoice(bool finished)
{
    auto &choice = *pendingChoice;
    QVector<RuledChoiceOption> open;
    for (const auto &option : std::as_const(choice.triggerModeOffer)) {
        const bool picked = std::any_of(choice.pickedTriggerModes.cbegin(), choice.pickedTriggerModes.cend(),
                                        [&option](const auto &mode) {
                                            return static_cast<int>(mode.mode_index()) == option.index;
                                        });
        if (!picked) {
            open.append(option);
        }
    }
    const int picked = static_cast<int>(choice.pickedTriggerModes.size());
    const bool canPickMore =
        picked < choice.triggerMaxModes &&
        std::any_of(open.cbegin(), open.cend(), [](const RuledChoiceOption &option) { return option.enabled; });
    if (finished || !canPickMore) {
        sendPickedTriggerModes();
        return;
    }
    if (picked >= choice.triggerMinModes) {
        open.append({TriggerModesDone, tr("Done choosing modes"), true});
    }
    choice.kind = ChoiceKind::TriggerMode;
    choice.selectedTriggerMode = -1;
    choice.choiceOptions = open;
    choice.triggerTargets = {};
    choice.selectedTriggerTargetsByGroup.clear();
    choice.activeTriggerTargetGroupPosition = 0;
    validTargetsByAbility.remove(abilityTargetKey(lastTriggerSourceOid, static_cast<int>(lastTriggerAbilityIndex)));
    emit combatStateChanged();
    emit triggerTargetSelectionChanged();
}

void RuledClientState::sendPickedTriggerModes()
{
    ruled::v1::RuledCommand command;
    auto *submission = command.mutable_choose_trigger_target();
    for (const auto &mode : std::as_const(pendingChoice->pickedTriggerModes)) {
        *submission->add_selected_modes() = mode;
    }
    // A rejected choice starts over from the engine's offer.
    RuledPendingChoice restore = *pendingChoice;
    restore.kind = ChoiceKind::TriggerMode;
    restore.selectedTriggerMode = -1;
    restore.pickedTriggerModes.clear();
    restore.triggerTargets = {};
    restore.selectedTriggerTargetsByGroup.clear();
    restore.activeTriggerTargetGroupPosition = 0;
    restore.choiceOptions = restore.triggerModeOffer;
    if (restore.triggerMinModes == 0) {
        restore.choiceOptions.append({TriggerModesDone, tr("Choose no mode"), true});
    }
    clearPendingChoiceOfKind(pendingChoice->kind);
    const auto submittedRevision = pendingChoiceRevision;
    host->sendRuledCommandExpectingAck(
        command, [self = QPointer<RuledClientState>(this), restore, submittedRevision](bool accepted) {
            if (self && !accepted && self->pendingChoiceRevision == submittedRevision &&
                !self->pendingChoice.has_value()) {
                self->setPendingChoice(restore);
                emit self->combatStateChanged();
            }
        });
}

bool RuledClientState::isPendingTriggerTargetSelected(quint32 oid) const
{
    if (!hasPendingTriggerTarget()) {
        return false;
    }
    for (const auto &group : pendingChoice->selectedTriggerTargetsByGroup) {
        if (std::any_of(group.cbegin(), group.cend(),
                        [oid](const ruled::v1::TargetRef &target) { return target.object_id() == oid; })) {
            return true;
        }
    }
    return false;
}

int RuledClientState::pendingTriggerSelectedCount() const
{
    if (!hasPendingTriggerTarget() || pendingChoice->selectedTriggerTargetsByGroup.isEmpty()) {
        return 0;
    }
    return pendingChoice->selectedTriggerTargetsByGroup.at(pendingChoice->activeTriggerTargetGroupPosition).size();
}

int RuledClientState::pendingTriggerMinTargets() const
{
    const auto group = pendingTriggerTargetGroupData();
    return group.has_value() ? group->minTargets : 0;
}

int RuledClientState::pendingTriggerMaxTargets() const
{
    const auto group = pendingTriggerTargetGroupData();
    return group.has_value() ? group->maxTargets : -1;
}

QString RuledClientState::pendingTriggerTargetPrompt() const
{
    const auto group = pendingTriggerTargetGroupData();
    if (!group.has_value()) {
        return pendingTriggerText();
    }
    int groupCount = pendingChoice->triggerTargets.groups.size();
    if (groupCount == 0) {
        const quint64 key = abilityTargetKey(lastTriggerSourceOid, static_cast<int>(lastTriggerAbilityIndex));
        const auto published = validTargetsByAbility.constFind(key);
        if (published != validTargetsByAbility.constEnd()) {
            groupCount = published->groups.size();
        }
    }
    return formatRuledTargetPrompt(pendingTriggerText(), *group, pendingChoice->activeTriggerTargetGroupPosition,
                                   groupCount);
}

QString RuledClientState::pendingTriggerTargetDisplayText() const
{
    const QString prompt = pendingTriggerTargetPrompt();
    const int minimum = pendingTriggerMinTargets();
    const int maximum = pendingTriggerMaxTargets();
    if (minimum == 1 && maximum == 1) {
        return prompt;
    }
    if (maximum == std::numeric_limits<int>::max()) {
        return QCoreApplication::translate("RuledTargetPrompt", "%1\nSelected: %2.")
            .arg(prompt)
            .arg(pendingTriggerSelectedCount());
    }
    return QCoreApplication::translate("RuledTargetPrompt", "%1\nSelected: %2 (%3–%4).")
        .arg(prompt)
        .arg(pendingTriggerSelectedCount())
        .arg(minimum)
        .arg(maximum);
}

// ---------------------------------------------------------------------------------------
// Tier-3 resolution pick
// ---------------------------------------------------------------------------------------

bool RuledClientState::isResolutionHandPickCardSelectable(int serverCardId) const
{
    if (!isResolutionHandPickActive()) {
        return false;
    }
    if (!pendingChoice->serverCardIdToOid.contains(serverCardId)) {
        return false;
    }
    // Already selected: always show its highlight/number.
    if (pendingChoice->selectedServerCardIds.contains(serverCardId)) {
        return true;
    }
    if (pendingChoice->hasSelectableRestriction && !pendingChoice->selectableServerCardIds.contains(serverCardId)) {
        return false;
    }
    // When unique-names is on, exclude candidates whose name is already taken by a
    // different selected card — they lose the faint outline and become unclickable.
    if (pendingChoice->uniqueNames) {
        const QString &name = pendingChoice->serverCardIdToName.value(serverCardId);
        for (int selId : pendingChoice->selectedServerCardIds) {
            if (pendingChoice->serverCardIdToName.value(selId) == name) {
                return false;
            }
        }
    }
    QList<int> proposed = pendingChoice->selectedServerCardIds;
    proposed.append(serverCardId);
    if (!resolutionPickSelectionAdmitsSlots(proposed) || !resolutionPickSelectionAdmitsAlternatives(proposed, false)) {
        return false;
    }
    return true;
}

bool RuledClientState::resolutionPickSelectionAdmitsSlots(const QList<int> &selectedServerCardIds) const
{
    if (!isResolutionHandPickActive() || pendingChoice->selectionSlotServerCardIds.isEmpty()) {
        return true;
    }
    if (selectedServerCardIds.size() > pendingChoice->selectionSlotServerCardIds.size()) {
        return false;
    }

    QVector<bool> occupied(pendingChoice->selectionSlotServerCardIds.size(), false);
    const auto assign = [&](const auto &self, int selectedIndex) -> bool {
        if (selectedIndex == selectedServerCardIds.size()) {
            return true;
        }
        const int serverCardId = selectedServerCardIds.at(selectedIndex);
        for (int slotIndex = 0; slotIndex < pendingChoice->selectionSlotServerCardIds.size(); ++slotIndex) {
            if (!occupied.at(slotIndex) &&
                pendingChoice->selectionSlotServerCardIds.at(slotIndex).contains(serverCardId)) {
                occupied[slotIndex] = true;
                if (self(self, selectedIndex + 1)) {
                    return true;
                }
                occupied[slotIndex] = false;
            }
        }
        return false;
    };
    return assign(assign, 0);
}

int RuledClientState::resolutionHandPickClickOrderFor(int serverCardId) const
{
    if (!isResolutionHandPickActive()) {
        return 0;
    }
    const int pos = pendingChoice->selectedServerCardIds.indexOf(serverCardId);
    return pos + 1;
}

QVector<int> RuledClientState::resolutionHandPickCandidateServerCardIds() const
{
    if (!isResolutionHandPickActive()) {
        return {};
    }
    const QList<int> keys = pendingChoice->serverCardIdToOid.keys();
    return QVector<int>(keys.begin(), keys.end());
}

void RuledClientState::toggleResolutionHandPickCard(int serverCardId)
{
    if (!isResolutionHandPickActive()) {
        return;
    }
    const int pos = pendingChoice->selectedServerCardIds.indexOf(serverCardId);
    if (pos >= 0) {
        pendingChoice->selectedServerCardIds.removeAt(pos);
    } else if (pendingChoice->selectedServerCardIds.size() < pendingChoice->max) {
        if (!isResolutionHandPickCardSelectable(serverCardId)) {
            return;
        }
        if (pendingChoice->uniqueNames) {
            const QString clickedName = pendingChoice->serverCardIdToName.value(serverCardId);
            bool nameTaken = false;
            for (int selId : pendingChoice->selectedServerCardIds) {
                if (pendingChoice->serverCardIdToName.value(selId) == clickedName) {
                    nameTaken = true;
                    break;
                }
            }
            if (nameTaken) {
                return;
            }
        }
        pendingChoice->selectedServerCardIds.append(serverCardId);
    }
    emit resolutionHandPickUiChanged(pendingChoice->min, pendingChoice->selectedServerCardIds.size());
    emit combatStateChanged();
}

namespace
{
qint64 resolutionPickTotal(const RuledClientState::RuledPendingChoice &choice)
{
    qint64 total = 0;
    for (const int id : choice.selectedServerCardIds)
        total += choice.contributionByServerCardId.value(id);
    return total;
}
} // namespace

QString RuledClientState::resolutionHandPickPromptText() const
{
    const QString prompt = pendingChoicePromptText(ChoiceKind::ResolutionPick);
    if (!isResolutionHandPickActive() || pendingChoice->aggregateMinimum <= 0) {
        return prompt;
    }
    return tr("%1\nTotal mana value: %2 / %3")
        .arg(prompt)
        .arg(resolutionPickTotal(*pendingChoice))
        .arg(pendingChoice->aggregateMinimum);
}

bool RuledClientState::resolutionHandPickConfirmable() const
{
    if (!isResolutionHandPickActive()) {
        return false;
    }
    const int n = pendingChoice->selectedServerCardIds.size();
    if (n < pendingChoice->min || n > pendingChoice->max) {
        return false;
    }
    if (!resolutionPickSelectionAdmitsSlots(pendingChoice->selectedServerCardIds)) {
        return false;
    }
    if (n > 0 && resolutionPickTotal(*pendingChoice) < pendingChoice->aggregateMinimum) {
        return false;
    }
    return resolutionPickSelectionAdmitsAlternatives(pendingChoice->selectedServerCardIds, true);
}

bool RuledClientState::resolutionPickSelectionAdmitsAlternatives(const QList<int> &selectedServerCardIds,
                                                               bool complete) const
{
    const int n = selectedServerCardIds.size();
    if (pendingChoice->selectionAlternativeCounts.isEmpty() || (n == 0 && pendingChoice->min == 0)) {
        return true;
    }
    for (int i = 0; i < pendingChoice->selectionAlternativeCounts.size(); ++i) {
        if ((complete ? n == pendingChoice->selectionAlternativeCounts.at(i)
                      : n <= pendingChoice->selectionAlternativeCounts.at(i)) &&
            std::all_of(selectedServerCardIds.cbegin(), selectedServerCardIds.cend(),
                        [&](int id) { return pendingChoice->selectionAlternativeServerCardIds.at(i).contains(id); })) {
            return true;
        }
    }
    return false;
}

void RuledClientState::submitResolutionHandPick()
{
    if (!resolutionHandPickConfirmable()) {
        return;
    }
    const quint64 promptId = pendingChoice->resolutionPromptId;
    if (!isCurrentResolutionPrompt(promptId))
        return;
    const int n = pendingChoice->selectedServerCardIds.size();
    QVector<quint32> chosen;
    chosen.reserve(n);
    for (int scid : pendingChoice->selectedServerCardIds) {
        const quint32 oid = pendingChoice->serverCardIdToOid.value(scid, 0);
        if (oid != 0) {
            chosen.append(oid);
        }
    }
    if (pendingChoice->reverseSelectionOrder) {
        std::reverse(chosen.begin(), chosen.end());
    }
    const RuledPendingChoice restore = *pendingChoice;
    clearPendingChoice();
    emit resolutionHandPickUiChanged(-1, -1);
    emit resolutionPaymentUiChanged(false);
    emit combatStateChanged();
    ruled::v1::RuledCommand command;
    auto *submission = command.mutable_submit_resolution_choice();
    if (!stampCurrentResolutionPrompt(submission, promptId))
        return;
    for (const quint32 oid : chosen)
        submission->add_chosen_object_ids(oid);
    // An empty selection is a valid decline for optional engine-authored card cohorts.
    // Keep the empty submission explicit for an optional engine-authored cohort.
    const auto submittedRevision = pendingChoiceRevision;
    host->sendRuledCommandExpectingAck(command, [self = QPointer<RuledClientState>(this), restore,
                                                 submittedRevision](bool accepted) {
        if (!self || accepted || self->pendingChoiceRevision != submittedRevision || self->pendingChoice.has_value())
            return;
        self->setPendingChoice(restore);
        emit self->resolutionHandPickUiChanged(restore.min, restore.selectedServerCardIds.size());
        emit self->resolutionPaymentUiChanged(false);
        emit self->combatStateChanged();
    });
}

// ---------------------------------------------------------------------------------------
// Simultaneous trigger ordering (CR 603.3b)
// ---------------------------------------------------------------------------------------

void RuledClientState::pickTriggerOrderCard(int serverCardId)
{
    if (!isTriggerOrderPickCard(serverCardId)) {
        return;
    }
    submitTriggerOrder(pendingChoice->orderCardIdToOid.value(serverCardId));
}

void RuledClientState::submitTriggerOrder(quint32 triggerOid)
{
    if (!hasPendingTriggerOrder()) {
        return;
    }
    ruled::v1::RuledCommand cmd;
    cmd.mutable_submit_trigger_order()->set_trigger_object_id(triggerOid);
    // The choice is cleared so a second click during the round trip sends nothing the engine is
    // about to refuse — but deliberately *without* announcing a UI change. The popup stays up,
    // showing the old cards for the moment it takes the reply to arrive, and the batch's single
    // triggerOrderUiChanged then either refreshes it with what remains or closes it.
    clearPendingChoice();
    host->sendRuledCommand(cmd);
}

// ---------------------------------------------------------------------------------------
// Turn / phase roles
// ---------------------------------------------------------------------------------------

bool RuledClientState::localPlayerIsActive() const
{
    const int localId = host->localPlayerId();
    if (localId < 0 || currentActivePlayerId < 0) {
        return false;
    }
    if (currentCombatPhase == RuledCombatPhase::DeclareAttackers) {
        return localId == currentActivePlayerId && !attackersSubmittedThisStep;
    }
    return localId == currentActivePlayerId;
}

bool RuledClientState::localPlayerIsDefender() const
{
    const int localId = host->localPlayerId();
    if (localId < 0 || currentActivePlayerId < 0 || currentCombatPhase != RuledCombatPhase::DeclareBlockers ||
        localId != currentPriorityPlayerId || blockersSubmittedThisStep) {
        return false;
    }
    return std::any_of(currentAttackAssignments.cbegin(), currentAttackAssignments.cend(),
                       [localId](const auto &a) { return static_cast<int>(a.defending_player_id()) == localId; });
}

bool RuledClientState::combatDeclarationSatisfied() const
{
    // Count the engine-authored requirement pool and caps over exact staged defender edges.
    if (currentCombatPhase == RuledCombatPhase::DeclareAttackers) {
        quint32 satisfied = 0;
        for (const quint32 oid : pendingAttackerOids) {
            if (!selectableAttackerOids.contains(oid) || !pendingAttackAssignments.contains(oid)) {
                return false;
            }
            const auto &assignment = pendingAttackAssignments[oid];
            const auto candidates = legalAttackAssignmentsByAttacker.value(oid);
            // The band is this declaration's own grouping, not part of the published edge.
            auto edge = assignment;
            edge.clear_band();
            const auto staged = edge.SerializeAsString();
            if (std::none_of(candidates.cbegin(), candidates.cend(),
                             [&staged](const auto &candidate) { return candidate.SerializeAsString() == staged; })) {
                return false;
            }
            satisfied += attackRequirementOids.contains(oid) ? 1 : 0;
        }
        if (satisfied < minimumAttackRequirementCount) {
            return false;
        }
        for (const auto &limit : attackDeclarationLimits) {
            quint32 count = 0;
            for (const quint32 oid : pendingAttackerOids) {
                const auto &assignment = pendingAttackAssignments[oid];
                if (!limit.has_attacked_player_id() ||
                    (assignment.defender().kind() == ruled::v1::TARGET_REF_KIND_PLAYER &&
                     static_cast<int>(assignment.defender().object_id()) == limit.attacked_player_id())) {
                    ++count;
                }
            }
            if (count > limit.maximum_attackers()) {
                return false;
            }
        }
        return true;
    }
    // CR 509.1c: every must-block creature must be staged as a blocker of some attacker. The engine
    // still validates the specific pairing (evasion); here we only require it be blocking something.
    if (currentCombatPhase == RuledCombatPhase::DeclareBlockers) {
        for (const quint32 oid : requiredBlockerOids) {
            if (!pendingBlocks.contains(oid) && !committedBlocks.contains(oid)) {
                return false;
            }
        }
        return true;
    }
    return true;
}

QString RuledClientState::attackDeclarationExplanation(const std::function<QString(int)> &playerName) const
{
    QStringList explanations;
    if (minimumAttackRequirementCount) {
        explanations.append(tr("Attack with at least %1 creatures required to attack.").arg(minimumAttackRequirementCount));
    }
    for (const auto &limit : attackDeclarationLimits) {
        explanations.append(limit.has_attacked_player_id()
            ? tr("At most %1 creatures may attack %2.").arg(limit.maximum_attackers()).arg(
                playerName ? playerName(limit.attacked_player_id()) : tr("that player"))
            : tr("At most %1 creatures may attack.").arg(limit.maximum_attackers()));
    }
    return explanations.join(QLatin1Char(' '));
}

// ---------------------------------------------------------------------------------------
// Combat staging
// ---------------------------------------------------------------------------------------

void RuledClientState::togglePendingAttacker(quint32 engineOid)
{
    if (engineOid == 0) {
        return;
    }
    if (pendingAttackerOids.contains(engineOid)) {
        pendingAttackerOids.remove(engineOid);
        pendingAttackAssignments.remove(engineOid);
        if (attackerAwaitingDefenderOid == engineOid) {
            attackerAwaitingDefenderOid = 0;
        }
        dissolveLoneBands();
    } else if (selectableAttackerOids.contains(engineOid)) {
        pendingAttackerOids.insert(engineOid);
        const auto candidates = legalAttackAssignmentsByAttacker.value(engineOid);
        if (candidates.size() == 1) {
            pendingAttackAssignments.insert(engineOid, candidates.constFirst());
        } else if (!candidates.isEmpty()) {
            attackerAwaitingDefenderOid = engineOid;
            emitLocalLog(tr("Choose what this creature attacks."));
        }
    } else {
        return;
    }
    syncAttackersPreviewToServer();
    emit combatStateChanged();
}

void RuledClientState::clearPendingAttackers()
{
    if (pendingAttackerOids.isEmpty()) {
        return;
    }
    pendingAttackerOids.clear();
    pendingAttackAssignments.clear();
    attackerAwaitingDefenderOid = 0;
    bandBeingFormed = 0;
    syncAttackersPreviewToServer();
    emit combatStateChanged();
}

bool RuledClientState::canFormBand() const
{
    return currentCombatPhase == RuledCombatPhase::DeclareAttackers && localPlayerIsActive() &&
           pendingAttackAssignments.size() > 1 && attackerAwaitingDefenderOid == 0 &&
           std::any_of(bandingAttackerOids.cbegin(), bandingAttackerOids.cend(),
                       [this](quint32 oid) { return pendingAttackAssignments.contains(oid); });
}

void RuledClientState::toggleBandForming()
{
    if (bandBeingFormed != 0) {
        bandBeingFormed = 0;
        dissolveLoneBands();
        syncAttackersPreviewToServer();
    } else if (canFormBand()) {
        for (const auto &assignment : std::as_const(pendingAttackAssignments)) {
            bandBeingFormed = qMax(bandBeingFormed, static_cast<quint32>(assignment.band()));
        }
        ++bandBeingFormed;
    }
    emit combatStateChanged();
}

void RuledClientState::toggleBandMember(quint32 engineOid)
{
    const auto member = pendingAttackAssignments.find(engineOid);
    if (bandBeingFormed == 0 || member == pendingAttackAssignments.end()) {
        return;
    }
    if (member->band() == bandBeingFormed) {
        member->clear_band();
    } else {
        // CR 702.22c-d: one creature without banding at most, and a single defender.
        int withoutBanding = bandingAttackerOids.contains(engineOid) ? 0 : 1;
        for (auto it = pendingAttackAssignments.cbegin(); it != pendingAttackAssignments.cend(); ++it) {
            if (it->band() != bandBeingFormed) {
                continue;
            }
            if (it->defender().SerializeAsString() != member->defender().SerializeAsString()) {
                emitLocalLog(tr("Creatures in a band must attack the same player or permanent."));
                return;
            }
            withoutBanding += bandingAttackerOids.contains(it.key()) ? 0 : 1;
        }
        if (withoutBanding > 1) {
            emitLocalLog(tr("A band can have only one creature without banding."));
            return;
        }
        member->set_band(bandBeingFormed);
        dissolveLoneBands();
    }
    syncAttackersPreviewToServer();
    emit combatStateChanged();
}

void RuledClientState::dissolveLoneBands()
{
    QHash<quint32, int> sizes;
    for (const auto &assignment : std::as_const(pendingAttackAssignments)) {
        ++sizes[assignment.band()];
    }
    for (auto &assignment : pendingAttackAssignments) {
        if (assignment.band() != bandBeingFormed && sizes.value(assignment.band()) < 2) {
            assignment.clear_band();
        }
    }
}

quint32 RuledClientState::bandNumberForAttacker(quint32 engineOid) const
{
    for (const auto *assignments :
         {&pendingAttackAssignments, &remoteAttackPreviewAssignments, &currentAttackAssignments}) {
        const auto it = assignments->constFind(engineOid);
        if (it == assignments->cend()) {
            continue;
        }
        const quint32 band = it->band();
        // CR 702.22f: a creature whose last band mate left combat is in no band.
        const auto members = std::count_if(assignments->cbegin(), assignments->cend(),
                                           [band](const auto &assignment) { return assignment.band() == band; });
        return members > 1 || (band != 0 && band == bandBeingFormed) ? band : 0;
    }
    return 0;
}

bool RuledClientState::isLegalAttackPlayerDefender(int playerId) const
{
    if (hasPendingChoiceOfKind(ChoiceKind::AttackingTokenDefender)) {
        return std::any_of(pendingChoice->combatDefenderOptions.cbegin(), pendingChoice->combatDefenderOptions.cend(),
                           [playerId](const auto &option) {
                               return option.has_defender() &&
                                      option.defender().kind() == ruled::v1::TARGET_REF_KIND_PLAYER &&
                                      static_cast<int>(option.defender().object_id()) == playerId;
                           });
    }
    if (attackerAwaitingDefenderOid == 0) {
        return false;
    }
    const auto candidates = legalAttackAssignmentsByAttacker.value(attackerAwaitingDefenderOid);
    return std::any_of(candidates.cbegin(), candidates.cend(), [playerId](const auto &assignment) {
        return assignment.has_defender() && assignment.defender().kind() == ruled::v1::TARGET_REF_KIND_PLAYER &&
               static_cast<int>(assignment.defender().object_id()) == playerId;
    });
}

bool RuledClientState::isLegalAttackPermanentDefender(quint32 engineOid) const
{
    if (hasPendingChoiceOfKind(ChoiceKind::AttackingTokenDefender)) {
        return std::any_of(pendingChoice->combatDefenderOptions.cbegin(), pendingChoice->combatDefenderOptions.cend(),
                           [engineOid](const auto &option) {
                               return option.has_defender() &&
                                      option.defender().kind() == ruled::v1::TARGET_REF_KIND_PERMANENT &&
                                      option.defender().object_id() == engineOid;
                           });
    }
    if (attackerAwaitingDefenderOid == 0) {
        return false;
    }
    const auto candidates = legalAttackAssignmentsByAttacker.value(attackerAwaitingDefenderOid);
    return std::any_of(candidates.cbegin(), candidates.cend(), [engineOid](const auto &assignment) {
        return assignment.has_defender() && assignment.defender().kind() == ruled::v1::TARGET_REF_KIND_PERMANENT &&
               assignment.defender().object_id() == engineOid;
    });
}

bool RuledClientState::chooseAttackPlayerDefender(int playerId)
{
    if (!isLegalAttackPlayerDefender(playerId)) {
        return false;
    }
    if (hasPendingChoiceOfKind(ChoiceKind::AttackingTokenDefender)) {
        const auto found = std::find_if(pendingChoice->combatDefenderOptions.cbegin(),
                                        pendingChoice->combatDefenderOptions.cend(), [playerId](const auto &option) {
                                            return option.has_defender() &&
                                                   option.defender().kind() == ruled::v1::TARGET_REF_KIND_PLAYER &&
                                                   static_cast<int>(option.defender().object_id()) == playerId;
                                        });
        submitAttackingTokenDefender(*found);
        return true;
    }
    const auto candidates = legalAttackAssignmentsByAttacker.value(attackerAwaitingDefenderOid);
    const auto found = std::find_if(candidates.cbegin(), candidates.cend(), [playerId](const auto &assignment) {
        return assignment.has_defender() && assignment.defender().kind() == ruled::v1::TARGET_REF_KIND_PLAYER &&
               static_cast<int>(assignment.defender().object_id()) == playerId;
    });
    pendingAttackAssignments.insert(attackerAwaitingDefenderOid, *found);
    attackerAwaitingDefenderOid = 0;
    syncAttackersPreviewToServer();
    emit combatStateChanged();
    return true;
}

bool RuledClientState::chooseAttackPermanentDefender(quint32 engineOid)
{
    if (!isLegalAttackPermanentDefender(engineOid)) {
        return false;
    }
    if (hasPendingChoiceOfKind(ChoiceKind::AttackingTokenDefender)) {
        const auto found = std::find_if(pendingChoice->combatDefenderOptions.cbegin(),
                                        pendingChoice->combatDefenderOptions.cend(), [engineOid](const auto &option) {
                                            return option.has_defender() &&
                                                   option.defender().kind() == ruled::v1::TARGET_REF_KIND_PERMANENT &&
                                                   option.defender().object_id() == engineOid;
                                        });
        submitAttackingTokenDefender(*found);
        return true;
    }
    const auto candidates = legalAttackAssignmentsByAttacker.value(attackerAwaitingDefenderOid);
    const auto found = std::find_if(candidates.cbegin(), candidates.cend(), [engineOid](const auto &assignment) {
        return assignment.has_defender() && assignment.defender().kind() == ruled::v1::TARGET_REF_KIND_PERMANENT &&
               assignment.defender().object_id() == engineOid;
    });
    pendingAttackAssignments.insert(attackerAwaitingDefenderOid, *found);
    attackerAwaitingDefenderOid = 0;
    syncAttackersPreviewToServer();
    emit combatStateChanged();
    return true;
}

void RuledClientState::submitAttackingTokenDefender(const ruled::v1::CombatDefenderOption &option)
{
    if (!hasPendingChoiceOfKind(ChoiceKind::AttackingTokenDefender)) {
        return;
    }
    const quint64 promptId = pendingChoice->resolutionPromptId;
    if (!isCurrentResolutionPrompt(promptId))
        return;
    const RuledPendingChoice restore = *pendingChoice;
    clearPendingChoiceOfKind(ChoiceKind::AttackingTokenDefender);
    emit combatStateChanged();
    ruled::v1::RuledCommand command;
    auto *submission = command.mutable_submit_resolution_choice();
    *submission->mutable_chosen_combat_defender() = option;
    if (!stampCurrentResolutionPrompt(submission, promptId))
        return;
    const auto submittedRevision = pendingChoiceRevision;
    host->sendRuledCommandExpectingAck(command, [self = QPointer<RuledClientState>(this), restore,
                                                 submittedRevision](bool accepted) {
        if (self && !accepted && self->pendingChoiceRevision == submittedRevision && !self->pendingChoice.has_value()) {
            self->setPendingChoice(restore);
            emit self->combatStateChanged();
        }
    });
}

void RuledClientState::toggleStagedBlocker(quint32 blockerOid)
{
    if (stagedBlockerOids.contains(blockerOid)) {
        stagedBlockerOids.remove(blockerOid);
    } else if (isSelectableBlocker(blockerOid)) {
        stagedBlockerOids.insert(blockerOid);
    } else {
        return;
    }
    emit combatStateChanged();
}

void RuledClientState::clearStagedBlockers()
{
    if (stagedBlockerOids.isEmpty()) {
        return;
    }
    stagedBlockerOids.clear();
    emit combatStateChanged();
}

void RuledClientState::pairStagedBlockerToAttacker(quint32 attackerOid)
{
    if (stagedBlockerOids.isEmpty() || attackerOid == 0) {
        return;
    }
    if (!currentAttackerOids.contains(attackerOid)) {
        return;
    }
    // Pairing is all-or-nothing: do not silently move only the legal subset of a multi-blocker
    // staging selection. The engine publishes this exact relation from the same predicate used by
    // DeclareBlockers, including attacker-side restrictions such as "can't be blocked."
    for (quint32 blockerOid : std::as_const(stagedBlockerOids)) {
        if (!isLegalBlockPair(blockerOid, attackerOid)) {
            return;
        }
    }
    for (quint32 blockerOid : std::as_const(stagedBlockerOids)) {
        pendingBlocks.insert(blockerOid, attackerOid);
    }
    stagedBlockerOids.clear();
    syncBlockersPreviewToServer();
    emit combatStateChanged();
}

void RuledClientState::clearPendingBlocks()
{
    if (pendingBlocks.isEmpty() && stagedBlockerOids.isEmpty() && committedBlocks.isEmpty()) {
        return;
    }
    pendingBlocks.clear();
    committedBlocks.clear();
    stagedBlockerOids.clear();
    syncBlockersPreviewToServer();
    emit combatStateChanged();
}

void RuledClientState::syncAttackersPreviewToServer()
{
    if (currentCombatPhase != RuledCombatPhase::DeclareAttackers) {
        return;
    }
    if (attackersSubmittedThisStep) {
        return;
    }
    const int localId = host->localPlayerId();
    if (localId < 0 || currentActivePlayerId < 0) {
        return;
    }
    if (localId != currentActivePlayerId) {
        return;
    }

    ruled::v1::RuledCommand ruledCommand;
    auto *preview = ruledCommand.mutable_preview_declare_attackers();
    for (const auto &assignment : std::as_const(pendingAttackAssignments)) {
        *preview->add_assignments() = assignment;
    }
    host->sendRuledCommand(ruledCommand);
}

void RuledClientState::syncBlockersPreviewToServer()
{
    if (currentCombatPhase != RuledCombatPhase::DeclareBlockers) {
        return;
    }
    if (blockersSubmittedThisStep) {
        return;
    }
    const int localId = host->localPlayerId();
    if (localId < 0 || currentActivePlayerId < 0) {
        return;
    }
    if (!localPlayerIsDefender()) {
        return;
    }

    ruled::v1::RuledCommand ruledCommand;
    auto *preview = ruledCommand.mutable_preview_declare_blockers();
    for (auto it = pendingBlocks.constBegin(); it != pendingBlocks.constEnd(); ++it) {
        auto *pair = preview->add_block_pairs();
        pair->set_blocker_id(it.key());
        pair->set_attacker_id(it.value());
    }
    host->sendRuledCommand(ruledCommand);
}

void RuledClientState::confirmAttackers()
{
    if (currentCombatPhase == RuledCombatPhase::DeclareAttackers && !combatDeclarationSatisfied()) {
        return;
    }
    bandBeingFormed = 0;
    dissolveLoneBands();
    ruled::v1::RuledCommand ruledCommand;
    auto *declare = ruledCommand.mutable_declare_attackers();
    for (const auto &assignment : std::as_const(pendingAttackAssignments)) {
        *declare->add_assignments() = assignment;
    }
    host->sendRuledCommandExpectingAck(ruledCommand, [this](bool accepted) {
        if (!accepted) {
            attackersSubmittedThisStep = false;
            emit combatStateChanged();
        }
    });
    attackersSubmittedThisStep = true;
    emit combatStateChanged();
}

void RuledClientState::finishAttackDeclarationCancellation(quint64 transactionId)
{
    if (pendingAttackDeclaration && pendingAttackDeclaration->transaction_id() != transactionId)
        return;
    pendingAttackDeclaration.reset();
    attackersSubmittedThisStep = false;
    emit combatStateChanged();
}

void RuledClientState::skipAttackers()
{
    if (currentCombatPhase == RuledCombatPhase::DeclareAttackers && minimumAttackRequirementCount != 0) {
        return;
    }
    ruled::v1::RuledCommand ruledCommand;
    ruledCommand.mutable_declare_attackers();
    host->sendRuledCommandExpectingAck(ruledCommand, [this](bool accepted) {
        if (!accepted) {
            attackersSubmittedThisStep = false;
            emit combatStateChanged();
        }
    });
    attackersSubmittedThisStep = true;
    emit combatStateChanged();
}

void RuledClientState::confirmBlockers()
{
    ruled::v1::RuledCommand ruledCommand;
    auto *declare = ruledCommand.mutable_declare_blockers();
    for (auto it = pendingBlocks.constBegin(); it != pendingBlocks.constEnd(); ++it) {
        auto *pair = declare->add_block_pairs();
        pair->set_blocker_id(it.key());
        pair->set_attacker_id(it.value());
    }
    // On rejection (e.g. menace requires 2+ blockers), roll back the eagerly-set guard flags so
    // the defender can fix and re-submit. On success the engine's BlockersDeclared event will
    // update committedBlocks and set blockersSubmittedThisStep via the normal event path.
    host->sendRuledCommandExpectingAck(ruledCommand, [this](bool accepted) {
        if (accepted) {
            return;
        }
        for (auto it = committedBlocks.cbegin(); it != committedBlocks.cend(); ++it) {
            pendingBlocks.insert(it.key(), it.value());
        }
        committedBlocks.clear();
        blockersSubmittedThisStep = false;
        // Fire blockerRejected first so the prompt widget sets its sticky label before
        // combatStateChanged triggers refreshPromptLabel().
        emit blockerRejected();
        emit combatStateChanged();
    });
    // Eagerly flip the guard to prevent a double-submit while the round-trip is in flight;
    // the callback above resets it if the engine rejects.
    blockersSubmittedThisStep = true;
    committedBlocks.clear();
    for (auto it = pendingBlocks.cbegin(); it != pendingBlocks.cend(); ++it) {
        committedBlocks.insert(it.key(), it.value());
    }
    pendingBlocks.clear();
    stagedBlockerOids.clear();
    emit combatStateChanged();
}

void RuledClientState::skipBlockers()
{
    ruled::v1::RuledCommand ruledCommand;
    ruledCommand.mutable_declare_blockers();
    host->sendRuledCommand(ruledCommand);
    blockersSubmittedThisStep = true;
    pendingBlocks.clear();
    committedBlocks.clear();
    stagedBlockerOids.clear();
    emit combatStateChanged();
}

// ---------------------------------------------------------------------------------------
// Opening sequence commands
// ---------------------------------------------------------------------------------------

void RuledClientState::openingPickFirstSeat(int seatId)
{
    if (openingUiKind != RuledOpeningUiKind::ChooseFirst || !openingPickSeatIds.contains(seatId))
        return;
    ruled::v1::RuledCommand ruledCommand;
    ruledCommand.mutable_choose_starting_player()->set_starting_player_id(seatId);
    host->sendRuledCommand(ruledCommand);
}

void RuledClientState::openingMulliganKeep()
{
    if (!openingCanKeep)
        return;
    ruled::v1::RuledCommand ruledCommand;
    ruledCommand.mutable_mulligan()->set_keep(true);
    host->sendRuledCommand(ruledCommand);
}

void RuledClientState::openingMulliganRedraw()
{
    if (!openingCanRedraw)
        return;
    ruled::v1::RuledCommand ruledCommand;
    ruledCommand.mutable_mulligan()->set_keep(false);
    host->sendRuledCommand(ruledCommand);
}

void RuledClientState::openingBottomCancel()
{
    clearOpeningBottomSelection(true);
}

void RuledClientState::openingBottomDone()
{
    const int need = openingBottomRequiredCount();
    if (need <= 0 || openingBottomSelectedIndices.size() != need) {
        return;
    }
    const QList<int> clickOrder = openingBottomSelectedIndices;
    clearOpeningBottomSelection(false);
    notifyHandUiChanged();
    // Each accepted command removes a card from the engine hand Vec, shifting all higher indices
    // down by one. Compute the adjusted sequence up front, then wait for each acknowledgement so
    // the global one-gameplay-command lock never drops or reorders a bottoming choice.
    QList<int> adjustedIndices;
    for (int k = 0; k < clickOrder.size(); ++k) {
        const int orig = clickOrder[k];
        int adjusted = orig;
        for (int j = 0; j < k; ++j) {
            if (clickOrder[j] < orig) {
                --adjusted;
            }
        }
        adjustedIndices.append(adjusted);
    }
    sendOpeningBottomCommandSequence(adjustedIndices, 0);
}

void RuledClientState::sendOpeningBottomCommandSequence(const QList<int> &adjustedIndices, int position)
{
    if (position < 0 || position >= adjustedIndices.size()) {
        return;
    }
    ruled::v1::RuledCommand ruledCommand;
    ruledCommand.mutable_put_opening_hand_on_bottom()->set_hand_card_index(
        static_cast<quint32>(adjustedIndices[position]));
    host->sendRuledCommandExpectingAck(ruledCommand, [this, adjustedIndices, position](bool accepted) {
        if (accepted) {
            sendOpeningBottomCommandSequence(adjustedIndices, position + 1);
        }
    });
}

// ---------------------------------------------------------------------------------------
// Combat damage assignment
// ---------------------------------------------------------------------------------------

const ruled::v1::CombatDamageOffer *RuledClientState::currentCombatDamageOffer() const
{
    const auto it = std::find_if(combatDamageOffers.cbegin(), combatDamageOffers.cend(), [this](const auto &offer) {
        return offer.source_id() == currentCombatDamageSource;
    });
    return it == combatDamageOffers.cend() ? nullptr : &*it;
}

bool RuledClientState::isCombatDamageRecipient(quint32 engineOid) const
{
    const auto *offer = currentCombatDamageOffer();
    return offer && std::any_of(offer->recipients().begin(), offer->recipients().end(),
                                [engineOid](const auto &recipient) { return recipient.object_id() == engineOid; });
}

int RuledClientState::combatPowerForCreatureOid(quint32 engineOid) const
{
    // The engine's signed power is authoritative once published: 0 or less (Char-Rumbler's printed
    // -1, -1/-1 counters) assigns no combat damage (CR 510.1a), so Oracle display P/T never applies.
    if (const auto it = engineOidBattlefieldPower.constFind(engineOid); it != engineOidBattlefieldPower.constEnd()) {
        return qMax(0, it.value());
    }
    if (engineOid == 0) {
        return 0;
    }
    int pow = 0;
    int tough = 0;
    if (host->fallbackCreaturePt(engineOid, &pow, &tough)) {
        return pow;
    }
    return 0;
}

int RuledClientState::combatToughnessForCreatureOid(quint32 engineOid) const
{
    if (const auto it = engineOidBattlefieldToughness.constFind(engineOid);
        it != engineOidBattlefieldToughness.constEnd()) {
        return qMax(1, it.value());
    }
    if (engineOid == 0) {
        return 1;
    }
    int pow = 0;
    int tough = 0;
    if (host->fallbackCreaturePt(engineOid, &pow, &tough) && tough > 0) {
        return tough;
    }
    return 1;
}

void RuledClientState::applyCombatDamageOffers(const QVector<ruled::v1::CombatDamageOffer> &offers)
{
    const auto *current = currentCombatDamageOffer();
    const std::string edited = current ? current->SerializeAsString() : std::string();
    combatDamageOffers = offers;
    current = currentCombatDamageOffer();
    if (!current || current->SerializeAsString() != edited) {
        currentCombatDamageSource = current          ? currentCombatDamageSource
                                    : offers.isEmpty() ? 0
                                                       : offers.constFirst().source_id();
        seedCombatDamage();
    }
}

bool RuledClientState::selectCombatDamageSource(quint32 engineOid)
{
    if (std::none_of(combatDamageOffers.cbegin(), combatDamageOffers.cend(),
                     [engineOid](const auto &offer) { return offer.source_id() == engineOid; })) {
        return false;
    }
    if (engineOid != currentCombatDamageSource) {
        currentCombatDamageSource = engineOid;
        seedCombatDamage();
        emit combatDamageUiChanged();
        emit combatStateChanged();
    }
    return true;
}

void RuledClientState::seedCombatDamage()
{
    pendingCombatDamageByRecipient.clear();
    const auto *offer = currentCombatDamageOffer();
    if (!offer) {
        return;
    }
    quint32 remaining = offer->total_damage();
    for (int i = 0; i < offer->recipients_size() && remaining > 0; ++i) {
        const auto &recipient = offer->recipients(i);
        const bool takesTheRest = i == offer->recipients_size() - 1 && !offer->may_assign_to_defender();
        const quint32 damage = takesTheRest ? remaining : qMin<quint32>(remaining, recipient.lethal_damage());
        if (damage > 0) {
            pendingCombatDamageByRecipient.insert(recipient.object_id(), damage);
            remaining -= damage;
        }
    }
}

void RuledClientState::bumpCombatDamage(quint32 recipientOid, int delta)
{
    if (delta == 0 || !isCombatDamageRecipient(recipientOid)) {
        return;
    }
    const int next =
        qBound(0, static_cast<int>(assignedCombatDamageFor(recipientOid)) + delta, currentCombatDamageTotal());
    if (next == 0) {
        pendingCombatDamageByRecipient.remove(recipientOid);
    } else {
        pendingCombatDamageByRecipient.insert(recipientOid, static_cast<quint32>(next));
    }
    emit combatDamageUiChanged();
    emit combatStateChanged();
}

QString RuledClientState::currentCombatDamageSourceDisplayName() const
{
    if (!isAssigningCombatDamage()) {
        return {};
    }
    const QString name = host->battlefieldCardName(currentCombatDamageSource);
    return name.isEmpty() ? tr("creature") : name;
}

int RuledClientState::currentCombatDamageTotal() const
{
    const auto *offer = currentCombatDamageOffer();
    return offer ? static_cast<int>(offer->total_damage()) : 0;
}

int RuledClientState::localCombatDamageAssignedTotal() const
{
    int sum = 0;
    for (const quint32 damage : pendingCombatDamageByRecipient) {
        sum += static_cast<int>(damage);
    }
    return sum;
}

int RuledClientState::localCombatDamagePlayerDamage() const
{
    const auto *offer = currentCombatDamageOffer();
    return offer && offer->may_assign_to_defender()
               ? qMax(0, currentCombatDamageTotal() - localCombatDamageAssignedTotal())
               : 0;
}

bool RuledClientState::localCombatDamageAssignmentLegal() const
{
    const auto *offer = currentCombatDamageOffer();
    if (!offer || localCombatDamageAssignedTotal() + localCombatDamagePlayerDamage() != currentCombatDamageTotal()) {
        return false;
    }
    // CR 702.19b: damage may trample over only once every blocker is assigned lethal damage.
    return localCombatDamagePlayerDamage() == 0 ||
           std::all_of(offer->recipients().begin(), offer->recipients().end(), [this](const auto &recipient) {
               return assignedCombatDamageFor(recipient.object_id()) >= recipient.lethal_damage();
           });
}

void RuledClientState::confirmCombatDamage()
{
    const auto *offer = currentCombatDamageOffer();
    if (!offer || !localCombatDamageAssignmentLegal()) {
        return;
    }
    ruled::v1::RuledCommand ruledCommand;
    auto *command = ruledCommand.mutable_assign_combat_damage();
    command->set_source_id(offer->source_id());
    for (const auto &recipient : offer->recipients()) {
        auto *pair = command->add_assignments();
        pair->set_recipient_id(recipient.object_id());
        pair->set_damage(assignedCombatDamageFor(recipient.object_id()));
    }
    command->set_defending_player_damage(static_cast<quint32>(localCombatDamagePlayerDamage()));
    host->sendRuledCommand(ruledCommand);
    emit combatStateChanged();
}

// ---------------------------------------------------------------------------------------
// Stack
// ---------------------------------------------------------------------------------------

void RuledClientState::registerSyntheticStackCard(quint32 virtualOid, int fakeCardId, int zonePlayerId)
{
    syntheticAbilityFakeIds.insert(virtualOid, fakeCardId);
    syntheticAbilityControllerPid.insert(virtualOid, zonePlayerId);
    ownerCardIdToEngineOid.insert(makeOwnedCardKey(zonePlayerId, fakeCardId), virtualOid);
    engineOidToCardId.insert(virtualOid, fakeCardId);
}

void RuledClientState::unregisterSyntheticStackCard(quint32 virtualOid, int fakeCardId)
{
    const int registeredFakeId = syntheticAbilityFakeIds.take(virtualOid);
    const int mappedFakeId = registeredFakeId != 0 ? registeredFakeId : fakeCardId;
    const int zonePid = syntheticAbilityControllerPid.take(virtualOid);
    ownerCardIdToEngineOid.remove(makeOwnedCardKey(zonePid, mappedFakeId));
    engineOidToCardId.remove(virtualOid);
}

// ---------------------------------------------------------------------------------------
// Session lifecycle
// ---------------------------------------------------------------------------------------

void RuledClientState::clearSessionState(RuledSessionResetScope scope)
{
    finishEngineCommand();
    // Pending choice + the trigger stack bookkeeping that outlives it.
    clearPendingChoice();
    // A submitted choice has already emptied the holder; its ACK must still expire.
    ++pendingChoiceRevision;
    reveals.clear();
    lastTriggerSourceOid = 0;
    lastTriggerAbilityIndex = 0;
    lastTriggerControllerPlayerId = -1;

    // Stack tracking — the host removes the synthetic ability CardItems from their zones (which
    // calls back into unregisterSyntheticStackCard) before invoking this.
    stackOidOrder.clear();
    prototypedStackOids.clear();
    prototypedBattlefieldOids.clear();
    triggerOrderCandidateOids.clear();
    stackTargetsByStackOid.clear();
    stackTargetReceiptsByStackOid.clear();
    stackCopySourceByStackOid.clear();
    stackTargetKindByStackAndTargetOid.clear();
    stackAnnotationByOid.clear();
    stackSourceOidByStackOid.clear();
    stackSourceCapturedOidByStackOid.clear();
    stackSourceGenerationByStackOid.clear();
    syntheticAbilityControllerPid.clear();
    syntheticAbilityFakeIds.clear();

    // Graveyard identity maps: rebuilt per batch from the server's GraveyardObjectMap, but that
    // event is only sent when non-empty, so a stale map would otherwise survive into the next
    // game and offer phantom targets.
    ownedGraveyardCardToEngineOid.clear();
    graveyardOidToPlayerId.clear();
    ownedExileCardToEngineOid.clear();
    ownedCommandCardToEngineOid.clear();
    commandOidToPlayerId.clear();
    commandOidToServerCardId.clear();
    exileOidToPlayerId.clear();
    exileOidToServerCardId.clear();
    restrictedManaByPlayer.clear();
    eligibleRestrictedManaByAbility.clear();
    battlefieldGenerationByOid.clear();
    engineOidPhasedOut.clear();
    const bool hadAcceptedSacrificeSelections = !acceptedSacrificeSelectionByOid.isEmpty();
    acceptedSacrificeSelectionByOid.clear();
    acceptedSacrificeSelectionSourceOid = 0;
    if (hadAcceptedSacrificeSelections) {
        emit acceptedSacrificeSelectionsChanged();
    }
    preparedCopyBySourceOid.clear();
    preparedCopyGenerationBySourceOid.clear();
    engineOidMarkedDamage.clear();
    engineOidBattlefieldPower.clear();
    engineOidBattlefieldToughness.clear();
    engineOidLoyalty.clear();
    engineOidDefense.clear();
    engineOidBattleProtector.clear();

    // Combat UI is entirely snapshot/preview derived.  None of it may survive a reconnect or a
    // game transition: stale defender edges are generation-bound capabilities, not hints that can
    // be revalidated client-side.
    currentCombatPhase = RuledCombatPhase::None;
    currentActivePlayerId = -1;
    currentPriorityPlayerId = -1;
    pendingAttackerOids.clear();
    pendingAttackAssignments.clear();
    currentAttackerOids.clear();
    currentAttackAssignments.clear();
    remoteAttackerPreviewOids.clear();
    remoteAttackPreviewAssignments.clear();
    legalAttackAssignmentsByAttacker.clear();
    attackerAwaitingDefenderOid = 0;
    pendingBlocks.clear();
    committedBlocks.clear();
    remoteBlockPreviewPairs.clear();
    attackRequirementOids.clear();
    minimumAttackRequirementCount = 0;
    attackDeclarationLimits.clear();
    requiredBlockerOids.clear();
    selectableAttackerOids.clear();
    legalBlockAttackerOidsByBlocker.clear();
    stagedBlockerOids.clear();
    attackersSubmittedThisStep = false;
    blockersSubmittedThisStep = false;
    bandingAttackerOids.clear();
    bandBeingFormed = 0;
    combatDamageOffers.clear();
    currentCombatDamageSource = 0;
    pendingCombatDamageByRecipient.clear();

    // Legal actions + opening sequence. Skipped on the game-start transition: the incoming
    // session's first batch has already populated these (see SessionResetScope), and clearing
    // them here would drop the choose-first prompt on the floor with the engine blocked waiting
    // for the answer. Not a leak risk either way — resetPerBatchLegalActions() rebuilds all of
    // it at the head of every payload.
    if (scope == RuledSessionResetScope::All) {
        automation.Clear();
        resolutionPromptSnapshotValid = false;
        resolutionPromptActive = false;
        resolutionPromptDeciderPlayerId = -1;
        resolutionPromptId = 0;
        resolutionPromptSemantics.clear();
        activatedAbilitiesByOid.clear();
        privateFaceDownNameByOwnedCard.clear();
        privateFaceDownGenerationByOid.clear();
        permanentActionsByOid.clear();
        handAbilityOidBySlot.clear();
        zoneAbilitySourceByOid.clear();
        abilitySourceGenerationByOid.clear();
        zoneAbilityIndicesByOid.clear();
        clearHandActions();
        zoneCastActions = {};
        zoneCastSourceByOid.clear();
        preparationCastCopyBySourceOid.clear();
        preparationCastGenerationBySourceOid.clear();
        zoneCastCostsByCastKey.clear();
        zoneLandFacesByOid.clear();
        zoneLandSourceByOid.clear();
        exilePlayPermissionGroups.clear();
        privateLibraryTop.reset();
        pendingSpellCast.reset();
        pendingAttackDeclaration.reset();
        pendingAbilityActivation.reset();
        reconcileAbilityActivationTargets();
        validTargetsByHandSlot.clear();
        validTargetsByZoneObject.clear();
        activatedAbilityModesByAbility.clear();
        resetOpeningHandActionState();
        openingUiKind = RuledOpeningUiKind::None;
        openingMulliganCount = 0;
        openingKeepHandSize = 0;
        openingRedrawHandSize = 0;
        openingBottomRemaining = 0;
        openingCanKeep = false;
        openingCanRedraw = false;
        openingPickSeatIds.clear();
        openingBottomSelectedIndices.clear();
    }

    // A pick may have been live when the session ended; the holder is already cleared above, but
    // its UI owner still needs telling. Trigger ordering is announced unconditionally because a
    // submitted pick deliberately clears the holder without closing its window while waiting for
    // the engine reply; concession can end the session during that round trip.
    emit resolutionHandPickUiChanged(-1, -1);
    emit triggerOrderUiChanged(false, {});
    emit privateLibraryTopChanged();

    payment.clear();
    emit sessionReset();
}
