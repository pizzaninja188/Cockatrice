/**
 * @file ruled_client_state.h
 * @ingroup GameLogic
 * @brief Client-side mirror of the ruled engine's view of the game.
 *
 * Everything the Qt client knows about a ruled match that did not come from a freeform
 * `GameEvent` lives here: identity maps (engine ObjectId ↔ Server_Card.id ↔ seat), the legal
 * actions the engine offered this player, combat staging, stack tracking, and the pending
 * player choices a tier-3 resolution can park on us.
 *
 * The class is a plain QObject with no dependency on `AbstractGame`, `Player` or `CardItem` —
 * anything it needs from the running UI goes through `RuledClientHost`.  That is what lets the
 * headless suite drive it offscreen.  `RuledEventDispatcher` is the only writer of the
 * engine-authoritative fields; the local staging fields are mutated by the toggle/clear methods
 * below in response to clicks.
 *
 * Members are public on purpose: this is a fork-owned view model shared by the dispatcher and
 * `RuledActions`, and an accessor pair per field would be pure noise.  The `[[nodiscard]]`
 * query methods are the read API consumers should prefer.
 */

#ifndef COCKATRICE_RULED_CLIENT_STATE_H
#define COCKATRICE_RULED_CLIENT_STATE_H

#include "ruled_payment.h"
#include "ruled_pick_surface.h"
#include "ruled_reveal_state.h"

#include <QHash>
#include <QList>
#include <QMap>
#include <QMultiHash>
#include <QObject>
#include <QSet>
#include <QString>
#include <QStringList>
#include <QVector>
#include <QtGlobal>
#include <algorithm>
#include <limits>
#include <string>
// For ruled::v1::PhaseId only — the engine's turn-structure position is mirrored verbatim.
#include <libcockatrice/protocol/pb/ruled_v1.pb.h>
#include <numeric>
#include <optional>
#include <tuple>

class RuledClientHost;

/// One engine-published activation's presentation and public availability. Targeting, source
/// identity and recipient-specific payment legality remain in their existing state tables.
struct RuledXCounterManaChoice
{
    QString counterLabel;
    quint32 maxX = 0;
    QString firstColor;
    QString secondColor;
};

struct RuledLoyaltyXChoice
{
    static constexpr quint32 MaximumSupportedX = 0x7fffffffu;

    quint32 minX = 0;
    quint32 maxX = 0;

    [[nodiscard]] bool isValid() const { return minX <= maxX && maxX <= MaximumSupportedX; }

    [[nodiscard]] bool operator==(const RuledLoyaltyXChoice &other) const
    {
        return minX == other.minX && maxX == other.maxX;
    }
    [[nodiscard]] bool operator!=(const RuledLoyaltyXChoice &other) const { return !(*this == other); }
};

struct RuledAbilityEntry
{
    QString text;
    QString manaCost;
    /// Empty for non-mana abilities; otherwise engine options separated by "/" (e.g. "W/U").
    QString manaProduced;
    /// Engine cost prefix; legacy entries may summarize restricted costs.
    QString costLabel;
    bool activatable = false;
    bool hasOnlyTapCost = false;
    /// Ordered choices retained when the current output is empty, e.g. source-scaled mana at zero counters.
    QStringList manaOptionLabels;
    /// Engine-bounded X and two-color split for storage-counter mana abilities.
    std::optional<RuledXCounterManaChoice> xCounterManaChoice;
    /// CR 605.1a/605.2 classification supplied by the engine, including no-output game states.
    bool manaAbility = false;
    /// Presentation-only proof from the engine fallback and a closed complete-cost grammar.
    bool hasCompleteCostPrefix = false;
    /// Engine-authored inclusive range for an activated LoyaltyX cost.
    std::optional<RuledLoyaltyXChoice> loyaltyXChoice;
    /// Generic reduction still to apply once X, targets and flexible payments are announced; it
    /// always leaves one mana in the cost (CR 118.7).
    quint32 flooredGenericReduction = 0;

    [[nodiscard]] bool hasConflictingLoyaltyXCost() const
    {
        return loyaltyXChoice &&
               (xCounterManaChoice || manaCost.contains(QLatin1Char('X'), Qt::CaseInsensitive));
    }

    [[nodiscard]] QString menuLabel() const
    {
        const auto colon = text.indexOf(QLatin1Char(':'));
        if (!hasCompleteCostPrefix || costLabel.isEmpty() || colon <= 0)
            return text;
        return costLabel + text.mid(colon);
    }

    [[nodiscard]] bool isManaAbility() const
    {
        return manaAbility;
    }

    [[nodiscard]] QStringList manaOptionsForSelection() const
    {
        if (!manaProduced.isEmpty())
            return manaProduced.split(QLatin1Char('/'));
        return manaOptionLabels.isEmpty() ? QStringList{QString{}} : manaOptionLabels;
    }

    [[nodiscard]] bool usesDirectManaActivation() const
    {
        return hasOnlyTapCost && isManaAbility();
    }
};

/// Positions are authoritative ability indices. Unpublished sparse slots are empty.
using RuledAbilityEntries = QVector<std::optional<RuledAbilityEntry>>;

/// How much of the session state a teardown may destroy. The two transitions that tear a session
/// down are *not* symmetric, because of the order the server sends things in `doStartGameIfReady`:
/// the new session's first `RuledEventBatch` is broadcast **before** the `Event_GameStateChanged`
/// that flips `game_started`. So by the time a client processes the game-start transition, the new
/// game's legal actions and opening prompt have already been applied, and clearing them strands the
/// opening — the engine is blocked waiting for ChooseStartingPlayer and never re-sends the prompt.
///
/// Fixed underlying type so `game_event_handler.h` can forward-declare it.
enum class RuledSessionResetScope : int
{
    /// Game-stop transition: nothing from the finished session may survive.
    All,
    /// Game-start transition: keep the legal-action / opening state the incoming session already
    /// delivered. Safe because that state is strictly per-batch — every payload rebuilds it via
    /// `RuledEventDispatcher::resetPerBatchLegalActions()` — so it can never leak across games.
    KeepCurrentBatch,
};

/// Which UI object a targeting arrow's endpoint is, decided once when the target is first drawn
/// and then fixed for the life of that stack object (CR 608.2b: a target that changes zones is a
/// new object, so the arrow is stale rather than relocatable). Without the latch, an oid that
/// lands in the graveyard map after its permanent dies would re-resolve to the graveyard pile and
/// the arrow would point there instead of disappearing.
enum class RuledTargetItemKind : int
{
    /// Not classified yet — no arrow endpoint has been resolved for this target.
    Unknown,
    /// A seat (player-targeting spell, e.g. Lightning Bolt to the face).
    Player,
    /// Another object on the stack (Counterspell).
    Stack,
    /// A card targeted while in a graveyard (Reanimate). The only kind that legitimately points at
    /// a graveyard pile, and the only one that must survive a zone view opening or closing.
    Graveyard,
    /// A card targeted while in exile (The Darkness Crystal).
    Exile,
    /// A permanent on the battlefield — by far the common case.
    Battlefield,
};

/// One engine-authored target group. Candidate sets are deliberately published independently;
/// the client collects groups in order and the engine validates the final assignment atomically.
struct RuledXTargetChoiceData
{
    quint32 xValue = 0;
    QHash<quint32, quint64> candidateGenerations;
};

/// Engine-published relation among one group's targets. Keys are opaque: the client compares
/// them and never derives an owner or controller itself.
struct RuledTargetRelationData
{
    ruled::v1::TargetRelationMode mode = ruled::v1::TARGET_RELATION_MODE_UNSPECIFIED;
    /// Keys cover this group's candidates and those of every related group.
    QHash<QPair<int, quint32>, quint32> keys;
    /// Other groups whose selected targets this relation also compares (Goblin Welder's pair).
    QVector<int> relatedGroupIndices;
};

/// The cast-cost option that changes how many targets a group takes (Brave the Wilds' bargain).
struct RuledRequiredTargetCost
{
    int costGroupIndex = -1;
    int costOptionIndex = -1;
    /// The range that holds once the option is chosen.
    int minTargets = 0;
    int maxTargets = 0;
};

/// How the announced X changes a target group's published range.
enum class RuledTargetCountFromX
{
    None,
    /// "Up to X target creatures": at most X, and never more than the published maximum.
    UpTo,
    /// "X target creature cards": exactly X.
    Exactly,
};

struct RuledTargetGroupData
{
    int groupIndex = 0;
    QSet<quint32> validPermanentIds;
    QHash<quint32, quint64> validPermanentGenerations;
    QSet<quint32> validStackIds;
    QSet<quint32> validGraveyardIds;
    QSet<quint32> validExileIds;
    QSet<quint32> validPlayerIds;
    int minTargets = 1;
    int maxTargets = 1;
    QString promptText;
    QVector<int> distinctFromGroupIndices;
    /// Absent means no relation; present with no key for a candidate means it cannot be chosen.
    std::optional<RuledTargetRelationData> relation;
    bool chosenByOpponent = false;
    /// Present when choosing this option changes how many targets the group takes.
    std::optional<RuledRequiredTargetCost> requiredCastCost;
    RuledTargetCountFromX countFromX = RuledTargetCountFromX::None;
    /// Presence identifies a target group whose legal objects depend on announced X.
    bool hasXTargetChoices = false;
    QVector<RuledXTargetChoiceData> xTargetChoices;
    /// Present when the group's graveyard cards share a limit on their total mana value. A candidate
    /// with no published mana value cannot be chosen.
    std::optional<quint32> maxTotalManaValue;
    QHash<quint32, quint32> graveyardManaValues;
};

[[nodiscard]] inline QVector<quint32> ruledAvailableXTargetValues(const RuledTargetGroupData &group)
{
    QVector<quint32> result;
    if (!group.hasXTargetChoices) {
        return result;
    }
    for (const auto &choice : group.xTargetChoices) {
        if (!choice.candidateGenerations.isEmpty() && !result.contains(choice.xValue)) {
            result.append(choice.xValue);
        }
    }
    std::sort(result.begin(), result.end());
    return result;
}

[[nodiscard]] inline std::optional<quint64> ruledXTargetCandidateGeneration(const RuledTargetGroupData &group,
                                                                            quint32 xValue,
                                                                            quint32 targetOid)
{
    if (!group.hasXTargetChoices) {
        return std::nullopt;
    }
    for (const auto &choice : group.xTargetChoices) {
        if (choice.xValue == xValue) {
            const auto candidate = choice.candidateGenerations.constFind(targetOid);
            if (candidate != choice.candidateGenerations.constEnd()) {
                return candidate.value();
            }
        }
    }
    return std::nullopt;
}

/// Whether adding (or keeping) `oid` satisfies the group's engine-published relation against the
/// other targets already selected for that group and its related groups. Compares opaque keys
/// only, without reconstructing ownership or control.
[[nodiscard]] bool ruledTargetRelationCompatible(const RuledTargetGroupData &group,
                                                 ruled::v1::TargetRefKind kind,
                                                 quint32 oid,
                                                 const QVector<ruled::v1::TargetRef> &selected);

/// Whether adding (or keeping) `oid` stays within the group's engine-published mana value limit.
[[nodiscard]] bool ruledTargetManaValueCompatible(const RuledTargetGroupData &group,
                                                  quint32 oid,
                                                  const QVector<ruled::v1::TargetRef> &selected);

/// Every engine-published cross-target constraint on one candidate.
[[nodiscard]] inline bool ruledTargetSelectionCompatible(const RuledTargetGroupData &group,
                                                         ruled::v1::TargetRefKind kind,
                                                         quint32 oid,
                                                         const QVector<ruled::v1::TargetRef> &selected)
{
    return ruledTargetRelationCompatible(group, kind, oid, selected) &&
           ruledTargetManaValueCompatible(group, oid, selected);
}

/// Builds the common ruled target prompt from engine-authored source and group presentation data.
/// `groupPosition` is zero-based; `groupCount` is the number of sequential groups in the active
/// spell mode or ability.
[[nodiscard]] QString formatRuledTargetPrompt(const QString &sourceContext,
                                              const RuledTargetGroupData &group,
                                              int groupPosition,
                                              int groupCount);

/// Keeps the engine-authored permanent-choice constraint and adds the client interaction hint.
[[nodiscard]] QString formatRuledPermanentChoicePrompt(const QString &enginePrompt);

struct RuledTargetingCostCandidate
{
    ruled::v1::TargetRefKind kind = ruled::v1::TARGET_REF_KIND_UNSPECIFIED;
    quint32 oid = 0;
};

struct RuledTargetingCostApplication
{
    quint64 applicationId = 0;
    int genericMana = 0;
    QVector<RuledTargetingCostCandidate> affectedTargets;
};

struct RuledTargetedCostReductionApplication
{
    quint64 applicationId = 0;
    int genericMana = 0;
    QVector<RuledTargetingCostCandidate> qualifyingTargets;
};

struct RuledTargetCastCostRequirement
{
    int groupIndex = -1;
    int costGroupIndex = -1;
    int costOptionIndex = -1;
    /// Targets that are legal only with the option.
    QVector<RuledTargetingCostCandidate> affectedTargets;
    /// Targets that are legal only without the option.
    QVector<RuledTargetingCostCandidate> excludedTargets;
};

struct RuledCounterAllocationData
{
    int fixedTotal = 0;
    int groupIndex = -1;
    bool valid = false;

    bool operator==(const RuledCounterAllocationData &other) const
    {
        return fixedTotal == other.fixedTotal && groupIndex == other.groupIndex && valid == other.valid;
    }
};

/// Engine-authoritative targeting data for one spell, mode, activated ability, or trigger.
struct RuledSpellTargetData : RuledTargetGroupData
{
    QVector<RuledTargetGroupData> groups;
    int fixedDamage = 0;
    bool isDamageTargets = false;
    /// Mana symbols each target beyond the first adds to the spell's cost (CR 601.2f).
    QString extraTargetCost;
    /// Only ChooseAtCast collects an allocation. Automatic modes use the engine target bounds
    /// without imposing a one-damage-per-target allocation minimum.
    ruled::v1::DamageDivision damageDivision = ruled::v1::DAMAGE_DIVISION_CHOOSE_AT_CAST;
    std::optional<RuledCounterAllocationData> counterAllocation;
    QVector<RuledTargetingCostApplication> targetingCostApplications;
    QVector<RuledTargetedCostReductionApplication> targetedCostReductionApplications;
    QVector<RuledTargetCastCostRequirement> castCostRequirements;
};

struct RuledChoiceOption
{
    int index = -1;
    QString label;
    bool enabled = false;
    bool needsTarget = false;
    RuledSpellTargetData targets;
    /// Nonempty for an engine-authored searchable-zone combination. The client matches the
    /// checked zone set back to this opaque option index; labels are never parsed for legality.
    QSet<int> searchZones;
};

struct RuledPermanentAction
{
    ruled::v1::PermanentActionKind kind = ruled::v1::PERMANENT_ACTION_KIND_UNSPECIFIED;
    quint32 objectId = 0;
    quint64 zoneChangeGeneration = 0;
    QString label;
    QString manaCost;
    std::optional<quint32> faceIndex;
    // CR 116.2k / 702.170a: set when the special action's source is a hand card (Plot). A library
    // top card has no hand index.
    std::optional<quint32> handIndex;
    // CR 701.40b / 702.168c: which procedure turns a face-down permanent face up.
    ruled::v1::FaceUpProcedure faceUpProcedure = ruled::v1::FACE_UP_PROCEDURE_UNSPECIFIED;
    // CR 702.170: plot an effect gave the card, for its mana cost, instead of its printed plot ability.
    bool plotForManaCost = false;
    QSet<quint32> eligibleRestrictedManaGroupIds;
};

enum class RuledCostChoiceZone : int
{
    Hand,
    Battlefield,
    Graveyard,
    /// One choice over permanents and graveyard cards together: craft materials (CR 702.167a).
    BattlefieldOrGraveyard,
};

/// Whether an object in `actual` can answer a cost choice offered over `offered`.
[[nodiscard]] inline bool ruledCostZoneAccepts(RuledCostChoiceZone offered, RuledCostChoiceZone actual)
{
    return offered == actual ||
           (offered == RuledCostChoiceZone::BattlefieldOrGraveyard &&
            (actual == RuledCostChoiceZone::Battlefield || actual == RuledCostChoiceZone::Graveyard));
}

