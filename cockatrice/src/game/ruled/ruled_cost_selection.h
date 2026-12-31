#ifndef RULED_COST_SELECTION_H
#define RULED_COST_SELECTION_H

#include "ruled_client_state.h"
#include "ruled_counter_quantity_dialog.h"

#include <QCoreApplication>

#include <optional>

struct PendingActivatedAbility;
struct RuledPendingCounterContribution;

[[nodiscard]] std::optional<RuledCounterQuantityDialog::Context>
ruledCounterQuantityContext(const RuledClientState &state,
                            const PendingActivatedAbility &pending,
                            int costIndex,
                            quint32 objectId,
                            quint64 zoneChangeGeneration,
                            const QString &displayName);

[[nodiscard]] std::optional<QVector<RuledPendingCounterContribution>>
ruledCounterQuantityRows(const RuledCounterQuantityDialog::Context &context,
                         const RuledCounterQuantityDialog::Result &result);

/// Wire shape and presentation only. Rust publishes candidates and decides payment legality.
inline bool ruledCostUsesObjectRefs(RuledCostChoiceKind kind)
{
    return kind == RuledCostChoiceKind::Tap || kind == RuledCostChoiceKind::Untap || kind == RuledCostChoiceKind::Blight ||
           kind == RuledCostChoiceKind::ReturnUnblockedAttacker ||
           kind == RuledCostChoiceKind::ReturnTappedCreature;
}

inline bool ruledCostUsesObjectRefs(const RuledCostChoice &choice)
{
    return ruledCostZoneAccepts(choice.zone, RuledCostChoiceZone::Graveyard) || ruledCostUsesObjectRefs(choice.kind) ||
           (choice.kind == RuledCostChoiceKind::Sacrifice && choice.max > 1) ||
           (choice.kind == RuledCostChoiceKind::RemoveCounters && choice.counterSourceId == 0);
}

inline bool ruledCostNeedsConfirmation(const RuledCostChoice &choice)
{
    return ruledCostUsesObjectRefs(choice);
}

inline bool ruledCastCostUsesHandChoice(RuledCastCostOptionKind kind)
{
    return kind == RuledCastCostOptionKind::Behold || kind == RuledCastCostOptionKind::DiscardCard ||
           kind == RuledCastCostOptionKind::ChooseObject;
}

inline bool ruledCastCostUsesPermanentChoice(RuledCastCostOptionKind kind)
{
    return kind == RuledCastCostOptionKind::Behold ||
           kind == RuledCastCostOptionKind::TapPermanentForGenericReduction ||
           kind == RuledCastCostOptionKind::Blight || kind == RuledCastCostOptionKind::TapPermanents ||
           kind == RuledCastCostOptionKind::SacrificePermanent || kind == RuledCastCostOptionKind::ReturnPermanent ||
           kind == RuledCastCostOptionKind::ExilePermanent || kind == RuledCastCostOptionKind::ChooseObject;
}

inline bool ruledCastCostUsesGraveyardChoice(RuledCastCostOptionKind kind)
{
    return kind == RuledCastCostOptionKind::ExileGraveyardCards;
}

inline bool ruledCastCostUsesExileChoice(RuledCastCostOptionKind kind)
{
    return kind == RuledCastCostOptionKind::ChooseObject;
}

inline bool ruledCastCostUsesObjectChoice(RuledCastCostOptionKind kind)
{
    return ruledCastCostUsesHandChoice(kind) || ruledCastCostUsesPermanentChoice(kind) ||
           ruledCastCostUsesGraveyardChoice(kind) || ruledCastCostUsesExileChoice(kind);
}

/// Options paid with a bounded set of generation-bound objects rather than one click.
inline bool ruledCastCostUsesObjectCohort(RuledCastCostOptionKind kind)
{
    return kind == RuledCastCostOptionKind::TapPermanents || kind == RuledCastCostOptionKind::SacrificePermanent ||
           kind == RuledCastCostOptionKind::ReturnPermanent || kind == RuledCastCostOptionKind::ExilePermanent ||
           ruledCastCostUsesGraveyardChoice(kind);
}

/// Options whose additionalManaCost joins the spell's mana cost.
inline bool ruledCastCostAddsMana(RuledCastCostOptionKind kind)
{
    return kind == RuledCastCostOptionKind::Mana || kind == RuledCastCostOptionKind::Waterbend;
}

