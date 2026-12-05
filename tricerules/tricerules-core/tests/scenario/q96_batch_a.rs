//! Actual-card scenarios for the queue-v96 card data.
//!
//! Module 1 covers the eight affinity parameter cases, module 2 the four Changeling
//! characteristic-defining-ability creatures with one printed keyword, and module 3 the three
//! Cycling creatures with printed keyword riders. Every expectation is a printed Oracle value or a
//! Comprehensive Rules citation, never a value read back from the engine.

use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, AbilitySourceZone, ActivateAbility, RuledCommand,
};

fn engine(seed: u64, player0: &str, player1: &str) -> GameEngine {
    engine_with_deck(seed, player0, player1, "grizzly_bears")
}

/// Same engine, but player 0's deck also contains `deck_card`. The cycling tests need the card
/// under test to start in the library so `ensure_in_hand` can pull it into hand, which is how the
/// shipped `cycling_two_batch` fixtures do it: a card that exists only in the registry cannot be
/// put in a hand.
fn engine_with_deck(seed: u64, player0: &str, player1: &str, deck_card: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with(player0, &[deck_card]),
        deck_with(player1, &["grizzly_bears"]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn gift(m: &ManaGift) -> ManaGift {
    ManaGift {
        w: m.w,
        u: m.u,
        b: m.b,
        r: m.r,
        g: m.g,
        c: m.c,
    }
}

fn pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let p = e.state.players[0].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn generic_cost_reduction(e: &mut GameEngine, card_id: &str) -> u32 {
    let hand_index = hand_index_for_card(e, 0, card_id) as u32;
    let batch = e.initial_response_batch();
    batch.legal_by_player[&0]
        .hand_actions
        .iter()
        .find(|action| action.hand_index == hand_index)
        .unwrap_or_else(|| panic!("missing cast action for {card_id}"))
        .generic_cost_reduction
}

/// Place `count` permanents with the given card id on `player`'s battlefield.
fn inject(e: &mut GameEngine, player: usize, card_id: &str, count: usize) {
    for _ in 0..count {
        inject_permanent_on_battlefield(e, player, card_id);
    }
}

/// Put one known registry card on top of `player`'s library and return its object id.
fn put_on_top_of_library(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    let object = inject_library_card(e, player, card);
    e.state.players[player]
        .library
        .retain(|candidate| *candidate != object);
    e.state.players[player].library.push_front(object);
    object
}

/// Resolve the stack, declining every optional offer.
///
/// Ethersworn Sphinx prints cascade, so casting it parks a resolution choice before the spell
/// itself resolves (CR 702.85a: cascade triggers on cast and resolves first). Tests that only want
/// the resolved permanent decline that offer; `q96_affinity_canary_hardest_*` is the one place the
/// offer itself is examined.
fn resolve_declining_offers(e: &mut GameEngine) {
    for _ in 0..32 {
        answer_simultaneous_entry_order_in_engine_order(e);
        answer_trigger_order_in_engine_order(e);
        if e.state.pending_resolution.is_some() {
            e.apply_scenario_command(
                0,
                &submit_resolution_decision(
                    tricerules_proto::ruled::v1::ResolutionChoiceDecision::Decline,
                ),
            )
            .expect("decline the optional offer");
            continue;
        }
        if e.state.stack.is_empty() {
            return;
        }
        pass_both_players(e);
    }
    panic!("the stack did not resolve");
}

/// Activate ability `ability_index` of a card in hand (`AbilitySourceZone::Hand`).
fn hand_ability(e: &GameEngine, source: u32, ability_index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: source,
            source_zone: AbilitySourceZone::Hand as i32,
            expected_zone_change_generation: e
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0),
            ability_index,
            ..Default::default()
        })),
    }
}

// ══ 01 Affinity parameter extension ══════════════════════════════════════

struct AffinityCase {
    id: &'static str,
    /// Controlled permanents this card's affinity must count, with how many of each. The sum is
    /// the expected reduction.
    counting: &'static [(&'static str, usize)],
    /// Controlled permanents that must NOT count, two of each. These are chosen to trap the two
    /// realistic copy-paste slips: a *widened* predicate (a creature for a subtype count, an
    /// artifact for an Equipment count, any permanent for a creature count) and a *narrowed or
    /// displaced* one (a different subtype of the same card type).
    must_not_count: &'static [&'static str],
    full: ManaGift,
    with_matches: ManaGift,
    colored_only: ManaGift,
    generic: u32,
    body: (u32, u32),
    keywords: &'static [Keyword],
}

impl AffinityCase {
    fn matches(&self) -> u32 {
        self.counting.iter().map(|(_, count)| *count as u32).sum()
    }
}

