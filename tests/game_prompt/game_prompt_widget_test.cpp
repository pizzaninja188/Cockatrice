#include "game/ruled/ruled_resolution_choice_dialog.h"
#include "game/ruled/ruled_counter_quantity_dialog.h"
#include "game/ruled/ruled_control_bindings.h"
#include "game_prompt_widget.h"

#include <QApplication>
#include <QCheckBox>
#include <QDialog>
#include <QDialogButtonBox>
#include <QLabel>
#include <QKeyEvent>
#include <QLineEdit>
#include <QListWidget>
#include <QPushButton>
#include <QSignalSpy>
#include <QTest>
#include <QTimer>
#include <gtest/gtest.h>

#include <limits>

namespace
{
using CounterDialog = RuledCounterQuantityDialog;
using CounterContext = CounterDialog::Context;

QLineEdit *counterInput(CounterDialog &dialog, quint32 optionId)
{
    return dialog.findChild<QLineEdit *>(QStringLiteral("counterQuantityInput_") + QString::number(optionId));
}

QPushButton *counterButton(CounterDialog &dialog, const char *objectName)
{
    return dialog.findChild<QPushButton *>(objectName);
}

void replaceCounterTextByKeyboard(QLineEdit *input, const QString &text)
{
    input->setFocus();
    QTest::keyClick(input, Qt::Key_A, Qt::ControlModifier);
    QTest::keyClick(input, Qt::Key_Backspace);
    if (!text.isEmpty()) {
        QTest::keyClicks(input, text);
    }
}

CounterContext basicCounterContext()
{
    CounterContext context;
    context.costIndex = 3;
    context.objectId = 101;
    context.zoneChangeGeneration = 0;
    context.offeredOptions = {{20, "Charge", 5}, {10, "Night", 5}};
    context.remainingForThisObject = 3;
    context.displayName = "Test artifact";
    return context;
}
} // namespace

class GamePromptWidgetTest : public ::testing::Test
{
protected:
    void SetUp() override { widget = std::make_unique<GamePromptWidget>(); }
    std::unique_ptr<GamePromptWidget> widget;

    QPushButton *btn(const char *objectName)
    {
        return widget->findChild<QPushButton *>(objectName);
    }

    QLabel *label(const char *objectName)
    {
        return widget->findChild<QLabel *>(objectName);
    }
};

TEST_F(GamePromptWidgetTest, PrimaryControlUsesOnlyTheCurrentEnabledConfirmation)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setPassPriorityEnabled(true);
    QSignalSpy passed(widget.get(), &GamePromptWidget::passPriorityRequested);
    QSignalSpy confirmed(widget.get(), &GamePromptWidget::ruledResolutionHandPickConfirmRequested);
    ASSERT_TRUE(QMetaObject::invokeMethod(widget.get(), "activatePrimaryAction"));
    EXPECT_EQ(passed.count(), 1);

    GamePromptWidget::RuledPromptState prompt;
    prompt.mode = GamePromptWidget::PromptMode::ResolutionPick;
    prompt.required = 2;
    prompt.selected = 1;
    widget->setRuledPromptState(prompt);
    ASSERT_TRUE(QMetaObject::invokeMethod(widget.get(), "activatePrimaryAction"));
    EXPECT_EQ(passed.count(), 1);
    EXPECT_EQ(confirmed.count(), 0);
    prompt.selected = 2;
    prompt.resolutionPickConfirmable = true;
    widget->setRuledPromptState(prompt);
    ASSERT_TRUE(QMetaObject::invokeMethod(widget.get(), "activatePrimaryAction"));
    EXPECT_EQ(confirmed.count(), 1);

    prompt.mode = GamePromptWidget::PromptMode::CommandPending;
    widget->setRuledPromptState(prompt);
    ASSERT_TRUE(QMetaObject::invokeMethod(widget.get(), "activatePrimaryAction"));
    EXPECT_EQ(confirmed.count(), 1);
    EXPECT_EQ(passed.count(), 1);
}

TEST_F(GamePromptWidgetTest, PrimaryDigitPassesOnceAndDoesNotChooseAnOption)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setPassPriorityEnabled(true);
    widget->show();
    widget->activateWindow();
    widget->setFocus();
    QApplication::processEvents();
    QSignalSpy passed(widget.get(), &GamePromptWidget::passPriorityRequested);
    QTest::keyClick(widget.get(), Qt::Key_1);
    EXPECT_EQ(passed.count(), 1);
    GamePromptWidget::RuledPromptState prompt;
    prompt.mode = GamePromptWidget::PromptMode::ChoiceOptions;
    prompt.choiceOptions = {{1, "First", true}, {2, "Second", true}};
    widget->setRuledPromptState(prompt);
    QSignalSpy chosen(widget.get(), &GamePromptWidget::ruledChoiceOptionRequested);
    QTest::keyClick(widget.get(), Qt::Key_1);
    EXPECT_EQ(passed.count(), 1);
    EXPECT_EQ(chosen.count(), 0);
}

TEST_F(GamePromptWidgetTest, PrimaryShortcutRespectsTextFocusRebindingAndKeyRepeat)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setPassPriorityEnabled(true);
    auto *edit = new QLineEdit(widget.get());
    widget->show();
    widget->activateWindow();
    edit->show();
    edit->setFocus();
    QApplication::processEvents();
    QSignalSpy passed(widget.get(), &GamePromptWidget::passPriorityRequested);
    QTest::keyClicks(edit, "131");
    EXPECT_EQ(edit->text(), "131");
    EXPECT_EQ(passed.count(), 0);
    widget->setFocus();
    QTest::keyClick(widget.get(), Qt::Key_1, Qt::KeypadModifier);
    EXPECT_EQ(passed.count(), 1);
    QKeyEvent repeat(QEvent::KeyPress, Qt::Key_1, Qt::NoModifier, "1", true);
    QApplication::sendEvent(widget.get(), &repeat);
    EXPECT_EQ(passed.count(), 1);
    widget->controlBindings()->setKeys("primary", {QKeySequence("Ctrl+K")});
    QTest::keyClick(widget.get(), Qt::Key_1);
    EXPECT_EQ(passed.count(), 1);
    QTest::keyClick(widget.get(), Qt::Key_K, Qt::ControlModifier);
    EXPECT_EQ(passed.count(), 2);
}

TEST_F(GamePromptWidgetTest, AbilityAnnouncementUsesTypedOpponentButtonsAndActorCancel)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setSpellCastPending(true);
    GamePromptWidget::RuledPromptState prompt;
    prompt.mode = GamePromptWidget::PromptMode::AbilityAnnouncement;
    prompt.text = "Choose an opponent for Arena.";
    prompt.canCancel = true;
    prompt.activationTransactionId = 91;
    prompt.activationRevision = 3;
    prompt.choiceOptions = {{2, "Alice", true}, {7, "Bob", true}};
    widget->setRuledPromptState(prompt);
    EXPECT_EQ(widget->effectiveMode(), GamePromptWidget::PromptMode::AbilityAnnouncement);
    EXPECT_TRUE(btn("passPriorityButton")->isHidden());
    EXPECT_FALSE(btn("cancelTargetingButton")->isHidden());
    ASSERT_NE(btn("ruledChoiceOptionButton_7"), nullptr);
    EXPECT_FALSE(btn("ruledChoiceOptionButton_7")->isHidden());
    QSignalSpy typed(widget.get(), &GamePromptWidget::ruledActivationChoiceRequested);
    QSignalSpy resolution(widget.get(), &GamePromptWidget::ruledChoiceOptionRequested);
    btn("ruledChoiceOptionButton_7")->click();
    ASSERT_EQ(typed.count(), 1);
    EXPECT_EQ(typed.at(0).at(0).toInt(), 7);
    EXPECT_EQ(typed.at(0).at(1).toULongLong(), 91u);
    EXPECT_EQ(typed.at(0).at(2).toULongLong(), 3u);
    EXPECT_EQ(resolution.count(), 0);
    EXPECT_EQ(label("promptLabel")->text(), prompt.text);
}

TEST_F(GamePromptWidgetTest, AbilityAnnouncementWaitingOpponentHasNoActorControls)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setLandTapUndoAvailable(true);
    GamePromptWidget::RuledPromptState prompt;
    prompt.mode = GamePromptWidget::PromptMode::AbilityAnnouncement;
    prompt.text = "Choose a creature you control for Arena.";
    widget->setRuledPromptState(prompt);
    EXPECT_TRUE(btn("passPriorityButton")->isHidden());
    EXPECT_TRUE(btn("cancelTargetingButton")->isHidden());
    EXPECT_TRUE(btn("undoLandTapButton")->isHidden());
    EXPECT_TRUE(btn("confirmTargetsButton")->isHidden());
    prompt.canCancel = true;
    prompt.activationPayment = true;
    widget->setRuledPromptState(prompt);
    EXPECT_FALSE(btn("cancelTargetingButton")->isHidden());
    EXPECT_FALSE(btn("undoLandTapButton")->isHidden());
}

TEST_F(GamePromptWidgetTest, AbilityAnnouncementGroupedPaymentOffersExplicitRetry)
{
    GamePromptWidget::RuledPromptState prompt;
    prompt.mode = GamePromptWidget::PromptMode::AbilityAnnouncement;
    prompt.activationPayment = true;
    prompt.activationPaymentRetryable = true;
    prompt.activationTransactionId = 91;
    prompt.activationRevision = 3;
    prompt.text = "Payment did not complete. Confirm to retry or cancel this activation.";
    widget->setRuledPromptState(prompt);

    auto *retry = btn("resolutionHandPickConfirmButton");
    ASSERT_NE(retry, nullptr);
    EXPECT_FALSE(retry->isHidden());
    EXPECT_EQ(retry->text(), QStringLiteral("Retry"));
    EXPECT_TRUE(retry->isEnabled());
    widget->retranslateUi();
    EXPECT_EQ(retry->text(), QStringLiteral("Retry"));

    QSignalSpy retrySpy(widget.get(), &GamePromptWidget::ruledActivationPaymentRetryRequested);
    QSignalSpy handPickSpy(widget.get(), &GamePromptWidget::ruledResolutionHandPickConfirmRequested);
    QSignalSpy costSpy(widget.get(), &GamePromptWidget::ruledCostSelectionConfirmRequested);
    QSignalSpy opponentSpy(widget.get(), &GamePromptWidget::ruledActivationChoiceRequested);
    retry->click();

    ASSERT_EQ(retrySpy.count(), 1);
    EXPECT_EQ(retrySpy.at(0).at(0).toULongLong(), 91u);
    EXPECT_EQ(retrySpy.at(0).at(1).toULongLong(), 3u);
    EXPECT_EQ(handPickSpy.count(), 0);
    EXPECT_EQ(costSpy.count(), 0);
    EXPECT_EQ(opponentSpy.count(), 0);
}

TEST_F(GamePromptWidgetTest, AbilityPaymentRetryRequiresExplicitRetryablePaymentState)
{
    QSignalSpy retrySpy(widget.get(), &GamePromptWidget::ruledActivationPaymentRetryRequested);
    QSignalSpy handPickSpy(widget.get(), &GamePromptWidget::ruledResolutionHandPickConfirmRequested);
    QSignalSpy costSpy(widget.get(), &GamePromptWidget::ruledCostSelectionConfirmRequested);

    GamePromptWidget::RuledPromptState prompt;
    prompt.mode = GamePromptWidget::PromptMode::AbilityAnnouncement;
    prompt.activationPayment = true;
    prompt.activationPaymentRetryable = false;
    prompt.activationTransactionId = 91;
    prompt.activationRevision = 3;
    widget->setRuledPromptState(prompt);
    auto *confirm = btn("resolutionHandPickConfirmButton");
    ASSERT_NE(confirm, nullptr);
    EXPECT_TRUE(confirm->isHidden());
    EXPECT_FALSE(confirm->isEnabled());
    confirm->click();

    prompt.mode = GamePromptWidget::PromptMode::CommandPending;
    prompt.activationPaymentRetryable = true;
    widget->setRuledPromptState(prompt);
    EXPECT_TRUE(confirm->isHidden());
    EXPECT_FALSE(confirm->isEnabled());
    confirm->click();

    prompt.mode = GamePromptWidget::PromptMode::AbilityAnnouncement;
    prompt.activationPayment = false;
    widget->setRuledPromptState(prompt);
    EXPECT_TRUE(confirm->isHidden());
    EXPECT_FALSE(confirm->isEnabled());
    confirm->click();

    EXPECT_EQ(retrySpy.count(), 0);
    EXPECT_EQ(handPickSpy.count(), 0);
    EXPECT_EQ(costSpy.count(), 0);
}

