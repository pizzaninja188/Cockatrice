//! Issue #566: one linked as-enters choice of any quality, read through the shared filters. These
//! are the registry's checks on the link and the reviewed mappings of the two proof cards.
use tricerules_cards::CardRegistry;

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
    // Only a spell's mana value is odd or even, and a printed parity leaves nothing to choose.
    let parity = choice("a", "ManaValueParity");
    let cast = |filter: &str| {
        let filter = format!("WheneverPlayerCastsSpell(filter: ({filter}{LINK}))");
        trigger("cast", &filter)
    };
    load(std::slice::from_ref(&parity), &[cast("")]).expect("a spell of the chosen parity");
    let unreadable = "cannot read a chosen ManaValueParity";
    reject(&[parity.clone(), anthem("one", LINK)], &[], unreadable);
    reject(
        &[parity],
        &[cast("mana_value_parity: Some(Odd), ")],
        unreadable,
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
