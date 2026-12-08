#include "../../oracle/src/oracleimporter.h"

#include <QBuffer>
#include <QFile>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QTemporaryDir>
#include <gtest/gtest.h>
#include <libcockatrice/card/database/card_database_cache.h>
#include <libcockatrice/card/database/card_database_data.h>
#include <libcockatrice/card/database/parser/cockatrice_xml_4.h>
#include <libcockatrice/card/set/card_set.h>
#include <libcockatrice/interfaces/noop_card_preference_provider.h>
#include <libcockatrice/interfaces/noop_card_set_priority_controller.h>

TEST(RuledOracleImportTest, SavesExactFacesInDatabaseWithoutCompanionFile)
{
    NoopCardSetPriorityController priorities;
    OracleImporter importer;
    const QList<QVariant> cards{
        QVariantMap{{"name", "Forest"},
                    {"text", "{T}: Add {G}."},
                    {"layout", "normal"},
                    {"types", QStringList{"Land"}},
                    {"number", "1"}},
        QVariantMap{{"name", "Fire // Ice"},
                    {"faceName", "Fire"},
                    {"text", "Fire text"},
                    {"layout", "split"},
                    {"types", QStringList{"Instant"}},
                    {"number", "2"}},
        QVariantMap{{"name", "Fire // Ice"},
                    {"faceName", "Ice"},
                    {"text", "Ice text"},
                    {"layout", "split"},
                    {"types", QStringList{"Instant"}},
                    {"number", "2"}},
        QVariantMap{{"name", "Beanstalk Giant // Fertile Footsteps"},
                    {"faceName", "Beanstalk Giant"},
                    {"text", "Giant text"},
                    {"layout", "adventure"},
                    {"types", QStringList{"Creature"}},
                    {"number", "3"}},
        QVariantMap{{"name", "Beanstalk Giant // Fertile Footsteps"},
                    {"faceName", "Fertile Footsteps"},
                    {"text", "Adventure text"},
                    {"layout", "adventure"},
                    {"types", QStringList{"Sorcery"}},
                    {"number", "3"}},
        QVariantMap{{"name", "Brutal Cathar // Moonrage Brute"},
                    {"faceName", "Moonrage Brute"},
                    {"text", "Back face text"},
                    {"layout", "transform"},
                    {"side", "b"},
                    {"types", QStringList{"Creature"}},
                    {"number", "4"}},
        QVariantMap{{"name", "Bala Ged Recovery // Bala Ged Sanctuary"},
                    {"faceName", "Bala Ged Sanctuary"},
                    {"text", "Land face text"},
                    {"layout", "modal_dfc"},
                    {"side", "b"},
                    {"types", QStringList{"Land"}},
                    {"number", "5"}},
    };
    const QJsonObject set{{"code", "TST"}, {"name", "Test"}, {"type", "expansion"},
                          {"releaseDate", "2026-01-01"}, {"cards", QJsonArray::fromVariantList(cards)}};
    const auto source = QJsonDocument(QJsonObject{{"data", QJsonObject{{"TST", set}}}}).toJson();
    ASSERT_TRUE(importer.readSetsFromByteArray(source));
    ASSERT_EQ(importer.startImport(), 1);
    QTemporaryDir directory;
    const QString path = directory.filePath("cards.xml");
    ASSERT_TRUE(importer.saveToFile(path, "https://example.test/source", "snapshot"));
    EXPECT_FALSE(QFile::exists(directory.filePath("cards.ruled-oracle.json")));
    QFile input(path);
    ASSERT_TRUE(input.open(QIODevice::ReadOnly));
    CockatriceXml4Parser parser(&priorities);
    CardDatabaseData loaded;
    QObject::connect(&parser, &ICardDatabaseParser::addCard,
                     [&loaded](CardInfoPtr card) { loaded.cards.insert(card->getName(), card); });
    QObject::connect(&parser, &ICardDatabaseParser::addSet,
                     [&loaded](CardSetPtr set) { loaded.sets.insert(set->getShortName(), set); });
    parser.parseFile(input);
    const auto expectExactFaces = [&cards](const CardNameMap &snapshot) {
        for (const auto &record : cards) {
            const auto data = record.toMap();
            const QString cardName = data.value("name").toString();
            const QString faceName = data.value("faceName", cardName).toString();
            const QString text = data.value("text").toString();
            const auto card = snapshot.value(data.contains("side") ? faceName : cardName);
            ASSERT_TRUE(card) << faceName.toStdString();
            EXPECT_EQ(card->ruled().compatibleFaceText(cardName, faceName, RuledOracleText::textSha256(text)), text)
                << faceName.toStdString();
        }
        EXPECT_EQ(snapshot.value("Fire // Ice")->getText(), QStringLiteral("Fire text\n\n---\n\nIce text"));
    };
    {
        SCOPED_TRACE("XML import");
        expectExactFaces(loaded.cards);
    }
    const QString cachePath = path + ".cache";
    const QByteArray sourceHash("test-source-hash");
    ASSERT_TRUE(CardDatabaseCache::write(cachePath, loaded, sourceHash));
    CardDatabaseData cached;
    ASSERT_TRUE(CardDatabaseCache::read(cachePath, cached, sourceHash, &priorities));
    SCOPED_TRACE("binary cache");
    expectExactFaces(cached.cards);
}