enum class RuledCostChoiceKind : int
{
    Unspecified,
    Discard,
    Sacrifice,
    Exile,
    Tap,
    Blight,
    RemoveCounters,
    ReturnUnblockedAttacker,
    ReturnTappedCreature,
    RemoveCountersFromPermanents,
    Untap,
};

enum class RuledObjectContributionKind : int
{
    Unspecified,
    ManaValue,
    CurrentPower,
};

struct RuledCounterRemovalOption
{
    quint32 optionId = 0;
    QString label;
    quint32 availableCount = 0;
};

struct RuledCounterRemovalGroupCandidate
{
    quint32 objectId = 0;
    quint64 zoneChangeGeneration = 0;
    QVector<RuledCounterRemovalOption> options;
};

struct RuledCounterRemovalGroup
{
    quint32 requiredCount = 0;
    QVector<RuledCounterRemovalGroupCandidate> candidates;
};

struct RuledCostChoice
{
    int costIndex = -1;
    RuledCostChoiceZone zone = RuledCostChoiceZone::Battlefield;
    QSet<quint32> candidateIds;
    int min = 1;
    int max = 1;
    RuledCostChoiceKind kind = RuledCostChoiceKind::Unspecified;
    QHash<quint32, quint64> candidateGenerations;
    QHash<quint32, qint64> candidateContributions;
    qint64 aggregateMinimum = 0;
    RuledObjectContributionKind contributionKind = RuledObjectContributionKind::Unspecified;
    quint32 blightCount = 0;
    quint32 counterSourceId = 0;
    quint64 counterSourceGeneration = 0;
    quint32 counterCount = 0;
    QVector<RuledCounterRemovalOption> counterOptions;
    std::optional<RuledCounterRemovalGroup> counterRemovalGroup;
};

/// A usable aggregate counter-removal offer must retain its exact typed battlefield receipt.
/// Zero generations are valid; object and option identity, quantities, and cost slots are not.
[[nodiscard]] inline bool ruledCounterRemovalGroupChoiceWellFormed(const RuledCostChoice &choice)
{
    if (choice.costIndex < 0 || choice.zone != RuledCostChoiceZone::Battlefield ||
        choice.kind != RuledCostChoiceKind::RemoveCountersFromPermanents || !choice.counterRemovalGroup ||
        choice.counterRemovalGroup->requiredCount == 0 || choice.counterRemovalGroup->candidates.isEmpty()) {
        return false;
    }
    QSet<quint32> candidateObjectIds;
    for (const auto &candidate : choice.counterRemovalGroup->candidates) {
        if (candidate.objectId == 0 || candidateObjectIds.contains(candidate.objectId) || candidate.options.isEmpty()) {
            return false;
        }
        candidateObjectIds.insert(candidate.objectId);
        QSet<quint32> optionIds;
        for (const auto &option : candidate.options) {
            if (option.optionId == 0 || option.availableCount == 0 || optionIds.contains(option.optionId)) {
                return false;
            }
            optionIds.insert(option.optionId);
        }
    }
    return true;
}

/// This client supports grouped counter costs only when every additional-cost component belongs
/// to that one typed grouped-payment workflow. Mixed legacy cohorts remain fail-closed.
[[nodiscard]] inline bool ruledCounterRemovalGroupChoicesWellFormed(const QVector<RuledCostChoice> &choices)
{
    const bool hasGroup = std::any_of(choices.cbegin(), choices.cend(), [](const auto &choice) {
        return choice.kind == RuledCostChoiceKind::RemoveCountersFromPermanents ||
               choice.counterRemovalGroup.has_value();
    });
    if (!hasGroup) {
        return true;
    }

    if (choices.isEmpty()) {
        return false;
    }
    QSet<int> costIndices;
    for (const auto &choice : choices) {
        if (!ruledCounterRemovalGroupChoiceWellFormed(choice) || costIndices.contains(choice.costIndex)) {
            return false;
        }
        costIndices.insert(choice.costIndex);
    }
    return true;
}

enum class RuledCastCostOptionKind : int
{
    Unspecified,
    Mana,
    Behold,
    TapPermanentForGenericReduction,
    Blight,
    TapPermanents,
    SacrificePermanent,
    DiscardCard,
    PayLife,
    /// CR 702.174a: promise a gift to one opponent from validPlayerIds.
    Gift,
    ExileGraveyardCards,
    ReturnPermanent,
    ExilePermanent,
    /// CR 701.67: joins the mana cost; the engine then offers the artifacts and creatures to tap.
    Waterbend,
    /// Choose a permanent, a hand card to reveal, or a card in validExileGenerations.
    ChooseObject,
};

struct RuledCastCostOption
{
    int optionIndex = -1;
    QString label;
    RuledCastCostOptionKind kind = RuledCastCostOptionKind::Unspecified;
    QString additionalManaCost;
    QSet<quint32> validHandIndices;
    /// Object ids on the battlefield, or in the caster's graveyard for ExileGraveyardCards.
    QSet<quint32> validPermanentIds;
    QHash<quint32, quint64> validPermanentGenerations;
    QHash<quint32, quint64> validExileGenerations;
    QHash<quint32, int> validPermanentGenericReductions;
    QHash<quint32, qint64> candidateContributions;
    int objectMin = 0;
    int objectMax = 0;
    qint64 aggregateMinimum = 0;
    RuledObjectContributionKind contributionKind = RuledObjectContributionKind::Unspecified;
    bool selectable = false;
    /// Generic mana the spell costs less once this option is chosen.
    int genericCostReduction = 0;
    /// Generic mana the spell costs less for each object chosen to pay this option.
    int genericCostReductionPerObject = 0;
    std::optional<quint32> maximumRepetitions;
    /// Present when choosing this option announces the spell's X, up to this value.
    std::optional<quint32> maximumX;
    /// Engine-published opponents a Gift option may name, in APNAP order.
    QVector<quint32> validPlayerIds;
};

struct RuledCastCostGroup
{
    int groupIndex = -1;
    QString prompt;
    int min = 0;
    int max = 1;
    QVector<RuledCastCostOption> options;
    QString skipLabel;
};

struct RuledCostData
{
    bool nonManaCostsPayable = true;
    QVector<RuledCostChoice> choices;
    QVector<RuledCastCostGroup> castCostGroups;
};

/// One engine-authored CR 106.6 pool group. Counts are absolute snapshots and remain separate
/// from Cockatrice's legacy general counters.
struct RuledRestrictedManaGroup
{
    quint32 groupId = 0;
    int w = 0;
    int u = 0;
    int b = 0;
    int r = 0;
    int g = 0;
    int c = 0;
    QString displayLabel;

    [[nodiscard]] int countForSymbol(QChar symbol) const
    {
        switch (symbol.toUpper().unicode()) {
            case 'W':
                return w;
            case 'U':
                return u;
            case 'B':
                return b;
            case 'R':
                return r;
            case 'G':
                return g;
            case 'C':
            case 'X':
                return c;
            default:
                return 0;
        }
    }
};

/// CR 603.3b: one of the simultaneous triggered abilities a player is being asked to order.
///
/// Not a card and not on the stack yet, so there is nothing in the client to look it up in — the
/// engine sends it self-describing. `oid` is the id the engine reserved for it, which is what the
/// answer echoes back and what arrives later as `StackPushed.object_id`. `sourceOid` usually still
/// resolves to a battlefield CardItem, but must not be relied on: a dies trigger's source left the
/// battlefield in the same event that triggered it.
struct RuledTriggerOrderCandidate
{
    quint32 oid = 0;
    quint32 sourceOid = 0;
    QString cardName;
    QString abilityText;
};

struct RuledModalSpellOption
{
    int modeIndex = -1;
    QString label;
    bool selectable = false;
    bool needsTarget = false;
    RuledSpellTargetData targets;
    int linkedCastCostGroupIndex = -1;
    int linkedCastCostOptionIndex = -1;
    /// How much of the offer's budget one choice of this mode uses; 0 without a budget.
    int budgetCost = 0;
};

/// How many modes the engine lets the player choose for one modal spell (CR 700.2).
struct RuledModeAllowance
{
    int minModes = 0;
    int maxModes = 0;
    /// The most the chosen modes' budgetCost may total (the Season cycle's five {P}).
    std::optional<int> budget;
    /// The same mode may be chosen more than once (CR 700.2d).
    bool repeatable = false;

    [[nodiscard]] int spent(const QVector<RuledModalSpellOption> &modes, const QVector<int> &counts) const
    {
        int total = 0;
        for (int i = 0; i < modes.size(); ++i) {
            total += modes.at(i).budgetCost * counts.value(i);
        }
        return total;
    }
    /// The most times mode `index` may be chosen while the other counts stay as they are.
    [[nodiscard]] int
    limitFor(int index, const QVector<RuledModalSpellOption> &modes, const QVector<int> &counts) const
    {
        const auto &mode = modes.at(index);
        if (!mode.selectable) {
            return 0;
        }
        const int others = std::accumulate(counts.cbegin(), counts.cend(), 0) - counts.value(index);
        int limit = std::min(repeatable ? maxModes : 1, maxModes - others);
        if (budget && mode.budgetCost > 0) {
            limit = std::min(limit, (*budget - spent(modes, counts) + mode.budgetCost * counts.value(index)) /
                                        mode.budgetCost);
        }
        return std::max(limit, 0);
    }
    [[nodiscard]] bool accepts(const QVector<RuledModalSpellOption> &modes, const QVector<int> &counts) const
    {
        const int total = std::accumulate(counts.cbegin(), counts.cend(), 0);
        if (total < minModes || total > maxModes) {
            return false;
        }
        for (int i = 0; i < modes.size(); ++i) {
            if (counts.value(i) > limitFor(i, modes, counts)) {
                return false;
            }
        }
        return true;
    }
};

struct RuledActivatedAbilityModeOffer
{
    int minModes = 0;
    int maxModes = 0;
    QVector<RuledModalSpellOption> modes;
};

enum class RuledCastSource : int
{
    Hand,
    Graveyard,
    Exile,
    Library,
    Command,
};

/// Participant-private identity of the current library top while an engine permission allows
/// looking at it. An absent value clears any previously displayed top.
struct RuledPrivateLibraryTop
{
    quint32 objectId = 0;
    quint64 zoneChangeGeneration = 0;
    QString cardId;
    QString cardName;

    bool operator==(const RuledPrivateLibraryTop &) const = default;
};

/// Lossless identity for one engine-published cast offer. Permission ids are 64-bit opaque
/// values and cannot be packed into the historical source/face/method integer key.
struct RuledCastActionKey
{
    int sourceId = -1;
    int faceIndex = 0;
    RuledCastSource source = RuledCastSource::Hand;
    ruled::v1::CastMethod method = ruled::v1::CAST_METHOD_NORMAL;
    quint64 castingPermissionId = 0;
    bool prototyped = false;

    bool operator==(const RuledCastActionKey &) const = default;
    bool operator<(const RuledCastActionKey &other) const
    {
        return std::tie(sourceId, faceIndex, source, method, castingPermissionId, prototyped) <
               std::tie(other.sourceId, other.faceIndex, other.source, other.method, other.castingPermissionId,
                        other.prototyped);
    }
    friend size_t qHash(const RuledCastActionKey &key, size_t seed = 0)
    {
        return qHashMulti(seed, key.sourceId, key.faceIndex, static_cast<int>(key.source),
                          static_cast<int>(key.method), key.castingPermissionId, key.prototyped);
    }
};

// CR 709/712/715: one playable face of a hand card the engine offers for a hand action. Split,
// modal-double-faced, and Adventure cards can yield multiple options for one physical slot. Names
// and cast costs are engine-authored because Cockatrice may display only the permanent/front face.
struct RuledAlternativeCostSource
{
    quint32 objectId = 0;
    quint64 zoneChangeGeneration = 0;
    bool operator==(const RuledAlternativeCostSource &) const = default;
    bool operator<(const RuledAlternativeCostSource &other) const
    {
        return std::tie(objectId, zoneChangeGeneration) < std::tie(other.objectId, other.zoneChangeGeneration);
    }
};

struct RuledFaceOption
{
    int faceIndex;
    QString faceName;
    QString manaCost;
    int genericCostReduction = 0;
    ruled::v1::CastMethod castMethod = ruled::v1::CAST_METHOD_NORMAL;
    bool hasConvoke = false;
    quint64 zoneChangeGeneration = 0;
    quint64 castingPermissionId = 0;
    QString permissionSourceLabel;
    bool prototyped = false;
    std::optional<RuledAlternativeCostSource> alternativeCostSource;
    QString alternativeCostLabel;
    /// Smallest X the casting permission accepts (a minimum mana value counts X).
    int minimumX = 0;
    /// Typed mana symbols the cast costs less, such as "{W}{U}" (CR 118.7c).
    QString typedCostReduction;
};

struct RuledExilePlayPermissionGroup
{
    quint64 groupId = 0;
    QString sourceLabel;
    QVector<quint32> objectIds;

    bool operator==(const RuledExilePlayPermissionGroup &) const = default;
};

/// Shared engine/client hand-action kind from ruled_v1.proto. Labels are display-only.
using RuledHandActionKind = ruled::v1::HandActionKind;

/// The engine's offer for one hand-action kind, rebuilt from LegalActions every batch.
struct RuledHandActionSet
{
    /// Engine hand slots the action is legal on.
    QSet<int> handIndices;
    /// Oracle name (as the engine labelled it) -> hand slot. Multi-valued: two copies of a card
    /// in hand are two slots under one name.
    QMultiHash<QString, int> indicesByCardName;
    /// Hand slot -> the engine-authored faces offered there. More than one entry means the player
    /// must choose which face to cast or play.
    QHash<int, QVector<RuledFaceOption>> faceOptionsByIndex;
    /// CastSpell target requirements keyed by (hand slot, face index). A multi-face slot may mix
    /// a nontargeting permanent face with a targeting spell face (Bonecrusher Giant // Stomp).
    QSet<int> needsTargetCastKeys;
    /// The same for casts outside the hand, whose faces may each come from several permissions.
    QSet<RuledCastActionKey> needsTargetZoneCastKeys;
    /// Modal metadata keyed by RuledClientState::spellTargetKey(hand slot, face index).
    QMap<RuledCastActionKey, QVector<RuledModalSpellOption>> modalOptionsByCastKey;
    QMap<RuledCastActionKey, RuledModeAllowance> modalAllowanceByCastKey;
    QMap<RuledCastActionKey, QPair<int, int>> allModesCastCostByCastKey;
    /// Mandatory nonmana costs keyed by (source slot/object << 8 | face index).
    QMap<RuledCastActionKey, RuledCostData> costDataByCastKey;
    QMap<RuledCastActionKey, QSet<quint32>> eligibleRestrictedManaByCastKey;
};

class RuledClientState : public QObject
{
    Q_OBJECT

public:
    [[nodiscard]] QJsonObject diagnosticSnapshot() const;
    RuledPayment payment;

    enum class RuledCombatPhase
    {
        None,
        DeclareAttackers,
        DeclareBlockers,
        AssignCombatDamage,
        /// CR 510.4: first-strike damage substep; present only when at least one attacker or
        /// blocker has FirstStrike or DoubleStrike.  Combat state (attackers, blocks) persists
        /// through this substep so arrows remain visible.
        FirstStrikeDamage,
        CombatDamage
    };

    /// Local ruled prompt panel: pre-game choose-first / mulligan / bottom-library.
    enum class RuledOpeningUiKind
    {
        None,
        ChooseFirst,
        MulliganChoice,
        BottomLibrary,
        HandActions,
    };

    /// Which zone the pending pick operates on.
    using PickZone = RuledPickZone;

