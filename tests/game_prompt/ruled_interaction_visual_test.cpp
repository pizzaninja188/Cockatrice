#include "game/ruled/ruled_card_label.h"
#include "game/ruled/ruled_interaction_visual.h"

#include <QImage>
#include <gtest/gtest.h>

namespace
{
QImage render(const RuledInteractionVisual &visual, int strength = 45)
{
    QImage image(80, 100, QImage::Format_ARGB32_Premultiplied);
    image.fill(Qt::white);
    QPainter painter(&image);
    QPainterPath shape;
    shape.addRoundedRect(QRectF(10, 10, 60, 80), 8, 8);
    RuledInteractionPainter::paint(&painter, shape, visual, strength);
    return image;
}
} // namespace

TEST(RuledInteractionVisual, DarkensIneligibleArtWithoutCoveringOutsideTheCard)
{
    const auto image = render({true});
    EXPECT_NEAR(image.pixelColor(40, 50).red(), 140, 1);
    EXPECT_EQ(image.pixelColor(0, 0), QColor(Qt::white));
    EXPECT_EQ(image.pixelColor(10, 10), QColor(Qt::white));
}

TEST(RuledInteractionVisual, CandidatesUseWhiteWithDarkBacking)
{
    const auto image = render({false, true});
    EXPECT_EQ(image.pixelColor(40, 50), QColor(Qt::white));
    EXPECT_EQ(image.pixelColor(10, 50), QColor(Qt::white));
    EXPECT_LT(image.pixelColor(13, 50).red(), 80);
    EXPECT_EQ(render({}).pixelColor(10, 50), QColor(Qt::white));
}

TEST(RuledInteractionVisual, AffordableCardsUseWhiteWithDarkBackingAndSelectionTakesPrecedence)
{
    const auto image = render({false, false, true});
    EXPECT_EQ(image.pixelColor(10, 50), QColor(Qt::white));
    EXPECT_LT(image.pixelColor(13, 50).red(), 80);
    EXPECT_EQ(image.pixelColor(40, 50), QColor(Qt::white));
    EXPECT_EQ(render({true, false, true}), render({true}));
    EXPECT_EQ(render({false, true, true}), render({false, true}));
}

TEST(RuledInteractionVisual, DimStrengthIsBoundedAndPainterStateIsRestored)
{
    EXPECT_EQ(render({true}, -10).pixelColor(40, 50), QColor(Qt::white));
    EXPECT_EQ(render({true}, 150).pixelColor(40, 50), QColor(Qt::black));
    QImage image(80, 100, QImage::Format_ARGB32_Premultiplied);
    image.fill(Qt::white);
    QPainter painter(&image);
    painter.setPen(QPen(Qt::magenta, 7));
    painter.setBrush(Qt::green);
    const auto pen = painter.pen();
    const auto brush = painter.brush();
    QPainterPath shape;
    shape.addRect(QRectF(0, 0, 80, 100));
    RuledInteractionPainter::paint(&painter, shape, {true, true});
    EXPECT_EQ(painter.pen(), pen);
    EXPECT_EQ(painter.brush(), brush);
    // Selection badges and counters painted afterwards retain their full contrast.
    painter.fillRect(QRect(30, 40, 20, 20), Qt::yellow);
    EXPECT_EQ(image.pixelColor(40, 50), QColor(Qt::yellow));
}

TEST(RuledCardLabel, ShrinksOnlyLabelsThatWouldBeClipped)
{
    // The label area of a 72x102 card face.
    const QRectF bounds(4, 4, 64, 94);
    constexpr int flags = Qt::AlignCenter | Qt::TextWrapAnywhere;
    QFont font;
    font.setPixelSize(12);
    const auto fits = [&](const QFont &candidate, const QString &text) {
        const QRectF needed = QFontMetricsF(candidate).boundingRect(bounds, flags, text);
        return needed.width() <= bounds.width() && needed.height() <= bounds.height();
    };

    EXPECT_EQ(ruledCardLabelFont(font, bounds, flags, QStringLiteral("Hand")), font);

    const auto label = QStringLiteral("Golem | 3/3 | Colorless | Artifact Creature Golem | Vigilance | First strike | "
                                      "Lifelink | Indestructible | Menace");
    ASSERT_FALSE(fits(font, label));
    const QFont fitted = ruledCardLabelFont(font, bounds, flags, label);
    EXPECT_TRUE(fits(fitted, label));
    EXPECT_LT(fitted.pixelSize(), 12);

    // Text no legible size can hold stops at the minimum instead of shrinking away.
    EXPECT_GE(ruledCardLabelFont(font, bounds, flags, label.repeated(20)).pixelSize(), 6);
}
