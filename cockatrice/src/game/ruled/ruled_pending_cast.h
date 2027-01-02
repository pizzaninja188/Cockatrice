/**
 * @file ruled_pending_cast.h
 * @ingroup GameLogic
 * @brief Local-player state for an in-progress ruled spell cast or ability activation.
 *
 * This is UI state, not authoritative rules state. The engine supplies every legal action and
 * target set, and validates the completed command. PlayerActions owns one instance and keeps the
 * entry points as thin access to this state holder and the RuledPaymentUi progression bridge.
 */

#ifndef COCKATRICE_RULED_PENDING_CAST_H
#define COCKATRICE_RULED_PENDING_CAST_H

#include "ruled_client_state.h"
#include "ruled_cost_selection.h"

#include <QChar>
#include <QHash>
#include <QList>
#include <QMap>
#include <QString>
#include <QStringList>
#include <QVector>
#include <QtGlobal>
#include <algorithm>
#include <functional>
#include <limits>
#include <numeric>
#include <optional>
#include <variant>

class QWidget;
class CardItem;
class PlayerLogic;
class RuledPlayerActions;

struct RuledCardActionMenuOption
{
    enum class Kind
    {
        CastFace,
        PaymentContribution,
        ActivateAbility,
    };

    Kind kind = Kind::CastFace;
    int index = -1;
    QString label;
    bool enabled = true;
    int manaOptionIndex = 0;
    ruled::v1::CastMethod castMethod = ruled::v1::CAST_METHOD_NORMAL;
    bool prototyped = false;
    quint64 castingPermissionId = 0;
    std::optional<RuledAlternativeCostSource> alternativeCostSource;
};

struct RuledFlexPip
{
    quint32 pipIndex = 0;
    QChar colorA;
    QChar colorB;
    int generic = 0;
    bool phyrexian = false;
    int genericPaid = 0;
};

struct RuledPendingCostSelection
{
    int costIndex = -1;
    RuledCostChoiceZone zone = RuledCostChoiceZone::Battlefield;
    /// Stable Server_Card.id for hand choices; engine ObjectId for battlefield/graveyard choices.
    /// Single-card legacy costs carry one value; bounded graveyard costs carry the complete set.
    QVector<quint32> selectedIds;
    /// Parallel generation snapshot for typed public-zone choices; zero/empty for concealed slots.
    QVector<quint64> selectedGenerations;
    /// Opaque engine option; zero denotes an ordinary object-selection cost.
    quint32 counterOptionId = 0;
};

struct RuledPendingCounterContribution
{
    int costIndex = -1;
    quint32 objectId = 0;
    quint64 zoneChangeGeneration = 0;
    quint32 optionId = 0;
    quint32 count = 0;
    /// Label copied from a matching live offer for display only.
    QString counterLabel;
};

struct RuledOwnedCounterGroupBegin
{
    quint64 draftId = 0;
    int actorPlayerId = -1;
    ruled::v1::BeginAbilityActivation announcement;
    bool acknowledged = false;
    quint64 matchedTransactionId = 0;
};

enum class RuledOwnedCounterGroupBeginUpdate
{
    Ignored,
    Waiting,
    Accepted,
    Rejected,
};

/// The local activation's transaction phase. Each phase stores only the data valid for that
/// phase, so a tentative owned Begin transaction cannot be mistaken for an accepted engine one.
class RuledActivationLifecycle
{
public:
    // Keep the legacy numeric values used by diagnostic snapshots.
    enum class Stage
    {
        Announcing,
        BeginPending,
        Waiting,
        Paying,
        CommitPending,
        CancelPending,
    };

    [[nodiscard]] Stage stage() const
    {
        if (std::holds_alternative<Announcing>(phase_))
            return Stage::Announcing;
        if (std::holds_alternative<BeginPending>(phase_))
            return Stage::BeginPending;
        if (std::holds_alternative<Waiting>(phase_))
            return Stage::Waiting;
        if (std::holds_alternative<Paying>(phase_) || std::holds_alternative<PaymentFailed>(phase_))
            return Stage::Paying;
        if (std::holds_alternative<CommitPending>(phase_))
            return Stage::CommitPending;
        return Stage::CancelPending;
    }

    [[nodiscard]] quint64 transactionId() const
    {
        if (const auto *phase = std::get_if<Waiting>(&phase_))
            return phase->transactionId;
        if (const auto *phase = std::get_if<Paying>(&phase_))
            return phase->transactionId;
        if (const auto *phase = std::get_if<PaymentFailed>(&phase_))
            return phase->transactionId;
        if (const auto *phase = std::get_if<CommitPending>(&phase_))
            return phase->transactionId;
        if (const auto *phase = std::get_if<CancelPending>(&phase_))
            return phase->transactionId;
        return 0;
    }

    [[nodiscard]] quint64 revision() const
    {
        if (const auto *phase = std::get_if<Waiting>(&phase_))
            return phase->revision;
        if (const auto *phase = std::get_if<Paying>(&phase_))
            return phase->revision;
        if (const auto *phase = std::get_if<PaymentFailed>(&phase_))
            return phase->revision;
        if (const auto *phase = std::get_if<CommitPending>(&phase_))
            return phase->revision;
        if (const auto *phase = std::get_if<CancelPending>(&phase_))
            return phase->revision;
        return 0;
    }

    [[nodiscard]] bool hasInitializedPayment() const
    {
        if (const auto *phase = std::get_if<Waiting>(&phase_))
            return phase->paymentInitialized;
        if (std::holds_alternative<Paying>(phase_) || std::holds_alternative<PaymentFailed>(phase_))
            return true;
        if (const auto *phase = std::get_if<CommitPending>(&phase_))
            return phase->paymentInitialized;
        if (const auto *phase = std::get_if<CancelPending>(&phase_))
            return phase->paymentInitialized;
        return false;
    }

    [[nodiscard]] bool paymentFailed() const
    {
        return std::holds_alternative<PaymentFailed>(phase_);
    }

    [[nodiscard]] const RuledOwnedCounterGroupBegin *ownedBegin() const
    {
        const auto *phase = std::get_if<BeginPending>(&phase_);
        return phase && phase->owned ? &*phase->owned : nullptr;
    }

    [[nodiscard]] bool isSubmissionPending() const
    {
        return std::holds_alternative<CommitPending>(phase_) || std::holds_alternative<CancelPending>(phase_);
    }

    void beginOrdinaryAnnouncement()
    {
        phase_ = BeginPending{};
    }

    [[nodiscard]] bool beginOwnedAnnouncement(const RuledOwnedCounterGroupBegin &owned)
    {
        if (stage() != Stage::Announcing || owned.draftId == 0)
            return false;
        phase_ = BeginPending{owned};
        return true;
    }

    /// Record only the first matching transaction while an owned Begin awaits its command ACK.
    /// The transaction becomes authoritative only after both signals have arrived.
    [[nodiscard]] RuledOwnedCounterGroupBeginUpdate
    observeOwnedSnapshot(const ruled::v1::PendingAbilityActivation *matchingSnapshot)
    {
        auto *phase = std::get_if<BeginPending>(&phase_);
        if (!phase || !phase->owned)
            return RuledOwnedCounterGroupBeginUpdate::Ignored;
        if (!matchingSnapshot || matchingSnapshot->transaction_id() == 0)
            return RuledOwnedCounterGroupBeginUpdate::Waiting;

        auto &owned = *phase->owned;
        const quint64 transaction = matchingSnapshot->transaction_id();
        if (owned.matchedTransactionId == 0)
            owned.matchedTransactionId = transaction;
        else if (owned.matchedTransactionId != transaction)
            return RuledOwnedCounterGroupBeginUpdate::Waiting;
        if (!owned.acknowledged)
            return RuledOwnedCounterGroupBeginUpdate::Waiting;

        phase_ = Waiting{transaction, matchingSnapshot->revision(), false};
        return RuledOwnedCounterGroupBeginUpdate::Accepted;
    }

    [[nodiscard]] RuledOwnedCounterGroupBeginUpdate acknowledgeOwned(const RuledOwnedCounterGroupBegin &captured,
                                                                     bool accepted)
    {
        auto *phase = std::get_if<BeginPending>(&phase_);
        if (!phase || !phase->owned || !sameOwnedCapture(*phase->owned, captured))
            return RuledOwnedCounterGroupBeginUpdate::Ignored;
        if (!accepted) {
            if (phase->owned->acknowledged)
                return RuledOwnedCounterGroupBeginUpdate::Ignored;
            phase_ = Announcing{};
            return RuledOwnedCounterGroupBeginUpdate::Rejected;
        }
        if (phase->owned->acknowledged)
            return RuledOwnedCounterGroupBeginUpdate::Ignored;
        phase->owned->acknowledged = true;
        return RuledOwnedCounterGroupBeginUpdate::Waiting;
    }

    void rejectBegin()
    {
        if (std::holds_alternative<BeginPending>(phase_))
            phase_ = Announcing{};
    }

    /// Applies one accepted engine snapshot and returns true exactly when payment needs its
    /// first local initialization. Failed payment and pending submissions survive refreshes.
    [[nodiscard]] bool applyEngineSnapshot(const ruled::v1::PendingAbilityActivation &engine)
    {
        if (engine.transaction_id() == 0)
            return false;
        if (const auto *begin = std::get_if<BeginPending>(&phase_); begin && begin->owned)
            return false;

        const quint64 transaction = engine.transaction_id();
        const bool sameTransaction = transactionId() == transaction;
        const bool wasInitialized = sameTransaction && hasInitializedPayment();
        const bool paying = engine.stage() == ruled::v1::ABILITY_ACTIVATION_STAGE_PAYMENT;

        if (sameTransaction && paymentFailed()) {
            phase_ = PaymentFailed{transaction, engine.revision()};
            return false;
        }
        if (sameTransaction && isSubmissionPending()) {
            const quint64 updatedRevision = engine.revision();
            if (stage() == Stage::CommitPending)
                phase_ = CommitPending{transaction, updatedRevision, wasInitialized || paying};
            else {
                const auto *cancel = std::get_if<CancelPending>(&phase_);
                const auto origin = cancel ? cancel->origin : CancelPending::Origin::Waiting;
                phase_ = CancelPending{transaction, updatedRevision, wasInitialized || paying, origin};
            }
            return paying && !wasInitialized;
        }
        if (paying) {
            phase_ = Paying{transaction, engine.revision()};
            return !wasInitialized;
        }
        phase_ = Waiting{transaction, engine.revision(), wasInitialized};
        return false;
    }

    [[nodiscard]] bool beginCommit()
    {
        if (std::holds_alternative<Announcing>(phase_)) {
            phase_ = CommitPending{0, 0, false};
            return true;
        }
        if (std::holds_alternative<BeginPending>(phase_) || std::holds_alternative<PaymentFailed>(phase_) ||
            isSubmissionPending() || transactionId() == 0) {
            return false;
        }
        phase_ = CommitPending{transactionId(), revision(), hasInitializedPayment()};
        return true;
    }

    [[nodiscard]] bool beginCancel()
    {
        if (transactionId() == 0 || std::holds_alternative<BeginPending>(phase_) || isSubmissionPending())
            return false;
        const auto origin = paymentFailed() ? CancelPending::Origin::FailedPayment : CancelPending::Origin::Waiting;
        phase_ = CancelPending{transactionId(), revision(), hasInitializedPayment(), origin};
        return true;
    }

    void rejectCommit(bool retryableCounterGroup)
    {
        const auto *phase = std::get_if<CommitPending>(&phase_);
        if (!phase)
            return;
        const auto transaction = phase->transactionId;
        const auto revision = phase->revision;
        if (transaction == 0)
            phase_ = Announcing{};
        else if (retryableCounterGroup)
            phase_ = PaymentFailed{transaction, revision};
        else
            phase_ = Paying{transaction, revision};
    }

    void rejectCancel()
    {
        if (const auto *phase = std::get_if<CancelPending>(&phase_)) {
            const auto transaction = phase->transactionId;
            const auto revision = phase->revision;
            const auto paymentInitialized = phase->paymentInitialized;
            const auto origin = phase->origin;
            if (origin == CancelPending::Origin::FailedPayment)
                phase_ = PaymentFailed{transaction, revision};
            else
                phase_ = Waiting{transaction, revision, paymentInitialized};
        }
    }

    [[nodiscard]] bool markPaymentFailed()
    {
        if (std::holds_alternative<PaymentFailed>(phase_))
            return true;
        if (const auto *phase = std::get_if<Paying>(&phase_)) {
            phase_ = PaymentFailed{phase->transactionId, phase->revision};
            return true;
        }
        return false;
    }

    [[nodiscard]] bool retryPayment()
    {
        if (const auto *phase = std::get_if<PaymentFailed>(&phase_)) {
            phase_ = Paying{phase->transactionId, phase->revision};
            return true;
        }
        return false;
    }

    [[nodiscard]] bool manualEdit()
    {
        return retryPayment();
    }

    void reset()
    {
        phase_ = Announcing{};
    }

private:
    struct Announcing
    {
    };
    struct BeginPending
    {
        std::optional<RuledOwnedCounterGroupBegin> owned;
    };
    struct Waiting
    {
        quint64 transactionId = 0;
        quint64 revision = 0;
        bool paymentInitialized = false;
    };
    struct Paying
    {
        quint64 transactionId = 0;
        quint64 revision = 0;
    };
    struct PaymentFailed
    {
        quint64 transactionId = 0;
        quint64 revision = 0;
    };
    struct CommitPending
    {
        quint64 transactionId = 0;
        quint64 revision = 0;
        bool paymentInitialized = false;
    };
    struct CancelPending
    {
        enum class Origin
        {
            Waiting,
            FailedPayment,
        };

        quint64 transactionId = 0;
        quint64 revision = 0;
        bool paymentInitialized = false;
        Origin origin = Origin::Waiting;
    };

    [[nodiscard]] static bool sameOwnedCapture(const RuledOwnedCounterGroupBegin &current,
                                               const RuledOwnedCounterGroupBegin &captured)
    {
        return captured.draftId != 0 && current.draftId == captured.draftId &&
               current.actorPlayerId == captured.actorPlayerId &&
               current.announcement.SerializeAsString() == captured.announcement.SerializeAsString();
    }

    std::variant<Announcing, BeginPending, Waiting, Paying, PaymentFailed, CommitPending, CancelPending> phase_ =
        Announcing{};
};

