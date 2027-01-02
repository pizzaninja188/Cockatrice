#include "game_prompt_widget.h"
#include "../ruled/ruled_large_choice_picker.h"
#include "../ruled/ruled_control_bindings.h"

#include <QCheckBox>
#include <QCompleter>
#include <QHBoxLayout>
#include <QJsonArray>
#include <QLabel>
#include <QLineEdit>
#include <QMetaEnum>
#include <QObject>
#include <QPushButton>
#include <QSet>
#include <QSignalBlocker>
#include <QScopeGuard>
#include <QTextLayout>
#include <QVBoxLayout>
#include <QtAlgorithms>

namespace {
QString wrappedChoiceText(const QString &text, const QFont &font)
{
    QTextLayout textLayout(text, font);
    QStringList lines;
    textLayout.beginLayout();
    while (true) {
        auto line = textLayout.createLine();
        if (!line.isValid()) {
            break;
        }
        line.setLineWidth(400);
        lines.append(text.mid(line.textStart(), line.textLength()).trimmed());
    }
    textLayout.endLayout();
    return lines.join(QLatin1Char('\n'));
}

QString extractPrimaryPrompt(const QString &ruledLog)
{
    if (ruledLog.trimmed().isEmpty()) {
        return {};
    }

    const QStringList lines = ruledLog.split('\n', Qt::SkipEmptyParts);
    for (const QString &line : lines) {
        const QString trimmed = line.trimmed();
        if (trimmed.contains(QStringLiteral("Assign combat damage"), Qt::CaseInsensitive) ||
            trimmed.contains(QStringLiteral("Assign damage order"), Qt::CaseInsensitive)) {
            QString t = trimmed;
            if (t.startsWith(QChar(0x2014))) {
                t = t.mid(1).trimmed();
            }
            return t;
        }
    }
    for (const QString &line : lines) {
        const QString trimmed = line.trimmed();
        if (trimmed.startsWith(QStringLiteral("Priority:")) || trimmed.startsWith(QStringLiteral("Phase:"))) {
            return trimmed;
        }
    }
    for (const QString &line : lines) {
        const QString trimmed = line.trimmed();
        if (!trimmed.startsWith(QChar(0x2014))) {
            return trimmed;
        }
    }

    return lines.first().trimmed();
}

QString currentPhaseDisplayName(int phase)
{
    switch (phase) {
        case 0:
            return GamePromptWidget::tr("Untap Step");
        case 1:
            return GamePromptWidget::tr("Upkeep Step");
        case 2:
            return GamePromptWidget::tr("Draw Step");
        case 3:
            return GamePromptWidget::tr("First Main Phase");
        case 4:
            return GamePromptWidget::tr("Beginning of Combat");
        case 5:
            return GamePromptWidget::tr("Declare Attackers Step");
        case 6:
            return GamePromptWidget::tr("Declare Blockers Step");
        case 7:
            return GamePromptWidget::tr("Combat Damage Step");
        case 8:
            return GamePromptWidget::tr("End of Combat Step");
        case 9:
            return GamePromptWidget::tr("Second Main Phase");
        case 10:
            return GamePromptWidget::tr("End Step");
        default:
            return {};
    }
}

QString nextStepButtonTextForPhase(int phase)
{
    // Returns the name of the phase we are passing *to* (current + 1).
    // Indices match `PhasesToolbar` / `GameState::activePhaseChanged` (0 = untap … 10 = end step).
    switch (phase) {
        case 0:
            return GamePromptWidget::tr("Upkeep Step");
        case 1:
            return GamePromptWidget::tr("Draw Step");
        case 2:
            return GamePromptWidget::tr("First Main Phase");
        case 3:
            return GamePromptWidget::tr("Beginning of Combat");
        case 4:
            return GamePromptWidget::tr("Declare Attackers");
        case 5:
            return GamePromptWidget::tr("Declare Blockers");
        case 6:
            return GamePromptWidget::tr("Combat Damage");
        case 7:
            return GamePromptWidget::tr("End of Combat");
        case 8:
            return GamePromptWidget::tr("Second Main Phase");
        case 9:
            return GamePromptWidget::tr("End Step");
        case 10:
            return GamePromptWidget::tr("Next Turn");
        default:
            return GamePromptWidget::tr("Pass Priority");
    }
}
} // namespace

