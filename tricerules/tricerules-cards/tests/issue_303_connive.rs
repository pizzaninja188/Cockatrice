//! Issue #303: typed Connive (CR 701.50). `Connive { subject, count }` is one keyword action for
//! "connive" and "connive N" (and "connives X"): draw N, discard N, then put a +1/+1 counter on the
//! subject for each nonland card discarded this way. Twelve complete cards: the entry connivers Red
//! Room Recruit, Raffine's Informant, Revel Ruiner, Echo Inspector, Psionic Snoop and A.I.M.
//! Scientists; the attack connivers Atlantean Skirmisher and Doc Ock's Henchmen; Scurrilous Sentry
//! (both); Hypnotic Grifter's activated connive; Mob Lookout's targeted connive; and Spymaster's
//! Vault's "connives X". Each fingerprint is SHA-256 of the exact pinned normalized Oracle text.

use tricerules_cards::primitives::{Amount, EffectSubject, SpellEffectKind};
use tricerules_cards::CardRegistry;

const SELF_CONNIVE: &str = "Connive(subject:Source)";

fn is_self_connive_one(effects: &[SpellEffectKind]) -> bool {
    matches!(
        effects,
        [SpellEffectKind::Connive {
            subject: EffectSubject::Source,
            count: Amount::Fixed(1),
        }]
    )
}

fn single_trigger(id: &str) -> (String, bool) {
    let registry = tricerules_cards::registry::global();
    let f = registry.get(id).expect(id).primary_face();
    let [trigger] = f.triggered_abilities.as_slice() else {
        panic!("{id}: one triggered ability");
    };
    assert!(!trigger.may, "{id}: conniving is not optional");
    assert!(
        trigger.intervening_if.is_none() && trigger.targeting.is_none(),
        "{id}"
    );
    assert!(trigger.program.is_none(), "{id}: a single typed leaf");
    (
        ron::to_string(&trigger.trigger).unwrap(),
        is_self_connive_one(&trigger.effect),
    )
}

#[test]
fn issue_303_entry_connivers_connive_themselves_once_as_they_enter() {
    for id in [
        "red_room_recruit",
        "raffines_informant",
        "revel_ruiner",
        "echo_inspector",
        "psionic_snoop",
    ] {
        let (trigger, self_connive) = single_trigger(id);
        assert_eq!(trigger, "WhenSelfEntersBattlefield", "{id}");
        assert!(self_connive, "{id}: {SELF_CONNIVE}");
        let f = tricerules_cards::registry::global()
            .get(id)
            .unwrap()
            .primary_face();
        assert!(f.activated_abilities.is_empty() && f.static_abilities.is_empty());
    }
}

#[test]
fn issue_303_attack_connivers_connive_themselves_whenever_they_attack() {
    for id in ["atlantean_skirmisher", "doc_ocks_henchmen"] {
        let (trigger, self_connive) = single_trigger(id);
        assert_eq!(
            trigger, "WheneverSelfAttacks(minimum_other_attackers:0)",
            "{id}"
        );
        assert!(self_connive, "{id}: {SELF_CONNIVE}");
    }
}

#[test]
fn issue_303_scurrilous_sentry_connives_on_entry_and_on_attack() {
    let f = tricerules_cards::registry::global()
        .get("scurrilous_sentry")
        .unwrap()
        .primary_face();
    let [enters, attacks] = f.triggered_abilities.as_slice() else {
        panic!("two triggers share one Oracle line");
    };
    assert_eq!(
        ron::to_string(&enters.trigger).unwrap(),
        "WhenSelfEntersBattlefield"
    );
    assert_eq!(
        ron::to_string(&attacks.trigger).unwrap(),
        "WheneverSelfAttacks(minimum_other_attackers:0)"
    );
    for trigger in [enters, attacks] {
        assert!(is_self_connive_one(&trigger.effect));
        assert!(!trigger.may && trigger.targeting.is_none());
    }
}

#[test]
fn issue_303_aim_scientists_connives_and_has_basic_landcycling() {
    let f = tricerules_cards::registry::global()
        .get("a.i.m._scientists")
        .unwrap()
        .primary_face();
    let [enters] = f.triggered_abilities.as_slice() else {
        panic!("one entry trigger");
    };
    assert_eq!(
        ron::to_string(&enters.trigger).unwrap(),
        "WhenSelfEntersBattlefield"
    );
    assert!(is_self_connive_one(&enters.effect));
    let [cycling] = f.activated_abilities.as_slice() else {
        panic!("basic landcycling");
    };
    assert_eq!(
        ron::to_string(&cycling.source_zone).unwrap(),
        "Hand",
        "activated from hand"
    );
    assert_eq!(
        ron::to_string(&cycling.costs).unwrap(),
        r#"[Mana("{2}"),DiscardSelf]"#
    );
    let expected: Vec<SpellEffectKind> =
        ron::from_str("[SearchLibrary(filter: Some((card_type: Some(BasicLand))), reveal: true)]")
            .unwrap();
    assert_eq!(
        cycling.effect, expected,
        "search for a basic land card, reveal it, put it into hand"
    );
}

