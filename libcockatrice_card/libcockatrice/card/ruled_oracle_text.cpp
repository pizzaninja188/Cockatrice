#include "ruled_oracle_text.h"

#include <QCryptographicHash>
#include <QDataStream>
#include <QRegularExpression>
#include <QStringList>
#include <QXmlStreamReader>
#include <QXmlStreamWriter>
#include <utility>

QString RuledOracleText::normalizedText(const QString &text)
{
    static const QRegularExpression loyaltyCost(QStringLiteral(R"(^\[((?:\+|−|-)?(?:\d+|X))\]:)"));
    QString normalized = text;
    normalized.replace(QStringLiteral("\r\n"), QStringLiteral("\n"));
    normalized.replace(QLatin1Char('\r'), QLatin1Char('\n'));
    QStringList lines;
    for (const QString &line : normalized.split(QLatin1Char('\n'))) {
        QString trimmed = line.trimmed();
        if (!trimmed.isEmpty()) {
            trimmed.replace(loyaltyCost, QStringLiteral("\\1:"));
            lines.append(trimmed);
        }
    }
    return lines.join(QLatin1Char('\n'));
}

QString RuledOracleText::textSha256(const QString &text)
{
    return QString::fromLatin1(
        QCryptographicHash::hash(normalizedText(text).toUtf8(), QCryptographicHash::Sha256).toHex());
}

bool RuledOracleText::contains(const QString &cardName, const QString &faceName, const QString &normalized) const
{
    for (const auto &face : faces) {
        if (face.cardName == cardName && face.faceName == faceName && face.oracleText == normalized) {
            return true;
        }
    }
    return false;
}

void RuledOracleText::addFace(const QString &cardName, const QString &faceName, const QString &text)
{
    if (cardName.isEmpty() || faceName.isEmpty()) {
        return;
    }
    // Two game cards can share an Oracle name (Red Herring and its playtest card). Keep each
    // distinct text; the engine's fingerprint selects the identity it implements.
    const QString normalized = normalizedText(text);
    if (!contains(cardName, faceName, normalized)) {
        faces.append({cardName, faceName, normalized});
    }
}

void RuledOracleText::readXml(QXmlStreamReader &xml)
{
    faces.clear();
    bool invalid = false;
    while (xml.readNextStartElement()) {
        if (xml.name() != QLatin1String("face")) {
            invalid = true;
            xml.skipCurrentElement();
            continue;
        }
        const QString cardName = xml.attributes().value("card-name").toString();
        const QString faceName = xml.attributes().value("face-name").toString();
        QString text;
        bool hasText = false;
        while (xml.readNextStartElement()) {
            if (xml.name() == QLatin1String("text") && !hasText) {
                text = xml.readElementText();
                hasText = true;
            } else {
                invalid = true;
                xml.skipCurrentElement();
            }
        }
        invalid |= !hasText || cardName.isEmpty() || faceName.isEmpty();
        // The writer never repeats a face text, so an exact duplicate marks a corrupt block.
        invalid |= contains(cardName, faceName, normalizedText(text));
        addFace(cardName, faceName, text);
    }
    if (invalid || xml.hasError()) {
        faces.clear();
    }
}

void RuledOracleText::writeXml(QXmlStreamWriter &xml) const
{
    if (faces.isEmpty()) {
        return;
    }
    xml.writeStartElement("ruled-oracle");
    for (const auto &face : faces) {
        xml.writeStartElement("face");
        xml.writeAttribute("card-name", face.cardName);
        xml.writeAttribute("face-name", face.faceName);
        xml.writeTextElement("text", face.oracleText);
        xml.writeEndElement();
    }
    xml.writeEndElement();
}

RuledOracleText RuledOracleText::readCache(QDataStream &in)
{
    RuledOracleText result;
    quint32 count = 0;
    in >> count;
    for (quint32 i = 0; i < count; ++i) {
        RuledOracleTextFace face;
        in >> face.cardName >> face.faceName >> face.oracleText;
        if (in.status() != QDataStream::Ok) {
            return {};
        }
        result.faces.append(std::move(face));
    }
    return result;
}

void RuledOracleText::writeCache(QDataStream &out) const
{
    out << static_cast<quint32>(faces.size());
    for (const auto &face : faces) {
        out << face.cardName << face.faceName << face.oracleText;
    }
}

RuledOracleText::FaceResult
RuledOracleText::inspectFace(const QString &cardName, const QString &faceName, const QString &sha256) const
{
    static const QRegularExpression fingerprint(QStringLiteral("^[0-9a-fA-F]{64}$"));
    if (!fingerprint.match(sha256).hasMatch()) {
        return {{}, FaceStatus::InvalidFingerprint, {}};
    }
    QStringList loadedSha256;
    for (const auto &face : faces) {
        if (face.cardName == cardName && face.faceName == faceName) {
            const QString actualSha256 = textSha256(face.oracleText);
            if (actualSha256 == sha256.toLower()) {
                return {face.oracleText, face.oracleText.isEmpty() ? FaceStatus::EmptyText : FaceStatus::Matched,
                        actualSha256};
            }
            loadedSha256.append(actualSha256);
        }
    }
    if (loadedSha256.isEmpty()) {
        return {{}, FaceStatus::MissingFace, {}};
    }
    return {{}, FaceStatus::FingerprintMismatch, loadedSha256.join(QStringLiteral(", "))};
}

QString
RuledOracleText::compatibleFaceText(const QString &cardName, const QString &faceName, const QString &sha256) const
{
    return inspectFace(cardName, faceName, sha256).text;
}