GamePromptWidget::GamePromptWidget(QWidget *parent) : QWidget(parent)
{
    bindings = new RuledControlBindings(this);
    bindings->bind(QStringLiteral("primary"), {QKeySequence(Qt::Key_1), QKeySequence(Qt::KeypadModifier | Qt::Key_1)},
                   [this] { activatePrimaryAction(); });
    auto *layout = new QVBoxLayout(this);
    layout->setContentsMargins(6, 6, 6, 6);
    layout->setSpacing(4);

    promptLabel = new QLabel(this);
    promptLabel->setObjectName("promptLabel");
    promptLabel->setWordWrap(true);
    promptLabel->setMinimumHeight(34);
    layout->addWidget(promptLabel);

    auto *openingRowLayout = new QHBoxLayout;
    openingRowLayout->setSpacing(4);
    openingSeatLayout = new QHBoxLayout;
    openingSeatLayout->setSpacing(4);
    openingRowLayout->addLayout(openingSeatLayout);
    openingKeepButton = new QPushButton(this);
    openingKeepButton->setObjectName("openingKeepButton");
    openingMulliganButton = new QPushButton(this);
    openingMulliganButton->setObjectName("openingMulliganButton");
    openingKeepButton->hide();
    openingMulliganButton->hide();
    openingRowLayout->addWidget(openingKeepButton);
    openingRowLayout->addWidget(openingMulliganButton);
    openingBottomCancelButton = new QPushButton(this);
    openingBottomCancelButton->setObjectName("openingBottomCancelButton");
    openingBottomDoneButton = new QPushButton(this);
    openingBottomDoneButton->setObjectName("openingBottomDoneButton");
    openingBottomCancelButton->hide();
    openingBottomDoneButton->hide();
    openingRowLayout->addWidget(openingBottomCancelButton);
    openingRowLayout->addWidget(openingBottomDoneButton);
    layout->addLayout(openingRowLayout);
    connect(openingKeepButton, &QPushButton::clicked, this, &GamePromptWidget::ruledOpeningMulliganKeepRequested);
    connect(openingMulliganButton, &QPushButton::clicked, this, &GamePromptWidget::ruledOpeningMulliganRedrawRequested);
    connect(openingBottomCancelButton, &QPushButton::clicked, this, [this]() {
        if (effectiveMode() == PromptMode::CostSelection) {
            emit ruledCostSelectionCancelRequested();
        } else if (effectiveMode() == PromptMode::OpeningHandActions) {
            emit ruledOpeningHandCancelRequested();
        } else {
            emit ruledOpeningBottomCancelRequested();
        }
    });
    connect(openingBottomDoneButton, &QPushButton::clicked, this, [this]() {
        if (effectiveMode() == PromptMode::OpeningHandActions)
            emit ruledOpeningHandDoneRequested();
        else
            emit ruledOpeningBottomDoneRequested();
    });

    resolutionHandPickConfirmButton = new QPushButton(this);
    resolutionHandPickConfirmButton->setObjectName("resolutionHandPickConfirmButton");
    resolutionHandPickConfirmButton->hide();
    connect(resolutionHandPickConfirmButton, &QPushButton::clicked, this, [this]() {
        const PromptMode mode = effectiveMode();
        if (mode == PromptMode::AbilityAnnouncement && promptState.activationPayment &&
            promptState.activationPaymentRetryable) {
            emit ruledActivationPaymentRetryRequested(promptState.activationTransactionId,
                                                      promptState.activationRevision);
        } else if (mode == PromptMode::CostSelection) {
            emit ruledCostSelectionConfirmRequested();
        } else if (mode == PromptMode::ResolutionPick) {
            emit ruledResolutionHandPickConfirmRequested();
        }
    });
    layout->addWidget(resolutionHandPickConfirmButton);

    auto *resolutionPaymentRow = new QHBoxLayout;
    resolutionPaymentRow->setContentsMargins(0, 0, 0, 0);
    resolutionPaymentRow->setSpacing(4);
    resolutionPaymentConfirmButton = new QPushButton(this);
    resolutionPaymentConfirmButton->setObjectName("resolutionPaymentConfirmButton");
    resolutionPaymentConfirmButton->hide();
    connect(resolutionPaymentConfirmButton, &QPushButton::clicked, this,
            &GamePromptWidget::ruledResolutionPaymentConfirmRequested);
    resolutionPaymentRow->addWidget(resolutionPaymentConfirmButton);
    resolutionPaymentClearButton = new QPushButton(this);
    resolutionPaymentClearButton->setObjectName("resolutionPaymentClearButton");
    resolutionPaymentClearButton->hide();
    connect(resolutionPaymentClearButton, &QPushButton::clicked, this,
            &GamePromptWidget::ruledResolutionPaymentClearRequested);
    resolutionPaymentRow->addWidget(resolutionPaymentClearButton);
    resolutionPaymentDeclineButton = new QPushButton(this);
    resolutionPaymentDeclineButton->setObjectName("resolutionPaymentDeclineButton");
    resolutionPaymentDeclineButton->hide();
    connect(resolutionPaymentDeclineButton, &QPushButton::clicked, this, [this] {
        if (effectiveMode() == PromptMode::AttackPayment)
            emit ruledAttackPaymentCancelRequested();
        else
            emit ruledResolutionPaymentDeclineRequested();
    });
    resolutionPaymentRow->addWidget(resolutionPaymentDeclineButton);
    layout->addLayout(resolutionPaymentRow);

    choiceOptionsRow = new QVBoxLayout;
    choiceOptionsRow->setContentsMargins(0, 0, 0, 0);
    choiceOptionsRow->setSpacing(4);
    layout->addLayout(choiceOptionsRow);

    largeChoicePicker = new RuledLargeChoicePicker(this);
    largeChoicePicker->setObjectName(QStringLiteral("ruledLargeChoicePicker"));
    largeChoicePicker->hide();
    connect(largeChoicePicker, &RuledLargeChoicePicker::optionRequested, this, [this](int optionIndex) {
        if (effectiveMode() == PromptMode::ChoiceOptions && promptState.mode == PromptMode::ChoiceOptions) {
            emit ruledChoiceOptionRequested(optionIndex);
        }
    });
    layout->addWidget(largeChoicePicker);

    auto *cardNameRow = new QHBoxLayout;
    cardNameRow->setContentsMargins(0, 0, 0, 0);
    cardNameRow->setSpacing(4);
    cardNameEdit = new QLineEdit(this);
    cardNameEdit->setObjectName(QStringLiteral("ruledCardNameEdit"));
    cardNameEdit->hide();
    cardNameRow->addWidget(cardNameEdit);
    cardNameConfirmButton = new QPushButton(this);
    cardNameConfirmButton->setObjectName(QStringLiteral("ruledCardNameConfirm"));
    cardNameConfirmButton->setEnabled(false);
    cardNameConfirmButton->hide();
    cardNameRow->addWidget(cardNameConfirmButton);
    layout->addLayout(cardNameRow);
    const auto submitCardName = [this] {
        const QString name = cardNameEdit->text().trimmed();
        if (effectiveMode() == PromptMode::CardNameEntry && !name.isEmpty()) {
            emit ruledCardNameRequested(name);
        }
    };
    connect(cardNameEdit, &QLineEdit::textChanged, this,
            [this](const QString &text) { cardNameConfirmButton->setEnabled(!text.trimmed().isEmpty()); });
    connect(cardNameEdit, &QLineEdit::returnPressed, this, submitCardName);
    connect(cardNameConfirmButton, &QPushButton::clicked, this, submitCardName);

    zoneSelectionRow = new QHBoxLayout;
    zoneSelectionRow->setContentsMargins(0, 0, 0, 0);
    zoneSelectionRow->setSpacing(8);
    zoneSelectionHandCheckBox = new QCheckBox(this);
    zoneSelectionHandCheckBox->setObjectName("zoneSelectionHandCheckBox");
    zoneSelectionGraveyardCheckBox = new QCheckBox(this);
    zoneSelectionGraveyardCheckBox->setObjectName("zoneSelectionGraveyardCheckBox");
    zoneSelectionLibraryCheckBox = new QCheckBox(this);
    zoneSelectionLibraryCheckBox->setObjectName("zoneSelectionLibraryCheckBox");
    zoneSelectionConfirmButton = new QPushButton(this);
    zoneSelectionConfirmButton->setObjectName("zoneSelectionConfirmButton");
    for (auto *check : {zoneSelectionHandCheckBox, zoneSelectionGraveyardCheckBox,
                        zoneSelectionLibraryCheckBox}) {
        connect(check, &QCheckBox::toggled, this, [this]() { updateZoneSelectionControls(); });
        zoneSelectionRow->addWidget(check);
    }
    connect(zoneSelectionConfirmButton, &QPushButton::clicked, this, [this]() {
        const int optionIndex = matchingZoneSelectionOption();
        if (optionIndex >= 0) {
            emit ruledChoiceOptionRequested(optionIndex);
        }
    });
    zoneSelectionRow->addWidget(zoneSelectionConfirmButton);
    layout->addLayout(zoneSelectionRow);

    passPriorityButton = new QPushButton(this);
    passPriorityButton->setObjectName("passPriorityButton");
    connect(passPriorityButton, &QPushButton::clicked, this, &GamePromptWidget::passPriorityRequested);
    layout->addWidget(passPriorityButton);

    auto *combatRow = new QHBoxLayout;
    combatRow->setContentsMargins(0, 0, 0, 0);
    combatRow->setSpacing(4);

    confirmAttackersButton = new QPushButton(this);
    confirmAttackersButton->setObjectName("confirmAttackersButton");
    connect(confirmAttackersButton, &QPushButton::clicked, this, &GamePromptWidget::confirmAttackersRequested);
    combatRow->addWidget(confirmAttackersButton);

    bandAttackersButton = new QPushButton(this);
    bandAttackersButton->setObjectName("bandAttackersButton");
    connect(bandAttackersButton, &QPushButton::clicked, this, &GamePromptWidget::bandAttackersRequested);
    combatRow->addWidget(bandAttackersButton);

    confirmBlockersButton = new QPushButton(this);
    confirmBlockersButton->setObjectName("confirmBlockersButton");
    connect(confirmBlockersButton, &QPushButton::clicked, this, &GamePromptWidget::confirmBlockersRequested);
    combatRow->addWidget(confirmBlockersButton);

    resetBlockersButton = new QPushButton(this);
    resetBlockersButton->setObjectName("resetBlockersButton");
    connect(resetBlockersButton, &QPushButton::clicked, this, &GamePromptWidget::resetBlockersRequested);
    combatRow->addWidget(resetBlockersButton);

    confirmCombatDamageButton = new QPushButton(this);
    confirmCombatDamageButton->setObjectName("confirmCombatDamageButton");
    connect(confirmCombatDamageButton, &QPushButton::clicked, this, &GamePromptWidget::confirmCombatDamageRequested);
    combatRow->addWidget(confirmCombatDamageButton);

    cancelTargetingButton = new QPushButton(this);
    cancelTargetingButton->setObjectName("cancelTargetingButton");
    connect(cancelTargetingButton, &QPushButton::clicked, this, &GamePromptWidget::cancelTargetingRequested);

    declineClickChoiceButton = new QPushButton(this);
    declineClickChoiceButton->setObjectName("declineClickChoiceButton");
    declineClickChoiceButton->hide();
    connect(declineClickChoiceButton, &QPushButton::clicked, this, [this]() {
        if (effectiveMode() == PromptMode::CastCostObject) {
            emit ruledCastCostBackRequested();
        } else {
            emit declineClickChoiceRequested();
        }
    });

    castCostDeclineButton = new QPushButton(this);
    castCostDeclineButton->setObjectName("castCostDeclineButton");
    connect(castCostDeclineButton, &QPushButton::clicked, this, [this]() { emit ruledCastCostOptionRequested(-1); });

    confirmSpellDamageButton = new QPushButton(this);
    confirmSpellDamageButton->setObjectName("confirmSpellDamageButton");
    confirmSpellDamageButton->hide();
    connect(confirmSpellDamageButton, &QPushButton::clicked, this, &GamePromptWidget::confirmSpellDamageRequested);

    confirmTargetsButton = new QPushButton(this);
    confirmTargetsButton->setObjectName("confirmTargetsButton");
    connect(confirmTargetsButton, &QPushButton::clicked, this, [this]() {
        if (effectiveMode() == PromptMode::CastCostOptions || effectiveMode() == PromptMode::CastCostObject) {
            emit ruledCastCostConfirmRequested();
        } else {
            emit confirmTargetsRequested();
        }
    });

    undoLandTapButton = new QPushButton(this);
    undoLandTapButton->setObjectName("undoLandTapButton");
    connect(undoLandTapButton, &QPushButton::clicked, this, &GamePromptWidget::undoLandTapRequested);

    auto *actionRow = new QHBoxLayout;
    actionRow->setContentsMargins(0, 0, 0, 0);
    actionRow->setSpacing(4);
    actionRow->addWidget(cancelTargetingButton);
    actionRow->addWidget(declineClickChoiceButton);
    actionRow->addWidget(castCostDeclineButton);
    actionRow->addWidget(confirmTargetsButton);
    actionRow->addWidget(confirmSpellDamageButton);
    actionRow->addWidget(undoLandTapButton);
    layout->addLayout(actionRow);

    layout->addLayout(combatRow);

    fallbackPromptText = tr("Waiting for ruled action prompt...");
    updateCombatButtonsVisibility();
    retranslateUi();
}