TEST(RuledOracleImportTest, KeepsEveryDistinctTextForANameSharedByTwoOracleCards)
{
    // Red Herring (Murders at Karlov Manor) and the Mystery Booster 2 playtest Red Herring are
    // different Oracle cards with one name. Card-level display keeps the first, higher-priority
    // printing; the exact faces keep both so the engine fingerprint selects the implemented one.
    const QString realText =
        QStringLiteral("Haste\nThis creature attacks each combat if able.\n{2}, Sacrifice this creature: Draw a card.");
    const QString playtestText = QStringLiteral("{1}{U}: Exchange Red Herring from your hand.");
    const auto redHerring = [](const QString &text, const QString &number) {
        return QVariantMap{{"name", "Red Herring"},
                           {"text", text},
                           {"layout", "normal"},
                           {"types", QStringList{"Creature"}},
                           {"number", number}};
    };
    const QJsonObject real{{"code", "MKM"},
                           {"name", "Murders at Karlov Manor"},
                           {"type", "expansion"},
                           {"releaseDate", "2024-02-09"},
                           {"cards", QJsonArray::fromVariantList({redHerring(realText, "1")})}};
    const QJsonObject playtest{{"code", "CMB2"},
                               {"name", "Mystery Booster Playtest Cards 2021"},
                               {"type", "funny"},
                               {"releaseDate", "2021-03-19"},
                               {"cards", QJsonArray::fromVariantList({redHerring(playtestText, "2"),
                                                                      redHerring(playtestText, "3")})}};
    const auto source =
        QJsonDocument(QJsonObject{{"data", QJsonObject{{"MKM", real}, {"CMB2", playtest}}}}).toJson();
    NoopCardSetPriorityController priorities;
    OracleImporter importer;
    ASSERT_TRUE(importer.readSetsFromByteArray(source));
    importer.startImport();
    QTemporaryDir directory;
    const QString path = directory.filePath("cards.xml");
    ASSERT_TRUE(importer.saveToFile(path, "https://example.test/source", "snapshot"));
    QFile input(path);
    ASSERT_TRUE(input.open(QIODevice::ReadOnly));
    CockatriceXml4Parser parser(&priorities);
    CardDatabaseData loaded;
    QObject::connect(&parser, &ICardDatabaseParser::addCard,
                     [&loaded](CardInfoPtr card) { loaded.cards.insert(card->getName(), card); });
    QObject::connect(&parser, &ICardDatabaseParser::addSet,
                     [&loaded](CardSetPtr set) { loaded.sets.insert(set->getShortName(), set); });
    parser.parseFile(input);
    const auto expectBothIdentities = [&](const CardNameMap &snapshot) {
        const auto card = snapshot.value("Red Herring");
        ASSERT_TRUE(card);
        for (const QString &text : {realText, playtestText}) {
            const auto face = card->ruled().inspectFace("Red Herring", "Red Herring", RuledOracleText::textSha256(text));
            EXPECT_EQ(face.status, RuledOracleText::FaceStatus::Matched);
            EXPECT_EQ(face.text, RuledOracleText::normalizedText(text));
        }
        const QString unknown = RuledOracleText::textSha256(QStringLiteral("Neither card"));
        const auto mismatch = card->ruled().inspectFace("Red Herring", "Red Herring", unknown);
        EXPECT_EQ(mismatch.status, RuledOracleText::FaceStatus::FingerprintMismatch);
        EXPECT_TRUE(mismatch.actualSha256.contains(RuledOracleText::textSha256(realText)));
        EXPECT_TRUE(mismatch.actualSha256.contains(RuledOracleText::textSha256(playtestText)));
    };
    {
        SCOPED_TRACE("XML import");
        expectBothIdentities(loaded.cards);
    }
    const QString cachePath = path + ".cache";
    const QByteArray sourceHash("test-source-hash");
    ASSERT_TRUE(CardDatabaseCache::write(cachePath, loaded, sourceHash));
    CardDatabaseData cached;
    ASSERT_TRUE(CardDatabaseCache::read(cachePath, cached, sourceHash, &priorities));
    SCOPED_TRACE("binary cache");
    expectBothIdentities(cached.cards);
}

TEST(RuledOracleImportTest, RejectsAnExactlyRepeatedFaceButAcceptsDistinctSameNameTexts)
{
    const auto parse = [](const QByteArray &faces) {
        QByteArray source = "<cockatrice_carddatabase version=\"4\"><cards><card><name>Red Herring</name>"
                            "<text>Display</text><ruled-oracle>" +
                            faces + "</ruled-oracle></card></cards></cockatrice_carddatabase>";
        QBuffer input(&source);
        EXPECT_TRUE(input.open(QIODevice::ReadOnly));
        NoopCardSetPriorityController priorities;
        CockatriceXml4Parser parser(&priorities);
        CardInfoPtr parsed;
        QObject::connect(&parser, &ICardDatabaseParser::addCard, [&parsed](CardInfoPtr card) { parsed = card; });
        parser.parseFile(input);
        return parsed;
    };
    const QByteArray real = "<face card-name=\"Red Herring\" face-name=\"Red Herring\"><text>Haste</text></face>";
    const QByteArray playtest = "<face card-name=\"Red Herring\" face-name=\"Red Herring\"><text>Exchange</text></face>";
    const auto distinct = parse(real + playtest);
    ASSERT_TRUE(distinct);
    EXPECT_EQ(distinct->ruled().compatibleFaceText("Red Herring", "Red Herring", RuledOracleText::textSha256("Exchange")),
              QStringLiteral("Exchange"));
    const auto repeated = parse(real + real);
    ASSERT_TRUE(repeated);
    EXPECT_EQ(repeated->ruled()
                  .inspectFace("Red Herring", "Red Herring", RuledOracleText::textSha256("Haste"))
                  .status,
              RuledOracleText::FaceStatus::MissingFace)
        << "a corrupt block is discarded whole";
}
