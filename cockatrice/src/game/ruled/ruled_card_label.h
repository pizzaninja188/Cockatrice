#ifndef COCKATRICE_RULED_CARD_LABEL_H
#define COCKATRICE_RULED_CARD_LABEL_H

#include <QFont>
#include <QFontMetricsF>
#include <QRectF>
#include <QString>

/**
 * Text painted over a card in a ruled game can be the only thing that tells two cards apart, such as
 * same-named proposed tokens without art. QPainter silently clips text that overflows its rectangle,
 * so shrink the font until the whole label fits. Labels that already fit keep the player's font size.
 */
inline QFont ruledCardLabelFont(QFont font, const QRectF &bounds, int flags, const QString &text)
{
    constexpr int minimumPixelSize = 6;
    const auto fits = [&] {
        const QRectF needed = QFontMetricsF(font).boundingRect(bounds, flags, text);
        return needed.width() <= bounds.width() && needed.height() <= bounds.height();
    };
    while (font.pixelSize() > minimumPixelSize && !fits()) {
        font.setPixelSize(font.pixelSize() - 1);
    }
    return font;
}

#endif // COCKATRICE_RULED_CARD_LABEL_H