void GamePromptWidget::activatePrimaryAction()
{
    if (auto *primary = primaryActionButton(); primary && primary->isEnabled())
        primary->click();
}

bool GamePromptWidget::primaryActionAvailable() const
{
    const auto *primary = primaryActionButton();
    return primary && primary->isEnabled();
}

QPushButton *GamePromptWidget::primaryActionButton() const
{
    QPushButton *primary = nullptr;
    for (auto *button : {passPriorityButton, confirmAttackersButton, confirmBlockersButton,
                         confirmCombatDamageButton, confirmSpellDamageButton, confirmTargetsButton,
                         openingKeepButton, openingBottomDoneButton, resolutionHandPickConfirmButton,
                         resolutionPaymentConfirmButton, zoneSelectionConfirmButton}) {
        if (button && !button->isHidden()) {
            if (primary)
                return nullptr; // An ambiguous layout never authorizes an implicit choice.
            primary = button;
        }
    }
    return primary;
}

void GamePromptWidget::retranslateUi()
{
    if (promptLabel->text().isEmpty() || promptLabel->text() == fallbackPromptText) {
        fallbackPromptText = tr("Waiting for ruled action prompt...");
        promptLabel->setText(fallbackPromptText);
    }
    updatePassPriorityButtonText();
    const bool activationPaymentRetryMode = effectiveMode() == PromptMode::AbilityAnnouncement &&
                                            promptState.activationPayment &&
                                            promptState.activationPaymentRetryable;
    resolutionHandPickConfirmButton->setText(activationPaymentRetryMode ? tr("Retry") : tr("Confirm"));
    confirmAttackersButton->setText(tr("OK"));
    bandAttackersButton->setText(formingBand ? tr("Finish Band") : tr("Band"));
    confirmBlockersButton->setText(tr("OK"));
    resetBlockersButton->setText(tr("Reset Blockers"));
    confirmCombatDamageButton->setText(tr("OK"));
    cancelTargetingButton->setText(tr("Cancel"));
    declineClickChoiceButton->setText(tr("Decline"));
    confirmTargetsButton->setText(tr("Confirm Targets"));
    confirmSpellDamageButton->setText(tr("Confirm Damage"));
    undoLandTapButton->setText(tr("Undo"));
    openingKeepButton->setText(tr("Keep"));
    openingMulliganButton->setText(tr("Mulligan"));
    openingBottomCancelButton->setText(tr("Cancel"));
    openingBottomDoneButton->setText(tr("Done"));
    updatePaymentButtonText();
    zoneSelectionHandCheckBox->setText(tr("Hand"));
    zoneSelectionGraveyardCheckBox->setText(tr("Graveyard"));
    zoneSelectionLibraryCheckBox->setText(tr("Library"));
    zoneSelectionConfirmButton->setText(tr("Confirm"));
    largeChoicePicker->retranslateUi();
    cardNameEdit->setPlaceholderText(tr("Card name"));
    cardNameConfirmButton->setText(tr("Choose"));
}

// ---------------------------------------------------------------------------------------
// Prompt mode
// ---------------------------------------------------------------------------------------

GamePromptWidget::PromptMode GamePromptWidget::effectiveMode() const
{
    // One priority chain, resolved here and nowhere else: a take-over mode outranks the
    // mid-cast targeting state, which outranks a parked click-a-permanent choice.
    switch (promptState.mode) {
        case PromptMode::CommandPending:
        case PromptMode::UpdatingGame:
        case PromptMode::ResolutionPick:
        case PromptMode::CostSelection:
        case PromptMode::ResolutionPayment:
        case PromptMode::AttackPayment:
        case PromptMode::ChoiceOptions:
        case PromptMode::AbilityAnnouncement:
        case PromptMode::CastCostOptions:
        case PromptMode::CastCostObject:
        case PromptMode::ZoneSelection:
        case PromptMode::WaitingForChoice:
        // The engine is hard-blocked on the ordering answer, so a leftover mid-cast targeting
        // state cannot legitimately coexist with it — this takes over.
        case PromptMode::TriggerOrder:
        case PromptMode::ReplacementEffect:
        case PromptMode::CardNameEntry:
        case PromptMode::OpeningChooseFirst:
        case PromptMode::OpeningMulligan:
        case PromptMode::OpeningBottom:
        case PromptMode::OpeningHandActions:
        case PromptMode::CleanupDiscard:
            return promptState.mode;
        default:
            break;
    }
    if (targetingSources) {
        return PromptMode::Targeting;
    }
    if (promptState.mode == PromptMode::ClickChoice) {
        return PromptMode::ClickChoice;
    }
    return PromptMode::Normal;
}