    /// The one player choice the engine has parked on this client. The engine asks for a single
    /// decision at a time and blocks until it is answered, so at most one of these is live —
    /// installing a new one tears the previous one down (see setPendingChoice).
    ///
    /// The kinds differ only in how they are *rendered*: TriggerTarget / CopyTarget / CopySource /
    /// LegendKeep are answered by clicking an engine-offered card or player in its applicable
    /// surface, ResolutionPick by clicking cards in a zone (hand, deck view, or a revealed popup).
    /// The state, clearing and — for everything but TriggerTarget — the SubmitResolutionChoice
    /// submission are shared.
    struct RuledPendingChoice
    {
        enum class Kind
        {
            /// CR 603.3d: a triggered ability going on the stack needs its target chosen.
            /// Answered with ChooseTriggerTarget, not SubmitResolutionChoice.
            TriggerTarget,
            /// CR 603.3c: choose a triggered ability's mode before putting it on the stack.
            TriggerMode,
            /// CR 707.10c: the controller of a spell copy may redirect its targets.
            CopyTarget,
            /// CR 608.2d: a resolving effect chooses a permanent without targeting it.
            PermanentChoice,
            /// CR 614.12 / 707.5: an entering permanent chooses an untargeted copy source.
            CopySource,
            /// CR 704.5j: which of two-or-more same-name legends the controller keeps.
            LegendKeep,
            /// CR 303.4f: the returning Aura's owner chooses a permanent it can enchant.
            AuraPermanent,
            /// CR 303.4f: the returning Aura's owner chooses a player it can enchant.
            AuraPlayer,
            /// CR 310.4a: choose which opponent protects an entering Battle.
            BattleProtector,
            /// CR 508.4: choose what a token enters the battlefield attacking.
            AttackingTokenDefender,
            /// CR 608.2d: untargeted battlefield objects chosen to pay a resolving cost.
            CostObjects,
            /// Tier-3 mid-resolution pick over cards in a zone (Brainstorm, Gifts Ungiven, …).
            ResolutionPick,
            /// CR 608.2g: a resolving effect offers a generic-mana payment.
            ResolutionPayment,
            /// An engine-authored resolution branch rendered as labeled prompt buttons.
            ResolutionBranch,
            /// Cast during resolution (madness or a defeated Siege), or decline the offer.
            SpecialCast,
            /// CR 603.3b: the order this player's simultaneous triggers go on the stack.
            /// Answered with SubmitTriggerOrder; rendered in its own window, not on the board.
            TriggerOrder,
            /// Opaque replacement alternatives, answered with chosen_object_ids.
            ReplacementOption,
            /// Public replacement/prevention applications, selected in a dedicated image picker.
            ReplacementEffect,
            /// CR 701.34: select any number of counter-bearing permanents and players.
            Proliferate,
            /// CR 201.4: choose a card name, typed by the player and checked by the engine.
            CardName,
        };

        Kind kind = Kind::TriggerTarget;
        /// Nonzero identity of the exact engine-offered resolution prompt. Zero for other
        /// client choices and for unactionable/transient resolution events.
        quint64 resolutionPromptId = 0;
        /// Answer-semantic RCR fingerprint, normalized to omit private/transient presentation.
        std::string resolutionPromptSemantics;
        QString promptText;
        bool mayDecline = false;
        /// Click-to-select candidates on the battlefield or player surface.
        QVector<quint32> candidateOids;
          // Mixed-zone resolution casts retain engine OIDs; only Hand maps through current slots.
          QHash<quint32, RuledCastSource> specialCastSourceByOid;
          QHash<quint32, int> specialCastHandCardIds;
        QVector<quint32> selectedObjectOids;
        /// Keep a bounded permanent choice and its highlights until acknowledgement or replacement.
        bool permanentChoiceSubmitting = false;
        /// Proliferate's player ids use a distinct identity domain from battlefield ObjectIds.
        QVector<quint32> candidatePlayerIds;
        QVector<quint32> selectedPlayerIds;
        /// Exact generation-bound defender options for an entering attacking token. These are
        /// submitted verbatim; Qt never derives the defending player from display ownership.
        QVector<ruled::v1::CombatDefenderOption> combatDefenderOptions;

        // --- ResolutionPick payload ---------------------------------------------------
        /// PickZone::Hand = Brainstorm (cards in hand zone).
        /// PickZone::Deck = Gifts Ungiven search step (cards in deck zone view).
        /// PickZone::Revealed = Gifts Ungiven opponent-pick step (cards in revealed popup).
        PickZone pickZone = PickZone::Hand;
        // Mapping from server card id -> engine OID for all candidate cards.
        QHash<int, quint32> serverCardIdToOid;
        // Mapping from server card id -> oracle name (for unique-name enforcement).
        QHash<int, QString> serverCardIdToName;
        // Optional engine-authored eligibility restriction for an image cohort. When present,
        // cards outside this set remain visible but are not clickable.
        bool hasSelectableRestriction = false;
        QSet<int> selectableServerCardIds;
        // Selected server card ids in click order.
        QList<int> selectedServerCardIds;
        // Convert last-click-on-top UI ordering to the engine's top-first sequence.
        bool reverseSelectionOrder = false;
        int min = 0;
        int max = 0;
        bool uniqueNames = false;
        /// Optional engine-authored bipartite graph for heterogeneous hidden-zone searches.
        /// Each set is one capacity and contains only transient ids from this pick's popup.
        QVector<QSet<int>> selectionSlotServerCardIds;
        QStringList selectionSlotLabels;
        QVector<int> selectionAlternativeCounts;
        QVector<QSet<int>> selectionAlternativeServerCardIds;
        /// A total the selection must reach ("collect evidence 4"), or zero for ordinary counts, and
        /// what the engine says each candidate adds to it.
        qint64 aggregateMinimum = 0;
        QHash<int, qint64> contributionByServerCardId;
        // Title for the Deck / Revealed popup. The popup is built on the local player's deck zone
        // purely as a scaffold, so without this it would inherit that zone's name and claim to be
        // a library even when it is showing a hand or a revealed set.
        QString viewTitle;
        // Whether the Deck popup should expose freeform library search/group/sort controls.
        // Bounded resolution cohorts such as manifest dread set this false.
        bool showViewControls = true;
        // For Deck / Revealed picks: oracle card names parallel to serverCardIdToOid keys,
        // used to populate the deck zone view prompt and the revealed-cards popup.
        QStringList candidateNames;
        /// Source-zone labels parallel to candidateNames for unified private search cohorts.
        QStringList candidateAnnotations;
        /// Complete proposed token characteristics, parallel to the private popup candidates.
        QVector<ruled::v1::TokenIdentity> candidateTokenIdentities;
        // True when the popup is also owned by the separate table-visible public-reveal state.
        // Pending-choice teardown must not close that shared window optimistically on submit;
        // the next authoritative batch retires it for every participant together.
        bool publicReveal = false;

        // --- ResolutionPayment payload -----------------------------------------------
        int genericManaCost = 0;
        bool waterbend = false;
        quint32 paymentSourceOid = 0;
        bool paymentCurrentlyLegal = false;
        QString manaCost;
        /// Variable Join Forces-style payment; zero is legal and the player explicitly confirms.
        bool variableManaContribution = false;
        /// "You may pay {X}": the variable payment can also be refused, unlike a payment of zero.
        bool variableManaMayDecline = false;

        // --- Labeled prompt options ---------------------------------------------------
        QVector<RuledChoiceOption> choiceOptions;
        int selectedTriggerMode = -1;
        /// The engine's bounds for a modal trigger's modes (CR 603.3c). "Choose up to X" offers a
        /// Done option; the choice is sent as a whole once it is finished.
        int triggerMinModes = 1;
        int triggerMaxModes = 1;
        /// The modes as offered, before those already picked are left out of `choiceOptions`.
        QVector<RuledChoiceOption> triggerModeOffer;
        QVector<ruled::v1::SelectedSpellMode> pickedTriggerModes;
        /// Root TriggerNeedsTarget candidates for a non-modal trigger. LegalActions does not own
        /// a resolving trigger's one-shot target set, so the dispatcher restores this after the
        /// batch's ordinary ability-target table is applied.
        RuledSpellTargetData triggerTargets;
        /// Trigger targets staged in authored group order. They remain until an authoritative
        /// follow-up retires the prompt, including when the submitted command is rejected.
        QVector<QVector<ruled::v1::TargetRef>> selectedTriggerTargetsByGroup;
        int activeTriggerTargetGroupPosition = 0;

        // --- TriggerOrder payload -----------------------------------------------------
        /// The still-unplaced triggers, in the engine's APNAP order as offered. Re-sent (shorter)
        /// after every pick, so this is always the remaining set.
        QVector<RuledTriggerOrderCandidate> orderCandidates;
        /// Synthetic card id used by the ordering popup -> that candidate's trigger oid. The popup
        /// is built on the ZoneViewWidget scaffold, whose cards are identified by an int id, so the
        /// candidates are given index ids and mapped back here.
        QHash<int, quint32> orderCardIdToOid;
        QVector<ruled::v1::ReplacementEffectOption> replacementOptions;
        bool replacementSubmitting = false;
        /// CopyTarget's empty single-occurrence answer preserves the original target receipt. Empty
        /// when the choice is mandatory (changing a target, CR 115.7a).
        QString emptyChoiceActionLabel;
    };

    /// Engine-authoritative targeting data, refreshed from LegalActions each RuledEventBatch.
    /// Replaces all Oracle/card-name-based target filtering in the client.
    using SpellTargetData = RuledSpellTargetData;

    explicit RuledClientState(RuledClientHost *host, QObject *parent = nullptr);

    /// A picker snapshot token, not a game identity. Stale UI and acknowledgements cannot act
    /// on a later choice even when it reuses the same synthetic tile indices.
    quint64 pendingChoiceRevision = 0;
    bool hasPendingReplacementEffect() const
    {
        return hasPendingChoiceOfKind(ChoiceKind::ReplacementEffect);
    }
    void submitReplacementEffect(int tileIndex, quint64 choiceRevision);
    void submitAbilityActivationPromptChoice(int option, quint64 transaction, quint64 revision);
    bool stageAbilityActivationTarget(ruled::v1::TargetRefKind kind, quint32 oid);
    void reconcileAbilityActivationTargets();
    static constexpr int ActivationConfirmTargets = -1;
    static constexpr int ActivationClearTargets = -2;
    struct ReplacementImage
    {
        int tileIndex;
        QString cardName;
        QString annotation;
    };
    QVector<ReplacementImage> replacementEffectImages() const;

    // -----------------------------------------------------------------------------------
    // Local command lifecycle. The board keeps rendering the last settled engine batch while
    // one gameplay command is in flight; this state only gates further gameplay input and owns
    // the delayed prompt indicator.
    // -----------------------------------------------------------------------------------
    [[nodiscard]] bool beginEngineCommand();
    void showEngineCommandIndicator();
    void finishEngineCommand();
    [[nodiscard]] bool isEngineCommandPending() const
    {
        return engineCommandPending;
    }
    [[nodiscard]] bool isEngineCommandIndicatorVisible() const
    {
        return engineCommandIndicatorVisible;
    }

    // -----------------------------------------------------------------------------------
    // Legal actions offered to the local player this batch.
    // -----------------------------------------------------------------------------------
    // One entry per hand-action kind the engine offered this batch; absent kind = nothing legal.
    // Acknowledged seat-private policy and exact engine-authored stack/menu offers.
    ruled::v1::AutomationState automation;
    // Written wholesale by RuledEventDispatcher::applyLegalActions.
    QHash<RuledHandActionKind, RuledHandActionSet> handActions;
    QSet<int> affordableHandSlots;
    QHash<quint32, quint64> affordableObjectGenerations;
    [[nodiscard]] bool isAffordableObjectCurrent(quint32 oid) const;
    [[nodiscard]] bool hasAffordableAction(quint32 oid, quint64 generation) const
    {
        const auto found = affordableObjectGenerations.constFind(oid);
        return found != affordableObjectGenerations.constEnd() && found.value() == generation;
    }
    // Public-zone casts use the engine ObjectId as their index and share the hand cast shape.
    RuledHandActionSet zoneCastActions;
    QHash<quint32, quint32> preparedCopyBySourceOid;
    QHash<quint32, quint64> preparedCopyGenerationBySourceOid;
    QHash<quint32, quint32> preparationCastCopyBySourceOid;
    QHash<quint32, quint64> preparationCastGenerationBySourceOid;
    [[nodiscard]] std::optional<quint32> preparationCastCopy(quint32 sourceOid) const
    {
        if (!preparedCopyBySourceOid.contains(sourceOid) ||
            !preparedCopyGenerationBySourceOid.contains(sourceOid) ||
            !preparationCastCopyBySourceOid.contains(sourceOid) ||
            !preparationCastGenerationBySourceOid.contains(sourceOid) ||
            !battlefieldGenerationByOid.contains(sourceOid)) {
            return std::nullopt;
        }

        const quint32 copy = preparationCastCopyBySourceOid.value(sourceOid);
        const quint64 copyGeneration = preparedCopyGenerationBySourceOid.value(sourceOid);
        const quint64 sourceGeneration = preparationCastGenerationBySourceOid.value(sourceOid);
        if (copy == 0 || preparedCopyBySourceOid.value(sourceOid) != copy ||
            battlefieldGenerationByOid.value(sourceOid) != sourceGeneration ||
            !isZoneActionLegal(copy, RuledCastSource::Exile)) {
            return std::nullopt;
        }

        const auto options = zoneCastActions.faceOptionsByIndex.value(static_cast<int>(copy));
        const bool hasCurrentCopyGenerationOffer =
            std::any_of(options.cbegin(), options.cend(), [copyGeneration](const RuledFaceOption &option) {
                return option.zoneChangeGeneration == copyGeneration;
            });
        return hasCurrentCopyGenerationOffer ? std::optional<quint32>{copy} : std::nullopt;
    }
    QHash<int, RuledCastSource> zoneCastSourceByOid;
    QMap<RuledCastActionKey, QString> zoneCastCostsByCastKey;
    QHash<quint32, QVector<RuledFaceOption>> zoneLandFacesByOid;
    QHash<quint32, RuledCastSource> zoneLandSourceByOid;
    QHash<quint64, RuledExilePlayPermissionGroup> exilePlayPermissionGroups;
    /// Current top card of this player's own library, only when the engine grants private access.
    std::optional<RuledPrivateLibraryTop> privateLibraryTop;
    /// Caster-private engine-owned CR 601 transaction. Presence, identity, and locked cost come
    /// only from the latest authoritative LegalActions entry.
    std::optional<ruled::v1::PendingSpellCast> pendingSpellCast;
    /// Payer-private CR 508 attack declaration transaction from the latest LegalActions entry.
    std::optional<ruled::v1::PendingAttackDeclaration> pendingAttackDeclaration;
    /// Public activation announcement and only this seat's engine-authored choice/payment offers.
    std::optional<ruled::v1::PendingAbilityActivation> pendingAbilityActivation;
    // A local draft is bound to the exact private engine offer, never carried across revisions.
    quint64 activationTargetTransaction = 0;
    quint64 activationTargetRevision = 0;
    QVector<ruled::v1::AbilityActivationTarget> activationTargetSelection;
    [[nodiscard]] bool hasPendingSpellCast() const
    {
        return pendingSpellCast.has_value();
    }
    QSet<int> cleanupDiscardSelectedIndices;
    QList<int> openingBottomSelectedIndices;
    QVector<int> openingPickSeatIds;
    RuledOpeningUiKind openingUiKind = RuledOpeningUiKind::None;
    /// Public engine-choice marker on non-deciding clients. It suppresses stale priority
    /// controls while the engine is parked without exposing private candidates or prompt details.
    int choiceWaitingPlayerId = -1;
    /// Final engine snapshot for the most recent authoritative gameplay batch. Only the local
    /// decider receives a nonzero ID; observers use the public active/decider pair for waiting.
    bool resolutionPromptSnapshotValid = false;
    bool resolutionPromptActive = false;
    int resolutionPromptDeciderPlayerId = -1;
    quint64 resolutionPromptId = 0;
    std::string resolutionPromptSemantics;
    int openingMulliganCount = 0;
    int openingKeepHandSize = 0;
    int openingRedrawHandSize = 0;
    int openingBottomRemaining = 0;
    bool openingCanKeep = false;
    bool openingCanRedraw = false;
    /// CR 103.6a: hand slot -> exact source of each offered "begin the game on the
    /// battlefield" action, and the slots whose action also exiles another hand card.
    QMap<int, ruled::v1::CostObjectRef> openingEntryCards;
    QSet<int> openingEntryExilesCard;
    QMap<int, ruled::v1::CostObjectRef> openingExileCards;
    int openingEntrySelected = -1;
    int openingExileSelected = -1;
    bool openingCanFinishHandActions = false;
    bool openingHandSubmitted = false;
    quint64 openingHandOfferEpoch = 0;
    ruled::v1::PhaseId lastEnginePhaseId = ruled::v1::PHASE_ID_UNSPECIFIED;