fn affinity_cases() -> Vec<AffinityCase> {
    vec![
        AffinityCase {
            id: "spire_golem",
            // Island subtype. Traps: any land (Forest) and any permanent (Short Sword).
            counting: &[("island", 2)],
            must_not_count: &["forest", "short_sword"],
            full: ManaGift {
                c: 6,
                ..Default::default()
            },
            with_matches: ManaGift {
                c: 4,
                ..Default::default()
            },
            colored_only: ManaGift::default(),
            generic: 6,
            body: (2, 4),
            keywords: &[Keyword::Flying],
        },
        AffinityCase {
            id: "angelic_observer",
            // Citizen creature subtype. Traps: any creature (Grizzly Bears) and any permanent.
            counting: &[("citizen_w_1_1", 2)],
            must_not_count: &["grizzly_bears", "short_sword"],
            full: ManaGift {
                w: 1,
                c: 5,
                ..Default::default()
            },
            with_matches: ManaGift {
                w: 1,
                c: 3,
                ..Default::default()
            },
            colored_only: ManaGift {
                w: 1,
                ..Default::default()
            },
            generic: 5,
            body: (3, 3),
            keywords: &[Keyword::Flying],
        },
        AffinityCase {
            id: "sky-blessed_samurai",
            // Enchantment permanent type. Traps: any creature and any permanent.
            counting: &[("spirited_companion", 2)],
            must_not_count: &["grizzly_bears", "short_sword"],
            full: ManaGift {
                w: 1,
                c: 6,
                ..Default::default()
            },
            with_matches: ManaGift {
                w: 1,
                c: 4,
                ..Default::default()
            },
            colored_only: ManaGift {
                w: 1,
                ..Default::default()
            },
            generic: 6,
            body: (4, 4),
            keywords: &[Keyword::Flying],
        },
        AffinityCase {
            id: "argivian_phalanx",
            // Unfiltered creature. Traps: a noncreature artifact and a land.
            counting: &[("grizzly_bears", 2)],
            must_not_count: &["short_sword", "forest"],
            full: ManaGift {
                w: 1,
                c: 5,
                ..Default::default()
            },
            with_matches: ManaGift {
                w: 1,
                c: 3,
                ..Default::default()
            },
            colored_only: ManaGift {
                w: 1,
                ..Default::default()
            },
            generic: 5,
            body: (4, 4),
            keywords: &[Keyword::Vigilance],
        },
        AffinityCase {
            id: "oxidda_finisher",
            // Equipment artifact subtype. Traps: a plain artifact creature (Myr Enforcer) and a
            // noncreature nonartifact... (Grizzly Bears covers the creature side).
            counting: &[("short_sword", 2)],
            must_not_count: &["myr_enforcer", "grizzly_bears"],
            full: ManaGift {
                r: 2,
                c: 5,
                ..Default::default()
            },
            with_matches: ManaGift {
                r: 2,
                c: 3,
                ..Default::default()
            },
            colored_only: ManaGift {
                r: 2,
                ..Default::default()
            },
            generic: 5,
            body: (7, 5),
            keywords: &[Keyword::Trample],
        },
        AffinityCase {
            id: "hellspur_brute",
            // Five-branch outlaw OR. Traps: a non-outlaw creature and a noncreature permanent.
            counting: &[("eyeblight_assassin", 2)],
            must_not_count: &["grizzly_bears", "short_sword"],
            full: ManaGift {
                r: 1,
                c: 4,
                ..Default::default()
            },
            with_matches: ManaGift {
                r: 1,
                c: 2,
                ..Default::default()
            },
            colored_only: ManaGift {
                r: 1,
                ..Default::default()
            },
            generic: 4,
            body: (5, 4),
            keywords: &[Keyword::Trample],
        },
        AffinityCase {
            id: "leonardo,_worldly_warrior",
            // Unfiltered creature, same predicate as Argivian Phalanx with a different rider.
            counting: &[("grizzly_bears", 2)],
            must_not_count: &["short_sword", "forest"],
            full: ManaGift {
                w: 1,
                c: 7,
                ..Default::default()
            },
            with_matches: ManaGift {
                w: 1,
                c: 5,
                ..Default::default()
            },
            colored_only: ManaGift {
                w: 1,
                ..Default::default()
            },
            generic: 7,
            body: (5, 5),
            keywords: &[Keyword::DoubleStrike],
        },
        AffinityCase {
            id: "ethersworn_sphinx",
            // Artifact permanent type. Two artifacts of *different* kinds must both count: a slip
            // to `required_subtypes: ["Equipment"]` would still count the Short Swords alone, so
            // the Myr Enforcers are what make that slip fail. The trap is a non-artifact creature.
            counting: &[("short_sword", 2), ("myr_enforcer", 2)],
            must_not_count: &["grizzly_bears"],
            full: ManaGift {
                w: 1,
                u: 1,
                c: 7,
                ..Default::default()
            },
            with_matches: ManaGift {
                w: 1,
                u: 1,
                c: 3,
                ..Default::default()
            },
            colored_only: ManaGift {
                w: 1,
                u: 1,
                ..Default::default()
            },
            generic: 7,
            body: (4, 4),
            keywords: &[Keyword::Flying],
        },
    ]
}

#[test]
fn q96_affinity_canary_simplest_spire_golem_is_a_printed_cost_artifact_flyer() {
    let mut e = engine(96_010_000, "island", "mountain");
    inject_card_into_hand(&mut e, 0, "spire_golem");
    assert_eq!(
        generic_cost_reduction(&mut e, "spire_golem"),
        0,
        "no Islands means no reduction"
    );
    give_mana(
        &mut e,
        0,
        gift(&ManaGift {
            c: 6,
            ..Default::default()
        }),
    );
    let spell = hand_index_for_card(&e, 0, "spire_golem");
    e.apply_scenario_command(0, &cast_spell(spell, vec![]))
        .expect("cast Spire Golem");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cost");
    resolve_declining_offers(&mut e);
    let permanent = battlefield_object_for_card(&e, 0, "spire_golem");
    assert_eq!(
        e.state.objects[&permanent].zone,
        Zone::Battlefield,
        "the artifact creature resolved"
    );
    assert_eq!(
        (
            e.effective_power(permanent),
            e.effective_toughness(permanent)
        ),
        (Some(2), Some(4)),
        "printed 2/4"
    );
    assert!(
        e.effective_has_keyword(permanent, Keyword::Flying),
        "printed flying"
    );
}