void GamePromptWidget::setRuledPromptState(RuledPromptState newState)
{
    const bool enteringZoneSelection =
        promptState.mode != PromptMode::ZoneSelection && newState.mode == PromptMode::ZoneSelection;
    const bool enteringCardName =
        promptState.mode != PromptMode::CardNameEntry && newState.mode == PromptMode::CardNameEntry;
    promptState = std::move(newState);
    // The typed name stays while the engine checks it, so a refused one can be corrected.
    if (promptState.mode != PromptMode::CardNameEntry && promptState.mode != PromptMode::CommandPending &&
        promptState.mode != PromptMode::UpdatingGame) {
        cardNameEdit->clear();
    }
    const bool useLargePicker = usesLargeChoicePicker();
    updatePaymentButtonText();
    qDeleteAll(choiceOptionButtons);
    choiceOptionButtons.clear();
    if (useLargePicker) {
        QVector<RuledLargeChoicePicker::Option> options;
        options.reserve(promptState.choiceOptions.size());
        for (const auto &option : promptState.choiceOptions) {
            options.append({option.index, option.label, option.enabled});
        }
        largeChoicePicker->setOptions(options);
    } else {
        largeChoicePicker->clear();
    }
    for (const auto &option : promptState.choiceOptions) {
        if (promptState.mode == PromptMode::ZoneSelection || useLargePicker) {
            continue;
        }
        auto *button = new QPushButton(wrappedChoiceText(option.label, font()), this);
        button->setAccessibleName(option.label);
        button->setObjectName(QStringLiteral("ruledChoiceOptionButton_%1").arg(option.index));
        button->setEnabled(option.enabled);
        connect(button, &QPushButton::clicked, this, [this, index = option.index, mode = promptState.mode,
                transaction = promptState.activationTransactionId, revision = promptState.activationRevision] {
            if (mode == PromptMode::AbilityAnnouncement) {
                emit ruledActivationChoiceRequested(index, transaction, revision);
            } else if (promptState.mode == PromptMode::CastCostOptions) {
                emit ruledCastCostOptionRequested(index);
            } else {
                emit ruledChoiceOptionRequested(index);
            }
        });
        choiceOptionsRow->addWidget(button);
        choiceOptionButtons.append(button);
    }
    if (enteringZoneSelection) {
        const QSignalBlocker handBlocker(zoneSelectionHandCheckBox);
        const QSignalBlocker graveyardBlocker(zoneSelectionGraveyardCheckBox);
        const QSignalBlocker libraryBlocker(zoneSelectionLibraryCheckBox);
        zoneSelectionHandCheckBox->setChecked(false);
        zoneSelectionGraveyardCheckBox->setChecked(false);
        zoneSelectionLibraryCheckBox->setChecked(false);
    }
    // Keep one button per engine-authored seat, including synthetic multi-seat offers.
    qDeleteAll(openingPickSeatButtons);
    openingPickSeatButtons.clear();
    if (promptState.mode == PromptMode::OpeningChooseFirst) {
        for (int i = 0; i < promptState.openingPickSeatIds.size(); ++i) {
            const int seatId = promptState.openingPickSeatIds[i];
            const QString name = promptState.openingPickSeatNames.value(i);
            auto *button = new QPushButton(name.isEmpty() ? tr("Player %1").arg(seatId) : name, this);
            button->setObjectName(QStringLiteral("openingPickSeatButton%1").arg(i + 1));
            openingSeatLayout->addWidget(button);
            openingPickSeatButtons.append(button);
            connect(button, &QPushButton::clicked, this, [this, seatId] {
                emit ruledOpeningPickSeatRequested(seatId);
            });
        }
    }
    applyPromptStateText();
    updateCombatButtonsVisibility();
    refreshPromptLabel();
    if (enteringCardName) {
        cardNameEdit->setFocus();
    }
}

void GamePromptWidget::setCardNameSuggestions(const QStringList &names)
{
    auto *completer = new QCompleter(names, cardNameEdit);
    completer->setCaseSensitivity(Qt::CaseInsensitive);
    completer->setFilterMode(Qt::MatchContains);
    completer->setMaxVisibleItems(10);
    delete cardNameEdit->completer();
    cardNameEdit->setCompleter(completer);
}

void GamePromptWidget::updatePaymentButtonText()
{
    // Paying an offered {X} can be refused; contributing to a shared pool is only ever zero or more.
    const bool offered = promptState.canDecline;
    resolutionPaymentConfirmButton->setText(offered ? tr("Confirm Payment") : tr("Confirm Contribution"));
    resolutionPaymentClearButton->setText(offered ? tr("Clear Payment") : tr("Clear Contribution"));
    resolutionPaymentDeclineButton->setText(promptState.mode == PromptMode::AttackPayment ? tr("Cancel Attack")
                                                                                          : tr("Decline"));
}

bool GamePromptWidget::usesLargeChoicePicker() const
{
    // Resolution branches may contain the full creature-type vocabulary. Keep the current
    // button layout for small choices and every non-resolution choice mode.
    return promptState.mode == PromptMode::ChoiceOptions && promptState.choiceOptions.size() > 20;
}

void GamePromptWidget::applyPromptStateText()
{
    switch (promptState.mode) {
        case PromptMode::CommandPending:
            // Preserve the last settled prompt during the sub-150 ms input lock.
            return;
        case PromptMode::UpdatingGame:
            setPromptText(tr("Updating game%1").arg(QChar(0x2026)));
            return;
        case PromptMode::CleanupDiscard:
            if (promptState.required > 0) {
                setPromptText(tr("Cleanup — discard %2 card(s) to reach hand size 7. Selected: %1 of %2. Click hand "
                                 "cards to toggle; click again to deselect.")
                                  .arg(promptState.selected)
                                  .arg(promptState.required));
            }
            return;
        case PromptMode::OpeningChooseFirst:
            setPromptText(tr("Choose who goes first."));
            return;
        case PromptMode::OpeningMulligan:
            setPromptText(tr("Mulligan to %1 or keep these %2?")
                              .arg(promptState.openingRedrawHandSize)
                              .arg(promptState.openingKeepHandSize));
            return;
        case PromptMode::OpeningBottom:
            setPromptText(tr("Put %1 card(s) to the bottom of your library.").arg(promptState.required));
            return;
        case PromptMode::OpeningHandActions:
            setPromptText(promptState.text);
            return;
        case PromptMode::ClickChoice:
        case PromptMode::ResolutionPick:
        case PromptMode::CostSelection:
        case PromptMode::ResolutionPayment:
        case PromptMode::AttackPayment:
        case PromptMode::ChoiceOptions:
        case PromptMode::AbilityAnnouncement:
        case PromptMode::CastCostOptions:
        case PromptMode::CastCostObject:
        case PromptMode::ZoneSelection:
        case PromptMode::WaitingForChoice:
        case PromptMode::TriggerOrder:
        case PromptMode::ReplacementEffect:
        case PromptMode::CardNameEntry:
            // Engine-authored: the caller passed the prompt the engine wrote.
            setPromptText(promptState.text);
            return;
        case PromptMode::Normal:
            if (!promptState.text.isEmpty()) {
                setPromptText(promptState.text);
            } else if (effectiveMode() == PromptMode::Normal) {
                // Nothing owns the label any more; refreshPromptLabel() recomposes it below.
                setPromptText({});
            }
            return;
        case PromptMode::Targeting:
            // Never pushed — see PromptMode::Targeting.
            return;
    }
}