    // -----------------------------------------------------------------------------------
    // Identity maps (see the identity glossary in docs/ARCHITECTURE.md).
    // -----------------------------------------------------------------------------------
    // (owner player id, Server_Card.id) -> engine ObjectId, refreshed from
    // BattlefieldObjectMap events injected by the server.
    QHash<quint64, quint32> ownerCardIdToEngineOid;
    QHash<quint32, int> engineOidToCardId;
    // Engine ObjectId -> owning player id, derived from BattlefieldObjectMap entries.
    QHash<quint32, int> engineOidOwner;
    // Engine ObjectId -> summoning sickness state from BattlefieldObjectMap entries.
    QHash<quint32, bool> engineOidSummoningSick;
    // Engine ObjectId -> haste keyword (CR 702.10) from BattlefieldObjectMap entries.
    QHash<quint32, bool> engineOidHaste;
    // Engine ObjectId -> trample keyword (CR 702.19) from BattlefieldObjectMap entries.
    QHash<quint32, bool> engineOidTrample;
    // Engine ObjectId -> creature-ness from BattlefieldObjectMap entries. Engine-authoritative
    // (tricerules registry), so engine tokens with no Oracle entry are still combat-eligible.
    QHash<quint32, bool> engineOidCreature;
    // Public CR 702.26 status from the latest complete BattlefieldObjectMap replacement.
    QHash<quint32, bool> engineOidPhasedOut;
    // Current viewer-private face-down display identity keyed by physical zone player and
    // Server_Card.id. The CardItem remains face down; hover/menu consumers consult this map.
    QHash<quint64, QString> privateFaceDownNameByOwnedCard;
    QHash<quint32, quint64> privateFaceDownGenerationByOid;
    QHash<quint32, QVector<RuledPermanentAction>> permanentActionsByOid;
    QHash<int, quint32> handAbilityOidBySlot;
    QHash<quint32, ruled::v1::AbilitySourceZone> zoneAbilitySourceByOid;
    QHash<quint32, quint64> abilitySourceGenerationByOid;
    QHash<quint32, QSet<int>> zoneAbilityIndicesByOid;
    QHash<quint32, quint64> battlefieldGenerationByOid;
    // Public, read-only selection markers for an ordered multi-player sacrifice choice.
    // The zone generation prevents an old marker from attaching to a later incarnation.
    QHash<quint32, QPair<int, quint64>> acceptedSacrificeSelectionByOid;
    quint32 acceptedSacrificeSelectionSourceOid = 0;
    // Servatrice HandSlotMap: (owner player id, Server_Card.id) -> engine hand index for ruled commands.
    QHash<quint64, int> ownedCardToEngineHandSlot;
    // Servatrice GraveyardObjectMap: (owner player id, Server_Card.id) -> engine OID for graveyard
    // cards. Keyed by owner, not by card id alone: `Server_Card.id` is only unique within its
    // owner's zones, so two players' graveyards can hold the same id. That never mattered while
    // the only graveyard-targeting cards read "your graveyard"; Reanimate reads *a* graveyard.
    QHash<quint64, quint32> ownedGraveyardCardToEngineOid;
    // Reverse indexes of the same map: engine OID -> whose graveyard it is in, and -> the physical
    // card there. The first lets a pending cast work out which player's graveyard view to open;
    // the second lets a targeting arrow find the CardItem to point at.
    QHash<quint32, int> graveyardOidToPlayerId;
    QHash<quint32, int> graveyardOidToServerCardId;
    QHash<quint64, quint32> ownedExileCardToEngineOid;
    QHash<quint64, quint32> ownedCommandCardToEngineOid;
    QHash<quint32, int> commandOidToPlayerId;
    QHash<quint32, int> commandOidToServerCardId;
    QHash<quint32, int> exileOidToPlayerId;
    QHash<quint32, int> exileOidToServerCardId;
    // Key = (engine hand slot << 8 | face index); see spellTargetKey(). One entry per castable
    // face of a hand card that needs a target (single-face cards use face 0).
    QHash<int, SpellTargetData> validTargetsByHandSlot;
    // Key = (public-zone engine ObjectId << 8 | face index), for Flashback/Adventure casts.
    QHash<quint64, SpellTargetData> validTargetsByZoneObject;
    // Key = (permanentOid << 32 | abilityIndex). Presence means the ability needs a target.
    QHash<quint64, SpellTargetData> validTargetsByAbility;
    // Key = (permanentOid << 32 | abilityIndex); the recipient-private mode offer and each
    // mode's target groups are rebuilt from LegalActions for this ability.
    QHash<quint64, RuledActivatedAbilityModeOffer> activatedAbilityModesByAbility;
    QHash<quint64, RuledCostData> abilityCostData;
    // Engine ObjectId -> marked damage currently shown in ruled ZoneView.
    QHash<quint32, int> engineOidMarkedDamage;
    // From ZoneViewSync BattlefieldObject power / toughness (ruled creatures).
    QHash<quint32, int> engineOidBattlefieldPower;
    QHash<quint32, int> engineOidBattlefieldToughness;
    QHash<quint32, int> engineOidLoyalty;
    QHash<quint32, int> engineOidDefense;
    QHash<quint32, int> engineOidBattleProtector;

    // -----------------------------------------------------------------------------------
    // Combat.
    // -----------------------------------------------------------------------------------
    // Latest combat phase derived from PhaseChanged events.
    RuledCombatPhase currentCombatPhase = RuledCombatPhase::None;
    // Active player as last reported by PhaseChanged (used to compute attacker/defender role).
    int currentActivePlayerId = -1;
    // The engine's current priority holder; during blocker declarations this is the seat whose
    // declaration is due, including a defender with no legal blocker pairs.
    int currentPriorityPlayerId = -1;
    // Active player's local pending attacker selection (engine ObjectIds).
    QSet<quint32> pendingAttackerOids;
    // One engine-published defender edge for each fully staged attacker. An attacker can remain in
    // pendingAttackerOids without an entry while the UI waits for a multi-candidate destination.
    QHash<quint32, ruled::v1::AttackAssignment> pendingAttackAssignments;
    // Engine-confirmed attackers from AttackersDeclared (defender uses these to choose blocks).
    QSet<quint32> currentAttackerOids;
    QHash<quint32, ruled::v1::AttackAssignment> currentAttackAssignments;
    // Opponent's in-progress attacker picks from AttackersPreview (Servatrice).
    QSet<quint32> remoteAttackerPreviewOids;
    QHash<quint32, ruled::v1::AttackAssignment> remoteAttackPreviewAssignments;
    // Exact defender candidates keyed by attacker OID, rebuilt from each LegalActions snapshot.
    QHash<quint32, QVector<ruled::v1::AttackAssignment>> legalAttackAssignmentsByAttacker;
    quint32 attackerAwaitingDefenderOid = 0;
    // CR 702.22c: selectable attackers with banding, and the number of the band being put together
    // by clicks (0 when none is). Membership itself lives in AttackAssignment.band.
    QSet<quint32> bandingAttackerOids;
    quint32 bandBeingFormed = 0;
    // Defender's local pending block pairs: blockerOid -> attackerOid.
    QHash<quint32, quint32> pendingBlocks;
    // Confirmed blocks, blockerOid -> each attackerOid it blocks, to keep combat arrows visible
    // after submit until combat ends (or permanents leave battlefield). A creature that blocks one
    // member of a band blocks them all (CR 702.22h).
    QMultiHash<quint32, quint32> committedBlocks;
    // Opponent's in-progress pairs from BlockersPreview (Servatrice); cleared on declare / phase reset.
    QHash<quint32, quint32> remoteBlockPreviewPairs;
    // Engine-authored requirement pool, achievable minimum and declaration caps (CR 508.1c-d).
    QSet<quint32> attackRequirementOids;
    quint32 minimumAttackRequirementCount = 0;
    QVector<ruled::v1::AttackDeclarationLimit> attackDeclarationLimits;
    // CR 509.1c: engine-reported creatures the local defending player MUST declare as blockers this
    // combat (LegalActions.required_blocker_ids). Confirm-blockers is disabled until all are staged.
    QSet<quint32> requiredBlockerOids;
    // Engine-authoritative creatures that may be staged in the current declaration.
    QSet<quint32> selectableAttackerOids;
    // Exact blocker -> attacker relation for the open declare-blockers step. A blocker is
    // selectable iff it has at least one entry; pairing is allowed only along an exact edge.
    QHash<quint32, QSet<quint32>> legalBlockAttackerOidsByBlocker;
    // Defender's currently selected blockers waiting to be paired to an attacker.
    QSet<quint32> stagedBlockerOids;
    // Local UI guard flags: once we submit declarations for the current declare step,
    // keep declaration controls hidden until the next combat step resets them.
    bool attackersSubmittedThisStep = false;
    bool blockersSubmittedThisStep = false;
    // Combat damage the engine asks this player to divide now (LegalActions.combat_damage_offers),
    // which creature is being worked on, and the unsent split among its recipients.
    QVector<ruled::v1::CombatDamageOffer> combatDamageOffers;
    quint32 currentCombatDamageSource = 0;
    QHash<quint32, quint32> pendingCombatDamageByRecipient;

    // -----------------------------------------------------------------------------------
    // Stack.
    // -----------------------------------------------------------------------------------
    // Rule-engine stack object ids in push order: front = most recently pushed = resolves first (LIFO).
    QList<quint32> stackOidOrder;
    /// Public prototype choice for live stack objects, refreshed by StackPushed/StackResolved.
    QSet<quint32> prototypedStackOids;
    /// Public prototype choice for battlefield permanents, replaced with each full battlefield view.
    QSet<quint32> prototypedBattlefieldOids;
    /// Oids offered by the most recent CR 603.3b ordering prompt. The engine reserves a trigger's
    /// stack oid before the prompt, so seeing one of these arrive in StackPushed is proof the
    /// prompt has been answered — the safety net that closes the window if the answer came from
    /// somewhere other than this client's Confirm button (a reconnect, or a resynced batch).
    QSet<quint32> triggerOrderCandidateOids;
    // CR 510.4: true while the engine reports a pending first-strike damage substep — i.e.
    // any attacker or blocker has First Strike / Double Strike and the substep hasn't resolved.
    // Sourced from `RuledPerPlayerView.first_strike_step_pending` on each zone-view sync.
    bool firstStrikeStepPending = false;
    // Stack spell engine ObjectId -> target object ids (or PlayerId for player-targeted damage).
    QHash<quint32, QVector<quint32>> stackTargetsByStackOid;
    // Preserve occurrences: copied targets may share an ObjectId across different generations.
    QHash<quint32, QVector<ruled::v1::TargetRef>> stackTargetReceiptsByStackOid;
    QHash<quint32, quint32> stackCopySourceByStackOid;
    /// Where a target sat when it was targeted (CR 608.2b). Latched the first time a targeting
    /// arrow resolves and never revised, because an object that changes zones becomes a new object
    /// and is no longer the thing that was targeted: an arrow must vanish when its target dies, not
    /// follow the card into the graveyard. Only a target chosen *in* a graveyard (Reanimate) points
    /// there. Key is `(stack oid, target oid)` — see `stackTargetKey`.
    QHash<quint64, RuledTargetItemKind> stackTargetKindByStackAndTargetOid;
    /// Composite key for `stackTargetKindByStackAndTargetOid`; the same target oid can be aimed at
    /// by two different stack objects.
    static constexpr quint64 stackTargetKey(quint32 stackOid, quint32 targetOid)
    {
        return (static_cast<quint64>(stackOid) << 32) | targetOid;
    }
    /// The latched kind for one target, or `Unknown` if it has never been classified.
    [[nodiscard]] RuledTargetItemKind latchedTargetKind(quint32 stackOid, quint32 targetOid) const
    {
        return stackTargetKindByStackAndTargetOid.value(stackTargetKey(stackOid, targetOid),
                                                        RuledTargetItemKind::Unknown);
    }
    /// Record where a target lived when its arrow was first drawn. Write-once until the
    /// object's targets change (CR 115.7, `StackTargetsChanged`): a second call is ignored, which is the invariant that keeps an arrow from following a dead permanent into the
    /// graveyard. `Unknown` is never stored, so a target whose CardItem does not exist yet stays
    /// unlatched and can be classified by a later sync.
    void latchTargetKind(quint32 stackOid, quint32 targetOid, RuledTargetItemKind kind)
    {
        if (kind == RuledTargetItemKind::Unknown) {
            return;
        }
        const quint64 key = stackTargetKey(stackOid, targetOid);
        if (!stackTargetKindByStackAndTargetOid.contains(key)) {
            stackTargetKindByStackAndTargetOid.insert(key, kind);
        }
    }
    // Stack ability engine ObjectId -> ability annotation text (empty string for spells).
    QHash<quint32, QString> stackAnnotationByOid;
    // Stack ability OID -> source OID while the captured occurrence is still on the battlefield.
    QHash<quint32, quint32> stackSourceOidByStackOid;
    // Engine-published source occurrence and generation, retained for diagnostics and validation.
    QHash<quint32, quint32> stackSourceCapturedOidByStackOid;
    QHash<quint32, quint64> stackSourceGenerationByStackOid;
    // Virtual engine ObjectId -> fake server card ID used for the synthetic card's OID mapping.
    // Re-registered after every BattlefieldObjectMap clear so the italic annotation stays visible.
    QHash<quint32, int> syntheticAbilityFakeIds;
    // Virtual engine ObjectId -> shared stack zone player ID, for OID-map registration and removal.
    QHash<quint32, int> syntheticAbilityControllerPid;

    // -----------------------------------------------------------------------------------
    // Engine-published abilities from battlefield snapshots and local zone-action offers.
    // -----------------------------------------------------------------------------------
    QHash<quint32, RuledAbilityEntries> activatedAbilitiesByOid;
    /// Exact CR 106.6 groups the engine permits for one activated ability, keyed by
    /// `(source oid << 32 | ability index)`.
    QHash<quint64, QSet<quint32>> eligibleRestrictedManaByAbility;
    QSet<quint64> waterbendAbilities;

    /// Public absolute snapshots for every seat. UI groups are ordered by `groupId` and render
    /// as adjacent columns beside the ordinary mana-counter column.
    QHash<int, QVector<RuledRestrictedManaGroup>> restrictedManaByPlayer;

    // -----------------------------------------------------------------------------------
    // Pending player choices.
    // -----------------------------------------------------------------------------------
    /// The single choice the engine is waiting on us for; nullopt when it is waiting on nobody
    /// (or on another seat). Written only through setPendingChoice / clearPendingChoice*.
    std::optional<RuledPendingChoice> pendingChoice;

    RuledRevealState reveals{this};

    // Last TriggerNeedsTarget seen, recorded on *every* client — not just the ability's
    // controller. This is stack bookkeeping, not a choice: it is what lets the synthetic stack
    // card for the ability be created under the right seat and its targeting arrow start from
    // the source permanent, on clients that never get a say in the target.
    quint32 lastTriggerSourceOid = 0;
    quint32 lastTriggerAbilityIndex = 0;
    int lastTriggerControllerPlayerId = -1;

    // -----------------------------------------------------------------------------------
    // Key helpers.
    // -----------------------------------------------------------------------------------
    [[nodiscard]] static quint64 makeOwnedCardKey(int ownerPlayerId, int cardId)
    {
        return (static_cast<quint64>(static_cast<quint32>(ownerPlayerId)) << 32) |
               static_cast<quint64>(static_cast<quint32>(cardId));
    }
    /// Spell targeting key: (handSlot << 8 | faceIndex) so a multi-face card's halves (split /
    /// MDFC) each carry their own legal targets; single-face cards use faceIndex 0.
    [[nodiscard]] static int spellTargetKey(int handSlot, int faceIndex)
    {
        return (handSlot << 8) | (faceIndex & 0xff);
    }
    [[nodiscard]] static quint64 zoneSpellTargetKey(quint32 objectId, int faceIndex)
    {
        return (static_cast<quint64>(objectId) << 8) | static_cast<quint64>(faceIndex & 0xff);
    }
    [[nodiscard]] static RuledCastActionKey handCastActionKey(int slot,
                                                               int faceIndex,
                                                               ruled::v1::CastMethod method,
                                                               bool prototyped = false)
    {
        return {slot, faceIndex, RuledCastSource::Hand, method, 0, prototyped};
    }
    [[nodiscard]] static RuledCastActionKey zoneCastActionKey(int objectId,
                                                              int faceIndex,
                                                              RuledCastSource source,
                                                              ruled::v1::CastMethod method,
                                                              quint64 castingPermissionId = 0,
                                                              bool prototyped = false)
    {
        return {objectId, faceIndex, source, method, castingPermissionId, prototyped};
    }
    [[nodiscard]] static quint64 abilityTargetKey(quint32 permanentOid, int abilityIndex)
    {
        return (static_cast<quint64>(permanentOid) << 32) | static_cast<quint64>(abilityIndex);
    }

