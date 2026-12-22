//! Issue #566: one linked as-enters choice of any quality, read through the shared filters. These
//! are the registry's checks on the link and the reviewed mappings of the two proof cards.
use tricerules_cards::primitives::{
    CastTriggerPlayer, LinkedChoiceQuality, SpellEffectKind, StaticAbilityDef, TriggerCondition,
};
use tricerules_cards::{AbilityCost, CardFace, CardRegistry};

fn face(id: &str) -> &'static CardFace {
    tricerules_cards::registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id} is implemented"))
        .primary_face()
}

#[test]
fn issue_566_patchwork_banner_is_an_ordinary_anthem_of_the_chosen_type() {
    let face = face("patchwork_banner");
    assert_eq!(face.name, "Patchwork Banner");
    assert_eq!(face.mana_cost.to_string(), "{3}");
    assert_eq!(face.types, ["Artifact"]);
    let [choice, anthem] = face.static_abilities.as_slice() else {
        panic!("two static abilities");
    };
    let StaticAbilityDef::AsEntersChoose {
        quality: LinkedChoiceQuality::CreatureType,
        link_id,
    } = &choice.definition
    else {
        panic!("a creature type choice");
    };
    assert!(matches!(&anthem.definition, StaticAbilityDef::AnthemPt {
        filter, condition: None, delta_power: 1, delta_toughness: 1 }
            if filter.matching.source_chosen_quality.as_ref() == Some(link_id)));
    let [mana] = face.activated_abilities.as_slice() else {
        panic!("one mana ability");
    };
    assert!(mana.is_mana_ability());
    assert_eq!(mana.costs, [AbilityCost::Tap]);
    assert_eq!(mana.mana_options().unwrap().len(), 5);
}

#[test]
fn issue_566_diamond_mare_is_an_ordinary_cast_trigger_of_the_chosen_color() {
    let face = face("diamond_mare");
    assert_eq!(face.name, "Diamond Mare");
    assert_eq!(face.mana_cost.to_string(), "{2}");
    assert_eq!(face.types, ["Artifact", "Creature", "Horse"]);
    assert_eq!((face.power, face.toughness), (Some(1), Some(3)));
    let [choice] = face.static_abilities.as_slice() else {
        panic!("one static ability");
    };
    let StaticAbilityDef::AsEntersChoose {
        quality: LinkedChoiceQuality::Color,
        link_id,
    } = &choice.definition
    else {
        panic!("a color choice");
    };
    let [trigger] = face.triggered_abilities.as_slice() else {
        panic!("one triggered ability");
    };
    assert!(matches!(&trigger.trigger,
        TriggerCondition::WheneverPlayerCastsSpell {
            caster: CastTriggerPlayer::Controller, filter, ordinal: None, ..
        } if filter.source_chosen_quality.as_ref() == Some(link_id)));
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::GainLife { .. }]
    ));
    assert!(!trigger.may);
}

fn choice(id: &str, quality: &str) -> String {
    format!(
        r#"(ability_id: "choice_{id}", presentation: Fallback,
            definition: AsEntersChoose(quality: {quality}, link_id: "{id}"))"#
    )
}

fn anthem(id: &str, matching: &str) -> String {
    format!(
        r#"(ability_id: "{id}", presentation: Fallback,
            definition: AnthemPt(filter: (matching: (kind: Creature, {matching})),
            delta_power: 1, delta_toughness: 1))"#
    )
}

fn trigger(id: &str, condition: &str) -> String {
    format!(
        r#"(ability_id: "{id}", presentation: Fallback, trigger: {condition},
            effect: [GainLife(amount: 1)])"#
    )
}

fn load(statics: &[String], triggers: &[String]) -> Result<(), String> {
    let card = format!(
        r#"(id: "test_rock", name: "Test Rock", face_id: "test_rock", mana_cost: "{{1}}",
            types: ["Artifact"], static_abilities: [{}], triggered_abilities: [{}])"#,
        statics.join(","),
        triggers.join(",")
    );
    CardRegistry::from_chunks_and_tokens(&[&card], &[])
        .map(drop)
        .map_err(|error| error.to_string())
}

const LINK: &str = r#"source_chosen_quality: Some("a")"#;

