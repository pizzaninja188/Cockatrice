#include "ruled_client_state.h"
#include "ruled_diagnostic_values.h"

using RuledDiagnosticValues::value;

QJsonObject RuledClientState::diagnosticSnapshot() const
{
    QJsonObject result{{"privacy", "recipient_only"}, {"format_version", 1}};
    QJsonArray objects;
    auto ids = engineOidToCardId.keys();
    std::sort(ids.begin(), ids.end());
    for (const auto oid : ids) {
        objects.append(QJsonObject{
            {"engine_object_id", value(oid)},
            {"server_card_id", engineOidToCardId.value(oid)},
            {"owner_player_id", engineOidOwner.contains(oid) ? value(engineOidOwner.value(oid)) : QJsonValue()},
            {"zone_change_generation",
             battlefieldGenerationByOid.contains(oid) ? value(battlefieldGenerationByOid.value(oid)) : QJsonValue()}});
    }
    result.insert("battlefield_objects", objects);
#define FIELD(name) result.insert(#name, value(name))
    FIELD(engineCommandPending);
    FIELD(engineCommandIndicatorVisible);
    FIELD(engineCommandGeneration);
    FIELD(choiceWaitingPlayerId);
    FIELD(openingPickSeatIds);
    FIELD(openingMulliganCount);
    FIELD(openingKeepHandSize);
    FIELD(openingRedrawHandSize);
    FIELD(openingBottomRemaining);
    FIELD(openingCanKeep);
    FIELD(openingCanRedraw);
    FIELD(openingEntrySelected);
    FIELD(openingExileSelected);
    FIELD(openingCanFinishHandActions);
    FIELD(openingHandSubmitted);
    FIELD(cleanupDiscardSelectedIndices);
    FIELD(openingBottomSelectedIndices);
    FIELD(ownerCardIdToEngineOid);
    FIELD(engineOidToCardId);
    FIELD(engineOidOwner);
    FIELD(ownedCardToEngineHandSlot);
    FIELD(battlefieldGenerationByOid);
    FIELD(abilitySourceGenerationByOid);
    FIELD(privateFaceDownNameByOwnedCard);
    FIELD(privateFaceDownGenerationByOid);
    FIELD(graveyardOidToPlayerId);
    FIELD(graveyardOidToServerCardId);
    FIELD(exileOidToPlayerId);
    FIELD(exileOidToServerCardId);
    FIELD(currentActivePlayerId);
    FIELD(pendingAttackerOids);
    FIELD(currentAttackerOids);
    FIELD(pendingAttackAssignments);
    FIELD(currentAttackAssignments);
    FIELD(remoteAttackPreviewAssignments);
    FIELD(pendingBlocks);
    FIELD(committedBlocks);
    FIELD(remoteBlockPreviewPairs);
    FIELD(attackRequirementOids);
    FIELD(minimumAttackRequirementCount);
    FIELD(attackDeclarationLimits);
    FIELD(requiredBlockerOids);
    FIELD(selectableAttackerOids);
    FIELD(legalBlockAttackerOidsByBlocker);
    FIELD(stagedBlockerOids);
    FIELD(attackersSubmittedThisStep);
    FIELD(blockersSubmittedThisStep);
    FIELD(attackerAwaitingDefenderOid);
    FIELD(bandingAttackerOids);
    FIELD(bandBeingFormed);
    FIELD(combatDamageOffers);
    FIELD(currentCombatDamageSource);
    FIELD(pendingCombatDamageByRecipient);
    FIELD(stackOidOrder);
    FIELD(triggerOrderCandidateOids);
    FIELD(firstStrikeStepPending);
    FIELD(stackTargetsByStackOid);
    FIELD(stackTargetReceiptsByStackOid);
    FIELD(stackAnnotationByOid);
    FIELD(stackSourceOidByStackOid);
    FIELD(stackSourceCapturedOidByStackOid);
    FIELD(stackSourceGenerationByStackOid);
    FIELD(activatedAbilitiesByOid);
    FIELD(engineOidMarkedDamage);
    FIELD(engineOidBattlefieldPower);
    FIELD(engineOidBattlefieldToughness);
    FIELD(engineOidLoyalty);
    FIELD(engineOidDefense);
    FIELD(engineOidBattleProtector);
    FIELD(lastTriggerSourceOid);
    FIELD(lastTriggerAbilityIndex);
    FIELD(lastTriggerControllerPlayerId);
    FIELD(handActions);
    FIELD(zoneCastActions);
    FIELD(zoneCastSourceByOid);
    FIELD(preparedCopyBySourceOid);
    FIELD(preparationCastCopyBySourceOid);
    FIELD(preparationCastGenerationBySourceOid);
    FIELD(zoneCastCostsByCastKey);
    FIELD(zoneLandFacesByOid);
    FIELD(zoneLandSourceByOid);
    FIELD(exilePlayPermissionGroups);
    FIELD(engineOidSummoningSick);
    FIELD(engineOidHaste);
    FIELD(engineOidTrample);
    FIELD(engineOidCreature);
    FIELD(permanentActionsByOid);
    FIELD(handAbilityOidBySlot);
    FIELD(zoneAbilitySourceByOid);
    FIELD(zoneAbilityIndicesByOid);
    FIELD(ownedGraveyardCardToEngineOid);
    FIELD(ownedExileCardToEngineOid);
    FIELD(ownedCommandCardToEngineOid);
    FIELD(commandOidToPlayerId);
    FIELD(commandOidToServerCardId);
    FIELD(validTargetsByHandSlot);
    FIELD(validTargetsByZoneObject);
    FIELD(validTargetsByAbility);
    FIELD(abilityCostData);
    FIELD(remoteAttackerPreviewOids);
    FIELD(legalAttackAssignmentsByAttacker);
    FIELD(stackTargetKindByStackAndTargetOid);
    FIELD(syntheticAbilityFakeIds);
    FIELD(syntheticAbilityControllerPid);
    FIELD(eligibleRestrictedManaByAbility);
    FIELD(waterbendAbilities);
    FIELD(restrictedManaByPlayer);
#undef FIELD
    result.insert("pendingSpellCast", value(pendingSpellCast));
    result.insert("pendingAbilityActivation", value(pendingAbilityActivation));
    result.insert("lastEnginePhaseId", QString::fromStdString(ruled::v1::PhaseId_Name(lastEnginePhaseId)));
    const char *combat[] = {
        "None", "DeclareAttackers", "DeclareBlockers", "AssignCombatDamage", "FirstStrikeDamage", "CombatDamage"};
    result.insert("currentCombatPhase", combat[static_cast<int>(currentCombatPhase)]);
    const char *opening[] = {"None", "ChooseFirst", "MulliganChoice", "BottomLibrary", "HandActions"};
    result.insert("openingUiKind", opening[static_cast<int>(openingUiKind)]);
    result.insert("payment", payment.diagnosticSnapshot());
    QJsonValue pending;
    if (pendingChoice) {
        const auto &choice = *pendingChoice;
        const char *kinds[] = {
            "TriggerTarget", "TriggerMode",       "CopyTarget",        "PermanentChoice",  "CopySource",
            "LegendKeep",    "AuraPermanent",     "AuraPlayer",        "BattleProtector",  "AttackingTokenDefender",
            "CostObjects",   "ResolutionPick",    "ResolutionPayment", "ResolutionBranch", "SpecialCast",
            "TriggerOrder",  "ReplacementOption", "ReplacementEffect", "Proliferate",
            "CardName"};
        QJsonObject choiceState{{"kind", kinds[static_cast<int>(choice.kind)]}};
#define FIELD(name) choiceState.insert(#name, value(choice.name))
        FIELD(promptText);
        FIELD(mayDecline);
        FIELD(candidateOids);
        FIELD(selectedObjectOids);
        FIELD(candidatePlayerIds);
        FIELD(selectedPlayerIds);
        FIELD(combatDefenderOptions);
        FIELD(serverCardIdToOid);
        FIELD(serverCardIdToName);
        FIELD(hasSelectableRestriction);
        FIELD(selectableServerCardIds);
        FIELD(selectedServerCardIds);
        FIELD(reverseSelectionOrder);
        FIELD(min);
        FIELD(max);
        FIELD(uniqueNames);
        FIELD(selectionSlotServerCardIds);
        FIELD(selectionSlotLabels);
        FIELD(selectionAlternativeCounts);
        FIELD(selectionAlternativeServerCardIds);
        FIELD(aggregateMinimum);
        FIELD(contributionByServerCardId);
        FIELD(viewTitle);
        FIELD(showViewControls);
        FIELD(candidateNames);
        FIELD(candidateAnnotations);
        FIELD(candidateTokenIdentities);
        FIELD(publicReveal);
        FIELD(genericManaCost);
        FIELD(waterbend);
        FIELD(paymentSourceOid);
        FIELD(paymentCurrentlyLegal);
        FIELD(manaCost);
        FIELD(variableManaContribution);
        FIELD(variableManaMayDecline);
        FIELD(selectedTriggerMode);
        FIELD(triggerMinModes);
        FIELD(triggerMaxModes);
        QJsonArray pickedModes;
        for (const auto &mode : choice.pickedTriggerModes)
            pickedModes.append(QJsonObject{{"modeIndex", static_cast<int>(mode.mode_index())},
                                           {"targetCount", mode.targets_size()}});
        choiceState.insert("pickedTriggerModes", pickedModes);
        FIELD(triggerTargets);
        FIELD(orderCandidates);
        FIELD(selectedTriggerTargetsByGroup);
        FIELD(activeTriggerTargetGroupPosition);
        FIELD(orderCardIdToOid);
        FIELD(replacementSubmitting);
        QJsonArray replacements;
        for (const auto &option : choice.replacementOptions) {
            replacements.append(QJsonObject{{"applicationId", value(option.application_id())},
                                            {"sourceCardName", QString::fromStdString(option.source_card_name())},
                                            {"effectSummary", QString::fromStdString(option.effect_summary())},
                                            {"sourceObjectId", value(option.source_object_id())},
                                            {"sourceGeneration",
                                             value(static_cast<quint64>(option.source_zone_change_generation()))}});
        }
        choiceState.insert("replacementOptions", replacements);
#undef FIELD
        QJsonArray options;
        for (const auto &option : choice.choiceOptions)
            options.append(QJsonObject{{"index", option.index},
                                       {"label", option.label},
                                       {"enabled", option.enabled},
                                       {"needsTarget", option.needsTarget},
                                       {"searchZones", value(option.searchZones)}});
        choiceState.insert("choiceOptions", options);
        pending = choiceState;
    }
    result.insert("pendingChoice", pending);
    result.insert("reveals", value(reveals.entries()));
    result.insert("revealOrder", value(reveals.order()));
    result.insert("revealChoiceId", reveals.choiceId());
    result.insert("revealWindowsSuppressed", reveals.windowsSuppressed());
    return result;
}