    // -----------------------------------------------------------------------------------
    // Identity queries.
    // -----------------------------------------------------------------------------------
    /// Last HandSlotMap from the rules engine: (owner, server card id) -> hand index. Used when applying
    /// Event_MoveCard to a private opponent hand whose Cockatrice list order may not match server indices.
    [[nodiscard]] int engineHandSlotForServerCard(int ownerPlayerId, int serverCardId) const
    {
        return ownedCardToEngineHandSlot.value(makeOwnedCardKey(ownerPlayerId, serverCardId), -1);
    }
    /// Resolve a physical hand card only when the latest authoritative map binds it to a slot
    /// offered for this action. A missing binding is not recoverable from visual hand order:
    /// game-state and ruled-payload updates can briefly expose different generations.
    [[nodiscard]] int legalHandSlotForServerCard(RuledHandActionKind kind, int ownerPlayerId, int serverCardId) const
    {
        const int handSlot = engineHandSlotForServerCard(ownerPlayerId, serverCardId);
        return handSlot >= 0 && isHandActionLegal(kind, handSlot) ? handSlot : -1;
    }
    [[nodiscard]] quint32 engineOidForCardId(int ownerPlayerId, int cardId) const
    {
        return ownerCardIdToEngineOid.value(
            makeOwnedCardKey(ownerPlayerId, cardId),
            ownedCommandCardToEngineOid.value(makeOwnedCardKey(ownerPlayerId, cardId), 0));
    }
    /// A physical card may already be parked in Cockatrice's canonical stack zone while the
    /// engine-owned casting transaction is still awaiting payment. It becomes presentable only
    /// after the authoritative StackPushed event publishes that reserved object on the stack.
    [[nodiscard]] bool isPublishedStackCard(int ownerPlayerId, int cardId) const
    {
        const quint32 oid = engineOidForCardId(ownerPlayerId, cardId);
        return oid != 0 && stackOidOrder.contains(oid);
    }
    [[nodiscard]] quint32 zoneAbilityOidForHandSlot(int handSlot) const
    {
        return handAbilityOidBySlot.value(handSlot, 0);
    }
    /// CR 116.2k: the engine object of a hand card that has a published special action (Plot).
    [[nodiscard]] quint32 permanentActionOidForHandSlot(int handSlot) const
    {
        if (handSlot < 0) {
            return 0;
        }
        for (auto it = permanentActionsByOid.cbegin(); it != permanentActionsByOid.cend(); ++it) {
            for (const auto &action : it.value()) {
                if (action.handIndex == static_cast<quint32>(handSlot)) {
                    return it.key();
                }
            }
        }
        return 0;
    }
    [[nodiscard]] ruled::v1::AbilitySourceZone abilitySourceZone(quint32 oid) const
    {
        return zoneAbilitySourceByOid.value(oid, ruled::v1::ABILITY_SOURCE_ZONE_BATTLEFIELD);
    }
    [[nodiscard]] quint64 abilitySourceGeneration(quint32 oid) const
    {
        return abilitySourceGenerationByOid.value(oid, battlefieldGenerationByOid.value(oid, 0));
    }
    struct TargetZoneOwners
    {
        QSet<int> graveyards;
        QSet<int> exiles;
    };
    [[nodiscard]] TargetZoneOwners pendingTargetZoneOwners(const QSet<quint32> &localTargetOids = {}) const;

    /// Engine OID for a graveyard card, given the player whose graveyard it is in and its
    /// `Server_Card.id`, or 0 if not found. The owner is required: card ids are unique only
    /// within one player's zones, so an id-only lookup can return the wrong player's card once a
    /// spell can target any graveyard (Reanimate).
    [[nodiscard]] quint32 graveyardEngineOidForOwnedCard(int ownerPlayerId, int serverCardId) const
    {
        return ownedGraveyardCardToEngineOid.value(makeOwnedCardKey(ownerPlayerId, serverCardId), 0);
    }
    [[nodiscard]] quint32 exileEngineOidForOwnedCard(int ownerPlayerId, int serverCardId) const
    {
        return ownedExileCardToEngineOid.value(makeOwnedCardKey(ownerPlayerId, serverCardId), 0);
    }
    [[nodiscard]] int cardIdForEngineOid(quint32 engineOid) const
    {
        return engineOidToCardId.value(engineOid, commandOidToServerCardId.value(engineOid, -1));
    }
    [[nodiscard]] int playerIdForEngineOid(quint32 engineOid) const
    {
        return engineOidOwner.value(engineOid, commandOidToPlayerId.value(engineOid, -1));
    }
    [[nodiscard]] bool isEngineOidSummoningSick(quint32 engineOid) const
    {
        return engineOidSummoningSick.value(engineOid, false);
    }
    [[nodiscard]] bool isEngineOidHaste(quint32 engineOid) const
    {
        return engineOidHaste.value(engineOid, false);
    }
    [[nodiscard]] bool isEngineOidTrample(quint32 engineOid) const
    {
        return engineOidTrample.value(engineOid, false);
    }
    /// Engine-authoritative creature-ness (from the tricerules registry). Used for combat
    /// eligibility instead of the Oracle display DB, which has no entry for engine tokens.
    [[nodiscard]] bool isEngineOidCreature(quint32 engineOid) const
    {
        return engineOidCreature.value(engineOid, false);
    }
    [[nodiscard]] bool isEngineOidPhasedOut(quint32 engineOid) const
    {
        return engineOidPhasedOut.value(engineOid, false);
    }
    [[nodiscard]] int markedDamageForEngineOid(quint32 engineOid) const
    {
        return engineOidMarkedDamage.value(engineOid, 0);
    }
    [[nodiscard]] int acceptedSacrificeChooserForEngineOid(quint32 engineOid) const
    {
        const auto selection = acceptedSacrificeSelectionByOid.constFind(engineOid);
        if (selection == acceptedSacrificeSelectionByOid.cend() ||
            battlefieldGenerationByOid.value(engineOid, std::numeric_limits<quint64>::max()) != selection->second) {
            return -1;
        }
        return selection->first;
    }

    // -----------------------------------------------------------------------------------
    // Legal hand-action queries. One family for every kind — see RuledHandActionKind.
    // -----------------------------------------------------------------------------------
    /// The engine's offer for `kind`; an empty set when the engine offered nothing.
    [[nodiscard]] const RuledHandActionSet &handActionSet(RuledHandActionKind kind) const;
    [[nodiscard]] bool isHandActionLegal(RuledHandActionKind kind, int handIndex) const;
    /// Every legal slot for `kind`, ascending.
    [[nodiscard]] QList<int> handActionLegalIndicesSorted(RuledHandActionKind kind) const;
    /// Legal slots holding `cardName`, ascending.
    [[nodiscard]] QList<int> handActionIndicesForCardName(RuledHandActionKind kind, const QString &cardName) const;
    /// Candidate slots for resolving a clicked CardItem. Cleanup and opening-bottom operate on
    /// every offered hand slot, so their identity comes from the hand-slot map rather than display
    /// names; land and cast actions still narrow by the offered face name.
    [[nodiscard]] QList<int> handActionClickCandidates(RuledHandActionKind kind, const QString &cardName) const;
    /// `preferredHandIndex` when it is one of the slots holding `cardName`, else the lowest such
    /// slot, else -1.
    [[nodiscard]] int
    handActionIndexForCard(RuledHandActionKind kind, const QString &cardName, int preferredHandIndex) const;
    /// CR 712: every playable face the engine offers for a given hand slot, sorted by face index.
    /// Size > 1 means a multi-face card whose side the player must choose.
    [[nodiscard]] QVector<RuledFaceOption> handActionFaceOptions(RuledHandActionKind kind, int handIndex) const;
    struct SpecialCastSource
    {
        RuledCastSource source;
        int sourceIndex; // Hand slot for Hand; engine ObjectId for public zones.
    };
    [[nodiscard]] std::optional<SpecialCastSource> specialCastSourceForObject(quint32 oid) const;
    [[nodiscard]] quint32 specialCastObjectForSource(int sourceIndex, RuledCastSource source) const;
    /// True when this exact castable face needs a cast-time target (CastSpell).
    [[nodiscard]] bool handActionNeedsTarget(RuledHandActionKind kind, int handIndex, int faceIndex = 0) const;
    [[nodiscard]] bool isHandCastActionLegal(int slot,
                                             int faceIndex,
                                             ruled::v1::CastMethod method,
                                             bool prototyped = false,
                                             std::optional<RuledAlternativeCostSource> alternativeCostSource = std::nullopt) const
    {
        const auto options = handActionFaceOptions(ruled::v1::HAND_ACTION_CAST_SPELL, slot);
        return std::any_of(options.cbegin(), options.cend(), [=](const RuledFaceOption &option) {
            return option.faceIndex == faceIndex && option.castMethod == method && option.prototyped == prototyped &&
                   option.alternativeCostSource == alternativeCostSource;
        });
    }
    [[nodiscard]] QVector<RuledFaceOption> zoneActionFaceOptions(quint32 objectId, RuledCastSource source) const
    {
        if (zoneCastSourceByOid.value(static_cast<int>(objectId), RuledCastSource::Hand) != source) {
            return {};
        }
        QVector<RuledFaceOption> options = zoneCastActions.faceOptionsByIndex.value(static_cast<int>(objectId));
        std::sort(options.begin(), options.end(), [](const RuledFaceOption &a, const RuledFaceOption &b) {
            return std::tie(a.faceIndex, a.castMethod, a.castingPermissionId, a.prototyped, a.alternativeCostSource) <
                   std::tie(b.faceIndex, b.castMethod, b.castingPermissionId, b.prototyped, b.alternativeCostSource);
        });
        return options;
    }
    [[nodiscard]] bool isZoneActionLegal(quint32 objectId, RuledCastSource source) const
    {
        return zoneCastActions.handIndices.contains(static_cast<int>(objectId)) &&
               zoneCastSourceByOid.value(static_cast<int>(objectId), RuledCastSource::Hand) == source;
    }
    [[nodiscard]] bool zoneActionNeedsTarget(const RuledCastActionKey &key) const
    {
        return zoneCastActions.needsTargetZoneCastKeys.contains(key);
    }
    [[nodiscard]] QString zoneActionCost(quint32 objectId,
                                         int faceIndex,
                                         RuledCastSource source,
                                         ruled::v1::CastMethod method = ruled::v1::CAST_METHOD_NORMAL,
                                         quint64 castingPermissionId = 0,
                                         bool prototyped = false) const
    {
        return zoneCastCostsByCastKey.value(
            zoneCastActionKey(static_cast<int>(objectId), faceIndex, source, method, castingPermissionId, prototyped));
    }
    [[nodiscard]] RuledCastSource zoneActionSource(quint32 objectId) const
    {
        return zoneCastSourceByOid.value(static_cast<int>(objectId), RuledCastSource::Hand);
    }
    void clearHandActions();
    [[nodiscard]] bool localPlayerMustCleanupDiscard() const;
    [[nodiscard]] int cleanupDiscardRequiredCount() const;
    [[nodiscard]] int cleanupDiscardSelectedCount() const;
    [[nodiscard]] bool isCleanupDiscardHandIndexSelected(int handIndex) const;
    [[nodiscard]] QList<int> cleanupDiscardSelectedIndicesSorted() const;
    void toggleCleanupDiscardHandIndex(int ruledHandIndex);
    void clearCleanupDiscardSelection(bool emitUiChange = true);
    void pruneCleanupDiscardSelectionAndEmitUi();