#[test]
fn issue_566_one_choice_accepts_several_readers() {
    let cast = trigger(
        "cast",
        &format!("WheneverPlayerCastsSpell(filter: ({LINK}))"),
    );
    let enters = trigger(
        "enters",
        &format!("WheneverPermanentEntersBattlefield(filter: ({LINK}))"),
    );
    load(
        &[
            choice("a", "CreatureType"),
            anthem("one", LINK),
            anthem("two", &format!("is_color: Some(Red), {LINK}")),
        ],
        &[cast.clone(), enters],
    )
    .expect("four readers of one creature type");
    load(&[choice("a", "Color"), anthem("one", LINK)], &[cast]).expect("two readers of one color");
    load(
        &[
            choice("a", "Color"),
            choice("b", "CreatureType"),
            anthem("one", LINK),
            anthem("two", &LINK.replace("\"a\"", "\"b\"")),
        ],
        &[],
    )
    .expect("two separate pairs");
}

#[test]
fn issue_566_unmatched_or_unreadable_links_are_rejected() {
    let reject = |statics: &[String], triggers: &[String], reason: &str| {
        let error = load(statics, triggers).expect_err(reason);
        assert!(error.contains(reason), "{reason}: {error}");
    };
    let other = LINK.replace("\"a\"", "\"b\"");
    let color = choice("a", "Color");
    reject(&[anthem("one", LINK)], &[], "no matching printed choice");
    reject(
        &[color.clone(), anthem("one", LINK), anthem("two", &other)],
        &[],
        "no matching printed choice",
    );
    reject(std::slice::from_ref(&color), &[], "has no reader");
    reject(
        &[
            color.clone(),
            color.replace("choice_a", "again"),
            anthem("one", LINK),
        ],
        &[],
        "made more than once",
    );
    // Each reader accepts only the qualities it has a meaning for.
    let enters = trigger(
        "enters",
        &format!("WheneverPermanentEntersBattlefield(filter: ({LINK}))"),
    );
    let upkeep = trigger("upkeep", "AtBeginningOfChosenPlayerUpkeep(link_id: \"a\")");
    reject(
        std::slice::from_ref(&color),
        &[enters],
        "cannot read a chosen Color",
    );
    reject(
        std::slice::from_ref(&color),
        &[upkeep],
        "cannot read a chosen Color",
    );
    reject(
        &[choice("a", "Opponent"), anthem("one", LINK)],
        &[],
        "cannot read a chosen Opponent",
    );
    reject(
        &[
            color.clone(),
            anthem("one", &format!("is_color: Some(Red), {LINK}")),
        ],
        &[],
        "cannot read a chosen Color",
    );
}

/// Nothing binds the link in these places, so they would silently match nothing.
#[test]
fn issue_566_unbound_readers_are_rejected() {
    let reader = anthem("one", LINK);
    let cast = trigger(
        "cast",
        &format!("WheneverPlayerCastsSpell(filter: ({LINK}))"),
    );
    for (statics, reason) in [
        (
            format!(
                r#"(ability_id: "grant", presentation: Fallback, definition:
                    GrantTriggeredAbilityToPermanents(filter: (kind: AnyPermanent),
                    triggered_abilities: [{cast}]))"#
            ),
            "printed directly",
        ),
        (
            format!(
                r#"(ability_id: "grant_cascade", presentation: Fallback, definition:
                    GrantSpellKeyword(filter: ({LINK}), keyword: Cascade))"#
            ),
            "printed cast trigger",
        ),
        (
            format!(
                r#"(ability_id: "tax", presentation: Fallback, definition:
                    CreatureScopeCombatRestriction(filter: (matching: (kind: Creature, {LINK})),
                    restriction: (cant_block: true)))"#
            ),
            "printed anthem",
        ),
    ] {
        let error =
            load(&[choice("a", "CreatureType"), reader.clone(), statics], &[]).expect_err(reason);
        assert!(error.contains(reason), "{reason}: {error}");
    }
    let leaves = trigger(
        "leaves",
        &format!("WheneverPermanentLeavesBattlefield(filter: ({LINK}))"),
    );
    let error = load(&[choice("a", "CreatureType"), reader], &[leaves]).unwrap_err();
    assert!(error.contains("printed enters trigger"), "{error}");
}

#[test]
fn issue_566_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name) in [
        ("patchwork_banner", "Patchwork Banner"),
        ("diamond_mare", "Diamond Mare"),
    ] {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!((fields.len(), fields[1], fields[2]), (5, name, id));
        assert_eq!(fields[4].len(), 64, "{id}");
    }
}