inline bool ruledCounterSelectionStillLegal(const RuledPendingCostSelection &selection, const RuledCostChoice &choice)
{
    if (choice.kind != RuledCostChoiceKind::RemoveCounters || choice.counterCount == 0 ||
        selection.selectedIds.size() != 1 || selection.selectedGenerations.size() != 1) {
        return false;
    }
    const quint32 objectId = selection.selectedIds.front();
    const quint64 generation = selection.selectedGenerations.front();
    const bool sourceCurrent = choice.counterSourceId != 0
                                   ? objectId == choice.counterSourceId && generation == choice.counterSourceGeneration
                                   : choice.candidateIds.contains(objectId) &&
                                         choice.candidateGenerations.contains(objectId) &&
                                         generation == choice.candidateGenerations.value(objectId);
    return sourceCurrent &&
           std::any_of(choice.counterOptions.cbegin(), choice.counterOptions.cend(), [&](const auto &option) {
               return option.optionId == selection.counterOptionId && option.availableCount >= choice.counterCount;
           });
}

inline void ruledWriteCounterRemoval(const RuledPendingCostSelection &selection, ruled::v1::CostSelection &command)
{
    auto *removal = command.mutable_counter_removal();
    removal->set_option_id(selection.counterOptionId);
    removal->mutable_source()->set_object_id(selection.selectedIds.value(0));
    removal->mutable_source()->set_zone_change_generation(selection.selectedGenerations.value(0));
}

inline void ruledWriteCostObjectRefs(const RuledPendingCostSelection &selection, ruled::v1::CostSelection &command)
{
    auto *objects = selection.zone == RuledCostChoiceZone::Graveyard ? command.mutable_graveyard_objects()
                    : selection.zone == RuledCostChoiceZone::BattlefieldOrGraveyard
                        ? command.mutable_public_objects()
                        : command.mutable_battlefield_objects();
    for (int i = 0; i < selection.selectedIds.size(); ++i) {
        auto *object = objects->add_objects();
        object->set_object_id(selection.selectedIds.at(i));
        object->set_zone_change_generation(selection.selectedGenerations.value(i));
    }
}

/// Local duplicate prevention must not rule out paying non-consuming costs on a creature that
/// is also sacrificed. The engine validates the full transaction, including changed generations.
inline bool ruledCostSelectionConflicts(const RuledCostChoice &choice,
                                        const QVector<RuledCostChoice> &choices,
                                        const RuledPendingCostSelection &already,
                                        quint32 id)
{
    // Hand choices use physical card ids; every other zone uses engine object ids.
    if (already.costIndex == choice.costIndex ||
        (already.zone == RuledCostChoiceZone::Hand) != (choice.zone == RuledCostChoiceZone::Hand) ||
        !already.selectedIds.contains(id))
        return false;
    const auto previous = std::find_if(choices.cbegin(), choices.cend(),
                                       [&already](const auto &entry) { return entry.costIndex == already.costIndex; });
    if (previous == choices.cend())
        return true;
    // Returning a Sneak attacker changes zones and must be exclusive with every other use of
    // that physical permanent. The engine remains authoritative and revalidates generation.
    if (choice.kind == RuledCostChoiceKind::ReturnUnblockedAttacker ||
        previous->kind == RuledCostChoiceKind::ReturnUnblockedAttacker ||
        choice.kind == RuledCostChoiceKind::ReturnTappedCreature ||
        previous->kind == RuledCostChoiceKind::ReturnTappedCreature)
        return true;
    if (choice.kind == RuledCostChoiceKind::Blight || previous->kind == RuledCostChoiceKind::Blight ||
        choice.kind == RuledCostChoiceKind::RemoveCounters || previous->kind == RuledCostChoiceKind::RemoveCounters)
        return false;
    if ((choice.kind == RuledCostChoiceKind::Tap && previous->kind == RuledCostChoiceKind::Sacrifice) ||
        (choice.kind == RuledCostChoiceKind::Sacrifice && previous->kind == RuledCostChoiceKind::Tap))
        return false;
    return true;
}

struct RuledPendingCastCostSelection
{
    enum class ObjectKind
    {
        None,
        Hand,
        Permanent,
        Graveyard,
        Exile,
        /// CR 702.174a: selectedId is the engine player id a gift is promised to.
        Player,
    };
    int groupIndex = -1;
    int optionIndex = -1;
    ObjectKind objectKind = ObjectKind::None;
    /// Stable Server_Card.id for hand choices; engine ObjectId for public-zone choices; engine
    /// player id for a promised gift.
    quint32 selectedId = 0;
    quint64 expectedZoneChangeGeneration = 0;
    int genericCostReduction = 0;
    QVector<quint32> selectedObjectIds;
    QHash<quint32, quint64> selectedObjectGenerations;
    QHash<quint32, qint64> selectedObjectContributions;
    std::optional<quint32> repetitions;
};

struct PendingActivatedAbility
{
    using Stage = RuledActivationLifecycle::Stage;
    bool chosenOpponentTargets = false;
    bool valid = false;
    bool permanentAction = false;
    ruled::v1::PermanentActionKind permanentActionKind = ruled::v1::PERMANENT_ACTION_KIND_UNSPECIFIED;
    std::optional<quint32> permanentActionFaceIndex;
    ruled::v1::FaceUpProcedure permanentActionFaceUpProcedure = ruled::v1::FACE_UP_PROCEDURE_UNSPECIFIED;
    bool permanentActionPlotForManaCost = false;
    ruled::v1::AbilitySourceZone sourceZone = ruled::v1::ABILITY_SOURCE_ZONE_BATTLEFIELD;
    quint64 expectedZoneChangeGeneration = 0;
    quint32 permanentOid = 0;
    int abilityIndex = -1;
    int manaOptionIndex = 0;
    quint32 xValue = 0;
    std::optional<RuledLoyaltyXChoice> loyaltyXChoice;
    quint32 manaSplitFirstColorCount = 0;
    quint64 castingPermissionId = 0;
    QString abilityText;
    QString cardName;
    std::optional<RuledModalSpellOption> selectedMode;
    bool needsTarget = false;
    bool waitingForTarget = false;
    struct Target
    {
        ruled::v1::TargetRef ref;
        quint64 zoneChangeGeneration = 0;
    };
    QVector<Target> selectedTargets;
    int activeTargetGroupPosition = 0;
    bool waitingForCost = false;
    bool deferredReturnTappedCreature = false;
    bool waitingForReturnTappedCreatureCandidate = false;
    QVector<RuledCostChoice> costChoices;
    int nextCostChoice = 0;
    QVector<RuledPendingCostSelection> costSelections;
    bool waitingForMana = false;
    QMap<QChar, int> remainingCost;
    QVector<RuledFlexPip> flexPips;
    QVector<ruled::v1::FlexPipPayment> flexPayments;
    bool targetingCostApplied = false;
    /// Unused part of a reduction that leaves one mana in the cost; zero once applied.
    quint32 flooredGenericReduction = 0;
    bool restartAfterTargetInvalidation = false;
    QVector<RuledPendingCounterContribution> counterGroupContributions;
    bool counterGroupConfirmed = false;
    quint64 draftId = 0;
    QVector<ruled::v1::FlexPipPayment> fixedFlexPayments;
    QString engineLockedCostLabel;

    [[nodiscard]] Stage stage() const
    {
        return lifecycle_.stage();
    }
    [[nodiscard]] quint64 transactionId() const
    {
        return lifecycle_.transactionId();
    }
    [[nodiscard]] quint64 revision() const
    {
        return lifecycle_.revision();
    }
    [[nodiscard]] bool hasInitializedPayment() const
    {
        return lifecycle_.hasInitializedPayment();
    }
    [[nodiscard]] bool paymentFailed() const
    {
        return lifecycle_.paymentFailed();
    }
    [[nodiscard]] const RuledOwnedCounterGroupBegin *ownedBegin() const
    {
        return lifecycle_.ownedBegin();
    }
    [[nodiscard]] bool isSubmissionPending() const
    {
        return lifecycle_.isSubmissionPending();
    }

    void beginOrdinaryAnnouncement()
    {
        lifecycle_.beginOrdinaryAnnouncement();
    }
    [[nodiscard]] bool beginOwnedAnnouncement(const RuledOwnedCounterGroupBegin &owned)
    {
        return lifecycle_.beginOwnedAnnouncement(owned);
    }
    [[nodiscard]] RuledOwnedCounterGroupBeginUpdate
    observeOwnedSnapshot(const ruled::v1::PendingAbilityActivation *matchingSnapshot)
    {
        return lifecycle_.observeOwnedSnapshot(matchingSnapshot);
    }
    [[nodiscard]] RuledOwnedCounterGroupBeginUpdate acknowledgeOwned(const RuledOwnedCounterGroupBegin &captured,
                                                                     bool accepted)
    {
        return lifecycle_.acknowledgeOwned(captured, accepted);
    }
    void rejectBegin()
    {
        lifecycle_.rejectBegin();
    }
    [[nodiscard]] bool applyEngineSnapshot(const ruled::v1::PendingAbilityActivation &engine)
    {
        return lifecycle_.applyEngineSnapshot(engine);
    }
    [[nodiscard]] bool beginCommit()
    {
        return lifecycle_.beginCommit();
    }
    [[nodiscard]] bool beginCancel()
    {
        return lifecycle_.beginCancel();
    }
    void rejectCommit(bool retryableCounterGroup)
    {
        lifecycle_.rejectCommit(retryableCounterGroup);
    }
    void rejectCancel()
    {
        lifecycle_.rejectCancel();
    }
    [[nodiscard]] bool markPaymentFailed()
    {
        return lifecycle_.markPaymentFailed();
    }
    [[nodiscard]] bool retryPayment()
    {
        return lifecycle_.retryPayment();
    }
    [[nodiscard]] bool manualEdit()
    {
        return lifecycle_.manualEdit();
    }
    void resetLifecycle()
    {
        lifecycle_.reset();
    }

    /// Shared activation identity and selected target payload; payment cohorts are appended by the host.
    void writeActivationHeader(ruled::v1::ActivateAbility &command) const
    {
        command.set_source_object_id(permanentOid);
        command.set_source_zone(sourceZone);
        command.set_expected_zone_change_generation(expectedZoneChangeGeneration);
        command.set_ability_index(static_cast<quint32>(abilityIndex));
        command.set_mana_option_index(static_cast<quint32>(manaOptionIndex));
        command.set_x_value(xValue);
        command.set_mana_split_first_color_count(manaSplitFirstColorCount);
        if (selectedMode) {
            auto *mode = command.add_selected_modes();
            mode->set_mode_index(static_cast<quint32>(selectedMode->modeIndex));
            for (const auto &target : selectedTargets) {
                auto *targetRef = mode->add_targets();
                *targetRef = target.ref;
                if (target.ref.kind() == ruled::v1::TARGET_REF_KIND_PERMANENT) {
                    targetRef->set_expected_zone_change_generation(target.zoneChangeGeneration);
                }
            }
            return;
        }
        for (const auto &target : selectedTargets) {
            *command.add_targets() = target.ref;
        }
    }

private:
    RuledActivationLifecycle lifecycle_;
};

[[nodiscard]] bool ruledStageCounterContributions(
    PendingActivatedAbility &pending,
    int costIndex,
    quint32 objectId,
    quint64 zoneChangeGeneration,
    const QVector<RuledPendingCounterContribution> &replacementRows);
[[nodiscard]] bool ruledReconcileCounterContributions(PendingActivatedAbility &pending,
                                                      const QVector<RuledCostChoice> &currentChoices);
[[nodiscard]] bool ruledConfirmCounterContributions(PendingActivatedAbility &pending);
[[nodiscard]] std::optional<ruled::v1::BeginAbilityActivation> ruledBuildCounterGroupBegin(
    const RuledClientState &state,
    const PendingActivatedAbility &pending,
    const QVector<ruled::v1::FlexPipPayment> &flexPayments);

template <typename Prompt>
[[nodiscard]] inline bool ruledApplyLoyaltyXChoice(PendingActivatedAbility &pending,
                                                    const RuledLoyaltyXChoice &choice,
                                                    Prompt &&prompt)
{
    if (!choice.isValid()) {
        return false;
    }
    const auto selectedX = prompt(choice.minX, choice.maxX);
    if (!selectedX || *selectedX < choice.minX || *selectedX > choice.maxX) {
        return false;
    }
    pending.xValue = *selectedX;
    pending.loyaltyXChoice = choice;
    return true;
}

[[nodiscard]] inline int ruledActivatedManaXPipCount(const QString &manaCost, bool hasCounterManaSplit)
{
    return hasCounterManaSplit ? 0 : manaCost.count(QLatin1Char('X'), Qt::CaseInsensitive);
}

/// The UI stores unpaid generic mana in an int; the bound is representational, not an
/// affordability guess, because players may produce mana during an activation.
[[nodiscard]] inline quint32 ruledActivatedXChoiceMaximum(const PendingActivatedAbility &pending, int xPips)
{
    if (xPips <= 0 || pending.remainingCost.value(QChar('X'), 0) < xPips) {
        return 0;
    }
    const int fixedGeneric = pending.remainingCost.value(QChar('X'), 0) - xPips;
    return static_cast<quint32>((std::numeric_limits<int>::max() - fixedGeneric) / xPips);
}

/// Convert each printed {X} mana pip from the parser's one-generic placeholder to chosen X.
/// The caller cancels the whole pending activation when the prompt returns no value.
[[nodiscard]] inline bool
ruledApplyActivatedXChoice(PendingActivatedAbility &pending, int xPips, std::optional<quint32> chosenX)
{
    if (!chosenX || xPips <= 0 || pending.remainingCost.value(QChar('X'), 0) < xPips ||
        *chosenX > ruledActivatedXChoiceMaximum(pending, xPips)) {
        return false;
    }
    pending.xValue = *chosenX;
    const int generic = pending.remainingCost.value(QChar('X'), 0) - xPips + xPips * static_cast<int>(*chosenX);
    if (generic > 0) {
        pending.remainingCost[QChar('X')] = generic;
    } else {
        pending.remainingCost.remove(QChar('X'));
    }
    return true;
}

enum class RuledXCounterManaPromptStep
{
    ChooseX,
    ChooseFirstColorCount,
};

struct RuledXCounterManaSelection
{
    quint32 xValue = 0;
    quint32 firstColorCount = 0;
};

