#ifndef COCKATRICE_GAME_PROMPT_WIDGET_H
#define COCKATRICE_GAME_PROMPT_WIDGET_H

#include <QJsonObject>
#include <QVector>
#include <QWidget>

#include <optional>

class QLabel;
class QPushButton;
class QHBoxLayout;
class QVBoxLayout;
class QCheckBox;
class QLineEdit;
class RuledLargeChoicePicker;
class RuledControlBindings;

class GamePromptWidget : public QWidget
{
    Q_OBJECT
public:
    enum class CombatMode
    {
        None,
        DeclareAttackers,
        DeclareBlockers,
        AssignCombatDamage
    };

    /// The panel's mutually-exclusive prompt modes, replacing the per-mechanic bool family that
    /// used to be re-derived by hand in both the button-visibility and the label code.
    /// `effectiveMode()` resolves the one priority chain; both of those switch on its result.
    /// A new prompt mechanic is a value here plus a case in each switch.
    enum class PromptMode
    {
        /// Priority / combat layout: the pass button, the combat declare buttons, undo.
        Normal,
        /// A ruled gameplay command is in flight. Keep the existing prompt text during the short
        /// no-indicator window, but suppress every gameplay control immediately.
        CommandPending,
        /// The same input lock after its 150 ms threshold; owns the waiting status line.
        UpdatingGame,
        /// A cast or activated ability is collecting X, mana or targets. Never pushed by the
        /// caller — derived from the targeting sources, which arrive on independent signals.
        Targeting,
        /// The engine parked a click-a-permanent choice on us (trigger target, copy retarget,
        /// legend keep). Rendered from `RuledPromptState::text`.
        ClickChoice,
        /// CR 514.1: discard down to hand size.
        CleanupDiscard,
        /// Tier-3 resolution pick over cards in a zone (Brainstorm, Gifts Ungiven, …).
        ResolutionPick,
        /// A local activation transaction is collecting an engine-authored bounded graveyard set.
        CostSelection,
        /// CR 608.2g resolution-time mana payment; normal priority controls stay hidden.
        ResolutionPayment,
        /// CR 508.1h-j: payment for the locked attack declaration; only Cancel is shown.
        AttackPayment,
        /// Engine-authored labeled choices rendered as ordinary buttons in this panel.
        ChoiceOptions,
        /// An engine-owned activation is choosing an opponent/target, waiting, or paying.
        AbilityAnnouncement,
        /// Engine-authored optional casting-cost choices. These are local transaction staging,
        /// not parked resolution choices, so their buttons route back to PlayerActions.
        CastCostOptions,
        /// A selected optional casting cost is waiting for a click on one published object.
        CastCostObject,
        /// Engine-authored searchable-zone combinations rendered as checkboxes plus Confirm.
        ZoneSelection,
        /// Another player is answering a public parked resolution choice. No local action exists.
        WaitingForChoice,
        /// CR 603.3b: ordering this player's simultaneous triggers. The picking happens in the
        /// dedicated ordering window, so this mode only supplies the prompt line and suppresses
        /// the priority/combat buttons the engine is refusing anyway.
        TriggerOrder,
        ReplacementEffect,
        /// CR 201.4: the player types a card name; the engine checks it.
        CardNameEntry,
        OpeningChooseFirst,
        OpeningMulligan,
        OpeningBottom,
        OpeningHandActions,
    };

    Q_ENUM(PromptMode)
    [[nodiscard]] QJsonObject diagnosticSnapshot() const;