TEST_F(GamePromptWidgetTest, AbilityPaymentRetryReturnsToExistingCostAndResolutionConfirmActions)
{
    QSignalSpy retrySpy(widget.get(), &GamePromptWidget::ruledActivationPaymentRetryRequested);
    QSignalSpy handPickSpy(widget.get(), &GamePromptWidget::ruledResolutionHandPickConfirmRequested);
    QSignalSpy costSpy(widget.get(), &GamePromptWidget::ruledCostSelectionConfirmRequested);

    auto *confirm = btn("resolutionHandPickConfirmButton");
    ASSERT_NE(confirm, nullptr);
    GamePromptWidget::RuledPromptState prompt;
    prompt.mode = GamePromptWidget::PromptMode::AbilityAnnouncement;
    prompt.activationPayment = true;
    prompt.activationPaymentRetryable = true;
    prompt.activationTransactionId = 91;
    prompt.activationRevision = 3;
    widget->setRuledPromptState(prompt);
    EXPECT_EQ(confirm->text(), QStringLiteral("Retry"));
    confirm->click();
    ASSERT_EQ(retrySpy.count(), 1);
    EXPECT_EQ(retrySpy.at(0).at(0).toULongLong(), 91u);
    EXPECT_EQ(retrySpy.at(0).at(1).toULongLong(), 3u);

    prompt.mode = GamePromptWidget::PromptMode::CostSelection;
    prompt.activationPaymentRetryable = false;
    prompt.required = 1;
    prompt.selected = 0;
    prompt.costSelectionConfirmable = false;
    widget->setRuledPromptState(prompt);
    EXPECT_FALSE(confirm->isHidden());
    EXPECT_EQ(confirm->text(), QStringLiteral("Confirm"));
    EXPECT_FALSE(confirm->isEnabled());
    confirm->click();
    EXPECT_EQ(costSpy.count(), 0);
    prompt.costSelectionConfirmable = true;
    widget->setRuledPromptState(prompt);
    EXPECT_TRUE(confirm->isEnabled());
    confirm->click();
    EXPECT_EQ(costSpy.count(), 1);

    prompt.mode = GamePromptWidget::PromptMode::ResolutionPick;
    prompt.required = 1;
    prompt.selected = 1;
    prompt.costSelectionConfirmable = std::nullopt;
    prompt.resolutionPickConfirmable = true;
    widget->setRuledPromptState(prompt);
    EXPECT_FALSE(confirm->isHidden());
    EXPECT_EQ(confirm->text(), QStringLiteral("Confirm"));
    confirm->click();
    EXPECT_EQ(handPickSpy.count(), 1);
    EXPECT_EQ(retrySpy.count(), 1);
}

TEST_F(GamePromptWidgetTest, LargeResolutionChoiceSearchesAndSubmitsOriginalEngineIndex)
{
    GamePromptWidget::RuledPromptState prompt;
    prompt.mode = GamePromptWidget::PromptMode::ChoiceOptions;
    prompt.text = "Choose a creature type.";
    prompt.canDecline = true;
    for (int i = 0; i < 324; ++i) {
        prompt.choiceOptions.append({i * 3 + 2, i == 317 ? QStringLiteral("Wolverine") :
                                                              QStringLiteral("Creature type %1").arg(i),
                                    i != 4});
    }
    widget->setRuledPromptState(prompt);

    auto *search = widget->findChild<QLineEdit *>("ruledLargeChoiceSearch");
    auto *list = widget->findChild<QListWidget *>("ruledLargeChoiceList");
    auto *confirm = btn("ruledLargeChoiceConfirm");
    ASSERT_NE(search, nullptr);
    ASSERT_NE(list, nullptr);
    ASSERT_NE(confirm, nullptr);
    EXPECT_EQ(list->count(), 324);
    EXPECT_EQ(btn("ruledChoiceOptionButton_2"), nullptr);
    EXPECT_FALSE(confirm->isEnabled());
    EXPECT_FALSE(btn("declineClickChoiceButton")->isHidden());

    search->setText(QStringLiteral("Creature type 4"));
    auto disabledMatches = list->findItems(QStringLiteral("Creature type 4"), Qt::MatchExactly);
    ASSERT_EQ(disabledMatches.size(), 1);
    EXPECT_FALSE(disabledMatches[0]->flags() & Qt::ItemIsEnabled);
    list->setCurrentItem(disabledMatches[0]);
    EXPECT_FALSE(confirm->isEnabled());

    search->setText(QStringLiteral("Wolverine"));
    auto matches = list->findItems(QStringLiteral("Wolverine"), Qt::MatchExactly);
    ASSERT_EQ(matches.size(), 1);
    EXPECT_FALSE(matches[0]->isHidden());
    list->setCurrentItem(matches[0]);
    EXPECT_TRUE(confirm->isEnabled());

    search->setText(QStringLiteral("no matching choice"));
    EXPECT_FALSE(confirm->isEnabled());
    search->setText(QStringLiteral("Wolverine"));
    matches = list->findItems(QStringLiteral("Wolverine"), Qt::MatchExactly);
    ASSERT_EQ(matches.size(), 1);
    list->setCurrentItem(matches[0]);

    QSignalSpy selected(widget.get(), &GamePromptWidget::ruledChoiceOptionRequested);
    QSignalSpy declined(widget.get(), &GamePromptWidget::declineClickChoiceRequested);
    btn("declineClickChoiceButton")->click();
    EXPECT_EQ(declined.count(), 1);
    EXPECT_EQ(selected.count(), 0);
    confirm->click();
    ASSERT_EQ(selected.count(), 1);
    EXPECT_EQ(selected.at(0).at(0).toInt(), 317 * 3 + 2);

    widget->setRuledPromptState({});
    EXPECT_TRUE(widget->findChild<QWidget *>("ruledLargeChoicePicker")->isHidden());
    EXPECT_EQ(list->count(), 0);
}

TEST_F(GamePromptWidgetTest, SmallResolutionChoicesKeepTheirExistingButtons)
{
    GamePromptWidget::RuledPromptState prompt;
    prompt.mode = GamePromptWidget::PromptMode::ChoiceOptions;
    prompt.choiceOptions = {{17, "Accept", true}, {29, "Decline", true}};
    widget->setRuledPromptState(prompt);

    ASSERT_NE(btn("ruledChoiceOptionButton_17"), nullptr);
    EXPECT_FALSE(btn("ruledChoiceOptionButton_17")->isHidden());
    EXPECT_TRUE(widget->findChild<QWidget *>("ruledLargeChoicePicker")->isHidden());
    QSignalSpy selected(widget.get(), &GamePromptWidget::ruledChoiceOptionRequested);
    btn("ruledChoiceOptionButton_29")->click();
    ASSERT_EQ(selected.count(), 1);
    EXPECT_EQ(selected.at(0).at(0).toInt(), 29);
}

// --- Pass priority ---

TEST_F(GamePromptWidgetTest, PassPriorityButtonEnabledWhenSet)
{
    widget->setPassPriorityEnabled(true);
    EXPECT_TRUE(btn("passPriorityButton")->isEnabled());
}

TEST_F(GamePromptWidgetTest, PassPriorityButtonDisabledWhenNotEnabled)
{
    widget->setPassPriorityEnabled(false);
    EXPECT_FALSE(btn("passPriorityButton")->isEnabled());
}

TEST_F(GamePromptWidgetTest, PassPrioritySignalEmitted)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setPassPriorityEnabled(true);
    QSignalSpy spy(widget.get(), &GamePromptWidget::passPriorityRequested);
    btn("passPriorityButton")->click();
    EXPECT_EQ(spy.count(), 1);
}

// --- Combat mode ---

TEST_F(GamePromptWidgetTest, DeclareAttackersShowsConfirmButton)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setCombatMode(GamePromptWidget::CombatMode::DeclareAttackers, true);
    EXPECT_FALSE(btn("confirmAttackersButton")->isHidden());
    EXPECT_TRUE(btn("passPriorityButton")->isHidden());
}

TEST_F(GamePromptWidgetTest, DeclareAttackersWithoutLocalButtonsHidesCombatButton)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setCombatMode(GamePromptWidget::CombatMode::DeclareAttackers, false);
    EXPECT_TRUE(btn("confirmAttackersButton")->isHidden());
    EXPECT_FALSE(btn("passPriorityButton")->isHidden());
}

TEST_F(GamePromptWidgetTest, LocalPlayerMustDeclareCombatTrueWhenAttacking)
{
    widget->setCombatMode(GamePromptWidget::CombatMode::DeclareAttackers, true);
    EXPECT_TRUE(widget->localPlayerMustDeclareCombat());
}

TEST_F(GamePromptWidgetTest, LocalPlayerMustDeclareCombatFalseWithoutButtons)
{
    widget->setCombatMode(GamePromptWidget::CombatMode::DeclareAttackers, false);
    EXPECT_FALSE(widget->localPlayerMustDeclareCombat());
}

TEST_F(GamePromptWidgetTest, LocalPlayerMustDeclareCombatFalseInNoneMode)
{
    widget->setCombatMode(GamePromptWidget::CombatMode::None, true);
    EXPECT_FALSE(widget->localPlayerMustDeclareCombat());
}

TEST_F(GamePromptWidgetTest, ConfirmAttackersSignalEmitted)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setCombatMode(GamePromptWidget::CombatMode::DeclareAttackers, true);
    QSignalSpy spy(widget.get(), &GamePromptWidget::confirmAttackersRequested);
    btn("confirmAttackersButton")->click();
    EXPECT_EQ(spy.count(), 1);
}

// CR 508.1d: OK is disabled (but still shown) while a required attacker is unstaged.
TEST_F(GamePromptWidgetTest, DeclareAttackersDisablesConfirmWhenRequirementUnmet)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setCombatMode(GamePromptWidget::CombatMode::DeclareAttackers, true, /*declarationSatisfied=*/false);
    EXPECT_FALSE(btn("confirmAttackersButton")->isHidden());
    EXPECT_FALSE(btn("confirmAttackersButton")->isEnabled());
    // Staging the required attacker satisfies the requirement and re-enables OK.
    widget->setCombatMode(GamePromptWidget::CombatMode::DeclareAttackers, true, /*declarationSatisfied=*/true);
    EXPECT_TRUE(btn("confirmAttackersButton")->isEnabled());
}

TEST_F(GamePromptWidgetTest, AttackDeclarationLimitExplanationUpdatesWhileConfirmRemainsDisabled)
{
    widget->setActivePlayerName(QStringLiteral("p1"));
    widget->setLocalPlayerHasPriority(true);
    const auto explanation = QStringLiteral("At most 2 creatures may attack player 1.");
    widget->setCombatMode(GamePromptWidget::CombatMode::DeclareAttackers, true, false, false, explanation);
    EXPECT_FALSE(btn("confirmAttackersButton")->isEnabled());
    EXPECT_EQ(btn("confirmAttackersButton")->toolTip(), explanation);
    EXPECT_TRUE(label("promptLabel")->text().contains(explanation));
    const auto updated = QStringLiteral("Attack with at least 2 creatures required to attack.");
    widget->setCombatMode(GamePromptWidget::CombatMode::DeclareAttackers, true, false, false, updated);
    EXPECT_EQ(btn("confirmAttackersButton")->toolTip(), updated);
    EXPECT_TRUE(label("promptLabel")->text().contains(updated));
}

