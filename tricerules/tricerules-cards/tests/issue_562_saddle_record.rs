//! Issue #562: the turn record of creatures that saddled a Mount or crewed a Vehicle (CR
//! 702.171c, 702.122b-c), "becomes saddled" triggers (CR 702.171b), "saddles a Mount or crews a
//! Vehicle" triggers on the paying creature, and Kolodin, Triumph Caster.

use tricerules_cards::{ActivatedKeyword, CardRegistry};

const SADDLE_OR_CREW: [ActivatedKeyword; 2] = [ActivatedKeyword::Saddle, ActivatedKeyword::Crew];

/// Every Saddle and Crew ability must carry its keyword marker: the payer record (CR 702.171c,
/// 702.122b-c) is written only for marked abilities, so an unmarked expanded form would silently
/// never record its saddlers or crew.
#[test]
fn issue_562_every_saddle_and_crew_ability_is_marked() {
    let mut marked = 0;
    for definition in tricerules_cards::registry::global().definitions() {
        for face in definition.faces_iter() {
            for ability in &face.activated_abilities {
                for keyword in SADDLE_OR_CREW {
                    if keyword.matches_expanded_form(ability) {
                        assert_eq!(
                            ability.keyword,
                            Some(keyword),
                            "{} {} is an unmarked {}",
                            definition.id,
                            ability.ability_id.as_str(),
                            keyword.label()
                        );
                        marked += 1;
                    }
                }
            }
        }
    }
    assert!(marked >= 49, "found {marked} Saddle and Crew abilities");
}

const SADDLE_ABILITY: &str = r#"(ability_id: "saddle", keyword: Some(Saddle), presentation: Fallback, costs: [TapPermanents(constraint: AggregateMinimum(minimum: 1, contribution: CurrentPower), filter: (kind: Creature, controller: You), exclude_source: true)], effect: [BecomeSaddled(subject: Source)], timing: SorcerySpeed)"#;

fn mount(activated: &str, triggered: &str) -> String {
    format!(
        r#"(id: "keyword_fixture", name: "Keyword fixture", face_id: "keyword_fixture", types: ["Creature", "Mount"], power: 1, toughness: 1, activated_abilities: [{activated}], triggered_abilities: [{triggered}])"#
    )
}

fn reject(raw: &str, reason: &str) {
    let error = CardRegistry::from_chunks_and_tokens(&[raw], &[])
        .unwrap_err()
        .to_string();
    assert!(error.contains(reason), "{error}");
}

#[test]
fn issue_562_keyword_markers_must_match_the_expanded_form() {
    CardRegistry::from_chunks_and_tokens(&[&mount(SADDLE_ABILITY, "")], &[])
        .expect("Saddle 1 registers");
    let reason = "keyword ability must be exactly one";
    reject(
        &mount(&SADDLE_ABILITY.replace("SorcerySpeed", "Normal"), ""),
        reason,
    );
    reject(
        &mount(&SADDLE_ABILITY.replace("Some(Saddle)", "Some(Crew)"), ""),
        reason,
    );
    reject(
        &mount(
            &SADDLE_ABILITY.replace("controller: You", "controller: Any"),
            "",
        ),
        reason,
    );
    reject(
        &mount(
            &SADDLE_ABILITY.replace("exclude_source: true", "exclude_source: false"),
            "",
        ),
        reason,
    );
}

#[test]
fn issue_562_payer_filters_need_a_source_identified_selection() {
    let mass = r#"(ability_id: "mass", presentation: Fallback, trigger: WheneverSelfAttacks(minimum_other_attackers: 0), effect: [DestroyAll(kind: (kind: Creature, tapped_for_source_keyword: Some(Saddle)))])"#;
    reject(&mount(SADDLE_ABILITY, mass), "tapped_for_source_keyword");

    let land_target = r#"(ability_id: "target", presentation: Fallback, trigger: WheneverSelfAttacks(minimum_other_attackers: 0), effect: [DamageTarget(amount: 1, target: (kind: AnyTarget, tapped_for_source_keyword: Some(Saddle)))], targeting: Some((groups: [(min: 1, max: 1, prompt: "Choose any target", effect_indices: [0])])))"#;
    reject(&mount(SADDLE_ABILITY, land_target), "keyword-payer filter");

    let repeated = r#"(ability_id: "pilot", presentation: Fallback, trigger: WheneverSelfTappedForKeywordCost(keywords: [Crew, Crew]), effect: [Draw(count: 1)])"#;
    reject(
        &mount(SADDLE_ABILITY, repeated),
        "WheneverSelfTappedForKeywordCost needs distinct keywords",
    );
}

