//! Issue #325: Equipment that creates a creature token as it enters and attaches itself to it.
//!
//! Job select (CR 702.182a), living weapon (CR 702.92a) and For Mirrodin! (CR 702.163a) are the
//! same triggered ability with a different token: "When this Equipment enters, create a [token],
//! then attach this Equipment to it." Each card authors that ability as the shared two-step
//! Program (create the token, then attach the source to the created cohort), so the existing
//! receipt attachment owns the Doubling Season choice (CR 301.5c), the source-gone case and
//! the generation checks. Expected values below are printed Oracle values, not engine output.

use super::helpers::choose_trigger_permanent;
use crate::helpers::ScenarioCommandExt;
use crate::helpers::*;
use tricerules_cards::{CounterKind, Keyword};
use tricerules_core::{AttachmentRecipient, GameEngine, TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, AttackAssignment, ChoiceKind, CombatDefenderOption, DeclareAttackers,
    ResolutionChoiceDecision, RuledCommand, SubmitResolutionChoice, TargetRef, TargetRefKind,
};

const HERO: &str = "hero_c_1_1";
const GERM: &str = "phyrexian_germ_b_0_0";
const REBEL: &str = "rebel_r_2_2";

fn engine(seed: u64) -> GameEngine {
    engine_with_players(seed, &[0, 1])
}

fn engine_with_players(seed: u64, players: &[i32]) -> GameEngine {
    let decks = players
        .iter()
        .map(|_| deck_with("plains", &[]))
        .collect::<Vec<_>>();
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        players,
        20,
        Some(decks),
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

/// Every player passes priority once, in turn order, whatever the stack holds.
fn pass_round(e: &mut GameEngine) {
    for _ in 0..e.state.players.len() {
        let player = e.state.priority_player_id();
        e.apply_scenario_command(player, &pass())
            .expect("player passes priority");
    }
}

/// Resolve the whole stack with any number of players, answering ordering prompts.
fn resolve_stack(e: &mut GameEngine) {
    loop {
        answer_simultaneous_entry_order_in_engine_order(e);
        answer_trigger_order_in_engine_order(e);
        if e.state.stack.is_empty() {
            break;
        }
        for _ in 0..e.state.players.len() {
            if e.state.stack.is_empty() {
                break;
            }
            let player = e.state.priority_player_id();
            e.apply_scenario_command(player, &pass())
                .expect("player passes priority");
        }
    }
}

/// Cast `card` from P1's hand and resolve the spell and its entry trigger. Returns the Equipment
/// and the creature it ended up attached to.
fn cast_equipment(e: &mut GameEngine, card: &str) -> (u32, u32) {
    inject_card_into_hand(e, 0, card);
    grant_pool(e, 0);
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    resolve_stack(e);
    let equipment = battlefield_object_for_card(e, 0, card);
    let Some(AttachmentRecipient::Object(creature)) = e.state.objects[&equipment].attached_to
    else {
        panic!("{card} is attached to the creature its entry trigger created");
    };
    (equipment, creature)
}

/// Move `equipment` onto a fresh, untapped, non-summoning-sick Grizzly Bears through its printed
/// Equip ability, paid from a full pool.
fn equip_to_bears(e: &mut GameEngine, equipment: u32) -> u32 {
    let bears = inject_creature_on_battlefield(e, 0, "grizzly_bears");
    grant_pool(e, 0);
    apply_ability(e, 0, equipment, 0, target_object(bears)).expect("activate Equip");
    resolve_stack(e);
    assert_eq!(
        e.state.objects[&equipment].attached_to,
        Some(AttachmentRecipient::Object(bears))
    );
    bears
}

/// From main phase 1, attack with `attacker` alone and resolve the attack triggers.
fn attack_with(e: &mut GameEngine, attacker: u32) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_round(e);
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    e.apply_scenario_command(0, &attack_player_one(e, attacker))
        .expect("declare the attacker");
    resolve_stack(e);
}

/// Attack P2 with one creature; with more than two players the defender must be named.
fn attack_player_one(e: &GameEngine, attacker: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::DeclareAttackers(DeclareAttackers {
            assignments: vec![AttackAssignment {
                attacker_object_id: attacker,
                attacker_zone_change_generation: e
                    .state
                    .zone_change_generation
                    .get(&attacker)
                    .copied()
                    .unwrap_or(0),
                defender: Some(TargetRef {
                    object_id: e.state.players[1].id as u32,
                    kind: TargetRefKind::Player as i32,
                    ..Default::default()
                }),
                defending_player_id: e.state.players[1].id,
                ..Default::default()
            }],
        })),
    }
}