TEST_F(GamePromptWidgetTest, AwaitingAttackDefenderHasItsOwnPrompt)
{
    widget->setActivePlayerName(QStringLiteral("p1"));
    widget->setLocalPlayerHasPriority(true);
    widget->setCombatMode(GamePromptWidget::CombatMode::DeclareAttackers, true,
                          /*declarationSatisfied=*/false, /*choosingAttackDefender=*/true);
    EXPECT_EQ(label("promptLabel")->text(),
              QStringLiteral("p1's Declare Attackers step. Choose an opponent or other legal defender to attack."));
    EXPECT_FALSE(btn("confirmAttackersButton")->isEnabled());
    widget->setCombatMode(GamePromptWidget::CombatMode::DeclareAttackers, true,
                          /*declarationSatisfied=*/true, /*choosingAttackDefender=*/false);
    EXPECT_EQ(label("promptLabel")->text(), QStringLiteral("p1's Declare Attackers step. Choose attackers."));
}

// CR 702.22c: the band control shows only where a band can be formed, and never replaces OK.
TEST_F(GamePromptWidgetTest, BandButtonFollowsTheStagedAttackers)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setCombatMode(GamePromptWidget::CombatMode::DeclareAttackers, true);
    EXPECT_TRUE(btn("bandAttackersButton")->isHidden());
    widget->setBandForming(true, false);
    EXPECT_FALSE(btn("bandAttackersButton")->isHidden());
    QSignalSpy spy(widget.get(), &GamePromptWidget::bandAttackersRequested);
    btn("bandAttackersButton")->click();
    EXPECT_EQ(spy.count(), 1);
    widget->setBandForming(true, true);
    EXPECT_EQ(btn("bandAttackersButton")->text(), QStringLiteral("Finish Band"));
    EXPECT_FALSE(btn("confirmAttackersButton")->isHidden());
    widget->setCombatMode(GamePromptWidget::CombatMode::DeclareAttackers, false);
    EXPECT_TRUE(btn("bandAttackersButton")->isHidden());
}

// CR 509.1c: OK is disabled (but still shown) while a required blocker is unstaged.
TEST_F(GamePromptWidgetTest, DeclareBlockersDisablesConfirmWhenRequirementUnmet)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setCombatMode(GamePromptWidget::CombatMode::DeclareBlockers, true, /*declarationSatisfied=*/false);
    EXPECT_FALSE(btn("confirmBlockersButton")->isHidden());
    EXPECT_FALSE(btn("confirmBlockersButton")->isEnabled());
    widget->setCombatMode(GamePromptWidget::CombatMode::DeclareBlockers, true, /*declarationSatisfied=*/true);
    EXPECT_TRUE(btn("confirmBlockersButton")->isEnabled());
}

TEST_F(GamePromptWidgetTest, DeclareBlockersShowsConfirmAndResetButtons)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setCombatMode(GamePromptWidget::CombatMode::DeclareBlockers, true);
    EXPECT_FALSE(btn("confirmBlockersButton")->isHidden());
    EXPECT_FALSE(btn("resetBlockersButton")->isHidden());
}

TEST_F(GamePromptWidgetTest, ConfirmBlockersSignalEmitted)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setCombatMode(GamePromptWidget::CombatMode::DeclareBlockers, true);
    QSignalSpy spy(widget.get(), &GamePromptWidget::confirmBlockersRequested);
    btn("confirmBlockersButton")->click();
    EXPECT_EQ(spy.count(), 1);
}

TEST_F(GamePromptWidgetTest, ResetBlockersSignalEmitted)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setCombatMode(GamePromptWidget::CombatMode::DeclareBlockers, true);
    QSignalSpy spy(widget.get(), &GamePromptWidget::resetBlockersRequested);
    btn("resetBlockersButton")->click();
    EXPECT_EQ(spy.count(), 1);
}

// --- Targeting mode ---

TEST_F(GamePromptWidgetTest, TargetingModeShowsCancelButton)
{
    widget->setTargetingMode(true, "Counter target spell");
    EXPECT_FALSE(btn("cancelTargetingButton")->isHidden());
    EXPECT_TRUE(btn("passPriorityButton")->isHidden());
    EXPECT_EQ(label("promptLabel")->text(), QStringLiteral("Counter target spell"));
}

TEST_F(GamePromptWidgetTest, TargetingModeUpdatesForTheNextSelectedMode)
{
    widget->setTargetingMode(true, "Counter target spell");
    widget->setTargetingMode(true, "Return target permanent to its owner's hand");
    EXPECT_EQ(label("promptLabel")->text(), QStringLiteral("Return target permanent to its owner's hand"));
}

TEST_F(GamePromptWidgetTest, ActivatedAbilityTargetingDisplaysPreformattedPrompt)
{
    widget->setActivatedAbilityTargetPending(
        true, QString::fromUtf8("Choose a target for “{T}: Tap target permanent.”\nChoose target creature."));
    EXPECT_EQ(label("promptLabel")->text(),
              QString::fromUtf8("Choose a target for “{T}: Tap target permanent.”\nChoose target creature."));
}

TEST_F(GamePromptWidgetTest, ActivatedAbilityOptionalFourTargetGroupCanConfirmWithNoSelections)
{
    widget->setActivatedAbilityTargetPending(
        true,
        QString::fromUtf8("Choose targets for “Teferi, Temporal Archmage”.\nUntap up to four target permanents."));
    widget->setMultiTargetSelectionCount(0, 0, 4);

    QSignalSpy spy(widget.get(), &GamePromptWidget::confirmTargetsRequested);
    EXPECT_FALSE(btn("confirmTargetsButton")->isHidden());
    EXPECT_TRUE(btn("confirmTargetsButton")->isEnabled());
    btn("confirmTargetsButton")->click();
    EXPECT_EQ(spy.count(), 1);
}

TEST_F(GamePromptWidgetTest, ActivatedAbilityTargetBoundsUpdateAndClearConfirmation)
{
    const QString prompt = QString::fromUtf8(
        "Choose targets for “Teferi, Temporal Archmage”.\nUntap up to four target permanents.");
    widget->setActivatedAbilityTargetPending(true, prompt);

    widget->setMultiTargetSelectionCount(1, 1, 4);
    EXPECT_FALSE(btn("confirmTargetsButton")->isHidden());
    EXPECT_TRUE(btn("confirmTargetsButton")->isEnabled());
    EXPECT_TRUE(label("promptLabel")->text().contains(QString::fromUtf8("Selected: 1 (1–4).")));

    widget->setMultiTargetSelectionCount(4, 0, 4);
    EXPECT_TRUE(btn("confirmTargetsButton")->isEnabled());
    EXPECT_TRUE(label("promptLabel")->text().contains(QString::fromUtf8("Selected: 4 (0–4).")));

    widget->setMultiTargetSelectionCount(0, 1, 4);
    EXPECT_FALSE(btn("confirmTargetsButton")->isEnabled());

    widget->setMultiTargetSelectionCount(1, 1, -1);
    EXPECT_TRUE(btn("confirmTargetsButton")->isHidden());
    EXPECT_FALSE(label("promptLabel")->text().contains(QStringLiteral("Selected:")));

    widget->setActivatedAbilityTargetPending(false, {});
    EXPECT_TRUE(btn("confirmTargetsButton")->isHidden());
}

TEST_F(GamePromptWidgetTest, VariableTargetingShowsSelectionRangeWithoutLosingContext)
{
    const QString prompt = QString::fromUtf8(
        "Choose targets for “Example Spell”.\nChoose up to two target creatures.");
    widget->setTargetingMode(true, prompt);
    widget->setMultiTargetSelectionCount(1, 0, 2);
    EXPECT_EQ(label("promptLabel")->text(),
              prompt + QString::fromUtf8("\nSelected: 1 (0–2)."));
}

TEST_F(GamePromptWidgetTest, ExactOneTargetGroupClearsStaleSelectionRange)
{
    widget->setTargetingMode(true, "Choose targets for Example Spell.");
    widget->setMultiTargetSelectionCount(1, 0, 2);
    widget->setTargetingMode(true, "Choose a target for Example Spell.");
    widget->setMultiTargetSelectionCount(0, 1, -1);
    EXPECT_EQ(label("promptLabel")->text(), QStringLiteral("Choose a target for Example Spell."));
    EXPECT_TRUE(btn("confirmTargetsButton")->isHidden());
}

TEST_F(GamePromptWidgetTest, TargetingModeCancelSignalEmitted)
{
    widget->setTargetingMode(true, "Lightning Bolt");
    QSignalSpy spy(widget.get(), &GamePromptWidget::cancelTargetingRequested);
    btn("cancelTargetingButton")->click();
    EXPECT_EQ(spy.count(), 1);
}

TEST_F(GamePromptWidgetTest, TargetingModeClearedRestoresPassPriority)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setTargetingMode(true, "Bolt");
    widget->setTargetingMode(false);
    EXPECT_TRUE(btn("cancelTargetingButton")->isHidden());
    EXPECT_FALSE(btn("passPriorityButton")->isHidden());
}

// --- Prompt modes ---

using PromptMode = GamePromptWidget::PromptMode;

TEST_F(GamePromptWidgetTest, DefaultModeIsNormal)
{
    EXPECT_EQ(widget->effectiveMode(), PromptMode::Normal);
}

TEST_F(GamePromptWidgetTest, OptionalMultiTargetShowsConfirmAtZeroSelections)
{
    widget->setTargetingMode(true, "Ghostform");
    widget->setMultiTargetSelectionCount(0, 0, 2);
    EXPECT_FALSE(btn("confirmTargetsButton")->isHidden());
    EXPECT_TRUE(btn("confirmTargetsButton")->isEnabled());
}

TEST_F(GamePromptWidgetTest, RequiredVariableTargetGroupDisablesConfirmBelowMinimum)
{
    widget->setTargetingMode(true, "Choose creatures");
    widget->setMultiTargetSelectionCount(0, 1, 2);
    EXPECT_FALSE(btn("confirmTargetsButton")->isHidden());
    EXPECT_FALSE(btn("confirmTargetsButton")->isEnabled());
    widget->setMultiTargetSelectionCount(1, 1, 2);
    EXPECT_TRUE(btn("confirmTargetsButton")->isEnabled());
}

TEST_F(GamePromptWidgetTest, CommandPendingHidesActionsWithoutReplacingCurrentPrompt)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setPromptText("Choose attackers.");
    widget->setRuledPromptState({PromptMode::CommandPending});
    EXPECT_EQ(widget->effectiveMode(), PromptMode::CommandPending);
    EXPECT_EQ(label("promptLabel")->text(), "Choose attackers.");
    EXPECT_TRUE(btn("passPriorityButton")->isHidden());
    EXPECT_TRUE(btn("confirmAttackersButton")->isHidden());
}

TEST_F(GamePromptWidgetTest, UpdatingGameShowsDelayedStatusAndNoActions)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setRuledPromptState({PromptMode::UpdatingGame});
    EXPECT_EQ(widget->effectiveMode(), PromptMode::UpdatingGame);
    EXPECT_EQ(label("promptLabel")->text(), QStringLiteral("Updating game") + QChar(0x2026));
    EXPECT_TRUE(btn("passPriorityButton")->isHidden());
    EXPECT_TRUE(btn("cancelTargetingButton")->isHidden());
}