inline QString ruledCostSelectionPrompt(const RuledCostChoice &choice, const QString &name)
{
    const auto tr = [](const char *text) { return QCoreApplication::translate("RuledCostSelection", text); };
    if (choice.kind == RuledCostChoiceKind::RemoveCountersFromPermanents && choice.counterRemovalGroup)
        return tr("Choose counter contributions from eligible permanents for %1.").arg(name);
    if (choice.zone == RuledCostChoiceZone::Hand)
        return tr("Choose a card to discard for %1.").arg(name);
    if (choice.zone == RuledCostChoiceZone::Graveyard)
        if (choice.aggregateMinimum > 0)
            return tr("Choose graveyard cards with total mana value %1 or greater for %2.")
                .arg(choice.aggregateMinimum)
                .arg(name);
    if (choice.zone == RuledCostChoiceZone::Graveyard)
        return tr("Choose %1 card(s) from your graveyard for %2.").arg(choice.min).arg(name);
    if (choice.zone == RuledCostChoiceZone::BattlefieldOrGraveyard)
        return tr("Choose %1 permanent(s) you control or card(s) in your graveyard to exile for %2.")
            .arg(choice.min)
            .arg(name);
    if (choice.kind == RuledCostChoiceKind::Blight)
        return tr("Blight %1: choose one creature you control for %2.").arg(choice.blightCount).arg(name);
    if (choice.kind == RuledCostChoiceKind::ReturnUnblockedAttacker)
        return tr("Choose an unblocked attacker to return for %1.").arg(name);
    if (choice.kind == RuledCostChoiceKind::ReturnTappedCreature)
        return tr("Choose a tapped creature you control to return to its owner's hand for %1.").arg(name);
    if (choice.kind == RuledCostChoiceKind::RemoveCounters && choice.counterSourceId == 0) {
        const QString counter = choice.counterOptions.isEmpty() ? tr("specified") : choice.counterOptions.front().label;
        return tr("Choose a permanent to remove %1 %2 counter(s) from for %3.")
            .arg(choice.counterCount)
            .arg(counter)
            .arg(name);
    }
    if (choice.kind == RuledCostChoiceKind::Tap)
        if (choice.aggregateMinimum > 0)
            return tr("Choose untapped permanents with total power %1 or greater to tap for %2.")
                .arg(choice.aggregateMinimum)
                .arg(name);
    if (choice.kind == RuledCostChoiceKind::Tap)
        return tr("Choose %1 untapped permanent(s) to tap for %2.").arg(choice.max).arg(name);
    if (choice.kind == RuledCostChoiceKind::Untap)
        return tr("Choose %1 tapped permanent(s) to untap for %2.").arg(choice.max).arg(name);
    if (choice.kind == RuledCostChoiceKind::Sacrifice && choice.max > 1)
        return tr("Choose %1 permanents to sacrifice for %2.").arg(choice.min).arg(name);
    return tr("Choose a permanent to sacrifice for %1.").arg(name);
}

inline QString ruledCastCostSelectionPrompt(const RuledCastCostOption &option)
{
    const auto tr = [](const char *text) { return QCoreApplication::translate("RuledCostSelection", text); };
    if (option.kind == RuledCastCostOptionKind::Blight)
        return tr("%1: click one creature you control.").arg(option.label);
    if (option.kind == RuledCastCostOptionKind::TapPermanentForGenericReduction)
        return tr("%1: click an untapped creature you control.").arg(option.label);
    if (option.kind == RuledCastCostOptionKind::TapPermanents)
        return option.aggregateMinimum > 0
                   ? tr("%1: choose untapped permanents with total power %2 or greater, then confirm.")
                         .arg(option.label)
                         .arg(option.aggregateMinimum)
                   : tr("%1: choose %2 permanent(s), then confirm.").arg(option.label).arg(option.objectMin);
    if (option.kind == RuledCastCostOptionKind::SacrificePermanent)
        return option.objectMax > 1
                   ? tr("%1: choose one or more permanents to sacrifice, then confirm.").arg(option.label)
                   : tr("%1: choose one permanent to sacrifice, then confirm.").arg(option.label);
    if (option.kind == RuledCastCostOptionKind::DiscardCard)
        return tr("%1: click a card in your hand.").arg(option.label);
    if (option.kind == RuledCastCostOptionKind::ReturnPermanent ||
        option.kind == RuledCastCostOptionKind::ExilePermanent)
        return tr("%1: click a permanent you control.").arg(option.label);
    if (option.kind == RuledCastCostOptionKind::ExileGraveyardCards) {
        if (option.contributionKind != RuledObjectContributionKind::ManaValue)
            return tr("%1: choose %2 card(s) in your graveyard, then confirm.").arg(option.label).arg(option.objectMin);
        return option.aggregateMinimum > 0
                   ? tr("%1: choose cards in your graveyard with total mana value %2 or greater, then confirm.")
                         .arg(option.label)
                         .arg(option.aggregateMinimum)
                   : tr("%1: choose cards in your graveyard with at least the total mana value of the targets you "
                        "will choose, then confirm.")
                         .arg(option.label);
    }
    if (option.kind == RuledCastCostOptionKind::ChooseObject)
        return option.validExileGenerations.isEmpty()
                   ? tr("%1: click an authorized card in your hand or permanent you control.").arg(option.label)
                   : tr("%1: click a permanent you control or an authorized card in exile.").arg(option.label);
    return tr("%1: click an authorized card in your hand or permanent you control.").arg(option.label);
}

#endif
