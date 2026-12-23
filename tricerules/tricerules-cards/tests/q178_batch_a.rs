//! Registry conformance for the queue-v178 cohorts.
//!
//! * `q178-01-destroy-prevent-regeneration`: Befoul, Dark Banishing, Fissure, Purge, Putrefy,
//!   Terror.
//! * `q178-02-dies-token-creatures`: Tukatongue Thallid, Deathbloom Thallid, Doomed Traveler,
//!   Doomed Dissenter, Discordant Piper, Garrison Cat, Hunted Witness.
//! * `q178-03-etb-minus-counters`: Cultbrand Cinder, Pith Driller, Skinrender.
//!
//! Expected values are printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
#![allow(unused_imports)]
use tricerules_cards::primitives::{
    Amount, Color, CounterKind, EffectSubject, ObjectFilter, PermanentTypeFilter, PlayerRecipient,
    SpellEffectKind, TargetKind, TriggerCondition,
};
use tricerules_cards::{registry, AbilityPresentation, CardDefinition, CardFace, Layout, ManaCost};

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
}

const DIES_TOKEN_IDS: &[&str] = &[
    "tukatongue_thallid",
    "deathbloom_thallid",
    "doomed_traveler",
    "doomed_dissenter",
    "discordant_piper",
    "garrison_cat",
    "hunted_witness",
];

fn expected_token(id: &str) -> &'static str {
    match id {
        "tukatongue_thallid" | "deathbloom_thallid" => "saproling_g_1_1",
        "doomed_traveler" => "spirit_w_1_1_flying",
        "doomed_dissenter" => "zombie_b_2_2",
        "discordant_piper" => "goat_w_0_1",
        "garrison_cat" => "human_soldier_w_1_1",
        "hunted_witness" => "soldier_w_1_1_lifelink",
        other => panic!("{other}: no expected token"),
    }
}

#[test]
fn q178_dies_token_creatures_match_printed_shapes() {
    for id in DIES_TOKEN_IDS {
        let f = face(id);
        assert!(f.spell_effect.is_empty(), "{id}: no spell effect");
        assert!(f.targeting.is_none(), "{id}: no spell targeting");
        assert_eq!(f.triggered_abilities.len(), 1, "{id}: one trigger");
        let trigger = &f.triggered_abilities[0];
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![1]),
            "{id}: printed line 1"
        );
        assert!(
            matches!(trigger.trigger, TriggerCondition::WhenSelfDies),
            "{id}: WhenSelfDies trigger"
        );
        assert!(trigger.targeting.is_none(), "{id}: untargeted trigger");
        assert!(
            matches!(
                trigger.effect.as_slice(),
                [SpellEffectKind::CreateTokens {
                    token,
                    count: Amount::Fixed(1),
                    who: PlayerRecipient::Controller,
                    tapped: false,
                    sacrifice_timing: None, power_toughness: None }] if token == expected_token(id)
            ),
            "{id}: creates one printed token under its controller"
        );
        assert!(!trigger.may, "{id}: mandatory trigger");
        assert!(trigger.intervening_if.is_none(), "{id}: no intervening if");
    }
}
