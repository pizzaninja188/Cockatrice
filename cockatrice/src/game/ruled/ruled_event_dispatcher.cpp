#include "ruled_event_dispatcher.h"

#include "ruled_client_host.h"
#include "ruled_client_state.h"
#include "ruled_pending_cast.h"
#include "ruled_private_card_look.h"
#include "ruled_token_display.h"

#include <QDebug>
#include <QRegularExpression>
#include <algorithm>
#include <libcockatrice/protocol/pb/ruled_v1.pb.h>
#include <libcockatrice/protocol/ruled_choice_metadata.h>
#include <libcockatrice/protocol/ruled_private_card_look.h>
#include <libcockatrice/utility/ruled_debug.h>
#include <limits>

namespace
{

using RuledCombatPhase = RuledClientState::RuledCombatPhase;
using RuledOpeningUiKind = RuledClientState::RuledOpeningUiKind;
using PickZone = RuledClientState::PickZone;

std::string resolutionChoiceSemantics(const ruled::v1::ResolutionChoiceRequired &choice)
{
    ruled::v1::ResolutionChoiceRequired semantic = choice;
    semantic.set_resolution_prompt_id(0);
    if (semantic.choice_kind() == ruled::v1::CHOICE_KIND_MANA_PAYMENT)
        semantic.set_payment_currently_legal(false);
    semantic.clear_prompt_text();
    semantic.clear_candidate_server_card_ids();
    semantic.clear_public_reveal();
    if (!semantic.unique_names()) {
        semantic.clear_candidate_card_ids();
        semantic.clear_candidate_names();
    }
    for (auto &branch : *semantic.mutable_resolution_branches()) {
        branch.clear_label();
        branch.clear_cost_text();
        branch.clear_presentation();
    }
    for (auto &slot : *semantic.mutable_selection_slots()) {
        slot.clear_label();
        slot.clear_presentation();
    }
    for (auto &option : *semantic.mutable_replacement_options()) {
        option.clear_source_card_name();
        option.clear_effect_summary();
    }
    return semantic.SerializeAsString();
}

bool parseSelectionAlternatives(const ruled::v1::ResolutionChoiceRequired &rcr,
                                RuledClientState::RuledPendingChoice &pick)
{
    if (rcr.selection_alternatives_size() == 0)
        return true;
    QSet<int> serverIds;
    QSet<quint32> objectIds;
    for (int i = 0; i < rcr.candidate_object_ids_size(); ++i) {
        const int id = rcr.candidate_server_card_ids(i);
        const quint32 oid = rcr.candidate_object_ids(i);
        if (id < 0 || serverIds.contains(id) || objectIds.contains(oid) || !pick.serverCardIdToOid.contains(id) ||
            pick.serverCardIdToOid.value(id) != oid) {
            qWarning() << "Rejecting ruled alternatives with an ambiguous candidate binding";
            return false;
        }
        serverIds.insert(id);
        objectIds.insert(oid);
    }
    for (const auto &alternative : rcr.selection_alternatives()) {
        QSet<int> eligible;
        QSet<quint32> indices;
        if (alternative.count() == 0 || alternative.count() < rcr.min() || alternative.count() > rcr.max()) {
            qWarning() << "Rejecting ruled selection with invalid alternative count";
            return false;
        }
        for (const auto index : alternative.candidate_indices()) {
            if (index >= static_cast<uint32_t>(rcr.candidate_server_card_ids_size()) || indices.contains(index)) {
                qWarning() << "Rejecting ruled selection with invalid alternative index";
                return false;
            }
            indices.insert(index);
            eligible.insert(rcr.candidate_server_card_ids(static_cast<int>(index)));
        }
        if (alternative.count() > static_cast<uint32_t>(eligible.size())) {
            qWarning() << "Rejecting ruled selection with an impossible alternative";
            return false;
        }
        pick.selectionAlternativeCounts.append(static_cast<int>(alternative.count()));
        pick.selectionAlternativeServerCardIds.append(std::move(eligible));
    }
    return true;
}

// "Collect evidence 4": the picked graveyard cards must add up to a total the engine set.
bool selectionTotalShapeValid(const ruled::v1::ResolutionChoiceRequired &rcr)
{
    if (!rcr.has_aggregate_minimum())
        return rcr.candidate_contributions_size() == 0;
    return rcr.choice_kind() == ruled::v1::CHOICE_KIND_GRAVEYARD_CARDS &&
           rcr.aggregate_minimum().minimum() > 0 &&
           rcr.aggregate_minimum().contribution_kind() == ruled::v1::OBJECT_CONTRIBUTION_KIND_MANA_VALUE &&
           rcr.candidate_contributions_size() == rcr.candidate_object_ids_size() &&
           rcr.candidate_server_card_ids_size() == rcr.candidate_object_ids_size();
}

bool isPublicRevealCardPickKind(ruled::v1::ChoiceKind kind)
{
    switch (kind) {
        case ruled::v1::CHOICE_KIND_HAND_CARDS:
        case ruled::v1::CHOICE_KIND_REVEALED:
        case ruled::v1::CHOICE_KIND_OPPONENT_HAND:
        case ruled::v1::CHOICE_KIND_LIBRARY_LOOK:
            return true;
        default:
            return false;
    }
}

bool publicRevealReceiptShapeValid(const ruled::v1::CardsRevealed &reveal)
{
    if (reveal.reveal_id().empty() || reveal.cards_size() == 0)
        return false;
    return std::all_of(reveal.cards().cbegin(), reveal.cards().cend(),
                       [](const auto &card) { return !card.card_id().empty() && !card.card_name().empty(); });
}

bool mapPublicRevealCandidates(const ruled::v1::ResolutionChoiceRequired &rcr, QVector<int> &choiceCardIdsByRevealIndex)
{
    const int count = rcr.candidate_object_ids_size();
    if (count <= 0 || rcr.candidate_card_ids_size() != count || rcr.candidate_names_size() != count ||
        rcr.candidate_server_card_ids_size() != count ||
        (rcr.candidate_selectable_size() != 0 && rcr.candidate_selectable_size() != count)) {
        return false;
    }

    const auto &reveal = rcr.public_reveal();
    choiceCardIdsByRevealIndex.fill(-1, reveal.cards_size());
    QSet<quint32> candidateOids;
    QSet<int> popupIds;
    for (int candidateIndex = 0; candidateIndex < count; ++candidateIndex) {
        const quint32 oid = rcr.candidate_object_ids(candidateIndex);
        const QString cardId = QString::fromStdString(rcr.candidate_card_ids(candidateIndex));
        const QString name = QString::fromStdString(rcr.candidate_names(candidateIndex));
        const int popupId = rcr.candidate_server_card_ids(candidateIndex);
        if (oid == 0 || cardId.isEmpty() || name.isEmpty() || popupId < 0 || candidateOids.contains(oid) ||
            popupIds.contains(popupId)) {
            return false;
        }
        candidateOids.insert(oid);
        popupIds.insert(popupId);

        int matchedIndex = -1;
        for (int revealIndex = 0; revealIndex < reveal.cards_size(); ++revealIndex) {
            const auto &card = reveal.cards(revealIndex);
            if (card.object_id() == oid && card.card_id() == rcr.candidate_card_ids(candidateIndex) &&
                card.card_name() == rcr.candidate_names(candidateIndex)) {
                if (matchedIndex >= 0)
                    return false;
                matchedIndex = revealIndex;
            }
        }
        if (matchedIndex < 0 || choiceCardIdsByRevealIndex[matchedIndex] >= 0)
            return false;
        choiceCardIdsByRevealIndex[matchedIndex] = popupId;
    }
    return true;
}

RuledCombatPhase mapRuledPhaseToCombatPhase(ruled::v1::PhaseId phase)
{
    switch (phase) {
        case ruled::v1::PHASE_ID_DECLARE_ATTACKERS:
            return RuledCombatPhase::DeclareAttackers;
        case ruled::v1::PHASE_ID_DECLARE_BLOCKERS:
            return RuledCombatPhase::DeclareBlockers;
        case ruled::v1::PHASE_ID_ASSIGN_COMBAT_DAMAGE:
            return RuledCombatPhase::AssignCombatDamage;
        case ruled::v1::PHASE_ID_FIRST_STRIKE_DAMAGE:
            return RuledCombatPhase::FirstStrikeDamage;
        case ruled::v1::PHASE_ID_COMBAT_DAMAGE:
            return RuledCombatPhase::CombatDamage;
        default:
            // Includes end of combat: combat is over, so no combat UI.
            return RuledCombatPhase::None;
    }
}

int mapRuledPhaseToToolbarPhase(ruled::v1::PhaseId phase)
{
    switch (phase) {
        case ruled::v1::PHASE_ID_UNTAP:
            return 0;
        case ruled::v1::PHASE_ID_UPKEEP:
            return 1;
        case ruled::v1::PHASE_ID_DRAW:
            return 2;
        case ruled::v1::PHASE_ID_MAIN1:
            return 3;
        case ruled::v1::PHASE_ID_BEGIN_COMBAT:
            return 4;
        case ruled::v1::PHASE_ID_DECLARE_ATTACKERS:
            return 5;
        case ruled::v1::PHASE_ID_DECLARE_BLOCKERS:
        case ruled::v1::PHASE_ID_ASSIGN_COMBAT_DAMAGE:
            return 6;
        case ruled::v1::PHASE_ID_COMBAT_DAMAGE:
            return 7;
        case ruled::v1::PHASE_ID_END_COMBAT:
            return 8;
        case ruled::v1::PHASE_ID_MAIN2:
            return 9;
        case ruled::v1::PHASE_ID_END_STEP:
        case ruled::v1::PHASE_ID_CLEANUP:
            return 10;
        default:
            // CR 510.4: the first-strike substep deliberately leaves the toolbar highlight where
            // it is (see inFirstStrikeDamageStep). Opening pseudo-phases have no slot either.
            return -1;
    }
}

bool isCombatPhase(RuledCombatPhase phase)
{
    return phase == RuledCombatPhase::DeclareAttackers || phase == RuledCombatPhase::DeclareBlockers ||
           phase == RuledCombatPhase::AssignCombatDamage || phase == RuledCombatPhase::FirstStrikeDamage ||
           phase == RuledCombatPhase::CombatDamage;
}

QString resolvedStackAnnotation(const ruled::v1::StackPushed &event, const RuledPresentationResolver &resolver)
{
    QStringList parts;
    if (event.prototyped()) {
        parts.append(QObject::tr("Prototype"));
    }
    // Physical spells already render their card face. Their primary presentation describes that
    // spell for prompts and nested presentation paths; it is not an additional stack annotation.
    // Card-less stack objects are activated or triggered abilities, whose primary presentation is
    // the ability text that the synthetic stack card must display.
    if (event.card_id().empty() && event.has_primary_presentation()) {
        parts.append(resolver.resolve(event.primary_presentation()));
    }
    for (const auto &presentation : event.chosen_mode_presentations()) {
        const QString text = resolver.resolve(presentation);
        if (!parts.contains(text)) {
            parts.append(text);
        }
    }
    for (const auto &presentation : event.chosen_cast_cost_presentations()) {
        const QString text = resolver.resolve(presentation);
        if (!parts.contains(text)) {
            parts.append(text);
        }
    }
    const QString legacy = QString::fromStdString(event.ability_annotation());
    if (parts.isEmpty()) {
        return legacy;
    }
    if (event.is_copy() && !parts.contains(QStringLiteral("(copy)"))) {
        parts.append(QStringLiteral("(copy)"));
    }
    if ((legacy.contains(QStringLiteral("X =")) || legacy == QStringLiteral("(copy)")) && !parts.contains(legacy)) {
        parts.append(legacy);
    }
    return parts.join(QLatin1Char('\n'));
}

RuledClientState::SpellTargetData parseSpellTargets(const ruled::v1::SpellTargets &src)
{
    RuledClientState::SpellTargetData data;
    for (const auto &group : src.groups()) {
        RuledTargetGroupData parsed;
        parsed.groupIndex = static_cast<int>(group.group_index());
        for (const quint32 oid : group.valid_permanent_ids()) {
            parsed.validPermanentIds.insert(oid);
        }
        for (const auto &candidate : group.valid_permanent_targets()) {
            parsed.validPermanentGenerations.insert(candidate.object_id(), candidate.zone_change_generation());
        }
        for (const quint32 oid : group.valid_stack_ids()) {
            parsed.validStackIds.insert(oid);
        }
        for (const quint32 oid : group.valid_graveyard_ids()) {
            parsed.validGraveyardIds.insert(oid);
        }
        for (const quint32 oid : group.valid_exile_ids()) {
            parsed.validExileIds.insert(oid);
        }
        for (const quint32 playerId : group.valid_player_ids()) {
            parsed.validPlayerIds.insert(playerId);
        }
        const auto representable = static_cast<quint32>(std::numeric_limits<int>::max());
        if (group.min() > representable) {
            // An unrepresentable minimum stays unreachable; never relax engine requirements.
            parsed.minTargets = 1;
            parsed.maxTargets = 0;
        } else {
            parsed.minTargets = static_cast<int>(group.min());
            parsed.maxTargets = static_cast<int>(std::min(group.max(), representable));
        }
        parsed.promptText = QString::fromStdString(group.prompt_text());
        if (group.has_mana_value_budget()) {
            const auto &budget = group.mana_value_budget();
            parsed.maxTotalManaValue = budget.maximum();
            // Without one value for each card the limit can't be shown, so nothing stays selectable.
            if (budget.graveyard_mana_values_size() == group.valid_graveyard_ids_size()) {
                for (int i = 0; i < group.valid_graveyard_ids_size(); ++i) {
                    parsed.graveyardManaValues.insert(group.valid_graveyard_ids(i), budget.graveyard_mana_values(i));
                }
            }
        }
        if (group.has_relation()) {
            RuledTargetRelationData relation;
            relation.mode = group.relation().mode();
            for (const auto &key : group.relation().keys()) {
                if (key.has_candidate()) {
                    relation.keys.insert(
                        qMakePair(static_cast<int>(key.candidate().kind()), key.candidate().object_id()), key.key());
                }
            }
            for (const quint32 related : group.relation().related_group_indices()) {
                relation.relatedGroupIndices.append(static_cast<int>(related));
            }
            parsed.relation = std::move(relation);
        }
        parsed.chosenByOpponent = group.chosen_by_opponent();
        if (group.has_required_cast_cost()) {
            const auto &required = group.required_cast_cost();
            parsed.requiredCastCost = RuledRequiredTargetCost{static_cast<int>(required.option().group_index()),
                                                              static_cast<int>(required.option().option_index()),
                                                              static_cast<int>(required.min()),
                                                              static_cast<int>(required.max())};
        }
        switch (group.count_from_x()) {
            case ruled::v1::TARGET_COUNT_FROM_X_UP_TO:
                parsed.countFromX = RuledTargetCountFromX::UpTo;
                break;
            case ruled::v1::TARGET_COUNT_FROM_X_EXACTLY:
                parsed.countFromX = RuledTargetCountFromX::Exactly;
                break;
            default:
                break;
        }
        parsed.hasXTargetChoices = group.has_x_target_choices();
        if (parsed.hasXTargetChoices) {
            for (const auto &choice : group.x_target_choices().choices()) {
                RuledXTargetChoiceData parsedChoice;
                parsedChoice.xValue = choice.x_value();
                for (const auto &candidate : choice.candidates()) {
                    parsedChoice.candidateGenerations.insert(candidate.object_id(), candidate.zone_change_generation());
                }
                parsed.xTargetChoices.append(std::move(parsedChoice));
            }
        }
        for (const quint32 other : group.distinct_from_group_indices()) {
            parsed.distinctFromGroupIndices.append(static_cast<int>(other));
        }
        data.groups.append(parsed);
    }
    // Existing rendering/query helpers expose the active first group through the flat fields.
    // Pending collectors index `groups` directly as they advance.
    if (!data.groups.isEmpty()) {
        static_cast<RuledTargetGroupData &>(data) = data.groups.first();
    }
    data.fixedDamage = static_cast<int>(src.fixed_damage());
    data.isDamageTargets = src.is_damage_targets();
    data.extraTargetCost = QString::fromStdString(src.extra_target_cost());
    data.damageDivision = src.damage_division();
    if (src.has_counter_allocation()) {
        // Presence survives malformed payloads so collectors fail closed rather than silently
        // falling back to an ordinary activation without announced quantities.
        data.counterAllocation.emplace();
        auto &allocation = *data.counterAllocation;
        const auto &offered = src.counter_allocation();
        const auto representable = static_cast<quint32>(std::numeric_limits<int>::max());
        if (offered.fixed_total() > 0 && offered.fixed_total() <= representable &&
            offered.group_index() < static_cast<quint32>(src.groups_size()) && !src.is_damage_targets()) {
            allocation.fixedTotal = static_cast<int>(offered.fixed_total());
            allocation.groupIndex = static_cast<int>(offered.group_index());
            const auto &group = src.groups(allocation.groupIndex);
            bool valid = group.group_index() == offered.group_index() && group.min() <= group.max() &&
                         group.max() > 0 && group.max() <= offered.fixed_total() && !group.chosen_by_opponent() &&
                         !group.has_x_target_choices() && group.valid_stack_ids_size() == 0 &&
                         group.valid_graveyard_ids_size() == 0 && group.valid_exile_ids_size() == 0 &&
                         group.valid_player_ids_size() == 0;
            QSet<quint32> ids;
            QSet<quint32> generations;
            for (const quint32 oid : group.valid_permanent_ids()) {
                valid = valid && oid != 0 && !ids.contains(oid);
                ids.insert(oid);
            }
            for (const auto &candidate : group.valid_permanent_targets()) {
                valid = valid && ids.contains(candidate.object_id()) &&
                        !generations.contains(candidate.object_id());
                generations.insert(candidate.object_id());
            }
            allocation.valid = valid && ids == generations && group.min() <= static_cast<quint32>(ids.size());
        }
    }
    for (const auto &application : src.targeting_cost_applications()) {
        RuledTargetingCostApplication parsed;
        parsed.applicationId = static_cast<quint64>(application.application_id());
        parsed.genericMana = static_cast<int>(application.generic_mana());
        for (const auto &candidate : application.affected_targets()) {
            parsed.affectedTargets.append({candidate.kind(), static_cast<quint32>(candidate.object_id())});
        }
        data.targetingCostApplications.append(parsed);
    }
    for (const auto &application : src.targeted_cost_reduction_applications()) {
        RuledTargetedCostReductionApplication parsed;
        parsed.applicationId = static_cast<quint64>(application.application_id());
        parsed.genericMana = static_cast<int>(application.generic_mana());
        for (const auto &candidate : application.qualifying_targets()) {
            parsed.qualifyingTargets.append({candidate.kind(), static_cast<quint32>(candidate.object_id())});
        }
        data.targetedCostReductionApplications.append(parsed);
    }
    for (const auto &requirement : src.cast_cost_requirements()) {
        if (!requirement.has_required_cost())
            continue;
        RuledTargetCastCostRequirement parsed;
        parsed.groupIndex = static_cast<int>(requirement.group_index());
        parsed.costGroupIndex = static_cast<int>(requirement.required_cost().group_index());
        parsed.costOptionIndex = static_cast<int>(requirement.required_cost().option_index());
        for (const auto &candidate : requirement.affected_targets()) {
            parsed.affectedTargets.append({candidate.kind(), static_cast<quint32>(candidate.object_id())});
        }
        for (const auto &candidate : requirement.excluded_targets()) {
            parsed.excludedTargets.append({candidate.kind(), static_cast<quint32>(candidate.object_id())});
        }
        data.castCostRequirements.append(parsed);
    }
    return data;
}

RuledCostData parseCostData(const ruled::v1::LegalCostChoices &src,
                            const RuledPresentationResolver &resolver,
                            bool allowActivatedAbilityCounterGroups = false)
{
    RuledCostData data;
    data.nonManaCostsPayable = src.non_mana_costs_payable();
    for (const auto &choice : src.choices()) {
        RuledCostChoice parsed;
        parsed.costIndex = static_cast<int>(choice.cost_index());
        switch (choice.zone()) {
            case ruled::v1::COST_CHOICE_ZONE_HAND:
                parsed.zone = RuledCostChoiceZone::Hand;
                break;
            case ruled::v1::COST_CHOICE_ZONE_GRAVEYARD:
                parsed.zone = RuledCostChoiceZone::Graveyard;
                break;
            case ruled::v1::COST_CHOICE_ZONE_BATTLEFIELD_OR_GRAVEYARD:
                parsed.zone = RuledCostChoiceZone::BattlefieldOrGraveyard;
                break;
            default:
                parsed.zone = RuledCostChoiceZone::Battlefield;
                break;
        }
        parsed.min = static_cast<int>(choice.min());
        parsed.max = static_cast<int>(choice.max());
        parsed.blightCount = choice.blight_count();
        switch (choice.kind()) {
            case ruled::v1::COST_CHOICE_KIND_DISCARD:
                parsed.kind = RuledCostChoiceKind::Discard;
                break;
            case ruled::v1::COST_CHOICE_KIND_SACRIFICE:
                parsed.kind = RuledCostChoiceKind::Sacrifice;
                break;
            case ruled::v1::COST_CHOICE_KIND_EXILE:
                parsed.kind = RuledCostChoiceKind::Exile;
                break;
            case ruled::v1::COST_CHOICE_KIND_TAP:
                parsed.kind = RuledCostChoiceKind::Tap;
                break;
            case ruled::v1::COST_CHOICE_KIND_UNTAP:
                parsed.kind = RuledCostChoiceKind::Untap;
                break;
            case ruled::v1::COST_CHOICE_KIND_BLIGHT:
                parsed.kind = RuledCostChoiceKind::Blight;
                break;
            case ruled::v1::COST_CHOICE_KIND_REMOVE_COUNTERS:
                parsed.kind = RuledCostChoiceKind::RemoveCounters;
                if (choice.has_counter_removal()) {
                    const auto &removal = choice.counter_removal();
                    if (removal.has_source()) {
                        parsed.counterSourceId = removal.source().object_id();
                        parsed.counterSourceGeneration = removal.source().zone_change_generation();
                    }
                    parsed.counterCount = removal.count();
                    for (const auto &option : removal.options()) {
                        if (option.option_id() != 0 && option.available_count() >= removal.count()) {
                            parsed.counterOptions.append(
                                {option.option_id(), QString::fromStdString(option.label()), option.available_count()});
                        }
                    }
                }
                break;
            case ruled::v1::COST_CHOICE_KIND_RETURN_UNBLOCKED_ATTACKER:
                parsed.kind = RuledCostChoiceKind::ReturnUnblockedAttacker;
                break;
            case ruled::v1::COST_CHOICE_KIND_RETURN_TAPPED_CREATURE:
                parsed.kind = RuledCostChoiceKind::ReturnTappedCreature;
                break;
            case ruled::v1::COST_CHOICE_KIND_REMOVE_COUNTERS_FROM_PERMANENTS:
                // Kind 9 is supported only on activated-ability cost offers. Defer assigning the
                // typed client kind until the complete battlefield receipt below has validated.
                if (!allowActivatedAbilityCounterGroups) {
                    data.nonManaCostsPayable = false;
                }
                break;
            default:
                parsed.kind = RuledCostChoiceKind::Unspecified;
                data.nonManaCostsPayable = false;
                break;
        }
        if (choice.kind() == ruled::v1::COST_CHOICE_KIND_REMOVE_COUNTERS_FROM_PERMANENTS) {
            parsed.kind = RuledCostChoiceKind::Unspecified;
            const bool typedAbilityOffer = allowActivatedAbilityCounterGroups &&
                                            choice.zone() == ruled::v1::COST_CHOICE_ZONE_BATTLEFIELD &&
                                            choice.has_counter_removal_group();
            RuledCounterRemovalGroup group;
            bool valid = typedAbilityOffer;
            if (valid) {
                const auto &wireGroup = choice.counter_removal_group();
                group.requiredCount = wireGroup.required_count();
                valid = group.requiredCount > 0 && wireGroup.candidates_size() > 0;
                QSet<quint32> candidateObjectIds;
                for (const auto &wireCandidate : wireGroup.candidates()) {
                    if (!wireCandidate.has_object() || wireCandidate.object().object_id() == 0 ||
                        candidateObjectIds.contains(wireCandidate.object().object_id()) ||
                        wireCandidate.options_size() == 0) {
                        valid = false;
                        break;
                    }
                    RuledCounterRemovalGroupCandidate candidate;
                    candidate.objectId = wireCandidate.object().object_id();
                    candidate.zoneChangeGeneration = wireCandidate.object().zone_change_generation();
                    candidateObjectIds.insert(candidate.objectId);
                    QSet<quint32> optionIds;
                    for (const auto &option : wireCandidate.options()) {
                        if (option.option_id() == 0 || option.available_count() == 0 ||
                            optionIds.contains(option.option_id())) {
                            valid = false;
                            break;
                        }
                        optionIds.insert(option.option_id());
                        candidate.options.append({option.option_id(), QString::fromStdString(option.label()),
                                                  option.available_count()});
                    }
                    if (!valid) {
                        break;
                    }
                    group.candidates.append(candidate);
                }
            }
            if (valid) {
                parsed.kind = RuledCostChoiceKind::RemoveCountersFromPermanents;
                parsed.counterRemovalGroup = group;
            } else {
                data.nonManaCostsPayable = false;
            }
        }
        for (const quint32 candidate : choice.candidate_ids()) {
            parsed.candidateIds.insert(candidate);
        }
        for (const auto &candidate : choice.candidate_objects()) {
            if (!candidate.has_object()) {
                continue;
            }
            parsed.candidateGenerations.insert(candidate.object().object_id(),
                                               candidate.object().zone_change_generation());
            parsed.candidateContributions.insert(candidate.object().object_id(), candidate.contribution());
        }
        if (choice.has_aggregate_minimum()) {
            parsed.aggregateMinimum = static_cast<qint64>(choice.aggregate_minimum().minimum());
            switch (choice.aggregate_minimum().contribution_kind()) {
                case ruled::v1::OBJECT_CONTRIBUTION_KIND_MANA_VALUE:
                    parsed.contributionKind = RuledObjectContributionKind::ManaValue;
                    break;
                case ruled::v1::OBJECT_CONTRIBUTION_KIND_CURRENT_POWER:
                    parsed.contributionKind = RuledObjectContributionKind::CurrentPower;
                    break;
                default:
                    parsed.contributionKind = RuledObjectContributionKind::Unspecified;
                    break;
            }
        }
        data.choices.append(parsed);
    }
    for (const auto &group : src.cast_cost_groups()) {
        RuledCastCostGroup parsedGroup;
        parsedGroup.groupIndex = static_cast<int>(group.group_index());
        parsedGroup.prompt =
            group.has_presentation() ? resolver.resolve(group.presentation()) : QString::fromStdString(group.prompt());
        parsedGroup.min = static_cast<int>(group.min());
        parsedGroup.max = static_cast<int>(group.max());
        parsedGroup.skipLabel = QString::fromStdString(group.skip_label());
        for (const auto &option : group.options()) {
            RuledCastCostOption parsedOption;
            parsedOption.optionIndex = static_cast<int>(option.option_index());
            parsedOption.label = option.has_presentation() ? resolver.resolve(option.presentation())
                                                           : QString::fromStdString(option.label());
            switch (option.kind()) {
                case ruled::v1::CAST_COST_OPTION_KIND_BEHOLD:
                    parsedOption.kind = RuledCastCostOptionKind::Behold;
                    break;
                case ruled::v1::CAST_COST_OPTION_KIND_TAP_PERMANENT_FOR_GENERIC_REDUCTION:
                    parsedOption.kind = RuledCastCostOptionKind::TapPermanentForGenericReduction;
                    break;
                case ruled::v1::CAST_COST_OPTION_KIND_BLIGHT:
                    parsedOption.kind = RuledCastCostOptionKind::Blight;
                    break;
                case ruled::v1::CAST_COST_OPTION_KIND_MANA:
                    parsedOption.kind = RuledCastCostOptionKind::Mana;
                    break;
                case ruled::v1::CAST_COST_OPTION_KIND_TAP_PERMANENTS:
                    parsedOption.kind = RuledCastCostOptionKind::TapPermanents;
                    break;
                case ruled::v1::CAST_COST_OPTION_KIND_SACRIFICE_PERMANENT:
                    parsedOption.kind = RuledCastCostOptionKind::SacrificePermanent;
                    break;
                case ruled::v1::CAST_COST_OPTION_KIND_DISCARD_CARD:
                    parsedOption.kind = RuledCastCostOptionKind::DiscardCard;
                    break;
                case ruled::v1::CAST_COST_OPTION_KIND_PAY_LIFE:
                    parsedOption.kind = RuledCastCostOptionKind::PayLife;
                    break;
                case ruled::v1::CAST_COST_OPTION_KIND_GIFT:
                    parsedOption.kind = RuledCastCostOptionKind::Gift;
                    break;
                case ruled::v1::CAST_COST_OPTION_KIND_EXILE_GRAVEYARD_CARDS:
                    parsedOption.kind = RuledCastCostOptionKind::ExileGraveyardCards;
                    break;
                case ruled::v1::CAST_COST_OPTION_KIND_RETURN_PERMANENT:
                    parsedOption.kind = RuledCastCostOptionKind::ReturnPermanent;
                    break;
                case ruled::v1::CAST_COST_OPTION_KIND_EXILE_PERMANENT:
                    parsedOption.kind = RuledCastCostOptionKind::ExilePermanent;
                    break;
                case ruled::v1::CAST_COST_OPTION_KIND_WATERBEND:
                    parsedOption.kind = RuledCastCostOptionKind::Waterbend;
                    break;
                case ruled::v1::CAST_COST_OPTION_KIND_CHOOSE_OBJECT:
                    parsedOption.kind = RuledCastCostOptionKind::ChooseObject;
                    break;
                default:
                    parsedOption.kind = RuledCastCostOptionKind::Unspecified;
                    break;
            }
            parsedOption.genericCostReduction = static_cast<int>(option.generic_cost_reduction());
            parsedOption.genericCostReductionPerObject = static_cast<int>(option.generic_cost_reduction_per_object());
            parsedOption.additionalManaCost = QString::fromStdString(option.additional_mana_cost());
            if (option.has_maximum_repetitions())
                parsedOption.maximumRepetitions = option.maximum_repetitions();
            if (option.has_maximum_x())
                parsedOption.maximumX = option.maximum_x();
            parsedOption.selectable = option.selectable() && parsedOption.kind != RuledCastCostOptionKind::Unspecified;
            if (parsedOption.maximumRepetitions &&
                (!RuledPendingCast::repeatedCastCostFee(parsedOption, *parsedOption.maximumRepetitions)))
                parsedOption.selectable = false;
            for (const quint32 candidate : option.valid_hand_indices()) {
                parsedOption.validHandIndices.insert(candidate);
            }
            for (const quint32 player : option.valid_player_ids()) {
                parsedOption.validPlayerIds.append(player);
            }
            if (parsedOption.kind == RuledCastCostOptionKind::Gift && parsedOption.validPlayerIds.isEmpty())
                parsedOption.selectable = false;
            for (const quint32 candidate : option.valid_permanent_ids()) {
                parsedOption.validPermanentIds.insert(candidate);
            }
            const int generationCount =
                std::min(option.valid_permanent_ids_size(), option.valid_permanent_generations_size());
            for (int i = 0; i < generationCount; ++i) {
                parsedOption.validPermanentGenerations.insert(option.valid_permanent_ids(i),
                                                              option.valid_permanent_generations(i));
            }
            const int reductionCount =
                std::min(option.valid_permanent_ids_size(), option.valid_permanent_generic_reductions_size());
            for (int i = 0; i < reductionCount; ++i) {
                parsedOption.validPermanentGenericReductions.insert(
                    option.valid_permanent_ids(i), static_cast<int>(option.valid_permanent_generic_reductions(i)));
            }
            for (const auto &candidate : option.candidate_objects()) {
                if (!candidate.has_object())
                    continue;
                const quint32 oid = candidate.object().object_id();
                parsedOption.validPermanentIds.insert(oid);
                parsedOption.validPermanentGenerations.insert(oid, candidate.object().zone_change_generation());
                parsedOption.candidateContributions.insert(oid, candidate.contribution());
            }
            for (const auto &candidate : option.valid_exile_objects()) {
                if (candidate.has_object())
                    parsedOption.validExileGenerations.insert(candidate.object().object_id(),
                                                              candidate.object().zone_change_generation());
            }
            parsedOption.objectMin = static_cast<int>(option.object_min());
            parsedOption.objectMax = static_cast<int>(option.object_max());
            if (option.has_aggregate_minimum()) {
                parsedOption.aggregateMinimum = option.aggregate_minimum().minimum();
                switch (option.aggregate_minimum().contribution_kind()) {
                    case ruled::v1::OBJECT_CONTRIBUTION_KIND_CURRENT_POWER:
                        parsedOption.contributionKind = RuledObjectContributionKind::CurrentPower;
                        break;
                    case ruled::v1::OBJECT_CONTRIBUTION_KIND_MANA_VALUE:
                        parsedOption.contributionKind = RuledObjectContributionKind::ManaValue;
                        break;
                    default:
                        break;
                }
            }
            parsedGroup.options.append(parsedOption);
        }
        data.castCostGroups.append(parsedGroup);
    }
    if (allowActivatedAbilityCounterGroups && !ruledCounterRemovalGroupChoicesWellFormed(data.choices)) {
        data.nonManaCostsPayable = false;
    }
    return data;
}

QVector<RuledModalSpellOption>
parseSpellModes(const google::protobuf::RepeatedPtrField<ruled::v1::LegalSpellMode> &source,
                const RuledPresentationResolver &resolver)
{
    QVector<RuledModalSpellOption> modes;
    modes.reserve(source.size());
    for (const auto &mode : source) {
        modes.append(
            {static_cast<int>(mode.mode_index()),
             mode.has_presentation() ? resolver.resolve(mode.presentation()) : QString::fromStdString(mode.label()),
             mode.selectable(), mode.needs_target(),
             mode.has_targets() ? parseSpellTargets(mode.targets()) : RuledClientState::SpellTargetData{},
             mode.has_linked_cast_cost() ? static_cast<int>(mode.linked_cast_cost().group_index()) : -1,
             mode.has_linked_cast_cost() ? static_cast<int>(mode.linked_cast_cost().option_index()) : -1,
             static_cast<int>(mode.budget_cost())});
    }
    return modes;
}

template <typename Action> RuledModeAllowance parseModeAllowance(const Action &action)
{
    return {static_cast<int>(action.min_modes()), static_cast<int>(action.max_modes()),
            action.has_mode_budget() ? std::optional<int>(static_cast<int>(action.mode_budget())) : std::nullopt,
            action.modes_repeatable()};
}

RuledActivatedAbilityModeOffer
parseActivatedAbilityModeOffer(const ruled::v1::LegalActivatedAbilityModes &source,
                               const RuledPresentationResolver &resolver)
{
    RuledActivatedAbilityModeOffer offer;
    const auto representable = static_cast<quint32>(std::numeric_limits<int>::max());
    if (source.min_modes() > representable) {
        // An unrepresentable minimum stays unreachable; never relax the engine's mode requirement.
        offer.minModes = 1;
        offer.maxModes = 0;
    } else {
        offer.minModes = static_cast<int>(source.min_modes());
        offer.maxModes = static_cast<int>(std::min(source.max_modes(), representable));
    }
    offer.modes = parseSpellModes(source.modes(), resolver);
    return offer;
}

bool engineFallbackHasCompleteCostPrefix(const ruled::v1::AbilityInfo &ability)
{
    const QString fallback = QString::fromStdString(ability.text());
    const QString prefix = QString::fromStdString(ability.cost_label());
    const auto colon = fallback.indexOf(QLatin1Char(':'));
    if (prefix.isEmpty() || colon <= 0 || fallback.left(colon) != prefix)
        return false;
    // Only classify presentation forms whose entire cost is represented. In particular,
    // sacrifice/tap/discard summaries can omit restrictions and must retain Oracle text.
    static const QRegularExpression completePart(
        QStringLiteral("^(?:\\{T\\}|(?:\\{(?:[0-9]+|[WUBRGC])\\})+|Pay [0-9]+ life|[+-][0-9]+)$"));
    const auto parts = prefix.split(QStringLiteral(", "));
    return std::all_of(parts.cbegin(), parts.cend(),
                       [](const QString &part) { return completePart.match(part).hasMatch(); });
}

// Callers own the authoritative index and snapshot lifetime for their source-zone path.
RuledAbilityEntry parseAbilityInfo(const ruled::v1::AbilityInfo &ability, const RuledPresentationResolver &resolver)
{
    QStringList manaOptionLabels;
    for (const auto &label : ability.mana_option_labels())
        manaOptionLabels.append(QString::fromStdString(label));
    std::optional<RuledXCounterManaChoice> xCounterManaChoice;
    if (ability.has_x_counter_mana_choice()) {
        const auto &choice = ability.x_counter_mana_choice();
        xCounterManaChoice = RuledXCounterManaChoice{QString::fromStdString(choice.counter_label()), choice.max_x(),
                                                     QString::fromStdString(choice.first_color()),
                                                     QString::fromStdString(choice.second_color())};
    }
    RuledAbilityEntry parsed{ability.has_presentation() ? resolver.resolve(ability.presentation())
                                                        : QString::fromStdString(ability.text()),
                             QString::fromStdString(ability.mana_cost()),
                             QString::fromStdString(ability.mana_produced()),
                             QString::fromStdString(ability.cost_label()),
                             ability.activatable(),
                             ability.has_only_tap_cost(),
                             manaOptionLabels,
                             xCounterManaChoice,
                             ability.is_mana_ability(),
                             engineFallbackHasCompleteCostPrefix(ability)};
    parsed.flooredGenericReduction = ability.floored_generic_reduction();
    if (ability.has_loyalty_x_choice()) {
        parsed.loyaltyXChoice = RuledLoyaltyXChoice{ability.loyalty_x_choice().min_x(),
                                                    ability.loyalty_x_choice().max_x()};
    }
    return parsed;
}

template <typename Action>
void appendCastFaceOptions(QVector<RuledFaceOption> &options, RuledFaceOption base, const Action &action)
{
    base.typedCostReduction = QString::fromStdString(action.typed_cost_reduction());
    if (!action.base_cost_unpayable())
        options.append(base);
    for (const auto &cost : action.alternative_costs()) {
        if (!cost.has_source() || cost.source().object_id() == 0)
            continue;
        auto choice = base;
        choice.alternativeCostSource = RuledAlternativeCostSource{cost.source().object_id(), cost.source().zone_change_generation()};
        choice.alternativeCostLabel = QString::fromStdString(cost.label());
        choice.manaCost = QString::fromStdString(cost.cost());
        options.append(std::move(choice));
    }
}

/// Copies the engine's structured hand-action contract into the generic client-side indexes.
QHash<RuledHandActionKind, RuledHandActionSet> copyHandActions(const ruled::v1::LegalActions &actions,
                                                               const RuledPresentationResolver &resolver)
{
    QHash<RuledHandActionKind, RuledHandActionSet> parsed;
    for (const auto &action : actions.hand_actions()) {
        const int handIndex = static_cast<int>(action.hand_index());
        const int faceIndex = static_cast<int>(action.face_index());
        const auto method =
            action.kind() == ruled::v1::HAND_ACTION_CAST_SPELL ? action.cast_method() : ruled::v1::CAST_METHOD_NORMAL;
        if (method != ruled::v1::CAST_METHOD_NORMAL && method != ruled::v1::CAST_METHOD_WARP &&
            method != ruled::v1::CAST_METHOD_SNEAK && method != ruled::v1::CAST_METHOD_WITHOUT_MANA_COST &&
            method != ruled::v1::CAST_METHOD_DISGUISE && method != ruled::v1::CAST_METHOD_ALTERNATIVE_COST)
            continue;
        const bool prototyped = action.prototyped();
        const auto castKey = RuledClientState::handCastActionKey(handIndex, faceIndex, method, prototyped);
        RuledHandActionSet &set = parsed[action.kind()];
        set.handIndices.insert(handIndex);
        const QString cardName = QString::fromStdString(action.card_name());
        set.indicesByCardName.insert(cardName, handIndex);
        appendCastFaceOptions(set.faceOptionsByIndex[handIndex], {faceIndex, cardName, QString::fromStdString(action.cost()),
                                                  static_cast<int>(action.generic_cost_reduction()), method,
                                                  action.has_convoke(), 0, 0, QString{}, prototyped}, action);
        if (action.has_cost_choices()) {
            set.costDataByCastKey.insert(castKey, parseCostData(action.cost_choices(), resolver));
        }
        QSet<quint32> eligibleGroups;
        for (const quint32 groupId : action.eligible_restricted_mana_group_ids()) {
            eligibleGroups.insert(groupId);
        }
        set.eligibleRestrictedManaByCastKey.insert(castKey, eligibleGroups);
        if (action.needs_target()) {
            set.needsTargetCastKeys.insert(RuledClientState::spellTargetKey(handIndex, faceIndex));
        }
        if (action.modes_size() > 0) {
            set.modalAllowanceByCastKey.insert(castKey, parseModeAllowance(action));
            set.modalOptionsByCastKey.insert(castKey, parseSpellModes(action.modes(), resolver));
            if (action.has_all_modes_cast_cost()) {
                set.allModesCastCostByCastKey.insert(castKey,
                                                     {static_cast<int>(action.all_modes_cast_cost().group_index()),
                                                      static_cast<int>(action.all_modes_cast_cost().option_index())});
            }
        }
    }
    return parsed;
}

} // namespace