    // -----------------------------------------------------------------------------------
    // Spell / ability targeting queries.
    // -----------------------------------------------------------------------------------
    [[nodiscard]] SpellTargetData
    spellTargetData(int slot, int faceIndex, RuledCastSource source = RuledCastSource::Hand) const
    {
        return source == RuledCastSource::Hand
                   ? validTargetsByHandSlot.value(spellTargetKey(slot, faceIndex))
                   : validTargetsByZoneObject.value(zoneSpellTargetKey(static_cast<quint32>(slot), faceIndex));
    }
    [[nodiscard]] RuledCostData spellCostData(int sourceId,
                                              int faceIndex,
                                              RuledCastSource source = RuledCastSource::Hand,
                                              ruled::v1::CastMethod method = ruled::v1::CAST_METHOD_NORMAL,
                                              quint64 castingPermissionId = 0,
                                              bool prototyped = false) const
    {
        const auto &set =
            source == RuledCastSource::Hand ? handActionSet(ruled::v1::HAND_ACTION_CAST_SPELL) : zoneCastActions;
        const auto key = source == RuledCastSource::Hand
                             ? handCastActionKey(sourceId, faceIndex, method, prototyped)
                             : zoneCastActionKey(sourceId, faceIndex, source, method, castingPermissionId, prototyped);
        return set.costDataByCastKey.value(key);
    }
    [[nodiscard]] bool isZoneCastActionLegal(quint32 objectId,
                                             int faceIndex,
                                             RuledCastSource source,
                                             ruled::v1::CastMethod method,
                                             quint64 castingPermissionId = 0,
                                             std::optional<quint64> expectedGeneration = std::nullopt,
                                             bool prototyped = false,
                                             std::optional<RuledAlternativeCostSource> alternativeCostSource = std::nullopt) const
    {
        if (!isZoneActionLegal(objectId, source)) {
            return false;
        }
        const auto options = zoneCastActions.faceOptionsByIndex.value(static_cast<int>(objectId));
        return std::any_of(options.cbegin(), options.cend(), [=](const RuledFaceOption &option) {
            return option.faceIndex == faceIndex && option.castMethod == method &&
                   option.castingPermissionId == castingPermissionId &&
                   option.prototyped == prototyped &&
                   option.alternativeCostSource == alternativeCostSource &&
                   (!expectedGeneration || option.zoneChangeGeneration == *expectedGeneration);
        });
    }
    [[nodiscard]] QSet<quint32>
    eligibleRestrictedManaForCast(int sourceId,
                                  int faceIndex,
                                  RuledCastSource source,
                                  ruled::v1::CastMethod method = ruled::v1::CAST_METHOD_NORMAL,
                                  quint64 castingPermissionId = 0,
                                  bool prototyped = false) const
    {
        const auto &set =
            source == RuledCastSource::Hand ? handActionSet(ruled::v1::HAND_ACTION_CAST_SPELL) : zoneCastActions;
        const auto key = source == RuledCastSource::Hand
                             ? handCastActionKey(sourceId, faceIndex, method, prototyped)
                             : zoneCastActionKey(sourceId, faceIndex, source, method, castingPermissionId, prototyped);
        return set.eligibleRestrictedManaByCastKey.value(key);
    }
    [[nodiscard]] QSet<quint32> eligibleRestrictedManaForAbility(quint32 oid, int abilityIndex) const
    {
        return eligibleRestrictedManaByAbility.value((static_cast<quint64>(oid) << 32) |
                                                     static_cast<quint32>(abilityIndex));
    }
    [[nodiscard]] QVector<RuledRestrictedManaGroup> restrictedManaForPlayer(int playerId) const
    {
        return restrictedManaByPlayer.value(playerId);
    }
    [[nodiscard]] QSet<quint32> eligibleRestrictedManaForPendingCast() const
    {
        QSet<quint32> result;
        if (pendingSpellCast)
            for (const quint32 groupId : pendingSpellCast->eligible_restricted_mana_group_ids())
                result.insert(groupId);
        return result;
    }
    /// Latest engine-published target group for one selected modal mode. The pending-cast UI keeps
    /// a display snapshot, but click legality must always consult this live copy after mana or
    /// other commands cause a fresh LegalActions batch.
    [[nodiscard]] std::optional<SpellTargetData>
    modalSpellTargetData(int slot,
                         int faceIndex,
                         int modeIndex,
                         RuledCastSource source,
                         ruled::v1::CastMethod method = ruled::v1::CAST_METHOD_NORMAL,
                         quint64 castingPermissionId = 0,
                         bool prototyped = false) const
    {
        const auto key = source == RuledCastSource::Hand
                             ? handCastActionKey(slot, faceIndex, method, prototyped)
                             : zoneCastActionKey(slot, faceIndex, source, method, castingPermissionId, prototyped);
        const RuledHandActionSet *set = nullptr;
        if (source == RuledCastSource::Hand) {
            const auto it = handActions.constFind(ruled::v1::HAND_ACTION_CAST_SPELL);
            if (it != handActions.constEnd()) {
                set = &it.value();
            }
        } else {
            set = &zoneCastActions;
        }
        if (!set) {
            return std::nullopt;
        }
        const auto modes = set->modalOptionsByCastKey.value(key);
        const auto mode =
            std::find_if(modes.cbegin(), modes.cend(), [modeIndex](const RuledModalSpellOption &candidate) {
                return candidate.modeIndex == modeIndex && candidate.needsTarget;
            });
        return mode == modes.cend() ? std::nullopt : std::optional<SpellTargetData>(mode->targets);
    }
    [[nodiscard]] bool
    isValidSpellTarget(int handSlot, int faceIndex, quint32 oid, RuledCastSource source = RuledCastSource::Hand) const
    {
        return spellTargetData(handSlot, faceIndex, source).validPermanentIds.contains(oid);
    }
    [[nodiscard]] bool isValidSpellStackTarget(int handSlot,
                                               int faceIndex,
                                               quint32 oid,
                                               RuledCastSource source = RuledCastSource::Hand) const
    {
        return spellTargetData(handSlot, faceIndex, source).validStackIds.contains(oid);
    }
    [[nodiscard]] bool isValidSpellGraveyardTarget(int handSlot,
                                                   int faceIndex,
                                                   quint32 oid,
                                                   RuledCastSource source = RuledCastSource::Hand) const
    {
        return spellTargetData(handSlot, faceIndex, source).validGraveyardIds.contains(oid);
    }
    // DamageTargets: max targets (0 = unlimited), fixed damage total (0 = X-spell), and flag.
    [[nodiscard]] int spellMaxTargets(int handSlot, int faceIndex, RuledCastSource source = RuledCastSource::Hand) const
    {
        return spellTargetData(handSlot, faceIndex, source).maxTargets;
    }
    [[nodiscard]] int
    spellFixedDamage(int handSlot, int faceIndex, RuledCastSource source = RuledCastSource::Hand) const
    {
        return spellTargetData(handSlot, faceIndex, source).fixedDamage;
    }
    [[nodiscard]] bool
    spellIsDamageTargets(int handSlot, int faceIndex, RuledCastSource source = RuledCastSource::Hand) const
    {
        return spellTargetData(handSlot, faceIndex, source).isDamageTargets;
    }
    [[nodiscard]] bool abilityNeedsTarget(quint32 permanentOid, int abilityIndex) const
    {
        return validTargetsByAbility.contains(abilityTargetKey(permanentOid, abilityIndex));
    }
    [[nodiscard]] SpellTargetData abilityTargetData(quint32 permanentOid, int abilityIndex) const
    {
        return validTargetsByAbility.value(abilityTargetKey(permanentOid, abilityIndex));
    }
    [[nodiscard]] bool isValidAbilityTarget(quint32 permanentOid, int abilityIndex, quint32 targetOid) const
    {
        const auto it = validTargetsByAbility.constFind(abilityTargetKey(permanentOid, abilityIndex));
        return it != validTargetsByAbility.constEnd() && it->validPermanentIds.contains(targetOid);
    }
    [[nodiscard]] RuledAbilityEntries activatedAbilitiesForOid(quint32 oid) const
    {
        return activatedAbilitiesByOid.value(oid);
    }
    [[nodiscard]] std::optional<RuledAbilityEntry> activatedAbilityForOid(quint32 oid, int abilityIndex) const
    {
        return activatedAbilitiesByOid.value(oid).value(abilityIndex);
    }
    [[nodiscard]] QList<int> activatedAbilityIndicesForOid(quint32 oid) const
    {
        if (zoneAbilityIndicesByOid.contains(oid)) {
            QList<int> indices = zoneAbilityIndicesByOid.value(oid).values();
            std::sort(indices.begin(), indices.end());
            return indices;
        }
        QList<int> indices;
        const auto abilities = activatedAbilitiesForOid(oid);
        for (int index = 0; index < abilities.size(); ++index) {
            if (abilities.at(index) && !abilities.at(index)->text.isEmpty()) {
                indices.append(index);
            }
        }
        return indices;
    }
    /// Retains Oracle effects while using a proven engine prefix for dynamic activation costs.
    [[nodiscard]] QString activatedAbilityMenuLabel(quint32 oid, int abilityIndex) const
    {
        const auto ability = activatedAbilityForOid(oid, abilityIndex);
        return ability ? ability->menuLabel() : QString{};
    }
    /// Whether the engine will currently accept activating `abilityIndex` on this permanent.
    /// Defaults to true for an ability the engine never described, so an unknown ability is
    /// still offered rather than silently disabled.
    [[nodiscard]] bool abilityActivatable(quint32 oid, int abilityIndex) const
    {
        const auto abilities = activatedAbilitiesForOid(oid);
        const bool hasIndex = abilityIndex >= 0 && abilityIndex < abilities.size();
        const auto ability = hasIndex ? abilities.at(abilityIndex) : std::optional<RuledAbilityEntry>{};
        const bool invalidXMetadata = ability &&
                                      ((ability->loyaltyXChoice && !ability->loyaltyXChoice->isValid()) ||
                                       ability->hasConflictingLoyaltyXCost());
        const bool publicGate = !hasIndex || (ability && ability->activatable && !invalidXMetadata);
        const auto it = abilityCostData.constFind(abilityTargetKey(oid, abilityIndex));
        return publicGate &&
               (it == abilityCostData.constEnd() ||
                (it->nonManaCostsPayable && ruledCounterRemovalGroupChoicesWellFormed(it->choices)));
    }
    [[nodiscard]] QVector<RuledCostChoice> abilityCostChoices(quint32 oid, int abilityIndex) const
    {
        return abilityCostData.value(abilityTargetKey(oid, abilityIndex)).choices;
    }

    // -----------------------------------------------------------------------------------
    // Turn / phase roles.
    // -----------------------------------------------------------------------------------
    [[nodiscard]] RuledCombatPhase getCombatPhase() const
    {
        return currentCombatPhase;
    }
    [[nodiscard]] int getActivePlayerId() const
    {
        return currentActivePlayerId;
    }
    [[nodiscard]] bool localPlayerIsActive() const;
    [[nodiscard]] bool localPlayerIsDefender() const;
    [[nodiscard]] bool isFirstStrikeStepPending() const
    {
        return firstStrikeStepPending;
    }
    [[nodiscard]] bool engineOpeningPhaseActive() const
    {
        return lastEnginePhaseId == ruled::v1::PHASE_ID_OPENING_CHOOSE_FIRST ||
               lastEnginePhaseId == ruled::v1::PHASE_ID_OPENING_MULLIGAN;
    }
    /// CR 510.4: true while the engine has us in the first-strike combat damage substep.
    /// Used to suppress the phase-toolbar auto-advance that would otherwise auto-pass
    /// through this step (since it shares the "Combat Damage" toolbar slot), and to label
    /// the pass-priority button correctly while inside the step.
    [[nodiscard]] bool inFirstStrikeDamageStep() const
    {
        return lastEnginePhaseId == ruled::v1::PHASE_ID_FIRST_STRIKE_DAMAGE;
    }

    // -----------------------------------------------------------------------------------
    // Combat staging (local clicks).
    // -----------------------------------------------------------------------------------
    [[nodiscard]] bool isPendingAttacker(quint32 engineOid) const
    {
        return pendingAttackerOids.contains(engineOid);
    }
    [[nodiscard]] const QSet<quint32> &getPendingAttackerOids() const
    {
        return pendingAttackerOids;
    }
    [[nodiscard]] bool isCurrentAttacker(quint32 engineOid) const
    {
        return currentAttackerOids.contains(engineOid);
    }
    [[nodiscard]] const QSet<quint32> &getCurrentAttackerOids() const
    {
        return currentAttackerOids;
    }
    [[nodiscard]] const QSet<quint32> &getRemoteAttackerPreviewOids() const
    {
        return remoteAttackerPreviewOids;
    }
    [[nodiscard]] const QHash<quint32, ruled::v1::AttackAssignment> &getPendingAttackAssignments() const
    {
        return pendingAttackAssignments;
    }
    [[nodiscard]] const QHash<quint32, ruled::v1::AttackAssignment> &getCurrentAttackAssignments() const
    {
        return currentAttackAssignments;
    }
    [[nodiscard]] const QHash<quint32, ruled::v1::AttackAssignment> &getRemoteAttackPreviewAssignments() const
    {
        return remoteAttackPreviewAssignments;
    }
    [[nodiscard]] bool isChoosingAttackDefender() const
    {
        return attackerAwaitingDefenderOid != 0;
    }
    [[nodiscard]] bool isLegalAttackPlayerDefender(int playerId) const;
    [[nodiscard]] bool isLegalAttackPermanentDefender(quint32 engineOid) const;
    [[nodiscard]] bool hasStagedBlocker() const
    {
        return !stagedBlockerOids.isEmpty();
    }
    [[nodiscard]] bool isStagedBlocker(quint32 oid) const
    {
        return stagedBlockerOids.contains(oid);
    }
    [[nodiscard]] quint32 pendingBlockTargetForBlocker(quint32 blockerOid) const
    {
        return pendingBlocks.value(blockerOid, 0);
    }
    [[nodiscard]] const QHash<quint32, quint32> &getPendingBlocks() const
    {
        return pendingBlocks;
    }
    [[nodiscard]] const QMultiHash<quint32, quint32> &getCommittedBlocks() const
    {
        return committedBlocks;
    }
    [[nodiscard]] const QHash<quint32, quint32> &getRemoteBlockPreviewPairs() const
    {
        return remoteBlockPreviewPairs;
    }
    [[nodiscard]] bool isSelectableAttacker(quint32 oid) const
    {
        return selectableAttackerOids.contains(oid);
    }
    [[nodiscard]] bool isSelectableBlocker(quint32 oid) const
    {
        return legalBlockAttackerOidsByBlocker.contains(oid);
    }
    [[nodiscard]] bool isLegalBlockPair(quint32 blockerOid, quint32 attackerOid) const
    {
        return legalBlockAttackerOidsByBlocker.value(blockerOid).contains(attackerOid);
    }
    /// CR 508.1d / 509.1c: true when the local player's staged combat declaration satisfies every
    /// must-attack / must-block requirement the engine reported for the current step — i.e. the
    /// engine would accept a confirm now. Drives the confirm-attackers / confirm-blockers enabled
    /// state so the UI cannot submit an illegal declaration and softlock. Vacuously true when there
    /// are no requirements (the common case).
    [[nodiscard]] bool combatDeclarationSatisfied() const;
    [[nodiscard]] QString attackDeclarationExplanation(const std::function<QString(int)> &playerName = {}) const;
    [[nodiscard]] bool hasAttackersSubmittedThisStep() const
    {
        return attackersSubmittedThisStep;
    }
    [[nodiscard]] bool hasBlockersSubmittedThisStep() const
    {
        return blockersSubmittedThisStep;
    }
    void togglePendingAttacker(quint32 engineOid);
    bool chooseAttackPlayerDefender(int playerId);
    bool chooseAttackPermanentDefender(quint32 engineOid);
    void submitAttackingTokenDefender(const ruled::v1::CombatDefenderOption &option);
    void clearPendingAttackers();
    /// CR 702.22c: whether two staged attackers, one of them with banding, could form a band.
    [[nodiscard]] bool canFormBand() const;
    [[nodiscard]] bool isFormingBand() const
    {
        return bandBeingFormed != 0;
    }
    /// Put a staged attacker in the band being formed, or take it out. Explains a refusal.
    void toggleBandMember(quint32 engineOid);
    /// Number of the attacking band `engineOid` is in, staged or declared by either side; 0 if none.
    [[nodiscard]] quint32 bandNumberForAttacker(quint32 engineOid) const;
    void toggleStagedBlocker(quint32 blockerOid);
    void clearStagedBlockers();
    void pairStagedBlockerToAttacker(quint32 attackerOid);
    void clearPendingBlocks();

public slots:
    /// Combat declaration submissions (CR 508.1 / 509.1). Wired to the prompt widget's buttons.
    void confirmAttackers();
    /// Start choosing the members of a new band, or finish the one being formed.
    void toggleBandForming();
    /// Complete the local submission rollback after the server acknowledges cancellation.
    void finishAttackDeclarationCancellation(quint64 transactionId);
    void skipAttackers();
    void confirmBlockers();
    void skipBlockers();

public:
    // -----------------------------------------------------------------------------------
    // Combat damage assignment (CR 510.1a-d, 702.19).
    // -----------------------------------------------------------------------------------
    /// True while the engine waits for this player to divide combat damage. That isn't always the
    /// active player (CR 702.22j).
    [[nodiscard]] bool isAssigningCombatDamage() const
    {
        return currentCombatDamageSource != 0;
    }
    [[nodiscard]] quint32 currentCombatDamageSourceOid() const
    {
        return currentCombatDamageSource;
    }
    [[nodiscard]] bool isCombatDamageRecipient(quint32 engineOid) const;
    [[nodiscard]] quint32 assignedCombatDamageFor(quint32 engineOid) const
    {
        return pendingCombatDamageByRecipient.value(engineOid, 0);
    }
    /// ZoneView is stripped on client broadcasts; falls back to the host's CardItem P/T.
    [[nodiscard]] int combatPowerForCreatureOid(quint32 engineOid) const;
    [[nodiscard]] int combatToughnessForCreatureOid(quint32 engineOid) const;
    [[nodiscard]] int loyaltyForPermanentOid(quint32 engineOid) const
    {
        return engineOidLoyalty.value(engineOid, -1);
    }
    [[nodiscard]] int defenseForPermanentOid(quint32 engineOid) const
    {
        return engineOidDefense.value(engineOid, -1);
    }
    [[nodiscard]] int battleProtectorForPermanentOid(quint32 engineOid) const
    {
        return engineOidBattleProtector.value(engineOid, -1);
    }
    /// Replace the engine's offers. A repeated offer keeps the split being edited.
    void applyCombatDamageOffers(const QVector<ruled::v1::CombatDamageOffer> &offers);
    /// Work on another offered creature. Returns false if `engineOid` isn't one.
    bool selectCombatDamageSource(quint32 engineOid);
    void bumpCombatDamage(quint32 recipientOid, int delta);
    [[nodiscard]] QString currentCombatDamageSourceDisplayName() const;
    [[nodiscard]] int currentCombatDamageTotal() const;
    [[nodiscard]] int localCombatDamageAssignedTotal() const;
    /// CR 702.19b: damage left over for the attacked player or permanent, where that is allowed.
    [[nodiscard]] int localCombatDamagePlayerDamage() const;
    [[nodiscard]] bool localCombatDamageAssignmentLegal() const;
    /// Sends AssignCombatDamage for the current creature. No-op when illegal.
    void confirmCombatDamage();

private:
    [[nodiscard]] const ruled::v1::CombatDamageOffer *currentCombatDamageOffer() const;
    /// Lethal damage to each recipient in turn; the rest goes to the defender if it may, else to
    /// the last recipient. Only a starting point: the engine accepts other splits.
    void seedCombatDamage();
    void dissolveLoneBands();

public:
    // -----------------------------------------------------------------------------------
    // Stack queries.
    // -----------------------------------------------------------------------------------
    [[nodiscard]] bool hasStackItems() const
    {
        return !stackOidOrder.isEmpty();
    }
    [[nodiscard]] const QList<quint32> &getStackOidOrder() const
    {
        return stackOidOrder;
    }
    [[nodiscard]] QString stackAnnotation(quint32 oid) const
    {
        return stackAnnotationByOid.value(oid);
    }
    [[nodiscard]] bool isPrototyped(quint32 oid) const
    {
        return prototypedStackOids.contains(oid) || prototypedBattlefieldOids.contains(oid);
    }
    [[nodiscard]] QString battlefieldPowerToughness(quint32 oid) const
    {
        if (!engineOidBattlefieldPower.contains(oid) || !engineOidBattlefieldToughness.contains(oid)) {
            return {};
        }
        return QStringLiteral("%1/%2").arg(engineOidBattlefieldPower.value(oid)).arg(engineOidBattlefieldToughness.value(oid));
    }
    /// Called by the host when it materialises a synthetic stack card, so the OID mapping can be
    /// re-registered after every BattlefieldObjectMap clear.
    void registerSyntheticStackCard(quint32 virtualOid, int fakeCardId, int zonePlayerId);
    void unregisterSyntheticStackCard(quint32 virtualOid, int fakeCardId);

