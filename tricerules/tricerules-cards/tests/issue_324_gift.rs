//! Issue #324: Gift (CR 702.174) as one optional "choose an opponent" cast-cost option
//! (`CastCostOptionDef::Gift`) whose chosen player a `GiveGift` instruction rewards, and the five
//! complete cards it unlocks. Each fingerprint is SHA-256 of the exact pinned normalized Oracle
//! text.

use tricerules_cards::primitives::{
    CastCostOptionDef, GameCondition, GiftKind, SpellEffectKind, TriggerCondition,
};
use tricerules_cards::{CardRegistry, Layout};

/// (id, name, mana cost, gift, fingerprint)
const CARDS: &[(&str, &str, &str, GiftKind, &str)] = &[
    (
        "blooming_blast",
        "Blooming Blast",
        "{1}{R}",
        GiftKind::Treasure,
        "63db7bfba25285acf87e3dc0090648f73a7def04d3344abfc2f4fb3a24c1e4c9",
    ),
    (
        "crumb_and_get_it",
        "Crumb and Get It",
        "{W}",
        GiftKind::Food,
        "28bd0da79bfe081d74238f722dbd2e05bb6912f1e9997f316afe7b3ccad4a8ab",
    ),
    (
        "into_the_flood_maw",
        "Into the Flood Maw",
        "{U}",
        GiftKind::TappedFish,
        "4b0cd29b42079d65eac82a07e07e58fc1b438eadc87e9bf84b9464f8991894d0",
    ),
    (
        "nocturnal_hunger",
        "Nocturnal Hunger",
        "{2}{B}",
        GiftKind::Food,
        "f8f16848af2a4f98aace5ce7995c8c6b05ecbb339cb5036515e86b49c49307d4",
    ),
    (
        "scrapshooter",
        "Scrapshooter",
        "{1}{G}{G}",
        GiftKind::Card,
        "5065252efd033c6d558edbb2d3cc1e5052fecb17f8bd0909a827642bd109ea60",
    ),
];

#[test]
fn issue_324_gift_cards_share_one_optional_promise_and_one_linked_gift() {
    let registry = tricerules_cards::registry::global();
    for &(id, name, mana, gift, _) in CARDS {
        let definition = registry.get(id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(registry.id_for_name(name), Some(id), "{id}");
        let face = definition.primary_face();
        assert_eq!(face.face_id.as_str(), id, "{id} face id");
        assert_eq!(face.mana_cost.to_string(), mana, "{id} mana cost");

        let [group] = face.cast_cost_groups.as_slice() else {
            panic!("{id} should have exactly the gift cost group");
        };
        assert_eq!(group.group_id.as_str(), "gift", "{id}");
        assert_eq!(
            (group.min, group.max),
            (0, 1),
            "{id}: promised at most once"
        );
        let [CastCostOptionDef::Gift { option_id, .. }] = group.options.as_slice() else {
            panic!("{id} should announce one Gift option");
        };
        assert_eq!(option_id.as_str(), "gift", "{id}");

        if face.is_permanent() {
            let trigger = face
                .triggered_abilities
                .first()
                .unwrap_or_else(|| panic!("{id} should print the gift trigger first"));
            assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
            let Some(GameCondition::SelfCastCostPaid(condition)) = &trigger.intervening_if else {
                panic!("{id}: the gift trigger is gated on its own promise");
            };
            assert_eq!(
                (condition.group_id.as_str(), condition.option_id.as_str()),
                ("gift", "gift")
            );
            assert_eq!(trigger.effect, [SpellEffectKind::GiveGift { gift }], "{id}");
        } else {
            assert_eq!(
                face.spell_effect.first(),
                Some(&SpellEffectKind::GiveGift { gift }),
                "{id}: CR 702.174j puts the gift first"
            );
        }
    }
}

const GROUP: &str = r#"cast_cost_groups: [(group_id: "gift", presentation: OracleLines([1]),
    options: [Gift(option_id: "gift", presentation: OracleLines([1]))])],"#;

fn instant(groups: &str, effects: &str) -> String {
    format!(
        r#"(id: "gift_fixture", name: "Gift Fixture", face_id: "gift_fixture",
            mana_cost: "{{U}}", types: ["Instant"], {groups} spell_effect: [{effects}])"#
    )
}