RuledEventDispatcher::RuledEventDispatcher(RuledClientState *_state, RuledClientHost *_host, QObject *parent)
    : QObject(parent), state(_state), host(_host),
      presentationResolver([_host](const QString &name) { return _host->presentationCard(name); })
{
}

bool RuledEventDispatcher::processPayload(const std::string &payload, bool suppressRevealWindows)
{
    ruled::v1::RuledEventBatch batch;
    if (!batch.ParseFromString(payload)) {
        return false;
    }
    if (batch.has_payment_preview() && batch.events_size() == 0 && batch.legal_by_player().empty()) {
        if (state->payment.apply(batch.payment_preview()))
            emit state->paymentPreviewReceived();
        return true;
    }
    if (batch.has_payment_preview() && state->payment.apply(batch.payment_preview()))
        emit state->paymentPreviewReceived();
    state->reveals.setWindowsSuppressed(suppressRevealWindows);
    resetPerBatchLegalActions();
    processBatch(batch);
    if (suppressRevealWindows)
        state->reveals.discardCompleted();
    return true;
}

void RuledEventDispatcher::resetPerBatchLegalActions()
{
    for (const quint32 oid : state->zoneAbilitySourceByOid.keys()) {
        state->activatedAbilitiesByOid.remove(oid);
    }
    state->handAbilityOidBySlot.clear();
    state->zoneAbilitySourceByOid.clear();
    state->abilitySourceGenerationByOid.clear();
    state->zoneAbilityIndicesByOid.clear();
    state->clearHandActions();
    state->zoneCastActions = {};
    state->zoneCastSourceByOid.clear();
    state->preparationCastCopyBySourceOid.clear();
    state->preparationCastGenerationBySourceOid.clear();
    state->zoneCastCostsByCastKey.clear();
    state->zoneLandFacesByOid.clear();
    state->zoneLandSourceByOid.clear();
    state->validTargetsByHandSlot.clear();
    state->validTargetsByZoneObject.clear();
    state->validTargetsByAbility.clear();
    state->activatedAbilityModesByAbility.clear();
    state->abilityCostData.clear();
    state->eligibleRestrictedManaByAbility.clear();
    state->waterbendAbilities.clear();
    state->permanentActionsByOid.clear();
    state->openingBottomSelectedIndices.clear();
    state->openingPickSeatIds.clear();
    state->resetOpeningHandActionState();
    state->openingUiKind = RuledOpeningUiKind::None;
    state->openingMulliganCount = 0;
    state->openingKeepHandSize = 0;
    state->openingRedrawHandSize = 0;
    state->openingBottomRemaining = 0;
    state->openingCanKeep = false;
    state->openingCanRedraw = false;
    state->choiceWaitingPlayerId = -1;
}