    // -----------------------------------------------------------------------------------
    // Pending choices. One holder, one teardown path; the queries below stay kind-specific
    // because the renderers are (click a permanent vs. click cards in a zone).
    // -----------------------------------------------------------------------------------
    using ChoiceKind = RuledPendingChoice::Kind;

    /// Park `choice`, tearing down whatever was parked before (the engine only ever waits on one).
    void setPendingChoice(RuledPendingChoice choice);
    /// Drop the parked choice unconditionally.
    void clearPendingChoice();
    /// Retire only staging owned by a correlated resolution prompt. Other client-side choice
    /// domains (trigger ordering/targets, opening, combat) keep their existing authority.
    void clearResolutionPromptStaging();
    /// Authoritative withdrawal of this seat's local action authority, including submitted choices.
    void revokeLocalActionAuthority();
    /// Drop the parked choice only if it is of `kind` — used where the engine's follow-up event
    /// answers one specific kind (an ability hitting the stack, a copy being pushed).
    void clearPendingChoiceOfKind(ChoiceKind kind);
    [[nodiscard]] bool hasPendingChoiceOfKind(ChoiceKind kind) const
    {
        return pendingChoice.has_value() && pendingChoice->kind == kind;
    }
    /// Prompt text of the parked choice when it is of `kind`, else empty.
    [[nodiscard]] QString pendingChoicePromptText(ChoiceKind kind) const
    {
        return hasPendingChoiceOfKind(kind) ? pendingChoice->promptText : QString{};
    }
    /// True when `oid` is one of the click-to-select candidates of a parked `kind` choice.
    [[nodiscard]] bool isPendingChoiceCandidate(ChoiceKind kind, quint32 oid) const
    {
        return hasPendingChoiceOfKind(kind) && pendingChoice->candidateOids.contains(oid);
    }
    [[nodiscard]] bool isPendingCopyTargetPlayerCandidate(quint32 playerId) const
    {
        return hasPendingChoiceOfKind(ChoiceKind::CopyTarget) && pendingChoice->candidatePlayerIds.contains(playerId);
    }
    /// True when this permanent is an engine-offered cast-during-resolution candidate. This
    /// describes the parked choice even if its prompt has since gone stale; callers that authorize
    /// an action must also capture and validate the exact active prompt ID.
    [[nodiscard]] bool isPendingSpecialCastCandidate(quint32 oid) const
    {
        return isPendingChoiceCandidate(ChoiceKind::SpecialCast, oid);
    }
    /// Capture the current authoritative prompt ID for an offered special-cast candidate, or zero
    /// when the candidate no longer belongs to the local active prompt.
    [[nodiscard]] quint64 specialCastPromptIdForCandidate(quint32 oid) const
    {
        if (!isPendingSpecialCastCandidate(oid) || !pendingChoice.has_value())
            return 0;
        const quint64 promptId = pendingChoice->resolutionPromptId;
        return isCurrentSpecialCastPrompt(promptId, oid) ? promptId : 0;
    }
    /// Revalidate a prompt ID captured before a modal interaction against the exact current
    /// special-cast candidate.
    [[nodiscard]] bool isCurrentSpecialCastPrompt(quint64 promptId, quint32 oid) const
    {
        return promptId != 0 && isCurrentResolutionPrompt(promptId) && pendingChoice.has_value() &&
               pendingChoice->resolutionPromptId == promptId && isPendingSpecialCastCandidate(oid);
    }
    /// True when the final engine snapshot says this local client currently owns a resolution
    /// prompt, even when no exact local offer was validated for it.
    [[nodiscard]] bool hasActiveLocalResolutionPrompt() const;
    /// True only for the currently active, authoritative local resolution prompt.
    [[nodiscard]] bool isCurrentResolutionPrompt(quint64 promptId) const;
    /// Answer a click-to-select choice with the clicked permanent or player.
    /// For LegendKeep the chosen permanent is the one KEPT (CR 704.5j); the engine sacrifices
    /// the rest. Clears the choice and sends SubmitResolutionChoice.
    void submitPendingChoiceObject(quint32 oid);
    /// Submit a player selected for a copied spell target using the player-id field, not object IDs.
    void submitPendingCopyTargetPlayer(quint32 playerId);
    [[nodiscard]] bool hasPermanentChoiceCohort() const
    {
        return hasPendingChoiceOfKind(ChoiceKind::PermanentChoice) && pendingChoice->max > 1;
    }
    [[nodiscard]] bool isPermanentChoiceObjectSelected(quint32 oid) const
    {
        return hasPermanentChoiceCohort() && pendingChoice->selectedObjectOids.contains(oid);
    }
    void submitPermanentChoiceObjects();
    [[nodiscard]] bool isResolutionCostObjectSelected(quint32 oid) const
    {
        return hasPendingChoiceOfKind(ChoiceKind::CostObjects) && pendingChoice->selectedObjectOids.contains(oid);
    }
    [[nodiscard]] int resolutionCostObjectRequired() const
    {
        return hasPendingChoiceOfKind(ChoiceKind::CostObjects) ? pendingChoice->max : 0;
    }
    [[nodiscard]] int resolutionCostObjectSelectedCount() const
    {
        return hasPendingChoiceOfKind(ChoiceKind::CostObjects) ? pendingChoice->selectedObjectOids.size() : 0;
    }
    void toggleResolutionCostObject(quint32 oid);
    void submitResolutionCostObjects();

    [[nodiscard]] bool isProliferateObjectSelected(quint32 oid) const
    {
        return hasPendingChoiceOfKind(ChoiceKind::Proliferate) && pendingChoice->selectedObjectOids.contains(oid);
    }
    [[nodiscard]] bool isProliferatePlayerCandidate(quint32 playerId) const
    {
        return hasPendingChoiceOfKind(ChoiceKind::Proliferate) && pendingChoice->candidatePlayerIds.contains(playerId);
    }
    [[nodiscard]] bool isProliferatePlayerSelected(quint32 playerId) const
    {
        return hasPendingChoiceOfKind(ChoiceKind::Proliferate) && pendingChoice->selectedPlayerIds.contains(playerId);
    }
    [[nodiscard]] int proliferateSelectionRequired() const
    {
        return hasPendingChoiceOfKind(ChoiceKind::Proliferate) ? pendingChoice->min : 0;
    }
    [[nodiscard]] int proliferateSelectionMaximum() const
    {
        return hasPendingChoiceOfKind(ChoiceKind::Proliferate) ? pendingChoice->max : 0;
    }
    [[nodiscard]] int proliferateSelectionSelectedCount() const
    {
        return hasPendingChoiceOfKind(ChoiceKind::Proliferate)
                   ? pendingChoice->selectedObjectOids.size() + pendingChoice->selectedPlayerIds.size()
                   : 0;
    }
    void toggleProliferateObject(quint32 oid);
    void toggleProliferatePlayer(quint32 playerId);
    void submitProliferateChoice();

    [[nodiscard]] bool pendingClickChoiceMayDecline() const
    {
        return pendingChoice.has_value() && pendingChoice->mayDecline;
    }
    /// Decline the current optional click choice. Trigger targets use ChooseTriggerTarget; copy
    /// sources use an empty SubmitResolutionChoice.
    void declinePendingClickChoice();
    [[nodiscard]] bool hasPendingChoiceOptions() const
    {
        return hasPendingChoiceOfKind(ChoiceKind::TriggerMode) ||
               hasPendingChoiceOfKind(ChoiceKind::ResolutionBranch) ||
               hasPendingChoiceOfKind(ChoiceKind::SpecialCast) || hasPendingChoiceOfKind(ChoiceKind::ReplacementOption);
    }
    [[nodiscard]] QVector<RuledPermanentAction> permanentActionsForOid(quint32 oid) const
    {
        return permanentActionsByOid.value(oid);
    }

    /// Resolve one engine-authored permanent action by its complete optimistic-concurrency key.
    /// Permanent actions are not activated abilities and therefore have no ability index; payment
    /// revalidation must use this typed identity instead of consulting activatedAbilityIndices.
    [[nodiscard]] std::optional<RuledPermanentAction> permanentActionFor(quint32 oid,
                                                                         quint64 zoneChangeGeneration,
                                                                         ruled::v1::PermanentActionKind kind,
                                                                         std::optional<quint32> faceIndex,
                                                                         ruled::v1::FaceUpProcedure faceUpProcedure,
                                                                         bool plotForManaCost = false) const
    {
        const auto actions = permanentActionsByOid.value(oid);
        const auto it = std::find_if(actions.cbegin(), actions.cend(), [&](const RuledPermanentAction &action) {
            return action.zoneChangeGeneration == zoneChangeGeneration && action.kind == kind &&
                   action.faceIndex == faceIndex && action.faceUpProcedure == faceUpProcedure &&
                   action.plotForManaCost == plotForManaCost;
        });
        return it == actions.cend() ? std::nullopt : std::optional<RuledPermanentAction>{*it};
    }
    [[nodiscard]] QString privateFaceDownNameForCard(int playerId, int serverCardId) const
    {
        return privateFaceDownNameByOwnedCard.value(makeOwnedCardKey(playerId, serverCardId));
    }
    [[nodiscard]] QVector<RuledChoiceOption> pendingChoiceOptions() const
    {
        return hasPendingChoiceOptions() ? pendingChoice->choiceOptions : QVector<RuledChoiceOption>{};
    }
    /// The option index that ends an "up to" mode choice for a triggered ability.
    static constexpr int TriggerModesDone = -1;
    void submitPendingChoiceOption(int optionIndex);
    /// The prompt above the options, with the number picked so far when several modes may be.
    [[nodiscard]] QString pendingChoiceOptionsText() const;
    [[nodiscard]] bool
    isPendingTriggerTargetCandidate(ruled::v1::TargetRefKind kind, quint32 oid, int targetPlayerId) const;
    [[nodiscard]] std::optional<RuledTargetGroupData> pendingTriggerTargetGroupData() const;
    bool stagePendingTriggerTarget(ruled::v1::TargetRefKind kind, quint32 oid, int targetPlayerId);
    void confirmPendingTriggerTargets();
    /// The counters still to be divided among a trigger's chosen creatures (CR 603.3d).
    struct TriggerCounterDivision
    {
        int total = 0;
        QVector<quint32> targetOids;
        quint64 choiceRevision = 0;

        bool operator==(const TriggerCounterDivision &other) const
        {
            return total == other.total && targetOids == other.targetOids && choiceRevision == other.choiceRevision;
        }
    };
    /// Set only while two or more chosen creatures share the offered counters.
    [[nodiscard]] std::optional<TriggerCounterDivision> pendingTriggerCounterDivision() const;
    /// Submit the trigger with one positive amount per creature. A stale prompt or a division that
    /// does not add up sends nothing and keeps the trigger waiting.
    bool submitPendingTriggerCounterDivision(const TriggerCounterDivision &captured, const QVector<int> &amounts);
    [[nodiscard]] bool isPendingTriggerTargetSelected(quint32 oid) const;
    [[nodiscard]] int pendingTriggerSelectedCount() const;
    [[nodiscard]] int pendingTriggerMinTargets() const;
    [[nodiscard]] int pendingTriggerMaxTargets() const;
    [[nodiscard]] QString pendingTriggerTargetPrompt() const;
    [[nodiscard]] QString pendingTriggerTargetDisplayText() const;

    [[nodiscard]] bool hasPendingTriggerTarget() const
    {
        return hasPendingChoiceOfKind(ChoiceKind::TriggerTarget);
    }
    [[nodiscard]] bool pendingTriggerMayDecline() const
    {
        return hasPendingTriggerTarget() && pendingChoice->mayDecline;
    }
    /// Decline an optional triggered ability (CR 603.5).
    [[nodiscard]] QString pendingTriggerText() const
    {
        return pendingChoicePromptText(ChoiceKind::TriggerTarget);
    }
    /// Source permanent / controller of the last triggered ability that needed a target — see
    /// lastTriggerSourceOid: valid on every client, not only the one that gets to choose.
    [[nodiscard]] quint32 pendingTriggerSource() const
    {
        return lastTriggerSourceOid;
    }
    [[nodiscard]] int pendingTriggerController() const
    {
        return lastTriggerControllerPlayerId;
    }

    // -----------------------------------------------------------------------------------
    // Tier-3 resolution pick (Brainstorm, Gifts Ungiven, …).
    // -----------------------------------------------------------------------------------
    [[nodiscard]] bool isResolutionHandPickActive() const
    {
        return hasPendingChoiceOfKind(ChoiceKind::ResolutionPick);
    }
    [[nodiscard]] PickZone resolutionHandPickZone() const
    {
        return isResolutionHandPickActive() ? pendingChoice->pickZone : PickZone::Hand;
    }
    [[nodiscard]] bool isResolutionHandPickCardSelectable(int serverCardId) const;
    [[nodiscard]] bool isResolutionHandPickCardSelected(int serverCardId) const
    {
        return isResolutionHandPickActive() && pendingChoice->selectedServerCardIds.contains(serverCardId);
    }
    /// 1-based click order for the selected card (0 if not selected).
    [[nodiscard]] int resolutionHandPickClickOrderFor(int serverCardId) const;
    [[nodiscard]] int resolutionHandPickRequired() const
    {
        return isResolutionHandPickActive() ? pendingChoice->min : 0;
    }
    [[nodiscard]] int resolutionHandPickSelected() const
    {
        return isResolutionHandPickActive() ? pendingChoice->selectedServerCardIds.size() : 0;
    }
    /// The engine's prompt, followed by the running total when the pick must reach one.
    [[nodiscard]] QString resolutionHandPickPromptText() const;
    [[nodiscard]] QStringList resolutionHandPickCandidateNames() const
    {
        return isResolutionHandPickActive() ? pendingChoice->candidateNames : QStringList{};
    }
    [[nodiscard]] bool isZoneLandActionLegal(quint32 objectId, RuledCastSource source) const
    {
        return zoneLandFacesByOid.contains(objectId) && zoneLandSourceByOid.value(objectId) == source;
    }
    [[nodiscard]] QVector<RuledFaceOption> zoneLandFaceOptions(quint32 objectId, RuledCastSource source) const
    {
        if (!isZoneLandActionLegal(objectId, source)) {
            return {};
        }
        QVector<RuledFaceOption> options = zoneLandFacesByOid.value(objectId);
        std::sort(options.begin(), options.end(),
                  [](const RuledFaceOption &a, const RuledFaceOption &b) { return a.faceIndex < b.faceIndex; });
        return options;
    }
    /// Revalidate a public-zone land offer after a menu or other modal interaction. A PlayCard
    /// special-cast candidate in exile must carry the exact active prompt ID; ordinary graveyard
    /// and exile land offers must carry no prompt ID. Face and zone-change generation are always
    /// checked against the current engine offer.
    [[nodiscard]] bool isCurrentZoneLandPlayOffer(quint32 objectId,
                                                  RuledCastSource source,
                                                  int faceIndex,
                                                  quint64 zoneChangeGeneration,
                                                  quint64 capturedPromptId) const
    {
        if (!isZoneLandActionLegal(objectId, source))
            return false;
        const auto options = zoneLandFaceOptions(objectId, source);
        const bool exactOfferStillLegal = std::any_of(options.cbegin(), options.cend(), [&](const auto &offer) {
            return offer.faceIndex == faceIndex && offer.zoneChangeGeneration == zoneChangeGeneration;
        });
        if (!exactOfferStillLegal)
            return false;
        if (source == RuledCastSource::Exile && isPendingSpecialCastCandidate(objectId))
            return isCurrentSpecialCastPrompt(capturedPromptId, objectId);
        if (hasActiveLocalResolutionPrompt())
            return false;
        return capturedPromptId == 0;
    }
    [[nodiscard]] bool hasPendingZoneScopeChoice() const
    {
        if (!hasPendingChoiceOfKind(ChoiceKind::ResolutionBranch) || pendingChoice->choiceOptions.isEmpty()) {
            return false;
        }
        return std::all_of(pendingChoice->choiceOptions.cbegin(), pendingChoice->choiceOptions.cend(),
                           [](const RuledChoiceOption &option) { return !option.searchZones.isEmpty(); });
    }