void GamePromptWidget::setMultiTargetSelectionCount(int selected, int minTargets, int maxTargets)
{
    multiTargetSelectedCount = selected;
    multiTargetMinCount = minTargets;
    multiTargetMaxCount = maxTargets;
    updateCombatButtonsVisibility();
    refreshTargetingPromptText();
}

void GamePromptWidget::setSpellDamageAllocationStatus(bool active, int assigned, int total, bool counters)
{
    spellDamageAllocationMode = active;
    if (active) {
        const bool legal = (total > 0 && assigned == total);
        const QString text = counters ? tr("Distribute %1 counters — %2/%3 assigned. "
                                           "Click targets to add, right-click to reduce.")
                                      : tr("Assign %1 damage — %2/%3 assigned. "
                                           "Click targets to add, right-click to reduce.");
        setPromptText(text.arg(total).arg(assigned).arg(total));
        confirmSpellDamageButton->setText(counters ? tr("Confirm Counters") : tr("Confirm Damage"));
        confirmSpellDamageButton->setEnabled(legal);
        emit primaryActionAvailabilityChanged();
    }
    updateCombatButtonsVisibility();
}

void GamePromptWidget::setPromptText(const QString &promptText)
{
    if (promptText.trimmed().isEmpty()) {
        promptLabel->setText(fallbackPromptText);
        return;
    }
    promptLabel->setText(promptText.trimmed());
}

void GamePromptWidget::setPromptFromRuledLog(const QString &ruledLog)
{
    const QString prompt = extractPrimaryPrompt(ruledLog);
    if (prompt.isEmpty()) {
        setPromptText({});
        return;
    }
    setPromptText(prompt);
}

void GamePromptWidget::setPassPriorityEnabled(bool enabled)
{
    passPriorityButton->setEnabled(enabled);
    emit primaryActionAvailabilityChanged();
}

void GamePromptWidget::setActivePhase(int phase)
{
    if (phase == currentActivePhase) {
        return;
    }
    currentActivePhase = phase;
    updatePassPriorityButtonText();
    refreshPromptLabel();
}

void GamePromptWidget::setLocalPlayerHasPriority(bool hasPriority)
{
    if (localPlayerHasPriority == hasPriority) {
        return;
    }
    localPlayerHasPriority = hasPriority;
    updateCombatButtonsVisibility();
    refreshPromptLabel();
}

void GamePromptWidget::setCombatMode(CombatMode mode, bool localPlayerHasButtons, bool declarationSatisfied,
                                     bool choosingDefender, const QString &attackExplanation)
{
    if (mode == currentCombatMode && localPlayerHasButtons == localPlayerHasCombatButtons &&
        declarationSatisfied == combatDeclarationSatisfied && choosingDefender == choosingAttackDefender &&
        attackExplanation == attackDeclarationExplanation) {
        return;
    }
    combatDeclarationSatisfied = declarationSatisfied;
    attackDeclarationExplanation = attackExplanation;
    choosingAttackDefender = choosingDefender;
    // Clear the sticky rejection label whenever we leave the "defender has buttons" state:
    // either the phase advanced past declare-blockers, or legal blocks were accepted and the
    // local player no longer has blocker buttons (blockersSubmittedThisStep flipped true).
    if (!stickyBlockerError.isEmpty() &&
        (mode != CombatMode::DeclareBlockers || !localPlayerHasButtons)) {
        stickyBlockerError.clear();
    }
    currentCombatMode = mode;
    localPlayerHasCombatButtons = localPlayerHasButtons;
    updateCombatButtonsVisibility();
    updatePassPriorityButtonText();
    refreshPromptLabel();
}

void GamePromptWidget::setBandForming(bool available, bool forming)
{
    if (available == bandAvailable && forming == formingBand) {
        return;
    }
    bandAvailable = available;
    formingBand = forming;
    bandAttackersButton->setText(formingBand ? tr("Finish Band") : tr("Band"));
    updateCombatButtonsVisibility();
    refreshPromptLabel();
}

void GamePromptWidget::setStickyBlockerError(const QString &msg)
{
    stickyBlockerError = msg;
    refreshPromptLabel();
}

void GamePromptWidget::setTargetingSource(TargetingSource source, bool active)
{
    const TargetingSources next = active ? (targetingSources | source) : (targetingSources & ~TargetingSources(source));
    if (next == targetingSources) {
        return;
    }
    targetingSources = next;
    updateCombatButtonsVisibility();
    refreshPromptLabel();
}

void GamePromptWidget::setTargetingMode(bool enabled, const QString &effectText)
{
    // Unlike the other two sources this one always re-announces itself: re-entering targeting for
    // a different mode of the same spell must replace the effect text on the label.
    if (enabled) {
        targetingPromptText = effectText.trimmed();
    }
    setTargetingSource(TargetingSource::SpellTargetSelection, enabled);
    updateCombatButtonsVisibility();
    refreshTargetingPromptText();
}

void GamePromptWidget::setRuledStackHasItems(bool hasItems)
{
    if (ruledStackHasItems == hasItems) {
        return;
    }
    ruledStackHasItems = hasItems;
    updatePassPriorityButtonText();
    refreshPromptLabel();
}

void GamePromptWidget::setFirstStrikeStepPending(bool pending)
{
    if (firstStrikeStepPending == pending) {
        return;
    }
    firstStrikeStepPending = pending;
    updatePassPriorityButtonText();
}

void GamePromptWidget::setFirstStrikeDamageStepActive(bool active)
{
    if (firstStrikeDamageStepActive == active) {
        return;
    }
    firstStrikeDamageStepActive = active;
    updatePassPriorityButtonText();
    refreshPromptLabel();
}

void GamePromptWidget::setLandTapUndoAvailable(bool available)
{
    if (landTapUndoAvailable == available) {
        return;
    }
    landTapUndoAvailable = available;
    updateCombatButtonsVisibility();
}

void GamePromptWidget::setSpellCastPending(bool pending)
{
    setTargetingSource(TargetingSource::SpellCastPending, pending);
}

void GamePromptWidget::setActivatedAbilityTargetPending(bool pending, const QString &promptText)
{
    if (pending) {
        targetingPromptText = promptText.trimmed();
        multiTargetSelectedCount = 0;
        multiTargetMinCount = 0;
        multiTargetMaxCount = -1;
    }
    if (targetingSources.testFlag(TargetingSource::AbilityTargetPending) == pending) {
        refreshTargetingPromptText();
        return;
    }
    setTargetingSource(TargetingSource::AbilityTargetPending, pending);
    refreshTargetingPromptText();
}