TEST_F(GamePromptWidgetTest, TargetingSourcesOrIntoTheTargetingMode)
{
    widget->setSpellCastPending(true);
    EXPECT_EQ(widget->effectiveMode(), PromptMode::Targeting);
    // Two sources up: dropping one must NOT drop the mode — they are independent inputs.
    widget->setTargetingMode(true, "Bolt");
    widget->setSpellCastPending(false);
    EXPECT_EQ(widget->effectiveMode(), PromptMode::Targeting);
    widget->setTargetingMode(false);
    EXPECT_EQ(widget->effectiveMode(), PromptMode::Normal);
}

TEST_F(GamePromptWidgetTest, TakeOverModesOutrankTargeting)
{
    widget->setSpellCastPending(true);
    widget->setRuledPromptState({PromptMode::CleanupDiscard, 2, 0, {}, {}});
    EXPECT_EQ(widget->effectiveMode(), PromptMode::CleanupDiscard);
    EXPECT_TRUE(btn("passPriorityButton")->isHidden());
    EXPECT_TRUE(btn("cancelTargetingButton")->isHidden());
}

TEST_F(GamePromptWidgetTest, TargetingOutranksAParkedClickChoice)
{
    widget->setRuledPromptState({PromptMode::ClickChoice, 0, 0, "Choose a target for: Draw a card.", {}});
    EXPECT_EQ(widget->effectiveMode(), PromptMode::ClickChoice);
    widget->setSpellCastPending(true);
    EXPECT_EQ(widget->effectiveMode(), PromptMode::Targeting);
    widget->setSpellCastPending(false);
    EXPECT_EQ(widget->effectiveMode(), PromptMode::ClickChoice);
}

TEST_F(GamePromptWidgetTest, OptionalClickChoiceUsesTheGenericDeclineControl)
{
    QSignalSpy spy(widget.get(), &GamePromptWidget::declineClickChoiceRequested);
    widget->setRuledPromptState(
        {PromptMode::ClickChoice, 0, 0, "Choose a creature for Clone to copy, or Decline to enter as Clone.", {}, true});

    auto *decline = btn("declineClickChoiceButton");
    ASSERT_NE(decline, nullptr);
    EXPECT_FALSE(decline->isHidden());
    decline->click();
    EXPECT_EQ(spy.count(), 1);
}

TEST_F(GamePromptWidgetTest, CopyTargetEmptyActionUsesKeepOriginalLabel)
{
    GamePromptWidget::RuledPromptState prompt;
    prompt.mode = PromptMode::ClickChoice;
    prompt.canDecline = true;
    prompt.text = "Target 2 of 3 for the copy: choose a new target or keep the original";
    prompt.clickChoiceDeclineLabel = QStringLiteral("Keep original target");
    widget->setRuledPromptState(prompt);

    auto *keepOriginal = btn("declineClickChoiceButton");
    ASSERT_NE(keepOriginal, nullptr);
    EXPECT_FALSE(keepOriginal->isHidden());
    EXPECT_EQ(keepOriginal->text(), QStringLiteral("Keep original target"));
}

TEST_F(GamePromptWidgetTest, OptionalResolutionCostObjectsAllowZeroOfOneAndShowDecline)
{
    QSignalSpy confirmSpy(widget.get(), &GamePromptWidget::ruledCostSelectionConfirmRequested);
    QSignalSpy declineSpy(widget.get(), &GamePromptWidget::declineClickChoiceRequested);
    widget->setLocalPlayerHasPriority(true);

    GamePromptWidget::RuledPromptState prompt;
    prompt.mode = PromptMode::CostSelection;
    prompt.required = 0;
    prompt.selected = 0;
    prompt.max = 1;
    prompt.canDecline = true;
    prompt.text = "Choose a permanent to sacrifice, or decline.";
    widget->setRuledPromptState(prompt);

    EXPECT_EQ(widget->effectiveMode(), PromptMode::CostSelection);
    EXPECT_FALSE(btn("resolutionHandPickConfirmButton")->isHidden());
    EXPECT_TRUE(btn("resolutionHandPickConfirmButton")->isEnabled());
    EXPECT_FALSE(btn("declineClickChoiceButton")->isHidden());
    EXPECT_EQ(btn("declineClickChoiceButton")->text(), QStringLiteral("Decline"));
    btn("resolutionHandPickConfirmButton")->click();
    EXPECT_EQ(confirmSpy.count(), 1);

    widget->setRuledPromptState(prompt);
    btn("declineClickChoiceButton")->click();
    EXPECT_EQ(declineSpy.count(), 1);
}

TEST_F(GamePromptWidgetTest, VariableClickChoiceUsesConfirmTargetsIncludingZeroSelections)
{
    QSignalSpy spy(widget.get(), &GamePromptWidget::confirmTargetsRequested);
    GamePromptWidget::RuledPromptState state;
    state.mode = PromptMode::ClickChoice;
    state.required = 0;
    state.selected = 0;
    state.text = "Choose up to two target cards from a single graveyard.";
    state.max = 2;
    widget->setRuledPromptState(state);

    auto *confirm = btn("confirmTargetsButton");
    ASSERT_NE(confirm, nullptr);
    EXPECT_FALSE(confirm->isHidden());
    EXPECT_TRUE(confirm->isEnabled());
    confirm->click();
    EXPECT_EQ(spy.count(), 1);
    EXPECT_TRUE(btn("declineClickChoiceButton")->isHidden());
}

TEST_F(GamePromptWidgetTest, ResolutionPickShowsConfirmEnabledOnlyWhenSatisfied)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setRuledPromptState({PromptMode::ResolutionPick, 2, 1, "Put two cards back.", {}});
    EXPECT_FALSE(btn("resolutionHandPickConfirmButton")->isHidden());
    EXPECT_FALSE(btn("resolutionHandPickConfirmButton")->isEnabled());
    EXPECT_TRUE(btn("passPriorityButton")->isHidden());

    GamePromptWidget::RuledPromptState ready{PromptMode::ResolutionPick, 2, 2, "Put two cards back.", {}};
    ready.resolutionPickConfirmable = true;
    widget->setRuledPromptState(ready);
    EXPECT_TRUE(btn("resolutionHandPickConfirmButton")->isEnabled());

    ready.required = 1;
    ready.selected = 1;
    ready.resolutionPickConfirmable = false;
    widget->setRuledPromptState(ready);
    EXPECT_FALSE(btn("resolutionHandPickConfirmButton")->isEnabled());
    ready.resolutionPickConfirmable = true;
    widget->setRuledPromptState(ready);
    EXPECT_TRUE(btn("resolutionHandPickConfirmButton")->isEnabled());

    widget->setRuledPromptState({});
    EXPECT_TRUE(btn("resolutionHandPickConfirmButton")->isHidden());
    EXPECT_FALSE(btn("passPriorityButton")->isHidden());
}

TEST_F(GamePromptWidgetTest, ResolutionPaymentUsesNormalCostControlsAndSuppressesPriority)
{
    QSignalSpy declineSpy(widget.get(), &GamePromptWidget::ruledResolutionPaymentDeclineRequested);
    widget->setLocalPlayerHasPriority(true);
    widget->setLandTapUndoAvailable(true);
    widget->setRuledPromptState(
        {PromptMode::ResolutionPayment, 0, 0, "Pay {4} or decline.", {}, false, 4, false});

    EXPECT_EQ(widget->effectiveMode(), PromptMode::ResolutionPayment);
    EXPECT_FALSE(btn("resolutionPaymentDeclineButton")->isHidden());
    EXPECT_TRUE(btn("passPriorityButton")->isHidden());
    EXPECT_FALSE(btn("undoLandTapButton")->isHidden());

    widget->setLandTapUndoAvailable(false);
    EXPECT_TRUE(btn("undoLandTapButton")->isHidden());
    btn("resolutionPaymentDeclineButton")->click();
    EXPECT_EQ(declineSpy.count(), 1);
}

TEST_F(GamePromptWidgetTest, AttackTaxPaymentShowsCancelAndUndoWithoutPriorityControls)
{
    QSignalSpy cancelSpy(widget.get(), &GamePromptWidget::ruledAttackPaymentCancelRequested);
    widget->setLocalPlayerHasPriority(true);
    widget->setLandTapUndoAvailable(true);
    GamePromptWidget::RuledPromptState state;
    state.mode = PromptMode::AttackPayment;
    state.text = "Pay {2} to declare attackers, or cancel.";
    widget->setRuledPromptState(state);

    EXPECT_EQ(widget->effectiveMode(), PromptMode::AttackPayment);
    EXPECT_EQ(btn("resolutionPaymentDeclineButton")->text(), QStringLiteral("Cancel Attack"));
    EXPECT_FALSE(btn("resolutionPaymentDeclineButton")->isHidden());
    EXPECT_FALSE(btn("undoLandTapButton")->isHidden());
    EXPECT_TRUE(btn("passPriorityButton")->isHidden());
    EXPECT_TRUE(btn("resolutionPaymentConfirmButton")->isHidden());

    btn("resolutionPaymentDeclineButton")->click();
    EXPECT_EQ(cancelSpy.count(), 1);
}

TEST_F(GamePromptWidgetTest, VariableManaContributionRequiresExplicitConfirmation)
{
    QSignalSpy confirmSpy(widget.get(), &GamePromptWidget::ruledResolutionPaymentConfirmRequested);
    QSignalSpy clearSpy(widget.get(), &GamePromptWidget::ruledResolutionPaymentClearRequested);
    GamePromptWidget::RuledPromptState state;
    state.mode = PromptMode::ResolutionPayment;
    state.text = "Choose any amount of mana to contribute, then confirm. Zero is allowed.";
    state.variableManaContribution = true;
    state.paymentCurrentlyLegal = false;
    widget->setRuledPromptState(state);

    ASSERT_NE(btn("resolutionPaymentConfirmButton"), nullptr);
    ASSERT_NE(btn("resolutionPaymentClearButton"), nullptr);
    EXPECT_FALSE(btn("resolutionPaymentConfirmButton")->isHidden());
    EXPECT_FALSE(btn("resolutionPaymentConfirmButton")->isEnabled());
    EXPECT_FALSE(btn("resolutionPaymentClearButton")->isHidden());
    EXPECT_TRUE(btn("resolutionPaymentDeclineButton")->isHidden());

    state.paymentCurrentlyLegal = true;
    widget->setRuledPromptState(state);
    EXPECT_TRUE(btn("resolutionPaymentConfirmButton")->isEnabled());
    btn("resolutionPaymentConfirmButton")->click();
    btn("resolutionPaymentClearButton")->click();
    EXPECT_EQ(confirmSpy.count(), 1);
    EXPECT_EQ(clearSpy.count(), 1);
}

TEST_F(GamePromptWidgetTest, AnOfferedVariablePaymentShowsDecline)
{
    QSignalSpy declineSpy(widget.get(), &GamePromptWidget::ruledResolutionPaymentDeclineRequested);
    GamePromptWidget::RuledPromptState state;
    state.mode = PromptMode::ResolutionPayment;
    state.variableManaContribution = true;
    state.canDecline = true;
    widget->setRuledPromptState(state);
    EXPECT_FALSE(btn("resolutionPaymentConfirmButton")->isHidden());
    EXPECT_FALSE(btn("resolutionPaymentDeclineButton")->isHidden());
    EXPECT_TRUE(btn("declineClickChoiceButton")->isHidden());
    btn("resolutionPaymentDeclineButton")->click();
    EXPECT_EQ(declineSpy.count(), 1);
}