/// From the declare attackers step with an empty stack, let the attack go unblocked and deal its
/// combat damage, resolving any combat damage triggers.
fn finish_unblocked_combat(e: &mut GameEngine) {
    while e.state.turn_step != TurnStep::CombatDamage {
        pass_round(e);
    }
    resolve_stack(e);
}

fn cast_and_resolve_noncreature(e: &mut GameEngine, card: &str, targets: Vec<u32>) {
    inject_card_into_hand(e, 0, card);
    grant_pool(e, 0);
    let slot = hand_index_for_card(e, 0, card);
    let targets = targets.into_iter().flat_map(target_object).collect();
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    resolve_stack(e);
}

struct EntryCase {
    card: &'static str,
    token: &'static str,
    power: u32,
    toughness: u32,
    added_type: Option<&'static str>,
    keywords: &'static [Keyword],
}

fn entry_cases() -> Vec<EntryCase> {
    let case = |card, token, power, toughness, added_type, keywords| EntryCase {
        card,
        token,
        power,
        toughness,
        added_type,
        keywords,
    };
    vec![
        // Job select: a 1/1 colorless Hero.
        case("monks_fist", HERO, 2, 1, Some("Monk"), &[]),
        case("warriors_sword", HERO, 4, 3, Some("Warrior"), &[]),
        case("bards_bow", HERO, 3, 3, Some("Bard"), &[Keyword::Reach]),
        case(
            "samurais_katana",
            HERO,
            3,
            3,
            Some("Samurai"),
            &[Keyword::Trample, Keyword::Haste],
        ),
        case("paladins_arms", HERO, 3, 2, Some("Knight"), &[]),
        // During its controller's turn the Lance also grants flying (checked separately).
        case(
            "dragoons_lance",
            HERO,
            2,
            1,
            Some("Knight"),
            &[Keyword::Flying],
        ),
        // +2/+2 for each artifact you control: only the Arsenal itself.
        case("machinists_arsenal", HERO, 3, 3, Some("Artificer"), &[]),
        case("thiefs_knife", HERO, 2, 2, Some("Rogue"), &[]),
        case("white_mages_staff", HERO, 2, 2, Some("Cleric"), &[]),
        case("black_mages_rod", HERO, 2, 1, Some("Wizard"), &[]),
        case("red_mages_rapier", HERO, 1, 1, Some("Wizard"), &[]),
        case("sages_nouliths", HERO, 2, 1, Some("Cleric"), &[]),
        case("dark_knights_greatsword", HERO, 4, 1, Some("Knight"), &[]),
        case("astrologians_planisphere", HERO, 1, 1, Some("Wizard"), &[]),
        case("ninjas_blades", HERO, 2, 2, Some("Ninja"), &[]),
        case("summoners_grimoire", HERO, 1, 1, Some("Shaman"), &[]),
        // Living weapon: a 0/0 black Phyrexian Germ.
        case("flayer_husk", GERM, 1, 1, None, &[]),
        case("sickleslicer", GERM, 2, 2, None, &[]),
        case("skinwing", GERM, 2, 2, None, &[Keyword::Flying]),
        case(
            "batterbone",
            GERM,
            1,
            1,
            None,
            &[Keyword::Vigilance, Keyword::Lifelink],
        ),
        case("mandibular_kite", GERM, 1, 1, None, &[Keyword::Flying]),
        case("necropouncer", GERM, 3, 1, None, &[Keyword::Haste]),
        case("strandwalker", GERM, 2, 4, None, &[Keyword::Reach]),
        case("colossal_dreadmask", GERM, 6, 6, None, &[Keyword::Trample]),
        case("drossclaw", GERM, 1, 1, None, &[]),
        // For Mirrodin!: a 2/2 red Rebel.
        case("mirran_bardiche", REBEL, 4, 3, None, &[Keyword::Vigilance]),
        case(
            "sylvok_battle-chair",
            REBEL,
            6,
            6,
            None,
            &[Keyword::Trample],
        ),
        case("goldwardens_helm", REBEL, 2, 3, None, &[]),
        case(
            "dragonwing_glider",
            REBEL,
            4,
            4,
            None,
            &[Keyword::Flying, Keyword::Haste],
        ),
        case("vulshok_splitter", REBEL, 4, 2, None, &[]),
        case("barbed_batterfist", REBEL, 3, 1, None, &[]),
        case(
            "hexgold_halberd",
            REBEL,
            2,
            2,
            None,
            &[Keyword::FirstStrike, Keyword::Trample],
        ),
    ]
}

