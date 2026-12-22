//! Registry conformance for issue #482: cards that deal damage to players and permanents in one
//! event (CR 120.2b, 120.4) use a single `DamageAll` with `and_players`. Names, costs, numbers
//! and scopes are printed data; each fingerprint is SHA-256 of the exact pinned Oracle text.
use tricerules_cards::primitives::{
    AbilityCost, Amount, EffectContext, Keyword, MassPlayerSet, PermanentTypeFilter,
    PlayerRecipient, SpellEffectKind, TargetKind, TriggerCondition,
};
use tricerules_cards::{registry, Layout};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Carrier {
    Spell,
    EntersTrigger,
    ActivatedForB,
}

struct Card {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    supertypes: &'static [&'static str],
    types: &'static [&'static str],
    power_toughness: Option<(i32, i32)>,
    keywords: &'static [Keyword],
    carrier: Carrier,
    amount: u32,
    /// Controllers of the damaged permanents, and the damaged players.
    scope: MassPlayerSet,
    planeswalkers: bool,
    fingerprint: &'static str,
}

const CARDS: &[Card] = &[
    Card {
        id: "tectonic_hazard",
        name: "Tectonic Hazard",
        mana_cost: "{R}",
        supertypes: &[],
        types: &["Sorcery"],
        power_toughness: None,
        keywords: &[],
        carrier: Carrier::Spell,
        amount: 1,
        scope: MassPlayerSet::Opponents,
        planeswalkers: false,
        fingerprint: "cd783d68bf4f9a4d2c8aa131cdb411b8ca5f62374d80f634b56369952a66a649",
    },
    Card {
        id: "end_the_festivities",
        name: "End the Festivities",
        mana_cost: "{R}",
        supertypes: &[],
        types: &["Sorcery"],
        power_toughness: None,
        keywords: &[],
        carrier: Carrier::Spell,
        amount: 1,
        scope: MassPlayerSet::Opponents,
        planeswalkers: true,
        fingerprint: "b9cd1e9da7deb786d187f69665bc3326a2ee49f76c3e0c26fde8cbc42fd425f0",
    },
    Card {
        id: "goblin_chainwhirler",
        name: "Goblin Chainwhirler",
        mana_cost: "{R}{R}{R}",
        supertypes: &[],
        types: &["Creature", "Goblin", "Warrior"],
        power_toughness: Some((3, 3)),
        keywords: &[Keyword::FirstStrike],
        carrier: Carrier::EntersTrigger,
        amount: 1,
        scope: MassPlayerSet::Opponents,
        planeswalkers: true,
        fingerprint: "f2d09b170536e30902f75d086d39a372f59fb1987b53677c55e36e30f7c98b4b",
    },
    Card {
        id: "khan,_despot_by_design",
        name: "Khan, Despot by Design",
        mana_cost: "{4}{R}",
        supertypes: &["Legendary"],
        types: &["Creature", "Human", "Rogue"],
        power_toughness: Some((5, 4)),
        keywords: &[Keyword::Trample],
        carrier: Carrier::EntersTrigger,
        amount: 1,
        scope: MassPlayerSet::Opponents,
        planeswalkers: false,
        fingerprint: "f5c39e6e3d178e7c33354d9fb2fabb949a67908555e4cfabba8b66001908d06d",
    },
    Card {
        id: "inferno",
        name: "Inferno",
        mana_cost: "{5}{R}{R}",
        supertypes: &[],
        types: &["Instant"],
        power_toughness: None,
        keywords: &[],
        carrier: Carrier::Spell,
        amount: 6,
        scope: MassPlayerSet::All,
        planeswalkers: false,
        fingerprint: "24f5d9209c404186dcd233752193c0d6f3b7cf8e37863c991707437dd75e7748",
    },
    Card {
        id: "magma_giant",
        name: "Magma Giant",
        mana_cost: "{5}{R}{R}",
        supertypes: &[],
        types: &["Creature", "Giant"],
        power_toughness: Some((5, 5)),
        keywords: &[],
        carrier: Carrier::EntersTrigger,
        amount: 2,
        scope: MassPlayerSet::All,
        planeswalkers: false,
        fingerprint: "8244d2ec1476981d5bbf3b4ae96c33b5579faee3331c695081e3c69ca28eaca4",
    },
    Card {
        id: "pestilence_demon",
        name: "Pestilence Demon",
        mana_cost: "{5}{B}{B}{B}",
        supertypes: &[],
        types: &["Creature", "Demon"],
        power_toughness: Some((7, 6)),
        keywords: &[Keyword::Flying],
        carrier: Carrier::ActivatedForB,
        amount: 1,
        scope: MassPlayerSet::All,
        planeswalkers: false,
        fingerprint: "f1d2296d2908ba324ae72c51da33fd9e977acf36dfa01a41bbd3b20142100389",
    },
    Card {
        id: "thrashing_wumpus",
        name: "Thrashing Wumpus",
        mana_cost: "{3}{B}{B}",
        supertypes: &[],
        types: &["Creature", "Beast"],
        power_toughness: Some((3, 3)),
        keywords: &[],
        carrier: Carrier::ActivatedForB,
        amount: 1,
        scope: MassPlayerSet::All,
        planeswalkers: false,
        fingerprint: "4bfb67f130e6726507da98af3be676ee3f1044a5adb5ceb48f92d31577926a4f",
    },
];