TEST_F(GamePromptWidgetTest, CardNameEntryKeepsTheTypedNameUntilTheEngineAcceptsIt)
{
    QSignalSpy nameSpy(widget.get(), &GamePromptWidget::ruledCardNameRequested);
    widget->setLocalPlayerHasPriority(true);
    widget->setCardNameSuggestions({"Shock", "Shocker"});
    auto *edit = widget->findChild<QLineEdit *>("ruledCardNameEdit");
    ASSERT_NE(edit, nullptr);
    EXPECT_TRUE(edit->isHidden());
    GamePromptWidget::RuledPromptState state;
    state.mode = PromptMode::CardNameEntry;
    state.text = "Choose a card name.";
    widget->setRuledPromptState(state);
    EXPECT_FALSE(edit->isHidden());
    EXPECT_TRUE(btn("passPriorityButton")->isHidden());
    EXPECT_FALSE(btn("ruledCardNameConfirm")->isEnabled());

    edit->setText(" Shok ");
    btn("ruledCardNameConfirm")->click();
    ASSERT_EQ(nameSpy.count(), 1);
    EXPECT_EQ(nameSpy.takeFirst().at(0).toString(), "Shok");

    GamePromptWidget::RuledPromptState pending;
    pending.mode = PromptMode::CommandPending;
    widget->setRuledPromptState(pending);
    EXPECT_TRUE(edit->isHidden());
    widget->setRuledPromptState(state);
    EXPECT_EQ(edit->text(), " Shok ") << "a refused name can be corrected";

    widget->setRuledPromptState({});
    EXPECT_TRUE(edit->isHidden());
    EXPECT_TRUE(edit->text().isEmpty());
}

TEST_F(GamePromptWidgetTest, GraveyardCostSelectionRequiresExactCountAndCanCancelLocally)
{
    QSignalSpy confirmSpy(widget.get(), &GamePromptWidget::ruledCostSelectionConfirmRequested);
    QSignalSpy cancelSpy(widget.get(), &GamePromptWidget::ruledCostSelectionCancelRequested);
    widget->setLocalPlayerHasPriority(true);
    GamePromptWidget::RuledPromptState state;
    state.mode = PromptMode::CostSelection;
    state.required = 2;
    state.selected = 1;
    state.text = "Choose two graveyard cards.";
    state.canCancel = true;
    widget->setRuledPromptState(state);

    EXPECT_EQ(widget->effectiveMode(), PromptMode::CostSelection);
    EXPECT_FALSE(btn("resolutionHandPickConfirmButton")->isHidden());
    EXPECT_FALSE(btn("resolutionHandPickConfirmButton")->isEnabled());
    EXPECT_FALSE(btn("openingBottomCancelButton")->isHidden());
    EXPECT_TRUE(btn("passPriorityButton")->isHidden());

    state.selected = 2;
    widget->setRuledPromptState(state);
    EXPECT_TRUE(btn("resolutionHandPickConfirmButton")->isEnabled());
    btn("resolutionHandPickConfirmButton")->click();
    btn("openingBottomCancelButton")->click();
    EXPECT_EQ(confirmSpy.count(), 1);
    EXPECT_EQ(cancelSpy.count(), 1);
}

TEST_F(GamePromptWidgetTest, AggregateCounterConfirmRequiresExactValidTotal)
{
    QSignalSpy confirmSpy(widget.get(), &GamePromptWidget::ruledCostSelectionConfirmRequested);
    GamePromptWidget::RuledPromptState state;
    state.mode = PromptMode::CostSelection;
    state.required = 3;
    state.selected = 2;
    state.costSelectionConfirmable = false;
    widget->setRuledPromptState(state);

    ASSERT_NE(btn("resolutionHandPickConfirmButton"), nullptr);
    EXPECT_FALSE(btn("resolutionHandPickConfirmButton")->isEnabled());
    btn("resolutionHandPickConfirmButton")->click();
    EXPECT_EQ(confirmSpy.count(), 0);

    state.selected = 3;
    state.costSelectionConfirmable = true;
    widget->setRuledPromptState(state);
    EXPECT_TRUE(btn("resolutionHandPickConfirmButton")->isEnabled());
    btn("resolutionHandPickConfirmButton")->click();
    EXPECT_EQ(confirmSpy.count(), 1);

    state.selected = 4;
    state.costSelectionConfirmable = false;
    widget->setRuledPromptState(state);
    EXPECT_FALSE(btn("resolutionHandPickConfirmButton")->isEnabled());
    btn("resolutionHandPickConfirmButton")->click();
    EXPECT_EQ(confirmSpy.count(), 1);

    state.selected = 3;
    state.costSelectionConfirmable = false;
    widget->setRuledPromptState(state);
    EXPECT_FALSE(btn("resolutionHandPickConfirmButton")->isEnabled());
    btn("resolutionHandPickConfirmButton")->click();
    EXPECT_EQ(confirmSpy.count(), 1);
}

TEST_F(GamePromptWidgetTest, MandatoryResolutionCostSelectionDoesNotOfferCancel)
{
    GamePromptWidget::RuledPromptState state;
    state.mode = PromptMode::CostSelection;
    state.required = 1;
    state.text = "Choose one untapped permanent.";
    state.canDecline = false;
    widget->setRuledPromptState(state);
    EXPECT_TRUE(btn("openingBottomCancelButton")->isHidden());
    EXPECT_FALSE(btn("resolutionHandPickConfirmButton")->isEnabled());

    state.selected = 1;
    widget->setRuledPromptState(state);
    EXPECT_TRUE(btn("resolutionHandPickConfirmButton")->isEnabled());
    state.canCancel = true;
    widget->setRuledPromptState(state);
    EXPECT_FALSE(btn("openingBottomCancelButton")->isHidden());
}

TEST_F(GamePromptWidgetTest, FranticLandSelectionConfirmsZeroOneThreeAndSuppressesPriority)
{
    QSignalSpy confirmed(widget.get(), &GamePromptWidget::ruledCostSelectionConfirmRequested);
    widget->setLocalPlayerHasPriority(true);
    for (int count : {0, 1, 3}) {
        GamePromptWidget::RuledPromptState state;
        state.mode = PromptMode::CostSelection;
        state.required = 0;
        state.selected = count;
        state.max = 3;
        state.text = QString("Choose 0–3 lands. Selected: %1 (0–3). Click cards to toggle; then confirm.").arg(count);
        widget->setRuledPromptState(state);
        EXPECT_FALSE(btn("resolutionHandPickConfirmButton")->isHidden());
        EXPECT_TRUE(btn("resolutionHandPickConfirmButton")->isEnabled());
        EXPECT_TRUE(btn("passPriorityButton")->isHidden());
        EXPECT_TRUE(btn("declineClickChoiceButton")->isHidden());
        btn("resolutionHandPickConfirmButton")->click();
        state.mode = PromptMode::CommandPending;
        widget->setRuledPromptState(state);
        EXPECT_TRUE(btn("resolutionHandPickConfirmButton")->isHidden());
        EXPECT_TRUE(btn("passPriorityButton")->isHidden());
    }
    EXPECT_EQ(confirmed.count(), 3);
}

TEST_F(GamePromptWidgetTest, ChoiceOptionsRenderAsOrdinaryLabeledButtons)
{
    QSignalSpy optionSpy(widget.get(), &GamePromptWidget::ruledChoiceOptionRequested);
    QSignalSpy declineSpy(widget.get(), &GamePromptWidget::declineClickChoiceRequested);
    GamePromptWidget::RuledPromptState state;
    state.mode = PromptMode::ChoiceOptions;
    state.text = "Choose one.";
    state.canDecline = true;
    state.choiceOptions = {{0, "Gain 4 life", true}, {1, "Put a +1/+1 counter on it", false}};
    widget->setRuledPromptState(state);

    auto *life = btn("ruledChoiceOptionButton_0");
    auto *counter = btn("ruledChoiceOptionButton_1");
    ASSERT_NE(life, nullptr);
    ASSERT_NE(counter, nullptr);
    EXPECT_FALSE(life->isHidden());
    EXPECT_TRUE(life->isEnabled());
    EXPECT_FALSE(counter->isEnabled());
    EXPECT_TRUE(btn("passPriorityButton")->isHidden());
    EXPECT_FALSE(btn("declineClickChoiceButton")->isHidden());

    life->click();
    ASSERT_EQ(optionSpy.count(), 1);
    EXPECT_EQ(optionSpy.takeFirst().at(0).toInt(), 0);
    btn("declineClickChoiceButton")->click();
    EXPECT_EQ(declineSpy.count(), 1);
}

TEST_F(GamePromptWidgetTest, LongTriggerModeChoicesFitBesideTheBattlefield)
{
    GamePromptWidget::RuledPromptState state;
    state.mode = PromptMode::ChoiceOptions;
    state.text = "Choose one.";
    state.choiceOptions = {
        {0, "Creatures you control get +1/+1 and gain trample until end of turn.", true},
        {1, "Target land gains 'Tap: Add three green mana' until end of turn.", true},
        {2, "Draw a card if you control a creature with power 3 or greater.", true},
        {3, "You gain 3 life.", true}};
    widget->setRuledPromptState(state);
    // A four-mode prompt must fit in a side dock without taking the board's width.
    EXPECT_LT(widget->minimumSizeHint().width(), 650);
    widget->resize(650, 400);
    widget->show();
    QApplication::processEvents();
    for (int i = 0; i < 4; ++i) {
        const auto name = QString("ruledChoiceOptionButton_%1").arg(i).toLatin1();
        auto *button = btn(name.constData());
        ASSERT_NE(button, nullptr);
        EXPECT_FALSE(button->isHidden());
        EXPECT_GE(button->width(), button->minimumSizeHint().width());
    }
}

TEST_F(GamePromptWidgetTest, CastCostOptionsUseTheirOwnButtonRouteAndSuppressPriorityControls)
{
    QSignalSpy optionSpy(widget.get(), &GamePromptWidget::ruledCastCostOptionRequested);
    QSignalSpy resolutionSpy(widget.get(), &GamePromptWidget::ruledChoiceOptionRequested);
    QSignalSpy cancelSpy(widget.get(), &GamePromptWidget::cancelTargetingRequested);
    QSignalSpy backSpy(widget.get(), &GamePromptWidget::ruledCastCostBackRequested);
    QSignalSpy confirmSpy(widget.get(), &GamePromptWidget::ruledCastCostConfirmRequested);
    GamePromptWidget::RuledPromptState state;
    state.mode = PromptMode::CastCostOptions;
    state.text = "Behold a Dragon or pay {1}.";
    state.canDecline = true;
    state.choiceOptions = {{0, "Behold a Dragon", true}, {1, "Pay {1}", true}};
    widget->setRuledPromptState(state);

    EXPECT_EQ(widget->effectiveMode(), PromptMode::CastCostOptions);
    EXPECT_TRUE(btn("passPriorityButton")->isHidden());
    EXPECT_FALSE(btn("cancelTargetingButton")->isHidden());
    auto *behold = btn("ruledChoiceOptionButton_0");
    ASSERT_NE(behold, nullptr);
    behold->click();
    ASSERT_EQ(optionSpy.count(), 1);
    EXPECT_EQ(optionSpy.takeFirst().at(0).toInt(), 0);
    EXPECT_EQ(resolutionSpy.count(), 0);
    btn("cancelTargetingButton")->click();
    EXPECT_EQ(cancelSpy.count(), 1);

    state.mode = PromptMode::CastCostObject;
    state.choiceOptions.clear();
    widget->setRuledPromptState(state);
    EXPECT_EQ(widget->effectiveMode(), PromptMode::CastCostObject);
    EXPECT_FALSE(btn("cancelTargetingButton")->isHidden());
    EXPECT_FALSE(btn("declineClickChoiceButton")->isHidden());
    EXPECT_EQ(btn("declineClickChoiceButton")->text(), "Back");
    state.required = 1;
    state.selected = 1;
    state.max = 3;
    state.castCostSelectionConfirmable = false;
    state.castCostSelectionRequiresConfirmation = true;
    widget->setRuledPromptState(state);
    EXPECT_FALSE(btn("confirmTargetsButton")->isHidden());
    EXPECT_FALSE(btn("confirmTargetsButton")->isEnabled());
    EXPECT_EQ(btn("confirmTargetsButton")->text(), "Confirm Costs");
    state.castCostSelectionConfirmable = true;
    widget->setRuledPromptState(state);
    EXPECT_TRUE(btn("confirmTargetsButton")->isEnabled());
    btn("confirmTargetsButton")->click();
    EXPECT_EQ(confirmSpy.count(), 1);
    btn("declineClickChoiceButton")->click();
    EXPECT_EQ(backSpy.count(), 1);
    EXPECT_EQ(resolutionSpy.count(), 0);
}