#[test]
fn issue_325_each_equipment_creates_its_token_and_attaches_to_it() {
    for (index, case) in entry_cases().into_iter().enumerate() {
        let mut e = engine(325_000 + index as u64);
        let (equipment, creature) = cast_equipment(&mut e, case.card);
        let card = case.card;

        let tokens = battlefield_token_oids(&e, 0, case.token);
        assert_eq!(tokens, vec![creature], "{card}: exactly one {}", case.token);
        assert!(e.state.objects[&creature].is_token(), "{card}");
        assert_eq!(e.state.objects[&creature].controller, 0, "{card}");
        assert_eq!(
            e.state.objects[&equipment].zone,
            Zone::Battlefield,
            "{card}"
        );
        assert_eq!(
            (e.effective_power(creature), e.effective_toughness(creature)),
            (Some(case.power), Some(case.toughness)),
            "{card}: equipped token P/T"
        );
        let characteristics = e.characteristics(creature).expect("equipped token");
        if let Some(added) = case.added_type {
            assert!(characteristics.has_type(added), "{card}: is a {added}");
        }
        for keyword in case.keywords {
            assert!(
                characteristics.has_keyword(*keyword),
                "{card}: has {keyword:?}"
            );
        }
        assert!(e.state.stack.is_empty(), "{card}: nothing left to resolve");
        assert!(e.state.pending_resolution.is_none(), "{card}");
    }
}

#[test]
fn issue_325_tokens_have_their_printed_characteristics() {
    use tricerules_cards::Color;
    let registry = tricerules_cards::registry::global();
    for (token, name, types, color, size) in [
        (
            GERM,
            "Phyrexian Germ",
            &["Creature", "Phyrexian", "Germ"][..],
            Some(Color::Black),
            (0, 0),
        ),
        (
            REBEL,
            "Rebel",
            &["Creature", "Rebel"][..],
            Some(Color::Red),
            (2, 2),
        ),
        (HERO, "Hero", &["Creature", "Hero"][..], None, (1, 1)),
    ] {
        assert!(registry.is_token(token), "{token} is a registered token");
        let face = registry.get(token).expect("token").primary_face();
        assert_eq!(face.name, name);
        assert_eq!(face.types, types);
        // A colorless token overrides its colors with none (CR 111.4, 105.2c).
        assert_eq!(
            face.colors_override,
            Some(color.map(|color| vec![color]).unwrap_or_default())
        );
        assert_eq!((face.power, face.toughness), (Some(size.0), Some(size.1)));
    }
}

/// CR 301.5c and the living weapon ruling: with two Germs, the Equipment is attached to one of
/// them, chosen by its controller. The 0/0 Germs both survive until the choice is made, because
/// state-based actions are not checked while the ability resolves (CR 704.3); afterward the
/// unequipped Germ dies.
#[test]
fn issue_325_doubled_germs_wait_for_the_attachment_choice_then_the_other_one_dies() {
    let mut e = engine(325_100);
    inject_permanent_on_battlefield(&mut e, 0, "doubling_season");
    inject_card_into_hand(&mut e, 0, "flayer_husk");
    grant_pool(&mut e, 0);
    let slot = hand_index_for_card(&e, 0, "flayer_husk");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Flayer Husk");
    pass_both_players(&mut e);
    assert_eq!(e.state.stack.len(), 1, "the living weapon trigger waits");
    let first = e.state.priority_player_id();
    let second = if first == 0 { 1 } else { 0 };
    e.apply_scenario_command(first, &pass())
        .expect("first pass");
    let resolved = e
        .apply_scenario_command(second, &pass())
        .expect("resolve the living weapon trigger");
    let resolved = answer_simultaneous_entry_order_in_engine_order(&mut e)
        .last()
        .map(|(_, _, batch)| batch.clone())
        .unwrap_or(resolved);

    let mut germs = battlefield_token_oids(&e, 0, GERM);
    germs.sort_unstable();
    assert_eq!(
        germs.len(),
        2,
        "both 0/0 Germs are still on the battlefield"
    );
    let choice = find_resolution_choice(&resolved).expect("choose the Germ to equip");
    assert_eq!(choice.choice_kind(), ChoiceKind::PermanentObjects);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (1, 1));
    assert_eq!(choice.candidate_object_ids, germs);

    let chosen = germs[1];
    e.apply_scenario_command(0, &submit_resolution_choice(vec![chosen]))
        .expect("equip the second Germ");
    resolve_stack(&mut e);
    let husk = battlefield_object_for_card(&e, 0, "flayer_husk");
    assert_eq!(
        e.state.objects[&husk].attached_to,
        Some(AttachmentRecipient::Object(chosen))
    );
    assert_eq!(battlefield_token_oids(&e, 0, GERM), vec![chosen]);
    assert_eq!(
        (e.effective_power(chosen), e.effective_toughness(chosen)),
        (Some(1), Some(1))
    );
}