#[test]
fn q96_affinity_canary_hardest_ethersworn_sphinx_counts_artifacts_keeps_both_pips_and_flies() {
    // Ethersworn Sphinx is the hardest member: two colored pips, an artifact counting class,
    // flying, and the only cascade carrier in the family. The pinned 2021-06-18 rulings fix the
    // reduce-generic-only rule and the mana-value rule; both are asserted here.
    let mut e = engine(96_011_000, "plains", "island");
    inject(&mut e, 0, "short_sword", 2);
    inject(&mut e, 1, "short_sword", 3);
    inject_card_into_hand(&mut e, 0, "ethersworn_sphinx");
    assert_eq!(
        generic_cost_reduction(&mut e, "ethersworn_sphinx"),
        2,
        "only your two artifacts reduce the generic cost"
    );
    give_mana(
        &mut e,
        0,
        gift(&ManaGift {
            w: 1,
            u: 1,
            c: 5,
            ..Default::default()
        }),
    );
    let spell = hand_index_for_card(&e, 0, "ethersworn_sphinx");
    e.apply_scenario_command(0, &cast_spell(spell, vec![]))
        .expect("cast Ethersworn Sphinx");
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "both colored pips and the two-reduced generic were paid exactly"
    );
    // Read the stack spell's derived mana value, not the amount paid. An implementation that
    // folded the reduction into the derived mana value would report 7 here and fail. The cascade
    // trigger sits above the spell (pinned 2021-06-18 ruling 2), so find the Sphinx itself.
    let stack = e
        .state
        .stack
        .iter()
        .find(|item| item.card_id == "ethersworn_sphinx")
        .expect("Ethersworn Sphinx on the stack")
        .id;
    assert_eq!(
        e.characteristics(stack)
            .expect("stack characteristics")
            .mana_value,
        9,
        "CR 202.3: {{7}}{{W}}{{U}} has mana value 9 no matter the total cost paid"
    );
    // CR 702.85a: cascade is a cast trigger, so the printed spell keyword must be live. Assert the
    // trigger *identity* — its ability text, its source, and its effect payload — not merely that
    // the cast added a stack object. `deck_coverage_wildsear.rs` uses this exact idiom.
    let cascade = e
        .state
        .stack
        .iter()
        .find(|item| item.ability_text.as_deref() == Some("Cascade"))
        .unwrap_or_else(|| {
            panic!(
                "cascade must trigger on cast; stack holds {:?}",
                e.state
                    .stack
                    .iter()
                    .map(|item| (item.card_id.clone(), item.ability_text.clone()))
                    .collect::<Vec<_>>()
            )
        });
    assert_eq!(
        cascade.source_permanent_id,
        Some(stack),
        "the cascade trigger belongs to the cast Sphinx"
    );
    assert_eq!(
        cascade
            .triggered_ability
            .as_ref()
            .expect("a trigger carries its definition")
            .effect,
        [tricerules_cards::primitives::SpellEffectKind::Cascade {
            source_mana_value: 9
        }],
        "cascade exiles through the first nonland card cheaper than the Sphinx's printed mana value"
    );
    resolve_declining_offers(&mut e);
    let permanent = battlefield_object_for_card(&e, 0, "ethersworn_sphinx");
    assert_eq!(
        (
            e.effective_power(permanent),
            e.effective_toughness(permanent)
        ),
        (Some(4), Some(4)),
        "printed 4/4"
    );
    assert!(
        e.effective_has_keyword(permanent, Keyword::Flying),
        "printed flying"
    );
}

#[test]
fn q96_affinity_cards_count_only_their_own_class_you_control() {
    for (index, case) in affinity_cases().into_iter().enumerate() {
        let mut e = engine(96_020_000 + index as u64, "plains", "island");
        // Two instances of every decoy class: a widened predicate that counted any one decoy
        // would report at least +2 and fail the exact assertion below.
        for decoy in case.must_not_count {
            inject(&mut e, 0, decoy, 2);
        }
        for (card, count) in case.counting {
            inject(&mut e, 0, card, *count);
        }
        inject_card_into_hand(&mut e, 0, case.id);
        assert_eq!(
            generic_cost_reduction(&mut e, case.id),
            case.matches(),
            "{}: exactly the printed counting class reduces the cost ({:?} count, {:?} must not)",
            case.id,
            case.counting,
            case.must_not_count
        );
        give_mana(&mut e, 0, gift(&case.with_matches));
        let spell = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(spell, vec![]))
            .unwrap_or_else(|error| panic!("{}: reduced cast: {error:?}", case.id));
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 0),
            "{}: paid the reduced total exactly",
            case.id
        );
        resolve_declining_offers(&mut e);
        let permanent = battlefield_object_for_card(&e, 0, case.id);
        assert_eq!(
            (
                e.effective_power(permanent),
                e.effective_toughness(permanent)
            ),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
            case.id
        );
        for keyword in case.keywords {
            assert!(
                e.effective_has_keyword(permanent, *keyword),
                "{}: printed {keyword:?}",
                case.id
            );
        }
    }
}