void RuledEventDispatcher::processBatch(const ruled::v1::RuledEventBatch &batch)
{
    BatchContext ctx;
    const bool hasTriggerOffer = std::any_of(batch.events().begin(), batch.events().end(),
                                             [](const auto &event) { return event.has_trigger_needs_target(); });
    const bool hasFinalPublicView = std::any_of(batch.events().begin(), batch.events().end(),
                                                [](const auto &event) { return event.has_zone_view(); });
    if (!hasTriggerOffer && (hasFinalPublicView || batch.replace_stack_presentation())) {
        // Settled engine batches and reconnect snapshots contain the final waiting trigger, if
        // any. Retire a prior target/mode prompt before applying this batch's other choices.
        state->clearPendingChoiceOfKind(RuledClientState::ChoiceKind::TriggerTarget);
        state->clearPendingChoiceOfKind(RuledClientState::ChoiceKind::TriggerMode);
    }
    if (batch.replace_stack_presentation()) {
        // Reconnects can reuse a client whose tracked stack is older than the relay snapshot.
        // Retire only synthetic cards; a physical spell's binding belongs to the normal zone path.
        const auto syntheticOids = state->syntheticAbilityFakeIds.keys();
        for (quint32 oid : syntheticOids) {
            host->removeSyntheticStackCard(oid);
            // Production hosts unregister during removal; test or unavailable hosts may not.
            if (state->syntheticAbilityFakeIds.contains(oid))
                state->unregisterSyntheticStackCard(oid, -1);
        }
        state->stackOidOrder.clear();
        state->prototypedStackOids.clear();
        state->stackTargetsByStackOid.clear();
        state->stackTargetReceiptsByStackOid.clear();
        state->stackCopySourceByStackOid.clear();
        state->stackTargetKindByStackAndTargetOid.clear();
        state->stackAnnotationByOid.clear();
        state->stackSourceOidByStackOid.clear();
        state->stackSourceCapturedOidByStackOid.clear();
        state->stackSourceGenerationByStackOid.clear();
        ctx.stackTrackingDirty = true;
    }
    bool hasCombatPreview = false;
    bool onlyCourtesyEvents = true;
    for (const auto &event : batch.events()) {
        hasCombatPreview |= event.has_attackers_preview() || event.has_blockers_preview();
        onlyCourtesyEvents &= event.has_attackers_preview() || event.has_blockers_preview() || event.has_log() ||
                              event.has_battlefield_object_map() || event.has_face_down_object_map() ||
                              event.has_hand_slot_map() || event.has_graveyard_object_map() ||
                              event.has_exile_object_map() || event.has_command_zone_object_map();
    }
    const bool preserveCombatCapabilities = batch.legal_by_player().empty() && hasCombatPreview && onlyCourtesyEvents;
    ctx.resolutionPromptSnapshotValid = batch.has_resolution_prompt_state();
    if (ctx.resolutionPromptSnapshotValid) {
        const auto &prompt = batch.resolution_prompt_state();
        ctx.resolutionPromptActive = prompt.active();
        ctx.resolutionPromptDeciderPlayerId = prompt.deciding_player_id();
        const bool localDecider = prompt.deciding_player_id() == host->localPlayerId();
        if (prompt.active()) {
            ctx.resolutionPromptSnapshotValid = prompt.deciding_player_id() >= 0 &&
                                                (localDecider
                                                     ? prompt.has_resolution_prompt_id() &&
                                                           prompt.resolution_prompt_id() != 0
                                                     : !prompt.has_resolution_prompt_id());
            if (ctx.resolutionPromptSnapshotValid && localDecider)
                ctx.resolutionPromptId = prompt.resolution_prompt_id();
        } else {
            ctx.resolutionPromptSnapshotValid = !prompt.has_resolution_prompt_id();
        }
    }

    // Locally synthesized combat previews are courtesy updates, not authoritative snapshots.
    // They have no resolution-prompt snapshot, so carry forward the last authoritative one while
    // processing the preview instead of retiring an unrelated parked resolution choice.
    if (preserveCombatCapabilities && !batch.has_resolution_prompt_state()) {
        ctx.resolutionPromptSnapshotValid = state->resolutionPromptSnapshotValid;
        ctx.resolutionPromptActive = state->resolutionPromptActive;
        ctx.resolutionPromptDeciderPlayerId = state->resolutionPromptDeciderPlayerId;
        if (state->resolutionPromptSnapshotValid && state->resolutionPromptActive &&
            state->resolutionPromptDeciderPlayerId == host->localPlayerId()) {
            ctx.resolutionPromptId = state->resolutionPromptId;
        }
    }

    const quint64 previousPromptId = state->resolutionPromptId;
    const bool hadResolutionPromptStaging = previousPromptId != 0 || !state->resolutionPromptSemantics.empty() ||
                                            (state->pendingChoice.has_value() &&
                                             state->pendingChoice->resolutionPromptId != 0);
    const bool pendingChoiceMatches = state->pendingChoice.has_value() &&
                                      state->pendingChoice->resolutionPromptId != 0 &&
                                      state->pendingChoice->resolutionPromptId == ctx.resolutionPromptId;
    const bool pendingChoiceCanRetainSamePrompt = !state->pendingChoice.has_value() || pendingChoiceMatches;
    const bool retainSamePrompt = ctx.resolutionPromptSnapshotValid && ctx.resolutionPromptActive &&
                                  ctx.resolutionPromptId != 0 && ctx.resolutionPromptId == previousPromptId &&
                                  pendingChoiceCanRetainSamePrompt;
    if (hadResolutionPromptStaging && !retainSamePrompt) {
        state->clearResolutionPromptStaging();
    }
    if (!retainSamePrompt)
        state->resolutionPromptSemantics.clear();
    state->resolutionPromptSnapshotValid = ctx.resolutionPromptSnapshotValid;
    state->resolutionPromptActive = ctx.resolutionPromptSnapshotValid && ctx.resolutionPromptActive;
    state->resolutionPromptDeciderPlayerId = state->resolutionPromptActive ? ctx.resolutionPromptDeciderPlayerId : -1;
    state->resolutionPromptId = state->resolutionPromptActive ? ctx.resolutionPromptId : 0;
    state->choiceWaitingPlayerId = state->resolutionPromptActive &&
                                           ctx.resolutionPromptDeciderPlayerId != host->localPlayerId()
                                       ? ctx.resolutionPromptDeciderPlayerId
                                       : -1;

    bool authoritativeSnapshot = false;

    for (const auto &event : batch.events()) {
        if (event.has_active_public_reveal_snapshot())
            authoritativeSnapshot = true;
        if (event.has_attackers_preview() || event.has_blockers_preview()) {
            // Servatrice synthesizes preview payloads locally and appends ordinary identity maps.
            // They are not an authoritative engine snapshot and must not retire a parked reveal.
            ctx.reconcilePublicReveal = false;
            break;
        }
    }

    for (const auto &e : batch.events()) {
        if (e.has_log()) {
            if (e.log().has_private_card_look()) {
                const auto &look = e.log().private_card_look();
                if (!ruledPrivateCardLookPayloadValid(look) || look.viewer_player_id() != host->localPlayerId())
                    continue;

                QStringList cardNames;
                cardNames.reserve(look.external_card_names_size());
                for (const auto &name : look.external_card_names())
                    cardNames.append(QString::fromUtf8(name.data(), static_cast<int>(name.size())));
                ctx.privateCardLooks.append(std::move(cardNames));
                continue;
            }

            QString logLine = QString::fromStdString(e.log().text());
            if (e.log().has_ability_presentation() && e.log().ability_presentation().has_ability()) {
                const auto &presentation = e.log().ability_presentation();
                logLine = QString::fromStdString(presentation.prefix()) +
                          presentationResolver.resolve(presentation.ability()) +
                          QString::fromStdString(presentation.suffix());
            }
            logLine = logLine.trimmed();
            if (!logLine.isEmpty()) {
                ctx.timeline += logLine + QLatin1Char('\n');
            }
        }
        if (e.has_phase_changed()) {
            applyPhaseChanged(e.phase_changed(), ctx);
        }
        if (e.has_priority_changed()) {
            state->currentPriorityPlayerId = static_cast<int>(e.priority_changed().player_id());
            host->setPriorityPlayerId(state->currentPriorityPlayerId);
            ctx.promptFeed += QStringLiteral("Priority: P%1\n").arg(e.priority_changed().player_id());
            if (state->currentCombatPhase == RuledCombatPhase::DeclareBlockers)
                ctx.combatStateDirty = true;
        }
        if (e.has_stack_pushed()) {
            applyStackPushed(e.stack_pushed(), ctx);
        }
        if (e.has_stack_targets_changed()) {
            applyStackTargetsChanged(e.stack_targets_changed(), ctx);
        }
        if (e.has_stack_resolved()) {
            applyStackResolved(e.stack_resolved(), ctx);
        }
        if (e.has_stack_object_countered()) {
            applyStackObjectCountered(e.stack_object_countered(), ctx);
        }
        if (e.has_stack_object_removed()) {
            applyStackObjectRemoved(e.stack_object_removed(), ctx);
        }
        if (e.has_permanent_moved()) {
            applyPermanentMoved(e.permanent_moved(), ctx);
        }
        if (e.has_trigger_needs_target()) {
            applyTriggerNeedsTarget(e.trigger_needs_target(), ctx);
        }
        if (e.has_trigger_order_required()) {
            applyTriggerOrderRequired(e.trigger_order_required(), ctx);
        }
        if (e.has_resolution_choice_required()) {
            applyResolutionChoiceRequired(e.resolution_choice_required(), ctx);
        }
        if (e.has_resolution_choice_progress()) {
            applyResolutionChoiceProgress(e.resolution_choice_progress());
        }
        if (e.has_cards_revealed()) {
            applyCardsRevealed(e.cards_revealed());
        }
        if (e.has_active_public_reveal_snapshot()) {
            applyActivePublicRevealSnapshot(e.active_public_reveal_snapshot());
        }
        if (e.has_battlefield_object_map()) {
            applyBattlefieldObjectMap(e.battlefield_object_map(), ctx);
        }
        if (e.has_face_down_object_map()) {
            applyFaceDownObjectMap(e.face_down_object_map(), ctx);
        }
        if (e.has_hand_slot_map()) {
            applyHandSlotMap(e.hand_slot_map());
        }
        if (e.has_graveyard_object_map()) {
            applyGraveyardObjectMap(e.graveyard_object_map());
        }
        if (e.has_exile_object_map()) {
            applyExileObjectMap(e.exile_object_map());
        }
        if (e.has_command_zone_object_map()) {
            applyCommandZoneObjectMap(e.command_zone_object_map());
        }
        if (e.has_zone_view()) {
            applyZoneView(e.zone_view(), ctx);
        }
        if (e.has_attackers_declared()) {
            applyAttackersDeclared(e.attackers_declared(), ctx);
        }
        if (e.has_attackers_added()) {
            applyAttackersAdded(e.attackers_added(), ctx);
        }
        if (e.has_attackers_preview()) {
            applyAttackersPreview(e.attackers_preview(), ctx);
        }
        if (e.has_blockers_declared()) {
            applyBlockersDeclared(e.blockers_declared(), ctx);
        }
        if (e.has_blockers_preview()) {
            applyBlockersPreview(e.blockers_preview(), ctx);
        }
        if (e.has_removed_from_combat()) {
            applyRemovedFromCombat(e.removed_from_combat(), ctx);
        }
        if (e.has_life_changed()) {
            applyLifeChanged(e.life_changed(), ctx);
        }
        if (e.has_mana_pool_updated()) {
            applyManaPoolUpdated(e.mana_pool_updated(), ctx);
        }
    }

    const auto lit = batch.legal_by_player().find(host->localPlayerId());
    if (lit != batch.legal_by_player().end()) {
        applyLegalActions(lit->second, ctx);
    } else {
        applyNoLegalActions(preserveCombatCapabilities);
        if (authoritativeSnapshot && ctx.reconcilePublicReveal) {
            state->revokeLocalActionAuthority();
            // Legal entries are recipient-filtered. Retire only stale local priority; a
            // departed recipient must still see another seat's current public priority.
            if (state->currentPriorityPlayerId == host->localPlayerId()) {
                state->currentPriorityPlayerId = -1;
                host->setPriorityPlayerId(-1);
            }
        }
    }
    if (ctx.resolutionPromptSnapshotValid && ctx.resolutionPromptActive &&
        ctx.resolutionPromptDeciderPlayerId == host->localPlayerId() && ctx.resolutionPromptId != 0) {
        const bool stagedExactChoice = state->pendingChoice.has_value() &&
                                       state->pendingChoice->resolutionPromptId == ctx.resolutionPromptId;
        const bool currentEventValidated = ctx.matchingResolutionChoiceSeen &&
                                           (stagedExactChoice || ctx.resolutionChoiceDialogRequested);
        const bool retainedWithoutMatchingChoiceEvent =
            retainSamePrompt && !ctx.matchingResolutionChoiceEventSeen &&
            (!state->pendingChoice.has_value() || stagedExactChoice);
        if (!currentEventValidated && !retainedWithoutMatchingChoiceEvent) {
            state->clearResolutionPromptStaging();
            state->resolutionPromptId = 0;
            state->resolutionPromptSemantics.clear();
        }
    }
    if (state->hasPendingTriggerTarget() && state->pendingChoice.has_value() &&
        !state->pendingChoice->triggerTargets.groups.isEmpty()) {
        state->validTargetsByAbility.insert(
            RuledClientState::abilityTargetKey(state->lastTriggerSourceOid,
                                               static_cast<int>(state->lastTriggerAbilityIndex)),
            state->pendingChoice->triggerTargets);
    }

    const RuledRevealState::Entry *publicRevealChoice = state->reveals.choice();
    ctx.preserveExistingPublicRevealChoice =
        retainSamePrompt && authoritativeSnapshot && ctx.reconcilePublicReveal &&
        !ctx.matchingResolutionChoiceEventSeen && state->pendingChoice.has_value() &&
        state->pendingChoice->kind == RuledClientState::RuledPendingChoice::Kind::ResolutionPick &&
        state->pendingChoice->publicReveal && state->pendingChoice->resolutionPromptId == ctx.resolutionPromptId &&
        ctx.resolutionPromptDeciderPlayerId == host->localPlayerId() && publicRevealChoice &&
        publicRevealChoice->phase == RuledRevealState::Phase::Choice &&
        publicRevealChoice->hasInteractiveChoice();

    finishBatch(ctx);
}

// ---------------------------------------------------------------------------------------
// Per-event-kind appliers
// ---------------------------------------------------------------------------------------

void RuledEventDispatcher::applyPhaseChanged(const ruled::v1::PhaseChanged &pc, BatchContext &ctx)
{
    const ruled::v1::PhaseId prevPhase = state->lastEnginePhaseId;
    state->lastEnginePhaseId = pc.phase_id();
    // CR 510.4: when entering or leaving the first-strike damage substep, notify the prompt
    // widget so it can label the pass button "Combat Damage" while inside the FS step (the
    // next step is regular combat damage).
    const bool wasFsStep = prevPhase == ruled::v1::PHASE_ID_FIRST_STRIKE_DAMAGE;
    const bool isFsStep = state->lastEnginePhaseId == ruled::v1::PHASE_ID_FIRST_STRIKE_DAMAGE;
    if (wasFsStep != isFsStep) {
        emit state->firstStrikeDamageStepActiveChanged(isFsStep);
    }
    // Phase is already reflected by Event_SetActivePhase from the server (toolbar highlight +
    // logSetActivePhase); do not duplicate here.
    // Reaching a new phase guarantees the previous stack emptied.
    state->stackOidOrder.clear();
    state->prototypedStackOids.clear();
    state->stackTargetsByStackOid.clear();
    state->stackTargetReceiptsByStackOid.clear();
    state->stackCopySourceByStackOid.clear();
    state->stackTargetKindByStackAndTargetOid.clear();
    state->stackSourceOidByStackOid.clear();
    state->stackSourceCapturedOidByStackOid.clear();
    state->stackSourceGenerationByStackOid.clear();
    ctx.stackTrackingDirty = true;
    if (host->currentActivePlayerId() != static_cast<int>(pc.active_player_id())) {
        host->setActivePlayerId(static_cast<int>(pc.active_player_id()));
    }
    const int mappedPhase = mapRuledPhaseToToolbarPhase(state->lastEnginePhaseId);
    if (mappedPhase >= 0) {
        host->setToolbarPhase(mappedPhase);
    }
    const RuledCombatPhase combatPhase = mapRuledPhaseToCombatPhase(state->lastEnginePhaseId);
    if (combatPhase == state->currentCombatPhase &&
        state->currentActivePlayerId == static_cast<int>(pc.active_player_id())) {
        return;
    }
    const RuledCombatPhase previousCombatPhase = state->currentCombatPhase;
    state->currentCombatPhase = combatPhase;
    state->currentActivePlayerId = static_cast<int>(pc.active_player_id());
    // Phase transitions reset any local pending selections.
    state->pendingAttackerOids.clear();
    state->pendingAttackAssignments.clear();
    state->attackerAwaitingDefenderOid = 0;
    state->bandBeingFormed = 0;
    state->pendingBlocks.clear();
    state->remoteBlockPreviewPairs.clear();
    state->remoteAttackerPreviewOids.clear();
    state->remoteAttackPreviewAssignments.clear();
    state->stagedBlockerOids.clear();
    // Keep committed block assignments visible/interactive while progressing from declare
    // blockers -> assign combat damage -> combat damage. Clear only when leaving combat.
    if (!isCombatPhase(previousCombatPhase) || !isCombatPhase(combatPhase)) {
        state->committedBlocks.clear();
    }
    if (combatPhase == RuledCombatPhase::DeclareAttackers) {
        state->attackersSubmittedThisStep = false;
    } else if (combatPhase == RuledCombatPhase::DeclareBlockers) {
        state->blockersSubmittedThisStep = false;
    } else if (combatPhase == RuledCombatPhase::None) {
        state->attackersSubmittedThisStep = false;
        state->blockersSubmittedThisStep = false;
    }
    if (combatPhase == RuledCombatPhase::None) {
        state->currentAttackerOids.clear();
        state->currentAttackAssignments.clear();
        state->remoteAttackerPreviewOids.clear();
    }
    ctx.combatStateDirty = true;
}