/// Rulings: if the Equipment is gone when the trigger resolves, the token is still created and
/// nothing is attached; a Germ then dies as a 0/0 while a Hero survives.
#[test]
fn issue_325_tokens_are_created_unequipped_when_the_equipment_left_first() {
    for (index, (card, token, survives)) in [
        ("flayer_husk", GERM, false),
        ("monks_fist", HERO, true),
        ("vulshok_splitter", REBEL, true),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(325_200 + index as u64);
        inject_card_into_hand(&mut e, 0, card);
        grant_pool(&mut e, 0);
        let slot = hand_index_for_card(&e, 0, card);
        e.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .expect("cast the Equipment");
        pass_both_players(&mut e);
        assert_eq!(e.state.stack.len(), 1, "{card}: the entry trigger waits");
        let equipment = battlefield_object_for_card(&e, 0, card);
        // Direct state fixture: the Equipment leaves before its trigger resolves.
        move_permanent_to_graveyard(&mut e, 0, equipment);
        resolve_stack(&mut e);

        let created = battlefield_token_oids(&e, 0, token);
        assert_eq!(created.len(), usize::from(survives), "{card}");
        assert!(e.state.objects[&equipment].attached_to.is_none(), "{card}");
        assert!(e.state.pending_resolution.is_none(), "{card}");
    }
}

/// Living weapon ruling: moving the Equipment off the Germ leaves a 0/0 that dies.
#[test]
fn issue_325_equipping_another_creature_kills_the_germ() {
    let mut e = engine(325_300);
    let (husk, germ) = cast_equipment(&mut e, "flayer_husk");
    let bears = equip_to_bears(&mut e, husk);
    assert!(
        !e.state.players[0].battlefield.contains(&germ),
        "the unequipped 0/0 Germ died"
    );
    assert!(battlefield_token_oids(&e, 0, GERM).is_empty());
    assert_eq!(
        (e.effective_power(bears), e.effective_toughness(bears)),
        (Some(3), Some(3))
    );
}

/// CR 702.21a: the equipped creature has ward {1}. An opponent's spell that targets it is
/// countered unless that opponent pays {1}; its own controller's spells don't trigger it.
#[test]
fn issue_325_paladins_arms_gives_the_equipped_creature_ward_one() {
    let mut e = engine(325_400);
    let (_arms, hero) = cast_equipment(&mut e, "paladins_arms");

    // The controller's own spell does not trigger ward.
    inject_card_into_hand(&mut e, 0, "shock");
    grant_pool(&mut e, 0);
    let shock = hand_index_for_card(&e, 0, "shock");
    e.apply_scenario_command(0, &cast_spell(shock, target_object(hero)))
        .expect("P1 shocks its own Hero");
    assert_eq!(e.state.stack.len(), 1, "no ward trigger for its controller");
    e.state.stack.clear();

    // Hand priority to P2 on P1's turn with an instant targeting the Hero.
    end_active_turn(&mut e, 0);
    resolve_cleanup_discards_if_any(&mut e);
    assert_eq!(e.state.active_player_id(), 1);
    inject_card_into_hand(&mut e, 1, "unsummon");
    give_mana(
        &mut e,
        1,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let unsummon = hand_index_for_card(&e, 1, "unsummon");
    let spell = e.state.players[1].hand[unsummon];
    e.apply_scenario_command(1, &cast_spell(unsummon, target_object(hero)))
        .expect("P2 targets the warded Hero");
    assert_eq!(e.state.stack.len(), 2, "ward triggers above Unsummon");
    assert!(e.state.stack.last().expect("ward").is_triggered);
    pass_both_players(&mut e);
    let pending = e.state.pending_resolution.as_ref().expect("ward payment");
    assert_eq!(pending.presentation.choice_kind, ChoiceKind::ManaPayment);
    assert_eq!(
        pending
            .continuation
            .mana_payment()
            .expect("mana payment")
            .generic_mana_cost,
        1,
        "ward {{1}}"
    );
    e.apply_scenario_command(
        1,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    )
    .expect("P2 declines to pay");
    assert!(!e.state.stack.iter().any(|item| item.id == spell));
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&hero].zone, Zone::Battlefield);
}