/// Run the two bounded choices for a storage-counter mana ability. Keeping the prompt progression
/// here lets the UI and headless tests share the same zero-X, range, and cancellation behavior.
template <typename Prompt>
[[nodiscard]] inline std::optional<RuledXCounterManaSelection> ruledPromptXCounterManaSplit(quint32 maximumX,
                                                                                            Prompt &&prompt)
{
    const auto xValue = prompt(RuledXCounterManaPromptStep::ChooseX, maximumX);
    if (!xValue || *xValue > maximumX) {
        return std::nullopt;
    }
    if (*xValue == 0) {
        return RuledXCounterManaSelection{0, 0};
    }
    const auto firstColorCount = prompt(RuledXCounterManaPromptStep::ChooseFirstColorCount, *xValue);
    if (!firstColorCount || *firstColorCount > *xValue) {
        return std::nullopt;
    }
    return RuledXCounterManaSelection{*xValue, *firstColorCount};
}

struct RuledGraveyardCostSelectionProgress
{
    qint64 required = 0;
    qint64 selected = 0;
    bool confirmable = false;
    RuledCostChoiceZone zone = RuledCostChoiceZone::Graveyard;
};

/// Reconstruct the visible graveyard-cost transaction from the current engine-authored choice.
/// Generic prompt refreshes use this instead of defaulting to 0/0, and stale, duplicate, or
/// non-candidate object ids never contribute to the visible selected count.
template <typename PendingPayment>
[[nodiscard]] inline std::optional<RuledGraveyardCostSelectionProgress>
ruledPendingGraveyardCostSelectionProgress(const PendingPayment &pending)
{
    if (!pending.valid || !pending.waitingForCost || pending.nextCostChoice < 0 ||
        pending.nextCostChoice >= pending.costChoices.size()) {
        return std::nullopt;
    }
    const auto &choice = pending.costChoices.at(pending.nextCostChoice);
    if (!ruledCostNeedsConfirmation(choice)) {
        return std::nullopt;
    }

    QVector<quint32> validSelectedIds;
    const auto selection =
        std::find_if(pending.costSelections.cbegin(), pending.costSelections.cend(), [&choice](const auto &entry) {
            return entry.costIndex == choice.costIndex && entry.zone == choice.zone;
        });
    if (selection != pending.costSelections.cend()) {
        for (const quint32 objectId : selection->selectedIds) {
            if (ruledCostUsesObjectRefs(choice)) {
                const int index = selection->selectedIds.indexOf(objectId);
                if (!choice.candidateGenerations.contains(objectId) || index >= selection->selectedGenerations.size() ||
                    selection->selectedGenerations.at(index) != choice.candidateGenerations.value(objectId))
                    continue;
            }
            if (choice.candidateIds.contains(objectId) && !validSelectedIds.contains(objectId)) {
                validSelectedIds.append(objectId);
            }
        }
    }

    const qint64 selected = choice.aggregateMinimum > 0
                                ? std::accumulate(validSelectedIds.cbegin(), validSelectedIds.cend(), qint64{0},
                                                  [&choice](qint64 total, quint32 objectId) {
                                                      return total + choice.candidateContributions.value(objectId);
                                                  })
                                : validSelectedIds.size();
    const qint64 required = choice.aggregateMinimum > 0 ? choice.aggregateMinimum : choice.min;
    return RuledGraveyardCostSelectionProgress{
        required,
        selected,
        selected >= required && (choice.aggregateMinimum > 0 || selected <= choice.max),
        choice.zone,
    };
}

template <typename PendingPayment>
[[nodiscard]] inline bool ruledPendingGraveyardCostSelectionContains(const PendingPayment &pending, quint32 objectId)
{
    if (objectId == 0 || !ruledPendingGraveyardCostSelectionProgress(pending).has_value()) {
        return false;
    }
    const auto &choice = pending.costChoices.at(pending.nextCostChoice);
    if (!choice.candidateIds.contains(objectId)) {
        return false;
    }
    return std::any_of(pending.costSelections.cbegin(), pending.costSelections.cend(),
                       [&choice, objectId](const auto &selection) {
                           return selection.costIndex == choice.costIndex && selection.zone == choice.zone &&
                                  selection.selectedIds.contains(objectId);
                       });
}

/// A selected activated mode remains valid only while the same selectable one-mode offer is
/// present for the source's current incarnation. The state view owns the latest target data.
[[nodiscard]] inline const RuledModalSpellOption *ruledCurrentActivatedAbilityMode(
    const RuledClientState &state, const PendingActivatedAbility &pending)
{
    if (!pending.selectedMode) {
        return nullptr;
    }
    const auto offer = state.activatedAbilityModesByAbility.constFind(
        RuledClientState::abilityTargetKey(pending.permanentOid, pending.abilityIndex));
    if (offer == state.activatedAbilityModesByAbility.cend() || offer->minModes != 1 || offer->maxModes != 1) {
        return nullptr;
    }
    const RuledModalSpellOption *selected = nullptr;
    for (const auto &mode : offer->modes) {
        if (mode.modeIndex != pending.selectedMode->modeIndex) {
            continue;
        }
        if (selected) {
            return nullptr;
        }
        selected = &mode;
    }
    return selected && selected->selectable ? selected : nullptr;
}

[[nodiscard]] inline bool ruledPendingLoyaltyXOfferStillCurrent(const RuledClientState &state,
                                                                const PendingActivatedAbility &pending);

[[nodiscard]] inline bool ruledPendingAbilityCostChoiceKindSupported(RuledCostChoiceKind kind)
{
    switch (kind) {
        case RuledCostChoiceKind::Discard:
        case RuledCostChoiceKind::Sacrifice:
        case RuledCostChoiceKind::Exile:
        case RuledCostChoiceKind::Tap:
        case RuledCostChoiceKind::Blight:
        case RuledCostChoiceKind::RemoveCounters:
        case RuledCostChoiceKind::ReturnUnblockedAttacker:
        case RuledCostChoiceKind::ReturnTappedCreature:
        case RuledCostChoiceKind::RemoveCountersFromPermanents:
            return true;
        case RuledCostChoiceKind::Unspecified:
            return false;
    }
    return false;
}

[[nodiscard]] inline bool ruledPendingAbilityCostChoicesSupported(const QVector<RuledCostChoice> &choices)
{
    return ruledCounterRemovalGroupChoicesWellFormed(choices) &&
           std::all_of(choices.cbegin(), choices.cend(), [](const RuledCostChoice &choice) {
               return ruledPendingAbilityCostChoiceKindSupported(choice.kind);
           });
}

/// Revalidate the source identity of a pending activated-ability-shaped UI transaction. Generic
/// permanent actions deliberately carry no activated-ability index, so they must be matched
/// against the engine's typed action list instead.
[[nodiscard]] inline bool ruledPendingAbilitySourceStillCurrent(const RuledClientState &state,
                                                                const PendingActivatedAbility &pending)
{
    // The engine owns a submitted announcement or commit even when its live ability/grant is no
    // longer published. Each stage survives the short gap before its authoritative reply arrives.
    if (pending.stage() == PendingActivatedAbility::Stage::BeginPending ||
        (pending.stage() == PendingActivatedAbility::Stage::CommitPending && pending.transactionId() == 0))
        return true;
    if (pending.transactionId() != 0) {
        return state.pendingAbilityActivation &&
               state.pendingAbilityActivation->transaction_id() == pending.transactionId() &&
               state.pendingAbilityActivation->source_object_id() == pending.permanentOid &&
               state.pendingAbilityActivation->source_zone_change_generation() ==
                   pending.expectedZoneChangeGeneration &&
               state.pendingAbilityActivation->ability_index() == static_cast<quint32>(pending.abilityIndex);
    }
    if (pending.permanentAction) {
        return state
            .permanentActionFor(pending.permanentOid, pending.expectedZoneChangeGeneration, pending.permanentActionKind,
                                pending.permanentActionFaceIndex, pending.permanentActionFaceUpProcedure,
                                pending.permanentActionPlotForManaCost)
            .has_value();
    }
    const bool sourceStillCurrent =
        state.abilitySourceGeneration(pending.permanentOid) == pending.expectedZoneChangeGeneration &&
        state.activatedAbilityIndicesForOid(pending.permanentOid).contains(pending.abilityIndex) &&
        (!pending.selectedMode || ruledCurrentActivatedAbilityMode(state, pending));
    if (!sourceStillCurrent ||
        (pending.loyaltyXChoice && !ruledPendingLoyaltyXOfferStillCurrent(state, pending))) {
        return false;
    }
    return ruledPendingAbilityCostChoicesSupported(
               state.abilityCostChoices(pending.permanentOid, pending.abilityIndex)) &&
           ruledPendingAbilityCostChoicesSupported(pending.costChoices);
}

/// Gate a side-effecting activated-cost UI operation at its shared production prefix. The cancel
/// callback may clear `pending`, so no pending state is read after either callback runs.
template <typename Cancel, typename Operation>
inline void ruledDispatchPendingAbilityCostOperation(const RuledClientState &state,
                                                     PendingActivatedAbility &pending,
                                                     Cancel cancel,
                                                     Operation operation)
{
    if (!pending.valid) {
        return;
    }
    if (!ruledPendingAbilitySourceStillCurrent(state, pending)) {
        cancel();
        return;
    }
    operation();
}

[[nodiscard]] inline bool ruledPendingLoyaltyXOfferStillCurrent(const RuledClientState &state,
                                                                const PendingActivatedAbility &pending)
{
    if (!pending.valid || pending.permanentAction || pending.permanentOid == 0 || pending.abilityIndex < 0 ||
        pending.transactionId() != 0 || !pending.loyaltyXChoice || !pending.loyaltyXChoice->isValid()) {
        return false;
    }
    if (state.abilitySourceZone(pending.permanentOid) != pending.sourceZone ||
        state.abilitySourceGeneration(pending.permanentOid) != pending.expectedZoneChangeGeneration ||
        !state.activatedAbilityIndicesForOid(pending.permanentOid).contains(pending.abilityIndex)) {
        return false;
    }
    const auto offered = state.activatedAbilityForOid(pending.permanentOid, pending.abilityIndex);
    return offered && offered->activatable && !offered->hasConflictingLoyaltyXCost() && offered->loyaltyXChoice &&
           offered->loyaltyXChoice->isValid() && *offered->loyaltyXChoice == *pending.loyaltyXChoice &&
           state.abilityActivatable(pending.permanentOid, pending.abilityIndex) &&
           (!pending.selectedMode || ruledCurrentActivatedAbilityMode(state, pending));
}

struct PendingRuledSpellCast
{
    enum class Stage
    {
        Announcing,
        BeginPending,
        Paying,
        CommitPending,
        CancelPending,
    };

    bool hasConvoke = false;
    // Local announcement identity, preserved by nested-payment snapshots.
    quint64 draftId = 0;
    Stage stage = Stage::Announcing;
    quint64 engineTransactionId = 0;
    quint32 reservedObjectId = 0;
    bool resolutionTimeOffer = false;
    /// Exact engine prompt that authorized a resolution-time cast; zero for ordinary casts.
    quint64 resolutionPromptId = 0;

    struct SelectedMode
    {
        int modeIndex = -1;
        QString label;
        bool needsTarget = false;
        RuledSpellTargetData targets;
        QVector<quint32> selectedTargetOids;
        QVector<quint32> selectedTargetDamages;
        QVector<QVector<quint32>> selectedTargetOidsByGroup;
        QVector<QVector<quint32>> selectedTargetDamagesByGroup;
        int linkedCastCostGroupIndex = -1;
        int linkedCastCostOptionIndex = -1;
    };

    int handIndex = -1;
    RuledCastSource source = RuledCastSource::Hand;
    ruled::v1::CastMethod castMethod = ruled::v1::CAST_METHOD_NORMAL;
    quint64 sourceZoneChangeGeneration = 0;
    quint64 castingPermissionId = 0;
    bool prototyped = false;
    std::optional<RuledAlternativeCostSource> alternativeCostSource;
    /// Mirrors the current spell or modal option; only ChooseAtCast collects allocations.
    ruled::v1::DamageDivision damageDivision = ruled::v1::DAMAGE_DIVISION_CHOOSE_AT_CAST;
    int faceIndex = 0;
    QString cardName;
    QMap<QChar, int> remainingCost;
    QVector<quint32> selectedTargetOids;
    QVector<quint32> selectedTargetDamages;
    QVector<QVector<quint32>> selectedTargetOidsByGroup;
    QVector<QVector<quint32>> selectedTargetDamagesByGroup;
    int activeTargetGroupPosition = -1;
    bool waitingForTarget = false;
    bool valid = false;
    int minTargets = 1;
    int maxTargets = 0;
    int fixedDamage = 0;
    bool isDamageTargets = false;
    bool inDamageAllocationMode = false;
    /// The split covers counters instead of damage. Counter shares use the same per-target amounts
    /// (selectedTargetDamages) and the same on-board steps until the command is built.
    bool dividesCounters = false;
    int damageAllocationTotal = 0;
    QVector<int> targetDamageAllocations;
    int xPips = 0;
    /// Smallest X the engine accepts for this offer.
    int minimumX = 0;
    int xValue = 0;
    int genericCostReduction = 0;
    int castCostGenericReduction = 0;
    QString typedCostReduction;
    bool manaCostFinalized = false;
    QVector<RuledFlexPip> flexPips;
    QVector<ruled::v1::FlexPipPayment> flexPayments;
    bool waitingForCost = false;
    QVector<RuledCostChoice> costChoices;
    int nextCostChoice = 0;
    QVector<RuledPendingCostSelection> costSelections;
    QVector<RuledCastCostGroup> castCostGroups;
    int nextCastCostGroup = 0;
    bool waitingForCastCostObject = false;
    int activeCastCostOption = -1;
    QString castCostObjectError;
    QVector<RuledPendingCastCostSelection> castCostSelections;
    /// Every option owned by a mode is chosen only through that mode. This prevents the generic
    /// additional-cost picker from independently toggling a Spree cost.
    QSet<QPair<int, int>> modeLinkedCastCosts;
    QVector<QPair<int, int>> selectedModeLinkedCastCosts;
    bool submissionPending = false;
    QVector<SelectedMode> selectedModes;
    int activeModePosition = -1;
};

[[nodiscard]] inline int ruledCastCostGroupSelectionCount(const PendingRuledSpellCast &spell, int groupIndex)
{
    return static_cast<int>(
        std::count_if(spell.castCostSelections.cbegin(), spell.castCostSelections.cend(),
                      [groupIndex](const auto &selection) { return selection.groupIndex == groupIndex; }));
}