void RuledEventDispatcher::recordStackTargets(quint32 stackOid,
                                              const google::protobuf::RepeatedPtrField<ruled::v1::TargetRef> &targets)
{
    QVector<quint32> tlist;
    QVector<ruled::v1::TargetRef> receipts;
    tlist.reserve(targets.size());
    for (int ti = 0; ti < targets.size(); ++ti) {
        auto target = targets.Get(ti);
        // Older ordinary casts omit a generation. Capture the already published incarnation
        // once, as the target is published; never rebind it to a later battlefield snapshot.
        if (target.kind() == ruled::v1::TARGET_REF_KIND_PERMANENT &&
            !target.has_expected_zone_change_generation() &&
            state->battlefieldGenerationByOid.contains(target.object_id())) {
            target.set_expected_zone_change_generation(state->battlefieldGenerationByOid.value(target.object_id()));
        }
        receipts.append(target);
        const quint32 targetOid = static_cast<quint32>(target.object_id());
        tlist.append(targetOid);
        RuledTargetItemKind kind = RuledTargetItemKind::Unknown;
        switch (target.kind()) {
            case ruled::v1::TARGET_REF_KIND_PLAYER:
                kind = RuledTargetItemKind::Player;
                break;
            case ruled::v1::TARGET_REF_KIND_PERMANENT:
                kind = RuledTargetItemKind::Battlefield;
                break;
            case ruled::v1::TARGET_REF_KIND_STACK:
                kind = RuledTargetItemKind::Stack;
                break;
            case ruled::v1::TARGET_REF_KIND_GRAVEYARD:
                kind = RuledTargetItemKind::Graveyard;
                break;
            case ruled::v1::TARGET_REF_KIND_EXILE:
                kind = RuledTargetItemKind::Exile;
                break;
            case ruled::v1::TARGET_REF_KIND_UNSPECIFIED:
                break;
        }
        state->latchTargetKind(stackOid, targetOid, kind);
    }
    state->stackTargetsByStackOid.insert(stackOid, tlist);
    state->stackTargetReceiptsByStackOid.insert(stackOid, receipts);
    // CR 608.2b: latch every target that sits in a graveyard *now*, while the choice is still fresh.
    // Do this before the deferred arrow sync classifies the rest. A permanent that later dies
    // retains its latched Battlefield kind.
    for (quint32 targetOid : tlist) {
        if (state->graveyardOidToPlayerId.contains(targetOid)) {
            state->latchTargetKind(stackOid, targetOid, RuledTargetItemKind::Graveyard);
        }
    }
}

void RuledEventDispatcher::applyStackTargetsChanged(const ruled::v1::StackTargetsChanged &changed, BatchContext &ctx)
{
    const quint32 stackOid = changed.object_id();
    const auto previous = state->stackTargetsByStackOid.constFind(stackOid);
    if (previous == state->stackTargetsByStackOid.cend()) {
        return;
    }
    // CR 115.7: the object now has different targets. Their latched kinds belong to the old
    // choice, so retire them before classifying the new one.
    for (const quint32 targetOid : previous.value()) {
        state->stackTargetKindByStackAndTargetOid.remove(RuledClientState::stackTargetKey(stackOid, targetOid));
    }
    recordStackTargets(stackOid, changed.targets());
    ctx.stackTrackingDirty = true;
}

void RuledEventDispatcher::applyStackPushed(const ruled::v1::StackPushed &sp, BatchContext &ctx)
{
    if (sp.prototyped()) {
        state->prototypedStackOids.insert(sp.object_id());
    } else {
        state->prototypedStackOids.remove(sp.object_id());
    }
    if (state->hasPendingChoiceOfKind(RuledClientState::ChoiceKind::SpecialCast) &&
        state->pendingChoice->candidateOids.contains(sp.object_id()))
        state->clearPendingChoiceOfKind(RuledClientState::ChoiceKind::SpecialCast);
    state->stackOidOrder.prepend(sp.object_id());
    if (sp.is_copy() && sp.copy_source_object_id() != 0) {
        state->stackCopySourceByStackOid.insert(sp.object_id(), sp.copy_source_object_id());
    } else {
        state->stackCopySourceByStackOid.remove(sp.object_id());
    }
    // CR 603.3b: a candidate reaching the stack means the ordering prompt has been answered. The
    // deciding client already cleared it in submitTriggerOrder(); this covers every other path to
    // the same fact (a resynced batch, a reconnect) and closes opponents' "waiting" state.
    if (state->triggerOrderCandidateOids.remove(sp.object_id())) {
        state->clearPendingChoiceOfKind(RuledClientState::ChoiceKind::TriggerOrder);
        // Only a *possible* close: a later event in this same batch may raise the next prompt, so
        // the decision is deferred to finishBatch, which reads the settled state.
        ctx.triggerOrderDirty = true;
    }
    recordStackTargets(sp.object_id(), sp.targets());
    RULED_TRACE("client") << "stackPushed: oid=" << sp.object_id() << " cardId=" << QString::fromStdString(sp.card_id())
                          << " isCopy=" << sp.is_copy() << " isTriggered=" << sp.is_triggered() << " annotation='"
                          << QString::fromStdString(sp.ability_annotation()) << "'"
                          << " description='" << QString::fromStdString(sp.description()) << "'"
                          << " -> syntheticCard=" << (sp.card_id().empty() || sp.is_copy())
                          << " (a spell with a card_id expects a REAL CardItem the relay moved onto"
                             " the stack zone; if the stack looks empty, that move is what to check)";
    // Overlay the annotation on the stack card: an ability's text, an X value for an X spell
    // ("X = N", CR 107.3), or the cast face of a multi-face spell (e.g. "Fire" / "Ice").
    QString stackAnnotation = resolvedStackAnnotation(sp, presentationResolver);
    for (int index = 0; index < sp.targets_size(); ++index) {
        const auto &target = sp.targets(index);
        if (target.counter_amount() == 0)
            continue;
        QString name = host->battlefieldCardName(target.object_id());
        if (name.isEmpty())
            name = QObject::tr("Creature %1").arg(index + 1);
        if (!stackAnnotation.isEmpty())
            stackAnnotation += QLatin1Char('\n');
        stackAnnotation += QObject::tr("%1: %2 counters").arg(name).arg(target.counter_amount());
    }
    if (!stackAnnotation.isEmpty()) {
        state->stackAnnotationByOid.insert(sp.object_id(), stackAnnotation);
        std::optional<RuledClientHost::TokenStackIdentity> sourceTokenIdentity;
        if (sp.has_source_token_identity() && !sp.source_token_identity().name().empty()) {
            const auto &published = sp.source_token_identity();
            RuledClientHost::TokenStackIdentity identity;
            identity.name = QString::fromStdString(published.name());
            identity.basePt = QString::fromStdString(published.pt());
            identity.color = QString::fromStdString(published.color());
            identity.manaCost = QString::fromStdString(published.mana_cost());
            identity.manaValue = published.mana_value();
            for (const auto &keyword : published.keywords())
                identity.keywords.append(QString::fromStdString(keyword));
            for (const auto &abilityText : published.ability_texts())
                identity.abilityTexts.append(QString::fromStdString(abilityText));
            sourceTokenIdentity = std::move(identity);
        }
        const int abilityController = sp.has_ability_controller_player_id()
                                          ? sp.ability_controller_player_id() : -1;
        if (sp.card_id().empty() && sp.has_ability_source() && sp.ability_source().object_id() != 0) {
            state->stackSourceCapturedOidByStackOid.insert(sp.object_id(), sp.ability_source().object_id());
            state->stackSourceGenerationByStackOid.insert(sp.object_id(), sp.ability_source().zone_change_generation());
        }
        // Abilities (no card_id) and spell copies (is_copy) both lack a physical CardItem on the
        // stack and need a synthetic one. A normal spell (non-empty card_id, not a copy) already
        // has a real card.
        if (sp.is_copy()) {
            // A copy can itself be an ability and therefore have an empty card_id.
            state->clearPendingChoiceOfKind(RuledClientState::ChoiceKind::CopyTarget);
            const auto srcOid = static_cast<quint32>(sp.copy_source_object_id());
            const QString copySetName = srcOid != 0 ? host->stackCardProviderId(srcOid) : QString{};
            const QString copyDisplayName =
                QString::fromStdString(sp.card_display_name().empty() ? sp.description() : sp.card_display_name());
            host->createSyntheticStackCard(sp.object_id(), copyDisplayName, abilityController, copySetName,
                                           sourceTokenIdentity);
            if (!sp.card_id().empty() && srcOid != 0 && !state->stackOidOrder.contains(srcOid) &&
                state->stackTargetsByStackOid.contains(srcOid)) {
                state->stackOidOrder.insert(1, srcOid);
            }
        } else if (sp.card_id().empty() && !sp.face_down()) {
            // CR 708.4: a face-down spell has a real (face-down) card the relay moved onto the
            // stack; only abilities need a synthetic card.
            // A *triggered* ability reaching the stack means its target was chosen and is no
            // longer pending. An activated ability also has an empty card_id, and must not clear
            // the prompt: paying a sacrifice cost queues a dies trigger whose prompt would then be
            // wiped by the very ability that caused it, stranding the player with no way to answer.
            if (sp.is_triggered()) {
                state->clearPendingChoiceOfKind(RuledClientState::ChoiceKind::TriggerTarget);
                state->clearPendingChoiceOfKind(RuledClientState::ChoiceKind::TriggerMode);
            }
            host->createSyntheticStackCard(sp.object_id(), QString::fromStdString(sp.description()),
                                           abilityController, {}, sourceTokenIdentity);
        }
    }
    ctx.stackTrackingDirty = true;
}

void RuledEventDispatcher::applyStackResolved(const ruled::v1::StackResolved &sr, BatchContext &ctx)
{
    const quint32 rid = sr.object_id();
    retireStackObject(rid, ctx);
    RULED_TRACE("client") << "stackResolved: oid=" << rid << " destination=" << static_cast<int>(sr.destination())
                          << " (1=graveyard 2=battlefield 3=exile 4=library) stackOidOrderRemaining="
                          << state->stackOidOrder.size()
                          << " — the physical card is moved by the RELAY, not here; this line only"
                             " confirms the client saw the resolve";
}

void RuledEventDispatcher::applyCardsRevealed(const ruled::v1::CardsRevealed &reveal)
{
    state->reveals.publish(reveal);
}

void RuledEventDispatcher::applyActivePublicRevealSnapshot(const ruled::v1::ActivePublicRevealSnapshot &snapshot)
{
    state->reveals.applyActiveSnapshot(snapshot);
}

void RuledEventDispatcher::applyStackObjectCountered(const ruled::v1::StackObjectCountered &countered,
                                                     BatchContext &ctx)
{
    const quint32 objectId = countered.object_id();
    retireStackObject(objectId, ctx);
    RULED_TRACE("client") << "stackObjectCountered: oid=" << objectId
                          << " stackOidOrderRemaining=" << state->stackOidOrder.size();
}

void RuledEventDispatcher::applyStackObjectRemoved(const ruled::v1::StackObjectRemoved &removed,
                                                   BatchContext &ctx)
{
    retireStackObject(removed.object_id(), ctx);
}

void RuledEventDispatcher::applyPermanentMoved(const ruled::v1::PermanentMoved &moved, BatchContext &ctx)
{
    const quint32 objectId = moved.object_id();
    // An effect may move a physical spell directly from Stack. Such a move is neither a resolve
    // nor a counter, so the ordinary stack-exit events do not apply. The exact OID in the public
    // physical-move event is sufficient to retire only its client stack and target bookkeeping.
    if (state->stackOidOrder.contains(objectId)) {
        retireStackObject(objectId, ctx);
    }
}

void RuledEventDispatcher::retireStackObject(quint32 objectId, BatchContext &ctx)
{
    const quint32 rid = objectId;
    const QVector<quint32> spellTargets = state->stackTargetsByStackOid.value(rid);
    state->stackOidOrder.removeOne(rid);
    state->stackTargetsByStackOid.remove(rid);
    state->stackTargetReceiptsByStackOid.remove(rid);
    state->stackCopySourceByStackOid.remove(rid);
    for (quint32 t : spellTargets) {
        state->stackTargetKindByStackAndTargetOid.remove(RuledClientState::stackTargetKey(rid, t));
    }
    state->stackAnnotationByOid.remove(rid);
    state->prototypedStackOids.remove(rid);
    state->stackSourceOidByStackOid.remove(rid);
    state->stackSourceCapturedOidByStackOid.remove(rid);
    state->stackSourceGenerationByStackOid.remove(rid);
    host->removeSyntheticStackCard(rid);
    ctx.stackTrackingDirty = true;
}

void RuledEventDispatcher::applyTriggerNeedsTarget(const ruled::v1::TriggerNeedsTarget &tnt, BatchContext &ctx)
{
    // Stack bookkeeping, recorded on every client (see RuledClientState::lastTriggerSourceOid).
    state->lastTriggerSourceOid = tnt.source_permanent_id();
    state->lastTriggerAbilityIndex = tnt.ability_index();
    state->lastTriggerControllerPlayerId = static_cast<int>(tnt.controller_player_id());
    const QString abilityText = tnt.has_ability_presentation()
                                    ? presentationResolver.resolve(tnt.ability_presentation())
                                    : QString::fromStdString(tnt.ability_text());
    // Only the controller parks the choice, so that only they can send ChooseTriggerTarget.
    if (state->lastTriggerControllerPlayerId == host->localPlayerId()) {
        RuledClientState::RuledPendingChoice choice;
        choice.kind = tnt.modes_size() > 0 ? RuledClientState::ChoiceKind::TriggerMode
                                           : RuledClientState::ChoiceKind::TriggerTarget;
        choice.promptText = abilityText;
        choice.mayDecline = tnt.may_decline();
        if (tnt.has_targets()) {
            choice.triggerTargets = parseSpellTargets(tnt.targets());
        }
        for (const auto &mode : tnt.modes()) {
            RuledChoiceOption option;
            option.index = static_cast<int>(mode.mode_index());
            option.label = mode.has_presentation() ? presentationResolver.resolve(mode.presentation())
                                                   : QString::fromStdString(mode.label());
            option.enabled = mode.selectable();
            option.needsTarget = mode.needs_target();
            if (mode.has_targets()) {
                option.targets = parseSpellTargets(mode.targets());
            }
            choice.choiceOptions.append(option);
        }
        choice.triggerModeOffer = choice.choiceOptions;
        choice.triggerMinModes = static_cast<int>(tnt.min_modes());
        choice.triggerMaxModes = std::max(1, static_cast<int>(tnt.max_modes()));
        if (tnt.modes_size() > 0 && choice.triggerMinModes == 0 && tnt.max_modes() > 0) {
            choice.choiceOptions.append({RuledClientState::TriggerModesDone, QObject::tr("Choose no mode"), true});
        }
        const int minModes = choice.triggerMinModes;
        const int maxModes = choice.triggerMaxModes;
        state->setPendingChoice(std::move(choice));
        if (tnt.modes_size() == 0) {
            ctx.promptFeed += QStringLiteral("Choose a target for “%1”.\n").arg(abilityText);
        } else if (maxModes == 1) {
            ctx.promptFeed += QStringLiteral("Choose a mode for “%1”.\n").arg(abilityText);
        } else {
            ctx.promptFeed +=
                QStringLiteral("Choose %1–%2 modes for “%3”.\n").arg(minModes).arg(maxModes).arg(abilityText);
        }
    } else {
        state->choiceWaitingPlayerId = state->lastTriggerControllerPlayerId;
        state->clearPendingChoiceOfKind(RuledClientState::ChoiceKind::TriggerTarget);
        state->clearPendingChoiceOfKind(RuledClientState::ChoiceKind::TriggerMode);
    }
    emit state->triggerNeedsTarget(abilityText);
}

void RuledEventDispatcher::applyTriggerOrderRequired(const ruled::v1::TriggerOrderRequired &tor, BatchContext &ctx)
{
    using PendingChoice = RuledClientState::RuledPendingChoice;
    using ChoiceKind = RuledClientState::ChoiceKind;

    // Recorded on every client: which abilities triggered is public, so an opponent can be told
    // what is being decided even though only the decider can answer.
    QVector<RuledTriggerOrderCandidate> candidates;
    candidates.reserve(tor.candidates_size());
    for (const auto &c : tor.candidates()) {
        RuledTriggerOrderCandidate candidate;
        candidate.oid = c.trigger_object_id();
        candidate.sourceOid = c.source_permanent_id();
        candidate.cardName = QString::fromStdString(c.source_card_name());
        candidate.abilityText = c.has_ability_presentation() ? presentationResolver.resolve(c.ability_presentation())
                                                             : QString::fromStdString(c.ability_text());
        candidates.append(candidate);
    }
    state->triggerOrderCandidateOids.clear();
    for (const auto &candidate : candidates) {
        state->triggerOrderCandidateOids.insert(candidate.oid);
    }

    const bool isDecider = static_cast<int>(tor.deciding_player_id()) == host->localPlayerId();
    if (isDecider) {
        PendingChoice choice;
        choice.kind = ChoiceKind::TriggerOrder;
        choice.promptText =
            QStringLiteral("Choose which of %1 triggers goes on the stack next.").arg(candidates.size());
        choice.orderCandidates = candidates;
        // Index ids: the popup is a ZoneViewWidget over synthetic cards, which identifies a card by
        // an int, so each candidate gets its position and maps back to its trigger oid.
        for (int i = 0; i < candidates.size(); ++i) {
            choice.orderCardIdToOid.insert(i, candidates[i].oid);
        }
        state->setPendingChoice(std::move(choice));
        ctx.promptFeed += QStringLiteral("Click the triggered ability to put on the stack next "
                                         "(%1 left) — what you pick first resolves last.\n")
                              .arg(candidates.size());
    } else {
        state->choiceWaitingPlayerId = static_cast<int>(tor.deciding_player_id());
        state->clearPendingChoiceOfKind(ChoiceKind::TriggerOrder);
        ctx.promptFeed +=
            QStringLiteral("Waiting: opponent is ordering %1 simultaneous triggers.\n").arg(candidates.size());
    }
    ctx.triggerOrderDirty = true;
}

