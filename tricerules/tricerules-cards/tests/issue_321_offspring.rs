//! Issue #321: Offspring (CR 702.175) as an optional announced mana cost
//! (`ManaCostChoiceKind::Offspring`) whose payment the permanent's linked entry trigger reads
//! through `GameCondition::SelfCastCostPaid`, and the eleven complete cards it unlocks.
//! Each fingerprint is SHA-256 of the exact pinned normalized Oracle text.

use tricerules_cards::primitives::{
    CastCostOptionDef, GameCondition, ManaCostChoiceKind, SpellEffectKind, TokenCopySource,
    TriggerCondition,
};
use tricerules_cards::{CardRegistry, Layout};

/// (id, name, mana cost, offspring cost, fingerprint)
const CARDS: &[(&str, &str, &str, &str, &str)] = &[
    (
        "coruscation_mage",
        "Coruscation Mage",
        "{1}{R}",
        "{2}",
        "eb141e6c631cdf18d0dfedf3750a849d0aad82859419d4ce1dcc62cf97a1b444",
    ),
    (
        "finch_formation",
        "Finch Formation",
        "{2}{U}",
        "{3}",
        "d55a4acabc114b13794c193be015598f96ede87ca9e2e660e1e1b7d0fa6d9a5c",
    ),
    (
        "intrepid_rabbit",
        "Intrepid Rabbit",
        "{2}{W}",
        "{1}",
        "7bf71124b7e2baa15c545e9c161e683c3afa3e6c46868d3716f76713da040aae",
    ),
    (
        "iridescent_vinelasher",
        "Iridescent Vinelasher",
        "{B}",
        "{2}",
        "79da0b348b05ce9a42a3aaa017d8db7db6687f56083fac00317cd18b928ed959",
    ),
    (
        "manifold_mouse",
        "Manifold Mouse",
        "{1}{R}",
        "{2}",
        "228603018bf1a6771a7a39a95a4de19bddc32fd889cdd28adfa40598f9975691",
    ),
    (
        "rust-shield_rampager",
        "Rust-Shield Rampager",
        "{3}{G}",
        "{2}",
        "25157b7ad5e63926defa915841fa555f30d3f9bd7ce02e355e8ed4e2f99cf1b3",
    ),
    (
        "splash_lasher",
        "Splash Lasher",
        "{3}{U}",
        "{1}{U}",
        "41f5d671998ae2bf1751efbbc56fcb9119f6b99b15bd0829c50128b7fc70fb2d",
    ),
    (
        "starscape_cleric",
        "Starscape Cleric",
        "{1}{B}",
        "{2}{B}",
        "ec2ff721d62e3a539283ffc00fd491d21670095c89e8aabc077fc9adb5f20914",
    ),
    (
        "steampath_charger",
        "Steampath Charger",
        "{1}{R}",
        "{2}",
        "17b56eb7b0d4ba3a2e07ed69fc58cacf55c228e608fe9bf0c6bda9d81f6b94ac",
    ),
    (
        "tender_wildguide",
        "Tender Wildguide",
        "{1}{G}",
        "{2}",
        "2bfb199fe3c23ec6996ac1d7b5b070f7a87426e620825c2a3c3787506e7186bf",
    ),
    (
        "thundertrap_trainer",
        "Thundertrap Trainer",
        "{1}{U}",
        "{4}",
        "159fad54e032f0254a65c189e002a136d508663e7fc8a8621b16cb5670290b7c",
    ),
];