[[nodiscard]] inline bool
ruledCastCostOptionAlreadySelected(const PendingRuledSpellCast &spell, int groupIndex, int optionIndex)
{
    return std::any_of(spell.castCostSelections.cbegin(), spell.castCostSelections.cend(),
                       [groupIndex, optionIndex](const auto &selection) {
                           return selection.groupIndex == groupIndex && selection.optionIndex == optionIndex;
                       });
}

/// Generic mana the chosen options take off the spell's cost ("costs {2} less if it's bargained",
/// "costs {1} less for each permanent sacrificed this way").
[[nodiscard]] inline qint64 ruledChosenCastCostGenericReduction(const PendingRuledSpellCast &spell)
{
    qint64 total = 0;
    for (const auto &selection : spell.castCostSelections) {
        for (const auto &group : spell.castCostGroups) {
            if (group.groupIndex != selection.groupIndex) {
                continue;
            }
            for (const auto &option : group.options) {
                if (option.optionIndex == selection.optionIndex) {
                    total += option.genericCostReduction + static_cast<qint64>(option.genericCostReductionPerObject) *
                                                               selection.selectedObjectIds.size();
                }
            }
        }
    }
    return total;
}

/// True for a group the spell doesn't have because the cost option that adds it isn't chosen, or
/// because the announced X is 0.
[[nodiscard]] inline bool ruledTargetGroupIsWithheld(const RuledTargetGroupData &group)
{
    return (group.requiredCastCost.has_value() || group.countFromX != RuledTargetCountFromX::None) &&
           group.maxTargets == 0;
}

/// Give each target group that depends on a cast-cost option or on X the shape the choices made so
/// far select. Targets that need an unchosen option stay visible, because clicking one asks for it.
inline void ruledResolveConditionalTargetGroups(RuledSpellTargetData &data, const PendingRuledSpellCast &spell)
{
    if (data.groups.isEmpty()) {
        return;
    }
    for (auto &group : data.groups) {
        if (group.requiredCastCost &&
            ruledCastCostOptionAlreadySelected(spell, group.requiredCastCost->costGroupIndex,
                                               group.requiredCastCost->costOptionIndex)) {
            group.minTargets = group.requiredCastCost->minTargets;
            group.maxTargets = group.requiredCastCost->maxTargets;
        }
        if (group.countFromX == RuledTargetCountFromX::Exactly) {
            group.minTargets = spell.xValue;
            group.maxTargets = spell.xValue;
        } else if (group.countFromX == RuledTargetCountFromX::UpTo) {
            group.maxTargets = qMin(group.maxTargets, spell.xValue);
            group.minTargets = qMin(group.minTargets, group.maxTargets);
        }
        if (ruledTargetGroupIsWithheld(group)) {
            group.validPermanentIds.clear();
            group.validPermanentGenerations.clear();
            group.validStackIds.clear();
            group.validGraveyardIds.clear();
            group.validExileIds.clear();
            group.validPlayerIds.clear();
        }
    }
    for (const auto &requirement : data.castCostRequirements) {
        if (!ruledCastCostOptionAlreadySelected(spell, requirement.costGroupIndex, requirement.costOptionIndex)) {
            continue;
        }
        for (auto &group : data.groups) {
            if (group.groupIndex != requirement.groupIndex) {
                continue;
            }
            for (const auto &candidate : requirement.excludedTargets) {
                switch (candidate.kind) {
                    case ruled::v1::TARGET_REF_KIND_PERMANENT:
                        group.validPermanentIds.remove(candidate.oid);
                        break;
                    case ruled::v1::TARGET_REF_KIND_STACK:
                        group.validStackIds.remove(candidate.oid);
                        break;
                    case ruled::v1::TARGET_REF_KIND_GRAVEYARD:
                        group.validGraveyardIds.remove(candidate.oid);
                        break;
                    case ruled::v1::TARGET_REF_KIND_EXILE:
                        group.validExileIds.remove(candidate.oid);
                        break;
                    case ruled::v1::TARGET_REF_KIND_PLAYER:
                        group.validPlayerIds.remove(candidate.oid);
                        break;
                    default:
                        break;
                }
            }
        }
    }
    // The flat fields mirror the first group.
    static_cast<RuledTargetGroupData &>(data) = data.groups.first();
}

[[nodiscard]] inline bool ruledCastCostGroupCanConfirm(const PendingRuledSpellCast &spell,
                                                       const RuledCastCostGroup &group)
{
    const int selected = ruledCastCostGroupSelectionCount(spell, group.groupIndex);
    return selected >= group.min && selected <= group.max;
}

/// Choosing the sole allowed group entry is the declaration. Wider groups stay open so the player
/// can build the intended subset before confirming it.
[[nodiscard]] inline bool ruledCastCostGroupSelectionCompletesImmediately(const PendingRuledSpellCast &spell,
                                                                          const RuledCastCostGroup &group)
{
    return group.max == 1 && ruledCastCostGroupSelectionCount(spell, group.groupIndex) == 1 &&
           ruledCastCostGroupCanConfirm(spell, group);
}

/// A required exactly-one permanent cost object completes on the object click. Wider cohorts stay
/// open for explicit confirmation so the player can select the intended set.
[[nodiscard]] inline bool ruledCastCostObjectSelectionCompletesImmediately(const RuledCastCostOption &option,
                                                                           int selectedObjectCount,
                                                                           bool selectionCanConfirm)
{
    return option.objectMax == 1 && selectedObjectCount == 1 && selectionCanConfirm;
}

/// A required exactly-one target group completes on the target click. Every other legal range
/// needs an explicit confirmation surface, including optional 0-1 groups where confirming zero
/// targets is semantically different from cancelling the entire cast.
[[nodiscard]] inline bool ruledTargetRangeUsesExplicitConfirmation(int minTargets, int maxTargets)
{
    return minTargets == 0 || maxTargets != 1;
}

[[nodiscard]] inline bool ruledTargetGroupUsesExplicitConfirmation(const RuledTargetGroupData &group)
{
    return ruledTargetRangeUsesExplicitConfirmation(group.minTargets, group.maxTargets);
}

[[nodiscard]] inline bool ruledPendingTargetSelectionCanConfirm(const PendingRuledSpellCast &spell)
{
    const int selected = spell.selectedTargetOids.size();
    return spell.valid && spell.waitingForTarget &&
           ruledTargetRangeUsesExplicitConfirmation(spell.minTargets, spell.maxTargets) &&
           selected >= spell.minTargets && selected <= spell.maxTargets;
}

enum class RuledPendingPaymentAction
{
    None,
    CastSpell,
    ActivateAbility,
};

/// Physical surface the user clicked while a CR 115 target choice is pending.
enum class RuledTargetCandidateKind
{
    Battlefield,
    Stack,
    Graveyard,
    Exile,
    Player,
};

/// Preserve the clicked surface's identity domain even when a player ID and ObjectId have the same
/// integer representation in a synthetic or malformed client view.
[[nodiscard]] inline ruled::v1::TargetRefKind ruledTargetCandidateRefKind(RuledTargetCandidateKind kind)
{
    switch (kind) {
        case RuledTargetCandidateKind::Battlefield:
            return ruled::v1::TARGET_REF_KIND_PERMANENT;
        case RuledTargetCandidateKind::Stack:
            return ruled::v1::TARGET_REF_KIND_STACK;
        case RuledTargetCandidateKind::Graveyard:
            return ruled::v1::TARGET_REF_KIND_GRAVEYARD;
        case RuledTargetCandidateKind::Exile:
            return ruled::v1::TARGET_REF_KIND_EXILE;
        case RuledTargetCandidateKind::Player:
            return ruled::v1::TARGET_REF_KIND_PLAYER;
    }
    return ruled::v1::TARGET_REF_KIND_UNSPECIFIED;
}

/// Tri-state result lets normal/freeform handling continue when no target choice exists, while an
/// illegal candidate consumes the click before CardItem/PlayerTarget can perform another action.
enum class RuledTargetClickEligibility
{
    NotTargeting,
    Legal,
    Illegal,
};

enum class RuledCastCostCandidateKind
{
    Hand,
    Permanent,
    Graveyard,
    Exile,
};

/// Engine-authored click affordance for the object stage of a cast-cost option. This stays
/// separate from CR 115 targeting: behold is a nontargeted cost choice, but the card surface still
/// needs the same legal/illegal cursor contract while the local transaction is staged.
[[nodiscard]] inline RuledTargetClickEligibility
ruledCastCostObjectEligibility(const PendingRuledSpellCast &spell, RuledCastCostCandidateKind kind, quint32 id)
{
    if (!spell.valid || !spell.waitingForCastCostObject) {
        return RuledTargetClickEligibility::NotTargeting;
    }
    if (spell.nextCastCostGroup < 0 || spell.nextCastCostGroup >= spell.castCostGroups.size()) {
        return RuledTargetClickEligibility::Illegal;
    }
    const auto &group = spell.castCostGroups.at(spell.nextCastCostGroup);
    const auto option = std::find_if(group.options.cbegin(), group.options.cend(), [&spell](const auto &entry) {
        return entry.optionIndex == spell.activeCastCostOption;
    });
    if (option == group.options.cend() || !option->selectable || !ruledCastCostUsesObjectChoice(option->kind)) {
        return RuledTargetClickEligibility::Illegal;
    }
    bool legal = false;
    switch (kind) {
        case RuledCastCostCandidateKind::Hand:
            legal = ruledCastCostUsesHandChoice(option->kind) && option->validHandIndices.contains(id);
            break;
        case RuledCastCostCandidateKind::Permanent:
            legal = ruledCastCostUsesPermanentChoice(option->kind) && option->validPermanentIds.contains(id);
            break;
        case RuledCastCostCandidateKind::Graveyard:
            legal = ruledCastCostUsesGraveyardChoice(option->kind) && option->validPermanentIds.contains(id);
            break;
        case RuledCastCostCandidateKind::Exile:
            legal = ruledCastCostUsesExileChoice(option->kind) && option->validExileGenerations.contains(id);
            break;
    }
    return legal ? RuledTargetClickEligibility::Legal : RuledTargetClickEligibility::Illegal;
}

/// Cast-cost groups are declarations made before targeting and mana payment. Merely displaying
/// the current group's option buttons does not complete that declaration: finalizing mana there
/// would freeze the unreduced cost before Harmonize can record the selected creature's power.
[[nodiscard]] inline bool ruledCastCostGroupsComplete(const PendingRuledSpellCast &spell)
{
    return spell.valid && !spell.waitingForCastCostObject && spell.nextCastCostGroup >= spell.castCostGroups.size();
}

[[nodiscard]] inline bool
ruledTargetDataContains(const RuledTargetGroupData &data, RuledTargetCandidateKind kind, quint32 oid, int localPlayerId)
{
    switch (kind) {
        case RuledTargetCandidateKind::Battlefield:
            return data.validPermanentIds.contains(oid);
        case RuledTargetCandidateKind::Stack:
            return data.validStackIds.contains(oid);
        case RuledTargetCandidateKind::Graveyard:
            return data.validGraveyardIds.contains(oid);
        case RuledTargetCandidateKind::Exile:
            return data.validExileIds.contains(oid);
        case RuledTargetCandidateKind::Player:
            return data.validPlayerIds.contains(oid);
    }
    return false;
}

/// Encode the physical surface represented by an engine ObjectId. The candidate group is
/// authoritative; this exists because player ids and object ids intentionally share integers.
[[nodiscard]] inline ruled::v1::TargetRefKind
ruledTargetRefKind(const RuledTargetGroupData &data, quint32 oid, int localPlayerId)
{
    if (data.validGraveyardIds.contains(oid)) {
        return ruled::v1::TARGET_REF_KIND_GRAVEYARD;
    }
    if (data.validExileIds.contains(oid)) {
        return ruled::v1::TARGET_REF_KIND_EXILE;
    }
    if (data.validStackIds.contains(oid)) {
        return ruled::v1::TARGET_REF_KIND_STACK;
    }
    if (data.validPermanentIds.contains(oid)) {
        return ruled::v1::TARGET_REF_KIND_PERMANENT;
    }
    if (data.validPlayerIds.contains(oid)) {
        return ruled::v1::TARGET_REF_KIND_PLAYER;
    }
    return ruled::v1::TARGET_REF_KIND_UNSPECIFIED;
}

[[nodiscard]] inline QVector<ruled::v1::TargetRef>
ruledSelectedTargetRefs(const RuledSpellTargetData &data,
                        const QVector<QVector<quint32>> &selectedByGroup,
                        int localPlayerId)
{
    QVector<ruled::v1::TargetRef> result;
    for (int position = 0; position < data.groups.size(); ++position) {
        const auto &group = data.groups.at(position);
        for (const auto oid : selectedByGroup.value(position)) {
            auto &target = result.emplaceBack();
            target.set_group_index(static_cast<quint32>(group.groupIndex));
            target.set_object_id(oid);
            target.set_kind(ruledTargetRefKind(group, oid, localPlayerId));
        }
    }
    return result;
}

[[nodiscard]] inline QVector<ruled::v1::TargetRef> ruledSelectedTargetRefs(const PendingActivatedAbility &ability)
{
    QVector<ruled::v1::TargetRef> result;
    for (const auto &target : ability.selectedTargets) {
        result.append(target.ref);
    }
    return result;
}

inline void ruledAccumulateTargetingCosts(const RuledSpellTargetData &data,
                                          const QVector<QVector<quint32>> &selectedByGroup,
                                          const QVector<quint32> &fallbackSelected,
                                          int localPlayerId,
                                          QHash<quint64, int> &activeApplications)
{
    for (int groupPosition = 0; groupPosition < data.groups.size(); ++groupPosition) {
        const auto &group = data.groups.at(groupPosition);
        const QVector<quint32> selected = groupPosition < selectedByGroup.size()
                                              ? selectedByGroup.at(groupPosition)
                                              : (data.groups.size() == 1 ? fallbackSelected : QVector<quint32>{});
        for (const quint32 oid : selected) {
            const auto kind = ruledTargetRefKind(group, oid, localPlayerId);
            for (const auto &application : data.targetingCostApplications) {
                const bool affected = std::any_of(
                    application.affectedTargets.cbegin(), application.affectedTargets.cend(),
                    [kind, oid](const auto &candidate) { return candidate.kind == kind && candidate.oid == oid; });
                if (affected) {
                    activeApplications.insert(application.applicationId, application.genericMana);
                }
            }
        }
    }
}