#[test]
fn q96_affinity_cards_ignore_opponents_permanents() {
    for (index, case) in affinity_cases().into_iter().enumerate() {
        let mut e = engine(96_030_000 + index as u64, "plains", "island");
        // Five of the counting class on the *opponent's* side: more than enough to pay for it.
        for (card, _) in case.counting {
            inject(&mut e, 1, card, 5);
        }
        inject_card_into_hand(&mut e, 0, case.id);
        assert_eq!(
            generic_cost_reduction(&mut e, case.id),
            0,
            "{}: an opponent's permanents never reduce your cost",
            case.id
        );
        // With no reduction the full printed cost is the only legal payment.
        give_mana(&mut e, 0, gift(&case.colored_only));
        let spell = hand_index_for_card(&e, 0, case.id);
        assert!(
            e.apply_scenario_command(0, &cast_spell(spell, vec![]))
                .is_err(),
            "{}: the missing generic cannot be paid",
            case.id
        );
        // A colored-only gift may be empty for a colorless card, so compare the pool to itself
        // rather than asserting zero: the point is that a rejected cast spends nothing.
        assert_eq!(
            pool(&e),
            (
                case.colored_only.w,
                case.colored_only.u,
                case.colored_only.b,
                case.colored_only.r,
                case.colored_only.g,
                case.colored_only.c
            ),
            "{}: the rejected cast spends no mana",
            case.id
        );
        give_mana(
            &mut e,
            0,
            gift(&ManaGift {
                c: case.generic,
                ..Default::default()
            }),
        );
        let spell = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(spell, vec![]))
            .unwrap_or_else(|error| panic!("{}: full-cost cast: {error:?}", case.id));
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}", case.id);
    }
}

#[test]
fn q96_affinity_cards_floor_at_zero_and_keep_every_colored_pip() {
    // CR 601.2f / 118.7: a cost cannot go below zero. Extra matches are simply wasted while the
    // colored pips remain payable. Every family member's first counting class can be overshot.
    for (index, case) in affinity_cases().into_iter().enumerate() {
        let mut e = engine(96_040_000 + index as u64, "plains", "island");
        inject(&mut e, 0, case.counting[0].0, case.generic as usize + 3);
        inject_card_into_hand(&mut e, 0, case.id);
        assert_eq!(
            generic_cost_reduction(&mut e, case.id),
            case.generic + 3,
            "{}: every matching permanent is counted before the floor applies",
            case.id
        );
        give_mana(&mut e, 0, gift(&case.colored_only));
        let spell = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(spell, vec![]))
            .unwrap_or_else(|error| panic!("{}: colored-only cast: {error:?}", case.id));
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 0),
            "{}: only the colored pips remained payable",
            case.id
        );
    }
}

#[test]
fn q96_affinity_creature_counter_counts_every_creature_you_control() {
    // Argivian Phalanx and Leonardo count creatures with no subtype predicate, which no earlier
    // affinity member does. A noncreature artifact must not count, and a creature must, so this
    // distinguishes `kind: Creature` from `kind: AnyPermanent`.
    for id in ["argivian_phalanx", "leonardo,_worldly_warrior"] {
        let mut e = engine(96_045_000, "plains", "island");
        inject(&mut e, 0, "short_sword", 3);
        inject_card_into_hand(&mut e, 0, id);
        assert_eq!(
            generic_cost_reduction(&mut e, id),
            0,
            "{id}: three noncreature artifacts are not creatures"
        );
        inject(&mut e, 0, "grizzly_bears", 1);
        assert_eq!(
            generic_cost_reduction(&mut e, id),
            1,
            "{id}: one creature counts exactly once"
        );
        inject(&mut e, 0, "island", 2);
        assert_eq!(
            generic_cost_reduction(&mut e, id),
            1,
            "{id}: two lands are not creatures"
        );
    }
}

#[test]
fn q96_affinity_outlaw_counter_counts_each_outlaw_once_and_never_a_non_outlaw() {
    // Hellspur Brute's pinned 2024-04-12 rulings: an outlaw has at least one of the five subtypes
    // and it does not matter how many it has; outlaw is not itself a creature type. A changeling
    // therefore qualifies exactly once, and a Bear/Soldier never does.
    let mut e = engine(96_046_000, "mountain", "forest");
    inject_card_into_hand(&mut e, 0, "hellspur_brute");
    inject(&mut e, 0, "grizzly_bears", 3);
    assert_eq!(
        generic_cost_reduction(&mut e, "hellspur_brute"),
        0,
        "Bears are not outlaws"
    );
    // Eyeblight Assassin is an Elf Assassin: exactly one outlaw.
    inject(&mut e, 0, "eyeblight_assassin", 1);
    assert_eq!(
        generic_cost_reduction(&mut e, "hellspur_brute"),
        1,
        "one Assassin counts once"
    );
    // A changeling has all five outlaw subtypes but is still one object.
    inject(&mut e, 0, "woodland_changeling", 1);
    assert_eq!(
        generic_cost_reduction(&mut e, "hellspur_brute"),
        2,
        "a changeling counts once, not five times"
    );
    // Royal Assassin is a Human Assassin: still one.
    inject(&mut e, 0, "royal_assassin", 1);
    assert_eq!(
        generic_cost_reduction(&mut e, "hellspur_brute"),
        3,
        "a third distinct outlaw"
    );
}

#[test]
fn q96_affinity_equipment_counter_ignores_creature_artifacts() {
    // Oxidda Finisher counts Equipment, an artifact subtype. A plain artifact creature must not
    // count, which distinguishes the Equipment predicate from the artifacts predicate that
    // Myr Enforcer and Ethersworn Sphinx use.
    let mut e = engine(96_047_000, "mountain", "island");
    inject(&mut e, 0, "grizzly_bears", 2);
    inject(&mut e, 0, "myr_enforcer", 2);
    inject_card_into_hand(&mut e, 0, "oxidda_finisher");
    assert_eq!(
        generic_cost_reduction(&mut e, "oxidda_finisher"),
        0,
        "neither Bears nor artifact creatures are Equipment"
    );
    inject(&mut e, 0, "short_sword", 2);
    assert_eq!(
        generic_cost_reduction(&mut e, "oxidda_finisher"),
        2,
        "the two Equipment count"
    );
}

