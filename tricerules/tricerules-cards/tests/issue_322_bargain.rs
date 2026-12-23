use tricerules_cards::primitives::{
    CastCostOptionDef, GameCondition, ObjectCastCostKind, SpellEffectKind,
};
use tricerules_cards::CardRegistry;

#[test]
fn bargain_self_entry_condition_deserializes_as_typed_rules_data() {
    let source =
        r#"SelfCastCostPaid((group_id:"bargain",option_id:"bargain",expected_selected:true))"#;
    let condition: GameCondition = ron::from_str(source)
        .expect("self-entry bargain conditions should be authorable in card RON");
    assert_eq!(ron::to_string(&condition).unwrap(), source);
}

#[test]
fn bargain_is_a_typed_object_paid_cast_cost_kind() {
    let kind: ObjectCastCostKind =
        ron::from_str("Bargain").expect("cast-cost receipts should preserve the Bargain identity");
    assert_eq!(ron::to_string(&kind).unwrap(), "Bargain");
}

#[test]
fn the_four_complete_bargain_cards_register_with_optional_receipts_and_shared_targets() {
    let registry = CardRegistry::from_chunks_and_tokens(
        &[
            include_str!("../data/archons_glory.ron"),
            include_str!("../data/candy_grapple.ron"),
            include_str!("../data/kellans_lightblades.ron"),
            include_str!("../data/troublemaker_ouphe.ron"),
        ],
        &[],
    )
    .expect("the reviewed Bargain card definitions should register");

    for id in [
        "archons_glory",
        "candy_grapple",
        "kellans_lightblades",
        "troublemaker_ouphe",
    ] {
        let face = registry.get(id).unwrap().primary_face();
        let [group] = face.cast_cost_groups.as_slice() else {
            panic!("{id} should have one Bargain option group");
        };
        assert_eq!((group.min, group.max), (0, 1), "{id}");
        let [CastCostOptionDef::SacrificePermanent {
            kind: ObjectCastCostKind::Bargain,
            filter,
            ..
        }] = group.options.as_slice()
        else {
            panic!("{id} should use the Bargain sacrifice filter");
        };
        assert_eq!(filter.any_of.as_ref().unwrap().len(), 2, "{id}");
        if id == "troublemaker_ouphe" {
            assert!(face.triggered_abilities.iter().any(|ability| {
                matches!(
                    &ability.intervening_if,
                    Some(GameCondition::SelfCastCostPaid(condition))
                        if condition.group_id.as_str() == "bargain"
                            && condition.option_id.as_str() == "bargain"
                            && condition.expected_selected
                )
            }));
        } else {
            assert!(
                face.spell_effect
                    .iter()
                    .any(|effect| matches!(effect, SpellEffectKind::ConditionalCastCost { .. })),
                "{id} should resolve a Bargain-linked effect"
            );
        }
    }
}

#[test]
fn bargain_rejects_nonmatching_sacrifice_filters() {
    let malformed = include_str!("../data/archons_glory.ron").replace(
        "permanent_types: [Artifact, Enchantment]",
        "permanent_types: [Creature]",
    );
    assert_ne!(
        malformed,
        include_str!("../data/archons_glory.ron"),
        "the negative fixture must change the Bargain filter"
    );
    assert!(CardRegistry::from_chunks_and_tokens(&[malformed.as_str()], &[]).is_err());
}

#[test]
fn bargain_links_and_paired_instructions_are_checked_at_load() {
    let glutton = include_str!("../data/hamlet_glutton.ron");
    let brave = include_str!("../data/brave_the_wilds.ron");
    let seconds = include_str!("../data/back_for_seconds.ron");
    let beseech = include_str!("../data/beseech_the_mirror.ron");
    for card in [glutton, brave, seconds, beseech] {
        CardRegistry::from_chunks_and_tokens(&[card], &[]).expect("the printed card loads");
    }
    let unknown_option = |card: &str| {
        // The group declares `option_id: "bargain",` on its own line; a link ends with `)`.
        card.replace(r#"option_id: "bargain")"#, r#"option_id: "missing")"#)
    };
    let cast_line = beseech.find("    CastExiledSearchCardOrPutInHand").unwrap();
    let cast_end = beseech[cast_line..].find("    ),\n").unwrap() + cast_line + "    ),\n".len();
    let malformed = [
        unknown_option(glutton),
        unknown_option(brave),
        unknown_option(seconds),
        unknown_option(beseech),
        format!("{}{}", &beseech[..cast_line], &beseech[cast_end..]),
        beseech.replace("ExileFaceDown", "Hand"),
        seconds.replace("destination: Hand", "destination: Exile"),
    ];
    let printed = [glutton, brave, seconds, beseech, beseech, beseech, seconds];
    for (malformed, printed) in malformed.iter().zip(printed) {
        assert_ne!(malformed, printed, "the fixture must change the card");
        assert!(
            CardRegistry::from_chunks_and_tokens(&[malformed.as_str()], &[]).is_err(),
            "{malformed}"
        );
    }
}