void GamePromptWidget::refreshTargetingPromptText()
{
    if (effectiveMode() != PromptMode::Targeting || targetingPromptText.isEmpty()) {
        return;
    }
    QString text = targetingPromptText;
    if (multiTargetMaxCount >= 0) {
        text += tr("\nSelected: %1 (%2–%3).")
                    .arg(multiTargetSelectedCount)
                    .arg(multiTargetMinCount)
                    .arg(multiTargetMaxCount);
    }
    setPromptText(text);
}

void GamePromptWidget::setCombatDamageStatus(const QString &sourceName, int assigned, int total,
                                              int playerDamage, bool legal)
{
    if (sourceName.isEmpty()) {
        confirmCombatDamageButton->setEnabled(false);
        emit primaryActionAvailabilityChanged();
        return;
    }
    QString detail;
    if (playerDamage > 0) {
        // Trample: show what the blockers get and what goes past them separately.
        detail = tr("Assigned %1 to blockers, %2 tramples over (of %3).").arg(assigned).arg(playerDamage).arg(total);
    } else {
        detail = tr("Assigned %1 of %2.").arg(assigned).arg(total);
    }
    setPromptText(tr("Assign combat damage for %1\n%2").arg(sourceName).arg(detail));
    confirmCombatDamageButton->setEnabled(legal);
    emit primaryActionAvailabilityChanged();
}

void GamePromptWidget::hideActionAndCombatButtons()
{
    passPriorityButton->setVisible(false);
    confirmAttackersButton->setVisible(false);
    bandAttackersButton->setVisible(false);
    confirmBlockersButton->setVisible(false);
    resetBlockersButton->setVisible(false);
    confirmCombatDamageButton->setVisible(false);
    cancelTargetingButton->setVisible(false);
    declineClickChoiceButton->setVisible(false);
    confirmTargetsButton->setVisible(false);
    undoLandTapButton->setVisible(false);
    resolutionPaymentDeclineButton->setVisible(false);
}

int GamePromptWidget::matchingZoneSelectionOption() const
{
    if (effectiveMode() != PromptMode::ZoneSelection) {
        return -1;
    }
    QSet<int> selected;
    if (zoneSelectionHandCheckBox->isChecked()) {
        selected.insert(1);
    }
    if (zoneSelectionGraveyardCheckBox->isChecked()) {
        selected.insert(2);
    }
    if (zoneSelectionLibraryCheckBox->isChecked()) {
        selected.insert(3);
    }
    for (const auto &option : promptState.choiceOptions) {
        if (!option.enabled) {
            continue;
        }
        const QSet<int> authored(option.searchZones.cbegin(), option.searchZones.cend());
        if (!authored.isEmpty() && authored == selected) {
            return option.index;
        }
    }
    return -1;
}

void GamePromptWidget::updateZoneSelectionControls()
{
    const auto notifyAvailability = qScopeGuard([this] { emit primaryActionAvailabilityChanged(); });
    const bool active = effectiveMode() == PromptMode::ZoneSelection;
    QSet<int> available;
    if (active) {
        for (const auto &option : promptState.choiceOptions) {
            for (const int zone : option.searchZones) {
                available.insert(zone);
            }
        }
    }
    zoneSelectionHandCheckBox->setVisible(active && available.contains(1));
    zoneSelectionGraveyardCheckBox->setVisible(active && available.contains(2));
    zoneSelectionLibraryCheckBox->setVisible(active && available.contains(3));
    zoneSelectionConfirmButton->setVisible(active);
    zoneSelectionConfirmButton->setEnabled(active && matchingZoneSelectionOption() >= 0);
}