/// Dragoon's Lance: flying only during its controller's turn.
#[test]
fn issue_325_dragoons_lance_grants_flying_only_during_your_turn() {
    let mut e = engine(325_500);
    let (_lance, hero) = cast_equipment(&mut e, "dragoons_lance");
    assert!(e.effective_has_keyword(hero, Keyword::Flying));
    end_active_turn(&mut e, 0);
    resolve_cleanup_discards_if_any(&mut e);
    assert_eq!(e.state.active_player_id(), 1);
    assert!(!e.effective_has_keyword(hero, Keyword::Flying));
    assert_eq!(
        (e.effective_power(hero), e.effective_toughness(hero)),
        (Some(2), Some(1)),
        "the +1/+0 still applies"
    );
}

/// Hexgold Halberd: first strike and trample only during its controller's turn.
#[test]
fn issue_325_hexgold_halberd_grants_first_strike_and_trample_only_during_your_turn() {
    let mut e = engine(325_510);
    let (_halberd, rebel) = cast_equipment(&mut e, "hexgold_halberd");
    end_active_turn(&mut e, 0);
    resolve_cleanup_discards_if_any(&mut e);
    assert!(!e.effective_has_keyword(rebel, Keyword::FirstStrike));
    assert!(!e.effective_has_keyword(rebel, Keyword::Trample));
}

/// Machinist's Arsenal: +2/+2 for each artifact its controller controls.
#[test]
fn issue_325_machinists_arsenal_scales_with_artifacts_you_control() {
    let mut e = engine(325_600);
    let (_arsenal, hero) = cast_equipment(&mut e, "machinists_arsenal");
    inject_permanent_on_battlefield(&mut e, 0, "ornithopter");
    inject_permanent_on_battlefield(&mut e, 1, "memnite");
    assert_eq!(
        (e.effective_power(hero), e.effective_toughness(hero)),
        (Some(5), Some(5)),
        "two artifacts you control; the opponent's Memnite doesn't count"
    );
}

/// Dark Knight's Greatsword: Equip—Pay 3 life, activated only once each turn.
#[test]
fn issue_325_dark_knights_greatsword_equips_for_three_life_once_each_turn() {
    let mut e = engine(325_700);
    let (sword, _hero) = cast_equipment(&mut e, "dark_knights_greatsword");
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.state.players[0].mana_pool.ordinary_mut().white = 0;
    apply_ability(&mut e, 0, sword, 0, target_object(bears)).expect("Equip by paying life");
    resolve_stack(&mut e);
    assert_eq!(e.state.players[0].life, 17);
    assert_eq!(
        e.state.objects[&sword].attached_to,
        Some(AttachmentRecipient::Object(bears))
    );
    let other = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    assert!(
        apply_ability(&mut e, 0, sword, 0, target_object(other)).is_err(),
        "only once each turn"
    );
    assert_eq!(e.state.players[0].life, 17);
}

/// Thief's Knife: "Whenever this creature deals combat damage to a player, draw a card."
#[test]
fn issue_325_thiefs_knife_draws_on_combat_damage_to_a_player() {
    let mut e = engine(325_800);
    let (knife, _hero) = cast_equipment(&mut e, "thiefs_knife");
    let bears = equip_to_bears(&mut e, knife);
    let hand = e.state.players[0].hand.len();
    attack_with(&mut e, bears);
    finish_unblocked_combat(&mut e);
    assert_eq!(e.state.players[1].life, 17, "a 3/3 Rogue Bears");
    assert_eq!(e.state.players[0].hand.len(), hand + 1);
}