TEST_F(GamePromptWidgetTest, SingleChoiceCastCostsHideRedundantConfirmation)
{
    GamePromptWidget::RuledPromptState state;
    state.mode = PromptMode::CastCostOptions;
    state.text = "Discard a card or pay 3 life.";
    state.required = 1;
    state.max = 1;
    state.choiceOptions = {{0, "Discard a card", true}, {1, "Pay 3 life", true}};
    widget->setRuledPromptState(state);

    EXPECT_TRUE(btn("confirmTargetsButton")->isHidden());

    state.mode = PromptMode::CastCostObject;
    state.choiceOptions.clear();
    state.selected = 0;
    state.castCostSelectionConfirmable = false;
    widget->setRuledPromptState(state);

    EXPECT_TRUE(btn("confirmTargetsButton")->isHidden());

    state.max = 2;
    state.selected = 1;
    state.castCostSelectionConfirmable = true;
    state.castCostSelectionRequiresConfirmation = true;
    widget->setRuledPromptState(state);

    EXPECT_FALSE(btn("confirmTargetsButton")->isHidden());
}

TEST_F(GamePromptWidgetTest, CastCostOptionControllerCanReplaceStaleButtonsWithObjectPicker)
{
    GamePromptWidget::RuledPromptState options;
    options.mode = PromptMode::CastCostOptions;
    options.text = "Behold a Dragon or pay {1}.";
    options.choiceOptions = {{0, "Behold a Dragon", true}, {1, "Pay {1}", true}};
    widget->setRuledPromptState(options);

    QObject::connect(widget.get(), &GamePromptWidget::ruledCastCostOptionRequested, widget.get(),
                     [this](int optionIndex) {
        ASSERT_EQ(optionIndex, 0);
        GamePromptWidget::RuledPromptState objectPicker;
        objectPicker.mode = PromptMode::CastCostObject;
        objectPicker.text = "Choose a Dragon you control or a Dragon card in your hand.";
        widget->setRuledPromptState(objectPicker);
                     });

    btn("ruledChoiceOptionButton_0")->click();
    EXPECT_EQ(widget->effectiveMode(), PromptMode::CastCostObject);
    EXPECT_EQ(btn("ruledChoiceOptionButton_0"), nullptr);
    EXPECT_EQ(btn("ruledChoiceOptionButton_1"), nullptr);
    EXPECT_EQ(label("promptLabel")->text(), "Choose a Dragon you control or a Dragon card in your hand.");
    EXPECT_FALSE(btn("cancelTargetingButton")->isHidden());
}

TEST_F(GamePromptWidgetTest, HarmonizeShowsFullCostAndCreatureBranchesWithBackAndCancel)
{
    QSignalSpy optionSpy(widget.get(), &GamePromptWidget::ruledCastCostOptionRequested);
    QSignalSpy cancelSpy(widget.get(), &GamePromptWidget::cancelTargetingRequested);
    QSignalSpy backSpy(widget.get(), &GamePromptWidget::ruledCastCostBackRequested);
    GamePromptWidget::RuledPromptState state;
    state.mode = PromptMode::CastCostOptions;
    state.text = "Harmonize: you may tap an untapped creature you control.";
    state.canDecline = true;
    state.castCostSkipLabel = "Pay full Harmonize cost";
    state.choiceOptions = {{0, "Tap a creature", true}};
    widget->setRuledPromptState(state);

    ASSERT_NE(btn("castCostDeclineButton"), nullptr);
    ASSERT_NE(btn("ruledChoiceOptionButton_0"), nullptr);
    EXPECT_EQ(btn("castCostDeclineButton")->text(), "Decline — Pay full Harmonize cost");
    EXPECT_EQ(btn("ruledChoiceOptionButton_0")->text(), "Tap a creature");
    btn("ruledChoiceOptionButton_0")->click();
    ASSERT_EQ(optionSpy.count(), 1);
    EXPECT_EQ(optionSpy.takeFirst().at(0).toInt(), 0);

    state.mode = PromptMode::CastCostObject;
    state.choiceOptions.clear();
    widget->setRuledPromptState(state);
    EXPECT_EQ(btn("declineClickChoiceButton")->text(), "Back");
    btn("declineClickChoiceButton")->click();
    EXPECT_EQ(backSpy.count(), 1);
    btn("cancelTargetingButton")->click();
    EXPECT_EQ(cancelSpy.count(), 1);
}

TEST_F(GamePromptWidgetTest, ZoneSelectionUsesCheckboxesAndConfirmsTheMatchingAuthoredBranch)
{
    QSignalSpy optionSpy(widget.get(), &GamePromptWidget::ruledChoiceOptionRequested);
    GamePromptWidget::RuledPromptState state;
    state.mode = PromptMode::ZoneSelection;
    state.text = "Choose which zones to search.";
    state.choiceOptions = {
        {0, "Hand", true, {1}},
        {1, "Graveyard", true, {2}},
        {2, "Library", true, {3}},
        {3, "Hand + Graveyard", true, {1, 2}},
        {4, "Hand + Library", true, {1, 3}},
        {5, "Graveyard + Library", true, {2, 3}},
        {6, "Hand + Graveyard + Library", true, {1, 2, 3}},
    };
    widget->setRuledPromptState(state);

    auto *hand = widget->findChild<QCheckBox *>("zoneSelectionHandCheckBox");
    auto *graveyard = widget->findChild<QCheckBox *>("zoneSelectionGraveyardCheckBox");
    auto *library = widget->findChild<QCheckBox *>("zoneSelectionLibraryCheckBox");
    auto *confirm = btn("zoneSelectionConfirmButton");
    ASSERT_NE(hand, nullptr);
    ASSERT_NE(graveyard, nullptr);
    ASSERT_NE(library, nullptr);
    ASSERT_NE(confirm, nullptr);
    EXPECT_FALSE(hand->isHidden());
    EXPECT_FALSE(graveyard->isHidden());
    EXPECT_FALSE(library->isHidden());
    EXPECT_FALSE(confirm->isEnabled());
    EXPECT_EQ(btn("ruledChoiceOptionButton_0"), nullptr);

    hand->click();
    graveyard->click();
    EXPECT_TRUE(confirm->isEnabled());
    confirm->click();
    ASSERT_EQ(optionSpy.count(), 1);
    EXPECT_EQ(optionSpy.takeFirst().at(0).toInt(), 3);
}

TEST_F(GamePromptWidgetTest, ResolutionPaymentAutoCompletesAndHasNoPayButton)
{
    GamePromptWidget::RuledPromptState state;
    state.mode = PromptMode::ResolutionPayment;
    state.text = "Pay {2}{R}.";
    state.paymentCurrentlyLegal = false;
    widget->setRuledPromptState(state);
    EXPECT_EQ(btn("resolutionPaymentPayButton"), nullptr);
    ASSERT_NE(btn("resolutionPaymentConfirmButton"), nullptr);
    EXPECT_TRUE(btn("resolutionPaymentConfirmButton")->isHidden());
    EXPECT_TRUE(btn("resolutionPaymentClearButton")->isHidden());
    EXPECT_FALSE(btn("resolutionPaymentDeclineButton")->isHidden());
}

TEST_F(GamePromptWidgetTest, WaitingForResolutionChoiceSuppressesEveryActionControl)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setRuledPromptState({PromptMode::WaitingForChoice, 0, 0, "Waiting for p1...", {}});

    EXPECT_EQ(widget->effectiveMode(), PromptMode::WaitingForChoice);
    EXPECT_EQ(label("promptLabel")->text(), QString("Waiting for p1..."));
    EXPECT_TRUE(btn("passPriorityButton")->isHidden());
    EXPECT_TRUE(btn("resolutionPaymentDeclineButton")->isHidden());
    EXPECT_TRUE(btn("undoLandTapButton")->isHidden());
}

TEST_F(GamePromptWidgetTest, TriggerOrderTakesOverFromTargetingAndShowsTheCallerText)
{
    widget->setLocalPlayerHasPriority(true);
    // CR 603.3b: the engine is hard-blocked on the answer, so a stale mid-cast targeting state
    // must not outrank the ordering prompt.
    widget->setSpellCastPending(true);
    widget->setRuledPromptState(
        {PromptMode::TriggerOrder, 2, 0, "Click the trigger to put on the stack next (2 left).", {}});
    EXPECT_EQ(widget->effectiveMode(), PromptMode::TriggerOrder);
    EXPECT_TRUE(label("promptLabel")->text().contains(QStringLiteral("put on the stack next")));

    widget->setSpellCastPending(false);
    EXPECT_EQ(widget->effectiveMode(), PromptMode::TriggerOrder);
}

TEST_F(GamePromptWidgetTest, TriggerOrderHidesPriorityAndCombatButtons)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setRuledPromptState({PromptMode::TriggerOrder, 2, 0, "Click the trigger to put on the stack next.", {}});
    // Picking happens by clicking a card in the ordering popup — this mode owns no button.
    EXPECT_TRUE(btn("passPriorityButton")->isHidden());
    EXPECT_TRUE(btn("resolutionHandPickConfirmButton")->isHidden());
    EXPECT_TRUE(btn("declineClickChoiceButton")->isHidden());

    widget->setRuledPromptState({});
    EXPECT_EQ(widget->effectiveMode(), PromptMode::Normal);
    EXPECT_FALSE(btn("passPriorityButton")->isHidden());
}

TEST_F(GamePromptWidgetTest, ReplacementImagesOwnThePromptWithoutConfirmationButtons)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setSpellCastPending(true);
    widget->setRuledPromptState({PromptMode::ReplacementEffect, 0, 0, "Click an effect's image to apply it next.", {}});
    EXPECT_EQ(widget->effectiveMode(), PromptMode::ReplacementEffect);
    EXPECT_TRUE(label("promptLabel")->text().contains("apply it next"));
    EXPECT_TRUE(btn("passPriorityButton")->isHidden());
    EXPECT_TRUE(btn("resolutionHandPickConfirmButton")->isHidden());
    EXPECT_TRUE(btn("declineClickChoiceButton")->isHidden());
}

TEST_F(GamePromptWidgetTest, OpeningBottomDoneAppearsOnlyOnAnExactSelection)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setRuledPromptState({PromptMode::OpeningBottom, 2, 0, {}, {}});
    EXPECT_TRUE(btn("passPriorityButton")->isHidden());
    EXPECT_TRUE(btn("openingBottomDoneButton")->isHidden());
    EXPECT_TRUE(btn("openingBottomCancelButton")->isHidden());

    widget->setRuledPromptState({PromptMode::OpeningBottom, 2, 1, {}, {}});
    EXPECT_TRUE(btn("openingBottomDoneButton")->isHidden());
    EXPECT_FALSE(btn("openingBottomCancelButton")->isHidden());

    widget->setRuledPromptState({PromptMode::OpeningBottom, 2, 2, {}, {}});
    EXPECT_FALSE(btn("openingBottomDoneButton")->isHidden());
}