#[test]
fn q96_affinity_cards_leave_opponent_hidden_zones_and_life_untouched() {
    for (index, case) in affinity_cases().into_iter().enumerate() {
        let mut e = engine(96_050_000 + index as u64, "plains", "island");
        // Snapshot the actual contents, not just the counts: a disclosure that swapped one card
        // for another would keep the length identical.
        let opponent_hand = e.state.players[1].hand.clone();
        let opponent_library = e.state.players[1].library.clone();
        let opponent_battlefield = e.state.players[1].battlefield.clone();
        give_mana(&mut e, 0, gift(&case.full));
        inject_card_into_hand(&mut e, 0, case.id);
        let spell = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(spell, vec![]))
            .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
        resolve_declining_offers(&mut e);
        assert_eq!(
            e.state.players[1].hand, opponent_hand,
            "{}: opponent hand unchanged",
            case.id
        );
        assert_eq!(
            e.state.players[1].battlefield, opponent_battlefield,
            "{}: opponent battlefield unchanged",
            case.id
        );
        assert_eq!(
            e.state.players[1].library, opponent_library,
            "{}: opponent library unchanged",
            case.id
        );
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
    }
}

// ══ 02 Changeling plus one keyword ══════════════════════════════════════

struct ChangelingCase {
    id: &'static str,
    full: ManaGift,
    body: (u32, u32),
    keyword: Keyword,
}

fn changeling_cases() -> Vec<ChangelingCase> {
    vec![
        ChangelingCase {
            id: "avian_changeling",
            full: ManaGift {
                w: 1,
                c: 2,
                ..Default::default()
            },
            body: (2, 2),
            keyword: Keyword::Flying,
        },
        ChangelingCase {
            id: "changeling_sentinel",
            full: ManaGift {
                w: 1,
                c: 3,
                ..Default::default()
            },
            body: (3, 2),
            keyword: Keyword::Vigilance,
        },
        ChangelingCase {
            id: "game-trail_changeling",
            full: ManaGift {
                g: 2,
                c: 3,
                ..Default::default()
            },
            body: (4, 4),
            keyword: Keyword::Trample,
        },
        ChangelingCase {
            id: "venomous_changeling",
            full: ManaGift {
                b: 1,
                c: 2,
                ..Default::default()
            },
            body: (1, 3),
            keyword: Keyword::Deathtouch,
        },
    ]
}

#[test]
fn q96_changeling_canary_simplest_avian_changeling_is_every_creature_type_and_flies() {
    let mut e = engine(96_100_000, "plains", "island");
    inject_card_into_hand(&mut e, 0, "avian_changeling");
    give_mana(
        &mut e,
        0,
        gift(&ManaGift {
            w: 1,
            c: 2,
            ..Default::default()
        }),
    );
    let spell = hand_index_for_card(&e, 0, "avian_changeling");
    e.apply_scenario_command(0, &cast_spell(spell, vec![]))
        .expect("cast Avian Changeling");
    resolve_declining_offers(&mut e);
    let permanent = battlefield_object_for_card(&e, 0, "avian_changeling");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cost");
    assert_eq!(
        (
            e.effective_power(permanent),
            e.effective_toughness(permanent)
        ),
        (Some(2), Some(2)),
        "printed 2/2"
    );
    assert!(
        e.effective_has_keyword(permanent, Keyword::Flying),
        "printed flying"
    );
    let characteristics = e.characteristics(permanent).expect("characteristics");
    assert!(
        characteristics.all_creature_types,
        "CR 702.73a: changeling is every creature type"
    );
    assert!(
        characteristics.has_type("Elf"),
        "an unprinted creature subtype is present"
    );
    assert!(
        characteristics.has_type("Shapeshifter"),
        "the printed subtype is present"
    );
    assert_eq!(
        characteristics.types,
        vec!["Creature".to_string(), "Shapeshifter".to_string()],
        "CR 205.3m: changeling does not rewrite the printed type line"
    );
}

#[test]
fn q96_changeling_canary_hardest_sentinel_keeps_vigilance_and_the_type_identity() {
    // Changeling Sentinel is the hardest member: it is the only one whose keyword is a combat
    // restriction-free but observable attack rule (CR 702.20, attacking does not tap it), and the
    // only 3-power one, so an accidental body swap between it and Avian Changeling is visible.
    let mut e = engine(96_101_000, "plains", "mountain");
    inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "changeling_sentinel");
    give_mana(
        &mut e,
        0,
        gift(&ManaGift {
            w: 1,
            c: 3,
            ..Default::default()
        }),
    );
    let spell = hand_index_for_card(&e, 0, "changeling_sentinel");
    e.apply_scenario_command(0, &cast_spell(spell, vec![]))
        .expect("cast Changeling Sentinel");
    resolve_declining_offers(&mut e);
    let permanent = battlefield_object_for_card(&e, 0, "changeling_sentinel");
    assert_eq!(
        (
            e.effective_power(permanent),
            e.effective_toughness(permanent)
        ),
        (Some(3), Some(2)),
        "printed 3/2"
    );
    assert!(
        e.effective_has_keyword(permanent, Keyword::Vigilance),
        "printed vigilance"
    );
    assert!(
        !e.effective_has_keyword(permanent, Keyword::Flying),
        "flying belongs to the other family member, not this one"
    );
    let characteristics = e.characteristics(permanent).expect("characteristics");
    assert!(characteristics.all_creature_types);
    assert!(
        characteristics.has_type("Goblin"),
        "an unprinted subtype the card does not name is present"
    );
}