    [[nodiscard]] QStringList resolutionHandPickCandidateAnnotations() const
    {
        return isResolutionHandPickActive() ? pendingChoice->candidateAnnotations : QStringList{};
    }
    [[nodiscard]] QVector<ruled::v1::TokenIdentity> resolutionHandPickCandidateTokenIdentities() const
    {
        return isResolutionHandPickActive() ? pendingChoice->candidateTokenIdentities
                                            : QVector<ruled::v1::TokenIdentity>{};
    }
    /// Window title for the Deck / Revealed pick popup (empty for a hand pick, which has none).
    [[nodiscard]] QString resolutionHandPickViewTitle() const
    {
        return isResolutionHandPickActive() ? pendingChoice->viewTitle : QString{};
    }
    [[nodiscard]] bool resolutionHandPickShowViewControls() const
    {
        return !isResolutionHandPickActive() || pendingChoice->showViewControls;
    }
    [[nodiscard]] QVector<int> resolutionHandPickCandidateServerCardIds() const;
    void toggleResolutionHandPickCard(int serverCardId);
    void submitResolutionHandPick();
    [[nodiscard]] bool resolutionHandPickConfirmable() const;

    [[nodiscard]] bool isResolutionManaWindow() const
    {
        return isResolutionPaymentActive() || hasPendingChoiceOfKind(ChoiceKind::SpecialCast) || hasPendingSpellCast();
    }

    [[nodiscard]] bool isResolutionPaymentActive() const
    {
        return hasPendingChoiceOfKind(ChoiceKind::ResolutionPayment);
    }
    [[nodiscard]] bool isWaterbendResolutionPayment() const
    {
        return isResolutionPaymentActive() && pendingChoice->waterbend;
    }
    [[nodiscard]] bool isVariableManaContribution() const
    {
        return isResolutionPaymentActive() && pendingChoice->variableManaContribution;
    }
    [[nodiscard]] bool resolutionPaymentMayDecline() const
    {
        return isResolutionPaymentActive() &&
               (!pendingChoice->variableManaContribution || pendingChoice->variableManaMayDecline);
    }
    [[nodiscard]] int resolutionPaymentGenericCost() const
    {
        return isResolutionPaymentActive() ? pendingChoice->genericManaCost : 0;
    }
    [[nodiscard]] QString resolutionPaymentRemainingCost() const
    {
        if (!isResolutionPaymentActive())
            return {};
        if (payment.active && payment.view.valid())
            return QString::fromStdString(payment.view.remaining_cost());
        if (!pendingChoice->manaCost.isEmpty())
            return pendingChoice->manaCost;
        return QStringLiteral("{%1}").arg(pendingChoice->genericManaCost);
    }
    [[nodiscard]] bool resolutionPaymentCurrentlyLegal() const
    {
        if (!isResolutionPaymentActive())
            return false;
        if (pendingChoice->waterbend || pendingChoice->variableManaContribution) {
            return payment.active && !payment.pending && payment.view.valid() && payment.view.complete() &&
                   !payment.view.selection_changed();
        }
        return pendingChoice->paymentCurrentlyLegal;
    }
    [[nodiscard]] QString resolutionPaymentPromptText() const
    {
        return pendingChoicePromptText(ChoiceKind::ResolutionPayment);
    }
    [[nodiscard]] bool isWaitingForChoice() const
    {
        return choiceWaitingPlayerId >= 0;
    }
    [[nodiscard]] QString resolutionPaymentManaCost() const
    {
        return isResolutionPaymentActive() ? pendingChoice->manaCost : QString{};
    }
    [[nodiscard]] int choiceWaitingPlayer() const
    {
        return choiceWaitingPlayerId;
    }
    void payResolutionMana();
    void declineResolutionMana();
    /// Answer a card-name choice. The engine decides whether the name exists.
    void submitCardName(const QString &name);

    // -----------------------------------------------------------------------------------
    // Simultaneous trigger ordering (CR 603.3b).
    // -----------------------------------------------------------------------------------
    /// True only on the deciding player's client; opponents get the "waiting" text instead.
    [[nodiscard]] bool hasPendingTriggerOrder() const
    {
        return hasPendingChoiceOfKind(ChoiceKind::TriggerOrder);
    }
    [[nodiscard]] QVector<RuledTriggerOrderCandidate> triggerOrderCandidates() const
    {
        return hasPendingTriggerOrder() ? pendingChoice->orderCandidates : QVector<RuledTriggerOrderCandidate>{};
    }
    [[nodiscard]] QString triggerOrderPromptText() const
    {
        return pendingChoicePromptText(ChoiceKind::TriggerOrder);
    }
    /// Whether this popup card is one of the waiting triggers. Gates the click the same way
    /// `isResolutionPickZoneCard` gates a resolution pick: candidate ids are only meaningful
    /// inside the ordering popup, so an ungated lookup would claim unrelated cards.
    [[nodiscard]] bool isTriggerOrderPickCard(int serverCardId) const
    {
        return hasPendingTriggerOrder() && pendingChoice->orderCardIdToOid.contains(serverCardId);
    }
    /// Put the clicked trigger on the stack next. There is no confirm step and no multi-select:
    /// one click is one placement, and the engine answers with either that trigger's target prompt
    /// or a fresh, shorter ordering prompt (CR 603.3b/603.3d).
    void pickTriggerOrderCard(int serverCardId);
    void submitTriggerOrder(quint32 triggerOid);

    // -----------------------------------------------------------------------------------
    // Opening sequence (choose first / mulligan / bottom).
    // -----------------------------------------------------------------------------------
    [[nodiscard]] RuledOpeningUiKind getOpeningUiKind() const
    {
        return openingUiKind;
    }
    /// Display order starts with the local player and wraps in engine-provided turn order.
    [[nodiscard]] QVector<int> getOpeningPickSeatIds() const;
    [[nodiscard]] int getOpeningMulliganCount() const
    {
        return openingMulliganCount;
    }
    /// Hand sizes the engine publishes for keeping now and for taking one more mulligan.
    [[nodiscard]] int getOpeningKeepHandSize() const
    {
        return openingKeepHandSize;
    }
    [[nodiscard]] int getOpeningRedrawHandSize() const
    {
        return openingRedrawHandSize;
    }
    [[nodiscard]] bool canKeepOpeningHand() const
    {
        return openingCanKeep;
    }
    [[nodiscard]] bool canRedrawOpeningHand() const
    {
        return openingCanRedraw;
    }
    [[nodiscard]] int openingBottomRequiredCount() const;
    [[nodiscard]] int openingBottomSelectedCount() const;
    [[nodiscard]] bool isOpeningBottomHandIndexSelected(int handIndex) const;
    [[nodiscard]] int openingBottomClickOrderFor(int handIndex) const;
    void toggleOpeningBottomHandIndex(int ruledHandIndex);
    void clearOpeningBottomSelection(bool emitUiChange = true);
    void resetOpeningHandActionState();
    void selectOpeningHandCard(int ownerPlayerId, int serverCardId);
    [[nodiscard]] int openingHandSelectionOrder(int ownerPlayerId, int serverCardId) const;
    [[nodiscard]] QString openingHandPromptText() const;
    [[nodiscard]] bool openingHandConfirmable() const;
    [[nodiscard]] bool openingSelectedEntryExilesCard() const;

public slots:
    void openingPickFirstSeat(int seatId);
    void openingMulliganKeep();
    void openingMulliganRedraw();
    void openingBottomCancel();
    void openingBottomDone();
    void openingHandCancel();
    void openingHandDone();

public:
    // -----------------------------------------------------------------------------------
    // Session lifecycle.
    // -----------------------------------------------------------------------------------
    /// Clears ruled engine-session tracking state (stack, triggers, pending choice, and — per
    /// `scope` — legal actions). Call on game stop and before a new game starts on the same
    /// handler instance. Zone teardown (GRAVE/STACK contents) stays with the host, which calls this.
    void clearSessionState(RuledSessionResetScope scope = RuledSessionResetScope::All);

    /// Re-emit helpers used by call sites that changed state the view-model does not own
    /// (PlayerActions' pending-cast selection).
    void emitSpellTargetSelectionChanged()
    {
        emit spellTargetSelectionChanged();
    }
    void emitSpellDamageAllocationUiChanged()
    {
        emit spellDamageAllocationUiChanged();
    }
    void emitCombatStateChanged()
    {
        emit combatStateChanged();
    }
    /// The prompt panel refreshes off combatStateChanged; hand-selection UI reuses it.
    void notifyHandUiChanged()
    {
        emit combatStateChanged();
    }
    /// Client-only prompt line (targeting hints, payment progress, cancellations). Never the
    /// authoritative timeline — that comes from the engine's LogMessage events.
    void emitLocalLog(const QString &message)
    {
        emit enginePromptFeed(message);
    }

signals:
    void replacementEffectUiChanged();
    void specialCastRequested(quint32 objectId, quint64 resolutionPromptId);
    void paymentPreviewReceived();

    /// Emitted when ruled game-session state is cleared (game stopped or new game started).
    /// Listeners should reset any UI state derived from the previous game's engine events.
    void sessionReset();
    void localActionAuthorityRevoked();
    /// Immediate on begin/finish and again when the 150 ms waiting label becomes visible.
    void engineCommandPendingUiChanged();
    /// Authoritative ruled-game timeline (lands, spells, combat, life) for the message log.
    void engineTimeline(QString message);
    /// Owner-scoped display-only full-card previews from a relayed private look.
    void privateCardLookReceived(QStringList cardNames);
    /// Phase, priority, legal actions, and local UI hints for the ruled prompt panel only.
    void enginePromptFeed(QString message);
    /// Emitted when the engine rejects a DeclareBlockers command (e.g. menace with one blocker).
    /// Precedes combatStateChanged so the prompt widget can set the sticky label before the
    /// next refreshPromptLabel() call overwrites it.
    void blockerRejected();
    void combatStateChanged();
    /// Local trigger-target staging changed without an authoritative batch; refresh the prompt's
    /// selected count and active target-group text immediately.
    void triggerTargetSelectionChanged();
    /// The confirmed trigger targets share counters; ask how many each creature gets.
    void triggerCounterDivisionRequested();
    void activationTargetSelectionChanged();
    /// Emitted once after each settled batch rebuilds the acting player's authoritative legal
    /// actions. Pending target UI uses it to discard selections that became stale mid-cast.
    void legalActionsChanged();
    /// The engine's participant-private top-of-library view changed or was cleared.
    void privateLibraryTopChanged();
    void exilePlayPermissionGroupsChanged();
    void spellTargetSelectionChanged();
    void spellDamageAllocationUiChanged();
    void combatDamageUiChanged();
    void battlefieldMapUpdated();
    /// Public accepted permanent choices changed; CardItems repaint their read-only marker.
    void acceptedSacrificeSelectionsChanged();
    void stackHasItemsChanged(bool hasItems);
    /// Emitted each ruled batch with the local player's undoable mana activation count. This uses
    /// LegalActions.undoable_mana_abilities normally and the exact reversible attack receipts
    /// during attack payment (CR 605.3a / 733.1). Drives the Undo affordance.
    void undoableManaAbilitiesChanged(int count);
    /// One player's public restricted pool snapshot changed.
    void restrictedManaChanged(int playerId);
    /// Emitted at the end of each ruled event batch when stack order or a committed card's
    /// physical binding changes. Front of list = most recently pushed = resolves first. Also
    /// refreshes StackZone after Event_MoveCard may precede the settled object map.
    void stackOrderChanged(const QList<quint32> &orderedOids);
    /// Emitted when a triggered ability fires and needs the local player to choose a target.
    void triggerNeedsTarget(QString abilityText);
    /// Target offers and public zone identities are settled, or a pending target choice ended.
    void targetZoneViewsChanged();
    /// Emitted when the engine's `first_strike_step_pending` flag flips. Drives the
    /// "First Strike Damage" vs "Combat Damage" pass-priority button label on the prompt widget.
    void firstStrikeStepPendingChanged(bool pending);
    /// Emitted on transitions into or out of the engine's `first_strike_damage` step (CR 510.4).
    void firstStrikeDamageStepActiveChanged(bool active);
    void cleanupDiscardUiChanged(int required, int selected);
    void openingUiChanged();
    void openingBottomUiChanged(int required, int selected);
    /// Emitted when resolution hand-pick mode starts, progresses (card toggled), or ends.
    /// required >= 0 means the mode is active; required == -1 (selected == -1) means cleared.
    void resolutionHandPickUiChanged(int required, int selected);
    void resolutionCostSelectionChanged();
    void resolutionPaymentUiChanged(bool active);
    /// Completion of the optimistic pay/decline command. A rejection lets the cost UI restore
    /// locally staged pool-counter pips before the engine prompt is reinstated.
    void resolutionPaymentSubmissionFinished(bool accepted);
    /// CR 603.3b ordering prompt opened or closed. `active` is true only for the deciding player,
    /// so TabGame can show the ordering window on exactly one client; `candidates` is empty when
    /// clearing.
    void triggerOrderUiChanged(bool active, QVector<RuledTriggerOrderCandidate> candidates);
    /// Emitted when a LibrarySearch (Gifts Ungiven step 1) pick starts so the receiving
    /// tab_game can auto-open the local player's deck zone view populated with the candidates.
    void librarySearchPickStarted(QStringList candidateNames, QVector<int> serverCardIds);
    /// Emitted when a RevealedCards (Gifts Ungiven step 2) pick starts or ends.
    /// started=true: the opponent (deciding player) should see a revealed-cards popup.
    /// cardNames: oracle names; serverCardIds: IDs used for click-to-pick (parallel).
    void revealedPickChanged(bool started, QStringList cardNames, QVector<int> serverCardIds, int min, int max);

private:
    /// Send the staged trigger targets; `counterAmounts` follows the counter group's targets.
    void sendPendingTriggerTargets(const QVector<int> &counterAmounts);
    /// Offer the modes still open, or send the picks when none are.
    void continueTriggerModeChoice(bool finished);
    void sendPickedTriggerModes();
    [[nodiscard]] bool resolutionPickSelectionAdmitsSlots(const QList<int> &selectedServerCardIds) const;
    [[nodiscard]] bool resolutionPickSelectionAdmitsAlternatives(const QList<int> &selectedServerCardIds,
                                                                 bool complete) const;
    void sendOpeningBottomCommandSequence(const QList<int> &adjustedIndices, int position);

    /// Push the local player's in-progress attacker / block staging to the server so the opponent
    /// sees a live preview. No-ops outside the matching declare step or after submitting.
    void syncAttackersPreviewToServer();
    void syncBlockersPreviewToServer();

    /// Drop the parked choice and undo whatever UI it opened (the revealed-cards popup).
    /// Deliberately does *not* emit resolutionHandPickUiChanged — callers that end a pick for
    /// good emit it themselves; the dispatcher replacing one pick with the next must not.
    void teardownPendingChoice();
    /// Shared ID-stamping helper for SubmitResolutionChoice commands built by RuledClientState.
    [[nodiscard]] bool stampCurrentResolutionPrompt(
        ruled::v1::SubmitResolutionChoice *submission, quint64 promptId) const;
    void sendResolutionChoice(
        const QVector<quint32> &chosenOids,
        ruled::v1::ResolutionChoiceDecision decision = ruled::v1::RESOLUTION_CHOICE_DECISION_UNSPECIFIED,
        const QVector<quint32> &chosenPlayerIds = {},
        quint64 promptId = 0);
    void submitResolutionPayment(ruled::v1::ResolutionChoiceDecision decision);

    RuledClientHost *host;
    bool engineCommandPending = false;
    bool engineCommandIndicatorVisible = false;
    quint64 engineCommandGeneration = 0;
};

#endif // COCKATRICE_RULED_CLIENT_STATE_H