fn assert_one_batch(card: &Card, effect: &[SpellEffectKind]) {
    let [SpellEffectKind::DamageAll {
        amount,
        players,
        kind,
        and_players,
    }] = effect
    else {
        panic!("{}: one damage batch, got {effect:?}", card.id);
    };
    assert_eq!(
        amount,
        &Amount::Fixed(card.amount),
        "{}: printed amount",
        card.id
    );
    assert_eq!(
        players, &card.scope,
        "{}: damaged permanents' controllers",
        card.id
    );
    assert_eq!(
        and_players,
        &Some(card.scope),
        "{}: damaged players",
        card.id
    );
    if card.planeswalkers {
        let alternatives = kind.any_of.as_deref().expect("creature or planeswalker");
        assert_eq!(alternatives.len(), 2, "{}", card.id);
        assert_eq!(alternatives[0].kind, TargetKind::Creature, "{}", card.id);
        assert_eq!(
            alternatives[1].permanent_types,
            [PermanentTypeFilter::Planeswalker],
            "{}",
            card.id
        );
    } else {
        assert_eq!(kind.kind, TargetKind::Creature, "{}: creatures", card.id);
        assert!(kind.any_of.is_none(), "{}: creatures only", card.id);
    }
}

#[test]
fn issue_482_cards_map_one_damage_batch() {
    let registry = registry::global();
    for card in CARDS {
        let definition = registry
            .get(card.id)
            .unwrap_or_else(|| panic!("missing {}", card.id));
        assert_eq!(definition.layout, Layout::Normal, "{}", card.id);
        assert_eq!(registry.id_for_name(card.name), Some(card.id));
        let face = definition.primary_face();
        assert_eq!(face.name, card.name);
        assert_eq!(face.mana_cost.to_string(), card.mana_cost, "{}", card.id);
        assert_eq!(face.supertypes, card.supertypes, "{}", card.id);
        assert_eq!(face.types, card.types, "{}", card.id);
        assert_eq!(
            face.power.zip(face.toughness),
            card.power_toughness,
            "{}",
            card.id
        );
        assert_eq!(face.keywords, card.keywords, "{}", card.id);
        assert!(face.static_abilities.is_empty(), "{}", card.id);
        assert!(face.targeting.is_none(), "{}: untargeted", card.id);
        match card.carrier {
            Carrier::Spell => {
                assert!(face.triggered_abilities.is_empty(), "{}", card.id);
                assert!(face.activated_abilities.is_empty(), "{}", card.id);
                assert_one_batch(card, &face.spell_effect);
            }
            Carrier::EntersTrigger => {
                assert!(face.spell_effect.is_empty(), "{}", card.id);
                assert!(face.activated_abilities.is_empty(), "{}", card.id);
                let [ability] = face.triggered_abilities.as_slice() else {
                    panic!("{}: one triggered ability", card.id);
                };
                assert_eq!(
                    ability.trigger,
                    TriggerCondition::WhenSelfEntersBattlefield,
                    "{}",
                    card.id
                );
                assert!(ability.intervening_if.is_none(), "{}", card.id);
                assert!(ability.targeting.is_none(), "{}", card.id);
                assert_one_batch(card, &ability.effect);
            }
            Carrier::ActivatedForB => {
                assert!(face.spell_effect.is_empty(), "{}", card.id);
                assert!(face.triggered_abilities.is_empty(), "{}", card.id);
                let [ability] = face.activated_abilities.as_slice() else {
                    panic!("{}: one activated ability", card.id);
                };
                let [AbilityCost::Mana(cost)] = ability.costs.as_slice() else {
                    panic!("{}: only a mana cost, got {:?}", card.id, ability.costs);
                };
                assert_eq!(cost.to_string(), "{B}", "{}", card.id);
                assert_one_batch(card, &ability.effect);
            }
        }
    }
}

