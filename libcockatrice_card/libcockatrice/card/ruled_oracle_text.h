#ifndef RULED_ORACLE_TEXT_H
#define RULED_ORACLE_TEXT_H

#include <QList>
#include <QString>

class QDataStream;
class QXmlStreamReader;
class QXmlStreamWriter;

struct RuledOracleTextFace
{
    QString cardName;
    QString faceName;
    QString oracleText;
};

/// Exact external faces, separate from the combined text used for ordinary card display. A
/// card/face name may carry several texts when distinct Oracle cards share the name; lookups
/// select the one whose normalized fingerprint the engine supplies.
class RuledOracleText
{
public:
    enum class FaceStatus
    {
        Matched,
        MissingFace,
        InvalidFingerprint,
        FingerprintMismatch,
        EmptyText
    };
    struct FaceResult
    {
        QString text;
        FaceStatus status;
        QString actualSha256;
    };
    static QString normalizedText(const QString &text);
    static QString textSha256(const QString &text);
    void addFace(const QString &cardName, const QString &faceName, const QString &text);
    void readXml(QXmlStreamReader &xml);
    void writeXml(QXmlStreamWriter &xml) const;
    static RuledOracleText readCache(QDataStream &in);
    void writeCache(QDataStream &out) const;
    FaceResult inspectFace(const QString &cardName, const QString &faceName, const QString &sha256) const;
    QString compatibleFaceText(const QString &cardName, const QString &faceName, const QString &sha256) const;

private:
    bool contains(const QString &cardName, const QString &faceName, const QString &normalized) const;
    QList<RuledOracleTextFace> faces;
};

#endif