void RuledEventDispatcher::applyResolutionChoiceRequired(const ruled::v1::ResolutionChoiceRequired &rcr,
                                                         BatchContext &ctx)
{
    using PendingChoice = RuledClientState::RuledPendingChoice;
    using ChoiceKind = RuledClientState::ChoiceKind;

    // Tier-3 custom resolution paused for a player choice (CR 608). Public reveal information is
    // processed below for every RCR, but only the exact final prompt in the batch snapshot may
    // become actionable.
    const bool isDecider = static_cast<int>(rcr.deciding_player_id()) == host->localPlayerId();
    const bool isPublicReveal = rcr.has_public_reveal();
    const bool matchesActivePrompt = ctx.resolutionPromptSnapshotValid && ctx.resolutionPromptActive &&
                                     static_cast<int>(rcr.deciding_player_id()) ==
                                         ctx.resolutionPromptDeciderPlayerId &&
                                     isDecider && ctx.resolutionPromptId != 0 &&
                                     rcr.resolution_prompt_id() == ctx.resolutionPromptId;
    if (matchesActivePrompt) {
        // Record identity before validating metadata. A malformed exact offer must fail closed
        // rather than falling back to a previously staged copy of this same prompt.
        ctx.matchingResolutionChoiceEventSeen = true;
        ctx.matchingResolutionChoiceSeen = false;
        // If multiple same-prompt events occur in one batch, only the last one may authorize a
        // reveal choice. An earlier accepted event cannot mask a later malformed offer.
        ctx.publicRevealSeen = false;
    }
    bool promptSemanticsValid = true;
    if (matchesActivePrompt) {
        const std::string semantics = resolutionChoiceSemantics(rcr);
        if (!state->resolutionPromptSemantics.empty() && state->resolutionPromptSemantics != semantics) {
            qWarning() << "Rejecting changed semantics for an unchanged resolution prompt ID";
            // The final snapshot remains an authoritative active local prompt. Only this
            // same-ID offer is invalid, so preserve the blocker while retiring its usable ID.
            state->resolutionPromptId = 0;
            state->resolutionPromptSemantics.clear();
            state->choiceWaitingPlayerId = -1;
            state->clearResolutionPromptStaging();
            ctx.resolutionPromptId = 0;
            promptSemanticsValid = false;
        } else {
            state->resolutionPromptSemantics = semantics;
        }
    }
    QHash<quint32, QPair<int, quint64>> acceptedSelections;
    bool acceptedSelectionsValid = true;
    for (const auto &selection : rcr.accepted_permanent_selections()) {
        const quint32 oid = selection.object_id();
        if (oid == 0 || acceptedSelections.contains(oid) || selection.selecting_player_id() < 0) {
            acceptedSelectionsValid = false;
            break;
        }
        acceptedSelections.insert(oid, qMakePair(static_cast<int>(selection.selecting_player_id()),
                                                  selection.zone_change_generation()));
    }
    if (!acceptedSelectionsValid) {
        qWarning() << "Rejecting malformed public accepted-permanent selections";
        acceptedSelections.clear();
    }
    if (state->acceptedSacrificeSelectionSourceOid != rcr.source_object_id() ||
        state->acceptedSacrificeSelectionByOid != acceptedSelections) {
        state->acceptedSacrificeSelectionSourceOid = rcr.source_object_id();
        state->acceptedSacrificeSelectionByOid = std::move(acceptedSelections);
        emit state->acceptedSacrificeSelectionsChanged();
    }
    const bool publicRevealPickKind = isPublicRevealCardPickKind(rcr.choice_kind());
    bool publicRevealReceiptUsable = false;
    if (isPublicReveal) {
        const auto &reveal = rcr.public_reveal();
        const QString revealId = QString::fromStdString(reveal.reveal_id());
        if (!publicRevealReceiptShapeValid(reveal)) {
            qWarning() << "Ignoring malformed ruled public reveal receipt";
        } else if (state->reveals.entries().contains(revealId)) {
            publicRevealReceiptUsable = state->reveals.matchesReceipt(reveal);
            if (!publicRevealReceiptUsable)
                qWarning() << "Ignoring a public reveal receipt that conflicts with its immutable occurrence";
        } else if (matchesActivePrompt && publicRevealPickKind) {
            // Keep a valid local card offer atomic: beginChoice publishes the receipt and
            // installs its candidate IDs under one change notification after all metadata passes.
            publicRevealReceiptUsable = true;
        } else {
            const bool newReveal = state->reveals.publish(reveal);
            publicRevealReceiptUsable = newReveal;
            if (newReveal) {
                QStringList names;
                for (const auto &card : reveal.cards())
                    names.append(QString::fromStdString(card.card_name()));
                ctx.timeline += QStringLiteral("P%1 reveals: %2.\n")
                                    .arg(reveal.zone_owner_player_id())
                                    .arg(names.join(QStringLiteral(", ")));
            }
        }
    }
    const auto publishPublicRevealForDisplay = [&] {
        if (!isPublicReveal || !publicRevealReceiptShapeValid(rcr.public_reveal()))
            return;
        const auto &reveal = rcr.public_reveal();
        const QString revealId = QString::fromStdString(reveal.reveal_id());
        if (state->reveals.entries().contains(revealId))
            return;
        if (!state->reveals.publish(reveal))
            return;
        QStringList names;
        for (const auto &card : reveal.cards())
            names.append(QString::fromStdString(card.card_name()));
        ctx.timeline += QStringLiteral("P%1 reveals: %2.\n")
                            .arg(reveal.zone_owner_player_id())
                            .arg(names.join(QStringLiteral(", ")));
    };
    if (!matchesActivePrompt || !promptSemanticsValid) {
        publishPublicRevealForDisplay();
        return;
    }
    ctx.promptFeed += QString::fromStdString(rcr.prompt_text()) + QStringLiteral("\n");

    if (!ruledTokenChoiceMetadataValid(rcr) || rcr.min() > rcr.max() || !selectionTotalShapeValid(rcr) ||
        (rcr.selection_alternatives_size() > 0 &&
         ((rcr.choice_kind() != ruled::v1::CHOICE_KIND_HAND_CARDS &&
           rcr.choice_kind() != ruled::v1::CHOICE_KIND_LIBRARY_SEARCH &&
           rcr.choice_kind() != ruled::v1::CHOICE_KIND_GRAVEYARD_CARDS) ||
          rcr.candidate_object_ids_size() != rcr.candidate_server_card_ids_size() ||
          (rcr.choice_kind() != ruled::v1::CHOICE_KIND_HAND_CARDS &&
           rcr.candidate_names_size() != rcr.candidate_object_ids_size())))) {
        qWarning() << "Rejecting ruled choice with invalid selection metadata";
        publishPublicRevealForDisplay();
        return;
    }

    if (rcr.choice_kind() == ruled::v1::CHOICE_KIND_REPLACEMENT_EFFECT) {
        if (rcr.min() != 1 || rcr.max() != 1 || rcr.ordered() || rcr.replacement_options_size() == 0 ||
            rcr.replacement_options_size() != rcr.candidate_object_ids_size()) {
            qWarning() << "Rejecting malformed replacement-effect images";
            return;
        }
        PendingChoice choice;
        choice.kind = ChoiceKind::ReplacementEffect;
        choice.promptText = QString::fromStdString(rcr.prompt_text());
        QSet<quint32> ids;
        for (int i = 0; i < rcr.replacement_options_size(); ++i) {
            const auto &option = rcr.replacement_options(i);
            if (option.application_id() != rcr.candidate_object_ids(i) || ids.contains(option.application_id()) ||
                option.effect_summary().empty()) {
                qWarning() << "Rejecting inconsistent replacement-effect images";
                return;
            }
            ids.insert(option.application_id());
            choice.replacementOptions.append(option);
        }
        state->setPendingChoice(std::move(choice));
        ctx.matchingResolutionChoiceSeen = true;
        ctx.replacementEffectSeen = true;
        ctx.combatStateDirty = true;
        return;
    }

    if (isPublicReveal && publicRevealPickKind) {
        const auto &reveal = rcr.public_reveal();
        if (!publicRevealReceiptUsable || rcr.ordered() ||
            rcr.max() > static_cast<uint32_t>(std::numeric_limits<int>::max())) {
            qWarning() << "Rejecting a public reveal choice without an exact current receipt";
            publishPublicRevealForDisplay();
            return;
        }
        QVector<int> idsByRevealIndex;
        if (!mapPublicRevealCandidates(rcr, idsByRevealIndex)) {
            qWarning() << "Rejecting public reveal candidates with ambiguous physical bindings";
            publishPublicRevealForDisplay();
            return;
        }
        int selectableCount = rcr.candidate_object_ids_size();
        if (rcr.candidate_selectable_size() > 0) {
            selectableCount = static_cast<int>(
                std::count(rcr.candidate_selectable().cbegin(), rcr.candidate_selectable().cend(), true));
        }
        // max is an upper bound, so it may exceed the available candidate count. The engine
        // still offers every legal size from min through the available count; only an impossible
        // minimum must fail closed here.
        if (rcr.min() > static_cast<uint32_t>(selectableCount)) {
            qWarning() << "Rejecting public reveal choice with impossible cardinality";
            publishPublicRevealForDisplay();
            return;
        }
        PendingChoice pick;
        pick.kind = ChoiceKind::ResolutionPick;
        pick.pickZone = PickZone::Revealed;
        pick.publicReveal = true;
        pick.min = static_cast<int>(rcr.min());
        pick.mayDecline = rcr.min() == 0;
        pick.max = static_cast<int>(rcr.max());
        pick.uniqueNames = rcr.unique_names();
        pick.promptText = QString::fromStdString(rcr.prompt_text());
        pick.viewTitle = tr("Revealed cards");
        pick.hasSelectableRestriction = rcr.candidate_selectable_size() > 0;
        for (int i = 0; i < rcr.candidate_names_size(); ++i) {
            const int id = rcr.candidate_server_card_ids(i);
            const QString name = QString::fromStdString(rcr.candidate_names(i));
            pick.candidateNames.append(name);
            pick.serverCardIdToOid.insert(id, rcr.candidate_object_ids(i));
            pick.serverCardIdToName.insert(id, name);
            if (pick.hasSelectableRestriction && rcr.candidate_selectable(i))
                pick.selectableServerCardIds.insert(id);
        }
        if (!parseSelectionAlternatives(rcr, pick)) {
            publishPublicRevealForDisplay();
            return;
        }
        const bool newReveal = !state->reveals.entries().contains(QString::fromStdString(reveal.reveal_id()));
        if (!state->reveals.beginChoice(reveal, idsByRevealIndex)) {
            qWarning() << "Rejecting reused or invalid public reveal choice identity";
            publishPublicRevealForDisplay();
            return;
        }
        if (newReveal) {
            QStringList names;
            for (const auto &card : reveal.cards())
                names.append(QString::fromStdString(card.card_name()));
            ctx.timeline += QStringLiteral("P%1 reveals: %2.\n")
                                .arg(reveal.zone_owner_player_id())
                                .arg(names.join(QStringLiteral(", ")));
        }
        state->setPendingChoice(std::move(pick));
        ctx.matchingResolutionChoiceSeen = true;
        ctx.publicRevealSeen = true;
        emit state->resolutionHandPickUiChanged(static_cast<int>(rcr.min()), 0);
        emit state->combatStateChanged();
        return;
    }

    if (rcr.choice_kind() == ruled::v1::CHOICE_KIND_RESOLUTION_BRANCH) {
        if (isPublicReveal && !publicRevealReceiptUsable) {
            qWarning() << "Rejecting a public reveal branch without an exact current receipt";
            publishPublicRevealForDisplay();
            return;
        }
        PendingChoice choice;
        choice.kind = ChoiceKind::ResolutionBranch;
        choice.promptText = QString::fromStdString(rcr.prompt_text());
        choice.mayDecline = rcr.min() == 0;
        bool anySearchZones = false;
        bool malformedSearchZones = false;
        for (const auto &branch : rcr.resolution_branches()) {
            RuledChoiceOption option;
            option.index = static_cast<int>(branch.branch_index());
            const QString branchLabel = QString::fromStdString(branch.label());
            const bool hasGenericFallback = branchLabel.startsWith(QStringLiteral("Choice ("));
            // Engine summaries keep sibling branches distinct when they share one Oracle line.
            option.label = branch.has_presentation() && (branchLabel.isEmpty() || hasGenericFallback)
                               ? presentationResolver.resolve(branch.presentation())
                               : branchLabel;
            option.enabled = branch.selectable();
            for (const int rawZone : branch.search_zones()) {
                if (rawZone != ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_HAND &&
                    rawZone != ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_GRAVEYARD &&
                    rawZone != ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_LIBRARY) {
                    malformedSearchZones = true;
                    break;
                }
                if (option.searchZones.contains(rawZone)) {
                    malformedSearchZones = true;
                    break;
                }
                option.searchZones.insert(rawZone);
            }
            anySearchZones = anySearchZones || !option.searchZones.isEmpty();
            choice.choiceOptions.append(option);
        }
        if (malformedSearchZones ||
            (anySearchZones &&
             std::any_of(choice.choiceOptions.cbegin(), choice.choiceOptions.cend(),
                         [](const RuledChoiceOption &option) { return option.searchZones.isEmpty(); }))) {
            qWarning() << "Rejecting malformed ruled search-zone branches";
            return;
        }
        state->setPendingChoice(std::move(choice));
        ctx.matchingResolutionChoiceSeen = true;
        emit state->combatStateChanged();
        return;
    }

    if (rcr.choice_kind() == ruled::v1::CHOICE_KIND_MANA_PAYMENT) {
        if ((rcr.variable_mana_contribution() &&
             (rcr.waterbend() || rcr.generic_mana_cost() != 0 || !rcr.mana_cost().empty())) ||
            (rcr.variable_mana_may_decline() && !rcr.variable_mana_contribution())) {
            qWarning() << "Rejecting malformed variable mana contribution choice";
            return;
        }
        PendingChoice payment;
        payment.kind = ChoiceKind::ResolutionPayment;
        payment.waterbend = rcr.waterbend();
        payment.variableManaContribution = rcr.variable_mana_contribution();
        payment.variableManaMayDecline = rcr.variable_mana_may_decline();
        payment.paymentSourceOid = rcr.source_object_id();
        payment.promptText = QString::fromStdString(rcr.prompt_text());
        payment.genericManaCost = static_cast<int>(rcr.generic_mana_cost());
        payment.paymentCurrentlyLegal = rcr.payment_currently_legal();
        payment.manaCost = QString::fromStdString(rcr.mana_cost());
        state->setPendingChoice(std::move(payment));
        ctx.matchingResolutionChoiceSeen = true;
        emit state->resolutionPaymentUiChanged(true);
        emit state->combatStateChanged();
        return;
    }

    if (rcr.choice_kind() == ruled::v1::CHOICE_KIND_CARD_NAME) {
        if (rcr.min() != 1 || rcr.max() != 1 || rcr.candidate_object_ids_size() != 0) {
            qWarning() << "Rejecting malformed card name choice";
            return;
        }
        PendingChoice choice;
        choice.kind = ChoiceKind::CardName;
        choice.promptText = QString::fromStdString(rcr.prompt_text());
        state->setPendingChoice(std::move(choice));
        ctx.matchingResolutionChoiceSeen = true;
        emit state->combatStateChanged();
        return;
    }

    if (rcr.choice_kind() == ruled::v1::CHOICE_KIND_ATTACKING_TOKEN_DEFENDER) {
        if (rcr.min() != 1 || rcr.max() != 1 || rcr.combat_defender_options_size() <= 0) {
            qWarning() << "Rejecting malformed attacking-token defender choice";
            return;
        }
        PendingChoice choice;
        choice.kind = ChoiceKind::AttackingTokenDefender;
        choice.promptText = QString::fromStdString(rcr.prompt_text());
        for (const auto &option : rcr.combat_defender_options()) {
            if (!option.has_defender() || (option.defender().kind() != ruled::v1::TARGET_REF_KIND_PLAYER &&
                                           option.defender().kind() != ruled::v1::TARGET_REF_KIND_PERMANENT)) {
                qWarning() << "Rejecting malformed attacking-token defender option";
                return;
            }
            choice.combatDefenderOptions.append(option);
        }
        state->setPendingChoice(std::move(choice));
        ctx.matchingResolutionChoiceSeen = true;
        emit state->combatStateChanged();
        return;
    }

    if (rcr.choice_kind() == ruled::v1::CHOICE_KIND_PROLIFERATE) {
        const int objectCount = rcr.candidate_object_ids_size();
        const int playerCount = rcr.candidate_player_ids_size();
        QSet<quint32> objectIds;
        QSet<int> playerIds;
        bool valid = rcr.min() == 0 && rcr.max() > 0 && !rcr.ordered() && !rcr.unique_names() &&
                     objectCount == rcr.candidate_names_size() && objectCount + playerCount == rcr.max() &&
                     rcr.candidate_card_ids_size() == 0 && rcr.candidate_server_card_ids_size() == 0 &&
                     rcr.candidate_source_zones_size() == 0 && rcr.candidate_selectable_size() == 0;
        for (const auto objectId : rcr.candidate_object_ids()) {
            valid = valid && !objectIds.contains(objectId);
            objectIds.insert(objectId);
        }
        for (const int playerId : rcr.candidate_player_ids()) {
            valid = valid && playerId >= 0 && !playerIds.contains(playerId);
            playerIds.insert(playerId);
        }
        if (!valid) {
            qWarning() << "Rejecting malformed Proliferate choice metadata";
            return;
        }
        PendingChoice choice;
        choice.kind = ChoiceKind::Proliferate;
        choice.promptText = QString::fromStdString(rcr.prompt_text());
        choice.mayDecline = true;
        choice.min = 0;
        choice.max = static_cast<int>(rcr.max());
        for (const auto objectId : rcr.candidate_object_ids()) {
            choice.candidateOids.append(objectId);
        }
        for (const auto playerId : rcr.candidate_player_ids()) {
            choice.candidatePlayerIds.append(static_cast<quint32>(playerId));
        }
        state->setPendingChoice(std::move(choice));
        ctx.matchingResolutionChoiceSeen = true;
        return;
    }

    const bool isEmptyLibrarySearch = rcr.choice_kind() == ruled::v1::CHOICE_KIND_LIBRARY_SEARCH &&
                                      rcr.candidate_object_ids_size() == 0 && rcr.min() == 0;
    // Entry reveal must offer the same optional choice even when a private hand has no match.
    const bool isEmptyOptionalHandPick =
        rcr.choice_kind() == ruled::v1::CHOICE_KIND_HAND_CARDS && rcr.candidate_object_ids_size() == 0 &&
        rcr.min() == 0 && rcr.max() >= 1 && rcr.max() <= 7 && !rcr.ordered() && !rcr.unique_names() &&
        !rcr.has_public_reveal() && rcr.candidate_card_ids_size() == 0 && rcr.candidate_names_size() == 0 &&
        rcr.candidate_server_card_ids_size() == 0 && rcr.candidate_selectable_size() == 0 &&
        rcr.candidate_source_zones_size() == 0 && rcr.candidate_player_ids_size() == 0 &&
        rcr.candidate_token_identities_size() == 0 && rcr.selection_slots_size() == 0 &&
        rcr.replacement_options_size() == 0 && rcr.accepted_permanent_selections_size() == 0 &&
        rcr.selection_alternatives_size() == 0 && rcr.resolution_branches_size() == 0 &&
        rcr.combat_defender_options_size() == 0 && !rcr.waterbend() && !rcr.variable_mana_contribution() &&
        rcr.generic_mana_cost() == 0 && !rcr.payment_currently_legal() && rcr.mana_cost().empty();
    const bool isEmptyOptionalSpecialCast =
        rcr.choice_kind() == ruled::v1::CHOICE_KIND_SPECIAL_CAST && rcr.candidate_object_ids_size() == 0 &&
        rcr.min() == 0 && rcr.max() == 1 && !rcr.ordered() && !rcr.unique_names() &&
        !rcr.has_public_reveal() && rcr.candidate_card_ids_size() == 0 && rcr.candidate_names_size() == 0 &&
        rcr.candidate_server_card_ids_size() == 0 && rcr.candidate_selectable_size() == 0 &&
        rcr.candidate_source_zones_size() == 0 && rcr.candidate_player_ids_size() == 0 &&
        rcr.candidate_token_identities_size() == 0 && rcr.selection_slots_size() == 0 &&
        rcr.replacement_options_size() == 0 && rcr.accepted_permanent_selections_size() == 0 &&
        rcr.selection_alternatives_size() == 0 && rcr.resolution_branches_size() == 0 &&
        rcr.combat_defender_options_size() == 0 && !rcr.waterbend() && !rcr.variable_mana_contribution() &&
        rcr.generic_mana_cost() == 0 && !rcr.payment_currently_legal() && rcr.mana_cost().empty();
    const bool isTypedTargetChoice = rcr.choice_kind() == ruled::v1::CHOICE_KIND_TARGET_OBJECTS &&
                                     (rcr.min() == 0 || rcr.min() == 1) && rcr.max() == 1;
    if (rcr.candidate_object_ids_size() <= 0 && !isEmptyLibrarySearch && !isEmptyOptionalHandPick &&
        !isTypedTargetChoice && !isEmptyOptionalSpecialCast) {
        return;
    }

    // CR 707.10c copy retargeting is one optional typed occurrence at a time; changing a target
    // (CR 115.7a) is one mandatory occurrence. Preserve player candidates in their separate
    // identity domain, and keep the empty Keep Original answer actionable even when no legal new
    // target exists. A mandatory choice with nothing to pick is malformed.
    if (isTypedTargetChoice) {
        const int objectCount = rcr.candidate_object_ids_size();
        QSet<quint32> objectIds;
        QSet<int> playerIds;
        bool valid = !rcr.ordered() && !rcr.unique_names() &&
                     (rcr.min() == 0 || objectCount + rcr.candidate_player_ids_size() > 0) &&
                     rcr.candidate_card_ids_size() == objectCount && rcr.candidate_names_size() == objectCount &&
                     rcr.candidate_server_card_ids_size() == 0 && rcr.candidate_source_zones_size() == 0 &&
                     rcr.candidate_selectable_size() == 0 && rcr.candidate_token_identities_size() == 0 &&
                     rcr.selection_alternatives_size() == 0 && rcr.resolution_branches_size() == 0 &&
                     rcr.combat_defender_options_size() == 0;
        for (const auto objectId : rcr.candidate_object_ids()) {
            valid = valid && objectId != 0 && !objectIds.contains(objectId);
            objectIds.insert(objectId);
        }
        for (const auto playerId : rcr.candidate_player_ids()) {
            valid = valid && playerId >= 0 && !playerIds.contains(playerId);
            playerIds.insert(playerId);
        }
        if (!valid) {
            qWarning() << "Rejecting malformed typed target candidates";
            return;
        }
        PendingChoice choice;
        choice.kind = ChoiceKind::CopyTarget;
        choice.min = static_cast<int>(rcr.min());
        choice.max = 1;
        choice.promptText = QString::fromStdString(rcr.prompt_text());
        choice.mayDecline = rcr.min() == 0;
        if (choice.mayDecline) {
            choice.emptyChoiceActionLabel = tr("Keep original target");
        }
        for (const auto objectId : rcr.candidate_object_ids()) {
            choice.candidateOids.append(objectId);
        }
        for (const auto playerId : rcr.candidate_player_ids()) {
            choice.candidatePlayerIds.append(static_cast<quint32>(playerId));
        }
        state->setPendingChoice(std::move(choice));
        ctx.matchingResolutionChoiceSeen = true;
        return;
    }

    if (rcr.choice_kind() == ruled::v1::CHOICE_KIND_TARGET_OBJECTS ||
        rcr.choice_kind() == ruled::v1::CHOICE_KIND_PERMANENT_OBJECTS ||
        rcr.choice_kind() == ruled::v1::CHOICE_KIND_COST_OBJECTS ||
        rcr.choice_kind() == ruled::v1::CHOICE_KIND_COPY_SOURCE ||
        rcr.choice_kind() == ruled::v1::CHOICE_KIND_LEGEND_KEEP ||
        rcr.choice_kind() == ruled::v1::CHOICE_KIND_AURA_PERMANENT ||
        rcr.choice_kind() == ruled::v1::CHOICE_KIND_AURA_PLAYER ||
        rcr.choice_kind() == ruled::v1::CHOICE_KIND_BATTLE_PROTECTOR) {
        // Click-to-select on the battlefield rather than a modal list:
        //   TARGET_OBJECTS — CR 707.10c, the controller of a spell copy may redirect its targets.
        //   LEGEND_KEEP    — CR 704.5j, the controller clicks the legend to KEEP; the rest are
        //                    sacrificed.
        PendingChoice choice;
        if (rcr.choice_kind() == ruled::v1::CHOICE_KIND_COST_OBJECTS) {
            choice.kind = ChoiceKind::CostObjects;
            choice.min = static_cast<int>(rcr.min());
            choice.max = static_cast<int>(rcr.max());
        } else if (rcr.choice_kind() == ruled::v1::CHOICE_KIND_PERMANENT_OBJECTS) {
            choice.kind = ChoiceKind::PermanentChoice;
            choice.min = static_cast<int>(rcr.min());
            choice.max = static_cast<int>(rcr.max());
        } else if (rcr.choice_kind() == ruled::v1::CHOICE_KIND_LEGEND_KEEP) {
            choice.kind = ChoiceKind::LegendKeep;
        } else if (rcr.choice_kind() == ruled::v1::CHOICE_KIND_COPY_SOURCE) {
            choice.kind = ChoiceKind::CopySource;
        } else if (rcr.choice_kind() == ruled::v1::CHOICE_KIND_AURA_PERMANENT) {
            choice.kind = ChoiceKind::AuraPermanent;
        } else if (rcr.choice_kind() == ruled::v1::CHOICE_KIND_AURA_PLAYER) {
            choice.kind = ChoiceKind::AuraPlayer;
        } else if (rcr.choice_kind() == ruled::v1::CHOICE_KIND_BATTLE_PROTECTOR) {
            choice.kind = ChoiceKind::BattleProtector;
        } else {
            choice.kind = ChoiceKind::CopyTarget;
        }
        choice.promptText = QString::fromStdString(rcr.prompt_text());
        choice.mayDecline = rcr.min() == 0;
        for (int i = 0; i < rcr.candidate_object_ids_size(); ++i) {
            choice.candidateOids.append(rcr.candidate_object_ids(i));
        }
        const bool isLegendKeep = choice.kind == ChoiceKind::LegendKeep;
        state->setPendingChoice(std::move(choice));
        ctx.matchingResolutionChoiceSeen = true;
        if (isLegendKeep) {
            emit state->combatStateChanged();
        }
        return;
    }

    if (rcr.choice_kind() == ruled::v1::CHOICE_KIND_HAND_CARDS &&
        rcr.candidate_server_card_ids_size() == rcr.candidate_object_ids_size()) {
        if (rcr.candidate_selectable_size() != 0 &&
            rcr.candidate_selectable_size() != rcr.candidate_object_ids_size()) {
            qWarning() << "Rejecting malformed ruled hand-choice eligibility mask";
            return;
        }
        // HandCards with server card ids: use the hand-click UI.
        PendingChoice pick;
        pick.kind = ChoiceKind::ResolutionPick;
        pick.min = static_cast<int>(rcr.min());
        pick.mayDecline = rcr.min() == 0;
        pick.max = static_cast<int>(rcr.max());
        pick.promptText = QString::fromStdString(rcr.prompt_text());
        pick.pickZone = PickZone::Hand;
        pick.hasSelectableRestriction = rcr.candidate_selectable_size() > 0;
        for (int i = 0; i < rcr.candidate_object_ids_size(); ++i) {
            const quint32 oid = rcr.candidate_object_ids(i);
            const int scid = rcr.candidate_server_card_ids(i);
            if (rcr.selection_alternatives_size() > 0 &&
                (scid < 0 || pick.serverCardIdToOid.contains(scid) || pick.serverCardIdToOid.values().contains(oid))) {
                qWarning() << "Rejecting ruled alternatives with an ambiguous hand binding";
                return;
            }
            if (scid >= 0) {
                pick.serverCardIdToOid.insert(scid, oid);
                if (pick.hasSelectableRestriction && rcr.candidate_selectable(i)) {
                    pick.selectableServerCardIds.insert(scid);
                }
                if (i < rcr.candidate_names_size()) {
                    pick.candidateNames.append(QString::fromStdString(rcr.candidate_names(i)));
                }
            }
        }
        if (!parseSelectionAlternatives(rcr, pick)) {
            return;
        }
        const int required = pick.min;
        state->setPendingChoice(std::move(pick));
        ctx.matchingResolutionChoiceSeen = true;
        emit state->resolutionHandPickUiChanged(required, 0);
        emit state->combatStateChanged();
        return;
    }

    const bool isPrivateReplacement = rcr.choice_kind() == ruled::v1::CHOICE_KIND_PRIVATE_REPLACEMENT;
    if (isPrivateReplacement && !rcr.ordered()) {
        if (rcr.min() != 1 || rcr.max() != 1 || rcr.candidate_object_ids_size() == 0 ||
            rcr.candidate_object_ids_size() != rcr.candidate_names_size()) {
            qWarning() << "Rejecting malformed replacement alternatives";
            return;
        }
        PendingChoice choice;
        choice.kind = ChoiceKind::ReplacementOption;
        choice.promptText = QString::fromStdString(rcr.prompt_text());
        for (int i = 0; i < rcr.candidate_names_size(); ++i)
            choice.choiceOptions.append(
                {static_cast<int>(rcr.candidate_object_ids(i)), QString::fromStdString(rcr.candidate_names(i)), true});
        state->setPendingChoice(std::move(choice));
        ctx.matchingResolutionChoiceSeen = true;
        emit state->combatStateChanged();
        return;
    }
    const bool isPrivateCardOrder = isPrivateReplacement && rcr.ordered();
    const bool isEntryOrder = rcr.choice_kind() == ruled::v1::CHOICE_KIND_SIMULTANEOUS_ENTRY_ORDER;
    if (isEntryOrder) {
        QSet<int> popupIds;
        if (rcr.candidate_server_card_ids_size() != rcr.candidate_object_ids_size()) {
            qWarning() << "Rejecting timestamp order without popup identities";
            return;
        }
        for (const auto id : rcr.candidate_server_card_ids()) {
            if (id < 0 || popupIds.contains(id)) {
                qWarning() << "Rejecting ambiguous timestamp popup identities";
                return;
            }
            popupIds.insert(id);
        }
    }
    if (isPrivateCardOrder &&
        (rcr.candidate_names_size() < 2 || rcr.candidate_object_ids_size() != rcr.candidate_names_size() ||
         rcr.candidate_server_card_ids_size() != rcr.candidate_names_size() ||
         rcr.min() != rcr.candidate_names_size() || rcr.max() != rcr.min())) {
        qWarning() << "Rejecting malformed private card order";
        return;
    }
    const bool isLibrarySearch = rcr.choice_kind() == ruled::v1::CHOICE_KIND_LIBRARY_SEARCH;
    const bool isLibraryLook = rcr.choice_kind() == ruled::v1::CHOICE_KIND_LIBRARY_LOOK;
    const bool isManifestDread = rcr.choice_kind() == ruled::v1::CHOICE_KIND_MANIFEST_DREAD;
    const bool isZoneSearch = rcr.choice_kind() == ruled::v1::CHOICE_KIND_ZONE_SEARCH;
    const bool isGraveyardCards = rcr.choice_kind() == ruled::v1::CHOICE_KIND_GRAVEYARD_CARDS;
    const bool isBehold = rcr.choice_kind() == ruled::v1::CHOICE_KIND_BEHOLD;
    if (isLibraryLook && (rcr.candidate_object_ids_size() != rcr.candidate_names_size() ||
                          rcr.candidate_server_card_ids_size() != rcr.candidate_names_size() ||
                          rcr.candidate_selectable_size() != rcr.candidate_names_size())) {
        qWarning() << "Rejecting malformed ruled library-look choice";
        return;
    }
    // "Cards with that name": every card in the searched zones is shown, and only some can be taken.
    const bool isRestrictedZoneSearch = isZoneSearch && rcr.candidate_selectable_size() != 0;
    if (isRestrictedZoneSearch && rcr.candidate_selectable_size() != rcr.candidate_names_size()) {
        qWarning() << "Rejecting malformed ruled zone-search eligibility mask";
        return;
    }

    if (rcr.choice_kind() == ruled::v1::CHOICE_KIND_SPECIAL_CAST) {
        const int count = rcr.candidate_object_ids_size();
        const bool mixedZones = rcr.candidate_source_zones_size() != 0;
        const bool severalHolders = rcr.candidate_holder_player_ids_size() != 0;
        if (severalHolders && rcr.candidate_holder_player_ids_size() != count) {
            qWarning() << "Rejecting malformed special cast holders";
            return;
        }
        if ((!mixedZones && count != 1 && !(count == 0 && rcr.min() == 0 && rcr.max() == 1)) ||
            (mixedZones && (rcr.min() != 0 || rcr.max() != 1 ||
                            rcr.candidate_source_zones_size() != count || rcr.candidate_names_size() != count ||
                            rcr.candidate_server_card_ids_size() != count || rcr.candidate_selectable_size() != count))) {
            qWarning() << "Rejecting malformed special cast offer";
            return;
        }
        PendingChoice choice;
        choice.kind = ChoiceKind::SpecialCast;
        choice.promptText = QString::fromStdString(rcr.prompt_text());
        choice.choiceOptions.append({0, tr("Decline"), true});
        QSet<quint32> seen;
        for (int i = 0; i < count; ++i) {
            const quint32 oid = rcr.candidate_object_ids(i);
            if (seen.contains(oid))
                return;
            seen.insert(oid);
            choice.candidateOids.append(oid);
            QString label = choice.promptText.contains(QStringLiteral(" play "), Qt::CaseInsensitive)
                                ? tr("Play") : tr("Cast");
            if (mixedZones) {
                RuledCastSource source;
                QString zoneName;
                switch (rcr.candidate_source_zones(i)) {
                case ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_HAND:
                    if (rcr.candidate_server_card_ids(i) < 0)
                        return;
                    source = RuledCastSource::Hand;
                    zoneName = tr("hand");
                    choice.specialCastHandCardIds.insert(oid, rcr.candidate_server_card_ids(i));
                    break;
                case ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_GRAVEYARD:
                    source = RuledCastSource::Graveyard;
                    zoneName = severalHolders
                                   ? tr("Player %1's graveyard").arg(rcr.candidate_holder_player_ids(i))
                                   : tr("graveyard");
                    break;
                case ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_EXILE:
                    source = RuledCastSource::Exile;
                    zoneName = tr("exile");
                    break;
                default:
                    return;
                }
                choice.specialCastSourceByOid.insert(oid, source);
                label = tr("Cast %1 (%2)").arg(QString::fromStdString(rcr.candidate_names(i)), zoneName);
            }
            choice.choiceOptions.append({i + 1, label,
                rcr.candidate_selectable_size() == count && rcr.candidate_selectable(i)});
        }
        state->setPendingChoice(std::move(choice));
        ctx.matchingResolutionChoiceSeen = true;
        emit state->combatStateChanged();
        return;
    }
    if (isBehold && (rcr.min() != 0 || rcr.max() != 1)) {
        qWarning() << "Rejecting malformed ruled Behold choice";
        return;
    }
    if ((isZoneSearch || isGraveyardCards || isBehold) &&
        (rcr.candidate_source_zones_size() != rcr.candidate_names_size() ||
         rcr.candidate_object_ids_size() != rcr.candidate_names_size())) {
        qWarning() << "Rejecting malformed ruled multi-zone choice";
        return;
    }

    if ((!isPublicReveal || isEntryOrder) &&
        (isLibrarySearch || rcr.choice_kind() == ruled::v1::CHOICE_KIND_LIBRARY_TOP || isLibraryLook ||
         isManifestDread || isZoneSearch || isGraveyardCards || isBehold || isPrivateCardOrder || isEntryOrder) &&
        rcr.candidate_server_card_ids_size() == rcr.candidate_names_size() &&
        (rcr.candidate_names_size() > 0 || isEmptyLibrarySearch)) {
        // Image-based hidden or mixed-zone choices use a synthetic deck zone-view pick. They
        // share the popup; only the title, source annotation, and optional engine-authored click
        // eligibility differ.
        // LIBRARY_TOP is CR 701.18 scry, which may arrive twice for one spell: once to pick the
        // cards going to the bottom (min 0), then, if two or more stay on top, ordered to arrange
        // them. Click order carries the ordering, exactly as it does for Brainstorm's hand pick.
        // unique_names is always true for Gifts Ungiven step 1.
        PendingChoice pick;
        pick.kind = ChoiceKind::ResolutionPick;
        pick.min = static_cast<int>(rcr.min());
        pick.mayDecline = rcr.min() == 0;
        pick.max = static_cast<int>(rcr.max());
        pick.uniqueNames = rcr.unique_names();
        pick.promptText = QString::fromStdString(rcr.prompt_text());
        pick.pickZone = PickZone::Deck;
        if (isEntryOrder) {
            pick.viewTitle = tr("Order cards");
            if (pick.promptText.trimmed().isEmpty())
                pick.promptText = tr("Choose the order for these cards.");
            pick.reverseSelectionOrder = false;
            pick.showViewControls = false;
            for (const auto &identity : rcr.candidate_token_identities())
                pick.candidateTokenIdentities.append(identity);
        } else if (isPrivateCardOrder) {
            // Library of Leng discards and CR 401.4 arrangements both place cards in a library.
            pick.viewTitle = tr("Order cards for your library");
            pick.promptText = tr("Click cards in order; the last card clicked will be on top.");
            pick.reverseSelectionOrder = true;
            pick.showViewControls = false;
        } else if (isLibraryLook) {
            pick.viewTitle = tr("Look at cards");
            pick.hasSelectableRestriction = true;
            pick.showViewControls = false;
        } else if (isManifestDread) {
            pick.viewTitle = tr("Manifest dread");
            pick.showViewControls = false;
        } else if (isZoneSearch) {
            pick.viewTitle = tr("Search selected zones");
            pick.hasSelectableRestriction = isRestrictedZoneSearch;
            pick.showViewControls = false;
        } else if (isGraveyardCards) {
            pick.viewTitle = tr("Choose from your graveyard");
            pick.showViewControls = false;
        } else if (isBehold) {
            pick.viewTitle = tr("Behold");
            pick.showViewControls = false;
        } else {
            pick.viewTitle =
                rcr.choice_kind() == ruled::v1::CHOICE_KIND_LIBRARY_TOP ? tr("Scry") : tr("Search your library");
        }
        QVector<int> libScids;
        for (int i = 0; i < rcr.candidate_names_size(); ++i) {
            const quint32 oid = (i < rcr.candidate_object_ids_size()) ? rcr.candidate_object_ids(i) : 0;
            const int scid = rcr.candidate_server_card_ids(i);
            const QString name = QString::fromStdString(rcr.candidate_names(i));
            if (scid >= 0) {
                pick.serverCardIdToOid.insert(scid, oid);
                pick.serverCardIdToName.insert(scid, name);
                if (pick.hasSelectableRestriction && rcr.candidate_selectable(i)) {
                    pick.selectableServerCardIds.insert(scid);
                }
            }
            pick.candidateNames.append(name);
            if (isEntryOrder && !pick.candidateTokenIdentities.isEmpty()) {
                pick.candidateAnnotations.append(RuledTokenDisplay::describe(pick.candidateTokenIdentities.at(i)));
            } else if (isZoneSearch || isGraveyardCards || isBehold) {
                switch (rcr.candidate_source_zones(i)) {
                    case ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_HAND:
                        pick.candidateAnnotations.append(tr("Hand"));
                        break;
                    case ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_GRAVEYARD:
                        pick.candidateAnnotations.append(tr("Graveyard"));
                        break;
                    case ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_LIBRARY:
                        pick.candidateAnnotations.append(tr("Library"));
                        break;
                    case ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_BATTLEFIELD:
                        if (!isBehold && !isZoneSearch) {
                            qWarning() << "Rejecting ruled choice with an invalid source zone";
                            return;
                        }
                        pick.candidateAnnotations.append(tr("Battlefield"));
                        break;
                    case ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_EXILE:
                        if (!isZoneSearch) {
                            qWarning() << "Rejecting ruled choice with an invalid source zone";
                            return;
                        }
                        pick.candidateAnnotations.append(tr("Exile"));
                        break;
                    case ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_STACK:
                        if (!isZoneSearch) {
                            qWarning() << "Rejecting ruled choice with an invalid source zone";
                            return;
                        }
                        pick.candidateAnnotations.append(tr("Stack"));
                        break;
                    case ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_COMMAND:
                        if (!isZoneSearch) {
                            qWarning() << "Rejecting ruled choice with an invalid source zone";
                            return;
                        }
                        pick.candidateAnnotations.append(tr("Command"));
                        break;
                    default:
                        qWarning() << "Rejecting ruled choice with unspecified source zone";
                        return;
                }
            } else {
                pick.candidateAnnotations.append(QString{});
            }
            libScids.append(scid);
        }
        if (!parseSelectionAlternatives(rcr, pick)) {
            return;
        }
        if (rcr.has_aggregate_minimum()) {
            pick.aggregateMinimum = rcr.aggregate_minimum().minimum();
            for (int i = 0; i < rcr.candidate_contributions_size(); ++i)
                pick.contributionByServerCardId.insert(rcr.candidate_server_card_ids(i),
                                                       rcr.candidate_contributions(i));
        }
        if (rcr.selection_slots_size() > 0) {
            if (!isLibrarySearch) {
                qWarning() << "Rejecting heterogeneous slot metadata on a non-library-search choice";
                return;
            }
            for (const auto &slot : rcr.selection_slots()) {
                const QString slotLabel = slot.has_presentation() ? presentationResolver.resolve(slot.presentation())
                                                                  : QString::fromStdString(slot.label());
                if (slotLabel.isEmpty()) {
                    qWarning() << "Rejecting ruled library search with an empty slot label";
                    return;
                }
                QSet<int> slotServerCardIds;
                for (const auto candidateIndex : slot.candidate_indices()) {
                    if (candidateIndex >= static_cast<uint32_t>(rcr.candidate_server_card_ids_size())) {
                        qWarning() << "Rejecting ruled library search with an invalid slot candidate index";
                        return;
                    }
                    slotServerCardIds.insert(rcr.candidate_server_card_ids(static_cast<int>(candidateIndex)));
                }
                pick.selectionSlotLabels.append(slotLabel);
                pick.selectionSlotServerCardIds.append(std::move(slotServerCardIds));
            }
            pick.promptText += tr("\nSearch slots: %1").arg(pick.selectionSlotLabels.join(tr("; ")));
        }
        const int required = pick.min;
        const QStringList pickNames = pick.candidateNames;
        state->setPendingChoice(std::move(pick));
        ctx.matchingResolutionChoiceSeen = true;
        emit state->resolutionHandPickUiChanged(required, 0);
        emit state->librarySearchPickStarted(pickNames, libScids);
        emit state->combatStateChanged();
        return;
    }

    if ((isPublicReveal || rcr.choice_kind() == ruled::v1::CHOICE_KIND_REVEALED ||
         rcr.choice_kind() == ruled::v1::CHOICE_KIND_OPPONENT_HAND) &&
        rcr.candidate_server_card_ids_size() == rcr.candidate_names_size() && rcr.candidate_names_size() > 0) {
        const bool isOpponentHand = rcr.choice_kind() == ruled::v1::CHOICE_KIND_OPPONENT_HAND;
        if (isOpponentHand && rcr.candidate_selectable_size() != rcr.candidate_names_size()) {
            qWarning() << "Rejecting malformed ruled opponent-hand choice";
            return;
        }
        // RevealedCards or PrivateRevealedHand with server card ids: zone popup pick. The deciding
        // player chooses from the revealed cards (OpponentHand = a target player's hand shown only
        // to the caster; the relay redacted it from everyone else).
        PendingChoice pick;
        pick.kind = ChoiceKind::ResolutionPick;
        pick.min = static_cast<int>(rcr.min());
        pick.mayDecline = rcr.min() == 0;
        pick.max = static_cast<int>(rcr.max());
        pick.promptText = QString::fromStdString(rcr.prompt_text());
        pick.pickZone = PickZone::Revealed;
        pick.hasSelectableRestriction = rcr.candidate_selectable_size() > 0;
        pick.publicReveal = isPublicReveal;
        pick.uniqueNames = rcr.unique_names();
        // Both kinds render identically, but they are not the same thing: REVEALED was shown to
        // the whole table, OPPONENT_HAND is a hand only the decider may look at (CR 701.7). The
        // proto does not carry whose hand it is, so the title stays seat-agnostic — if a future
        // card picks a player without targeting one, that owner id has to come across the wire.
        pick.viewTitle = rcr.choice_kind() == ruled::v1::CHOICE_KIND_OPPONENT_HAND ? tr("Target player's hand")
                                                                                   : tr("Revealed cards");
        QStringList names;
        QVector<int> scids;
        for (int i = 0; i < rcr.candidate_names_size(); ++i) {
            const quint32 oid = (i < rcr.candidate_object_ids_size()) ? rcr.candidate_object_ids(i) : 0;
            const int scid = rcr.candidate_server_card_ids(i);
            if (scid >= 0) {
                pick.serverCardIdToOid.insert(scid, oid);
                if (pick.hasSelectableRestriction && rcr.candidate_selectable(i)) {
                    pick.selectableServerCardIds.insert(scid);
                }
            }
            const QString name = QString::fromStdString(rcr.candidate_names(i));
            pick.candidateNames.append(name);
            names.append(name);
            scids.append(scid);
        }
        const int required = pick.min;
        const int maximum = pick.max;
        state->setPendingChoice(std::move(pick));
        ctx.matchingResolutionChoiceSeen = true;
        emit state->resolutionHandPickUiChanged(required, 0);
        if (!isPublicReveal) {
            emit state->revealedPickChanged(true, names, scids, required, maximum);
        }
        emit state->combatStateChanged();
        return;
    }

    // Fallback: modal dialog for unrecognised kinds or missing server card ids.
    QVector<quint32> oids;
    for (int i = 0; i < rcr.candidate_object_ids_size(); ++i) {
        oids.append(rcr.candidate_object_ids(i));
    }
    QStringList names;
    for (int i = 0; i < rcr.candidate_names_size(); ++i) {
        names.append(QString::fromStdString(rcr.candidate_names(i)));
    }
    ctx.matchingResolutionChoiceSeen = true;
    ctx.resolutionChoiceDialogRequested = true;
    host->requestResolutionChoiceDialog(QString::fromStdString(rcr.prompt_text()), rcr.resolution_prompt_id(),
                                        oids, names, static_cast<int>(rcr.min()),
                                        static_cast<int>(rcr.max()), rcr.ordered(),
                                        rcr.unique_names());
}