[[nodiscard]] inline int ruledModalSpellTargetingCost(const PendingRuledSpellCast &spell, int localPlayerId)
{
    QHash<quint64, int> active;
    for (const auto &mode : spell.selectedModes) {
        ruledAccumulateTargetingCosts(mode.targets, mode.selectedTargetOidsByGroup, mode.selectedTargetOids,
                                      localPlayerId, active);
    }
    int total = 0;
    for (auto it = active.cbegin(); it != active.cend(); ++it) {
        total += it.value();
    }
    return total;
}

[[nodiscard]] inline int ruledTargetingCostForSelection(const RuledSpellTargetData &data,
                                                        const QVector<QVector<quint32>> &selectedByGroup,
                                                        const QVector<quint32> &fallbackSelected,
                                                        int localPlayerId)
{
    QHash<quint64, int> active;
    ruledAccumulateTargetingCosts(data, selectedByGroup, fallbackSelected, localPlayerId, active);
    int total = 0;
    for (auto it = active.cbegin(); it != active.cend(); ++it) {
        total += it.value();
    }
    return total;
}

inline void ruledAccumulateTargetedCostReductions(const RuledSpellTargetData &data,
                                                  const QVector<QVector<quint32>> &selectedByGroup,
                                                  const QVector<quint32> &fallbackSelected,
                                                  int localPlayerId,
                                                  QHash<quint64, int> &activeApplications)
{
    for (int groupPosition = 0; groupPosition < data.groups.size(); ++groupPosition) {
        const auto &group = data.groups.at(groupPosition);
        const QVector<quint32> selected = groupPosition < selectedByGroup.size()
                                              ? selectedByGroup.at(groupPosition)
                                              : (data.groups.size() == 1 ? fallbackSelected : QVector<quint32>{});
        for (const quint32 oid : selected) {
            const auto kind = ruledTargetRefKind(group, oid, localPlayerId);
            for (const auto &application : data.targetedCostReductionApplications) {
                const bool qualifies = std::any_of(
                    application.qualifyingTargets.cbegin(), application.qualifyingTargets.cend(),
                    [kind, oid](const auto &candidate) { return candidate.kind == kind && candidate.oid == oid; });
                if (qualifies) {
                    activeApplications.insert(application.applicationId, application.genericMana);
                }
            }
        }
    }
}

[[nodiscard]] inline int ruledModalSpellTargetedCostReduction(const PendingRuledSpellCast &spell, int localPlayerId)
{
    QHash<quint64, int> active;
    for (const auto &mode : spell.selectedModes) {
        ruledAccumulateTargetedCostReductions(mode.targets, mode.selectedTargetOidsByGroup, mode.selectedTargetOids,
                                              localPlayerId, active);
    }
    int total = 0;
    for (auto it = active.cbegin(); it != active.cend(); ++it) {
        total += it.value();
    }
    return total;
}

[[nodiscard]] inline int ruledTargetedCostReductionForSelection(const RuledSpellTargetData &data,
                                                                const QVector<QVector<quint32>> &selectedByGroup,
                                                                const QVector<quint32> &fallbackSelected,
                                                                int localPlayerId)
{
    QHash<quint64, int> active;
    ruledAccumulateTargetedCostReductions(data, selectedByGroup, fallbackSelected, localPlayerId, active);
    int total = 0;
    for (auto it = active.cbegin(); it != active.cend(); ++it) {
        total += it.value();
    }
    return total;
}

/// CR 601.2f quote arithmetic: the caller's base generic already includes chosen X; all generic
/// increases are added before reductions, and reductions cannot make the generic component negative.
[[nodiscard]] inline int ruledFinalGenericCost(int baseGeneric, int genericIncreases, int genericReduction)
{
    return qMax(0, baseGeneric + genericIncreases - genericReduction);
}

[[nodiscard]] inline std::optional<RuledSpellTargetData> currentRuledSpellTargetData(const PendingRuledSpellCast &spell,
                                                                                     const RuledClientState &state)
{
    if (!spell.valid) {
        return std::nullopt;
    }
    if (spell.activeModePosition >= 0 && spell.activeModePosition < spell.selectedModes.size()) {
        auto modal = state.modalSpellTargetData(spell.handIndex, spell.faceIndex,
                                                spell.selectedModes.at(spell.activeModePosition).modeIndex, spell.source,
                                                spell.castMethod, spell.castingPermissionId, spell.prototyped);
        if (modal)
            ruledResolveConditionalTargetGroups(*modal, spell);
        return modal;
    }
    auto data = state.spellTargetData(spell.handIndex, spell.faceIndex, spell.source);
    ruledResolveConditionalTargetGroups(data, spell);
    return data;
}

[[nodiscard]] inline std::optional<RuledTargetGroupData>
currentRuledSpellTargetGroup(const PendingRuledSpellCast &spell, const RuledClientState &state)
{
    const auto data = currentRuledSpellTargetData(spell, state);
    if (!data.has_value() || spell.activeTargetGroupPosition < 0 ||
        spell.activeTargetGroupPosition >= data->groups.size()) {
        return std::nullopt;
    }
    return data->groups.at(spell.activeTargetGroupPosition);
}

/// Write one target group of a cast command. Shares in the group the engine offers for counter
/// division are counters, bound to the exact permanent; elsewhere they are damage. False when the
/// offer no longer covers a target that needs its share.
[[nodiscard]] inline bool ruledWriteSpellTargetGroup(const RuledSpellTargetData &data,
                                                     int groupIndex,
                                                     const QVector<quint32> &oids,
                                                     const QVector<quint32> &amounts,
                                                     int localPlayerId,
                                                     google::protobuf::RepeatedPtrField<ruled::v1::TargetRef> &targets)
{
    const auto group = data.groups.value(groupIndex);
    const bool counters = data.counterAllocation && data.counterAllocation->groupIndex == groupIndex;
    for (int i = 0; i < oids.size(); ++i) {
        auto *target = targets.Add();
        target->set_object_id(oids.at(i));
        target->set_group_index(static_cast<quint32>(groupIndex));
        target->set_kind(ruledTargetRefKind(group, oids.at(i), localPlayerId));
        if (counters) {
            const auto generation = group.validPermanentGenerations.constFind(oids.at(i));
            if (!data.counterAllocation->valid || i >= amounts.size() || amounts.at(i) == 0 ||
                generation == group.validPermanentGenerations.cend()) {
                return false;
            }
            target->set_counter_amount(amounts.at(i));
            target->set_expected_zone_change_generation(generation.value());
        } else if (i < amounts.size()) {
            target->set_damage_amount(amounts.at(i));
        }
    }
    return true;
}

/// Every staged spell target, including the active group's in-progress picks. Those live in
/// `selectedTargetOids` and reach `selectedTargetOidsByGroup` only when the group advances, so a
/// constraint within the active group (such as an engine-published relation) must read them here.
[[nodiscard]] inline QVector<ruled::v1::TargetRef>
ruledPendingSpellSelectedTargetRefs(const PendingRuledSpellCast &spell,
                                    const RuledSpellTargetData &data,
                                    int localPlayerId)
{
    auto byGroup = spell.selectedTargetOidsByGroup;
    const int active = spell.activeTargetGroupPosition;
    if (active >= 0 && active < data.groups.size()) {
        while (byGroup.size() <= active) {
            byGroup.append(QVector<quint32>{});
        }
        byGroup[active] = spell.selectedTargetOids;
    }
    return ruledSelectedTargetRefs(data, byGroup, localPlayerId);
}

[[nodiscard]] inline QString ruledPendingSpellTargetPrompt(const PendingRuledSpellCast &spell,
                                                           const RuledClientState &state)
{
    const auto data = currentRuledSpellTargetData(spell, state);
    const auto group = currentRuledSpellTargetGroup(spell, state);
    QString sourceContext = spell.cardName;
    if (spell.activeModePosition >= 0 && spell.activeModePosition < spell.selectedModes.size()) {
        sourceContext = spell.selectedModes.at(spell.activeModePosition).label;
        // CR 700.2d: each time a mode was chosen it has its own targets, so say which is being asked.
        int copies = 0;
        int position = 0;
        for (int i = 0; i < spell.selectedModes.size(); ++i) {
            if (spell.selectedModes.at(i).modeIndex == spell.selectedModes.at(spell.activeModePosition).modeIndex) {
                ++copies;
                position += i <= spell.activeModePosition ? 1 : 0;
            }
        }
        if (copies > 1) {
            sourceContext = QObject::tr("%1 (%2 of %3)").arg(sourceContext).arg(position).arg(copies);
        }
    }
    const RuledTargetGroupData fallbackGroup;
    return formatRuledTargetPrompt(sourceContext, group.value_or(fallbackGroup), spell.activeTargetGroupPosition,
                                   data.has_value() ? data->groups.size() : 0);
}

[[nodiscard]] inline std::optional<RuledSpellTargetData>
currentRuledPendingAbilityTargetData(const PendingActivatedAbility &ability, const RuledClientState &state)
{
    if (!ability.selectedMode) {
        return state.abilityTargetData(ability.permanentOid, ability.abilityIndex);
    }
    const auto *mode = ruledCurrentActivatedAbilityMode(state, ability);
    return mode ? std::optional<RuledSpellTargetData>(mode->targets) : std::nullopt;
}

[[nodiscard]] inline QString ruledPendingAbilityTargetPrompt(const PendingActivatedAbility &ability,
                                                             const RuledClientState &state)
{
    const auto data = currentRuledPendingAbilityTargetData(ability, state);
    const RuledSpellTargetData emptyData;
    const auto &targetData = data ? *data : emptyData;
    const RuledTargetGroupData *group = nullptr;
    if (targetData.groups.isEmpty()) {
        group = ability.activeTargetGroupPosition == 0 ? &static_cast<const RuledTargetGroupData &>(targetData) : nullptr;
    } else if (ability.activeTargetGroupPosition >= 0 && ability.activeTargetGroupPosition < targetData.groups.size()) {
        group = &targetData.groups.at(ability.activeTargetGroupPosition);
    }
    const RuledTargetGroupData fallbackGroup;
    const auto *mode = ability.selectedMode ? ruledCurrentActivatedAbilityMode(state, ability) : nullptr;
    const QString sourceContext = mode ? mode->label : ability.abilityText;
    return formatRuledTargetPrompt(sourceContext, group ? *group : fallbackGroup,
                                   ability.activeTargetGroupPosition, targetData.groups.size());
}

/// The activated ability target picker stages one engine-authored group at a time. Its zero-based
/// active position is distinct from the opaque group_index stored on each submitted TargetRef.
[[nodiscard]] inline const RuledTargetGroupData *ruledPendingAbilityTargetGroup(
    const PendingActivatedAbility &ability, const RuledSpellTargetData &data)
{
    if (ability.activeTargetGroupPosition < 0) {
        return nullptr;
    }
    if (data.groups.isEmpty()) {
        return ability.activeTargetGroupPosition == 0 ? &static_cast<const RuledTargetGroupData &>(data) : nullptr;
    }
    return ability.activeTargetGroupPosition < data.groups.size() ? &data.groups.at(ability.activeTargetGroupPosition)
                                                                  : nullptr;
}

/// Cards in graveyards or exile that the locally staged target group offers. Their zone views open
/// while the choice is pending.
[[nodiscard]] QSet<quint32> ruledPendingPublicZoneTargetOids(const PendingRuledSpellCast &spell,
                                                             const PendingActivatedAbility &ability,
                                                             const RuledClientState &state);

[[nodiscard]] inline int ruledPendingAbilityTargetGroupCount(const RuledSpellTargetData &data)
{
    return data.groups.isEmpty() ? 1 : data.groups.size();
}

[[nodiscard]] inline int ruledActivatedTargetSelectionCount(const PendingActivatedAbility &ability, int groupIndex)
{
    return static_cast<int>(std::count_if(ability.selectedTargets.cbegin(), ability.selectedTargets.cend(),
                                          [groupIndex](const auto &target) {
                                              return static_cast<int>(target.ref.group_index()) == groupIndex;
                                          }));
}

[[nodiscard]] inline int ruledActivatedTargetSelectionIndex(const PendingActivatedAbility &ability,
                                                              int groupIndex,
                                                              ruled::v1::TargetRefKind kind,
                                                              quint32 oid)
{
    for (int index = 0; index < ability.selectedTargets.size(); ++index) {
        const auto &target = ability.selectedTargets.at(index).ref;
        if (static_cast<int>(target.group_index()) == groupIndex && target.kind() == kind &&
            target.object_id() == oid) {
            return index;
        }
    }
    return -1;
}

enum class RuledActivatedTargetStageResult
{
    Invalid,
    Selected,
    Deselected,
    AtMaximum,
};

/// Shared pure transition used after either a CardItem or Player click has passed the current
/// engine-authored target and generation checks. Duplicate toggles are limited to the active group.
[[nodiscard]] inline RuledActivatedTargetStageResult
ruledStageActivatedAbilityTarget(PendingActivatedAbility &ability,
                                 const RuledTargetGroupData &group,
                                 const PendingActivatedAbility::Target &target)
{
    if (!ability.valid || !ability.waitingForTarget || target.ref.group_index() != static_cast<quint32>(group.groupIndex)) {
        return RuledActivatedTargetStageResult::Invalid;
    }
    const int selected = ruledActivatedTargetSelectionIndex(ability, group.groupIndex, target.ref.kind(),
                                                            target.ref.object_id());
    if (selected >= 0) {
        ability.selectedTargets.removeAt(selected);
        return RuledActivatedTargetStageResult::Deselected;
    }
    if (group.maxTargets >= 0 && ruledActivatedTargetSelectionCount(ability, group.groupIndex) >= group.maxTargets) {
        return RuledActivatedTargetStageResult::AtMaximum;
    }
    ability.selectedTargets.append(target);
    return RuledActivatedTargetStageResult::Selected;
}

enum class RuledActivatedTargetAdvanceResult
{
    Invalid,
    NextGroup,
    Complete,
};

[[nodiscard]] inline bool ruledPendingActivatedTargetGroupCanConfirm(const PendingActivatedAbility &ability,
                                                                      const RuledSpellTargetData &data)
{
    const auto *group = ruledPendingAbilityTargetGroup(ability, data);
    if (!ability.valid || !ability.waitingForTarget || !group || !ruledTargetGroupUsesExplicitConfirmation(*group)) {
        return false;
    }
    const int selected = ruledActivatedTargetSelectionCount(ability, group->groupIndex);
    return selected >= group->minTargets && selected <= group->maxTargets;
}