#[test]
fn q96_changeling_cards_are_every_creature_type_and_keep_their_one_keyword() {
    for (index, case) in changeling_cases().into_iter().enumerate() {
        let mut e = engine(96_110_000 + index as u64, "plains", "island");
        let battlefield_before = e.state.players[0].battlefield.len();
        inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, gift(&case.full));
        let spell = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(spell, vec![]))
            .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}: exact cost", case.id);
        resolve_declining_offers(&mut e);
        assert_eq!(
            e.state.players[0].battlefield.len(),
            battlefield_before + 1,
            "{}: exactly one permanent entered",
            case.id
        );
        let permanent = battlefield_object_for_card(&e, 0, case.id);
        assert_eq!(
            (
                e.effective_power(permanent),
                e.effective_toughness(permanent)
            ),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
            case.id
        );
        assert!(
            e.effective_has_keyword(permanent, case.keyword),
            "{}: printed {case_keyword:?}",
            case.id,
            case_keyword = case.keyword
        );
        // The four family members each print exactly one keyword, and they are all different, so
        // the other three must be absent on every card.
        for other in [
            Keyword::Flying,
            Keyword::Vigilance,
            Keyword::Trample,
            Keyword::Deathtouch,
        ] {
            if other == case.keyword {
                continue;
            }
            assert!(
                !e.effective_has_keyword(permanent, other),
                "{}: {other:?} belongs to a different family member",
                case.id
            );
        }
        assert_eq!(
            e.state.objects.get(&permanent).expect("permanent").card_id,
            case.id,
            "{}: the permanent keeps its card identity",
            case.id
        );
        let characteristics = e.characteristics(permanent).expect("characteristics");
        assert!(characteristics.all_creature_types, "{}", case.id);
        // 205.3m sanity: a sample of subtypes the card does not print, including non-creature
        // permanent types which must NOT be granted by changeling.
        for subtype in ["Elf", "Goblin", "Wizard", "Cat"] {
            assert!(characteristics.has_type(subtype), "{}: {subtype}", case.id);
        }
        assert!(!characteristics.has_type("Artifact"), "{}", case.id);
        assert!(!characteristics.has_type("Land"), "{}", case.id);
        assert!(!characteristics.has_type("Instant"), "{}", case.id);
    }
}

#[test]
fn q96_changeling_cards_are_illegal_targets_for_a_non_elf_removal_spell() {
    // The sharpest observable consequence of 702.73: Eyeblight's Ending destroys "target creature
    // that isn't an Elf". A changeling *is* an Elf, so an actual cast must be rejected at target
    // selection — and the same spell must still resolve against an ordinary Bear, which proves the
    // rejection is the subtype predicate and not a broken spell.
    for (index, case) in changeling_cases().into_iter().enumerate() {
        let mut e = engine(96_120_000 + index as u64, "plains", "island");
        inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, gift(&case.full));
        let spell = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(spell, vec![]))
            .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
        resolve_declining_offers(&mut e);
        let changeling = battlefield_object_for_card(&e, 0, case.id);

        // Control case: an ordinary non-Elf creature is a legal target for the same spell. It is
        // controlled by the *same* player as the changeling, so the only difference between the two
        // casts is the subtype predicate: a wrong `controller: Opponent` on Eyeblight's Ending
        // cannot make the control pass and the changeling case fail for the wrong reason.
        let bear = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
        inject_card_into_hand(&mut e, 0, "eyeblights_ending");
        give_mana(
            &mut e,
            0,
            gift(&ManaGift {
                b: 1,
                c: 2,
                ..Default::default()
            }),
        );
        let ending = hand_index_for_card(&e, 0, "eyeblights_ending");
        e.apply_scenario_command(0, &cast_spell(ending, target_object(bear)))
            .unwrap_or_else(|error| {
                panic!("{}: the Bear must be a legal target: {error:?}", case.id)
            });
        resolve_declining_offers(&mut e);
        assert_eq!(
            e.state.objects[&bear].zone,
            Zone::Graveyard,
            "{}: the control case resolved",
            case.id
        );

        // The changeling is an Elf, so the same spell cannot even be cast at it.
        inject_card_into_hand(&mut e, 0, "eyeblights_ending");
        give_mana(
            &mut e,
            0,
            gift(&ManaGift {
                b: 1,
                c: 2,
                ..Default::default()
            }),
        );
        let hand_before = e.state.players[0].hand.len();
        let pool_before = pool(&e);
        let ending = hand_index_for_card(&e, 0, "eyeblights_ending");
        assert!(
            e.apply_scenario_command(0, &cast_spell(ending, target_object(changeling)))
                .is_err(),
            "{}: a changeling is an Elf and cannot be the target",
            case.id
        );
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before,
            "{}: the rejected cast leaves the card in hand",
            case.id
        );
        assert_eq!(
            pool(&e),
            pool_before,
            "{}: the rejected cast spends no mana",
            case.id
        );
        assert_eq!(
            e.state.objects[&changeling].zone,
            Zone::Battlefield,
            "{}: the changeling is still on the battlefield",
            case.id
        );
    }
}