#[test]
fn issue_321_offspring_cards_share_one_optional_cost_and_linked_entry_copy() {
    let registry = tricerules_cards::registry::global();
    for &(id, name, mana, offspring, _) in CARDS {
        let definition = registry.get(id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(registry.id_for_name(name), Some(id), "{id}");
        let face = definition.primary_face();
        assert_eq!(face.face_id.as_str(), id.replace('-', "_"), "{id} face id");
        assert_eq!(face.mana_cost.to_string(), mana, "{id} mana cost");
        assert_eq!(face.types.first().map(String::as_str), Some("Creature"));

        let [group] = face.cast_cost_groups.as_slice() else {
            panic!("{id} should have exactly the offspring cost group");
        };
        assert_eq!(group.group_id.as_str(), "offspring", "{id}");
        assert_eq!((group.min, group.max), (0, 1), "{id}: paid at most once");
        let [CastCostOptionDef::Mana {
            option_id,
            kind: ManaCostChoiceKind::Offspring,
            cost,
            ..
        }] = group.options.as_slice()
        else {
            panic!("{id} should announce one Offspring mana option");
        };
        assert_eq!(option_id.as_str(), "offspring", "{id}");
        assert_eq!(cost.to_string(), offspring, "{id} offspring cost");
        assert_eq!(
            group.options[0].fallback_label(),
            format!("Offspring {offspring}"),
            "{id}"
        );

        let trigger = face
            .triggered_abilities
            .first()
            .unwrap_or_else(|| panic!("{id} should print offspring's trigger first"));
        assert_eq!(trigger.ability_id.as_str(), "offspring", "{id}");
        assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
        let Some(GameCondition::SelfCastCostPaid(condition)) = &trigger.intervening_if else {
            panic!("{id}: the copy is gated on its own offspring payment");
        };
        assert_eq!(
            (
                condition.group_id.as_str(),
                condition.option_id.as_str(),
                condition.expected_selected
            ),
            ("offspring", "offspring", true),
            "{id}"
        );
        let [SpellEffectKind::CreateTokenCopies {
            source: TokenCopySource::Source,
            copy_exception: Some(exception),
            ..
        }] = trigger.effect.as_slice()
        else {
            panic!("{id}: offspring copies its own source");
        };
        assert_eq!(
            (exception.power, exception.toughness),
            (Some(1), Some(1)),
            "{id}: except it's 1/1 (CR 707.9b)"
        );
        assert_eq!(exception.colors, None, "{id}: copied colors are kept");
        assert!(exception.added_card_types.is_empty() && exception.added_keywords.is_empty());
        assert!(!exception.remove_legendary && exception.creature_subtypes.is_none());
    }
}

fn fixture(groups: &str, trigger: &str, condition: &str) -> String {
    format!(
        r#"(id: "offspring_fixture", name: "Offspring Fixture", face_id: "offspring_fixture",
            mana_cost: "{{1}}", types: ["Creature", "Bear"], power: 1, toughness: 1,
            cast_cost_groups: [{groups}],
            triggered_abilities: [(ability_id: "offspring", presentation: OracleLines([1]),
                trigger: {trigger}, intervening_if: Some({condition}),
                effect: [CreateTokenCopies(count: 1, source: Source,
                    copy_exception: Some((power: 1, toughness: 1)))])])"#
    )
}

const GROUP: &str = r#"(group_id: "offspring", presentation: OracleLines([1]),
    options: [Mana(option_id: "offspring", kind: Offspring, cost: "{2}")])"#;
const PAID: &str = r#"SelfCastCostPaid((group_id: "offspring", option_id: "offspring"))"#;

fn rejected(source: &str) -> String {
    match CardRegistry::from_chunks_and_tokens(&[source], &[]) {
        Ok(_) => panic!("fixture must be rejected:\n{source}"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn issue_321_registry_admits_the_linked_shape_and_rejects_unlinked_or_repeatable_offspring() {
    CardRegistry::from_chunks_and_tokens(
        &[&fixture(GROUP, "WhenSelfEntersBattlefield", PAID)],
        &[],
    )
    .expect("the linked offspring shape registers");

    for (case, source, expected) in [
        (
            "mandatory offspring",
            fixture(
                &GROUP.replace(
                    "group_id: \"offspring\",",
                    "group_id: \"offspring\", min: 1,",
                ),
                "WhenSelfEntersBattlefield",
                PAID,
            ),
            "Offspring must be one optional cast-cost option",
        ),
        (
            "offspring sharing a group",
            fixture(
                &GROUP.replace(
                    "cost: \"{2}\")]",
                    "cost: \"{2}\"), Mana(option_id: \"kick\", kind: Kicker, cost: \"{1}\")]",
                ),
                "WhenSelfEntersBattlefield",
                PAID,
            ),
            "Offspring must be one optional cast-cost option",
        ),
        (
            "unknown linked group",
            fixture(
                GROUP,
                "WhenSelfEntersBattlefield",
                &PAID.replace("group_id: \"offspring\"", "group_id: \"kicker\""),
            ),
            "unknown group",
        ),
        (
            "unknown linked option",
            fixture(
                GROUP,
                "WhenSelfEntersBattlefield",
                &PAID.replace("option_id: \"offspring\"", "option_id: \"kick\""),
            ),
            "unknown option",
        ),
        (
            "a non-entry trigger",
            fixture(GROUP, "WhenSelfDies", PAID),
            "self-entry spell conditions require WhenSelfEntersBattlefield",
        ),
    ] {
        let error = rejected(&source);
        assert!(error.contains(expected), "{case}: {error}");
    }
}

#[test]
fn issue_321_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for &(id, name, _, _, expected) in CARDS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[1], name);
        assert_eq!(fields[2], id.replace('-', "_"));
        assert_eq!(fields[4], expected, "fingerprint drift for {id}");
    }
}
