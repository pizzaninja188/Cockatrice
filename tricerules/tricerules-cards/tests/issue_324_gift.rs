//! Issue #324: Gift (CR 702.174) as one optional "choose an opponent" cast-cost option
//! (`CastCostOptionDef::Gift`) whose chosen player a `GiveGift` instruction rewards, and the five
//! complete cards it unlocks. Each fingerprint is SHA-256 of the exact pinned normalized Oracle
//! text.

use tricerules_cards::primitives::GiftKind;
use tricerules_cards::CardRegistry;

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

fn program(steps: &str) -> String {
    format!(
        r#"(id: "gift_fixture", name: "Gift Fixture", face_id: "gift_fixture",
            mana_cost: "{{U}}", types: ["Instant"], {GROUP}
            spell_program: Some((body: (steps: [{steps}]))))"#
    )
}

fn equipment(removal: &str) -> String {
    format!(
        r#"(id: "gift_fixture", name: "Gift Fixture", face_id: "gift_fixture",
            mana_cost: "{{1}}", types: ["Artifact", "Equipment"],
            static_abilities: [(ability_id: "bonus", presentation: OracleLines([1]),
                definition: AttachedModifier({removal}))])"#
    )
}

/// Shapes the rest of the cohort added. A shape the engine would resolve wrongly must not load.
#[test]
fn issue_324_registry_rejects_unsupported_uses_of_the_cohort_primitives() {
    const GIFT: &str = r#"(id: "gift", kind: Perform(GiveGift(gift: Card)))"#;
    const DRAW: &str = r#"(id: "draw", kind: Perform(Draw(count: 1)))"#;
    registers(&program(&format!("{GIFT}, {DRAW}")));
    registers(&equipment("remove_keywords: [Flying]"));

    let heist = |action: &str, chooser: &str, group: &str| {
        instant(
            GROUP,
            &format!(
                r#"GiveGift(gift: Card), ChooseHandCards(action: {action}, count: 1,
                    target: (kind: OpponentPlayer), chooser: {chooser}, visibility: PublicReveal,
                    cast_permission: Some((mana: AnyType,
                        cast_cost: Some((group_id: "{group}", option_id: "gift")))))"#
            ),
        )
    };
    let sweep = |fields: &str| {
        instant(
            GROUP,
            &format!("GiveGift(gift: Card), DamageAll(amount: 2, {fields})"),
        )
    };
    for (case, source, expected) in [
        (
            "a gift after another program step",
            program(&format!("{DRAW}, {GIFT}")),
            "first",
        ),
        (
            "permission to cast a discarded card",
            heist("Discard", "Controller", "gift"),
            "cast_permission requires a chosen, exiled card",
        ),
        (
            "permission linked to an undeclared cost",
            heist("Exile", "Controller", "kicker"),
            "references an unknown group",
        ),
        (
            "an added target that is dealt nothing",
            sweep("and_target: Some((amount: 0, target: (kind: AnyTarget)))"),
            "must be positive",
        ),
        (
            "a keyword both removed and granted",
            equipment("remove_keywords: [Flying], keywords: [Flying]"),
            "must be distinct, not also granted",
        ),
        (
            "a keyword removed along with every ability",
            equipment("remove_keywords: [Flying], remove_all_abilities: true"),
            "not combined with remove_all_abilities",
        ),
        (
            "the greatest power among some other permanents",
            instant(
                GROUP,
                "GiveGift(gift: Card), TargetPlayerSacrifices(target: (kind: OpponentPlayer),
                    filter: (kind: AnyPermanent), restriction: GreatestPower)",
            ),
            "GreatestPower",
        ),
    ] {
        let error = rejected(&source);
        assert!(error.contains(expected), "{case}: {error}");
    }
}