#[test]
fn q96_changeling_cards_leave_opponents_untouched() {
    for (index, case) in changeling_cases().into_iter().enumerate() {
        let mut e = engine(96_130_000 + index as u64, "plains", "island");
        let opponent_hand = e.state.players[1].hand.len();
        let opponent_library = e.state.players[1].library.len();
        let opponent_battlefield = e.state.players[1].battlefield.len();
        give_mana(&mut e, 0, gift(&case.full));
        inject_card_into_hand(&mut e, 0, case.id);
        let spell = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(spell, vec![]))
            .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
        resolve_declining_offers(&mut e);
        assert_eq!(
            e.state.players[1].hand.len(),
            opponent_hand,
            "{}: opponent hand unchanged",
            case.id
        );
        assert_eq!(
            e.state.players[1].library.len(),
            opponent_library,
            "{}: opponent library unchanged",
            case.id
        );
        assert_eq!(
            e.state.players[1].battlefield.len(),
            opponent_battlefield,
            "{}: opponent battlefield unchanged",
            case.id
        );
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
    }
}

/// Advance the active player from precombat main to the declare-attackers step.
///
/// This is the shipped idiom (`q33_keyword_only_remnants_batch.rs`, `wall_pump_batch.rs`). Asserting
/// attack legality without it is vacuous: `selectable_attacker_ids` is only populated during
/// `DeclareAttackers`, so it is empty for every creature in any other step.
fn advance_to_declare_attackers(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main phase to beginning of combat");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes in beginning of combat");
    e.apply_scenario_command(1, &pass())
        .expect("defender passes in beginning of combat");
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::DeclareAttackers
    );
}

// ══ 03 Cycling plus printed keywords ════════════════════════════════════

struct CyclingCase {
    id: &'static str,
    full: ManaGift,
    cycling: ManaGift,
    body: (u32, u32),
    keywords: &'static [Keyword],
}

fn cycling_cases() -> Vec<CyclingCase> {
    vec![
        CyclingCase {
            id: "jungle_weaver",
            full: ManaGift {
                g: 2,
                c: 5,
                ..Default::default()
            },
            cycling: ManaGift {
                c: 2,
                ..Default::default()
            },
            body: (5, 6),
            keywords: &[Keyword::Reach],
        },
        CyclingCase {
            id: "shimmering_barrier",
            full: ManaGift {
                w: 1,
                c: 1,
                ..Default::default()
            },
            cycling: ManaGift {
                c: 2,
                ..Default::default()
            },
            body: (1, 3),
            keywords: &[Keyword::Defender, Keyword::FirstStrike],
        },
        CyclingCase {
            id: "striped_riverwinder",
            full: ManaGift {
                u: 1,
                c: 6,
                ..Default::default()
            },
            cycling: ManaGift {
                u: 1,
                ..Default::default()
            },
            body: (5, 5),
            keywords: &[Keyword::Hexproof],
        },
    ]
}

#[test]
fn q96_cycling_canary_simplest_jungle_weaver_cycles_for_two_and_draws_one() {
    let mut e = engine_with_deck(96_200_000, "forest", "island", "jungle_weaver");
    ensure_in_hand(&mut e, 0, "jungle_weaver");
    let card = e.state.players[0].hand[hand_index_for_card(&e, 0, "jungle_weaver")];
    let drawn = put_on_top_of_library(&mut e, 0, "grizzly_bears");
    let hand_before = e.state.players[0].hand.len();
    give_mana(
        &mut e,
        0,
        gift(&ManaGift {
            c: 2,
            ..Default::default()
        }),
    );
    e.apply_scenario_command(0, &hand_ability(&e, card, 0))
        .expect("activate Cycling {2}");
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Graveyard,
        "cycling discards itself as a cost"
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "the printed {{2}} was paid");
    // CR 602.2a: an activated ability goes on the stack but is never a spell. The pinned
    // 2008-10-01 ruling turns on exactly this distinction ("Effects that interact with spells ...
    // will not [interact with cycling]"), so the stack item must carry ability text.
    let stacked = e.state.stack.last().expect("cycling is on the stack");
    assert!(
        stacked.ability_text.is_some(),
        "cycling is an activated ability, not a spell (pinned 2008-10-01 ruling)"
    );
    assert_eq!(stacked.card_id, "jungle_weaver");
    resolve_declining_offers(&mut e);
    assert_eq!(
        e.state.objects[&drawn].zone,
        Zone::Hand,
        "cycling draws exactly one card"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "one card left as the cost and one entered, so the count is unchanged"
    );
}

#[test]
fn q96_cycling_canary_hardest_shimmering_barrier_keeps_defender_and_first_strike() {
    // Shimmering Barrier is the hardest member: three Oracle lines, two keywords, and the only
    // member whose keyword set includes a restriction (Defender). A test that only cycled it
    // would miss both keywords; a test that only cast it would miss cycling.
    let mut e = engine(96_201_000, "plains", "island");
    inject_card_into_hand(&mut e, 0, "shimmering_barrier");
    give_mana(
        &mut e,
        0,
        gift(&ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        }),
    );
    let spell = hand_index_for_card(&e, 0, "shimmering_barrier");
    e.apply_scenario_command(0, &cast_spell(spell, vec![]))
        .expect("cast Shimmering Barrier");
    resolve_declining_offers(&mut e);
    let permanent = battlefield_object_for_card(&e, 0, "shimmering_barrier");
    assert_eq!(
        (
            e.effective_power(permanent),
            e.effective_toughness(permanent)
        ),
        (Some(1), Some(3)),
        "printed 1/3"
    );
    assert!(
        e.effective_has_keyword(permanent, Keyword::Defender),
        "printed defender"
    );
    assert!(
        e.effective_has_keyword(permanent, Keyword::FirstStrike),
        "printed first strike"
    );
    assert!(
        !e.effective_has_keyword(permanent, Keyword::Hexproof),
        "hexproof belongs to the other family member"
    );
    // Attack legality is the observable half of Defender (CR 702.3b). A fresh permanent is
    // summoning sick as well, so clear that first and put a decoy legal attacker in play: otherwise
    // the assertion would pass for a creature with no Defender at all.
    e.state
        .objects
        .get_mut(&permanent)
        .expect("permanent")
        .summoning_sick = false;
    let decoy = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.state
        .objects
        .get_mut(&decoy)
        .expect("decoy")
        .summoning_sick = false;
    advance_to_declare_attackers(&mut e);
    let selectable = e
        .initial_response_batch()
        .legal_by_player
        .get(&0)
        .map(|legal| legal.selectable_attacker_ids.clone())
        .unwrap_or_default();
    assert!(
        selectable.contains(&decoy),
        "the decoy is a legal attacker, so the step is live and the pool is populated"
    );
    assert!(
        !selectable.contains(&permanent),
        "a defender cannot be declared as an attacker"
    );
    assert!(
        e.apply_scenario_command(0, &declare_attackers(vec![permanent]))
            .is_err(),
        "the declaration itself is rejected"
    );
}