/// Advance after either explicit confirmation or a required exactly-one click. Requiring an exact
/// confirmation kind here keeps zero/multiple ranges explicit and makes the final handoff one-shot.
[[nodiscard]] inline RuledActivatedTargetAdvanceResult
ruledAdvancePendingActivatedTargetGroup(PendingActivatedAbility &ability,
                                       const RuledSpellTargetData &data,
                                       bool explicitConfirmation)
{
    const auto *group = ruledPendingAbilityTargetGroup(ability, data);
    if (!ability.valid || !ability.waitingForTarget || !group) {
        return RuledActivatedTargetAdvanceResult::Invalid;
    }
    const int selected = ruledActivatedTargetSelectionCount(ability, group->groupIndex);
    const bool requiredSingle = group->minTargets == 1 && group->maxTargets == 1 && selected == 1;
    if (selected < group->minTargets || selected > group->maxTargets ||
        explicitConfirmation != ruledTargetGroupUsesExplicitConfirmation(*group) ||
        (!explicitConfirmation && !requiredSingle)) {
        return RuledActivatedTargetAdvanceResult::Invalid;
    }

    ++ability.activeTargetGroupPosition;
    const int groupCount = ruledPendingAbilityTargetGroupCount(data);
    const auto *next = ability.activeTargetGroupPosition < groupCount
                           ? (data.groups.isEmpty()
                                  ? &static_cast<const RuledTargetGroupData &>(data)
                                  : &data.groups.at(ability.activeTargetGroupPosition))
                           : nullptr;
    ability.waitingForTarget = next && !next->chosenByOpponent;
    return ability.waitingForTarget ? RuledActivatedTargetAdvanceResult::NextGroup
                                    : RuledActivatedTargetAdvanceResult::Complete;
}

[[nodiscard]] inline int ruledTargetSelectionDisplayMaximum(const RuledTargetGroupData &group)
{
    return ruledTargetGroupUsesExplicitConfirmation(group) ? group.maxTargets : -1;
}

/// One authoritative click predicate for every true target-selection flow. Untargeted resolution
/// and cost choices deliberately stay out of this function.
[[nodiscard]] inline RuledTargetClickEligibility ruledTargetClickEligibility(const PendingRuledSpellCast &spell,
                                                                             const PendingActivatedAbility &ability,
                                                                             const RuledClientState &state,
                                                                             RuledTargetCandidateKind kind,
                                                                             quint32 oid,
                                                                             int localPlayerId)
{
    if (state.hasPendingChoiceOfKind(RuledClientState::ChoiceKind::CopyTarget)) {
        if (kind == RuledTargetCandidateKind::Player) {
            return state.isPendingCopyTargetPlayerCandidate(oid) ? RuledTargetClickEligibility::Legal
                                                                 : RuledTargetClickEligibility::Illegal;
        }
        return state.isPendingChoiceCandidate(RuledClientState::ChoiceKind::CopyTarget, oid)
                   ? RuledTargetClickEligibility::Legal
                   : RuledTargetClickEligibility::Illegal;
    }
    // Untargeted choices answered by clicking a battlefield permanent.
    for (const auto choice : {RuledClientState::ChoiceKind::PermanentChoice, RuledClientState::ChoiceKind::CopySource,
                              RuledClientState::ChoiceKind::LegendKeep, RuledClientState::ChoiceKind::AuraPermanent,
                              RuledClientState::ChoiceKind::CostObjects, RuledClientState::ChoiceKind::Proliferate}) {
        if (state.hasPendingChoiceOfKind(choice)) {
            // Proliferate also offers players; every other kind has no player candidates.
            const bool legal = kind == RuledTargetCandidateKind::Battlefield ? state.isPendingChoiceCandidate(choice, oid)
                                                                             : kind == RuledTargetCandidateKind::Player &&
                                                                                   state.isProliferatePlayerCandidate(oid);
            return legal ? RuledTargetClickEligibility::Legal : RuledTargetClickEligibility::Illegal;
        }
    }
    if (state.hasPendingChoiceOfKind(RuledClientState::ChoiceKind::AuraPlayer)) {
        return kind == RuledTargetCandidateKind::Player &&
                       state.isPendingChoiceCandidate(RuledClientState::ChoiceKind::AuraPlayer, oid)
                   ? RuledTargetClickEligibility::Legal
                   : RuledTargetClickEligibility::Illegal;
    }
    if (state.hasPendingChoiceOfKind(RuledClientState::ChoiceKind::BattleProtector)) {
        return kind == RuledTargetCandidateKind::Player &&
                       state.isPendingChoiceCandidate(RuledClientState::ChoiceKind::BattleProtector, oid)
                   ? RuledTargetClickEligibility::Legal
                   : RuledTargetClickEligibility::Illegal;
    }
    if (state.hasPendingChoiceOfKind(RuledClientState::ChoiceKind::AttackingTokenDefender)) {
        const bool legal = kind == RuledTargetCandidateKind::Player
                               ? state.isLegalAttackPlayerDefender(static_cast<int>(oid))
                           : kind == RuledTargetCandidateKind::Battlefield ? state.isLegalAttackPermanentDefender(oid)
                                                                           : false;
        return legal ? RuledTargetClickEligibility::Legal : RuledTargetClickEligibility::Illegal;
    }
    if (state.hasPendingTriggerTarget()) {
        const auto refKind = ruledTargetCandidateRefKind(kind);
        const int targetPlayerId = kind == RuledTargetCandidateKind::Player ? static_cast<int>(oid) : localPlayerId;
        return state.isPendingTriggerTargetCandidate(refKind, oid, targetPlayerId)
                   ? RuledTargetClickEligibility::Legal
                   : RuledTargetClickEligibility::Illegal;
    }
    if (state.pendingAbilityActivation && !state.pendingChoice && !state.isWaitingForChoice()) {
        const auto &pending = *state.pendingAbilityActivation;
        if (pending.stage() == ruled::v1::ABILITY_ACTIVATION_STAGE_TARGET_SELECTION &&
            pending.deciding_player_id() == localPlayerId) {
            const auto refKind = ruledTargetCandidateRefKind(kind);
            const bool legal = std::any_of(pending.target_candidates().begin(), pending.target_candidates().end(),
                                           [&state, oid, refKind](const auto &target) {
                                               return target.object_id() == oid && target.kind() == refKind &&
                                                      (refKind != ruled::v1::TARGET_REF_KIND_PERMANENT ||
                                                       state.battlefieldGenerationByOid.value(oid, 0) == target.zone_change_generation());
                                           });
            return legal ? RuledTargetClickEligibility::Legal : RuledTargetClickEligibility::Illegal;
        }
    }
    if (ability.valid && ability.waitingForTarget) {
        const auto data = currentRuledPendingAbilityTargetData(ability, state);
        if (!data) {
            return RuledTargetClickEligibility::Illegal;
        }
        const auto *group = ruledPendingAbilityTargetGroup(ability, *data);
        if (!group) {
            return RuledTargetClickEligibility::Illegal;
        }
        if (group->hasXTargetChoices) {
            const auto candidateGeneration = ruledXTargetCandidateGeneration(*group, ability.xValue, oid);
            // The engine withdraws a graveyard candidate that leaves; only permanents publish a generation.
            const bool currentIncarnation =
                kind == RuledTargetCandidateKind::Graveyard ||
                (kind == RuledTargetCandidateKind::Battlefield && candidateGeneration &&
                 *candidateGeneration == state.battlefieldGenerationByOid.value(oid, 0));
            if (!candidateGeneration || !currentIncarnation) {
                return RuledTargetClickEligibility::Illegal;
            }
        }
        if (data->counterAllocation && !data->counterAllocation->valid)
            return RuledTargetClickEligibility::Illegal;
        if ((ability.selectedMode || data->counterAllocation) && kind == RuledTargetCandidateKind::Battlefield &&
            !group->hasXTargetChoices) {
            const auto generation = group->validPermanentGenerations.constFind(oid);
            if (generation == group->validPermanentGenerations.cend() ||
                !state.battlefieldGenerationByOid.contains(oid) ||
                state.battlefieldGenerationByOid.value(oid) != generation.value()) {
                return RuledTargetClickEligibility::Illegal;
            }
        }
        return !group->chosenByOpponent && ruledTargetDataContains(*group, kind, oid, localPlayerId) &&
                       ruledTargetSelectionCompatible(*group, ruledTargetCandidateRefKind(kind), oid,
                                                      ruledSelectedTargetRefs(ability))
                   ? RuledTargetClickEligibility::Legal
                   : RuledTargetClickEligibility::Illegal;
    }
    if (spell.valid && spell.waitingForTarget) {
        const auto data = currentRuledSpellTargetGroup(spell, state);
        const auto allGroups = currentRuledSpellTargetData(spell, state);
        return data.has_value() && allGroups.has_value() && ruledTargetDataContains(*data, kind, oid, localPlayerId) &&
                       ruledTargetSelectionCompatible(
                           *data, ruledTargetRefKind(*data, oid, localPlayerId), oid,
                           ruledPendingSpellSelectedTargetRefs(spell, *allGroups, localPlayerId))
                   ? RuledTargetClickEligibility::Legal
                   : RuledTargetClickEligibility::Illegal;
    }
    return RuledTargetClickEligibility::NotTargeting;
}

/// Keep an already staged target clickable for the active ability group so the click can remove it.
/// All other staged targets remain in the compatibility check, including targets from earlier groups.
[[nodiscard]] inline RuledTargetClickEligibility ruledPendingAbilityTargetClickEligibility(
    const PendingRuledSpellCast &spell,
    const PendingActivatedAbility &ability,
    const RuledClientState &state,
    RuledTargetCandidateKind kind,
    quint32 oid,
    int localPlayerId)
{
    if (!ability.valid || !ability.waitingForTarget) {
        return ruledTargetClickEligibility(spell, ability, state, kind, oid, localPlayerId);
    }
    const auto data = currentRuledPendingAbilityTargetData(ability, state);
    if (!data) {
        return RuledTargetClickEligibility::Illegal;
    }
    const auto *group = ruledPendingAbilityTargetGroup(ability, *data);
    if (!group) {
        return ruledTargetClickEligibility(spell, ability, state, kind, oid, localPlayerId);
    }
    PendingActivatedAbility eligibilityAbility = ability;
    const int existing = ruledActivatedTargetSelectionIndex(ability, group->groupIndex,
                                                            ruledTargetCandidateRefKind(kind), oid);
    if (existing >= 0) {
        eligibilityAbility.selectedTargets.removeAt(existing);
    }
    return ruledTargetClickEligibility(spell, eligibilityAbility, state, kind, oid, localPlayerId);
}

[[nodiscard]] inline bool ruledTargetDataContainsOid(const RuledTargetGroupData &data, quint32 oid, int localPlayerId)
{
    return data.validPermanentIds.contains(oid) || data.validStackIds.contains(oid) ||
           data.validGraveyardIds.contains(oid) || data.validExileIds.contains(oid) ||
           data.validPlayerIds.contains(oid);
}