    /// The exclusive prompt mode plus its payload, pushed as one unit.
    struct RuledPromptState
    {
        struct ChoiceOption
        {
            int index = -1;
            QString label;
            bool enabled = false;
            QVector<int> searchZones;
        };
        PromptMode mode = PromptMode::Normal;
        /// Cards required / selected — CleanupDiscard, OpeningBottom, ResolutionPick.
        int required = 0;
        int selected = 0;
        /// Caller-supplied prompt line. Required for ClickChoice / ResolutionPick (the engine
        /// wrote it); on Normal it overrides the composed phase/priority line; the other modes
        /// compose their own translated text and ignore it.
        QString text;
        /// OpeningChooseFirst only: engine-provided eligible player IDs, in engine order.
        QVector<int> openingPickSeatIds;
        /// The engine permits declining this choice; distinct from cancelling a local cast.
        /// New fields go at the *end* — callers and tests use positional aggregate init, so
        /// inserting in the middle silently rebinds their arguments (or fails to compile).
        bool canDecline = false;
        /// ResolutionPayment only; affordability is copied from the engine event.
        int genericManaCost = 0;
        bool paymentCurrentlyLegal = false;
        QVector<ChoiceOption> choiceOptions;
        /// ClickChoice only: nonnegative for a staged target range that uses Confirm Targets.
        int max = -1;
        /// CastCostObject only: authoritative candidate data satisfies count and aggregate bounds.
        bool castCostSelectionConfirmable = false;
        /// CastCostObject only: a multi-object cohort stays open until the player confirms it.
        bool castCostSelectionRequiresConfirmation = false;
        /// CostSelection only: cancel an unsubmitted local cast or activation.
        bool canCancel = false;
        QString castCostSkipLabel;
        QVector<QString> openingPickSeatNames;
        bool openingCanKeep = false;
        bool openingCanRedraw = false;
        bool resolutionPickConfirmable = false;
        quint64 activationTransactionId = 0;
        quint64 activationRevision = 0;
        bool activationPayment = false;
        /// A resolving effect accepts any amount, including zero; the player must confirm it.
        bool variableManaContribution = false;
        /// ClickChoice only: label for the optional empty answer when it has specific meaning.
        QString clickChoiceDeclineLabel;
        /// CostSelection only: an explicit caller result overrides the legacy selected-count check.
        std::optional<bool> costSelectionConfirmable = std::nullopt;
        /// AbilityAnnouncement only: allow explicit retry of the current accepted payment preview.
        bool activationPaymentRetryable = false;
        bool openingHandConfirmable = false;
        /// OpeningMulligan only: engine-published hand sizes for keeping and for one more mulligan.
        int openingKeepHandSize = 0;
        int openingRedrawHandSize = 0;
    };

    /// Independent async inputs that all mean "mid-cast / mid-activation" and OR into
    /// PromptMode::Targeting. They stay separate from RuledPromptState because three different
    /// PlayerActions signals raise and drop them without knowing about each other.
    enum TargetingSource
    {
        SpellTargetSelection = 0x1, ///< ruledSpellTargetingChanged — picking a spell's targets
        SpellCastPending = 0x2,     ///< ruledSpellCastPendingChanged — choosing X / paying mana
        AbilityTargetPending = 0x4, ///< an activated ability is waiting for its target
    };
    Q_DECLARE_FLAGS(TargetingSources, TargetingSource)

    explicit GamePromptWidget(QWidget *parent = nullptr);
    void retranslateUi();
    RuledControlBindings *controlBindings() const { return bindings; }