#[test]
fn issue_303_hypnotic_grifter_connives_for_three_generic() {
    let f = tricerules_cards::registry::global()
        .get("hypnotic_grifter")
        .unwrap()
        .primary_face();
    assert!(f.triggered_abilities.is_empty());
    let [ability] = f.activated_abilities.as_slice() else {
        panic!("one activated ability");
    };
    assert_eq!(ron::to_string(&ability.costs).unwrap(), r#"[Mana("{3}")]"#);
    assert!(is_self_connive_one(&ability.effect));
    assert!(ability.targeting.is_none());
}

fn assert_target_creature_you_control(id: &str, effect: &[SpellEffectKind], count: &str) {
    let [SpellEffectKind::Connive {
        subject: EffectSubject::Chosen(filter),
        count: amount,
    }] = effect
    else {
        panic!("{id}: one Connive with a chosen subject");
    };
    assert_eq!(
        *filter,
        ron::from_str("(kind: Creature, controller: You)").unwrap(),
        "{id}: target creature you control"
    );
    assert_eq!(*amount, ron::from_str::<Amount>(count).unwrap(), "{id}");
}

#[test]
fn issue_303_mob_lookout_makes_target_creature_you_control_connive() {
    let f = tricerules_cards::registry::global()
        .get("mob_lookout")
        .unwrap()
        .primary_face();
    let [trigger] = f.triggered_abilities.as_slice() else {
        panic!("one entry trigger");
    };
    assert_eq!(
        ron::to_string(&trigger.trigger).unwrap(),
        "WhenSelfEntersBattlefield"
    );
    assert_target_creature_you_control("mob_lookout", &trigger.effect, "1");
    let groups = &trigger.targeting.as_ref().expect("targeted").groups;
    let [group] = groups.as_slice() else {
        panic!("one target group");
    };
    assert_eq!((group.min, group.max), (1, 1));
    assert_eq!(group.effect_indices, [0]);
}

#[test]
fn issue_303_spymasters_vault_taps_for_b_and_connives_x() {
    let f = tricerules_cards::registry::global()
        .get("spymasters_vault")
        .unwrap()
        .primary_face();
    let [mana, connive] = f.activated_abilities.as_slice() else {
        panic!("mana ability, then the connive ability");
    };
    assert_eq!(ron::to_string(&mana.costs).unwrap(), "[Tap]");
    assert_eq!(
        mana.effect,
        ron::from_str::<Vec<SpellEffectKind>>("[ProduceMana(options: [(b: 1)])]").unwrap()
    );
    assert_eq!(
        ron::to_string(&connive.costs).unwrap(),
        r#"[Mana("{B}"),Tap]"#
    );
    assert_target_creature_you_control(
        "spymasters_vault",
        &connive.effect,
        "Count(CreatureDeathsThisTurn)",
    );
    let [enters_tapped] = f.static_abilities.as_slice() else {
        panic!("enters tapped unless you control a Swamp");
    };
    let shape = ron::to_string(&enters_tapped.definition).unwrap();
    assert!(shape.starts_with("EntersTapped(affected:Self_"), "{shape}");
    assert!(shape.contains(r#"required_subtypes:["Swamp"]"#), "{shape}");
    assert!(shape.contains("max:Some(0)"), "{shape}");
}

fn connive_fixture(effect: &str) -> String {
    format!(
        r#"(id: "connive_fixture", name: "Connive Fixture", face_id: "connive_fixture",
            mana_cost: "{{1}}", types: ["Creature"], power: 1, toughness: 1,
            triggered_abilities: [(ability_id: "triggered_01", presentation: OracleLines([1]),
                trigger: WhenSelfEntersBattlefield, effect: [{effect}])])"#
    )
}

#[test]
fn issue_303_connive_count_defaults_to_one_and_round_trips_explicit_counts() {
    let plain: SpellEffectKind = ron::from_str("Connive(subject: Source)").expect("parse");
    assert_eq!(
        plain,
        SpellEffectKind::Connive {
            subject: EffectSubject::Source,
            count: Amount::Fixed(1),
        },
        "\"connives\" is connive 1"
    );
    let two: SpellEffectKind = ron::from_str("Connive(subject: Source, count: 2)").expect("parse");
    let round_trip: SpellEffectKind = ron::from_str(&ron::to_string(&two).unwrap()).unwrap();
    assert_eq!(round_trip, two);
    CardRegistry::from_chunks_and_tokens(
        &[&connive_fixture("Connive(subject: Source, count: 2)")],
        &[],
    )
    .expect("connive N is admitted");
}

#[test]
fn issue_303_registry_rejects_connive_zero_and_unsupported_subjects() {
    for (effect, needle) in [
        (
            "Connive(subject: Source, count: 0)",
            "positive or variable count",
        ),
        // An enters-self trigger observes no object that could connive.
        (
            "Connive(subject: TriggerObject)",
            "supplies an observed object",
        ),
        (
            "Connive(subject: AttachedObject)",
            "Source, Chosen or TriggerObject subject",
        ),
    ] {
        let error = match CardRegistry::from_chunks_and_tokens(&[&connive_fixture(effect)], &[]) {
            Ok(_) => panic!("{effect} must be rejected"),
            Err(error) => error.to_string(),
        };
        assert!(error.contains(needle), "{effect}: {error}");
    }
}