void GamePromptWidget::updateCombatButtonsVisibility()
{
    const auto notifyAvailability = qScopeGuard([this] { emit primaryActionAvailabilityChanged(); });
    const PromptMode mode = effectiveMode();
    castCostDeclineButton->setVisible((mode == PromptMode::CastCostOptions || mode == PromptMode::CastCostObject) &&
                                      promptState.canDecline);
    castCostDeclineButton->setText(promptState.castCostSkipLabel.isEmpty()
                                       ? tr("Decline")
                                       : tr("Decline — %1").arg(promptState.castCostSkipLabel));
    declineClickChoiceButton->setText(
        mode == PromptMode::CastCostObject
            ? tr("Back")
            : (promptState.clickChoiceDeclineLabel.isEmpty() ? tr("Decline")
                                                               : promptState.clickChoiceDeclineLabel));
    confirmSpellDamageButton->setVisible(false);

    // Mode-owned buttons: shown by exactly one mode each, hidden everywhere else.
    const bool showSeatPicks = mode == PromptMode::OpeningChooseFirst && !promptState.openingPickSeatIds.isEmpty();
    for (auto *button : openingPickSeatButtons)
        button->setVisible(showSeatPicks);
    openingKeepButton->setVisible(mode == PromptMode::OpeningMulligan && promptState.openingCanKeep);
    openingMulliganButton->setVisible(mode == PromptMode::OpeningMulligan && promptState.openingCanRedraw);
    openingBottomCancelButton->setVisible((mode == PromptMode::OpeningBottom && promptState.selected >= 1) ||
                                          (mode == PromptMode::OpeningHandActions && promptState.selected >= 1) ||
                                          (mode == PromptMode::CostSelection && promptState.canCancel));
    openingBottomDoneButton->setText(mode == PromptMode::OpeningHandActions
        ? (promptState.selected ? tr("Begin") : tr("Finish")) : tr("Done"));
    openingBottomDoneButton->setVisible((mode == PromptMode::OpeningBottom && promptState.required > 0 &&
                                        promptState.selected == promptState.required) ||
                                       (mode == PromptMode::OpeningHandActions && promptState.openingHandConfirmable));
    const bool activationPaymentRetryMode = mode == PromptMode::AbilityAnnouncement && promptState.activationPayment &&
                                            promptState.activationPaymentRetryable;
    resolutionHandPickConfirmButton->setText(activationPaymentRetryMode ? tr("Retry") : tr("Confirm"));
    resolutionHandPickConfirmButton->setVisible(mode == PromptMode::ResolutionPick || mode == PromptMode::CostSelection ||
                                                activationPaymentRetryMode);
    resolutionPaymentConfirmButton->setVisible(mode == PromptMode::ResolutionPayment &&
                                                promptState.variableManaContribution);
    resolutionPaymentConfirmButton->setEnabled(promptState.variableManaContribution &&
                                               promptState.paymentCurrentlyLegal);
    resolutionPaymentClearButton->setVisible(mode == PromptMode::ResolutionPayment &&
                                             promptState.variableManaContribution);
    resolutionPaymentDeclineButton->setVisible((mode == PromptMode::ResolutionPayment &&
                                                 (!promptState.variableManaContribution || promptState.canDecline)) ||
                                               mode == PromptMode::AttackPayment);
    for (auto *button : choiceOptionButtons) {
        button->setVisible(!usesLargeChoicePicker() &&
                           (mode == PromptMode::ChoiceOptions || mode == PromptMode::CastCostOptions ||
                            mode == PromptMode::AbilityAnnouncement));
    }
    largeChoicePicker->setVisible(usesLargeChoicePicker() && mode == PromptMode::ChoiceOptions);
    cardNameEdit->setVisible(mode == PromptMode::CardNameEntry);
    cardNameConfirmButton->setVisible(mode == PromptMode::CardNameEntry);
    updateZoneSelectionControls();
    declineClickChoiceButton->setVisible((mode == PromptMode::ClickChoice || mode == PromptMode::ChoiceOptions ||
                                          mode == PromptMode::ResolutionPick || mode == PromptMode::CostSelection ||
                                          mode == PromptMode::ZoneSelection) &&
                                         promptState.canDecline);
    resolutionHandPickConfirmButton->setEnabled(
        activationPaymentRetryMode ||
        (mode == PromptMode::ResolutionPick && promptState.resolutionPickConfirmable) ||
        (mode == PromptMode::CostSelection &&
         promptState.costSelectionConfirmable.value_or(promptState.selected >= promptState.required)));

    // Every take-over mode suppresses the priority / combat / targeting controls.
    if (mode != PromptMode::Normal && mode != PromptMode::Targeting) {
        hideActionAndCombatButtons();
        cancelTargetingButton->setVisible(mode == PromptMode::CastCostOptions || mode == PromptMode::CastCostObject ||
                                         (mode == PromptMode::AbilityAnnouncement && promptState.canCancel));
        declineClickChoiceButton->setVisible(
            mode == PromptMode::CastCostObject ||
            ((mode == PromptMode::ClickChoice || mode == PromptMode::ChoiceOptions ||
              mode == PromptMode::ResolutionPick || mode == PromptMode::CostSelection ||
              mode == PromptMode::ZoneSelection) &&
             promptState.canDecline));
        resolutionPaymentConfirmButton->setVisible(mode == PromptMode::ResolutionPayment &&
                                                   promptState.variableManaContribution);
        resolutionPaymentConfirmButton->setEnabled(promptState.variableManaContribution &&
                                                   promptState.paymentCurrentlyLegal);
        resolutionPaymentClearButton->setVisible(mode == PromptMode::ResolutionPayment &&
                                                 promptState.variableManaContribution);
        resolutionPaymentDeclineButton->setVisible((mode == PromptMode::ResolutionPayment &&
                                                 (!promptState.variableManaContribution || promptState.canDecline)) ||
                                                   mode == PromptMode::AttackPayment);
        undoLandTapButton->setVisible((mode == PromptMode::ResolutionPayment ||
                                      mode == PromptMode::AttackPayment ||
                                      (mode == PromptMode::AbilityAnnouncement && promptState.activationPayment)) && landTapUndoAvailable);
        confirmTargetsButton->setText(
            mode == PromptMode::CastCostOptions || mode == PromptMode::CastCostObject ? tr("Confirm Costs")
                                                                                       : tr("Confirm Targets"));
        confirmTargetsButton->setVisible((mode == PromptMode::ClickChoice && promptState.max >= 0) ||
                                         (mode == PromptMode::CastCostOptions && promptState.max > 1) ||
                                         (mode == PromptMode::CastCostObject &&
                                          promptState.castCostSelectionRequiresConfirmation));
        confirmTargetsButton->setEnabled(
            mode == PromptMode::CastCostObject
                ? promptState.castCostSelectionConfirmable
                : promptState.selected >= promptState.required && promptState.selected <= promptState.max);
        return;
    }

    if (mode == PromptMode::Targeting) {
        hideActionAndCombatButtons();
        cancelTargetingButton->setVisible(true);
        if (spellDamageAllocationMode) {
            // enabled state is managed by setSpellDamageAllocationStatus
            confirmSpellDamageButton->setVisible(true);
            return;
        }
        // Variable and optional target ranges need confirmation; required exactly-one groups
        // complete directly on the target click.
        confirmTargetsButton->setVisible((targetingSources.testFlag(TargetingSource::SpellTargetSelection) ||
                                          targetingSources.testFlag(TargetingSource::AbilityTargetPending)) &&
                                         multiTargetMaxCount >= 0 && multiTargetSelectedCount >= 0);
        confirmTargetsButton->setEnabled(multiTargetSelectedCount >= multiTargetMinCount &&
                                         multiTargetSelectedCount <= multiTargetMaxCount);
        return;
    }

    const bool showAttackers =
        localPlayerHasPriority && currentCombatMode == CombatMode::DeclareAttackers && localPlayerHasCombatButtons;
    const bool showBlockers =
        localPlayerHasPriority && currentCombatMode == CombatMode::DeclareBlockers && localPlayerHasCombatButtons;
    // Assign combat damage UI is driven by the engine's offer, not priority.
    const bool showCombatDamage =
        currentCombatMode == CombatMode::AssignCombatDamage && localPlayerHasCombatButtons;
    const bool waitingOnOpponentCombatDamage =
        currentCombatMode == CombatMode::AssignCombatDamage && !localPlayerHasCombatButtons;
    passPriorityButton->setVisible(localPlayerHasPriority && !showAttackers && !showBlockers && !showCombatDamage &&
                                   !waitingOnOpponentCombatDamage);
    confirmAttackersButton->setVisible(showAttackers);
    bandAttackersButton->setVisible(showAttackers && (bandAvailable || formingBand));
    confirmBlockersButton->setVisible(showBlockers);
    // CR 508.1d / 509.1c: gray out OK while a required attacker/blocker is still unstaged, so the
    // player cannot submit a declaration the engine would reject (which softlocks the combat step).
    confirmAttackersButton->setEnabled(combatDeclarationSatisfied);
    confirmBlockersButton->setEnabled(combatDeclarationSatisfied);
    if (showAttackers) {
        confirmAttackersButton->setToolTip(
            combatDeclarationSatisfied
                ? QString()
                : choosingAttackDefender
                      ? tr("Choose what this creature attacks before confirming.")
                      : attackDeclarationExplanation.isEmpty()
                            ? tr("Satisfy the attack requirements before confirming.")
                            : attackDeclarationExplanation);
    }
    if (showBlockers) {
        confirmBlockersButton->setToolTip(
            combatDeclarationSatisfied
                ? QString()
                : tr("You must block with all creatures that are required to block."));
    }
    resetBlockersButton->setVisible(showBlockers);
    confirmCombatDamageButton->setVisible(showCombatDamage);
    cancelTargetingButton->setVisible(false);
    confirmTargetsButton->setVisible(false);
    undoLandTapButton->setVisible(localPlayerHasPriority && landTapUndoAvailable && !showAttackers && !showBlockers &&
                                   !showCombatDamage && !waitingOnOpponentCombatDamage);
}

void GamePromptWidget::updatePassPriorityButtonText()
{
    if (ruledStackHasItems) {
        passPriorityButton->setText(tr("No Response"));
        return;
    }
    // CR 510.4: the button is always a forward-label (the step we are passing *into*).
    // Inside the first-strike damage substep, pressing passes into the regular combat-damage
    // step, so the label is "Combat Damage".
    // While a first-strike substep is still pending (declare-blockers phase with a FS/DS
    // combatant already in combat), pressing will lead into the first-strike step, so
    // "First Strike Damage".
    if (firstStrikeDamageStepActive) {
        passPriorityButton->setText(tr("Combat Damage"));
        return;
    }
    if (firstStrikeStepPending && currentCombatMode == CombatMode::DeclareBlockers) {
        passPriorityButton->setText(tr("First Strike Damage"));
        return;
    }
    passPriorityButton->setText(nextStepButtonTextForPhase(currentActivePhase));
}