    /// The mode actually in force once the targeting sources are folded in.
    [[nodiscard]] PromptMode effectiveMode() const;

public slots:
    /// Confirm the visible, enabled primary action, never an arbitrary option or Cancel.
    void activatePrimaryAction();
    [[nodiscard]] bool primaryActionAvailable() const;
    /// The single entry point for the exclusive prompt modes.
    void setRuledPromptState(RuledPromptState newState);
    /// Names offered while typing a card name. Any other name can still be typed.
    void setCardNameSuggestions(const QStringList &names);
    void setPromptText(const QString &promptText);
    void setPromptFromRuledLog(const QString &ruledLog);
    void setPassPriorityEnabled(bool enabled);
    void setActivePhase(int phase);
    void setLocalPlayerHasPriority(bool hasPriority);
    /// `declarationSatisfied` (CR 508.1d / 509.1c): when false, the local player still has a
    /// must-attack / must-block creature that isn't staged, so the confirm (OK) button is disabled
    /// to prevent submitting an illegal declaration that the engine would reject (softlock).
    void setCombatMode(CombatMode mode, bool localPlayerHasButtons, bool declarationSatisfied = true,
                       bool choosingAttackDefender = false, const QString &attackExplanation = {});
    /// CR 702.22c: whether the staged attackers can be banded, and whether clicks on them now choose
    /// the members of a band.
    void setBandForming(bool available, bool forming);
    void setTargetingMode(bool enabled, const QString &effectText = {});
    void setRuledStackHasItems(bool hasItems);
    /// CR 510.4: true while the engine reports a pending first-strike damage substep.
    /// Drives the "First Strike Damage" vs "Combat Damage" pass-priority button label
    /// while the local player is in the declare-blockers (or first-strike-damage) phase.
    void setFirstStrikeStepPending(bool pending);
    /// CR 510.4: true once the engine has entered the first-strike damage substep — the
    /// pass-priority button leads into the regular combat damage step from here, so it
    /// reads "Combat Damage" rather than "End of Combat".
    void setFirstStrikeDamageStepActive(bool active);
    void setMultiTargetSelectionCount(int selected, int minTargets, int maxTargets);
    /// Spell damage allocation mode (multi-target DamageTargets). `active` false clears the mode.
    void setSpellDamageAllocationStatus(bool active, int assigned, int total, bool counters = false);
    void setLandTapUndoAvailable(bool available);
    // Targeting sources — wired straight to the PlayerActions signals that raise/drop them.
    void setSpellCastPending(bool pending);
    void setActivatedAbilityTargetPending(bool pending, const QString &promptText);
    /// Drives the assign-combat-damage title, the assigned/total line, and OK for whoever divides
    /// the damage. `playerDamage` is what tramples over (0 for non-trample).
    void setCombatDamageStatus(const QString &sourceName, int assigned, int total, int playerDamage, bool legal);
    void setActivePlayerName(const QString &name);
    void setPriorityPlayerName(const QString &name);
    void setLocalPlayerIsActive(bool isActive);
    void refreshPromptLabel();
    /// Show `msg` persistently in place of the normal "Choose blockers." label until
    /// the player successfully submits legal blocks (or leaves the declare-blockers state).
    void setStickyBlockerError(const QString &msg);
    [[nodiscard]] QString getActivePlayerName() const { return activePlayerName; }
    /// True only when the local player must press a combat declare button (not just pass priority).
    bool localPlayerMustDeclareCombat() const
    {
        return (currentCombatMode == CombatMode::DeclareAttackers ||
                currentCombatMode == CombatMode::DeclareBlockers) &&
               localPlayerHasCombatButtons;
    }

signals:
    void primaryActionAvailabilityChanged();
    void ruledActivationChoiceRequested(int playerId, quint64 transactionId, quint64 revision);
    void passPriorityRequested();
    void confirmAttackersRequested();
    void bandAttackersRequested();
    void confirmBlockersRequested();
    void resetBlockersRequested();
    void confirmCombatDamageRequested();
    void confirmSpellDamageRequested();
    void cancelTargetingRequested();
    void declineClickChoiceRequested();
    void confirmTargetsRequested();
    void ruledOpeningPickSeatRequested(int seatId);
    void ruledOpeningMulliganKeepRequested();
    void ruledOpeningMulliganRedrawRequested();
    void ruledOpeningBottomCancelRequested();
    void ruledOpeningBottomDoneRequested();
    void ruledOpeningHandCancelRequested();
    void ruledOpeningHandDoneRequested();
    void undoLandTapRequested();
    void ruledResolutionHandPickConfirmRequested();
    void ruledCostSelectionConfirmRequested();
    void ruledCostSelectionCancelRequested();
    void ruledResolutionPaymentConfirmRequested();
    void ruledResolutionPaymentClearRequested();
    void ruledResolutionPaymentDeclineRequested();
    void ruledAttackPaymentCancelRequested();
    void ruledChoiceOptionRequested(int optionIndex);
    void ruledCardNameRequested(const QString &name);
    void ruledCastCostOptionRequested(int optionIndex);
    void ruledCastCostConfirmRequested();
    void ruledCastCostBackRequested();
    void ruledActivationPaymentRetryRequested(quint64 transactionId, quint64 revision);

private:
    QPushButton *primaryActionButton() const;
    RuledControlBindings *bindings;
    void updatePassPriorityButtonText();
    void updateCombatButtonsVisibility();
    /// Write the label the current mode owns (composed here, or the caller's `text`).
    void applyPromptStateText();
    /// Raise or drop one targeting source and re-render.
    void setTargetingSource(TargetingSource source, bool active);
    /// Hide every priority / combat / targeting control — what the take-over modes all do.
    void hideActionAndCombatButtons();
    void updateZoneSelectionControls();
    [[nodiscard]] bool usesLargeChoicePicker() const;
    [[nodiscard]] int matchingZoneSelectionOption() const;
    void refreshTargetingPromptText();
    void updatePaymentButtonText();