QJsonObject RuledPayment::diagnosticSnapshot() const
{
    QJsonObject result;
#define FIELD(name) result.insert(#name, value(name))
    FIELD(active);
    FIELD(pending);
    FIELD(submitting);
    FIELD(transactionId);
    FIELD(revision);
    FIELD(guardSanitizedPayment);
    FIELD(submissionArmed);
    FIELD(selection);
    FIELD(view);
    FIELD(retiredOptimisticManaCounterIds);
#undef FIELD
    QJsonArray queued, optimistic, restricted;
    for (const auto &entry : queuedMana)
        queued.append(QJsonObject{
            {"symbol", value(entry.symbol)}, {"group_id", value(entry.groupId)}, {"counter_id", entry.counterId}});
    for (const auto &entry : optimisticManaCounters)
        optimistic.append(QJsonObject{
            {"symbol", value(entry.symbol)}, {"group_id", value(entry.groupId)}, {"counter_id", entry.counterId}});
    for (const auto &entry : restrictedMana)
        restricted.append(value(entry));
    result.insert("queuedMana", queued);
    result.insert("optimisticManaCounters", optimistic);
    result.insert("restrictedMana", restricted);
    return result;
}

namespace RuledDiagnosticValues
{
QJsonValue value(const RuledTargetGroupData &v)
{
    QJsonObject result;
    result.insert("groupIndex", value(v.groupIndex));
    result.insert("validPermanentIds", value(v.validPermanentIds));
    result.insert("validStackIds", value(v.validStackIds));
    result.insert("validGraveyardIds", value(v.validGraveyardIds));
    result.insert("validExileIds", value(v.validExileIds));
    result.insert("validPlayerIds", value(v.validPlayerIds));
    result.insert("minTargets", value(v.minTargets));
    result.insert("maxTargets", value(v.maxTargets));
    result.insert("promptText", value(v.promptText));
    result.insert("distinctFromGroupIndices", value(v.distinctFromGroupIndices));
    if (v.maxTotalManaValue) {
        result.insert("maxTotalManaValue", value(*v.maxTotalManaValue));
        result.insert("graveyardManaValues", value(v.graveyardManaValues));
    }
    if (v.requiredCastCost) {
        result.insert("requiredCastCost", QJsonObject{{"costGroupIndex", value(v.requiredCastCost->costGroupIndex)},
                                                      {"costOptionIndex", value(v.requiredCastCost->costOptionIndex)},
                                                      {"minTargets", value(v.requiredCastCost->minTargets)},
                                                      {"maxTargets", value(v.requiredCastCost->maxTargets)}});
    }
    if (v.countFromX != RuledTargetCountFromX::None) {
        result.insert("countFromX", static_cast<int>(v.countFromX));
    }
    if (v.relation) {
        QJsonObject relation;
        relation.insert("mode", static_cast<int>(v.relation->mode));
        QJsonArray keys;
        for (auto it = v.relation->keys.cbegin(); it != v.relation->keys.cend(); ++it) {
            QJsonObject key;
            key.insert("kind", it.key().first);
            key.insert("oid", static_cast<qint64>(it.key().second));
            key.insert("key", static_cast<qint64>(it.value()));
            keys.append(key);
        }
        relation.insert("keys", keys);
        relation.insert("relatedGroupIndices", value(v.relation->relatedGroupIndices));
        result.insert("relation", relation);
    }
    return result;
}
QJsonValue value(const RuledTargetingCostCandidate &v)
{
    QJsonObject result;
    result.insert("kind", value(v.kind));
    result.insert("oid", value(v.oid));
    return result;
}
QJsonValue value(const RuledTargetingCostApplication &v)
{
    QJsonObject result;
    result.insert("applicationId", value(v.applicationId));
    result.insert("genericMana", value(v.genericMana));
    result.insert("affectedTargets", value(v.affectedTargets));
    return result;
}
QJsonValue value(const RuledTargetedCostReductionApplication &v)
{
    QJsonObject result;
    result.insert("applicationId", value(v.applicationId));
    result.insert("genericMana", value(v.genericMana));
    result.insert("qualifyingTargets", value(v.qualifyingTargets));
    return result;
}
QJsonValue value(const RuledTargetCastCostRequirement &v)
{
    QJsonObject result;
    result.insert("groupIndex", value(v.groupIndex));
    result.insert("costGroupIndex", value(v.costGroupIndex));
    result.insert("costOptionIndex", value(v.costOptionIndex));
    result.insert("affectedTargets", value(v.affectedTargets));
    result.insert("excludedTargets", value(v.excludedTargets));
    return result;
}
QJsonValue value(const RuledSpellTargetData &v)
{
    QJsonObject result = value(static_cast<const RuledTargetGroupData &>(v)).toObject();
    result.insert("groups", value(v.groups));
    result.insert("fixedDamage", value(v.fixedDamage));
    result.insert("isDamageTargets", value(v.isDamageTargets));
    result.insert("extraTargetCost", value(v.extraTargetCost));
    result.insert("damageDivision", value(v.damageDivision));
    result.insert("counterAllocation", v.counterAllocation
        ? QJsonValue(QJsonObject{{"fixedTotal", v.counterAllocation->fixedTotal},
                                 {"groupIndex", v.counterAllocation->groupIndex},
                                 {"valid", v.counterAllocation->valid}})
        : QJsonValue());
    result.insert("targetingCostApplications", value(v.targetingCostApplications));
    result.insert("targetedCostReductionApplications", value(v.targetedCostReductionApplications));
    result.insert("castCostRequirements", value(v.castCostRequirements));
    return result;
}
QJsonValue value(const RuledChoiceOption &v)
{
    QJsonObject result;
    result.insert("index", value(v.index));
    result.insert("label", value(v.label));
    result.insert("enabled", value(v.enabled));
    result.insert("needsTarget", value(v.needsTarget));
    result.insert("targets", value(v.targets));
    result.insert("searchZones", value(v.searchZones));
    return result;
}
QJsonValue value(const RuledAbilityEntry &v)
{
    QJsonArray manaOptionLabels;
    for (const auto &label : v.manaOptionLabels)
        manaOptionLabels.append(label);
    return QJsonObject{{"text", value(v.text)},
                       {"manaCost", value(v.manaCost)},
                       {"manaProduced", value(v.manaProduced)},
                       {"manaOptionLabels", manaOptionLabels},
                       {"xCounterManaChoice",
                        v.xCounterManaChoice ? QJsonObject{{"counterLabel", value(v.xCounterManaChoice->counterLabel)},
                                                           {"maxX", value(v.xCounterManaChoice->maxX)},
                                                           {"firstColor", value(v.xCounterManaChoice->firstColor)},
                                                           {"secondColor", value(v.xCounterManaChoice->secondColor)}}
                                             : QJsonValue(QJsonValue::Null)},
                       {"costLabel", value(v.costLabel)},
                       {"flooredGenericReduction", value(v.flooredGenericReduction)},
                       {"activatable", value(v.activatable)},
                       {"hasOnlyTapCost", value(v.hasOnlyTapCost)}};
}
QJsonValue value(const RuledPermanentAction &v)
{
    QJsonObject result;
    result.insert("kind", value(v.kind));
    result.insert("objectId", value(v.objectId));
    result.insert("zoneChangeGeneration", value(v.zoneChangeGeneration));
    result.insert("label", value(v.label));
    result.insert("manaCost", value(v.manaCost));
    result.insert("faceIndex", value(v.faceIndex));
    result.insert("handIndex", value(v.handIndex));
    result.insert("faceUpProcedure", static_cast<int>(v.faceUpProcedure));
    result.insert("plotForManaCost", value(v.plotForManaCost));
    result.insert("eligibleRestrictedManaGroupIds", value(v.eligibleRestrictedManaGroupIds));
    return result;
}
QJsonValue value(const RuledCounterRemovalOption &v)
{
    QJsonObject result;
    result.insert("optionId", value(v.optionId));
    result.insert("label", value(v.label));
    result.insert("availableCount", value(v.availableCount));
    return result;
}
QJsonValue value(const RuledCostChoice &v)
{
    QJsonObject result;
    result.insert("costIndex", value(v.costIndex));
    result.insert("zone", value(v.zone));
    result.insert("candidateIds", value(v.candidateIds));
    result.insert("min", value(v.min));
    result.insert("max", value(v.max));
    result.insert("kind", value(v.kind));
    result.insert("candidateGenerations", value(v.candidateGenerations));
    result.insert("candidateContributions", value(v.candidateContributions));
    result.insert("aggregateMinimum", value(v.aggregateMinimum));
    result.insert("contributionKind", value(v.contributionKind));
    result.insert("blightCount", value(v.blightCount));
    result.insert("counterSourceId", value(v.counterSourceId));
    result.insert("counterSourceGeneration", value(v.counterSourceGeneration));
    result.insert("counterCount", value(v.counterCount));
    result.insert("counterOptions", value(v.counterOptions));
    return result;
}
QJsonValue value(const RuledCastCostOption &v)
{
    QJsonObject result;
    result.insert("optionIndex", value(v.optionIndex));
    result.insert("label", value(v.label));
    result.insert("kind", value(v.kind));
    result.insert("additionalManaCost", value(v.additionalManaCost));
    result.insert("genericCostReduction", value(v.genericCostReduction));
    result.insert("genericCostReductionPerObject", value(v.genericCostReductionPerObject));
    result.insert("maximumRepetitions", value(v.maximumRepetitions));
    result.insert("maximumX", value(v.maximumX));
    result.insert("validHandIndices", value(v.validHandIndices));
    result.insert("validPlayerIds", value(v.validPlayerIds));
    result.insert("validPermanentIds", value(v.validPermanentIds));
    result.insert("validPermanentGenerations", value(v.validPermanentGenerations));
    result.insert("validExileGenerations", value(v.validExileGenerations));
    result.insert("validPermanentGenericReductions", value(v.validPermanentGenericReductions));
    result.insert("candidateContributions", value(v.candidateContributions));
    result.insert("objectMin", value(v.objectMin));
    result.insert("objectMax", value(v.objectMax));
    result.insert("aggregateMinimum", value(v.aggregateMinimum));
    result.insert("contributionKind", value(v.contributionKind));
    result.insert("selectable", value(v.selectable));
    return result;
}
QJsonValue value(const RuledCastCostGroup &v)
{
    QJsonObject result;
    result.insert("groupIndex", value(v.groupIndex));
    result.insert("prompt", value(v.prompt));
    result.insert("min", value(v.min));
    result.insert("max", value(v.max));
    result.insert("options", value(v.options));
    result.insert("skipLabel", value(v.skipLabel));
    return result;
}
QJsonValue value(const RuledCostData &v)
{
    QJsonObject result;
    result.insert("nonManaCostsPayable", value(v.nonManaCostsPayable));
    result.insert("choices", value(v.choices));
    result.insert("castCostGroups", value(v.castCostGroups));
    return result;
}
QJsonValue value(const RuledRestrictedManaGroup &v)
{
    QJsonObject result;
    result.insert("groupId", value(v.groupId));
    result.insert("w", value(v.w));
    result.insert("u", value(v.u));
    result.insert("b", value(v.b));
    result.insert("r", value(v.r));
    result.insert("g", value(v.g));
    result.insert("c", value(v.c));
    result.insert("displayLabel", value(v.displayLabel));
    return result;
}
QJsonValue value(const RuledTriggerOrderCandidate &v)
{
    QJsonObject result;
    result.insert("oid", value(v.oid));
    result.insert("sourceOid", value(v.sourceOid));
    result.insert("cardName", value(v.cardName));
    result.insert("abilityText", value(v.abilityText));
    return result;
}
QJsonValue value(const RuledModalSpellOption &v)
{
    QJsonObject result;
    result.insert("modeIndex", value(v.modeIndex));
    result.insert("label", value(v.label));
    result.insert("selectable", value(v.selectable));
    result.insert("needsTarget", value(v.needsTarget));
    result.insert("targets", value(v.targets));
    result.insert("linkedCastCostGroupIndex", value(v.linkedCastCostGroupIndex));
    result.insert("linkedCastCostOptionIndex", value(v.linkedCastCostOptionIndex));
    result.insert("budgetCost", value(v.budgetCost));
    return result;
}
QJsonValue value(const RuledModeAllowance &v)
{
    QJsonObject result;
    result.insert("minModes", value(v.minModes));
    result.insert("maxModes", value(v.maxModes));
    result.insert("budget", v.budget ? value(*v.budget) : QJsonValue());
    result.insert("repeatable", value(v.repeatable));
    return result;
}
QJsonValue value(const RuledCastActionKey &v)
{
    QJsonObject result;
    result.insert("sourceId", value(v.sourceId));
    result.insert("faceIndex", value(v.faceIndex));
    result.insert("source", value(v.source));
    result.insert("method", value(v.method));
    result.insert("castingPermissionId", value(v.castingPermissionId));
    result.insert("prototyped", value(v.prototyped));
    return result;
}
static QJsonValue alternativeCostSourceValue(const std::optional<RuledAlternativeCostSource> &source)
{
    return source ? QJsonValue(QJsonObject{{"objectId", value(source->objectId)},
                                         {"zoneChangeGeneration", value(source->zoneChangeGeneration)}})
                  : QJsonValue();
}
QJsonValue value(const RuledFaceOption &v)
{
    QJsonObject result;
    result.insert("faceIndex", value(v.faceIndex));
    result.insert("faceName", value(v.faceName));
    result.insert("manaCost", value(v.manaCost));
    result.insert("genericCostReduction", value(v.genericCostReduction));
    result.insert("castMethod", value(v.castMethod));
    result.insert("hasConvoke", value(v.hasConvoke));
    result.insert("zoneChangeGeneration", value(v.zoneChangeGeneration));
    result.insert("castingPermissionId", value(v.castingPermissionId));
    result.insert("permissionSourceLabel", value(v.permissionSourceLabel));
    result.insert("alternativeCostSource", alternativeCostSourceValue(v.alternativeCostSource));
    result.insert("alternativeCostLabel", value(v.alternativeCostLabel));
    result.insert("minimumX", value(v.minimumX));
    result.insert("prototyped", value(v.prototyped));
    return result;
}
QJsonValue value(const RuledExilePlayPermissionGroup &v)
{
    QJsonObject result;
    result.insert("groupId", value(v.groupId));
    result.insert("sourceLabel", value(v.sourceLabel));
    result.insert("objectIds", value(v.objectIds));
    return result;
}
QJsonValue value(const RuledHandActionSet &v)
{
    QJsonObject result;
    result.insert("handIndices", value(v.handIndices));
    result.insert("faceOptionsByIndex", value(v.faceOptionsByIndex));
    result.insert("needsTargetCastKeys", value(v.needsTargetCastKeys));
    result.insert("needsTargetZoneCastKeys", value(v.needsTargetZoneCastKeys));
    result.insert("modalOptionsByCastKey", value(v.modalOptionsByCastKey));
    result.insert("modalAllowanceByCastKey", value(v.modalAllowanceByCastKey));
    result.insert("allModesCastCostByCastKey", value(v.allModesCastCostByCastKey));
    result.insert("costDataByCastKey", value(v.costDataByCastKey));
    result.insert("eligibleRestrictedManaByCastKey", value(v.eligibleRestrictedManaByCastKey));
    QJsonArray names;
    auto keys = v.indicesByCardName.uniqueKeys();
    std::sort(keys.begin(), keys.end());
    for (const auto &name : keys) {
        auto engineSlots = v.indicesByCardName.values(name);
        std::sort(engineSlots.begin(), engineSlots.end());
        names.append(QJsonObject{{"known_name", name}, {"engine_hand_slots", value(engineSlots)}});
    }
    result.insert("indicesByCardName", names);
    return result;
}
QJsonValue value(const RuledFlexPip &v)
{
    QJsonObject result;
    result.insert("pipIndex", value(v.pipIndex));
    result.insert("colorA", value(v.colorA));
    result.insert("colorB", value(v.colorB));
    result.insert("generic", value(v.generic));
    result.insert("phyrexian", value(v.phyrexian));
    result.insert("genericPaid", value(v.genericPaid));
    return result;
}
QJsonValue value(const RuledPendingCostSelection &v)
{
    QJsonObject result;
    result.insert("costIndex", value(v.costIndex));
    result.insert("zone", value(v.zone));
    result.insert("selectedIds", value(v.selectedIds));
    result.insert("selectedGenerations", value(v.selectedGenerations));
    result.insert("counterOptionId", value(v.counterOptionId));
    return result;
}
QJsonValue value(const RuledPendingCastCostSelection &v)
{
    QJsonObject result;
    result.insert("groupIndex", value(v.groupIndex));
    result.insert("optionIndex", value(v.optionIndex));
    result.insert("objectKind", value(v.objectKind));
    result.insert("selectedId", value(v.selectedId));
    result.insert("expectedZoneChangeGeneration", value(v.expectedZoneChangeGeneration));
    result.insert("genericCostReduction", value(v.genericCostReduction));
    result.insert("selectedObjectIds", value(v.selectedObjectIds));
    result.insert("selectedObjectGenerations", value(v.selectedObjectGenerations));
    result.insert("selectedObjectContributions", value(v.selectedObjectContributions));
    result.insert("repetitions", value(v.repetitions));
    return result;
}
QJsonValue value(const PendingActivatedAbility &v)
{
    QJsonObject result;
    result.insert("valid", value(v.valid));
    result.insert("permanentAction", value(v.permanentAction));
    result.insert("permanentActionKind", value(v.permanentActionKind));
    result.insert("permanentActionFaceIndex", value(v.permanentActionFaceIndex));
    result.insert("permanentActionFaceUpProcedure", static_cast<int>(v.permanentActionFaceUpProcedure));
    result.insert("permanentActionPlotForManaCost", value(v.permanentActionPlotForManaCost));
    result.insert("sourceZone", value(v.sourceZone));
    result.insert("expectedZoneChangeGeneration", value(v.expectedZoneChangeGeneration));
    result.insert("permanentOid", value(v.permanentOid));
    result.insert("abilityIndex", value(v.abilityIndex));
    result.insert("manaOptionIndex", value(v.manaOptionIndex));
    result.insert("abilityText", value(v.abilityText));
    result.insert("cardName", value(v.cardName));
    result.insert("needsTarget", value(v.needsTarget));
    result.insert("waitingForTarget", value(v.waitingForTarget));
    QJsonArray targets;
    for (const auto &target : v.selectedTargets) {
        QJsonObject entry;
        entry.insert("ref", value(target.ref));
        entry.insert("generation", value(target.zoneChangeGeneration));
        targets.append(entry);
    }
    result.insert("selectedTargets", targets);
    result.insert("stage", static_cast<int>(v.stage()));
    result.insert("engineTransactionId", value(v.transactionId()));
    result.insert("engineRevision", value(v.revision()));
    result.insert("enginePaymentInitialized", value(v.hasInitializedPayment()));
    result.insert("waitingForCost", value(v.waitingForCost));
    result.insert("deferredReturnTappedCreature", value(v.deferredReturnTappedCreature));
    result.insert("waitingForReturnTappedCreatureCandidate", value(v.waitingForReturnTappedCreatureCandidate));
    result.insert("costChoices", value(v.costChoices));
    result.insert("nextCostChoice", value(v.nextCostChoice));
    result.insert("costSelections", value(v.costSelections));
    result.insert("waitingForMana", value(v.waitingForMana));
    result.insert("remainingCost", value(v.remainingCost));
    result.insert("flexPips", value(v.flexPips));
    result.insert("flexPayments", value(v.flexPayments));
    result.insert("targetingCostApplied", value(v.targetingCostApplied));
    result.insert("flooredGenericReduction", value(v.flooredGenericReduction));
    return result;
}
QJsonValue value(const PendingRuledSpellCast::SelectedMode &v)
{
    QJsonObject result;
    result.insert("modeIndex", value(v.modeIndex));
    result.insert("label", value(v.label));
    result.insert("needsTarget", value(v.needsTarget));
    result.insert("targets", value(v.targets));
    result.insert("selectedTargetOids", value(v.selectedTargetOids));
    result.insert("selectedTargetDamages", value(v.selectedTargetDamages));
    result.insert("selectedTargetOidsByGroup", value(v.selectedTargetOidsByGroup));
    result.insert("selectedTargetDamagesByGroup", value(v.selectedTargetDamagesByGroup));
    result.insert("linkedCastCostGroupIndex", value(v.linkedCastCostGroupIndex));
    result.insert("linkedCastCostOptionIndex", value(v.linkedCastCostOptionIndex));
    return result;
}
QJsonValue value(const PendingRuledSpellCast &v)
{
    QJsonObject result;
    const char *stage = "Unknown";
    switch (v.stage) {
        case PendingRuledSpellCast::Stage::Announcing:
            stage = "Announcing";
            break;
        case PendingRuledSpellCast::Stage::BeginPending:
            stage = "BeginPending";
            break;
        case PendingRuledSpellCast::Stage::Paying:
            stage = "Paying";
            break;
        case PendingRuledSpellCast::Stage::CommitPending:
            stage = "CommitPending";
            break;
        case PendingRuledSpellCast::Stage::CancelPending:
            stage = "CancelPending";
            break;
    }
    result.insert("stage", stage);
    result.insert("engineTransactionId", value(v.engineTransactionId));
    result.insert("reservedObjectId", value(v.reservedObjectId));
    result.insert("resolutionTimeOffer", value(v.resolutionTimeOffer));
    result.insert("hasConvoke", value(v.hasConvoke));
    result.insert("handIndex", value(v.handIndex));
    result.insert("source", value(v.source));
    result.insert("castMethod", value(v.castMethod));
    result.insert("sourceZoneChangeGeneration", value(v.sourceZoneChangeGeneration));
    result.insert("castingPermissionId", value(v.castingPermissionId));
    result.insert("alternativeCostSource", alternativeCostSourceValue(v.alternativeCostSource));
    result.insert("prototyped", value(v.prototyped));
    result.insert("damageDivision", value(v.damageDivision));
    result.insert("faceIndex", value(v.faceIndex));
    result.insert("cardName", value(v.cardName));
    result.insert("remainingCost", value(v.remainingCost));
    result.insert("selectedTargetOids", value(v.selectedTargetOids));
    result.insert("selectedTargetDamages", value(v.selectedTargetDamages));
    result.insert("selectedTargetOidsByGroup", value(v.selectedTargetOidsByGroup));
    result.insert("selectedTargetDamagesByGroup", value(v.selectedTargetDamagesByGroup));
    result.insert("activeTargetGroupPosition", value(v.activeTargetGroupPosition));
    result.insert("waitingForTarget", value(v.waitingForTarget));
    result.insert("valid", value(v.valid));
    result.insert("minTargets", value(v.minTargets));
    result.insert("maxTargets", value(v.maxTargets));
    result.insert("fixedDamage", value(v.fixedDamage));
    result.insert("isDamageTargets", value(v.isDamageTargets));
    result.insert("inDamageAllocationMode", value(v.inDamageAllocationMode));
    result.insert("dividesCounters", value(v.dividesCounters));
    result.insert("damageAllocationTotal", value(v.damageAllocationTotal));
    result.insert("targetDamageAllocations", value(v.targetDamageAllocations));
    result.insert("xPips", value(v.xPips));
    result.insert("minimumX", value(v.minimumX));
    result.insert("xValue", value(v.xValue));
    result.insert("genericCostReduction", value(v.genericCostReduction));
    result.insert("castCostGenericReduction", value(v.castCostGenericReduction));
    result.insert("manaCostFinalized", value(v.manaCostFinalized));
    result.insert("flexPips", value(v.flexPips));
    result.insert("flexPayments", value(v.flexPayments));
    result.insert("waitingForCost", value(v.waitingForCost));
    result.insert("costChoices", value(v.costChoices));
    result.insert("nextCostChoice", value(v.nextCostChoice));
    result.insert("costSelections", value(v.costSelections));
    result.insert("castCostGroups", value(v.castCostGroups));
    result.insert("nextCastCostGroup", value(v.nextCastCostGroup));
    result.insert("waitingForCastCostObject", value(v.waitingForCastCostObject));
    result.insert("activeCastCostOption", value(v.activeCastCostOption));
    result.insert("castCostObjectError", value(v.castCostObjectError));
    result.insert("castCostSelections", value(v.castCostSelections));
    result.insert("modeLinkedCastCosts", value(v.modeLinkedCastCosts));
    result.insert("selectedModeLinkedCastCosts", value(v.selectedModeLinkedCastCosts));
    result.insert("submissionPending", value(v.submissionPending));
    result.insert("selectedModes", value(v.selectedModes));
    result.insert("activeModePosition", value(v.activeModePosition));
    return result;
}
QJsonValue value(const RuledRevealState::Card &v)
{
    QJsonObject result;
    result.insert("objectId", value(v.objectId));
    result.insert("generation", value(v.generation));
    result.insert("cardId", value(v.cardId));
    result.insert("name", value(v.name));
    return result;
}
QJsonValue value(const RuledRevealState::Entry &v)
{
    QJsonObject result;
    result.insert("id", value(v.id));
    result.insert("owner", value(v.owner));
    result.insert("sourceZone", value(v.sourceZone));
    result.insert("sourceObjectId", value(v.sourceObjectId));
    result.insert("sourceDescription", value(v.sourceDescription));
    result.insert("cards", value(v.cards));
    result.insert("phase", value(v.phase));
    result.insert("choiceCardIds", value(v.choiceCardIds));
    return result;
}
} // namespace RuledDiagnosticValues