/// White Mage's Staff: "Whenever this creature attacks, you gain 1 life."
#[test]
fn issue_325_white_mages_staff_gains_one_life_on_attack() {
    let mut e = engine(325_810);
    let (staff, _hero) = cast_equipment(&mut e, "white_mages_staff");
    let bears = equip_to_bears(&mut e, staff);
    attack_with(&mut e, bears);
    assert_eq!(e.state.players[0].life, 21);
}

/// Drossclaw: "Whenever equipped creature attacks, each opponent loses 1 life."
#[test]
fn issue_325_drossclaw_drains_each_opponent_when_the_equipped_creature_attacks() {
    let mut e = engine_with_players(325_820, &[0, 1, 2]);
    let (claw, _germ) = cast_equipment(&mut e, "drossclaw");
    let bears = equip_to_bears(&mut e, claw);
    attack_with(&mut e, bears);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 19);
    assert_eq!(e.state.players[2].life, 19);
}

/// Sage's Nouliths: "Whenever this creature attacks, untap target attacking creature."
#[test]
fn issue_325_sages_nouliths_untaps_target_attacking_creature() {
    let mut e = engine(325_830);
    let (nouliths, _hero) = cast_equipment(&mut e, "sages_nouliths");
    let bears = equip_to_bears(&mut e, nouliths);
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![bears]))
        .expect("attack");
    assert!(e.state.objects[&bears].tapped, "attacking taps it");
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "the granted attack trigger"
    );
    let untargetable = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    assert!(
        e.apply_scenario_command(0, &choose_trigger_permanent(untargetable))
            .is_err(),
        "a creature that isn't attacking is not a legal target"
    );
    e.apply_scenario_command(0, &choose_trigger_permanent(bears))
        .expect("target the attacking Bears");
    resolve_stack(&mut e);
    assert!(!e.state.objects[&bears].tapped);
}

/// Black Mage's Rod: "Whenever you cast a noncreature spell, this creature deals 1 damage to
/// each opponent."
#[test]
fn issue_325_black_mages_rod_pings_each_opponent_on_noncreature_spells() {
    let mut e = engine_with_players(325_840, &[0, 1, 2]);
    let (_rod, _hero) = cast_equipment(&mut e, "black_mages_rod");
    cast_and_resolve_noncreature(&mut e, "divination", vec![]);
    assert_eq!(e.state.players[1].life, 19);
    assert_eq!(e.state.players[2].life, 19);
    assert_eq!(
        e.state.players[0].life, 20,
        "its controller is not an opponent"
    );
}

/// Red Mage's Rapier: "Whenever you cast a noncreature spell, this creature gets +2/+0 until
/// end of turn."
#[test]
fn issue_325_red_mages_rapier_pumps_on_noncreature_spells() {
    let mut e = engine(325_850);
    let (_rapier, hero) = cast_equipment(&mut e, "red_mages_rapier");
    cast_and_resolve_noncreature(&mut e, "divination", vec![]);
    assert_eq!(
        (e.effective_power(hero), e.effective_toughness(hero)),
        (Some(3), Some(1))
    );
    end_active_turn(&mut e, 0);
    resolve_cleanup_discards_if_any(&mut e);
    assert_eq!(e.effective_power(hero), Some(1), "until end of turn");
}

/// Astrologian's Planisphere: a +1/+1 counter whenever you cast a noncreature spell and whenever
/// you draw your third card each turn.
#[test]
fn issue_325_astrologians_planisphere_counts_noncreature_spells_and_the_third_draw() {
    let mut e = engine(325_860);
    let (_planisphere, hero) = cast_equipment(&mut e, "astrologians_planisphere");
    let drawn = e.state.turn_history.current.player(0).cards_drawn;
    assert!(drawn < 2, "fixture starts before the second draw: {drawn}");
    // Two Divinations: two noncreature casts and four draws, crossing the third draw once.
    cast_and_resolve_noncreature(&mut e, "divination", vec![]);
    cast_and_resolve_noncreature(&mut e, "divination", vec![]);
    assert_eq!(
        e.state.objects[&hero].counter_count(CounterKind::PlusOnePlusOne),
        3
    );
}