fn creature(groups: &str, trigger: &str, condition: &str, effects: &str) -> String {
    format!(
        r#"(id: "gift_fixture", name: "Gift Fixture", face_id: "gift_fixture",
            mana_cost: "{{1}}", types: ["Creature", "Bear"], power: 1, toughness: 1, {groups}
            triggered_abilities: [(ability_id: "gift", presentation: OracleLines([1]),
                trigger: {trigger}, intervening_if: {condition}, effect: [{effects}])])"#
    )
}

const PAID: &str = r#"Some(SelfCastCostPaid((group_id: "gift", option_id: "gift")))"#;

fn registers(source: &str) {
    CardRegistry::from_chunks_and_tokens(&[source], &[])
        .unwrap_or_else(|error| panic!("fixture must register: {error}\n{source}"));
}

fn rejected(source: &str) -> String {
    match CardRegistry::from_chunks_and_tokens(&[source], &[]) {
        Ok(_) => panic!("fixture must be rejected:\n{source}"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn issue_324_registry_admits_the_two_linked_shapes_and_rejects_every_other_gift() {
    registers(&instant(GROUP, "GiveGift(gift: Card), Draw(count: 1)"));
    registers(&creature(
        GROUP,
        "WhenSelfEntersBattlefield",
        PAID,
        "GiveGift(gift: ExtraTurn)",
    ));

    for (case, source, expected) in [
        (
            "a mandatory gift",
            instant(
                &GROUP.replace("group_id: \"gift\",", "group_id: \"gift\", min: 1,"),
                "GiveGift(gift: Card)",
            ),
            "Gift must be one optional cast-cost option",
        ),
        (
            "a gift sharing its group",
            instant(
                &GROUP.replace(
                    "OracleLines([1]))]",
                    "OracleLines([1])), PayLife(option_id: \"life\", amount: 1)]",
                ),
                "GiveGift(gift: Card)",
            ),
            "Gift must be one optional cast-cost option",
        ),
        (
            "a gift spell that gives nothing",
            instant(GROUP, "Draw(count: 1)"),
            "first spell effect",
        ),
        (
            "a gift after another effect",
            instant(GROUP, "Draw(count: 1), GiveGift(gift: Card)"),
            "first spell effect",
        ),
        (
            "a gift given twice",
            instant(GROUP, "GiveGift(gift: Card), GiveGift(gift: Card)"),
            "first spell effect",
        ),
        (
            "a gift with no promise",
            instant("", "GiveGift(gift: Card)"),
            "requires the face's own Gift cast-cost option",
        ),
        (
            "a permanent's gift from a non-entry trigger",
            creature(GROUP, "WhenSelfDies", "None", "GiveGift(gift: Card)"),
            "When this enters, if its gift cost was paid",
        ),
        (
            "a permanent's gift without its intervening if",
            creature(
                GROUP,
                "WhenSelfEntersBattlefield",
                "None",
                "GiveGift(gift: Card)",
            ),
            "When this enters, if its gift cost was paid",
        ),
        (
            "a permanent's gift trigger that does more",
            creature(
                GROUP,
                "WhenSelfEntersBattlefield",
                PAID,
                "GiveGift(gift: Card), Draw(count: 1)",
            ),
            "When this enters, if its gift cost was paid",
        ),
    ] {
        let error = rejected(&source);
        assert!(error.contains(expected), "{case}: {error}");
    }
}

#[test]
fn issue_324_gift_tokens_are_registered() {
    let registry = tricerules_cards::registry::global();
    for gift in [
        GiftKind::Food,
        GiftKind::Treasure,
        GiftKind::TappedFish,
        GiftKind::Octopus,
    ] {
        let token = gift.token_id().expect("a token gift");
        let definition = registry
            .get(token)
            .unwrap_or_else(|| panic!("{gift:?} token {token} is registered"));
        if gift == GiftKind::Octopus {
            let face = definition.primary_face();
            assert_eq!((face.power, face.toughness), (Some(8), Some(8)));
            assert_eq!(face.types, ["Creature", "Octopus"]);
        }
    }
    assert_eq!(GiftKind::Card.token_id(), None);
    assert_eq!(GiftKind::ExtraTurn.token_id(), None);
}

#[test]
fn issue_324_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for &(id, name, _, _, expected) in CARDS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[1], name);
        assert_eq!(fields[2], id);
        assert_eq!(fields[4], expected, "fingerprint drift for {id}");
    }
}
