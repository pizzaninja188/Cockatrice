//! Issue #303: typed Connive (CR 701.50). `Connive { subject, count }` is one keyword action for
//! "connive" and "connive N" (and "connives X"): draw N, discard N, then put a +1/+1 counter on the
//! subject for each nonland card discarded this way. Twelve complete cards: the entry connivers Red
//! Room Recruit, Raffine's Informant, Revel Ruiner, Echo Inspector, Psionic Snoop and A.I.M.
//! Scientists; the attack connivers Atlantean Skirmisher and Doc Ock's Henchmen; Scurrilous Sentry
//! (both); Hypnotic Grifter's activated connive; Mob Lookout's targeted connive; and Spymaster's
//! Vault's "connives X". Each fingerprint is SHA-256 of the exact pinned normalized Oracle text.

use tricerules_cards::primitives::{Amount, EffectSubject, SpellEffectKind};
use tricerules_cards::{CardRegistry, Keyword, Layout};

type Card = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
    Option<(i32, i32)>,
    &'static [Keyword],
    &'static str,
);

/// (id, face id, name, mana cost, types, body, keywords, fingerprint)
const CARDS: &[Card] = &[
    (
        "red_room_recruit",
        "red_room_recruit",
        "Red Room Recruit",
        "{1}{B}",
        &["Creature", "Human", "Spy", "Villain"],
        Some((1, 2)),
        &[],
        "15e1a90af83f0cc78215b8cb778864edc4d64ec2e65850eb5e1950b7cbf9bd45",
    ),
    (
        "raffines_informant",
        "raffines_informant",
        "Raffine's Informant",
        "{1}{W}",
        &["Creature", "Human", "Wizard"],
        Some((2, 1)),
        &[],
        "15e1a90af83f0cc78215b8cb778864edc4d64ec2e65850eb5e1950b7cbf9bd45",
    ),
    (
        "revel_ruiner",
        "revel_ruiner",
        "Revel Ruiner",
        "{3}{B}",
        &["Creature", "Octopus", "Rogue"],
        Some((3, 1)),
        &[Keyword::Menace],
        "4c4721cc955f13117bebd3320edbd43e8801bf8e721c7774a5d13e2e06041558",
    ),
    (
        "echo_inspector",
        "echo_inspector",
        "Echo Inspector",
        "{3}{U}",
        &["Creature", "Bird", "Rogue"],
        Some((2, 3)),
        &[Keyword::Flying],
        "6187ca6dd6ecf188bdfb342f7f9a8426dea127c97c7f7b5eec7ba4ac53e2ef79",
    ),
    (
        "psionic_snoop",
        "psionic_snoop",
        "Psionic Snoop",
        "{2}{U}",
        &["Creature", "Human", "Rogue"],
        Some((0, 3)),
        &[Keyword::Flash],
        "6ac8beb43b7e67adb9cc3d9599ea1bd4abb8ece0d9bf8597f3e4f08f1a1740aa",
    ),
    (
        "a.i.m._scientists",
        "a_i_m_scientists",
        "A.I.M. Scientists",
        "{3}{U}",
        &["Creature", "Human", "Scientist", "Villain"],
        Some((3, 3)),
        &[],
        "cb88754e6d921bdbf47cfde5551351814cb812d4a41086697946c3f6a5f67740",
    ),
    (
        "atlantean_skirmisher",
        "atlantean_skirmisher",
        "Atlantean Skirmisher",
        "{1}{U}",
        &["Creature", "Merfolk", "Rogue"],
        Some((1, 2)),
        &[],
        "4c3f4df4b4a0d91716d405049b5a4466d61519b78c392935f7e7d0b56332a90d",
    ),
    (
        "doc_ocks_henchmen",
        "doc_ocks_henchmen",
        "Doc Ock's Henchmen",
        "{2}{U}",
        &["Creature", "Human", "Villain"],
        Some((2, 1)),
        &[Keyword::Flash],
        "e5dd2c084f813e5a3dc18dc2688d709cc70d099abd2a700f44428f627eafc8f1",
    ),
    (
        "scurrilous_sentry",
        "scurrilous_sentry",
        "Scurrilous Sentry",
        "{3}{B}",
        &["Creature", "Human", "Knight", "Rogue"],
        Some((2, 3)),
        &[Keyword::Menace],
        "36ed573dc2a76edb026fd977906edde117d154fb1a3c742eb55fdc31304cbcdd",
    ),
    (
        "hypnotic_grifter",
        "hypnotic_grifter",
        "Hypnotic Grifter",
        "{U}",
        &["Creature", "Human", "Rogue"],
        Some((1, 2)),
        &[],
        "181fce7ceec6e1ab4ed4131521ec0099ad843b41d116ff1d95b1e7348a832a51",
    ),
    (
        "mob_lookout",
        "mob_lookout",
        "Mob Lookout",
        "{1}{U/B}",
        &["Creature", "Human", "Rogue", "Villain"],
        Some((0, 3)),
        &[],
        "65c718209f012fc59152721611b2ed7afd86a150342590c5fc52a6747bfcd0ab",
    ),
    (
        "spymasters_vault",
        "spymasters_vault",
        "Spymaster's Vault",
        "",
        &["Land"],
        None,
        &[],
        "3ca8253b208f7a80f611a058e55aafc30745d8dbb093711e1b34fcf9ed819e21",
    ),
];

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
fn issue_303_maps_definitions() {
    let registry = tricerules_cards::registry::global();
    for &(id, face_id, name, mana, types, body, keywords, _) in CARDS {
        let definition = registry.get(id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(registry.id_for_name(name), Some(id), "{id}");
        let f = definition.primary_face();
        assert_eq!(f.face_id.as_str(), face_id, "{id} face id");
        assert_eq!(f.name, name, "{id} name");
        assert_eq!(f.mana_cost.to_string(), mana, "{id} mana cost");
        assert_eq!(
            f.types.iter().map(String::as_str).collect::<Vec<_>>(),
            types,
            "{id} types"
        );
        assert!(f.supertypes.is_empty(), "{id}");
        assert_eq!(
            f.power.zip(f.toughness),
            body,
            "{id} printed power/toughness"
        );
        assert_eq!(f.keywords, keywords, "{id} keywords");
        assert!(f.spell_effect.is_empty() && f.targeting.is_none(), "{id}");
    }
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
        (
            "Connive(subject: TriggerObject)",
            "Source or Chosen subject",
        ),
    ] {
        let error = match CardRegistry::from_chunks_and_tokens(&[&connive_fixture(effect)], &[]) {
            Ok(_) => panic!("{effect} must be rejected"),
            Err(error) => error.to_string(),
        };
        assert!(error.contains(needle), "{effect}: {error}");
    }
}

#[test]
fn issue_303_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for &(id, face_id, name, _, _, _, _, expected) in CARDS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[0], id);
        assert_eq!(fields[1], name);
        assert_eq!(fields[2], face_id);
        assert_eq!(fields[3], name);
        assert_eq!(fields[4], expected, "fingerprint drift for {id}");
    }
}