void RuledEventDispatcher::applyResolutionChoiceProgress(const ruled::v1::ResolutionChoiceProgress &progress)
{
    QHash<quint32, QPair<int, quint64>> acceptedSelections;
    bool valid = true;
    for (const auto &selection : progress.accepted_permanent_selections()) {
        const quint32 oid = selection.object_id();
        if (oid == 0 || acceptedSelections.contains(oid) || selection.selecting_player_id() < 0) {
            valid = false;
            break;
        }
        acceptedSelections.insert(oid, qMakePair(static_cast<int>(selection.selecting_player_id()),
                                                  selection.zone_change_generation()));
    }
    if (!valid) {
        qWarning() << "Rejecting malformed public resolution-choice progress";
        return;
    }
    if (acceptedSelections.isEmpty() &&
        state->acceptedSacrificeSelectionSourceOid != progress.source_object_id()) {
        return;
    }
    if (state->acceptedSacrificeSelectionSourceOid != progress.source_object_id() ||
        state->acceptedSacrificeSelectionByOid != acceptedSelections) {
        state->acceptedSacrificeSelectionSourceOid = acceptedSelections.isEmpty() ? 0 : progress.source_object_id();
        state->acceptedSacrificeSelectionByOid = std::move(acceptedSelections);
        emit state->acceptedSacrificeSelectionsChanged();
    }
}

