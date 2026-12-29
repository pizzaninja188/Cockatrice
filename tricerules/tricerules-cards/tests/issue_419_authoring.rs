//! Issue #419: the loader refuses the new authored shapes outside what the engine runs.
use tricerules_cards::CardRegistry;

const SOZIN: &str = include_str!("../data/the_rise_of_sozin_fire_lord_sozin.ron");
const YANGCHEN: &str = include_str!("../data/the_legend_of_yangchen_avatar_yangchen.ron");

fn load(source: &str) -> Result<(), String> {
    CardRegistry::from_chunks_and_tokens(&[source], &[])
        .map(drop)
        .map_err(|error| error.to_string())
}

#[test]
fn issue_419_shapes_fail_closed() {
    for card in [SOZIN, YANGCHEN] {
        load(card).expect("the shipped card loads");
    }
    for (card, from, to) in [
        // The X limit needs the {X} payment, which only its controller may be offered.
        (SOZIN, r#"cost: Mana("{X}")"#, r#"cost: Mana("{2}")"#),
        (SOZIN, r#"cost: Mana("{X}")"#, r#"cost: Mana("{X}{B}")"#),
        (SOZIN, "optional: true", "optional: false"),
        // A shared limit needs several targets and a prompt that states it.
        (SOZIN, "max: 4294967295", "max: 1"),
        (SOZIN, "prompt: \"Choose any number", "prompt: \"\", // \""),
        // "That player" needs a trigger that names one.
        (
            SOZIN,
            "trigger: WheneverSelfDealsCombatDamageToPlayer",
            "trigger: WhenSelfEntersBattlefield",
        ),
        (SOZIN, "max: 4)", "max: 0)"),
        (
            SOZIN,
            "target: (kind: OpponentPlayer), max",
            "target: (kind: Creature), max",
        ),
        // Each player chooses up to a number, never a required one.
        (
            YANGCHEN,
            "min: 0,\n              max: 1",
            "min: 1,\n              max: 1",
        ),
    ] {
        assert_eq!(card.matches(from).count(), 1, "{from}");
        assert!(load(&card.replace(from, to)).is_err(), "{to}");
    }
}