/// Attack player 1 with an equipped Grizzly Bears and stop at the discard Ninja's Blades asks for.
fn ninjas_blades_discard_prompt(e: &mut GameEngine) {
    let (blades, _hero) = cast_equipment(e, "ninjas_blades");
    let bears = equip_to_bears(e, blades);
    attack_with(e, bears);
    while e.state.turn_step != TurnStep::CombatDamage {
        pass_round(e);
    }
    assert_eq!(e.state.stack.len(), 1, "one combat damage trigger");
    pass_round(e);
}

/// Ninja's Blades: "That player" is the player who was dealt the damage, not every opponent and
/// not the discarding controller.
#[test]
fn issue_325_ninjas_blades_drains_only_the_damaged_player() {
    let mut e = engine_with_players(325_870, &[0, 1, 2]);
    inject_card_into_hand(&mut e, 0, "divination");
    ninjas_blades_discard_prompt(&mut e);
    let divination = e.state.players[0]
        .hand
        .iter()
        .copied()
        .find(|id| e.state.objects[id].card_id == "divination")
        .expect("Divination in hand");
    e.apply_scenario_command(0, &submit_resolution_choice(vec![divination]))
        .expect("discard Divination");
    assert_eq!(e.state.objects[&divination].zone, Zone::Graveyard);
    let life = |player: usize| e.state.players[player].life;
    // 20 - 3 combat damage - 3 for Divination's mana value.
    assert_eq!((life(0), life(1), life(2)), (20, 14, 20));
}

/// CR 800.4a: the damaged player left while the discard was being chosen, so nobody loses life.
#[test]
fn issue_325_ninjas_blades_ignores_a_damaged_player_who_left() {
    let mut e = engine_with_players(325_875, &[0, 1, 2]);
    let divination = inject_card_into_hand(&mut e, 0, "divination");
    ninjas_blades_discard_prompt(&mut e);
    e.apply_scenario_command(1, &concede())
        .expect("the damaged player concedes");
    e.apply_scenario_command(0, &submit_resolution_choice(vec![divination]))
        .expect("discard Divination");
    assert!(e.state.stack.is_empty() && e.state.pending_resolution.is_none());
    let life = |player: usize| e.state.players[player].life;
    assert_eq!((life(0), life(1), life(2)), (20, 17, 20));
}

/// CR 701.9c: a card Library of Leng puts on top of the library unrevealed has undefined
/// characteristics, so no life is lost. Discarded to the graveyard instead, it counts.
#[test]
fn issue_325_ninjas_blades_reads_no_mana_value_from_a_hidden_discard() {
    for (hidden, expected_life) in [(true, 17), (false, 14)] {
        let mut e = engine(325_880);
        inject_permanent_on_battlefield(&mut e, 0, "library_of_leng");
        let divination = inject_card_into_hand(&mut e, 0, "divination");
        ninjas_blades_discard_prompt(&mut e);
        let batch = e
            .apply_scenario_command(0, &submit_resolution_choice(vec![divination]))
            .expect("choose Divination");
        assert_eq!(
            find_resolution_choice(&batch)
                .expect("Library of Leng destination")
                .choice_kind(),
            ChoiceKind::PrivateReplacement
        );
        e.apply_scenario_command(0, &submit_resolution_choice(vec![u32::from(hidden)]))
            .expect("choose the destination");
        let zone = if hidden {
            Zone::Library
        } else {
            Zone::Graveyard
        };
        assert_eq!(e.state.objects[&divination].zone, zone);
        assert!(e.state.stack.is_empty() && e.state.pending_resolution.is_none());
        assert_eq!(e.state.players[1].life, expected_life, "hidden: {hidden}");
    }
}

/// Attack player 1 with an equipped Grizzly Bears and choose `card` for Summoner's Grimoire.
fn grimoire_puts(e: &mut GameEngine, card: u32) -> tricerules_proto::ruled::v1::RuledEventBatch {
    let (grimoire, _hero) = cast_equipment(e, "summoners_grimoire");
    let bears = equip_to_bears(e, grimoire);
    attack_with_open_trigger(e, bears);
    pass_round(e);
    e.apply_scenario_command(0, &submit_resolution_choice(vec![card]))
        .expect("choose the card")
}