/// One effect owns at most one player target group, so a targeted `and_players` must name the
/// same group as `players` ("target player and each creature that player controls").
#[test]
fn issue_482_registry_rejects_an_independent_targeted_player_recipient() {
    let parse = |text: &str| -> SpellEffectKind { ron::from_str(text).expect("parses") };
    let same = parse(
        "DamageAll(amount: 2, players: TargetedPlayer(group_index: 0, kind: AnyPlayer), \
         and_players: Some(TargetedPlayer(group_index: 0, kind: AnyPlayer)))",
    );
    assert!(same.validate(EffectContext::Spell).is_ok());
    let independent = parse(
        "DamageAll(amount: 2, and_players: Some(TargetedPlayer(group_index: 0, kind: AnyPlayer)))",
    );
    assert!(independent.validate(EffectContext::Spell).is_err());
    let untargeted = parse("DamageAll(amount: 2, and_players: Some(Opponents))");
    assert!(untargeted.validate(EffectContext::Spell).is_ok());
}

#[test]
fn issue_482_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for card in CARDS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{}\t", card.id)))
            .unwrap_or_else(|| panic!("missing fingerprint row for {}", card.id));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{}", card.id);
        assert_eq!(fields[1], card.name);
        assert_eq!(
            fields[4], card.fingerprint,
            "fingerprint drift for {}",
            card.id
        );
    }
}

/// "Deals N damage to each creature [...] and each player" is one damage event (CR 120.2b,
/// 120.4). A `DamageAll` followed by an equal each-player `DamagePlayer` would split it, so
/// prevention, replacement and lifelink would see two events.
#[test]
fn issue_482_no_card_splits_a_shared_sweep_into_two_damage_events() {
    let is_split = |effects: &[SpellEffectKind]| {
        effects.windows(2).any(|pair| {
            matches!(
                pair,
                [
                    SpellEffectKind::DamageAll { amount, and_players: None, .. },
                    SpellEffectKind::DamagePlayer { amount: player_amount, who: PlayerRecipient::EachPlayer },
                ] if amount == player_amount
            )
        })
    };
    let mut split = Vec::new();
    for definition in registry::global().definitions() {
        for face in definition.faces_iter() {
            let modes = face
                .modal_spell
                .iter()
                .flat_map(|modal| &modal.modes)
                .map(|mode| mode.effects.as_slice());
            let activated = face.activated_abilities.iter().map(|a| a.effect.as_slice());
            let triggered = face.triggered_abilities.iter().map(|t| t.effect.as_slice());
            if std::iter::once(face.spell_effect.as_slice())
                .chain(modes)
                .chain(activated)
                .chain(triggered)
                .any(is_split)
            {
                split.push(definition.id.as_str());
            }
        }
    }
    split.sort_unstable();
    assert!(split.is_empty(), "split damage events: {split:?}");
}