    QLabel *promptLabel;
    QPushButton *passPriorityButton;
    QPushButton *confirmAttackersButton;
    QPushButton *bandAttackersButton;
    QPushButton *confirmBlockersButton;
    QPushButton *resetBlockersButton;
    QPushButton *confirmCombatDamageButton;
    QPushButton *confirmSpellDamageButton = nullptr;
    QPushButton *cancelTargetingButton;
    QPushButton *declineClickChoiceButton = nullptr;
    QPushButton *castCostDeclineButton = nullptr;
    QPushButton *confirmTargetsButton = nullptr;
    QPushButton *undoLandTapButton;
    /// The exclusive mode + payload, and the OR-set that derives PromptMode::Targeting.
    /// Between them these two replace the thirteen per-mechanic members this widget used to keep.
    RuledPromptState promptState;
    TargetingSources targetingSources;
    int multiTargetSelectedCount = 0;
    int multiTargetMinCount = 0;
    int multiTargetMaxCount = -1;
    QString fallbackPromptText;
    QString targetingPromptText;
    bool landTapUndoAvailable = false;
    int currentActivePhase = -1;
    bool localPlayerHasPriority = false;
    CombatMode currentCombatMode = CombatMode::None;
    bool localPlayerHasCombatButtons = false;
    /// CR 508.1d / 509.1c: false while a required attacker/blocker is still unstaged; disables OK.
    bool combatDeclarationSatisfied = true;
    QString attackDeclarationExplanation;
    bool choosingAttackDefender = false;
    bool bandAvailable = false;
    bool formingBand = false;
    /// A sub-state of PromptMode::Targeting: allocating a multi-target spell's damage.
    bool spellDamageAllocationMode = false;
    bool ruledStackHasItems = false;
    bool firstStrikeStepPending = false;
    bool firstStrikeDamageStepActive = false;
    QString activePlayerName;
    QString priorityPlayerName;
    bool localPlayerIsActive = false;
    /// Non-empty while the engine has rejected a block declaration (e.g. menace with one blocker).
    /// Shown instead of the normal "Choose blockers." text; cleared when the player successfully
    /// submits legal blocks or leaves the declare-blockers state.
    QString stickyBlockerError;
    QVector<QPushButton *> openingPickSeatButtons;
    QHBoxLayout *openingSeatLayout = nullptr;
    QPushButton *openingKeepButton = nullptr;
    QPushButton *openingMulliganButton = nullptr;
    QPushButton *openingBottomCancelButton = nullptr;
    QPushButton *openingBottomDoneButton = nullptr;
    QPushButton *resolutionHandPickConfirmButton = nullptr;
    QPushButton *resolutionPaymentConfirmButton = nullptr;
    QPushButton *resolutionPaymentClearButton = nullptr;
    QPushButton *resolutionPaymentDeclineButton = nullptr;
    QVBoxLayout *choiceOptionsRow = nullptr;
    QVector<QPushButton *> choiceOptionButtons;
    RuledLargeChoicePicker *largeChoicePicker = nullptr;
    QLineEdit *cardNameEdit = nullptr;
    QPushButton *cardNameConfirmButton = nullptr;
    QHBoxLayout *zoneSelectionRow = nullptr;
    QCheckBox *zoneSelectionHandCheckBox = nullptr;
    QCheckBox *zoneSelectionGraveyardCheckBox = nullptr;
    QCheckBox *zoneSelectionLibraryCheckBox = nullptr;
    QPushButton *zoneSelectionConfirmButton = nullptr;
};

Q_DECLARE_OPERATORS_FOR_FLAGS(GamePromptWidget::TargetingSources)

#endif // COCKATRICE_GAME_PROMPT_WIDGET_H