fn attack_with_open_trigger(e: &mut GameEngine, attacker: u32) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_round(e);
    e.apply_scenario_command(0, &attack_player_one(e, attacker))
        .expect("declare the attacker");
    assert_eq!(e.state.stack.len(), 1, "one attack trigger");
}

/// CR 508.4: the enchantment creature's controller chooses which player it enters attacking, and
/// needn't choose the one the equipped creature attacks. The prompt doesn't name the card, which
/// is still in hand.
#[test]
fn issue_325_summoners_grimoire_chooses_what_the_enchantment_creature_attacks() {
    let mut e = engine_with_players(325_890, &[0, 1, 2]);
    let entrant = inject_card_into_hand(&mut e, 0, "hero_of_the_nyxborn");
    let batch = grimoire_puts(&mut e, entrant);
    let prompt = find_resolution_choice(&batch).expect("defender choice");
    assert_eq!(prompt.choice_kind(), ChoiceKind::AttackingTokenDefender);
    assert_eq!(prompt.deciding_player_id, 0);
    assert!(!prompt.prompt_text.contains("Nyxborn"), "{prompt:?}");
    assert_eq!(e.state.objects[&entrant].zone, Zone::Hand, "not yet");
    let option = prompt
        .combat_defender_options
        .iter()
        .find(|option| option.defending_player_id == 2)
        .copied()
        .expect("player 2 can be attacked");
    let submit = |option: CombatDefenderOption| RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            chosen_combat_defender: Some(option),
            ..Default::default()
        })),
    };
    let own = CombatDefenderOption {
        defending_player_id: 0,
        ..option
    };
    assert!(e.apply_scenario_command(0, &submit(own)).is_err());
    assert!(e.state.pending_resolution.is_some(), "prompt is kept");

    e.apply_scenario_command(0, &submit(option))
        .expect("attack player 2");
    assert_eq!(e.state.objects[&entrant].zone, Zone::Battlefield);
    assert!(e.state.objects[&entrant].tapped);
    // Only its enters trigger (a Human Soldier token) is waiting.
    assert_eq!(e.state.stack.len() + e.state.pending_triggers.len(), 1);
    finish_unblocked_combat(&mut e);
    let life = |player: usize| e.state.players[player].life;
    assert_eq!((life(1), life(2)), (18, 18));
}

/// A creature that isn't an enchantment enters without asking what it attacks.
#[test]
fn issue_325_summoners_grimoire_other_creatures_do_not_attack() {
    let mut e = engine_with_players(325_900, &[0, 1, 2]);
    let entrant = inject_card_into_hand(&mut e, 0, "grizzly_bears");
    grimoire_puts(&mut e, entrant);
    assert!(e.state.pending_resolution.is_none());
    assert_eq!(e.state.objects[&entrant].zone, Zone::Battlefield);
    assert!(!e.state.objects[&entrant].tapped);
    let combat = e.state.combat.as_ref().expect("combat");
    assert!(!combat.attacking.contains(&entrant));
}

/// CR 800.4a: a defender who leaves while the choice is open can't be chosen; another still can.
#[test]
fn issue_325_summoners_grimoire_cannot_attack_a_player_who_left() {
    let mut e = engine_with_players(325_910, &[0, 1, 2]);
    let entrant = inject_card_into_hand(&mut e, 0, "nyleas_forerunner");
    let batch = grimoire_puts(&mut e, entrant);
    let options = find_resolution_choice(&batch)
        .expect("defender choice")
        .combat_defender_options;
    let submit = |player: i32| RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            chosen_combat_defender: options
                .iter()
                .find(|option| option.defending_player_id == player)
                .copied(),
            ..Default::default()
        })),
    };
    e.apply_scenario_command(2, &concede())
        .expect("player 2 leaves");
    assert!(e.apply_scenario_command(0, &submit(2)).is_err());
    assert_eq!(e.state.objects[&entrant].zone, Zone::Hand);
    e.apply_scenario_command(0, &submit(1))
        .expect("attack player 1");
    assert!(e.state.objects[&entrant].tapped);
    let combat = e.state.combat.as_ref().expect("combat");
    assert_eq!(combat.attack_assignments[&entrant].defending_player, 1);
}