TEST_F(GamePromptWidgetTest, GemstoneOpeningButtonsConfirmSourceAndExileOrFinish)
{
    GamePromptWidget::RuledPromptState prompt;
    prompt.mode=PromptMode::OpeningHandActions;
    prompt.text="Choose Gemstone Caverns or finish.";
    prompt.openingHandConfirmable=true;
    widget->setLocalPlayerHasPriority(true);
    widget->setRuledPromptState(prompt);
    EXPECT_TRUE(btn("passPriorityButton")->isHidden());
    EXPECT_FALSE(btn("openingBottomDoneButton")->isHidden());
    EXPECT_EQ(btn("openingBottomDoneButton")->text(),"Finish");
    QSignalSpy done(widget.get(),&GamePromptWidget::ruledOpeningHandDoneRequested);
    btn("openingBottomDoneButton")->click();
    EXPECT_EQ(done.count(),1);
    prompt.selected=1; prompt.openingHandConfirmable=false;
    widget->setRuledPromptState(prompt);
    EXPECT_TRUE(btn("openingBottomDoneButton")->isHidden());
    EXPECT_FALSE(btn("openingBottomCancelButton")->isHidden());
    prompt.openingHandConfirmable=true;
    widget->setRuledPromptState(prompt);
    EXPECT_EQ(btn("openingBottomDoneButton")->text(),"Begin");
    EXPECT_FALSE(btn("openingBottomDoneButton")->isHidden());
    QSignalSpy cancel(widget.get(),&GamePromptWidget::ruledOpeningHandCancelRequested);
    btn("openingBottomCancelButton")->click();
    EXPECT_EQ(cancel.count(),1);
}

TEST_F(GamePromptWidgetTest, OpeningMulliganButtonsUseEnginePermissions)
{
    GamePromptWidget::RuledPromptState prompt;
    prompt.mode = PromptMode::OpeningMulligan;
    prompt.openingCanKeep = true;
    widget->setRuledPromptState(prompt);
    EXPECT_FALSE(btn("openingKeepButton")->isHidden());
    EXPECT_TRUE(btn("openingMulliganButton")->isHidden());
    prompt.openingCanKeep = false;
    prompt.openingCanRedraw = true;
    widget->setRuledPromptState(prompt);
    EXPECT_TRUE(btn("openingKeepButton")->isHidden());
    EXPECT_FALSE(btn("openingMulliganButton")->isHidden());
}

TEST_F(GamePromptWidgetTest, OpeningMulliganPromptShowsPublishedHandSizes)
{
    GamePromptWidget::RuledPromptState prompt;
    prompt.mode = PromptMode::OpeningMulligan;
    prompt.openingCanKeep = true;
    prompt.openingCanRedraw = true;
    // Two players: 7/6, then 6/5. Three or more add the free first mulligan: 7/7, then 7/6.
    for (const auto &[keep, redraw] : {std::pair{7, 6}, {6, 5}, {7, 7}, {1, 0}}) {
        prompt.openingKeepHandSize = keep;
        prompt.openingRedrawHandSize = redraw;
        widget->setRuledPromptState(prompt);
        EXPECT_EQ(label("promptLabel")->text(),
                  QStringLiteral("Mulligan to %1 or keep these %2?").arg(redraw).arg(keep));
    }
}

TEST_F(GamePromptWidgetTest, OpeningChooseFirstRendersEveryOfferedSeat)
{
    GamePromptWidget::RuledPromptState prompt{PromptMode::OpeningChooseFirst, 0, 0, {}, QVector<int>({7, 19, 42})};
    prompt.openingPickSeatNames = {"Alice", "Bob", "Charlie"};
    widget->setRuledPromptState(prompt);
    auto *third = widget->findChild<QPushButton *>("openingPickSeatButton3");
    ASSERT_NE(third, nullptr);
    EXPECT_FALSE(third->isHidden());
    EXPECT_EQ(third->text(), "Charlie");
    QSignalSpy spy(widget.get(), &GamePromptWidget::ruledOpeningPickSeatRequested);
    third->click();
    ASSERT_EQ(spy.count(), 1);
    EXPECT_EQ(spy.takeFirst().at(0).toInt(), 42);
}

TEST_F(GamePromptWidgetTest, OpeningChooseFirstEmitsTheSeatIdItWasGiven)
{
    widget->setRuledPromptState({PromptMode::OpeningChooseFirst, 0, 0, {}, QVector<int>({3, 7})});
    ASSERT_FALSE(btn("openingPickSeatButton2")->isHidden());
    QSignalSpy spy(widget.get(), &GamePromptWidget::ruledOpeningPickSeatRequested);
    btn("openingPickSeatButton2")->click();
    ASSERT_EQ(spy.count(), 1);
    EXPECT_EQ(spy.at(0).at(0).toInt(), 7);

    // Re-entering with different seats rewires the buttons instead of stacking connections.
    widget->setRuledPromptState({PromptMode::OpeningChooseFirst, 0, 0, {}, QVector<int>({9, 4})});
    btn("openingPickSeatButton2")->click();
    ASSERT_EQ(spy.count(), 2);
    EXPECT_EQ(spy.at(1).at(0).toInt(), 4);
}

// --- Player names ---

TEST_F(GamePromptWidgetTest, ActivePlayerNameRoundTrips)
{
    widget->setActivePlayerName("Alice");
    EXPECT_EQ(widget->getActivePlayerName(), "Alice");
}

// --- First-strike substep button labels ---

TEST_F(GamePromptWidgetTest, FirstStrikeStepPendingChangesButtonText)
{
    widget->setCombatMode(GamePromptWidget::CombatMode::DeclareBlockers, false);
    widget->setLocalPlayerHasPriority(true);
    widget->setFirstStrikeStepPending(true);
    EXPECT_EQ(btn("passPriorityButton")->text(), "First Strike Damage");
}

TEST_F(GamePromptWidgetTest, FirstStrikeDamageStepActiveChangesButtonText)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setFirstStrikeDamageStepActive(true);
    EXPECT_EQ(btn("passPriorityButton")->text(), "Combat Damage");
}

TEST_F(GamePromptWidgetTest, StackItemsChangesButtonTextToNoResponse)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setRuledStackHasItems(true);
    EXPECT_EQ(btn("passPriorityButton")->text(), "No Response");
}

// --- Undo land tap ---

TEST_F(GamePromptWidgetTest, UndoLandTapVisibleWhenAvailableAndHasPriority)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setLandTapUndoAvailable(true);
    EXPECT_FALSE(btn("undoLandTapButton")->isHidden());
}

TEST_F(GamePromptWidgetTest, UndoLandTapHiddenWhenNotAvailable)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setLandTapUndoAvailable(false);
    EXPECT_FALSE(btn("undoLandTapButton")->isVisible());
}

TEST_F(GamePromptWidgetTest, UndoLandTapSignalEmitted)
{
    widget->setLocalPlayerHasPriority(true);
    widget->setLandTapUndoAvailable(true);
    QSignalSpy spy(widget.get(), &GamePromptWidget::undoLandTapRequested);
    btn("undoLandTapButton")->click();
    EXPECT_EQ(spy.count(), 1);
}

int main(int argc, char **argv)
{
    QApplication app(argc, argv);
    ::testing::InitGoogleTest(&argc, argv);
    return RUN_ALL_TESTS();
}

TEST_F(GamePromptWidgetTest, DiagnosticSnapshotRecordsEffectiveModeAndDisabledControls)
{
    widget->setPassPriorityEnabled(false);
    EXPECT_EQ(widget->diagnosticSnapshot().value("effective_mode").toString(), "Normal");
    EXPECT_FALSE(widget->diagnosticSnapshot()
                     .value("buttons")
                     .toObject()
                     .value("passPriorityButton")
                     .toObject()
                     .value("enabled")
                     .toBool(true));
}

TEST_F(GamePromptWidgetTest, OptionalCastCostHasExplicitDeclineWithoutCancellingTheSpell)
{
    QSignalSpy optionSpy(widget.get(), &GamePromptWidget::ruledCastCostOptionRequested);
    QSignalSpy cancelSpy(widget.get(), &GamePromptWidget::cancelTargetingRequested);
    GamePromptWidget::RuledPromptState state;
    state.mode = PromptMode::CastCostOptions;
    state.required = 0;
    state.max = 1;
    state.canDecline = true;
    state.choiceOptions = {{0, "Blight 1", true}};
    widget->setRuledPromptState(state);
    auto *decline = btn("castCostDeclineButton");
    ASSERT_NE(decline, nullptr);
    EXPECT_FALSE(decline->isHidden());
    EXPECT_EQ(decline->text(), "Decline");
    decline->click();
    ASSERT_EQ(optionSpy.count(), 1);
    EXPECT_EQ(optionSpy.takeFirst().at(0).toInt(), -1);
    EXPECT_EQ(cancelSpy.count(), 0);

    state.mode = PromptMode::CastCostObject;
    widget->setRuledPromptState(state);
    EXPECT_FALSE(decline->isHidden());
    EXPECT_EQ(btn("declineClickChoiceButton")->text(), "Back");
    state.canDecline = false;
    widget->setRuledPromptState(state);
    EXPECT_TRUE(decline->isHidden());
}

TEST_F(GamePromptWidgetTest, OptionalResolutionPickAndCostExposeDecline)
{
    for (auto mode : {PromptMode::ResolutionPick, PromptMode::CostSelection, PromptMode::ZoneSelection}) {
        GamePromptWidget::RuledPromptState state;
        state.mode = mode;
        state.canDecline = true;
        widget->setRuledPromptState(state);
        EXPECT_FALSE(btn("declineClickChoiceButton")->isHidden());
        EXPECT_EQ(btn("declineClickChoiceButton")->text(), "Decline");
        EXPECT_TRUE(btn("openingBottomCancelButton")->isHidden());
        state.canDecline = false;
        widget->setRuledPromptState(state);
        EXPECT_TRUE(btn("declineClickChoiceButton")->isHidden());
    }
}

TEST(RuledResolutionChoiceDialogTest, DeclineClearsSelectionOnlyWhenEmptyAnswerIsLegal)
{
    for (int minimum : {0, 1}) {
        QTimer::singleShot(0, [minimum]() {
            auto *dialog = qobject_cast<QDialog *>(QApplication::activeModalWidget());
            ASSERT_NE(dialog, nullptr);
            auto *list = dialog->findChild<QListWidget *>();
            ASSERT_NE(list, nullptr);
            list->itemClicked(list->item(0));
            auto *decline = dialog->findChild<QPushButton *>("resolutionChoiceDeclineButton");
            if (minimum == 0) {
                EXPECT_NE(decline, nullptr);
                if (decline) {
                    decline->click();
                    return;
                }
            } else {
                EXPECT_EQ(decline, nullptr);
            }
            dialog->findChild<QDialogButtonBox *>()->button(QDialogButtonBox::Ok)->click();
        });
        const auto result = askRuledResolutionChoice("Choose a card", {101}, {"Test card"}, minimum, 1, false, false);
        EXPECT_EQ(result.size(), minimum);
    }
}

TEST(RuledResolutionChoiceDialogTest, EscapeAndWindowCloseCannotDiscardAnUnansweredChoice)
{
    bool survivedEscape = false;
    bool survivedClose = false;
    QTimer::singleShot(0, [&] {
        auto *dialog = qobject_cast<QDialog *>(QApplication::activeModalWidget());
        ASSERT_NE(dialog, nullptr);
        EXPECT_FALSE(dialog->windowFlags() & Qt::WindowCloseButtonHint);
        QTest::keyClick(dialog, Qt::Key_Escape);
        survivedEscape = dialog->isVisible();
        dialog->close();
        survivedClose = dialog->isVisible();
        if (survivedClose) {
            auto *list = dialog->findChild<QListWidget *>();
            ASSERT_NE(list, nullptr);
            emit list->itemClicked(list->item(0));
            auto *buttons = dialog->findChild<QDialogButtonBox *>();
            ASSERT_NE(buttons, nullptr);
            buttons->button(QDialogButtonBox::Ok)->click();
        }
    });
    const auto result = askRuledResolutionChoice("Choose a card", {101}, {"Test card"}, 1, 1, false, false);
    EXPECT_TRUE(survivedEscape);
    EXPECT_TRUE(survivedClose);
    EXPECT_EQ(result, QVector<quint32>{101});
}