#[test]
fn q96_cycling_cards_cycle_for_their_printed_cost_and_draw_one() {
    for (index, case) in cycling_cases().into_iter().enumerate() {
        let mut e = engine_with_deck(96_210_000 + index as u64, "forest", "island", case.id);
        ensure_in_hand(&mut e, 0, case.id);
        let card = e.state.players[0].hand[hand_index_for_card(&e, 0, case.id)];
        let drawn = put_on_top_of_library(&mut e, 0, "grizzly_bears");
        let hand_before = e.state.players[0].hand.len();
        let opponent_hand = e.state.players[1].hand.len();
        let opponent_library = e.state.players[1].library.len();
        give_mana(&mut e, 0, gift(&case.cycling));
        e.apply_scenario_command(0, &hand_ability(&e, card, 0))
            .unwrap_or_else(|error| panic!("{}: cycling: {error:?}", case.id));
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Graveyard,
            "{}: cycling discards the card as a cost",
            case.id
        );
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 0),
            "{}: the printed cycling cost was paid exactly",
            case.id
        );
        let stacked = e.state.stack.last().expect("cycling is on the stack");
        assert!(
            stacked.ability_text.is_some(),
            "{}: cycling is an activated ability, never a spell",
            case.id
        );
        assert_eq!(
            stacked.card_id, case.id,
            "{}: the ability is sourced from the card",
            case.id
        );
        resolve_declining_offers(&mut e);
        assert_eq!(
            e.state.objects[&drawn].zone,
            Zone::Hand,
            "{}: cycling draws exactly one card",
            case.id
        );
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before,
            "{}: hand size unchanged after discard and draw",
            case.id
        );
        assert_eq!(
            e.state.players[1].hand.len(),
            opponent_hand,
            "{}: the opponent does not draw",
            case.id
        );
        assert_eq!(
            e.state.players[1].library.len(),
            opponent_library,
            "{}: the opponent's library is untouched",
            case.id
        );
    }
}

#[test]
fn q96_cycling_cards_reject_cycling_outside_the_hand() {
    // CR 702.29a: cycling is a hand-zone ability, so a card on the battlefield has no activatable
    // cycling ability at all.
    for (index, case) in cycling_cases().into_iter().enumerate() {
        let mut e = engine(96_220_000 + index as u64, "forest", "island");
        let permanent = inject_permanent_on_battlefield(&mut e, 0, case.id);
        give_mana(&mut e, 0, gift(&case.cycling));
        let before = format!("{:?}", e.state);
        assert!(
            e.apply_scenario_command(0, &activate_ability_for(&e, permanent, 0, vec![]))
                .is_err(),
            "{}: a battlefield card has no cycling ability",
            case.id
        );
        assert_eq!(
            format!("{:?}", e.state),
            before,
            "{}: the rejected activation changes nothing",
            case.id
        );
    }
}

#[test]
fn q96_cycling_cards_carry_their_printed_keywords_and_body() {
    for (index, case) in cycling_cases().into_iter().enumerate() {
        let mut e = engine(96_230_000 + index as u64, "forest", "island");
        inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, gift(&case.full));
        let spell = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(spell, vec![]))
            .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}: exact cost", case.id);
        resolve_declining_offers(&mut e);
        let permanent = battlefield_object_for_card(&e, 0, case.id);
        assert_eq!(
            (
                e.effective_power(permanent),
                e.effective_toughness(permanent)
            ),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
            case.id
        );
        for keyword in case.keywords {
            assert!(
                e.effective_has_keyword(permanent, *keyword),
                "{}: printed {keyword:?}",
                case.id
            );
        }
    }
}

#[test]
fn q96_cycling_cards_leave_opponents_untouched() {
    for (index, case) in cycling_cases().into_iter().enumerate() {
        let mut e = engine(96_240_000 + index as u64, "forest", "island");
        let opponent_hand = e.state.players[1].hand.len();
        let opponent_library = e.state.players[1].library.len();
        inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, gift(&case.full));
        let spell = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(spell, vec![]))
            .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
        resolve_declining_offers(&mut e);
        assert_eq!(
            e.state.players[1].hand.len(),
            opponent_hand,
            "{}: opponent hand unchanged",
            case.id
        );
        assert_eq!(
            e.state.players[1].library.len(),
            opponent_library,
            "{}: opponent library unchanged",
            case.id
        );
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
    }
}