void GamePromptWidget::setActivePlayerName(const QString &name)
{
    activePlayerName = name;
    refreshPromptLabel();
}

void GamePromptWidget::setPriorityPlayerName(const QString &name)
{
    priorityPlayerName = name;
    refreshPromptLabel();
}

void GamePromptWidget::setLocalPlayerIsActive(bool isActive)
{
    localPlayerIsActive = isActive;
    refreshPromptLabel();
}

void GamePromptWidget::refreshPromptLabel()
{
    switch (effectiveMode()) {
        case PromptMode::Normal:
            // A caller-supplied line (e.g. the opening phase's "Waiting for …") outranks the
            // composed phase/priority line below.
            if (!promptState.text.isEmpty()) {
                return;
            }
            break;
        default:
            // Every other mode owns the label; applyPromptStateText / the targeting setters wrote it.
            return;
    }
    if (currentCombatMode == CombatMode::AssignCombatDamage) {
        return;
    }

    const QString &waitName = priorityPlayerName.isEmpty() ? activePlayerName : priorityPlayerName;

    if (currentCombatMode == CombatMode::DeclareAttackers) {
        if (localPlayerHasCombatButtons) {
            if (choosingAttackDefender) {
                promptLabel->setText(
                    tr("%1's Declare Attackers step. Choose an opponent or other legal defender to attack.")
                        .arg(activePlayerName));
            } else if (formingBand) {
                promptLabel->setText(tr("Click attackers to put them in a band or take them out: any number with "
                                        "banding, and at most one without."));
            } else if (!combatDeclarationSatisfied) {
                promptLabel->setText(
                    tr("%1's Declare Attackers step. %2").arg(activePlayerName,
                        attackDeclarationExplanation.isEmpty()
                            ? tr("Satisfy the attack requirements before confirming.")
                            : attackDeclarationExplanation));
            } else {
                promptLabel->setText(tr("%1's Declare Attackers step. Choose attackers.").arg(activePlayerName));
            }
        } else if (localPlayerHasPriority) {
            promptLabel->setText(
                tr("%1's Declare Attackers step. Cast instants and activate abilities.").arg(activePlayerName));
        } else {
            promptLabel->setText(tr("Waiting for %1...").arg(waitName));
        }
        return;
    }
    if (currentCombatMode == CombatMode::DeclareBlockers) {
        if (localPlayerHasCombatButtons) {
            if (!stickyBlockerError.isEmpty()) {
                promptLabel->setText(stickyBlockerError);
            } else if (!combatDeclarationSatisfied) {
                promptLabel->setText(
                    tr("%1's Declare Blockers step. Some creatures must block — declare them to continue.")
                        .arg(activePlayerName));
            } else {
                promptLabel->setText(tr("%1's Declare Blockers step. Choose blockers.").arg(activePlayerName));
            }
        } else if (localPlayerHasPriority) {
            promptLabel->setText(
                tr("%1's Declare Blockers step. Cast instants and activate abilities.").arg(activePlayerName));
        } else {
            promptLabel->setText(tr("Waiting for %1...").arg(waitName));
        }
        return;
    }

    if (activePlayerName.isEmpty()) {
        return;
    }

    if (!localPlayerHasPriority) {
        promptLabel->setText(tr("Waiting for %1...").arg(waitName));
        return;
    }

    // CR 510.4: phase 7 hosts both the first-strike and regular combat damage substeps; use a
    // distinct label while inside the first-strike substep so the prompt doesn't read like a
    // generic "Combat Damage Step".
    const QString phaseName = firstStrikeDamageStepActive
        ? tr("First Strike Damage Step")
        : currentPhaseDisplayName(currentActivePhase);
    if (phaseName.isEmpty()) {
        return;
    }
    const bool isMyMainPhase = localPlayerIsActive && (currentActivePhase == 3 || currentActivePhase == 9) && !ruledStackHasItems;
    const QString actions = isMyMainPhase
        ? tr("Cast spells, activate abilities, and play land.")
        : tr("Cast instants and activate abilities.");
    promptLabel->setText(tr("%1's %2. %3").arg(activePlayerName, phaseName, actions));
}

QJsonObject GamePromptWidget::diagnosticSnapshot() const
{
    const auto modeName = [](PromptMode mode) {
        return QString::fromLatin1(QMetaEnum::fromType<PromptMode>().valueToKey(static_cast<int>(mode)));
    };
    QJsonObject result{{"effective_mode", modeName(effectiveMode())},
                       {"requested_mode", modeName(promptState.mode)},
                       {"text", promptState.text},
                       {"required", promptState.required},
                       {"selected", promptState.selected},
                       {"max", promptState.max},
                       {"can_decline", promptState.canDecline},
                       {"can_cancel", promptState.canCancel},
                       {"payment_currently_legal", promptState.paymentCurrentlyLegal},
                       {"variable_mana_contribution", promptState.variableManaContribution},
                       {"generic_mana_cost", promptState.genericManaCost},
                       {"targeting_sources", static_cast<int>(targetingSources)},
                       {"targeting_text", targetingPromptText},
                       {"fallback_text", fallbackPromptText},
                       {"target_selected_count", multiTargetSelectedCount},
                       {"target_min_count", multiTargetMinCount},
                       {"target_max_count", multiTargetMaxCount},
                       {"phase", currentActivePhase},
                       {"local_has_priority", localPlayerHasPriority},
                       {"combat_declaration_satisfied", combatDeclarationSatisfied},
                       {"sticky_blocker_error", stickyBlockerError},
                       {"cast_cost_confirmable", promptState.castCostSelectionConfirmable},
                       {"cast_cost_requires_confirmation", promptState.castCostSelectionRequiresConfirmation}};
    QJsonObject buttons;
    for (const auto *button : findChildren<QPushButton *>()) {
        auto key = button->objectName();
        if (key.isEmpty())
            key = QString("choice-%1").arg(buttons.size());
        buttons.insert(key, QJsonObject{{"text", button->text()},
                                        {"enabled", button->isEnabled()},
                                        {"hidden", button->isHidden()},
                                        {"visible", button->isVisible()}});
    }
    result.insert("buttons", buttons);
    QJsonArray labels, options, seats;
    for (const auto *label : findChildren<QLabel *>())
        labels.append(QJsonObject{{"text", label->text()}, {"visible", label->isVisible()}});
    for (const auto &option : promptState.choiceOptions) {
        QJsonArray zones;
        for (const auto zone : option.searchZones)
            zones.append(zone);
        options.append(QJsonObject{
            {"index", option.index}, {"label", option.label}, {"enabled", option.enabled}, {"search_zones", zones}});
    }
    for (const auto seat : promptState.openingPickSeatIds)
        seats.append(seat);
    result.insert("labels", labels);
    result.insert("choice_options", options);
    result.insert("opening_seat_ids", seats);
    return result;
}