void RuledEventDispatcher::applyBattlefieldObjectMap(const ruled::v1::BattlefieldObjectMap &map, BatchContext &ctx)
{
    QHash<quint32, QPair<int, int>> previousStackBindings;
    for (const quint32 oid : state->stackOidOrder) {
        previousStackBindings.insert(
            oid, qMakePair(state->engineOidOwner.value(oid, -1), state->engineOidToCardId.value(oid, -1)));
    }

    state->ownerCardIdToEngineOid.clear();
    state->engineOidToCardId.clear();
    state->engineOidOwner.clear();
    state->engineOidSummoningSick.clear();
    state->engineOidHaste.clear();
    state->engineOidTrample.clear();
    state->engineOidCreature.clear();
    state->engineOidPhasedOut.clear();
    // Combat damage and battlefield P/T are ZoneView-owned; this identity map may include stack
    // rows and carries no zone-change generation, so do not clear or prune that projection here.
    QSet<quint32> validOids;
    for (const auto &entry : map.entries()) {
        validOids.insert(entry.engine_object_id());
        state->engineOidOwner.insert(entry.engine_object_id(), entry.player_id());
        state->engineOidSummoningSick.insert(entry.engine_object_id(), entry.summoning_sick());
        bool hasHaste = false;
        bool hasTrample = false;
        for (const std::string &keyword : entry.keywords()) {
            hasHaste = hasHaste || keyword == "Haste";
            hasTrample = hasTrample || keyword == "Trample";
        }
        state->engineOidHaste.insert(entry.engine_object_id(), hasHaste);
        state->engineOidTrample.insert(entry.engine_object_id(), hasTrample);
        state->engineOidCreature.insert(entry.engine_object_id(), entry.is_creature());
        state->engineOidPhasedOut.insert(entry.engine_object_id(), entry.phased_out());
        if (entry.server_card_id() >= 0) {
            state->ownerCardIdToEngineOid.insert(
                RuledClientState::makeOwnedCardKey(entry.player_id(), entry.server_card_id()),
                entry.engine_object_id());
            state->engineOidToCardId.insert(entry.engine_object_id(), entry.server_card_id());
        }
    }
    auto pruneByKnownOid = [&validOids](auto &pairs) {
        for (auto it = pairs.begin(); it != pairs.end();) {
            if (!validOids.contains(it.key()) || !validOids.contains(it.value())) {
                it = pairs.erase(it);
            } else {
                ++it;
            }
        }
    };
    pruneByKnownOid(state->pendingBlocks);
    pruneByKnownOid(state->committedBlocks);
    pruneByKnownOid(state->remoteBlockPreviewPairs);
    for (auto it = state->remoteAttackerPreviewOids.begin(); it != state->remoteAttackerPreviewOids.end();) {
        if (!validOids.contains(*it)) {
            it = state->remoteAttackerPreviewOids.erase(it);
        } else {
            ++it;
        }
    }
    for (auto it = state->stagedBlockerOids.begin(); it != state->stagedBlockerOids.end();) {
        if (!validOids.contains(*it)) {
            it = state->stagedBlockerOids.erase(it);
        } else {
            ++it;
        }
    }
    // Re-register synthetic ability stack card OID mappings cleared above. Use the per-OID
    // controller pid (not always localPid) so the mapping is keyed consistently with the host's
    // createSyntheticStackCard.
    if (!state->syntheticAbilityFakeIds.isEmpty()) {
        const int localPid = host->localPlayerId();
        for (auto sit = state->syntheticAbilityFakeIds.constBegin(); sit != state->syntheticAbilityFakeIds.constEnd();
             ++sit) {
            const int ctrlPid = state->syntheticAbilityControllerPid.value(sit.key(), localPid);
            state->ownerCardIdToEngineOid.insert(RuledClientState::makeOwnedCardKey(ctrlPid, sit.value()), sit.key());
            state->engineOidToCardId.insert(sit.key(), sit.value());
        }
    }
    for (auto it = previousStackBindings.constBegin(); it != previousStackBindings.constEnd(); ++it) {
        const int owner = state->engineOidOwner.value(it.key(), -1);
        const int serverCardId = state->engineOidToCardId.value(it.key(), -1);
        if (owner != it.value().first || serverCardId != it.value().second) {
            // Card movement reaches the Stack before this identity map in the batch. Invalidate
            // both StackZone layout and the open window's owner binding only after the new map is
            // installed; pending reservations outside stackOidOrder remain unpublished.
            ctx.stackTrackingDirty = true;
            break;
        }
    }
    ctx.battlefieldMapDirty = true;
    ctx.combatStateDirty = true;
}

void RuledEventDispatcher::applyHandSlotMap(const ruled::v1::HandSlotMap &map)
{
    // Servatrice sends this map only when hand composition changed, so an absent event means
    // "unchanged" and the previous slots stay valid; a present one is a full replacement, hence
    // the clear here rather than per batch (same contract as applyBattlefieldObjectMap /
    // applyGraveyardObjectMap).
    state->ownedCardToEngineHandSlot.clear();
    for (int hi = 0; hi < map.entries_size(); ++hi) {
        const auto &ent = map.entries(hi);
        state->ownedCardToEngineHandSlot.insert(
            RuledClientState::makeOwnedCardKey(ent.player_id(), ent.server_card_id()),
            static_cast<int>(ent.hand_index()));
    }
}

void RuledEventDispatcher::applyFaceDownObjectMap(const ruled::v1::FaceDownObjectMap &map, BatchContext &ctx)
{
    state->privateFaceDownNameByOwnedCard.clear();
    state->privateFaceDownGenerationByOid.clear();
    for (const auto &entry : map.entries()) {
        state->privateFaceDownNameByOwnedCard.insert(
            RuledClientState::makeOwnedCardKey(entry.zone_player_id(), entry.server_card_id()),
            QString::fromStdString(entry.card_name()));
        state->privateFaceDownGenerationByOid.insert(entry.engine_object_id(), entry.zone_change_generation());
    }
    ctx.battlefieldMapDirty = true;
}

void RuledEventDispatcher::applyGraveyardObjectMap(const ruled::v1::GraveyardObjectMap &map)
{
    state->ownedGraveyardCardToEngineOid.clear();
    state->graveyardOidToPlayerId.clear();
    state->graveyardOidToServerCardId.clear();
    for (int gi = 0; gi < map.entries_size(); ++gi) {
        const auto &ent = map.entries(gi);
        // Key on (owner, card id): the entry's player_id has always been on the wire, and it is
        // what keeps two graveyards holding the same Server_Card.id apart.
        state->ownedGraveyardCardToEngineOid.insert(
            RuledClientState::makeOwnedCardKey(ent.player_id(), ent.server_card_id()),
            static_cast<quint32>(ent.engine_object_id()));
        state->graveyardOidToPlayerId.insert(static_cast<quint32>(ent.engine_object_id()), ent.player_id());
        state->graveyardOidToServerCardId.insert(static_cast<quint32>(ent.engine_object_id()), ent.server_card_id());
    }
}

void RuledEventDispatcher::applyExileObjectMap(const ruled::v1::ExileObjectMap &map)
{
    state->ownedExileCardToEngineOid.clear();
    state->exileOidToPlayerId.clear();
    state->exileOidToServerCardId.clear();
    for (const auto &entry : map.entries()) {
        const quint32 oid = static_cast<quint32>(entry.engine_object_id());
        state->ownedExileCardToEngineOid.insert(
            RuledClientState::makeOwnedCardKey(entry.player_id(), entry.server_card_id()), oid);
        state->exileOidToPlayerId.insert(oid, entry.player_id());
        state->exileOidToServerCardId.insert(oid, entry.server_card_id());
    }
}

void RuledEventDispatcher::applyCommandZoneObjectMap(const ruled::v1::CommandZoneObjectMap &map)
{
    state->ownedCommandCardToEngineOid.clear();
    state->commandOidToPlayerId.clear();
    state->commandOidToServerCardId.clear();
    for (const auto &entry : map.entries()) {
        const auto oid = entry.engine_object_id();
        state->ownedCommandCardToEngineOid.insert(
            RuledClientState::makeOwnedCardKey(entry.player_id(), entry.server_card_id()), oid);
        state->commandOidToPlayerId.insert(oid, entry.player_id());
        state->commandOidToServerCardId.insert(oid, entry.server_card_id());
    }
}

void RuledEventDispatcher::applyZoneView(const ruled::v1::ZoneViewSync &view, BatchContext &ctx)
{
    ctx.exileCopySnapshotSeen = true;
    ctx.exileCopies.clear();
    state->reveals.applyPublicHands(view);
    std::optional<RuledPrivateLibraryTop> privateLibraryTop;
    if (!view.battlefields_unchanged()) {
        state->prototypedBattlefieldOids.clear();
        state->engineOidMarkedDamage.clear();
        state->engineOidBattlefieldPower.clear();
        state->engineOidBattlefieldToughness.clear();
        state->engineOidLoyalty.clear();
        state->engineOidDefense.clear();
        state->engineOidBattleProtector.clear();
        state->activatedAbilitiesByOid.clear();
        state->battlefieldGenerationByOid.clear();
        state->preparedCopyBySourceOid.clear();
        state->preparedCopyGenerationBySourceOid.clear();
    }
    bool anyFirstStrikePending = false;
    for (const auto &p : view.per_player()) {
        if (static_cast<int>(p.player_id()) == host->localPlayerId() && p.has_private_library_top() &&
            p.private_library_top().object_id() != 0) {
            const auto &top = p.private_library_top();
            privateLibraryTop = RuledPrivateLibraryTop{top.object_id(), top.zone_change_generation(),
                                                       QString::fromStdString(top.card_id()),
                                                       QString::fromStdString(top.card_name())};
        }
        for (const auto &copy : p.exile_card_copies()) {
            const auto position = std::find(p.exile_object_ids().begin(), p.exile_object_ids().end(), copy.object_id());
            if (copy.object_id() != 0 && !copy.display_name().empty() && position != p.exile_object_ids().end()) {
                ctx.exileCopies.append({copy.object_id(), p.player_id(), -1,
                                        static_cast<int>(position - p.exile_object_ids().begin()),
                                        QString::fromStdString(copy.display_name()), copy.has_preparation_source()});
            }
        }
        if (p.first_strike_step_pending()) {
            anyFirstStrikePending = true;
        }
        if (view.battlefields_unchanged()) {
            continue;
        }
        for (const auto &battlefieldObject : p.battlefield_objects()) {
            const quint32 oid = battlefieldObject.object_id();
            const int damage = static_cast<int>(battlefieldObject.damage());
            if (oid != 0 && damage > 0) {
                state->engineOidMarkedDamage.insert(oid, damage);
            }
            if (oid == 0) {
                continue;
            }
            if (!battlefieldObject.face_down() && battlefieldObject.prototyped()) {
                state->prototypedBattlefieldOids.insert(oid);
            }
            state->battlefieldGenerationByOid.insert(oid, battlefieldObject.zone_change_generation());
            if (battlefieldObject.has_preparation() &&
                battlefieldObject.preparation().has_copy_object_id() &&
                battlefieldObject.preparation().has_copy_zone_change_generation()) {
                state->preparedCopyBySourceOid.insert(oid, battlefieldObject.preparation().copy_object_id());
                state->preparedCopyGenerationBySourceOid.insert(
                    oid, battlefieldObject.preparation().copy_zone_change_generation());
            }
            RuledAbilityEntries abilities;
            for (const auto &ability : battlefieldObject.activated_abilities()) {
                const int abilityIndex = static_cast<int>(ability.ability_index());
                if (abilityIndex < 0) {
                    continue;
                }
                if (abilities.size() <= abilityIndex)
                    abilities.resize(abilityIndex + 1);
                abilities[abilityIndex] = parseAbilityInfo(ability, presentationResolver);
            }
            if (!abilities.isEmpty()) {
                state->activatedAbilitiesByOid.insert(oid, abilities);
            }
            state->engineOidBattlefieldPower.insert(oid, static_cast<int>(battlefieldObject.power()));
            state->engineOidBattlefieldToughness.insert(oid, static_cast<int>(battlefieldObject.toughness()));
            if (battlefieldObject.is_planeswalker()) {
                state->engineOidLoyalty.insert(oid, static_cast<int>(battlefieldObject.loyalty()));
            }
            if (battlefieldObject.is_battle()) {
                state->engineOidDefense.insert(oid, static_cast<int>(battlefieldObject.defense()));
                if (battlefieldObject.has_battle_protector_player_id()) {
                    state->engineOidBattleProtector.insert(oid, battlefieldObject.battle_protector_player_id());
                }
            }
        }
    }
    if (state->privateLibraryTop != privateLibraryTop) {
        state->privateLibraryTop = std::move(privateLibraryTop);
        emit state->privateLibraryTopChanged();
    }
    bool prunedAcceptedSacrificeSelection = false;
    for (auto it = state->acceptedSacrificeSelectionByOid.begin();
         it != state->acceptedSacrificeSelectionByOid.end();) {
        if (state->battlefieldGenerationByOid.value(it.key(), std::numeric_limits<quint64>::max()) != it->second) {
            it = state->acceptedSacrificeSelectionByOid.erase(it);
            prunedAcceptedSacrificeSelection = true;
        } else {
            ++it;
        }
    }
    if (state->acceptedSacrificeSelectionByOid.isEmpty()) {
        state->acceptedSacrificeSelectionSourceOid = 0;
    }
    if (prunedAcceptedSacrificeSelection) {
        emit state->acceptedSacrificeSelectionsChanged();
    }
    if (anyFirstStrikePending != state->firstStrikeStepPending) {
        state->firstStrikeStepPending = anyFirstStrikePending;
        emit state->firstStrikeStepPendingChanged(state->firstStrikeStepPending);
    }
    ctx.battlefieldMapDirty = true;
}

void RuledEventDispatcher::applyAttackersDeclared(const ruled::v1::AttackersDeclared &ad, BatchContext &ctx)
{
    state->currentAttackerOids.clear();
    state->currentAttackAssignments.clear();
    for (const auto &assignment : ad.assignments()) {
        const auto oid = static_cast<quint32>(assignment.attacker_object_id());
        state->currentAttackerOids.insert(oid);
        state->currentAttackAssignments.insert(oid, assignment);
    }
    // Active player's pending picks are now committed; clear them.
    state->pendingAttackerOids.clear();
    state->pendingAttackAssignments.clear();
    state->attackerAwaitingDefenderOid = 0;
    state->bandBeingFormed = 0;
    state->pendingAttackDeclaration.reset();
    state->remoteAttackerPreviewOids.clear();
    state->remoteAttackPreviewAssignments.clear();
    state->attackersSubmittedThisStep = true;
    ctx.combatStateDirty = true;
}

void RuledEventDispatcher::applyAttackersAdded(const ruled::v1::AttackersAdded &added, BatchContext &ctx)
{
    for (const auto &assignment : added.assignments()) {
        const auto oid = static_cast<quint32>(assignment.attacker_object_id());
        state->currentAttackerOids.insert(oid);
        state->currentAttackAssignments.insert(oid, assignment);
    }
    ctx.combatStateDirty = true;
}

void RuledEventDispatcher::applyAttackersPreview(const ruled::v1::AttackersPreview &ap, BatchContext &ctx)
{
    if (static_cast<int>(ap.declaring_player_id()) != host->localPlayerId()) {
        state->remoteAttackerPreviewOids.clear();
        state->remoteAttackPreviewAssignments.clear();
        for (const auto &assignment : ap.assignments()) {
            const auto oid = static_cast<quint32>(assignment.attacker_object_id());
            state->remoteAttackerPreviewOids.insert(oid);
            state->remoteAttackPreviewAssignments.insert(oid, assignment);
        }
    }
    ctx.combatStateDirty = true;
}

void RuledEventDispatcher::applyBlockersDeclared(const ruled::v1::BlockersDeclared &bd, BatchContext &ctx)
{
    state->committedBlocks.clear();
    state->pendingBlocks.clear();
    state->remoteBlockPreviewPairs.clear();
    state->stagedBlockerOids.clear();
    for (int bpi = 0; bpi < bd.block_pairs_size(); ++bpi) {
        const auto &bp = bd.block_pairs(bpi);
        const auto attOid = static_cast<quint32>(bp.attacker_id());
        const auto blkOid = static_cast<quint32>(bp.blocker_id());
        state->committedBlocks.insert(blkOid, attOid);
    }
    state->blockersSubmittedThisStep = true;
    ctx.combatStateDirty = true;
}

void RuledEventDispatcher::applyBlockersPreview(const ruled::v1::BlockersPreview &bp, BatchContext &ctx)
{
    if (static_cast<int>(bp.declaring_player_id()) != host->localPlayerId()) {
        state->remoteBlockPreviewPairs.clear();
        for (int bpi = 0; bpi < bp.block_pairs_size(); ++bpi) {
            const auto &pair = bp.block_pairs(bpi);
            state->remoteBlockPreviewPairs.insert(static_cast<quint32>(pair.blocker_id()),
                                                  static_cast<quint32>(pair.attacker_id()));
        }
    }
    ctx.combatStateDirty = true;
}

void RuledEventDispatcher::applyRemovedFromCombat(const ruled::v1::CreaturesRemovedFromCombat &rfc, BatchContext &ctx)
{
    for (const auto rawOid : rfc.object_ids()) {
        const auto oid = static_cast<quint32>(rawOid);
        state->currentAttackerOids.remove(oid);
        state->currentAttackAssignments.remove(oid);
        // Drop its blocks from both ends.
        for (auto it = state->committedBlocks.begin(); it != state->committedBlocks.end();) {
            it = it.key() == oid || it.value() == oid ? state->committedBlocks.erase(it) : std::next(it);
        }
    }
    ctx.combatStateDirty = true;
}

void RuledEventDispatcher::applyLifeChanged(const ruled::v1::LifeChanged &lc, BatchContext &ctx)
{
    ctx.timeline +=
        QStringLiteral("Life: P%1 is now %2 (%3)\n").arg(lc.player_id()).arg(lc.new_total()).arg(lc.delta());
}

void RuledEventDispatcher::applyManaPoolUpdated(const ruled::v1::ManaPoolUpdated &mpu, BatchContext &ctx)
{
    QVector<RuledRestrictedManaGroup> groups;
    groups.reserve(mpu.restricted_groups_size());
    for (const auto &group : mpu.restricted_groups()) {
        groups.append({group.restriction_group_id(), static_cast<int>(group.w()), static_cast<int>(group.u()),
                       static_cast<int>(group.b()), static_cast<int>(group.r()), static_cast<int>(group.g()),
                       static_cast<int>(group.c()),
                       group.has_presentation() ? presentationResolver.resolve(group.presentation())
                                                : QString::fromStdString(group.display_label())});
    }
    std::sort(groups.begin(), groups.end(),
              [](const auto &left, const auto &right) { return left.groupId < right.groupId; });
    const int playerId = static_cast<int>(mpu.player_id());
    state->restrictedManaByPlayer.insert(playerId, groups);
    ctx.restrictedManaDirtyPlayers.insert(playerId);
}

// ---------------------------------------------------------------------------------------
// Legal actions
// ---------------------------------------------------------------------------------------