/// Remove locally staged targets that disappeared from the newest LegalActions snapshot. An empty
/// active ability group also requests a UI refresh so its confirmation bounds remain current. Parallel
/// damage vectors are pruned at the same indices so a later command cannot pair damage with the wrong object.
[[nodiscard]] inline bool reconcileRuledPendingTargets(PendingRuledSpellCast &spell,
                                                       PendingActivatedAbility &ability,
                                                       const RuledClientState &state,
                                                       int localPlayerId)
{
    bool changed = false;
    const auto prune = [&](QVector<quint32> &oids, QVector<quint32> &damages, QVector<int> *allocations,
                           const RuledTargetGroupData &data, const QVector<ruled::v1::TargetRef> &selected) {
        for (int i = oids.size() - 1; i >= 0; --i) {
            if (ruledTargetDataContainsOid(data, oids.at(i), localPlayerId) &&
                ruledTargetSelectionCompatible(data, ruledTargetRefKind(data, oids.at(i), localPlayerId), oids.at(i),
                                               selected)) {
                continue;
            }
            oids.remove(i);
            if (i < damages.size()) {
                damages.remove(i);
            }
            if (allocations && i < allocations->size()) {
                allocations->remove(i);
            }
            changed = true;
        }
    };

    if (spell.valid) {
        if (spell.selectedModes.isEmpty()) {
            auto data = state.spellTargetData(spell.handIndex, spell.faceIndex, spell.source);
            ruledResolveConditionalTargetGroups(data, spell);
            while (spell.selectedTargetOidsByGroup.size() < data.groups.size()) {
                spell.selectedTargetOidsByGroup.append(QVector<quint32>{});
            }
            while (spell.selectedTargetDamagesByGroup.size() < data.groups.size()) {
                spell.selectedTargetDamagesByGroup.append(QVector<quint32>{});
            }
            if (spell.activeTargetGroupPosition >= 0 &&
                spell.activeTargetGroupPosition < spell.selectedTargetOidsByGroup.size()) {
                spell.selectedTargetOidsByGroup[spell.activeTargetGroupPosition] = spell.selectedTargetOids;
                spell.selectedTargetDamagesByGroup[spell.activeTargetGroupPosition] = spell.selectedTargetDamages;
            }
            for (int groupIndex = 0; groupIndex < data.groups.size(); ++groupIndex) {
                QVector<int> *const allocations =
                    groupIndex == spell.activeTargetGroupPosition ? &spell.targetDamageAllocations : nullptr;
                prune(spell.selectedTargetOidsByGroup[groupIndex], spell.selectedTargetDamagesByGroup[groupIndex],
                      allocations, data.groups.at(groupIndex),
                      ruledSelectedTargetRefs(data, spell.selectedTargetOidsByGroup, localPlayerId));
            }
            if (spell.activeTargetGroupPosition >= 0 &&
                spell.activeTargetGroupPosition < spell.selectedTargetOidsByGroup.size()) {
                spell.selectedTargetOids = spell.selectedTargetOidsByGroup.at(spell.activeTargetGroupPosition);
                spell.selectedTargetDamages = spell.selectedTargetDamagesByGroup.at(spell.activeTargetGroupPosition);
            }
            for (int groupIndex = 0; groupIndex < data.groups.size(); ++groupIndex) {
                const auto &group = data.groups.at(groupIndex);
                if (spell.selectedTargetOidsByGroup.at(groupIndex).size() < group.minTargets) {
                    spell.activeTargetGroupPosition = groupIndex;
                    spell.selectedTargetOids = spell.selectedTargetOidsByGroup.at(groupIndex);
                    spell.selectedTargetDamages = spell.selectedTargetDamagesByGroup.at(groupIndex);
                    spell.minTargets = group.minTargets;
                    spell.maxTargets = group.maxTargets;
                    spell.waitingForTarget = true;
                    break;
                }
            }
        } else {
            for (int modePosition = 0; modePosition < spell.selectedModes.size(); ++modePosition) {
                auto &mode = spell.selectedModes[modePosition];
                const auto data = state.modalSpellTargetData(spell.handIndex, spell.faceIndex, mode.modeIndex,
                                                             spell.source, spell.castMethod, spell.castingPermissionId,
                                                             spell.prototyped);
                if (!data.has_value()) {
                    continue;
                }
                while (mode.selectedTargetOidsByGroup.size() < data->groups.size()) {
                    mode.selectedTargetOidsByGroup.append(QVector<quint32>{});
                }
                while (mode.selectedTargetDamagesByGroup.size() < data->groups.size()) {
                    mode.selectedTargetDamagesByGroup.append(QVector<quint32>{});
                }
                if (modePosition == spell.activeModePosition && spell.activeTargetGroupPosition >= 0 &&
                    spell.activeTargetGroupPosition < mode.selectedTargetOidsByGroup.size()) {
                    mode.selectedTargetOidsByGroup[spell.activeTargetGroupPosition] = spell.selectedTargetOids;
                    mode.selectedTargetDamagesByGroup[spell.activeTargetGroupPosition] = spell.selectedTargetDamages;
                }
                for (int groupIndex = 0; groupIndex < data->groups.size(); ++groupIndex) {
                    const bool active =
                        modePosition == spell.activeModePosition && groupIndex == spell.activeTargetGroupPosition;
                    prune(mode.selectedTargetOidsByGroup[groupIndex], mode.selectedTargetDamagesByGroup[groupIndex],
                          active ? &spell.targetDamageAllocations : nullptr, data->groups.at(groupIndex),
                          ruledSelectedTargetRefs(*data, mode.selectedTargetOidsByGroup, localPlayerId));
                    if (modePosition == spell.activeModePosition && groupIndex == spell.activeTargetGroupPosition) {
                        spell.selectedTargetOids = mode.selectedTargetOidsByGroup.at(groupIndex);
                        spell.selectedTargetDamages = mode.selectedTargetDamagesByGroup.at(groupIndex);
                    }
                    const auto &group = data->groups.at(groupIndex);
                    if (mode.selectedTargetOidsByGroup.at(groupIndex).size() < group.minTargets) {
                        spell.activeModePosition = modePosition;
                        spell.activeTargetGroupPosition = groupIndex;
                        spell.selectedTargetOidsByGroup = mode.selectedTargetOidsByGroup;
                        spell.selectedTargetDamagesByGroup = mode.selectedTargetDamagesByGroup;
                        spell.selectedTargetOids = mode.selectedTargetOidsByGroup.at(groupIndex);
                        spell.selectedTargetDamages = mode.selectedTargetDamagesByGroup.at(groupIndex);
                        spell.minTargets = group.minTargets;
                        spell.maxTargets = group.maxTargets;
                        spell.waitingForTarget = true;
                        break;
                    }
                }
            }
        }
    }
    if (ability.valid && ability.selectedMode && ability.transactionId() == 0 &&
        ability.stage() == PendingActivatedAbility::Stage::Announcing &&
        !ruledPendingAbilitySourceStillCurrent(state, ability)) {
        ability.restartAfterTargetInvalidation = true;
        return true;
    }
    if (ability.valid && ability.transactionId() == 0 &&
        ability.stage() == PendingActivatedAbility::Stage::Announcing && !ability.selectedTargets.isEmpty()) {
        const auto dataValue = currentRuledPendingAbilityTargetData(ability, state);
        if (!dataValue) {
            if (ability.selectedMode) {
                ability.restartAfterTargetInvalidation = true;
            }
            return true;
        }
        const auto &data = *dataValue;
        for (int index = ability.selectedTargets.size() - 1; index >= 0; --index) {
            const auto &target = ability.selectedTargets.at(index);
            const auto group = std::find_if(data.groups.cbegin(), data.groups.cend(), [&target](const auto &entry) {
                return entry.groupIndex == static_cast<int>(target.ref.group_index());
            });
            const auto &candidates =
                group == data.groups.cend() ? static_cast<const RuledTargetGroupData &>(data) : *group;
            const auto xTargetGeneration =
                candidates.hasXTargetChoices
                    ? ruledXTargetCandidateGeneration(candidates, ability.xValue, target.ref.object_id())
                    : std::optional<quint64>{};
            const bool xTargetIncarnationMatches =
                !candidates.hasXTargetChoices ||
                (xTargetGeneration && target.ref.has_expected_zone_change_generation() &&
                 target.ref.expected_zone_change_generation() == *xTargetGeneration &&
                 target.zoneChangeGeneration == *xTargetGeneration &&
                 (target.ref.kind() == ruled::v1::TARGET_REF_KIND_GRAVEYARD ||
                  state.battlefieldGenerationByOid.value(target.ref.object_id(), 0) == *xTargetGeneration));
            bool modeTargetIncarnationMatches = true;
            if ((ability.selectedMode || data.counterAllocation) &&
                target.ref.kind() == ruled::v1::TARGET_REF_KIND_PERMANENT) {
                const auto generation = candidates.validPermanentGenerations.constFind(target.ref.object_id());
                modeTargetIncarnationMatches = generation != candidates.validPermanentGenerations.cend() &&
                                               target.ref.has_expected_zone_change_generation() &&
                                               target.ref.expected_zone_change_generation() == generation.value() &&
                                               target.zoneChangeGeneration == generation.value() &&
                                               state.battlefieldGenerationByOid.contains(target.ref.object_id()) &&
                                               state.battlefieldGenerationByOid.value(target.ref.object_id()) ==
                                                   generation.value();
            }
            if (candidates.hasXTargetChoices && !xTargetIncarnationMatches && ability.targetingCostApplied) {
                ability.restartAfterTargetInvalidation = true;
            }
            const bool targetStillLegal =
                ruledTargetDataContainsOid(candidates, target.ref.object_id(), localPlayerId) &&
                xTargetIncarnationMatches && modeTargetIncarnationMatches &&
                ruledTargetSelectionCompatible(candidates, target.ref.kind(), target.ref.object_id(),
                                               ruledSelectedTargetRefs(ability));
            if ((ability.selectedMode || data.counterAllocation) && !targetStillLegal) {
                ability.restartAfterTargetInvalidation = true;
            }
            if (!targetStillLegal) {
                const int position =
                    group == data.groups.cend() ? 0 : static_cast<int>(std::distance(data.groups.cbegin(), group));
                ability.selectedTargets.resize(index);
                ability.activeTargetGroupPosition = position;
                ability.waitingForTarget = true;
                ability.waitingForMana = false;
                changed = true;
            }
        }
    }
    if (ability.valid && ability.waitingForTarget) {
        const auto data = currentRuledPendingAbilityTargetData(ability, state);
        const auto *group = data ? ruledPendingAbilityTargetGroup(ability, *data) : nullptr;
        // An empty active group still owns the target prompt. Refresh its bounds after every
        // LegalActions snapshot so optional zero-target groups keep a usable confirm affordance.
        if (group && ruledActivatedTargetSelectionCount(ability, group->groupIndex) == 0) {
            changed = true;
        }
    }
    return changed;
}

/// A rejected direct activation can be resubmitted only while its staged target receipt still
/// satisfies the current offer. Retargeting is a fresh user decision, not an automatic retry.
[[nodiscard]] inline bool ruledRejectedActivationCanRetry(const PendingActivatedAbility &ability)
{
    return !ability.restartAfterTargetInvalidation && !ability.waitingForTarget;
}

/// Identify a locally staged spell or ability whose last mana pip was consumed while another
/// engine command (normally that mana ability) was still in flight. The caller invokes this after
/// the command lock clears and submits the returned action.
[[nodiscard]] inline RuledPendingPaymentAction readyRuledPendingPaymentAction(const PendingRuledSpellCast &spell,
                                                                              const PendingActivatedAbility &ability)
{
    if (ability.ownedBegin()) {
        return RuledPendingPaymentAction::None;
    }
    if (ability.counterGroupConfirmed || ability.paymentFailed() ||
        std::any_of(ability.costChoices.cbegin(), ability.costChoices.cend(),
                    [](const auto &choice) { return choice.counterRemovalGroup.has_value(); })) {
        // Group costs begin through the owned counter-group transaction and pay through the
        // authoritative shared payment model. They never use direct-activation readiness.
        return RuledPendingPaymentAction::None;
    }
    const auto costIsPaid = [](const QMap<QChar, int> &fixed, const QVector<RuledFlexPip> &flex) {
        for (auto it = fixed.constBegin(); it != fixed.constEnd(); ++it) {
            if (it.value() > 0) {
                return false;
            }
        }
        return flex.isEmpty();
    };
    if (spell.valid && !spell.waitingForTarget && !spell.waitingForCost && !spell.inDamageAllocationMode &&
        costIsPaid(spell.remainingCost, spell.flexPips)) {
        return RuledPendingPaymentAction::CastSpell;
    }
    if (ability.valid && !ability.waitingForTarget && !ability.waitingForCost &&
        (!ability.chosenOpponentTargets || ability.stage() == PendingActivatedAbility::Stage::Paying) &&
        costIsPaid(ability.remainingCost, ability.flexPips)) {
        return RuledPendingPaymentAction::ActivateAbility;
    }
    return RuledPendingPaymentAction::None;
}

class RuledPendingCast
{
public:
    enum class ModeChoicePurpose
    {
        SpellCast,
        ActivatedAbility,
    };

    enum class InteractionKind
    {
        None,
        Spell,
        Ability,
    };

    RuledPendingCast();
    bool isAwaitingRuledCastCostOption() const;
    bool pendingRuledCastCostGroupIsOptional() const;
    bool declineCastCostGroup();
    QString pendingRuledCastCostSkipLabel() const;
    QVector<RuledCastCostOption> pendingRuledCastCostOptions() const;
    int pendingRuledCastCostSelectedCount() const;
    int pendingRuledCastCostMinimum() const;
    int pendingRuledCastCostMaximum() const;
    bool pendingRuledCastCostObjectCanConfirm() const;
    bool pendingRuledCastCostObjectUsesExplicitConfirmation() const;
    bool isAwaitingRuledSpellCostSelection() const;
    bool isAwaitingRuledCastCostObject() const;
    bool isAwaitingRuledAbilityCostSelection() const;
    bool isAwaitingRuledCounterGroupSelection() const;
    bool ruledCounterGroupSelectionConfirmable() const;
    bool getRuledCounterGroupSelectionProgress(quint64 &required, quint64 &selected) const;
    QString pendingRuledAbilityCostPromptText() const;
    bool isAwaitingRuledGraveyardCostSelection() const;
    bool isRuledGraveyardCostObjectSelected(quint32 objectId) const;
    bool getRuledGraveyardCostSelectionProgress(int &required, int &selected) const;
    QString pendingRuledSpellPromptText() const;
    QString pendingRuledAbilityPromptText() const;

    // Headless cost staging and display helpers; engine choices remain authoritative.
    static QMap<QChar, int> parseSimpleManaCost(const QString &manaCost);
    static std::optional<QMap<QChar, int>> parseRepresentableManaCost(const QString &manaCost);
    // CR 702.33: one Multikicker fee paid `count` times, per symbol ('X' is generic). Only
    // fixed-type fees ({N}, {W}..{G}, {C}) repeat; the scaled total stays signed-representable.
    /// Mana a chosen option adds to the spell's cost: its repeated fee, or its cost with each {X}
    /// worth `xValue` when the option announces X.
    static QMap<QChar, int>
    castCostOptionMana(const RuledCastCostOption &option, std::optional<quint32> repetitions, int xValue);
    static std::optional<QMap<QChar, int>> repeatedCastCostFee(const RuledCastCostOption &option, quint32 count);
    bool stageRepeatedCastCost(int optionIndex, quint32 count);
    bool repeatedCastCostPromptStillCurrent(const PendingRuledSpellCast &before, int optionIndex) const;
    /// Promise the current group's Gift to `player`; false, changing nothing, if that isn't legal.
    bool stageGift(int optionIndex, quint32 player);
    /// True when a modal opponent prompt for this sole Gift option may still stage `player`.
    bool giftPromptStillCurrent(const PendingRuledSpellCast &before, int optionIndex, quint32 player) const;
    /// Stage the X announced with a cast-cost option picked before a modal prompt opened from
    /// `before`; then await its object, if it needs one. False, changing nothing, if that is stale.
    bool stageCastCostX(const PendingRuledSpellCast &before, int optionIndex, int chosenX);
    /// Open the object stage of a legal option in the current group.
    void awaitCastCostObject(const RuledCastCostOption &option);
    bool expandRepeatedCastX(int chosenX);
    bool finalizeRepeatedCastManaCost(qint64 increase, qint64 reduction);
    static QString formatSimpleManaCost(const QMap<QChar, int> &cost);
    static QVector<RuledFlexPip> parseFlexPips(const QString &manaCost);
    static bool flexPipMatchesColor(const RuledFlexPip &pip, QChar color);
    static std::optional<ruled::v1::FlexPipPayment> flexPipPaymentForChoice(const RuledFlexPip &pip, int choice);
    static bool isFlexPaymentForPip(const ruled::v1::FlexPipPayment &payment, const RuledFlexPip &pip);
    static bool sameSpellFlexiblePrompt(const PendingRuledSpellCast &captured, const PendingRuledSpellCast &current);
    static bool sameAbilityFlexiblePrompt(const PendingActivatedAbility &captured, const PendingActivatedAbility &current);
    /// CR 118.7c: take typed symbols such as "{W}{U}" off the fixed colored mana of `cost`, and
    /// return how many found none of their type left and so reduce generic mana instead. A symbol
    /// an unresolved flexible pip could still use is left to the engine's payment preview.
    static int applyTypedCostReduction(QMap<QChar, int> &cost,
                                       const QVector<RuledFlexPip> &flex,
                                       const QString &typedReduction);