const SADDLERS: &str = "(kind: Creature, tapped_for_source_keyword: Some(Saddle))";

/// An attack trigger whose Program is these steps.
fn attack_program(steps: &str) -> String {
    mount(
        SADDLE_ABILITY,
        &format!(
            r#"(ability_id: "attack", presentation: Fallback, trigger: WheneverSelfAttacks(minimum_other_attackers: 0), program: Some((body: (steps: [{steps}]))))"#
        ),
    )
}

fn accept(raw: &str) {
    if let Err(error) = CardRegistry::from_chunks_and_tokens(&[raw], &[]) {
        panic!("{error}\n{raw}");
    }
}

#[test]
fn issue_562_only_an_ability_can_choose_or_sacrifice_its_saddlers() {
    let choose = format!(
        r#"(id: "choose", bind: ["chosen"], kind: Perform(ChoosePermanents(filter: {SADDLERS}, min: 0, max: 1)))"#
    );
    let bounce = r#"(id: "bounce", input: "chosen", kind: Perform(ReturnToOwnersHand(subject: PreviousEffectObjects)))"#;
    accept(&attack_program(&format!("{choose}, {bounce}")));
    let spell = |steps: &str| {
        format!(
            r#"(id: "spell_fixture", name: "Spell fixture", face_id: "spell_fixture", types: ["Sorcery"], spell_program: Some((body: (steps: [{steps}]))))"#
        )
    };
    accept(&spell(&format!(
        "{}, {bounce}",
        choose.replace(SADDLERS, "(kind: Creature)")
    )));
    reject(
        &spell(&format!("{choose}, {bounce}")),
        "tapped_for_source_keyword",
    );

    let sacrifice = |players: &str, filter: &str| {
        format!(
            r#"(id: "sacrifice", kind: Perform(ChooseAndSacrifice(players: {players}, count: 1, filter: {filter}, optional: true)))"#
        )
    };
    accept(&attack_program(&sacrifice("Controller", SADDLERS)));
    let reason = "keyword payer requires an ability and its controller";
    reject(&attack_program(&sacrifice("EachPlayer", SADDLERS)), reason);
    reject(&spell(&sacrifice("Controller", SADDLERS)), reason);
    reject(
        &attack_program(&sacrifice(
            "Controller",
            &format!("(any_of: Some([{SADDLERS}, (kind: AnyPermanent)]))"),
        )),
        "tapped_for_source_keyword",
    );
}

#[test]
fn issue_562_end_of_combat_and_exile_cohort_programs_are_closed() {
    let blink = format!(
        r#"(id: "choose", bind: ["chosen"], kind: Perform(ChoosePermanents(filter: {SADDLERS}, min: 0, max: 1))), (id: "exile", bind: ["exiled"], input: "chosen", kind: Perform(ExilePermanents(subjects: [Source, PreviousEffectObjects]))), (id: "return", input: "exiled", kind: Perform(ReturnExiledCohort(controller: Owner)))"#
    );
    accept(&attack_program(&blink));
    let delayed = |trigger: &str| {
        attack_program(&format!(
            r#"(id: "later", kind: Perform(CreateDelayedTrigger(subject: None, ability: (ability_id: "later", presentation: Fallback, trigger: {trigger}, program: Some((body: (steps: [{blink}])))))))"#
        ))
    };
    accept(&delayed("AtEndOfCombat"));
    reject(
        &delayed("AtBeginningOfNextTurnUpkeep"),
        "operation whitelist",
    );

    // The condition only ever watches from a delayed trigger.
    reject(
        &mount(
            SADDLE_ABILITY,
            r#"(ability_id: "printed", presentation: Fallback, trigger: AtEndOfCombat, effect: [Draw(count: 1)])"#,
        ),
        "delayed",
    );
    reject(
        &attack_program(&blink.replace("[Source, PreviousEffectObjects]", "[Source]")),
        "does not accept an input result",
    );
    // Only an `ExilePermanents` result can be returned this way.
    reject(
        &attack_program(&blink.replace(r#"input: "exiled""#, r#"input: "chosen""#)),
        "wrong type",
    );
}

#[test]
fn issue_562_attacking_copies_copy_only_the_creature_an_ability_chose() {
    let copy = r#"(ability_id: "copy", presentation: Fallback, trigger: WheneverSelfAttacks(minimum_other_attackers: 0), effect: [CreateTokenCopies(count: 1, source: Source, tapped_and_attacking: true)])"#;
    reject(
        &mount(SADDLE_ABILITY, copy),
        "tapped_and_attacking requires",
    );
    accept(&mount(
        SADDLE_ABILITY,
        &copy.replace(", tapped_and_attacking: true", ""),
    ));
}