void RuledEventDispatcher::applyLegalActions(const ruled::v1::LegalActions &actions, BatchContext &ctx)
{
    state->automation = actions.automation();
    if (actions.has_pending_ability_activation())
        state->pendingAbilityActivation = actions.pending_ability_activation();
    else
        state->pendingAbilityActivation.reset();
    state->reconcileAbilityActivationTargets();
    if (actions.has_pending_spell_cast()) {
        state->pendingSpellCast = actions.pending_spell_cast();
        if (actions.pending_spell_cast().resolution_time_offer())
            state->clearPendingChoiceOfKind(RuledClientState::ChoiceKind::SpecialCast);
    } else {
        state->pendingSpellCast.reset();
    }
    if (actions.has_pending_attack_declaration())
        state->pendingAttackDeclaration = actions.pending_attack_declaration();
    else
        state->pendingAttackDeclaration.reset();
    state->handActions = copyHandActions(actions, presentationResolver);
    for (const auto slot : actions.affordable_hand_indices()) {
        state->affordableHandSlots.insert(static_cast<int>(slot));
    }
    for (const auto &source : actions.affordable_objects()) {
        state->affordableObjectGenerations.insert(source.object_id(), source.zone_change_generation());
    }
    QHash<quint64, RuledExilePlayPermissionGroup> permissionGroups;
    for (const auto &group : actions.exile_play_permission_groups()) {
        RuledExilePlayPermissionGroup parsed;
        parsed.groupId = static_cast<quint64>(group.group_id());
        parsed.sourceLabel = QString::fromStdString(group.source_label());
        parsed.objectIds.reserve(group.object_ids_size());
        for (const quint32 objectId : group.object_ids()) {
            parsed.objectIds.append(objectId);
        }
        permissionGroups.insert(parsed.groupId, parsed);
    }
    if (permissionGroups != state->exilePlayPermissionGroups) {
        state->exilePlayPermissionGroups = permissionGroups;
        emit state->exilePlayPermissionGroupsChanged();
    }
    for (const auto &action : actions.zone_cast_actions()) {
        const int objectId = static_cast<int>(action.object_id());
        const int faceIndex = static_cast<int>(action.face_index());
        const auto castMethod = action.cast_method();
        RuledCastSource source;
        switch (action.source_zone()) {
            case ruled::v1::CAST_SOURCE_ZONE_GRAVEYARD:
                source = RuledCastSource::Graveyard;
                break;
            case ruled::v1::CAST_SOURCE_ZONE_EXILE:
                source = RuledCastSource::Exile;
                break;
            case ruled::v1::CAST_SOURCE_ZONE_LIBRARY:
                source = RuledCastSource::Library;
                break;
            case ruled::v1::CAST_SOURCE_ZONE_COMMAND:
                source = RuledCastSource::Command;
                break;
            default:
                continue; // Ignore an unknown source zone instead of treating it as a graveyard offer.
        }
        const quint64 castingPermissionId = action.has_casting_permission_id() ? action.casting_permission_id() : 0;
        const bool prototyped = action.prototyped();
        const auto castKey = RuledClientState::zoneCastActionKey(objectId, faceIndex, source, castMethod,
                                                                 castingPermissionId, prototyped);
        state->zoneCastActions.handIndices.insert(objectId);
        const QString cardName = QString::fromStdString(action.card_name());
        QString displayName = cardName;
        if (castMethod == ruled::v1::CAST_METHOD_FLASHBACK) {
            displayName += tr(" — Flashback");
        } else if (castMethod == ruled::v1::CAST_METHOD_HARMONIZE) {
            displayName += tr(" — Harmonize");
        } else if (castMethod == ruled::v1::CAST_METHOD_MAYHEM) {
            displayName += tr(" — Mayhem");
        } else if (castMethod == ruled::v1::CAST_METHOD_RETRACE) {
            displayName += tr(" — Retrace");
        }
        state->zoneCastActions.indicesByCardName.insert(cardName, objectId);
        // An exile permission names itself through its group; a library permission has no group.
        QString permissionLabel = permissionGroups.value(castingPermissionId).sourceLabel;
        if (permissionLabel.isEmpty()) {
            permissionLabel = QString::fromStdString(action.casting_permission_label());
        }
        appendCastFaceOptions(state->zoneCastActions.faceOptionsByIndex[objectId],
            {faceIndex, displayName, QString::fromStdString(action.cost()),
             static_cast<int>(action.generic_cost_reduction()), castMethod, action.has_convoke(),
             action.zone_change_generation(), castingPermissionId,
             permissionLabel, prototyped, std::nullopt, QString{}, static_cast<int>(action.min_x_value())}, action);
        state->zoneCastSourceByOid.insert(objectId, source);
        if (source == RuledCastSource::Exile && action.has_preparation_source()) {
            const auto &preparedSource = action.preparation_source();
            state->preparationCastCopyBySourceOid.insert(preparedSource.object_id(), action.object_id());
            state->preparationCastGenerationBySourceOid.insert(preparedSource.object_id(),
                                                               preparedSource.zone_change_generation());
        }
        if (action.needs_target()) {
            state->zoneCastActions.needsTargetZoneCastKeys.insert(castKey);
        }
        state->zoneCastCostsByCastKey.insert(castKey, QString::fromStdString(action.cost()));
        if (action.has_cost_choices()) {
            state->zoneCastActions.costDataByCastKey.insert(castKey,
                                                            parseCostData(action.cost_choices(), presentationResolver));
        }
        QSet<quint32> eligibleGroups;
        for (const quint32 groupId : action.eligible_restricted_mana_group_ids()) {
            eligibleGroups.insert(groupId);
        }
        state->zoneCastActions.eligibleRestrictedManaByCastKey.insert(castKey, eligibleGroups);
        if (action.modes_size() > 0) {
            state->zoneCastActions.modalAllowanceByCastKey.insert(castKey, parseModeAllowance(action));
            state->zoneCastActions.modalOptionsByCastKey.insert(castKey,
                                                                parseSpellModes(action.modes(), presentationResolver));
            if (action.has_all_modes_cast_cost()) {
                state->zoneCastActions.allModesCastCostByCastKey.insert(
                    castKey, {static_cast<int>(action.all_modes_cast_cost().group_index()),
                              static_cast<int>(action.all_modes_cast_cost().option_index())});
            }
        }
    }

    for (const auto &action : actions.zone_land_actions()) {
        const quint32 objectId = static_cast<quint32>(action.object_id());
        RuledCastSource source;
        switch (action.source_zone()) {
            case ruled::v1::CAST_SOURCE_ZONE_GRAVEYARD:
                source = RuledCastSource::Graveyard;
                break;
            case ruled::v1::CAST_SOURCE_ZONE_EXILE:
                source = RuledCastSource::Exile;
                break;
            case ruled::v1::CAST_SOURCE_ZONE_LIBRARY:
                source = RuledCastSource::Library;
                break;
            default:
                continue; // Ignore an unknown source zone instead of treating it as exile.
        }
        state->zoneLandSourceByOid.insert(objectId, source);
        state->zoneLandFacesByOid[objectId].append(
            {static_cast<int>(action.face_index()), QString::fromStdString(action.card_name()), QString(), 0,
             ruled::v1::CAST_METHOD_NORMAL, false, static_cast<quint64>(action.zone_change_generation())});
    }

    state->validTargetsByHandSlot.clear();
    for (const auto &entry : actions.valid_targets_by_hand_slot()) {
        // Key is the engine's composite (hand slot << 8 | face index); stored verbatim and
        // matched by RuledClientState::spellTargetKey().
        state->validTargetsByHandSlot.insert(static_cast<int>(entry.first), parseSpellTargets(entry.second));
    }
    state->validTargetsByZoneObject.clear();
    for (const auto &entry : actions.valid_targets_by_zone_object()) {
        state->validTargetsByZoneObject.insert(static_cast<quint64>(entry.first), parseSpellTargets(entry.second));
    }
    state->validTargetsByAbility.clear();
    for (const auto &entry : actions.valid_targets_by_ability()) {
        state->validTargetsByAbility.insert(static_cast<quint64>(entry.first), parseSpellTargets(entry.second));
    }
    state->activatedAbilityModesByAbility.clear();
    for (const auto &entry : actions.activated_ability_modes()) {
        state->activatedAbilityModesByAbility.insert(
            static_cast<quint64>(entry.first), parseActivatedAbilityModeOffer(entry.second, presentationResolver));
    }
    state->abilityCostData.clear();
    for (const auto &entry : actions.cost_choices_by_ability()) {
        state->abilityCostData.insert(static_cast<quint64>(entry.first),
                                      parseCostData(entry.second, presentationResolver, true));
    }
    state->eligibleRestrictedManaByAbility.clear();
    state->waterbendAbilities.clear();
    for (const auto &entry : actions.mana_payment_by_ability()) {
        if (entry.second.has_waterbend())
            state->waterbendAbilities.insert(static_cast<quint64>(entry.first));
        QSet<quint32> eligibleGroups;
        for (const quint32 groupId : entry.second.eligible_restricted_mana_group_ids()) {
            eligibleGroups.insert(groupId);
        }
        state->eligibleRestrictedManaByAbility.insert(static_cast<quint64>(entry.first), eligibleGroups);
    }
    state->permanentActionsByOid.clear();
    for (const auto &action : actions.permanent_actions()) {
        RuledPermanentAction parsed;
        parsed.kind = action.kind();
        parsed.objectId = action.object_id();
        parsed.zoneChangeGeneration = action.zone_change_generation();
        parsed.label = QString::fromStdString(action.label());
        parsed.manaCost = QString::fromStdString(action.mana_cost());
        if (action.has_face_index()) {
            parsed.faceIndex = action.face_index();
        }
        if (action.has_hand_index()) {
            parsed.handIndex = action.hand_index();
        }
        parsed.faceUpProcedure = action.face_up_procedure();
        parsed.plotForManaCost = action.plot_for_mana_cost();
        for (const quint32 groupId : action.eligible_restricted_mana_group_ids()) {
            parsed.eligibleRestrictedManaGroupIds.insert(groupId);
        }
        state->permanentActionsByOid[parsed.objectId].append(parsed);
    }
    for (const auto &action : actions.zone_ability_actions()) {
        const quint32 oid = action.object_id();
        const int abilityIndex = static_cast<int>(action.ability_index());
        if (oid == 0 || abilityIndex < 0 || !action.has_ability()) {
            continue;
        }
        state->zoneAbilitySourceByOid.insert(oid, action.source_zone());
        state->abilitySourceGenerationByOid.insert(oid, action.zone_change_generation());
        state->zoneAbilityIndicesByOid[oid].insert(abilityIndex);
        if (action.source_zone() == ruled::v1::ABILITY_SOURCE_ZONE_HAND && action.has_hand_index()) {
            state->handAbilityOidBySlot.insert(static_cast<int>(action.hand_index()), oid);
        }
        const auto &ability = action.ability();
        auto &abilities = state->activatedAbilitiesByOid[oid];
        if (abilities.size() <= abilityIndex)
            abilities.resize(abilityIndex + 1);
        abilities[abilityIndex] = parseAbilityInfo(ability, presentationResolver);
    }

    state->resetOpeningHandActionState();
    state->openingUiKind = RuledOpeningUiKind::None;
    state->openingPickSeatIds.clear();
    state->openingBottomSelectedIndices.clear();
    state->openingMulliganCount = 0;
    state->openingKeepHandSize = 0;
    state->openingRedrawHandSize = 0;
    state->openingBottomRemaining = 0;
    state->openingCanKeep = false;
    state->openingCanRedraw = false;
    if (actions.has_opening()) {
        const auto &opening = actions.opening();
        const bool localActor = opening.deciding_player_id() == host->localPlayerId();
        state->openingMulliganCount = static_cast<int>(opening.mulligans_taken());
        switch (opening.stage()) {
            case ruled::v1::OPENING_STAGE_CHOOSE_STARTING_PLAYER:
                if (localActor && !opening.eligible_starting_player_ids().empty()) {
                    state->openingUiKind = RuledOpeningUiKind::ChooseFirst;
                    for (const int seat : opening.eligible_starting_player_ids())
                        state->openingPickSeatIds.append(seat);
                }
                break;
            case ruled::v1::OPENING_STAGE_MULLIGAN:
                state->openingCanKeep = localActor && opening.can_keep();
                state->openingCanRedraw = localActor && opening.can_redraw();
                if (state->openingCanKeep)
                    state->openingKeepHandSize = static_cast<int>(opening.keep_hand_size());
                if (state->openingCanRedraw)
                    state->openingRedrawHandSize = static_cast<int>(opening.redraw_hand_size());
                if (state->openingCanKeep || state->openingCanRedraw)
                    state->openingUiKind = RuledOpeningUiKind::MulliganChoice;
                break;
            case ruled::v1::OPENING_STAGE_HAND_ACTIONS:
                if (localActor && opening.can_finish_hand_actions()) {
                    state->openingUiKind = RuledOpeningUiKind::HandActions;
                    state->openingCanFinishHandActions = true;
                    for (const auto &offer : opening.battlefield_entries()) {
                        const auto &card = offer.card();
                        if (!card.has_object() || !card.object().object_id())
                            continue;
                        const int slot = static_cast<int>(card.hand_index());
                        state->openingEntryCards.insert(slot, card.object());
                        if (offer.exiles_card_from_hand())
                            state->openingEntryExilesCard.insert(slot);
                    }
                    for (const auto &card : opening.exile_candidates())
                        if (card.has_object() && card.object().object_id())
                            state->openingExileCards.insert(static_cast<int>(card.hand_index()), card.object());
                }
                break;
            case ruled::v1::OPENING_STAGE_BOTTOM:
                if (localActor && opening.bottom_cards_remaining() > 0 &&
                    !state->handActionSet(ruled::v1::HAND_ACTION_OPENING_BOTTOM).handIndices.isEmpty()) {
                    state->openingBottomRemaining = static_cast<int>(opening.bottom_cards_remaining());
                    state->openingUiKind = RuledOpeningUiKind::BottomLibrary;
                }
                break;
            default:
                break;
        }
        if (!localActor && opening.stage() != ruled::v1::OPENING_STAGE_UNSPECIFIED &&
            ruled::v1::OpeningStage_IsValid(opening.stage()))
            state->choiceWaitingPlayerId = opening.deciding_player_id();
    }

    ctx.promptFeed += tr("Legal actions:\n");
    for (const auto &l : actions.labels()) {
        ctx.promptFeed += QStringLiteral(" — %1\n").arg(QString::fromStdString(l));
    }
    // CR 605.3a / 733.1: an attack payment exposes its exact reversible activation receipts;
    // use those to drive Undo because costed activations are not in the legacy float-only list.
    int undoableManaCount = static_cast<int>(actions.undoable_mana_abilities());
    if (actions.has_pending_attack_declaration()) {
        const auto &options = actions.pending_attack_declaration().mana_ability_undo_options();
        undoableManaCount = static_cast<int>(std::count_if(
            options.begin(), options.end(), [](const auto &option) { return option.reversible(); }));
    }
    emit state->undoableManaAbilitiesChanged(undoableManaCount);
    // CR 508.1d / 509.1c: engine-reported must-attack / must-block sets that gate the combat
    // confirm controls (see RuledClientState::combatDeclarationSatisfied).
    state->attackRequirementOids.clear();
    for (const quint32 oid : actions.attack_requirement_ids()) {
        state->attackRequirementOids.insert(oid);
    }
    state->minimumAttackRequirementCount = actions.minimum_attack_requirement_count();
    state->attackDeclarationLimits.clear();
    for (const auto &limit : actions.attack_declaration_limits()) {
        state->attackDeclarationLimits.append(limit);
    }
    state->requiredBlockerOids.clear();
    for (const quint32 oid : actions.required_blocker_ids()) {
        state->requiredBlockerOids.insert(oid);
    }
    state->selectableAttackerOids.clear();
    for (const quint32 oid : actions.selectable_attacker_ids()) {
        state->selectableAttackerOids.insert(oid);
    }
    state->legalAttackAssignmentsByAttacker.clear();
    for (const auto &assignment : actions.legal_attack_assignments()) {
        state->legalAttackAssignmentsByAttacker[assignment.attacker_object_id()].append(assignment);
    }
    state->legalBlockAttackerOidsByBlocker.clear();
    for (const auto &pair : actions.legal_block_pairs()) {
        state->legalBlockAttackerOidsByBlocker[pair.blocker_id()].insert(pair.attacker_id());
    }
    state->bandingAttackerOids.clear();
    for (const quint32 oid : actions.banding_attacker_ids()) {
        state->bandingAttackerOids.insert(oid);
    }
    if (state->isAssigningCombatDamage() || actions.combat_damage_offers_size() > 0) {
        state->applyCombatDamageOffers(
            {actions.combat_damage_offers().begin(), actions.combat_damage_offers().end()});
        ctx.combatStateDirty = true;
    }
}

void RuledEventDispatcher::applyNoLegalActions(bool preserveCombatCapabilities)
{
    state->clearHandActions();
    state->pendingAttackDeclaration.reset();
    state->openingBottomSelectedIndices.clear();
    state->openingPickSeatIds.clear();
    state->resetOpeningHandActionState();
    state->openingUiKind = RuledOpeningUiKind::None;
    state->openingMulliganCount = 0;
    state->openingKeepHandSize = 0;
    state->openingRedrawHandSize = 0;
    state->openingBottomRemaining = 0;
    state->openingCanKeep = false;
    state->openingCanRedraw = false;
    state->permanentActionsByOid.clear();
    // Only the explicit relay courtesy shape preserves the current engine snapshot. An
    // authoritative omission retracts every combat capability, just like empty LegalActions.
    if (!preserveCombatCapabilities) {
        state->automation.Clear();
        state->attackRequirementOids.clear();
        state->minimumAttackRequirementCount = 0;
        state->attackDeclarationLimits.clear();
        state->requiredBlockerOids.clear();
        state->selectableAttackerOids.clear();
        state->legalAttackAssignmentsByAttacker.clear();
        state->legalBlockAttackerOidsByBlocker.clear();
        state->bandingAttackerOids.clear();
        state->applyCombatDamageOffers({});
    }
    emit state->undoableManaAbilitiesChanged(0);
}

// ---------------------------------------------------------------------------------------
// Batch epilogue
// ---------------------------------------------------------------------------------------

void RuledEventDispatcher::finishBatch(BatchContext &ctx)
{
    // A source OID can be reused after a zone change. Retain only the captured battlefield
    // incarnation in current-source metadata, reconciling after each batch's ZoneView updates.
    for (auto it = state->stackSourceCapturedOidByStackOid.cbegin();
         it != state->stackSourceCapturedOidByStackOid.cend(); ++it) {
        const quint32 stackOid = it.key();
        const quint32 sourceOid = it.value();
        const auto generation = state->stackSourceGenerationByStackOid.value(stackOid);
        if (state->battlefieldGenerationByOid.contains(sourceOid) &&
            state->battlefieldGenerationByOid.value(sourceOid) == generation) {
            state->stackSourceOidByStackOid.insert(stackOid, sourceOid);
        } else {
            state->stackSourceOidByStackOid.remove(stackOid);
        }
    }
    if (ctx.exileCopySnapshotSeen) {
        QVector<RuledClientHost::ExileCopy> boundCopies;
        for (auto copy : ctx.exileCopies) {
            if (state->exileOidToPlayerId.value(copy.objectId, -1) != copy.playerId ||
                !state->exileOidToServerCardId.contains(copy.objectId)) {
                continue;
            }
            copy.serverCardId = state->exileOidToServerCardId.value(copy.objectId);
            boundCopies.append(copy);
        }
        host->reconcileExileCopies(boundCopies);
    }
    if (ctx.reconcilePublicReveal && !ctx.publicRevealSeen && !ctx.preserveExistingPublicRevealChoice) {
        state->reveals.completeChoice();
    }
    state->pruneCleanupDiscardSelectionAndEmitUi();
    emit state->legalActionsChanged();
    if (ctx.stackTrackingDirty) {
        emit state->stackHasItemsChanged(!state->stackOidOrder.isEmpty());
        emit state->stackOrderChanged(state->stackOidOrder);
    }
    emit state->engineTimeline(ctx.timeline);
    for (const QStringList &cardNames : ctx.privateCardLooks)
        emit state->privateCardLookReceived(cardNames);
    emit state->enginePromptFeed(ctx.promptFeed);
    emit state->openingUiChanged();
    if (ctx.battlefieldMapDirty) {
        emit state->battlefieldMapUpdated();
    }
    if (ctx.combatStateDirty) {
        emit state->combatStateChanged();
    }
    for (const int playerId : ctx.restrictedManaDirtyPlayers) {
        emit state->restrictedManaChanged(playerId);
    }
    // One emit per batch from the settled state (CR 603.3b). A batch that places the picked trigger
    // and immediately offers the rest nets out to "still ordering, here is what's left", so the
    // popup is updated rather than closed and reopened.
    if (ctx.triggerOrderDirty) {
        emit state->triggerOrderUiChanged(state->hasPendingTriggerOrder(), state->triggerOrderCandidates());
    }
    if (ctx.reconcilePublicReveal && !ctx.replacementEffectSeen)
        state->clearPendingChoiceOfKind(RuledClientState::ChoiceKind::ReplacementEffect);
    emit state->replacementEffectUiChanged();
    emit state->targetZoneViewsChanged();
    // Defer so stack window / zone views finish layout before we resolve CardItem positions.
    host->scheduleSpellTargetArrowSync();
}