    static bool applyFlexChoicesToCost(QMap<QChar, int> &fixed,
                                       QVector<ruled::v1::FlexPipPayment> &flexPayments,
                                       QVector<RuledFlexPip> &flex,
                                       const QVector<int> &choices);
    static bool applyManaPipToFlexibleCost(QMap<QChar, int> &fixed,
                                           QVector<RuledFlexPip> &flex,
                                           bool colorlessMana,
                                           QChar coloredMana);
    static QString formatRemainingCost(const QMap<QChar, int> &fixed, const QVector<RuledFlexPip> &flex);
    static int totalRemainingForCost(const QMap<QChar, int> &fixed, const QVector<RuledFlexPip> &flex);
    bool reconcileSpellCosts(const RuledClientState &state, int localPlayerId);
    bool reconcileAbilityCosts(const RuledClientState &state, int localPlayerId);

    /// Collect only engine-authored counter choices. Cancellation never submits payment.
    static bool chooseCounterCosts(QWidget *parent, PendingActivatedAbility &pending);
    [[nodiscard]] bool stageCounterContributionsAfterPrompt(
        const RuledClientState &state,
        const PendingActivatedAbility &capturedPending,
        int costIndex,
        quint32 objectId,
        quint64 zoneChangeGeneration,
        const QVector<RuledPendingCounterContribution> &replacementRows);
    [[nodiscard]] bool selectCounterGroupAfterPrompt(const RuledClientState &state,
                                                     const PendingActivatedAbility &capturedPending,
                                                     int costIndex,
                                                     quint32 objectId,
                                                     quint64 zoneChangeGeneration);
    [[nodiscard]] bool applyCounterGroupFlexibleChoiceAfterPrompt(
        const RuledClientState &state,
        const PendingActivatedAbility &capturedPending,
        const std::optional<QVector<ruled::v1::FlexPipPayment>> &result);

    /// Shared left/right-click modal picker. Choose-one spells use ordinary menu actions;
    /// choose-N spells use persistent checkboxes, or counts where a mode may repeat, plus explicit
    /// confirm/cancel controls. A repeated mode appears once for each time it was chosen.
    static std::optional<QVector<int>> chooseModes(QWidget *parent,
                                                   const QString &cardName,
                                                   const QVector<RuledModalSpellOption> &modes,
                                                   const RuledModeAllowance &allowance,
                                                   ModeChoicePurpose purpose = ModeChoicePurpose::SpellCast);

    /// Pick one engine-authoritative castable face. The physical CardItem may expose only its
    /// front display name (Adventure), so menu entries come exclusively from `faces`.
    /// Keep previews as cast proposals; bind only final submissions to the resolving offer.
    static std::optional<ruled::v1::RuledCommand> submissionCommand(
        const ruled::v1::RuledCommand &command,
        const PendingRuledSpellCast *pendingSpell,
        const RuledClientState *state);

    /// One way to play a card from a public zone: play a land face or make a cast offer.
    struct PublicPlayChoice
    {
        RuledFaceOption face;
        bool isLand;
        QString label;
    };
    /// Menu entries for one card's current offers, land plays first.
    static QVector<PublicPlayChoice> publicPlayChoices(const QVector<RuledFaceOption> &landFaces,
                                                       const QVector<RuledFaceOption> &castFaces);
    static std::optional<PublicPlayChoice>
    choosePublicPlay(QWidget *parent, const QString &cardName, const QVector<PublicPlayChoice> &choices,
                     const std::function<void(std::optional<RuledAlternativeCostSource>)> &hoverSource = {});

    static std::optional<RuledFaceOption>
    chooseFace(QWidget *parent, const QString &cardName, const QVector<RuledFaceOption> &faces,
               const std::function<void(std::optional<RuledAlternativeCostSource>)> &hoverSource = {});

    /// Menu text for one offer among `faces`: cast method, permission source and alternative cost.
    static QString castMenuLabel(const RuledFaceOption &face, const QVector<RuledFaceOption> &faces);

    /// Build one engine-authoritative menu model for alternate actions on a physical card.
    /// Castable faces precede zone abilities so a cycler in hand exposes both Cast and Cycle.
    static QVector<RuledCardActionMenuOption>
    cardActionMenuOptions(const QVector<RuledFaceOption> &castFaces,
                          const RuledClientState &state,
                          quint32 sourceOid,
                          bool manaAbilitiesOnly = false,
                          const QVector<QPair<int, QString>> &paymentContributions = {});

    /// Spell casts and activated abilities are mutually exclusive local UI transactions.
    /// A parked cast offer owns the exact source, generation, face, method, and permission.
    [[nodiscard]] static bool matchesSpecialCastOffer(const PendingRuledSpellCast &spell,
                                                      const RuledClientState &state);
    [[nodiscard]] bool resolutionChoiceBlocksSpell(const RuledClientState &state) const;
    PendingRuledSpellCast &beginSpell();
    PendingActivatedAbility &beginAbility();
    [[nodiscard]] bool rejectOrdinaryAbilityBegin(quint64 capturedDraftId);
    [[nodiscard]] std::optional<RuledOwnedCounterGroupBegin> prepareCounterGroupBegin(
        const RuledClientState &state,
        int actorPlayerId,
        const QVector<ruled::v1::FlexPipPayment> &flexPayments);
    [[nodiscard]] RuledOwnedCounterGroupBeginUpdate reconcileCounterGroupBegin(
        const ruled::v1::PendingAbilityActivation *currentPending);
    [[nodiscard]] RuledOwnedCounterGroupBeginUpdate acknowledgeCounterGroupBegin(
        const RuledOwnedCounterGroupBegin &captured,
        bool accepted,
        const ruled::v1::PendingAbilityActivation *currentPending);
    void clearSpell();
    void clearAbility();
    [[nodiscard]] InteractionKind activeInteraction() const;

    // Local target staging only; authoritative candidates remain in RuledClientState.
    enum class DamageAllocationStep
    {
        Ready,
        Invalid,
        Allocating
    };
    enum class DamageAllocationChange
    {
        Unavailable,
        Unchanged,
        Changed
    };
    DamageAllocationStep prepareSpellDamageAllocation();
    /// The active spell target group shares a fixed number of counters (CR 601.2d).
    static bool activeGroupDividesCounters(const PendingRuledSpellCast &spell, const RuledClientState &state);
    DamageAllocationStep prepareSpellCounterAllocation(const RuledClientState &state);
    enum class CounterAllocationStep { Ready, Invalid, Allocating };
    CounterAllocationStep prepareAbilityCounterAllocation(const RuledSpellTargetData &data);
    bool applyAbilityCounterAllocation(const RuledSpellTargetData &data, const QVector<int> &amounts);
    static bool sameAbilityCounterPrompt(const PendingActivatedAbility &captured,
                                         const RuledSpellTargetData &capturedData,
                                         const PendingActivatedAbility &current,
                                         const RuledSpellTargetData &currentData,
                                         const RuledClientState &state);
    template <typename Cancel>
    bool applyAbilityCounterChoiceAfterPrompt(const RuledClientState &state,
                                              const PendingActivatedAbility &captured,
                                              const RuledSpellTargetData &capturedData,
                                              const std::optional<QVector<int>> &amounts,
                                              Cancel cancel)
    {
        const auto data = currentRuledPendingAbilityTargetData(ability, state);
        if (!data || !sameAbilityCounterPrompt(captured, capturedData, ability, *data, state))
            return false;
        // A stale modal result must never cancel a newer announcement. A matching cancellation
        // owns only the local draft; no quantity or payment mutation has happened at this point.
        if (!amounts || !applyAbilityCounterAllocation(*data, *amounts)) {
            cancel();
            return false;
        }
        return true;
    }
    DamageAllocationChange bumpSpellDamageAllocation(quint32 oid, int delta);
    bool confirmSpellDamageAllocation();
    int pendingDamageTargetsTotal() const;
    int effectiveDamageTargetsMax() const;
    bool isInSpellDamageAllocationMode() const;
    bool isSpellDamageAllocationDisplayActive() const;
    int spellDamageAllocationForOid(quint32 oid) const;
    int spellDamageAllocationAssignedTotal() const;
    int spellDamageAllocationMaxTotal() const;
    bool spellDamageAllocationIsLegal() const;
    bool isTargetSelectedForPendingSpell(quint32 oid) const;
    bool isTargetSelectedForPendingAbility(quint32 oid) const;
    bool isPlayerSelectedAsPendingAbilityTarget(int playerId) const;
    bool isCastCostPermanentSelected(quint32 oid) const;
    void loadCurrentTargetGroup(const RuledClientState &state);
    /// Skip target groups whose cost option wasn't chosen. Returns false when no group is left,
    /// which ends targeting. Call once the cast costs are settled.
    bool enterActiveTargetGroup(const RuledClientState &state);
    bool storeCurrentTargetGroupAndAdvance(const RuledClientState &state);
    bool storeCurrentModalTargetsAndAdvance(const RuledClientState &state);

    PendingRuledSpellCast spell;
    PendingActivatedAbility ability;

private:
    quint64 nextSpellDraftId = 0;
    quint64 nextAbilityDraftId = 0;
};

/// The number of targets chosen for the whole spell, across its groups and modes.
[[nodiscard]] inline int ruledSelectedTargetCount(const PendingRuledSpellCast &spell)
{
    const auto count = [](const QVector<QVector<quint32>> &byGroup, const QVector<quint32> &active) {
        if (byGroup.isEmpty())
            return static_cast<int>(active.size());
        int total = 0;
        for (const auto &group : byGroup)
            total += static_cast<int>(group.size());
        return total;
    };
    if (spell.selectedModes.isEmpty())
        return count(spell.selectedTargetOidsByGroup, spell.selectedTargetOids);
    int total = 0;
    for (const auto &mode : spell.selectedModes)
        total += count(mode.selectedTargetOidsByGroup, mode.selectedTargetOids);
    return total;
}

/// Add the colored part of a cost for each target beyond the first to the cost being collected,
/// and return its generic part for the caller's generic increases (CR 601.2f).
[[nodiscard]] inline qint64 ruledAddExtraTargetCost(PendingRuledSpellCast &spell, const QString &costPerTarget)
{
    const int extraTargets = qMax(0, ruledSelectedTargetCount(spell) - 1);
    if (extraTargets == 0 || costPerTarget.isEmpty())
        return 0;
    qint64 generic = 0;
    const auto cost = RuledPendingCast::parseSimpleManaCost(costPerTarget);
    for (auto it = cost.cbegin(); it != cost.cend(); ++it) {
        if (it.key() == QChar('X'))
            generic += static_cast<qint64>(it.value()) * extraTargets;
        else
            spell.remainingCost[it.key()] += it.value() * extraTargets;
    }
    return generic;
}

/// Take the rest of a floored reduction off a cost whose X, targeting increases and flexible
/// payments are final. Mirrors the engine, which recomputes the payment independently.
inline void ruledApplyFlooredGenericReduction(PendingActivatedAbility &pending)
{
    const int generic = pending.remainingCost.value(QChar('X'), 0);
    const int total = RuledPendingCast::totalRemainingForCost(pending.remainingCost, pending.flexPips);
    const int reducible = qMax(0, qMin(generic, total - 1));
    const int applied = static_cast<int>(qMin(pending.flooredGenericReduction, static_cast<quint32>(reducible)));
    pending.flooredGenericReduction = 0;
    if (applied == generic) {
        pending.remainingCost.remove(QChar('X'));
    } else if (applied > 0) {
        pending.remainingCost[QChar('X')] = generic - applied;
    }
}

/// Fork-owned bridge between PlayerActions' pending state and concrete CardItem/Player target
/// surfaces. PlayerActions exposes only thin wrappers and one friend declaration.
class RuledTargetUi
{
private:
    static void emitPendingAbilityTargetSelectionCount(RuledPlayerActions *actions, const RuledClientState &state);
    static bool stageActivatedAbilityTargetClick(RuledPlayerActions *actions,
                                                 RuledClientState *state,
                                                 RuledTargetCandidateKind kind,
                                                 quint32 targetOid,
                                                 quint64 zoneChangeGeneration);

public:
    static bool tryHandleRuledSpellTargetClick(RuledPlayerActions *actions, CardItem *card);
    static bool isPlayerSelectedAsPendingSpellTarget(const RuledPlayerActions *actions, int playerId);
    static void confirmMultiTargetSelection(RuledPlayerActions *actions);
    static bool isAwaitingRuledPlayerTargetSelection(const RuledPlayerActions *actions);
    static bool isAwaitingRuledAbilityOrTriggerPlayerTarget(const RuledPlayerActions *actions);
    static bool tryHandleRuledSpellTargetPlayerClick(RuledPlayerActions *actions, PlayerLogic *targetPlayer);
    static void loadCurrentTargetGroup(RuledPlayerActions *actions);
    static bool storeCurrentTargetGroupAndAdvance(RuledPlayerActions *actions);
    static bool storeCurrentModalTargetsAndAdvance(RuledPlayerActions *actions);
    static bool finalizeTargetSelectionAndContinue(RuledPlayerActions *actions);
    static int spellDamageAllocationForPlayerId(const RuledPlayerActions *actions, int playerId);
    static bool tryBumpSpellDamageAllocationForOid(RuledPlayerActions *actions, quint32 oid, int delta);
    static bool tryBumpSpellDamageAllocationForCard(RuledPlayerActions *actions, CardItem *card, int delta);
    static bool tryBumpSpellDamageAllocationForPlayer(RuledPlayerActions *actions, PlayerLogic *targetPlayer, int delta);
    static void confirmSpellDamageAllocation(RuledPlayerActions *actions);
    static bool tryHandleRuledAbilityTargetClick(RuledPlayerActions *actions, CardItem *card);
    static bool tryHandleRuledAbilityTargetPlayerClick(RuledPlayerActions *actions, PlayerLogic *targetPlayer);
    static void ensureRefreshConnection(RuledPlayerActions *actions);
    static void reconcile(RuledPlayerActions *actions);
    [[nodiscard]] static RuledTargetClickEligibility cardEligibility(const RuledPlayerActions *actions, CardItem *card);
    [[nodiscard]] static RuledTargetClickEligibility playerEligibility(const RuledPlayerActions *actions, PlayerLogic *target);
};

#endif // COCKATRICE_RULED_PENDING_CAST_H