TEST(RuledCounterQuantityDialogTest, CounterQuantityDialogEditsTwoKindsOnTheSameObject)
{
    CounterContext context = basicCounterContext();
    context.offeredOptions = {{20, "Night", 5}, {10, "Charge", 5}, {30, "Oil", 5}};
    context.initialQuantities.insert(10, 1);

    CounterDialog dialog(context);
    dialog.show();
    QApplication::processEvents();

    auto *night = counterInput(dialog, 20);
    auto *charge = counterInput(dialog, 10);
    auto *oil = counterInput(dialog, 30);
    auto *apply = counterButton(dialog, "counterQuantityApplyButton");
    ASSERT_NE(night, nullptr);
    ASSERT_NE(charge, nullptr);
    ASSERT_NE(oil, nullptr);
    ASSERT_NE(apply, nullptr);

    // The option IDs deliberately do not sort in display-label order.
    replaceCounterTextByKeyboard(night, "2");
    replaceCounterTextByKeyboard(charge, "1");
    replaceCounterTextByKeyboard(oil, "0");
    EXPECT_TRUE(apply->isEnabled());
    apply->click();

    ASSERT_EQ(dialog.result(), QDialog::Accepted);
    const auto result = dialog.acceptedQuantityResult();
    ASSERT_TRUE(result.has_value());
    EXPECT_EQ(result->costIndex, context.costIndex);
    EXPECT_EQ(result->objectId, context.objectId);
    EXPECT_EQ(result->zoneChangeGeneration, 0U);
    ASSERT_EQ(result->selections.size(), 2);
    EXPECT_EQ(result->selections.at(0).optionId, 10U);
    EXPECT_EQ(result->selections.at(0).count, 1U);
    EXPECT_EQ(result->selections.at(1).optionId, 20U);
    EXPECT_EQ(result->selections.at(1).count, 2U);

    // Typing zero for every offered kind applies an empty selection; it is not Cancel.
    dialog.setContext(context);
    dialog.show();
    QApplication::processEvents();
    for (const auto &option : context.offeredOptions) {
        auto *input = counterInput(dialog, option.optionId);
        ASSERT_NE(input, nullptr);
        replaceCounterTextByKeyboard(input, "0");
    }
    EXPECT_TRUE(apply->isEnabled());
    apply->click();
    ASSERT_EQ(dialog.result(), QDialog::Accepted);
    const auto emptyResult = dialog.acceptedQuantityResult();
    ASSERT_TRUE(emptyResult.has_value());
    EXPECT_TRUE(emptyResult->selections.isEmpty());
}

TEST(RuledCounterQuantityDialogTest, CounterQuantityDialogRejectsUnsignedOverflowAndOverAvailability)
{
    const quint32 maxUint32 = std::numeric_limits<quint32>::max();
    CounterContext context = basicCounterContext();
    context.offeredOptions = {{11, "Any counter", maxUint32}};
    context.remainingForThisObject = maxUint32;

    CounterDialog dialog(context);
    dialog.show();
    QApplication::processEvents();
    auto *input = counterInput(dialog, 11);
    auto *apply = counterButton(dialog, "counterQuantityApplyButton");
    ASSERT_NE(input, nullptr);
    ASSERT_NE(apply, nullptr);

    const QString invalidValues[] = {QString(), QStringLiteral("-1"), QStringLiteral("abc"),
                                     QStringLiteral("1.5"), QStringLiteral("4294967296")};
    for (const QString &invalid : invalidValues) {
        replaceCounterTextByKeyboard(input, invalid);
        EXPECT_FALSE(apply->isEnabled()) << invalid.toStdString();
    }

    context.offeredOptions = {{12, "Charge", 10}};
    dialog.setContext(context);
    QApplication::processEvents();
    input = counterInput(dialog, 12);
    ASSERT_NE(input, nullptr);
    replaceCounterTextByKeyboard(input, "11");
    EXPECT_FALSE(apply->isEnabled());

    context.offeredOptions = {{12, "Charge", 20}, {13, "Night", 20}};
    context.remainingForThisObject = 12;
    dialog.setContext(context);
    QApplication::processEvents();
    auto *charge = counterInput(dialog, 12);
    auto *night = counterInput(dialog, 13);
    ASSERT_NE(charge, nullptr);
    ASSERT_NE(night, nullptr);
    replaceCounterTextByKeyboard(charge, "8");
    replaceCounterTextByKeyboard(night, "5");
    EXPECT_FALSE(apply->isEnabled());

    context.offeredOptions = {{14, "Night", maxUint32}};
    context.remainingForThisObject = maxUint32;
    dialog.setContext(context);
    QApplication::processEvents();
    input = counterInput(dialog, 14);
    ASSERT_NE(input, nullptr);
    replaceCounterTextByKeyboard(input, QString::number(static_cast<qulonglong>(maxUint32)));
    EXPECT_TRUE(apply->isEnabled());
    apply->click();

    const auto result = dialog.acceptedQuantityResult();
    ASSERT_TRUE(result.has_value());
    ASSERT_EQ(result->selections.size(), 1);
    EXPECT_EQ(result->selections.first().count, maxUint32);
}

TEST(RuledCounterQuantityDialogTest, CounterQuantityDialogCancelPreservesDraft)
{
    CounterContext context = basicCounterContext();
    context.offeredOptions = {{31, "Charge", 5}};
    context.remainingForThisObject = 5;
    context.initialQuantities.insert(31, 2);
    const quint32 draftBefore = context.initialQuantities.value(31);

    CounterDialog canceled(context);
    canceled.show();
    QApplication::processEvents();
    auto *cancelInput = counterInput(canceled, 31);
    auto *cancelButton = counterButton(canceled, "counterQuantityCancelButton");
    ASSERT_NE(cancelInput, nullptr);
    ASSERT_NE(cancelButton, nullptr);
    replaceCounterTextByKeyboard(cancelInput, "4");
    cancelButton->click();
    EXPECT_EQ(canceled.result(), QDialog::Rejected);
    EXPECT_FALSE(canceled.acceptedQuantityResult().has_value());
    EXPECT_EQ(context.initialQuantities.value(31), draftBefore);

    CounterDialog closed(context);
    closed.show();
    QApplication::processEvents();
    auto *closeInput = counterInput(closed, 31);
    ASSERT_NE(closeInput, nullptr);
    replaceCounterTextByKeyboard(closeInput, "3");
    closed.close();
    EXPECT_EQ(closed.result(), QDialog::Rejected);
    EXPECT_FALSE(closed.acceptedQuantityResult().has_value());
    EXPECT_EQ(context.initialQuantities.value(31), draftBefore);
}

TEST(RuledCounterQuantityDialogTest, CounterQuantityDialogReopensWithoutDuplicateRows)
{
    CounterContext first = basicCounterContext();
    first.displayName = "Same card name";
    first.objectId = 701;
    first.offeredOptions = {{33, "Charge", 5}, {44, "Night", 5}};
    first.remainingForThisObject = 5;
    first.initialQuantities.insert(33, 2);

    CounterDialog dialog(first);
    dialog.show();
    QApplication::processEvents();
    EXPECT_EQ(dialog.findChildren<QLineEdit *>().size(), 2);
    ASSERT_NE(counterInput(dialog, 33), nullptr);
    EXPECT_EQ(counterInput(dialog, 33)->text(), QStringLiteral("2"));
    replaceCounterTextByKeyboard(counterInput(dialog, 33), "4");

    CounterContext second = first;
    second.objectId = 702;
    second.offeredOptions = {{33, "Charge counters", 5}, {55, "Oil", 5}};
    second.initialQuantities.clear();
    second.initialQuantities.insert(33, 1);
    dialog.setContext(second);
    QApplication::processEvents();
    EXPECT_EQ(dialog.findChildren<QLineEdit *>().size(), 2);
    EXPECT_EQ(counterInput(dialog, 44), nullptr);
    ASSERT_NE(counterInput(dialog, 33), nullptr);
    ASSERT_NE(counterInput(dialog, 55), nullptr);
    EXPECT_EQ(counterInput(dialog, 33)->text(), QStringLiteral("1"));

    dialog.setContext(second);
    QApplication::processEvents();
    EXPECT_EQ(dialog.findChildren<QLineEdit *>().size(), 2);
    auto *chargeAfterReopen = counterInput(dialog, 33);
    auto *oilAfterReopen = counterInput(dialog, 55);
    auto *apply = counterButton(dialog, "counterQuantityApplyButton");
    ASSERT_NE(chargeAfterReopen, nullptr);
    ASSERT_NE(oilAfterReopen, nullptr);
    ASSERT_NE(apply, nullptr);
    EXPECT_EQ(chargeAfterReopen->text(), QStringLiteral("1"));
    replaceCounterTextByKeyboard(chargeAfterReopen, "3");
    replaceCounterTextByKeyboard(oilAfterReopen, "0");
    apply->click();

    const auto result = dialog.acceptedQuantityResult();
    ASSERT_TRUE(result.has_value());
    EXPECT_EQ(result->objectId, 702U);
    EXPECT_EQ(result->zoneChangeGeneration, 0U);
    ASSERT_EQ(result->selections.size(), 1);
    EXPECT_EQ(result->selections.first().optionId, 33U);
    EXPECT_EQ(result->selections.first().count, 3U);
}

TEST(RuledCounterQuantityDialogTest, CounterQuantityDialogRejectsStaleCapturedContextValues)
{
    CounterContext captured = basicCounterContext();
    captured.offeredOptions = {{12, "Charge", 5}, {7, "Night", 5}};
    captured.initialQuantities.insert(12, 1);
    CounterDialog dialog(captured);
    ASSERT_NE(counterButton(dialog, "counterQuantityApplyButton"), nullptr);
    EXPECT_TRUE(counterButton(dialog, "counterQuantityApplyButton")->isEnabled());

    CounterDialog::Result result;
    result.costIndex = captured.costIndex;
    result.objectId = captured.objectId;
    result.zoneChangeGeneration = captured.zoneChangeGeneration;
    result.selections = {{12, 2}, {7, 1}};
    EXPECT_TRUE(CounterDialog::isResultCurrent(captured, captured, result));

    CounterContext current = captured;
    current.offeredOptions = {{7, "Renamed night", 5}, {12, "Renamed charge", 5}};
    EXPECT_TRUE(CounterDialog::isResultCurrent(captured, current, result));

    current = captured;
    current.initialQuantities.insert(12, 3);
    EXPECT_TRUE(CounterDialog::isResultCurrent(captured, current, result));

    current = captured;
    current.initialQuantities.clear();
    current.initialQuantities.insert(99, 3);
    EXPECT_TRUE(CounterDialog::isResultCurrent(captured, current, result));

    current = captured;
    current.objectId += 1;
    EXPECT_FALSE(CounterDialog::isResultCurrent(captured, current, result));

    current = captured;
    current.zoneChangeGeneration += 1;
    EXPECT_FALSE(CounterDialog::isResultCurrent(captured, current, result));

    current = captured;
    current.offeredOptions.removeLast();
    EXPECT_FALSE(CounterDialog::isResultCurrent(captured, current, result));

    current = captured;
    current.offeredOptions[0].availableCount = 4;
    EXPECT_FALSE(CounterDialog::isResultCurrent(captured, current, result));

    current = captured;
    current.remainingForThisObject = 4;
    EXPECT_FALSE(CounterDialog::isResultCurrent(captured, current, result));

    auto mismatchedResult = result;
    mismatchedResult.zoneChangeGeneration += 1;
    EXPECT_FALSE(CounterDialog::isResultCurrent(captured, captured, mismatchedResult));
}
