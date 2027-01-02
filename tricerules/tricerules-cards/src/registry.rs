//! Production embedded card corpus; the model crate owns parsing and validation.
use crate::{OracleFragmentPart, PresentationFaceMetadata};
use once_cell::sync::Lazy;
pub use tricerules_card_model::registry::{CardRegistry, RegistryError};

static GLOBAL: Lazy<CardRegistry> = Lazy::new(|| from_embedded().expect("embedded card data"));

/// Parsed once per process and shared by every game. Invalid shipped data fails startup.
pub fn global() -> &'static CardRegistry {
    &GLOBAL
}

pub fn from_embedded() -> Result<CardRegistry, RegistryError> {
    Ok(
        CardRegistry::from_chunks_and_tokens(EMBEDDED_RON_CHUNKS, EMBEDDED_TOKEN_CHUNKS)?
            .with_presentation_faces(EMBEDDED_PRESENTATION_FACES.iter().map(
                |&(card_id, card_name, face_id, face_name, oracle_text_sha256)| {
                    (
                        (card_id.to_string(), face_id.to_string()),
                        PresentationFaceMetadata {
                            card_name: card_name.to_string(),
                            face_name: face_name.to_string(),
                            oracle_text_sha256: oracle_text_sha256.to_string(),
                        },
                    )
                },
            ))
            .with_presentation_fragments(EMBEDDED_PRESENTATION_FRAGMENTS.iter().map(
                |&(card_id, face_id, line, part, start, end)| {
                    let part = OracleFragmentPart::decode(part)
                        .expect("generated fragment table uses canonical part encoding");
                    (
                        (card_id.to_string(), face_id.to_string(), line, part),
                        (start, end),
                    )
                },
            )),
    )
}

/// Validate an isolated offline draft against the shipped token namespace.
pub fn from_authoring_draft(chunk: &str) -> Result<CardRegistry, RegistryError> {
    CardRegistry::from_chunks_and_tokens(&[chunk], EMBEDDED_TOKEN_CHUNKS)
}

#[cfg(test)]
fn from_chunks(chunks: &[&str]) -> Result<CardRegistry, RegistryError> {
    CardRegistry::from_chunks_and_tokens(chunks, &[])
}

/// Stable FNV-1a hash of the sorted embedded card RON, as 16-char hex.
/// Build-to-build stable (not cryptographic): a card-data version tag for the
/// Servatrice↔sidecar handshake and ruled-replay stamping, so (seed, command log,
/// data hash) reproduces a game. `EMBEDDED_RON_CHUNKS` is path-sorted by build.rs,
/// so the hash is independent of filesystem enumeration order.
pub fn content_hash() -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325; // FNV-1a offset basis
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    // Tokens are part of the rules data, so fold them into the hash after cards.
    for chunk in EMBEDDED_RON_CHUNKS
        .iter()
        .chain(EMBEDDED_TOKEN_CHUNKS.iter())
    {
        for &b in chunk.as_bytes() {
            hash ^= b as u64;
            hash = hash.wrapping_mul(PRIME);
        }
        hash ^= 0xff; // chunk separator so file boundaries are significant
        hash = hash.wrapping_mul(PRIME);
    }
    format!("{hash:016x}")
}

include!(concat!(env!("OUT_DIR"), "/embedded_cards.rs"));

#[cfg(test)]
mod tests {
    use crate::primitives::{AbilityCost, ActivatedCostModifier};
    use crate::TokenDefinition;
    use once_cell::sync::Lazy;
    use ron::{extensions::Extensions, Options};
    static RON_OPTS: Lazy<Options> =
        Lazy::new(|| Options::default().with_default_extension(Extensions::IMPLICIT_SOME));
    /// Generated ability text is the safety net when no Oracle span applies. It must be a complete
    /// sentence or the identified generic label, never a truncated phrase such as Lander's former
    /// `{2}, {T}, Sacrifice Lander: Search`.
    #[test]
    fn every_generated_ability_fallback_is_complete_or_identified() {
        let tokens = super::EMBEDDED_TOKEN_CHUNKS.iter().map(|chunk| {
            RON_OPTS
                .from_str::<TokenDefinition>(chunk)
                .expect("embedded token parses")
                .to_card_def()
        });
        let cards = super::global().definitions().cloned();
        let mut checked = 0;
        for definition in cards.chain(tokens) {
            for face in &definition.faces {
                let texts = face
                    .activated_abilities
                    .iter()
                    .map(|ability| ability.fallback_text(&face.name))
                    .chain(
                        face.triggered_abilities
                            .iter()
                            .map(|ability| ability.fallback_text(&face.name)),
                    );
                for text in texts {
                    let identified = text.starts_with(&format!("{} — ", face.name));
                    assert!(
                        identified || text.ends_with('.') || text.ends_with('"'),
                        "{} / {}: incomplete generated text {text:?}",
                        definition.id,
                        face.face_id
                    );
                    checked += 1;
                }
            }
        }
        assert!(
            checked > 1000,
            "the corpus scan covered {checked} abilities"
        );
        let lander = super::global().get("lander").expect("Lander token");
        assert_eq!(
            lander.faces[0].activated_abilities[0].fallback_text("Lander"),
            "{2}, {T}, Sacrifice Lander: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle."
        );
    }

    #[test]
    fn commander_color_identity_counts_mana_symbols_but_not_any_color_output() {
        let registry = super::global();
        assert_eq!(
            registry
                .get("talisman_of_impulse")
                .expect("Talisman of Impulse")
                .color_identity(),
            vec![crate::Color::Red, crate::Color::Green]
        );
        assert!(registry
            .get("decanter_of_endless_water")
            .expect("Decanter of Endless Water")
            .color_identity()
            .is_empty());
    }

    /// CR 903.4: a generated color choice prints no mana symbol, whatever its size. Each card's
    /// expected identity is the pinned Scryfall `color_identity`.
    #[test]
    fn commander_color_identity_ignores_every_generated_mana_choice() {
        use crate::Color::{Black, Green, Red};
        let registry = super::global();
        let identity = |id: &str| {
            registry
                .get(id)
                .unwrap_or_else(|| panic!("{id} is shipped"))
                .color_identity()
        };
        for (id, expected) in [
            // "two mana of any one color"
            ("gift_of_paradise", vec![Green]),
            ("new_horizons", vec![Green]),
            ("transdimensional_bovine", vec![Green]),
            ("traitorous_greed", vec![Red]),
            // "three mana of any one color"
            ("gilded_lotus", vec![]),
            ("coveted_jewel", vec![]),
            // "two mana of different colors"
            ("interplanar_beacon", vec![]),
            // "two mana in any combination of colors"
            ("manamorphose", vec![Red, Green]),
            // Printed fixed symbols still count, including multi-mana and partial color lists.
            ("dwarven_ruins", vec![Red]),
            ("basal_thrull", vec![Black]),
            ("talisman_of_impulse", vec![Red, Green]),
        ] {
            assert_eq!(identity(id), expected, "{id}");
        }
    }

    /// CR 903.4 reads every printed position, whatever authoring path holds it: a program's
    /// resolution payment, a land's CR 305.6 intrinsic basic-type mana, and a color indicator.
    /// Firebending's `{R}` is reminder text (CR 702.189a / 903.4c). Expected values are the
    /// pinned Scryfall `color_identity`.
    #[test]
    fn commander_color_identity_reads_programs_land_types_indicators_and_not_reminders() {
        use crate::Color::{Black, Blue, Green, Red, White};
        let registry = super::global();
        for (id, expected) in [
            ("koya,_death_from_above", vec![White, Black]),
            ("hedge_maze", vec![Blue, Green]),
            ("thundering_falls", vec![Blue, Red]),
            ("breeding_pool", vec![Blue, Green]),
            ("dryad_arbor", vec![Green]),
            ("tundra_tank", vec![Black]),
            ("azula,_on_the_hunt", vec![Black]),
            ("rough_rhino_cavalry", vec![Red]),
        ] {
            assert_eq!(
                registry
                    .get(id)
                    .unwrap_or_else(|| panic!("{id} is shipped"))
                    .color_identity(),
                expected,
                "{id}"
            );
        }
        let arbor = registry.get("dryad_arbor").expect("Dryad Arbor");
        assert_eq!(
            arbor.primary_face().colors(),
            vec![Green],
            "CR 204 indicator"
        );
        // Identity is not color: a land's basic types give it identity (CR 305.6 / 903.4) but
        // it stays colorless (CR 105.2c), as its colors come only from cost, indicator or CDA.
        for id in ["hedge_maze", "thundering_falls", "breeding_pool"] {
            let land = registry.get(id).expect("shipped land");
            assert!(land.primary_face().colors().is_empty(), "{id} is colorless");
        }
    }

    #[test]
    fn class_section_linked_exile_pairs_are_validated_as_sibling_abilities() {
        let card = r#"(
            id: "class_link_fixture", name: "Class Link Fixture", face_id: "class_link_fixture",
            mana_cost: "{1}{U}", types: ["Enchantment", "Class"],
            class_level_bars: [(
                level: 2,
                level_ability: (ability_id: "level_two", presentation: Fallback,
                    costs: [Mana("{2}{U}")], effect: [SetClassLevel(level: 2)],
                    timing: SorcerySpeed),
                activated_abilities: [(
                    ability_id: "exile", presentation: Fallback,
                    costs: [Mana("{1}")],
                    effect: [MoveGraveyardCards(
                        filter: (owner: AnyPlayer), destination: Exile,
                        linked_exile_id: Some("class_link"),
                    )],
                    targeting: Some((groups: [(min: 1, max: 1,
                        prompt: "Choose target card from a graveyard", effect_indices: [0])])),
                ), (
                    ability_id: "return", presentation: Fallback,
                    costs: [Mana("{1}")],
                    effect: [ReturnLinkedExiledCards(
                        producer_ability_id: "exile",
                        linked_exile_id: "unpaired_link",
                        filter: (card_type: Some(Creature)),
                        entry_counters: [], entry_modifiers: [],
                    )],
                )],
            ), (
                level: 3,
                level_ability: (ability_id: "level_three", presentation: Fallback,
                    costs: [Mana("{4}{U}")], effect: [SetClassLevel(level: 3)],
                    timing: SorcerySpeed),
            )],
        )"#;
        let error = super::from_chunks(&[card])
            .expect_err("a linked-exile pair cannot be split across Class section validation");
        assert!(error.to_string().contains("linked exile id"), "{error}");
    }

    #[test]
    fn class_level_bars_reject_a_missing_level_two_bar() {
        let card = r#"(
            id: "class_bar_fixture", name: "Class Bar Fixture", face_id: "class_bar_fixture",
            mana_cost: "{1}{U}", types: ["Enchantment", "Class"],
            class_level_bars: [(
                level: 3,
                level_ability: (ability_id: "level_three", presentation: Fallback,
                    costs: [Mana("{4}{U}")], effect: [SetClassLevel(level: 3)],
                    timing: SorcerySpeed),
            )],
        )"#;
        let error =
            super::from_chunks(&[card]).expect_err("Class level sections begin with a level 2 bar");
        assert!(
            error.to_string().contains("must begin at level 2"),
            "{error}"
        );
    }

    #[test]
    fn class_level_bars_require_both_level_two_and_level_three() {
        let card = r#"(
            id: "class_bar_fixture", name: "Class Bar Fixture", face_id: "class_bar_fixture",
            mana_cost: "{1}{U}", types: ["Enchantment", "Class"],
            class_level_bars: [(
                level: 2,
                level_ability: (ability_id: "level_two", presentation: Fallback,
                    costs: [Mana("{2}{U}")], effect: [SetClassLevel(level: 2)],
                    timing: SorcerySpeed),
            )],
        )"#;
        let error = super::from_chunks(&[card]).expect_err("a Class card has two level bars");
        assert!(
            error.to_string().contains("requires level bars 2 and 3"),
            "{error}"
        );
    }

    #[test]
    fn class_section_statics_reject_unlevel_gated_consumers() {
        for unsupported in [
            "SpellCannotBeCountered".to_owned(),
            "EntersTapped(affected: Self_)".to_owned(),
            "Madness(cost: \"{2}{R}\")".to_owned(),
            "GraveyardAnthemKeyword(required_land_type: Forest, keyword: Haste)".to_owned(),
        ] {
            let card = format!(
                r#"(
                    id: "class_bar_fixture", name: "Class Bar Fixture", face_id: "class_bar_fixture",
                    mana_cost: "{{1}}{{U}}", types: ["Enchantment", "Class"],
                    class_level_bars: [(
                        level: 2,
                        level_ability: (ability_id: "level_two", presentation: Fallback,
                            costs: [Mana("{{2}}{{U}}")], effect: [SetClassLevel(level: 2)],
                            timing: SorcerySpeed),
                        static_abilities: [(ability_id: "unsupported", presentation: Fallback,
                            definition: {unsupported})],
                    ), (
                        level: 3,
                        level_ability: (ability_id: "level_three", presentation: Fallback,
                            costs: [Mana("{{4}}{{U}}")], effect: [SetClassLevel(level: 3)],
                            timing: SorcerySpeed),
                    )],
                )"#
            );
            let error = super::from_chunks(&[&card])
                .expect_err("a section static without live Class-level gating is unsupported");
            assert!(
                error
                    .to_string()
                    .contains("must function while the Class level is active on the battlefield"),
                "{unsupported}: {error}"
            );
        }
    }

    #[test]
    fn land_intrinsic_mana_provenance_rejects_resolving_grants_in_every_supported_container() {
        for marked in [false, true] {
            let grant = format!(
                r#"ApplyPermanentModifier(
                subject: Chosen((kind: AnyPermanent, permanent_types: [Land])),
                modifier: GrantActivatedAbility((ability_id: "granted_mana", presentation: Fallback,
                    intrinsic_land_mana: {marked}, costs: [Tap], effect: [ProduceMana(options: [(g: 1)])])),
                duration: UntilEndOfTurn)"#
            );
            let modes = format!(
                r#"(min_modes: 1, max_modes: 1, modes: [
                (mode_id: "grant", presentation: Fallback, effects: [{grant}]),
                (mode_id: "life", presentation: Fallback, effects: [GainLife(amount: 1)])])"#
            );
            let source_grant = grant.replace(
                "Chosen((kind: AnyPermanent, permanent_types: [Land]))",
                "Source",
            );
            for (types, body) in [
                ("Instant", format!("spell_effect: [{grant}]")),
                (
                    "Artifact",
                    format!(
                        r#"triggered_abilities: [(ability_id: "entry", presentation: Fallback,
                    trigger: WhenSelfEntersBattlefield, effect: [{source_grant}])]"#
                    ),
                ),
                ("Instant", format!("modal_spell: {modes}")),
                (
                    "Artifact",
                    format!(
                        r#"triggered_abilities: [(ability_id: "entry", presentation: Fallback,
                    trigger: WhenSelfEntersBattlefield, modal: Some({modes}))]"#
                    ),
                ),
            ] {
                let card = format!(
                    r#"(id: "provenance_grant_fixture", name: "Provenance Grant Fixture",
                    face_id: "provenance_grant_fixture", types: ["{types}"], {body})"#
                );
                let result = super::from_chunks(&[&card]);
                if marked {
                    let error = result
                        .expect_err("an independent resolving grant cannot be intrinsic land mana");
                    assert!(
                        error.to_string().contains("intrinsic land mana"),
                        "{body}: {error}"
                    );
                } else {
                    result.unwrap_or_else(|error| {
                        panic!("otherwise valid unmarked grant: {body}: {error}")
                    });
                }
            }
        }
    }

    #[test]
    fn land_intrinsic_mana_provenance_accepts_exact_typed_land_bundle() {
        let card = r#"(
            id: "intrinsic_land_fixture", name: "Intrinsic Land Fixture", face_id: "intrinsic_land_fixture",
            mana_cost: "", types: ["Land", "Island", "Forest"],
            activated_abilities: [(
                ability_id: "mana", presentation: Fallback, intrinsic_land_mana: true,
                costs: [Tap], effect: [ProduceMana(options: [(u: 1), (g: 1)])],
            )],
        )"#;
        super::from_chunks(&[card]).expect("explicit intrinsic bundle matches both basic subtypes");
    }

    #[test]
    fn land_intrinsic_mana_provenance_rejects_multiple_anchors_on_one_face() {
        let card = r#"(id: "intrinsic_land_fixture", name: "Intrinsic Land Fixture", face_id: "intrinsic_land_fixture",
            types: ["Land", "Forest"], activated_abilities: [
                (ability_id: "first", presentation: Fallback, intrinsic_land_mana: true, costs: [Tap], effect: [ProduceMana(options: [(g: 1)])]),
                (ability_id: "second", presentation: Fallback, intrinsic_land_mana: true, costs: [Tap], effect: [ProduceMana(options: [(g: 1)])])])"#;
        let error =
            super::from_chunks(&[card]).expect_err("one face has one intrinsic index anchor");
        assert!(
            error.to_string().contains("one intrinsic land mana"),
            "{error}"
        );
    }

    #[test]
    fn land_intrinsic_mana_provenance_rejects_nonintrinsic_shapes() {
        let card = r#"(
            id: "intrinsic_land_fixture", name: "Intrinsic Land Fixture", face_id: "intrinsic_land_fixture",
            mana_cost: "", types: ["Land", "Forest"],
            activated_abilities: [(
                ability_id: "mana", presentation: Fallback, intrinsic_land_mana: true,
                costs: [Tap], effect: [ProduceMana(options: [(g: 1)])],
            )],
        )"#;
        for (malformed, expected_error) in [
            (
                card.replace("[\"Land\", \"Forest\"]", "[\"Creature\", \"Forest\"]"),
                "intrinsic land mana",
            ),
            (card.replace("(g: 1)", "(u: 1)"), "intrinsic land mana"),
            (card.replace("(g: 1)", "(g: 2)"), "intrinsic land mana"),
            (
                card.replace("costs: [Tap]", "costs: [PayLife(amount: 1)]"),
                "intrinsic land mana",
            ),
            (
                card.replace(
                    "intrinsic_land_mana: true",
                    "intrinsic_land_mana: true, source_zone: Graveyard",
                ),
                "battlefield source",
            ),
        ] {
            let error = super::from_chunks(&[&malformed])
                .expect_err("intrinsic provenance is not a rules-text mana tag");
            assert!(error.to_string().contains(expected_error), "{error}");
        }
    }
    use super::*;

    #[test]
    fn static_permanent_keyword_grant_accepts_safe_filters_and_rejects_unsupported_leaves() {
        let definition = |filter: &str| {
            format!(
                r#"(id: "keyword_grant_probe", name: "Keyword Grant Probe", face_id: "keyword_grant_probe", types: ["Artifact"],
                static_abilities: [(ability_id: "static_01", presentation: Fallback,
                definition: GrantKeywordToPermanents(filter: ({filter}), keyword: Indestructible))])"#
            )
        };
        for filter in [
            "kind: AnyPermanent, controller: You, permanent_types: [Artifact]",
            "kind: AnyPermanent, controller: You, excluded_objects: [Source]",
            "any_of: Some([(kind: AnyPermanent, permanent_types: [Artifact]), (kind: AnyPermanent, permanent_types: [Land])])",
        ] {
            super::from_chunks(&[&definition(filter)])
                .expect("earlier-layer permanent filters support a live keyword grant");
        }
        for constraint in [
            "kind: AnyPlayer",
            "kind: AnyPermanent, controller: DefendingPlayer",
            "kind: AnyPermanent, tapped: Some(false)",
            "kind: AnyPermanent, excluded_objects: [AttachedObject]",
            "kind: Creature, power: Some(AtLeast(1))",
            "kind: Creature, toughness: Some(AtMost(2))",
            "kind: Creature, required_keywords: [Flying]",
            "kind: Creature, excluded_keywords: [Defender]",
        ] {
            for filter in [
                constraint.to_string(),
                format!("any_of: Some([(kind: AnyPermanent, permanent_types: [Artifact]), ({constraint})])"),
            ] {
                assert!(
                    matches!(
                        super::from_chunks(&[&definition(&filter)]),
                        Err(RegistryError::InvalidCard { .. })
                    ),
                    "must reject unsupported static scope: {filter}"
                );
            }
        }
    }

    #[test]
    fn static_permanent_type_addition_accepts_basic_subtypes_and_rejects_unsafe_scopes() {
        let definition = |filter: &str, addition: &str| {
            format!(
                r#"(
            id: "type_addition_probe", name: "Type Addition Probe", face_id: "type_addition_probe", types: ["Land"],
            static_abilities: [(ability_id: "static_01", presentation: Fallback,
                definition: AddTypesToPermanents(filter: ({filter}), addition: ({addition})))])"#
            )
        };
        for (filter, addition) in [
            (
                "kind: AnyPermanent, permanent_types: [Land]",
                "land_types: [Forest]",
            ),
            (
                "kind: AnyPermanent, permanent_types: [Land]",
                "land_types: [Swamp]",
            ),
            ("kind: AnyPermanent", "card_types: [Artifact]"),
        ] {
            super::from_chunks(&[&definition(filter, addition)])
                .expect("live additive type/subtype effects use supported permanent scopes");
        }
        for (filter, addition) in [
            ("kind: AnyPermanent", "land_types: [Forest, Forest]"),
            ("kind: AnyPermanent", ""),
            ("kind: AnyPlayer", "land_types: [Forest]"),
            (
                "kind: AnyPermanent, tapped: Some(false)",
                "land_types: [Forest]",
            ),
            (
                "kind: AnyPermanent, required_keywords: [Flying]",
                "card_types: [Artifact]",
            ),
            (
                "any_of: Some([(kind: AnyPermanent), (kind: Creature, power: Some(AtLeast(1)))])",
                "land_types: [Forest]",
            ),
        ] {
            assert!(
                super::from_chunks(&[&definition(filter, addition)]).is_err(),
                "unsupported or empty additions fail closed: {filter}, {addition}"
            );
        }
    }
    use crate::primitives::{
        Amount, BattlefieldCreatureCountFilter, CastTriggerPlayer, CombatRole, CountExpression,
        CounterKind, CreatureEventFilter, CreatureScopeController, CreatureScopeFilter,
        EffectSubject, EntersTappedAffected, EntersWithCountersAffected, EntryCost, GameCondition,
        ManaAmount, ObjectFilter, PermanentTypeFilter, PlayerLifeAggregate, PlayerRecipient,
        PowerComparison, RelativePlayerSet, SpellCostModifier, SpellEffectKind, StaticAbilityDef,
        TargetKind, TriggerCondition,
    };

    #[test]
    fn per_target_damage_cards_have_complete_modes_and_presentation() {
        use crate::primitives::DamageDivision;
        use crate::AbilityPresentation;
        let registry = crate::registry::from_embedded().unwrap();
        let charm = registry.get("prismari_charm").unwrap().primary_face();
        let modes = &charm.modal_spell.as_ref().unwrap().modes;
        assert_eq!(modes.len(), 3);
        for (index, mode) in modes.iter().enumerate() {
            assert_eq!(mode.mode_id.as_str(), format!("mode_{:02}", index + 1));
            assert_eq!(
                mode.presentation,
                AbilityPresentation::OracleLines(vec![index as u16 + 2])
            );
        }
        assert_eq!(modes[0].effects.len(), 2);
        assert!(matches!(
            modes[1].effects[0],
            SpellEffectKind::DamageTargets {
                division: DamageDivision::PerTarget,
                ..
            }
        ));
        let dual = registry.get("dual_shot").unwrap().primary_face();
        assert!(matches!(
            dual.spell_effect[0],
            SpellEffectKind::DamageTargets {
                division: DamageDivision::PerTarget,
                ..
            }
        ));
        assert_eq!(dual.targeting.as_ref().unwrap().groups[0].min, 0);
        assert_eq!(dual.targeting.as_ref().unwrap().groups[0].max, 2);
    }

    #[test]
    fn embedded_registry_loads() {
        crate::registry::from_embedded().unwrap();
    }

    #[test]
    fn issue_476_rejects_current_keyword_scopes_before_layer_six() {
        let anthem_keyword = r#"(
            id: "bad_keyword_anthem",
            name: "Bad Keyword Anthem",
            face_id: "bad_keyword_anthem",
            mana_cost: "{W}",
            types: ["Creature"],
            power: 1,
            toughness: 1,
            static_abilities: [(ability_id: "static_01", presentation: Fallback,
                definition: AnthemKeyword(
                    filter: (matching: (kind: Creature, required_keywords: [Flying])),
                    keyword: Vigilance,
                ))],
        )"#;
        let error = super::from_chunks(&[anthem_keyword])
            .expect_err("layer-6 keyword anthem cannot depend on a layer-6 keyword");
        assert!(
            error.to_string().contains(
                "recipient scope cannot read battlefield abilities or keywords (layer 6): it writes that layer itself"
            ),
            "unexpected keyword-anthem rejection: {error}"
        );

        let entry_replacement = r#"(
            id: "bad_keyword_entry_replacement",
            name: "Bad Keyword Entry Replacement",
            face_id: "bad_keyword_entry_replacement",
            mana_cost: "{W}",
            types: ["Enchantment"],
            static_abilities: [(ability_id: "static_01", presentation: Fallback,
                definition: EntersWithCounters(
                    affected: Creatures((matching: (kind: Creature, required_keywords: [Flying]))),
                    counter: PlusOnePlusOne,
                    amount: 1,
                ))],
        )"#;
        let error = super::from_chunks(&[entry_replacement])
            .expect_err("entry replacement sees characteristics only through layer 5");
        assert!(
            error.to_string().contains("before layer 6 is applied"),
            "unexpected entry-replacement rejection: {error}"
        );
    }

    #[test]
    fn continuous_creature_scopes_reject_power_toughness_dependencies() {
        for definition in [
            "AnthemPt(filter: (matching: (kind: Creature, power: Some(AtMost(2)))), delta_power: 1, delta_toughness: 1)",
            "AnthemKeyword(filter: (matching: (kind: Creature, toughness: Some(AtLeast(4)))), keyword: Vigilance)",
        ] {
            let card = format!(
                r#"(
            id: "bad_pt_scope",
            name: "Bad PT Scope",
            face_id: "bad_pt_scope",
            mana_cost: "{{W}}",
            types: ["Enchantment"],
            static_abilities: [(ability_id: "static_01", presentation: Fallback,
                definition: {definition})],
        )"#
            );
            let error = super::from_chunks(&[card.as_str()])
                .expect_err("continuous scope cannot read layer-7 power or toughness");
            assert!(
                error
                    .to_string()
                    .contains("recipient scope cannot read battlefield power or toughness (layer 7)"),
                "unexpected rejection for {definition}: {error}"
            );
        }
    }

    /// Recipient scopes share the per-layer CR 613.8 rule with layered conditions, with one
    /// difference: the engine matches a layer-7 scope against the finished layer-6 result, so a
    /// P/T anthem may select by keyword while a P/T condition may not.
    #[test]
    fn recipient_scopes_are_checked_against_the_layer_they_apply_in() {
        let card = |definition: &str| {
            format!(
                r#"(
            id: "layered_scope",
            name: "Layered Scope",
            face_id: "layered_scope",
            mana_cost: "{{W}}",
            types: ["Enchantment"],
            static_abilities: [(ability_id: "static_01", presentation: Fallback,
                definition: {definition})],
        )"#
            )
        };
        for admitted in [
            // Layer 7 reads the finished layer 6.
            "AnthemPt(filter: (matching: (kind: Creature, required_keywords: [Flying])), delta_power: 1, delta_toughness: 1)",
            "SetBasePowerToughnessOfPermanents(filter: (kind: Creature, required_keywords: [Flying]), toughness: 1)",
            // Layer 6 reads finished layer 5.
            "AnthemKeyword(filter: (matching: (kind: Creature, is_color: Some(White))), keyword: Vigilance)",
            "GrantKeywordToPermanents(filter: (kind: AnyPermanent, is_color: Some(Blue)), keyword: Indestructible)",
            // Layer 4 reading types is dependency-ordered (CR 613.8a).
            "AddTypesToPermanents(filter: (kind: AnyPermanent, permanent_types: [Land]), addition: (card_types: [Artifact]))",
        ] {
            super::from_chunks(&[card(admitted).as_str()])
                .unwrap_or_else(|error| panic!("{admitted} should load: {error}"));
        }
        for (rejected, reason) in [
            (
                "AddTypesToPermanents(filter: (kind: AnyPermanent, is_color: Some(Blue)), addition: (card_types: [Artifact]))",
                "cannot read battlefield colors (layer 5): that layer is not yet applied",
            ),
            (
                "GrantKeywordToPermanents(filter: (kind: Creature, required_keywords: [Flying]), keyword: Indestructible)",
                "cannot read battlefield abilities or keywords (layer 6): it writes that layer itself",
            ),
            (
                "SetBasePowerToughnessOfPermanents(filter: (kind: Creature, power: Some(AtMost(3))), toughness: 1)",
                "layer 7",
            ),
            (
                "GrantTriggeredAbilityToPermanents(filter: (kind: Creature, required_keywords: [Flying]), triggered_abilities: [(ability_id: \"granted\", presentation: Fallback, trigger: WheneverSelfBecomesTarget(source: SpellOrAbility, source_controller: Opponent), program: Some((body: (steps: [(id: \"ward\", kind: Perform(CounterTriggeringStackObjectUnlessPays(cost: PayLife(amount: 2))))]))))])",
                "cannot read battlefield abilities or keywords (layer 6): it writes that layer itself",
            ),
        ] {
            let error = super::from_chunks(&[card(rejected).as_str()])
                .expect_err("scope reads a layer the engine has not settled");
            assert!(
                error.to_string().contains(reason),
                "unexpected rejection for {rejected}: {error}"
            );
        }
    }

    /// Issue #534: battlefield counts share the object predicate, so a continuous consumer must
    /// reject counts that read power/toughness (layer 7), and a continuous-effect condition also
    /// those that read keywords (layer 6), while resolution-time consumers keep reading them. A
    /// layer-7 count is evaluated after layer 6, so it may read keywords (#577).
    #[test]
    fn issue_534_continuous_battlefield_counts_reject_layered_predicates() {
        let card = |types: &str, body: &str| {
            format!(
                r#"(
            id: "layered_count",
            name: "Layered Count",
            face_id: "layered_count",
            mana_cost: "{{G}}",
            types: [{types}],
            power: 1,
            toughness: 1,
            {body}
        )"#
            )
        };
        let flyers =
            "(controllers: Controller, matching: (kind: Creature, required_keywords: [Flying]))";
        let big =
            "(controllers: Controller, matching: (kind: AnyPermanent, power: Some(AtLeast(4))))";
        for (label, body, reason) in [
            (
                "characteristic-defining ability counting big permanents",
                format!("characteristic_defining_abilities: [(ability_id: \"characteristic_01\", presentation: Fallback, definition: CountScaledPowerToughness(count: BattlefieldPermanents(filter: {big}), power_per_match: 1, toughness_per_match: 0))],"),
                "a characteristic-defining ability cannot read battlefield power or toughness (layer 7)",
            ),
            (
                "static scaling by a power permanent count",
                format!("static_abilities: [(ability_id: \"static_01\", presentation: Fallback, definition: CountScaledSelfPt(count: BattlefieldPermanents(filter: {big}), power_per_match: 1, toughness_per_match: 0))],"),
                "static P/T modifier cannot read battlefield power or toughness (layer 7)",
            ),
            (
                "conditional self modifier counting flyers",
                format!("static_abilities: [(ability_id: \"static_01\", presentation: Fallback, definition: ConditionalSelfModifier(condition: Quantity(count: BattlefieldCreatures(filter: {flyers}), min: Some(1)), delta_power: 1, delta_toughness: 1))],"),
                "CR 613.8",
            ),
            (
                "conditional self modifier counting big permanents",
                format!("static_abilities: [(ability_id: \"static_01\", presentation: Fallback, definition: ConditionalSelfModifier(condition: Quantity(count: BattlefieldPermanents(filter: {big}), min: Some(1)), delta_power: 1, delta_toughness: 1))],"),
                "CR 613.8",
            ),
            (
                "conditional anthem counting flyers",
                "static_abilities: [(ability_id: \"static_01\", presentation: Fallback, definition: AnthemPt(filter: (controller: Some(YouControl)), delta_power: 1, delta_toughness: 1, condition: Some(Quantity(count: BattlefieldPermanents(filter: (controllers: Controller, matching: (kind: AnyPermanent, required_keywords: [Flying]))), min: Some(2)))))],".to_string(),
                "CR 613.8",
            ),
        ] {
            let source = card("\"Creature\"", &body);
            let error = super::from_chunks(&[source.as_str()])
                .expect_err(label)
                .to_string();
            assert!(error.contains(reason), "{label}: unexpected rejection: {error}");
        }

        for (label, body) in [
            (
                "static scaling by a keyword creature count",
                format!("static_abilities: [(ability_id: \"static_01\", presentation: Fallback, definition: CountScaledSelfPt(count: BattlefieldCreatures(filter: {flyers}), power_per_match: 1, toughness_per_match: 0))],"),
            ),
            (
                "characteristic-defining ability counting a keyword",
                format!("characteristic_defining_abilities: [(ability_id: \"characteristic_01\", presentation: Fallback, definition: CountScaledPowerToughness(count: BattlefieldCreatures(filter: {flyers}), power_per_match: 1, toughness_per_match: 0))],"),
            ),
        ] {
            let source = card("\"Creature\"", &body);
            super::from_chunks(&[source.as_str()])
                .unwrap_or_else(|error| panic!("{label} should load: {error}"));
        }

        // A resolution-time count still reads current keywords (Winged Words-style).
        let draw = card(
            "\"Sorcery\"",
            &format!("spell_effect: [Draw(count: Count(BattlefieldCreatures(filter: {flyers})))],"),
        )
        .replace("power: 1,\n            toughness: 1,", "");
        super::from_chunks(&[draw.as_str()]).expect("a resolving count may read layer-6 keywords");
    }

    #[test]
    fn issue_171_keyword_choices_are_validated() {
        for (choices, valid) in [
            ("[Menace, Lifelink]", true),
            ("[]", false),
            ("[Menace]", false),
            ("[Menace, Menace]", false),
        ] {
            let card = format!(
                r#"(id: "choice_test", name: "Choice Test", face_id: "choice_test", types: ["Instant"],
                spell_effect: [GrantKeywordChoice(subject: Chosen((kind: Creature)), choices: {choices})])"#
            );
            assert_eq!(super::from_chunks(&[&card]).is_ok(), valid, "{choices}");
        }
    }

    #[test]
    fn issue_171_crime_count_bounds_are_validated() {
        for (bounds, valid) in [
            ("min: Some(1)", true),
            ("max: Some(0)", true),
            ("min: Some(2), max: Some(1)", false),
            ("", false),
        ] {
            let card = format!(
                r#"(id: "crime_test", name: "Crime Test", face_id: "crime_test", types: ["Creature"], power: 1, toughness: 1,
                triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback, trigger: WhenSelfEntersBattlefield, effect: [GainLife(amount: 1)],
                    intervening_if: Some(Quantity(count: CrimesCommittedThisTurn(players: Controller), {bounds})) )])"#
            );
            assert_eq!(super::from_chunks(&[&card]).is_ok(), valid, "{bounds}");
        }
    }

    #[test]
    fn issue_167_history_bounds_and_permanent_types_are_validated() {
        for kind in [
            "PermanentCardsEnteredGraveyardThisTurn",
            "PermanentsSacrificedThisTurn",
        ] {
            for (leaf_fields, bounds, valid) in [
                ("", "min: Some(1)", true),
                ("permanent_type: Some(Creature)", "max: Some(0)", true),
                (
                    "permanent_type: Some(Artifact)",
                    "min: Some(1), max: Some(1)",
                    true,
                ),
                ("", "min: Some(2), max: Some(1)", false),
                ("permanent_type: Some(Instant)", "min: Some(1)", false),
                ("", "", false),
            ] {
                let data = format!(
                    r#"(id: "history_probe", name: "History Probe", face_id: "history_probe", types: ["Instant"],
                    cast_conditions: [Quantity(count: {kind}(players: Controller, {leaf_fields}), {bounds})], spell_effect: [GainLife(amount: 1)])"#
                );
                assert_eq!(
                    super::from_chunks(&[&data]).is_ok(),
                    valid,
                    "{kind}: {leaf_fields} {bounds}"
                );
            }
        }
    }

    #[test]
    fn targetless_mana_triggers_from_tap_events_are_rejected() {
        let triggers = [
            ("creature", "WheneverSelfBecomesTapped"),
            (
                "equipment",
                "WheneverAttachedObjectBecomesTapped",
            ),
            (
                "creature",
                "WheneverPlayerTapsCreature(player: Controller, controllers: Opponents, cardinality: EachObject)",
            ),
        ];
        for (index, (kind, trigger)) in triggers.into_iter().enumerate() {
            let (types, stats) = if kind == "equipment" {
                ("types: [\"Artifact\", \"Equipment\"],", "")
            } else {
                (
                    "types: [\"Creature\"],",
                    "power: Some(1), toughness: Some(1),",
                )
            };
            let data = format!(
                r#"(id: "tap_mana_trigger_{index}", name: "Tap Mana Trigger {index}", face_id: "tap_mana_trigger_{index}", mana_cost: "{{1}}", {types} {stats}
                triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback, trigger: {trigger}, effect: [AddMana(amount: (g: 1), retention: EndOfStep)])])"#
            );
            let error = super::from_chunks(&[&data])
                .expect_err("unmodeled CR 605.4a ability must fail closed");
            assert!(
                matches!(&error, RegistryError::InvalidCard { reason, .. } if reason.contains("CR 605.4a immediate resolution")),
                "unexpected validation failure for {trigger}: {error}"
            );
        }

        let ordinary = r#"(id: "attack_mana_trigger", name: "Attack Mana Trigger", face_id: "attack_mana_trigger", types: ["Creature"], power: Some(1), toughness: Some(1), triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback, trigger: WheneverSelfAttacks(minimum_other_attackers: 0), effect: [AddMana(amount: (r: 1), retention: EndOfStep)])])"#;
        assert!(
            super::from_chunks(&[ordinary]).is_ok(),
            "an ordinary attack trigger is not a triggered mana ability"
        );

        let targeted = r#"(id: "targeted_tap_mana_trigger", name: "Targeted Tap Mana Trigger", face_id: "targeted_tap_mana_trigger", types: ["Creature"], power: Some(1), toughness: Some(1), triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback, trigger: WheneverSelfBecomesTapped, effect: [AddMana(amount: (r: 1), retention: EndOfStep), DamageTarget(amount: 1, target: (kind: Creature))])])"#;
        let targeted_result = super::from_chunks(&[targeted]);
        assert!(
            targeted_result.is_ok(),
            "targeted triggers are not CR 605.1b mana abilities: {:?}",
            targeted_result.err()
        );
    }

    #[test]
    fn issue_164_rejects_zero_trigger_caps_in_printed_and_granted_abilities() {
        let ability = r#"(ability_id: "triggered_01", presentation: Fallback, trigger: WhenSelfEntersBattlefield, effect: [GainLife(amount: 1)], max_triggers_per_turn: Some(0))"#;
        for fields in [
            format!("triggered_abilities: [{ability}]"),
            format!("static_abilities: [(ability_id: \"static_01\", presentation: Fallback, definition: ConditionalSelfModifier(condition: ActivePlayer(players: Controller), triggered_abilities: [{ability}]))]"),
            format!("activated_abilities: [(ability_id: \"activated_01\", presentation: Fallback, costs: [], effect: [GrantTriggeredAbility(subject: Source, ability: {ability})])]"),
        ] {
            let card = format!(r#"(id: "trigger_limit_test", name: "Trigger Limit Test", face_id: "trigger_limit_test", mana_cost: "{{1}}", types: ["Enchantment"], {fields})"#);
            let error = super::from_chunks(&[&card]).expect_err("zero cap must be rejected");
            assert!(matches!(&error,
                RegistryError::InvalidCard { reason, .. } if reason.contains("max_triggers_per_turn")),
                "a zero trigger cap must fail shape validation: {fields}: {error}");
        }
        let token = format!(
            r#"(id: "trigger_limit_test", name: "Trigger Limit Test", face_id: "trigger_limit_test", types: ["Creature"], power: Some(1), toughness: Some(1), triggered_abilities: [{ability}])"#
        );
        let error = CardRegistry::from_chunks_and_tokens(&[], &[&token])
            .expect_err("zero cap on a token must be rejected");
        assert!(
            matches!(error, RegistryError::InvalidCard { reason, .. } if reason.contains("max_triggers_per_turn"))
        );
    }

    #[test]
    fn issue_422_a_cycled_trigger_needs_a_cycling_ability_and_a_graveyard_source() {
        let load = |discard_ability: &str, zone: &str| {
            let card = format!(
                r#"(id: "cycled_test", name: "Cycled Test", face_id: "cycled_test", mana_cost: "{{1}}", types: ["Artifact"],
                activated_abilities: [(ability_id: "discard", presentation: Fallback, source_zone: Hand, costs: [Mana("{{X}}"), DiscardSelf], {discard_ability})],
                triggered_abilities: [(ability_id: "cycled", presentation: Fallback, source_zone: {zone}, trigger: WhenSelfCycled, effect: [GainLife(amount: "X")])])"#
            );
            super::from_chunks(&[&card])
                .map(|_| ())
                .map_err(|error| error.to_string())
        };
        let search = |destination: &str| {
            format!(
                "effect: [SearchLibrary(filter: Some((card_type: Some(BasicLand))), reveal: true{destination})]"
            )
        };
        assert_eq!(load("effect: [Draw(count: 1)]", "Graveyard"), Ok(()));
        assert_eq!(load(&search(""), "Graveyard"), Ok(()), "typecycling");
        // Channel, transmute and the like discard their own card without being cycling.
        for other in [
            "effect: [Draw(count: 2)]".to_owned(),
            "effect: [GainLife(amount: 1)]".to_owned(),
            format!("{}, timing: SorcerySpeed", search("")),
            search(", destination: Battlefield(tapped: true)"),
        ] {
            let error = load(&other, "Graveyard").expect_err(&other);
            assert!(
                error.contains("needs a cycling ability"),
                "{other}: {error}"
            );
        }
        let error = load("effect: [Draw(count: 1)]", "Battlefield").unwrap_err();
        assert!(error.contains("source_zone Graveyard"), "{error}");
    }

    #[test]
    fn issue_422_every_shipped_cycling_ability_is_recognized() {
        use crate::primitives::SpellEffectKind;
        use crate::{AbilityCost, ActivationTiming};
        let mut recognized = 0;
        for definition in super::global().definitions() {
            for ability in definition
                .faces
                .iter()
                .flat_map(|face| &face.activated_abilities)
                .filter(|ability| ability.costs.contains(&AbilityCost::DiscardSelf))
            {
                let cycling_text = ability.timing == ActivationTiming::Normal
                    && matches!(
                        ability.effect.as_slice(),
                        [SpellEffectKind::Draw { .. } | SpellEffectKind::SearchLibrary { .. }]
                    );
                assert_eq!(
                    ability.is_cycling(),
                    cycling_text,
                    "{}: {}",
                    definition.id,
                    ability.ability_id
                );
                recognized += usize::from(cycling_text);
            }
        }
        assert!(recognized > 200, "{recognized}");
    }

    #[test]
    fn issue_164_trigger_caps_preserve_defaults_and_lifetime_limits() {
        for (limit, expected) in [
            ("", None),
            ("max_triggers_per_turn: Some(1),", Some(1)),
            ("max_triggers_per_turn: Some(2),", Some(2)),
        ] {
            for lifetime in [false, true] {
                let card = format!(
                    r#"(id: "trigger_limit_test", name: "Trigger Limit Test", face_id: "trigger_limit_test", mana_cost: "{{1}}", types: ["Enchantment"], triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback, trigger: WhenSelfEntersBattlefield, effect: [GainLife(amount: 1)], triggers_only_once: {lifetime}, {limit})])"#
                );
                let registry = super::from_chunks(&[&card]).unwrap();
                let ability = &registry
                    .get("trigger_limit_test")
                    .unwrap()
                    .primary_face()
                    .triggered_abilities[0];
                assert_eq!(ability.max_triggers_per_turn, expected);
                assert_eq!(ability.triggers_only_once, lifetime);
            }
        }
    }

    #[test]
    fn issue_160_cards_use_typed_combat_constraints() {
        let registry = crate::registry::from_embedded().expect("embedded registry");

        let dark_endurance = registry
            .get("dark_endurance")
            .expect("Dark Endurance")
            .primary_face();
        assert!(matches!(
            dark_endurance.cost_modifiers.as_slice(),
            [SpellCostModifier::TargetMatchGenericReduction {
                amount: 1,
                filter: crate::TargetMatchFilter::Battlefield(ObjectFilter {
                    combat_role: Some(CombatRole::Blocking),
                    ..
                }),
            }]
        ));

        let vinebender = registry
            .get("foggy_swamp_vinebender")
            .expect("Foggy Swamp Vinebender");
        let [vinebender_restriction] = vinebender.primary_face().static_abilities.as_slice() else {
            panic!("expected one static ability");
        };
        assert!(matches!(
            &vinebender_restriction.definition,
            StaticAbilityDef::SelfCombatRestriction { restriction, .. }
                if restriction.cant_be_blocked_by[0].power == Some(PowerComparison::AtMost(2))
        ));

        let cavalry = registry
            .get("safewright_cavalry")
            .expect("Safewright Cavalry");
        let [cavalry_restriction] = cavalry.primary_face().static_abilities.as_slice() else {
            panic!("expected one static ability");
        };
        assert!(matches!(
            &cavalry_restriction.definition,
            StaticAbilityDef::SelfCombatRestriction { restriction, .. } if restriction.maximum_blockers == Some(1)
        ));
    }

    #[test]
    fn issue_161_shared_turn_boundary_vocabulary_deserializes() {
        let card = r#"(
            id: "issue_161_turn_boundary_card",
            name: "Issue 161 Turn Boundary Card",
            face_id: "issue_161_turn_boundary_card",
            mana_cost: "{3}",
            types: ["Artifact"],
            static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: UntapsDuringOtherPlayersUntapSteps)],
            triggered_abilities: [(
                ability_id: "triggered_01",
                presentation: Fallback,
                trigger: WhenSelfEntersBattlefield,
                effect: [CreateTokens(
                    token: "issue_161_token",
                    count: 1,
                    sacrifice_timing: Some(ControllerNextTurnEndStep),
                )],
            )],
        )"#;
        let token = r#"(
            id: "issue_161_token",
            name: "Issue 161 Token",
            face_id: "issue_161_token",
            types: ["Artifact"],
        )"#;

        CardRegistry::from_chunks_and_tokens(&[card], &[token])
            .expect("issue 161 shared vocabulary must load");
    }

    #[test]
    fn issue_162_tapped_ordinary_token_vocabulary_deserializes() {
        let card = r#"(
            id: "issue_162_tapped_token_maker",
            name: "Issue 162 Tapped Token Maker",
            face_id: "issue_162_tapped_token_maker",
            mana_cost: "{2}",
            types: ["Sorcery"],
            spell_effect: [CreateTokens(
                token: "issue_162_robot",
                count: 2,
                tapped: true,
            )],
        )"#;
        let token = r#"(
            id: "issue_162_robot",
            name: "Issue 162 Robot",
            face_id: "issue_162_robot",
            types: ["Artifact", "Creature", "Robot"],
            power: 2,
            toughness: 2,
        )"#;

        let registry = CardRegistry::from_chunks_and_tokens(&[card], &[token])
            .expect("ordinary token creation must accept an authored tapped flag");
        let effect = &registry
            .get("issue_162_tapped_token_maker")
            .expect("test card")
            .primary_face()
            .spell_effect[0];
        assert!(matches!(
            effect,
            SpellEffectKind::CreateTokens { tapped: true, .. }
        ));
    }

    #[test]
    fn flat_conditional_card_result_inputs_require_a_program_slot() {
        let make = |prefix: &str, source: &str| {
            format!(
                r#"(
            id: "conditional_result", name: "Conditional Result", face_id: "conditional_result",
            mana_cost: "{{1}}", types: ["Sorcery"], spell_effect: [
                {prefix}
                Conditional(condition: ActivePlayer(players: Controller), effect: Draw(
                    who: EachPlayer, count: Count(CardsMatchingResultForAffectedPlayer(filter: (
                        source: {source}, action: Discard, players: All,
                    )))
                )),
            ],
        )"#
            )
        };
        for prefix in [
            "",
            "GainLife(amount: 1),",
            "Discard(who: EachPlayer, quantity: AnyNumber),",
        ] {
            let card = make(prefix, "PreviousEffect");
            let error = super::from_chunks(&[&card])
                .expect_err("flat PreviousEffect inputs require a bound Program slot");
            assert!(
                error
                    .to_string()
                    .contains("PreviousEffect references require an authored Program"),
                "{error}"
            );
        }
        let card = make("", "Payment");
        let error = super::from_chunks(&[&card]).expect_err("missing payment cost");
        assert!(
            error.to_string().contains("compatible card cost"),
            "{error}"
        );
    }

    #[test]
    fn flat_previous_card_result_requires_a_bound_program_input() {
        let card = r#"(
            id: "bad_previous_result",
            name: "Bad Previous Result",
            face_id: "bad_previous_result",
            mana_cost: "{1}",
            types: ["Sorcery"],
            spell_effect: [
                Draw(count: 1),
                GainLife(amount: Count(CardsMatchingResult(filter: (
                    source: PreviousEffect,
                    action: Discard,
                    players: All,
                    card_type: None,
                )))),
            ],
        )"#;

        let error = super::from_chunks(&[card])
            .expect_err("flat PreviousEffect inputs require a bound Program slot");
        assert!(error
            .to_string()
            .contains("PreviousEffect references require an authored Program"));
    }

    #[test]
    fn resolution_behold_requires_a_typed_program_in_spell_ability_and_modal_lists() {
        let behold = r#"MayBehold(
            who: Controller,
            choice_id: "behold",
            criterion: (required_subtype: "Elf"),
            if_beheld: [GainLife(amount: 1)],
        )"#;
        let spell = format!(
            r#"(
                id: "flat_behold_spell", name: "Flat Behold Spell", face_id: "flat_behold_spell",
                types: ["Instant"], spell_effect: [{behold}],
            )"#
        );
        let ability = format!(
            r#"(
                id: "flat_behold_ability", name: "Flat Behold Ability", face_id: "flat_behold_ability",
                types: ["Enchantment"], triggered_abilities: [(
                    ability_id: "triggered_01", presentation: Fallback,
                    trigger: WhenSelfEntersBattlefield,
                    effect: [{behold}],
                )],
            )"#
        );
        let modal = format!(
            r#"(
                id: "flat_behold_modal", name: "Flat Behold Modal", face_id: "flat_behold_modal",
                types: ["Instant"], modal_spell: (
                    min_modes: 1, max_modes: 1,
                    modes: [(mode_id: "behold", presentation: Fallback, effects: [{behold}])],
                ),
            )"#
        );

        for (label, card) in [("spell", spell), ("ability", ability), ("modal", modal)] {
            let error = super::from_chunks(&[&card]).expect_err(&format!(
                "flat resolution Behold in {label} requires a Program"
            ));
            assert!(
                error
                    .to_string()
                    .contains("resolution MayBehold requires an authored Program"),
                "{label}: {error}"
            );
        }
    }

    #[test]
    fn payment_card_result_requires_a_compatible_authored_cost() {
        let card = r#"(
            id: "bad_payment_result",
            name: "Bad Payment Result",
            face_id: "bad_payment_result",
            mana_cost: "{1}",
            types: ["Sorcery"],
            spell_effect: [GainLife(amount: Count(CardsMatchingResult(filter: (
                source: Payment,
                action: Discard,
                players: Controller,
                card_type: None,
            ))))],
        )"#;

        let error = super::from_chunks(&[card]).expect_err("missing discard cost");
        assert!(error.to_string().contains("compatible card cost"));

        let cast_option = card
            .replace("bad_payment_result", "cast_option_payment_result")
            .replace(
                "spell_effect:",
                r#"cast_cost_groups: [(
                    group_id: "additional_cost",
                    presentation: Fallback,
                    min: 1,
                    max: 1,
                    options: [DiscardCard(option_id: "discard")],
                )],
                spell_effect:"#,
            );
        super::from_chunks(&[&cast_option])
            .expect("a discard cast-cost option backs Payment discard results");

        let activated = r#"(
            id: "activated_payment_result",
            name: "Activated Payment Result",
            face_id: "activated_payment_result",
            types: ["Artifact"],
            activated_abilities: [(
                ability_id: "activated_01",
                presentation: Fallback,
                costs: [Discard],
                effect: [GainLife(amount: Count(CardsMatchingResult(filter: (
                    source: Payment,
                    action: Discard,
                    players: Controller,
                    card_type: None,
                ))))],
            )],
        )"#;
        super::from_chunks(&[activated])
            .expect("an activated ability's own discard cost backs its Payment result");

        let wrong_activated_cost = activated.replace("costs: [Discard]", "costs: [Tap]");
        let error = super::from_chunks(&[&wrong_activated_cost])
            .expect_err("an activated ability cannot borrow a discard receipt from another cost");
        assert!(error.to_string().contains("compatible card cost"));
    }

    #[test]
    fn issue_125_damage_spells_share_their_target_with_the_death_replacement() {
        let registry = crate::registry::from_embedded().expect("embedded registry");
        for (id, expected_damage) in [("lava_coil", 4), ("scorching_dragonfire", 3)] {
            let card = registry.get(id).unwrap_or_else(|| panic!("missing {id}"));
            let face = card.primary_face();
            let [SpellEffectKind::DamageTarget {
                amount: Amount::Fixed(amount),
                target: damage_target,
            }, SpellEffectKind::ExileIfWouldDieThisTurn {
                subject: crate::primitives::ExileInsteadSubject::Target(replacement_target),
            }] = face.spell_effect.as_slice()
            else {
                panic!("{id} must damage and establish the matching death replacement")
            };
            assert_eq!(*amount, expected_damage);
            assert_eq!(damage_target, replacement_target);
            if id == "lava_coil" {
                assert_eq!(damage_target.kind, TargetKind::Creature);
            } else {
                assert!(matches!(
                    damage_target.any_of.as_deref(),
                    Some([
                        ObjectFilter {
                            kind: TargetKind::Creature,
                            ..
                        },
                        ObjectFilter {
                            kind: TargetKind::AnyPermanent,
                            permanent_types,
                            ..
                        },
                    ]) if *permanent_types == [PermanentTypeFilter::Planeswalker]
                ));
            }
            let targeting = face.targeting.as_ref().expect("explicit grouped target");
            assert_eq!(targeting.groups.len(), 1);
            assert_eq!(targeting.groups[0].min, 1);
            assert_eq!(targeting.groups[0].max, 1);
            assert_eq!(targeting.groups[0].effect_indices, [0, 1]);
        }
    }

    #[test]
    fn winged_words_loads_its_conditional_reduction() {
        let registry = crate::registry::from_embedded().expect("embedded registry");
        let card = registry.get("winged_words").expect("Winged Words");
        assert!(matches!(
            card.primary_face().cost_modifiers.as_slice(),
            [SpellCostModifier::ConditionalGenericReduction {
                amount: 1,
                condition: GameCondition::Quantity {
                    count:
                        tricerules_card_model::primitives::CountExpression::BattlefieldCreatures { .. },
                    min: Some(1),
                    max: None,
                },
            }]
        ));
    }

    #[test]
    fn issue_148_warp_cost_survives_flat_face_normalization() {
        let fixture = r#"(id: "warp_test", name: "Warp Test", face_id: "warp_test", mana_cost: "{3}{W}",
            warp_cost: Some("{1}{W}"), types: ["Creature"], power: 3, toughness: 2)"#;
        let registry = super::from_chunks(&[fixture]).expect("Warp face");
        let face = registry.get("warp_test").unwrap().primary_face();
        let serialized = ron::to_string(face).unwrap();
        assert!(
            serialized.contains("warp_cost:Some(\"{1}{W}\")"),
            "Warp must be retained on the normalized face: {serialized}"
        );
    }

    #[test]
    fn issue_148_warp_rejects_nonpermanent_faces() {
        let fixture = r#"(id: "bad_warp", name: "Bad Warp", face_id: "bad_warp", mana_cost: "{3}{W}",
            warp_cost: Some("{1}{W}"), types: ["Sorcery"], spell_effect: [Draw(count: 1)])"#;
        assert!(matches!(super::from_chunks(&[fixture]),
            Err(RegistryError::InvalidCard { reason, .. }) if reason.contains("Warp")));
    }

    #[test]
    fn conditional_reductions_allow_x_and_target_count_increases() {
        let x_cost = r#"(
            id: "bad_x_reduction",
            name: "Bad X Reduction",
            face_id: "bad_x_reduction",
            mana_cost: "{X}{U}",
            cost_modifiers: [ConditionalGenericReduction(
                amount: 1,
                condition: Quantity(count: BattlefieldCreatures(filter: (controllers: Controller, matching: (kind: Creature, required_keywords: [Flying]))), min: Some(1)),
            )],
            types: ["Sorcery"],
            spell_effect: [Draw(count: 1)],
        )"#;
        super::from_chunks(&[x_cost]).expect("X is quoted separately from reductions");

        let target_surcharge = r#"(
            id: "bad_target_surcharge_reduction",
            name: "Bad Target Surcharge Reduction",
            face_id: "bad_target_surcharge_reduction",
            mana_cost: "{U}",
            cost_modifiers: [ConditionalGenericReduction(
                amount: 1,
                condition: Quantity(count: BattlefieldCreatures(filter: (controllers: Controller, matching: (kind: Creature, required_keywords: [Flying]))), min: Some(1)),
            ), IncreasePerTargetBeyondFirst(cost: "{1}")],
            types: ["Sorcery"],
            spell_effect: [DamageTargets(
                amount: 1,
                target: (kind: AnyTarget),
                division: EvenAtResolution,
            )],
        )"#;
        super::from_chunks(&[target_surcharge])
            .expect("target-count increases are quoted before reductions");
    }

    #[test]
    fn block_trigger_filters_reject_contradictory_keywords() {
        let card = r#"(
            id: "bad_block_filter",
            name: "Bad Block Filter",
            face_id: "bad_block_filter",
            mana_cost: "{G}",
            types: ["Creature"],
            power: 1,
            toughness: 1,
            triggered_abilities: [(
                ability_id: "triggered_01",
                presentation: Fallback,
                trigger: WheneverSelfBlocksCreature(attacker: (
                    required_keywords: [Flying],
                    excluded_keywords: [Flying],
                )),
                effect: [PumpTarget(power: 1, toughness: 0, subject: Source)],
            )],
        )"#;
        let error = super::from_chunks(&[card]).expect_err("contradictory filter");
        assert!(matches!(
            error,
            RegistryError::InvalidCard { reason, .. }
                if reason.contains("cannot require and exclude the same keyword")
        ));
    }

    #[test]
    fn issue_127_embedded_cards_load_event_time_power_filters() {
        let registry = crate::registry::from_embedded().expect("embedded registry");

        for card_id in ["vicious_clown", "mentor_of_the_meek"] {
            let card = registry
                .get(card_id)
                .unwrap_or_else(|| panic!("missing {card_id}"));
            assert!(matches!(
                card.primary_face().triggered_abilities.as_slice(),
                [ability]
                    if ability.trigger
                        == TriggerCondition::WheneverPermanentEntersBattlefield {
                            controller: CastTriggerPlayer::Controller,


                            creature_filter: Some(CreatureEventFilter {
                                power: Some(PowerComparison::AtMost(2)),
                                ..Default::default()
                            }), filter: crate::primitives::PermanentEventFilter { permanent_type: Some(PermanentTypeFilter::Creature), exclude_source: true, ..Default::default() },    cardinality: crate::primitives::ZoneEventCardinality::EachObject,}
            ));
        }
    }

    #[test]
    fn issue_127_entry_creature_filters_require_a_creature_type_and_a_predicate() {
        for (permanent_type, creature_filter, expected_reason) in [
            (
                "Land",
                "(power: Some(AtMost(2)))",
                "requires permanent_type Creature",
            ),
            ("Creature", "()", "cannot be empty"),
        ] {
            let card = format!(
                r#"(
                    id: "bad_entry_filter",
                    name: "Bad Entry Filter",
                    face_id: "bad_entry_filter",
                    mana_cost: "{{1}}{{G}}",
                    types: ["Creature"],
                    power: 1,
                    toughness: 1,
                    triggered_abilities: [(
                        ability_id: "triggered_01",
                        presentation: Fallback,
                        trigger: WheneverPermanentEntersBattlefield(
                            filter: (permanent_type: Some({permanent_type})),
                            creature_filter: Some({creature_filter}),
                        ),
                        effect: [Draw(count: 1)],
                    )],
                )"#
            );
            let error = super::from_chunks(&[&card]).expect_err("invalid entry filter");
            assert!(matches!(
                error,
                RegistryError::InvalidCard { reason, .. } if reason.contains(expected_reason)
            ));
        }
    }

    #[test]
    fn trigger_object_references_require_an_object_supplying_trigger() {
        let card = r#"(
            id: "bad_trigger_reference",
            name: "Bad Trigger Reference",
            face_id: "bad_trigger_reference",
            mana_cost: "{G}",
            types: ["Creature"],
            power: 1,
            toughness: 1,
            triggered_abilities: [(
                ability_id: "triggered_01",
                presentation: Fallback,
                trigger: WhenSelfEntersBattlefield,
                effect: [LoseLife(amount: Fixed(2), who: TriggerObjectController)],
            )],
        )"#;
        let error = super::from_chunks(&[card]).expect_err("missing trigger object");
        assert!(matches!(
            error,
            RegistryError::InvalidCard { reason, .. }
                if reason.contains("requires a trigger that supplies an observed object")
        ));
    }

    #[test]
    fn issue_499_split_mana_is_restricted_to_the_exact_activated_cost_and_effect_shape() {
        let invalid_cards = [
            (
                "bad_storage_split_cost",
                r#"(
                    id: "bad_storage_split_cost", name: "Bad Storage Split Cost",
                    face_id: "bad_storage_split_cost", types: ["Artifact"],
                    activated_abilities: [(
                        ability_id: "activated_01", presentation: Fallback,
                        source_zone: Battlefield,
                        costs: [Mana("{X}"), RemoveXStorageCountersFromSource],
                        effect: [ProduceSplitManaFromRemovedStorageCounters(
                            first_color: Blue, second_color: Black,
                        )],
                    )],
                )"#,
            ),
            (
                "bad_storage_counter_cost_without_split_output",
                r#"(
                    id: "bad_storage_counter_cost_without_split_output",
                    name: "Bad Storage Counter Cost Without Split Output",
                    face_id: "bad_storage_counter_cost_without_split_output",
                    types: ["Artifact"],
                    activated_abilities: [(
                        ability_id: "activated_01", presentation: Fallback,
                        source_zone: Battlefield,
                        costs: [Mana("{1}"), RemoveXStorageCountersFromSource],
                        effect: [Draw(count: 1)],
                    )],
                )"#,
            ),
            (
                "bad_storage_split_trigger",
                r#"(
                    id: "bad_storage_split_trigger", name: "Bad Storage Split Trigger",
                    face_id: "bad_storage_split_trigger", types: ["Artifact"],
                    triggered_abilities: [(
                        ability_id: "triggered_01", presentation: Fallback,
                        trigger: WhenSelfEntersBattlefield,
                        effect: [ProduceSplitManaFromRemovedStorageCounters(
                            first_color: Blue, second_color: Black,
                        )],
                    )],
                )"#,
            ),
            (
                "bad_storage_split_nested_trigger",
                r#"(
                    id: "bad_storage_split_nested_trigger", name: "Bad Nested Split Trigger",
                    face_id: "bad_storage_split_nested_trigger", types: ["Artifact"],
                    triggered_abilities: [(
                        ability_id: "triggered_01", presentation: Fallback,
                        trigger: WhenSelfEntersBattlefield,
                        effect: [Conditional(
                            condition: Quantity(count: SourceCounterCount(counter: Storage), min: Some(1)),
                            effect: ProduceSplitManaFromRemovedStorageCounters(
                                first_color: Blue, second_color: Black,
                            ),
                        )],
                    )],
                )"#,
            ),
            (
                "bad_storage_split_reflexive",
                r#"(
                    id: "bad_storage_split_reflexive", name: "Bad Storage Split Reflexive",
                    face_id: "bad_storage_split_reflexive", types: ["Sorcery"],
                    spell_effect: [CreateReflexiveTrigger(ability: (
                        ability_id: "reflexive_01", presentation: Fallback,
                        effect: [ProduceSplitManaFromRemovedStorageCounters(
                            first_color: Blue, second_color: Black,
                        )],
                    ))],
                )"#,
            ),
            (
                "bad_storage_split_nested_reflexive",
                r#"(
                    id: "bad_storage_split_nested_reflexive", name: "Bad Nested Split Reflexive",
                    face_id: "bad_storage_split_nested_reflexive", types: ["Artifact"],
                    triggered_abilities: [(
                        ability_id: "triggered_01", presentation: Fallback,
                        trigger: WhenSelfEntersBattlefield,
                        effect: [CreateReflexiveTrigger(ability: (
                            ability_id: "reflexive_01", presentation: Fallback,
                            effect: [ProduceSplitManaFromRemovedStorageCounters(
                                first_color: Blue, second_color: Black,
                            )],
                        ))],
                    )],
                )"#,
            ),
        ];

        for (id, card) in invalid_cards {
            let error = super::from_chunks(&[card]).expect_err("unsupported split shape");
            assert!(
                matches!(&error, RegistryError::InvalidCard { id: invalid_id, reason }
                    if invalid_id == id && reason.contains("storage-counter split mana")),
                "{id}: {error:?}"
            );
        }
    }

    #[test]
    fn attachment_trigger_shapes_and_event_context_are_validated() {
        let ordinary_permanent = r#"(
            id: "bad_attachment_trigger",
            name: "Bad Attachment Trigger",
            face_id: "bad_attachment_trigger",
            mana_cost: "{2}",
            types: ["Artifact"],
            triggered_abilities: [(
                ability_id: "triggered_01",
                presentation: Fallback,
                trigger: WheneverAttachedObjectAttacks,
                effect: [Draw(count: 1)],
            )],
        )"#;
        let error = super::from_chunks(&[ordinary_permanent])
            .expect_err("ordinary permanent cannot carry an attachment trigger");
        assert!(matches!(
            error,
            RegistryError::InvalidCard { reason, .. }
                if reason.contains("object-attaching Aura or Equipment")
        ));

        let wrong_aura_recipient = r#"(
            id: "bad_player_attachment_trigger",
            name: "Bad Player Attachment Trigger",
            face_id: "bad_player_attachment_trigger",
            mana_cost: "{1}{U}",
            types: ["Enchantment", "Aura"],
            spell_effect: [AuraAttach(target: (kind: Creature))],
            triggered_abilities: [(
                ability_id: "triggered_01",
                presentation: Fallback,
                trigger: WheneverAttachedPlayerIsAttacked,
                effect: [Draw(count: 1)],
            )],
        )"#;
        let error = super::from_chunks(&[wrong_aura_recipient])
            .expect_err("creature Aura cannot observe an attached player");
        assert!(matches!(
            error,
            RegistryError::InvalidCard { reason, .. }
                if reason.contains("player-attaching Aura")
        ));

        let missing_defender = r#"(
            id: "bad_defender_target",
            name: "Bad Defender Target",
            face_id: "bad_defender_target",
            mana_cost: "{1}{R}",
            types: ["Creature"],
            power: 1,
            toughness: 1,
            triggered_abilities: [(
                ability_id: "triggered_01",
                presentation: Fallback,
                trigger: WhenSelfEntersBattlefield,
                effect: [DamageTarget(
                    amount: 1,
                    target: (kind: Creature, controller: DefendingPlayer),
                )],
            )],
        )"#;
        let error = super::from_chunks(&[missing_defender])
            .expect_err("nonattack trigger has no defending player");
        assert!(matches!(
            error,
            RegistryError::InvalidCard { reason, .. }
                if reason.contains("attack trigger that supplies a defender")
        ));
    }

    #[test]
    fn triggered_card_return_destination_preserves_default_and_rejects_hand_entry_fields() {
        fn card(fields: &str) -> String {
            format!(
                r#"(
                id: "return_probe", name: "Return Probe", face_id: "return_probe",
                mana_cost: "{{1}}", types: ["Artifact"],
                triggered_abilities: [(
                    ability_id: "triggered_01", presentation: Fallback,
                    trigger: WheneverPermanentLeavesBattlefield(
                        controller: Controller, filter: (source_only: true),
                        destination: OneOf([Graveyard]), cardinality: EachObject,
                    ),
                    effect: [ReturnTriggeredCard(reference: TriggerObject, from: [Graveyard], {fields})],
                )],
            )"#
            )
        }
        for (fields, hand) in [
            ("", false),
            ("destination: Battlefield,", false),
            ("destination: Hand,", true),
        ] {
            let fixture = card(fields);
            let registry = super::from_chunks(&[&fixture]).expect("valid return destination");
            let effect = &registry
                .get("return_probe")
                .unwrap()
                .primary_face()
                .triggered_abilities[0]
                .effect[0];
            let serialized = ron::ser::to_string(effect).unwrap();
            assert_eq!(
                serialized.contains("destination:"),
                hand,
                "default battlefield destination must not churn generated definitions"
            );
        }
        for field in [
            "tapped: true,",
            "controller: AbilityController,",
            "entry_counters: [(counter: PlusOnePlusOne, count: 1)],",
            "set_types: Some((card_types: [Enchantment])),",
        ] {
            let fixture = card(&format!("destination: Hand, {field}"));
            let error = super::from_chunks(&[&fixture]).expect_err("hand entry fields must reject");
            assert!(
                matches!(&error, RegistryError::InvalidCard { reason, .. }
                if reason.contains("owner-hand return cannot specify battlefield-entry fields")),
                "{field}: {error}"
            );
        }
        for from in ["[]", "[Battlefield]"] {
            let fixture =
                card("destination: Hand,").replace("from: [Graveyard]", &format!("from: {from}"));
            let error =
                super::from_chunks(&[&fixture]).expect_err("invalid return origin must reject");
            assert!(matches!(error, RegistryError::InvalidCard { reason, .. }
                if reason.contains("graveyard and/or exile")));
        }
    }

    #[test]
    fn group_untap_accepts_all_or_any_permanent_type_and_rejects_duplicates() {
        fn probe(types: &str) -> String {
            format!(
                r#"(
                id: "group_untap_probe", name: "Group Untap Probe", face_id: "group_untap_probe",
                mana_cost: "{{4}}", types: ["Artifact"],
                static_abilities: [(ability_id: "static_01", presentation: Fallback,
                    definition: UntapControlledPermanentsDuringOtherPlayersUntapSteps({types}))],
            )"#
            )
        }
        for fields in [
            "",
            "permanent_types: [],",
            "permanent_types: [Artifact],",
            "permanent_types: [Artifact, Creature],",
        ] {
            super::from_chunks(&[&probe(fields)]).expect("all or any listed permanent type");
        }
        let error = super::from_chunks(&[&probe("permanent_types: [Artifact, Artifact],")])
            .expect_err("duplicate group untap types must reject");
        assert!(matches!(error, RegistryError::InvalidCard { reason, .. }
            if reason.contains("group untap permanent types cannot contain duplicates")));
        assert!(super::from_chunks(&[&probe("permanent_types: [Instant],")]).is_err());
    }

    #[test]
    fn exact_trigger_card_return_requires_an_observed_object_context() {
        let fixture = r#"(
            id: "exact_return_probe", name: "Exact Return Probe", face_id: "exact_return_probe",
            mana_cost: "{1}", types: ["Artifact"],
            triggered_abilities: [(
                ability_id: "triggered_01", presentation: Fallback,
                trigger: WhenSelfEntersBattlefield,
                effect: [ReturnTriggeredCard(reference: ExactTriggerObject, from: [Graveyard], destination: Hand)],
            )],
        )"#;
        let error = super::from_chunks(&[fixture]).expect_err("ETB supplies no observed object");
        assert!(matches!(error, RegistryError::InvalidCard { reason, .. }
            if reason.contains("trigger that supplies an observed object")));
    }

    #[test]
    fn observed_object_battlefield_count_requires_a_supplying_trigger() {
        let card = |trigger: &str| {
            format!(
                r#"(
                    id: "observed_count_probe",
                    name: "Observed Count Probe",
                    face_id: "observed_count_probe",
                    mana_cost: "{{1}}",
                    types: ["Enchantment"],
                    triggered_abilities: [(
                        ability_id: "triggered_01",
                        presentation: Fallback,
                        trigger: {trigger},
                        intervening_if: Some(Quantity(
                            count: Cohort(
                                cohort: BattlefieldExcept(
                                    filter: (
                                        controllers: Controller,
                                        matching: (kind: AnyPermanent, permanent_types: [Land], required_subtypes: ["Mountain"]),
                                    ),
                                    except: ObservedObject,
                                ),
                                aggregate: Count,
                            ),
                            min: Some(5),
                        )),
                        effect: [GainLife(amount: 1)],
                    )],
                )"#
            )
        };
        let observing_trigger = "WheneverPermanentEntersBattlefield(controller: Controller, filter: (permanent_type: Some(Land)), creature_filter: None)";
        super::from_chunks(&[&card(observing_trigger)])
            .expect("permanent-entry watcher supplies an observed object generation");

        let leaving_observer = "WheneverPermanentLeavesBattlefield(controller: Controller, filter: (permanent_type: Some(Land)), destination: OneOf([Graveyard]), cardinality: EachObject)";
        let error = super::from_chunks(&[&card(leaving_observer)]).expect_err(
            "a departure observer checks intervening-if before its event object is bound",
        );
        assert!(matches!(error, RegistryError::InvalidCard { reason, .. }
            if reason.contains("requires a permanent-entry observer")));
    }

    #[test]
    fn observed_name_condition_requires_a_permanent_entry_observer() {
        let fixture = r#"(
            id: "observed_name_probe", name: "Observed Name Probe", face_id: "observed_name_probe",
            mana_cost: "{1}", types: ["Enchantment"],
            triggered_abilities: [(
                ability_id: "triggered_01", presentation: Fallback,
                trigger: WhenSelfEntersBattlefield,
                intervening_if: Some(ObservedObjectNameIsUnique),
                effect: [Draw(count: 1)],
            )],
        )"#;
        let error = super::from_chunks(&[fixture])
            .expect_err("a self-entry event does not bind an entering permanent");
        assert!(matches!(error, RegistryError::InvalidCard { reason, .. }
            if reason.contains("requires a permanent-entry observer")));
    }

    #[test]
    fn triggered_graveyard_return_rejects_invalid_entry_counter_lists() {
        for entry_counters in [
            "[(counter: PlusOnePlusOne, count: 0)]",
            "[(counter: PlusOnePlusOne, count: 1), (counter: PlusOnePlusOne, count: 2)]",
        ] {
            let card = format!(
                r#"(
                    id: "bad_entry_counters",
                    name: "Bad Entry Counters",
                    face_id: "bad_entry_counters",
                    mana_cost: "{{1}}{{B}}",
                    types: ["Enchantment", "Aura"],
                    spell_effect: [AuraAttach(target: (kind: Creature))],
                    triggered_abilities: [(
                        ability_id: "triggered_01",
                        presentation: Fallback,
                        trigger: WheneverAttachedObjectDies,
                        effect: [ReturnTriggeredCard(
                            from: [Graveyard],
                            reference: TriggerObject,
                            controller: AbilityController,
                            entry_counters: {entry_counters},
                        )],
                    )],
                )"#
            );
            let error = super::from_chunks(&[&card])
                .expect_err("invalid entry counter list must fail registry load");
            assert!(matches!(
                error,
                RegistryError::InvalidCard { reason, .. }
                    if reason.contains("entry counter")
            ));
        }
    }

    #[test]
    fn triggered_graveyard_return_rejects_an_invalid_type_line_replacement() {
        let card = r#"(
            id: "bad_return_types",
            name: "Bad Return Types",
            face_id: "bad_return_types",
            mana_cost: "{1}{B}",
            types: ["Creature"],
            power: 1,
            toughness: 1,
            triggered_abilities: [(
                ability_id: "triggered_01",
                presentation: Fallback,
                trigger: WhenSelfDies,
                effect: [ReturnTriggeredCard(
                    from: [Graveyard],
                    reference: AbilitySource,
                    set_types: Some((card_types: [])),
                )],
            )],
        )"#;
        let error = super::from_chunks(&[card])
            .expect_err("invalid return type line must fail registry load");
        assert!(matches!(
            error,
            RegistryError::InvalidCard { reason, .. }
                if reason.contains("type-line replacement")
        ));
    }

    #[test]
    fn counter_kinds_accept_supported_keyword_and_stun_but_reject_illegal_keyword_counters() {
        for counter in ["Keyword(Flying)", "Stun"] {
            let card = format!(
                r#"(
                    id: "valid_counter_kind",
                    name: "Valid Counter Kind",
                    face_id: "valid_counter_kind",
                    mana_cost: "{{G}}",
                    types: ["Instant"],
                    spell_effect: [PutCounters(counter: {counter}, count: 1)],
                )"#
            );
            super::from_chunks(&[&card]).expect("supported counter kind must load");
        }

        let invalid = r#"(
            id: "invalid_keyword_counter",
            name: "Invalid Keyword Counter",
            face_id: "invalid_keyword_counter",
            mana_cost: "{G}",
            types: ["Instant"],
            spell_effect: [PutCounters(counter: Keyword(Defender), count: 1)],
        )"#;
        let error = super::from_chunks(&[invalid])
            .expect_err("unsupported keyword counter must fail registry load");
        assert!(
            matches!(
                &error,
                RegistryError::InvalidCard { reason, .. }
                    if reason.contains("not a legal keyword-counter kind")
            ),
            "unexpected registry error: {error:?}"
        );
    }

    #[test]
    fn conditional_self_modifier_rejects_empty_and_recursive_characteristic_shapes() {
        let empty = r#"(
            id: "bad_conditional",
            name: "Bad Conditional",
            face_id: "bad_conditional",
            mana_cost: "{G}",
            types: ["Creature", "Test"],
            power: 1,
            toughness: 1,
            static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: ConditionalSelfModifier(
                condition: ActivePlayer(players: Controller),
            ))],
        )"#;
        let err = CardRegistry::from_chunks_and_tokens(&[empty], &[]).unwrap_err();
        assert!(matches!(
            err,
            RegistryError::InvalidCard { reason, .. }
                if reason.contains("must modify at least one value")
        ));

        let recursive = r#"(
            id: "bad_recursive_conditional",
            name: "Bad Recursive Conditional",
            face_id: "bad_recursive_conditional",
            mana_cost: "{G}",
            types: ["Creature", "Test"],
            power: 1,
            toughness: 1,
            static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: ConditionalSelfModifier(
                condition: Quantity(count: BattlefieldMaximum(filter: (controllers: Controller, matching: (kind: Creature)), characteristic: Power), min: Some(4)),
                delta_power: 1,
            ))],
        )"#;
        let err = CardRegistry::from_chunks_and_tokens(&[recursive], &[]).unwrap_err();
        assert!(matches!(
            err,
            RegistryError::InvalidCard { reason, .. }
                if reason.contains("CR 613.8 dependency ordering")
        ));

        let greatest_power = r#"(
            id: "bad_power_tied_conditional",
            name: "Bad Power Tied Conditional",
            face_id: "bad_power_tied_conditional",
            mana_cost: "{G}",
            types: ["Creature", "Test"],
            power: 1,
            toughness: 1,
            static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: ConditionalSelfModifier(
                condition: ControlsCreatureTiedForGreatestPower,
                delta_power: 1,
            ))],
        )"#;
        let err = CardRegistry::from_chunks_and_tokens(&[greatest_power], &[]).unwrap_err();
        assert!(matches!(
            err,
            RegistryError::InvalidCard { reason, .. }
                if reason.contains("CR 613.8 dependency ordering")
        ));

        let nested_recursive = r#"(
            id: "bad_nested_recursive_conditional",
            name: "Bad Nested Recursive Conditional",
            face_id: "bad_nested_recursive_conditional",
            mana_cost: "{G}",
            types: ["Creature", "Test"],
            power: 1,
            toughness: 1,
            static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: ConditionalSelfModifier(
                condition: AnyOf([
                    ActivePlayer(players: Controller),
                    Quantity(count: BattlefieldMaximum(filter: (controllers: Controller, matching: (kind: Creature)), characteristic: Power), min: Some(4)),
                ]),
                delta_power: 1,
            ))],
        )"#;
        let err = CardRegistry::from_chunks_and_tokens(&[nested_recursive], &[]).unwrap_err();
        assert!(matches!(
            err,
            RegistryError::InvalidCard { reason, .. }
                if reason.contains("CR 613.8 dependency ordering")
        ));
    }

    #[test]
    fn greatest_power_condition_is_rejected_for_every_conditional_characteristic_path() {
        let conditional_type_change = r#"(
            id: "bad_greatest_power_type_change",
            name: "Bad Greatest Power Type Change",
            face_id: "bad_greatest_power_type_change",
            mana_cost: "{G}",
            types: ["Creature", "Test"],
            power: 1,
            toughness: 1,
            static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: ConditionalSelfModifier(
                condition: ControlsCreatureTiedForGreatestPower,
                remove_creature: true,
            ))],
        )"#;
        let error = CardRegistry::from_chunks_and_tokens(&[conditional_type_change], &[])
            .expect_err("greatest-power conditions cannot drive conditional self characteristics");
        assert!(matches!(
            error,
            RegistryError::InvalidCard { reason, .. }
                if reason.contains("CR 613.8")
        ));

        let attached_type_change = r#"(
            id: "bad_attached_greatest_power_type_change",
            name: "Bad Attached Greatest Power Type Change",
            face_id: "bad_attached_greatest_power_type_change",
            mana_cost: "{1}{G}",
            types: ["Enchantment", "Aura"],
            spell_effect: [AuraAttach(target: (kind: Creature))],
            static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: AttachedModifier(
                condition: Some(ControlsCreatureTiedForGreatestPower),
                set_types: Some((card_types: [Artifact])),
            ))],
        )"#;
        let error = CardRegistry::from_chunks_and_tokens(&[attached_type_change], &[])
            .expect_err("greatest-power conditions cannot drive attached characteristic layers");
        assert!(matches!(
            error,
            RegistryError::InvalidCard { reason, .. }
                if reason.contains("CR 613.8")
        ));
    }

    #[test]
    fn issue_115_rejects_invalid_attachment_observer_and_condition_shapes() {
        let bad_trigger = r#"(
            id: "bad_damage_observer",
            name: "Bad Damage Observer",
            face_id: "bad_damage_observer",
            mana_cost: "{2}",
            types: ["Artifact"],
            triggered_abilities: [(
                ability_id: "triggered_01",
                presentation: Fallback,
                trigger: WheneverAttachedObjectIsDealtDamage,
                effect: [Draw(count: 1)],
            )],
        )"#;
        let error = super::from_chunks(&[bad_trigger]).expect_err("nonattachment observer");
        assert!(matches!(
            error,
            RegistryError::InvalidCard { reason, .. }
                if reason.contains("object-attaching Aura or Equipment")
        ));

        let conditioned_ability = r#"(
            id: "bad_conditioned_grant",
            name: "Bad Conditioned Grant",
            face_id: "bad_conditioned_grant",
            mana_cost: "{2}",
            types: ["Artifact", "Equipment"],
            static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: AttachedModifier(
                condition: Some(ActivePlayer(players: Controller)),
                activated_abilities: [(
                    ability_id: "triggered_01",
                    presentation: Fallback,
                    costs: [Tap],
                    effect: [ProduceMana(options: [(g: 1)])],
                )],
            ))],
        )"#;
        let error =
            super::from_chunks(&[conditioned_ability]).expect_err("conditioned ability grant");
        assert!(matches!(
            error,
            RegistryError::InvalidCard { reason, .. }
                if reason.contains("only supports characteristic modifiers")
        ));

        let power_dependency = r#"(
            id: "bad_attached_dependency",
            name: "Bad Attached Dependency",
            face_id: "bad_attached_dependency",
            mana_cost: "{2}",
            types: ["Artifact", "Equipment"],
            static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: AttachedModifier(
                condition: Some(Quantity(count: BattlefieldMaximum(filter: (controllers: Controller, matching: (kind: Creature)), characteristic: Power), min: Some(4))),
                keywords: [FirstStrike],
            ))],
        )"#;
        let error = super::from_chunks(&[power_dependency])
            .expect_err("power-dependent attached characteristics");
        assert!(matches!(
            error,
            RegistryError::InvalidCard { reason, .. }
                if reason.contains("CR 613.8 dependency ordering")
        ));
        let tied_power_dependency = r#"(
            id: "bad_attached_tied_power_dependency",
            name: "Bad Attached Tied Power Dependency",
            face_id: "bad_attached_tied_power_dependency",
            mana_cost: "{2}",
            types: ["Artifact", "Equipment"],
            static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: AttachedModifier(
                condition: Some(ControlsCreatureTiedForGreatestPower),
                keywords: [FirstStrike],
            ))],
        )"#;
        let error = super::from_chunks(&[tied_power_dependency])
            .expect_err("greatest-power-conditioned attached characteristics");
        assert!(matches!(
            error,
            RegistryError::InvalidCard { reason, .. }
                if reason.contains("CR 613.8 dependency ordering")
        ));
    }

    /// #543: one CR 613.8 rule governs layered-effect conditions. Battlefield reads through layer
    /// 5 (types, control, names, mana value) are admitted by every layered consumer; keyword and
    /// power reads are rejected by the same rule wherever they appear.
    #[test]
    fn issue_543_layered_conditions_share_one_dependency_rule() {
        let anthem = |condition: &str| {
            format!(
                r#"(id: "gated_anthem", name: "Gated Anthem", face_id: "gated_anthem",
                mana_cost: "{{W}}", types: ["Enchantment"],
                static_abilities: [(ability_id: "static_01", presentation: Fallback,
                    definition: AnthemPt(filter: (controller: Some(YouControl)),
                        delta_power: 1, delta_toughness: 0, condition: Some({condition})))])"#
            )
        };
        let self_modifier = |condition: &str| {
            format!(
                r#"(id: "gated_self", name: "Gated Self", face_id: "gated_self",
                mana_cost: "{{G}}", types: ["Creature", "Test"], power: 1, toughness: 1,
                static_abilities: [(ability_id: "static_01", presentation: Fallback,
                    definition: ConditionalSelfModifier(condition: {condition}, delta_power: 1))])"#
            )
        };
        let attached = |condition: &str| {
            format!(
                r#"(id: "gated_equipment", name: "Gated Equipment", face_id: "gated_equipment",
                mana_cost: "{{2}}", types: ["Artifact", "Equipment"],
                static_abilities: [(ability_id: "static_01", presentation: Fallback,
                    definition: AttachedModifier(condition: Some({condition}), delta_power: 1))])"#
            )
        };
        let creatures = "Quantity(count: BattlefieldCreatures(filter: (controllers: Controller, matching: (kind: Creature))), min: Some(3))";
        let more_lands = "ForPlayers(players: Relative(Opponents), quantifier: Any, predicate: HasMoreThanController(metric: LandCount))";
        let more_creatures = "ForPlayers(players: Relative(Opponents), quantifier: Any, predicate: HasMoreThanController(metric: CreatureCount))";
        let names = "Quantity(count: Cohort(cohort: Battlefield((controllers: Controller, matching: (kind: AnyPermanent, permanent_types: [Land]))), aggregate: DistinctNames), min: Some(3))";
        let flyers = "Quantity(count: BattlefieldCreatures(filter: (controllers: Controller, matching: (kind: Creature, required_keywords: [Flying]))), min: Some(1))";
        let total_power = "Quantity(count: BattlefieldPowerSum(filter: (controllers: Controller, matching: (kind: Creature))), min: Some(8))";
        for build in [
            &anthem as &dyn Fn(&str) -> String,
            &self_modifier,
            &attached,
        ] {
            for condition in [creatures, more_lands, more_creatures, names] {
                let card = build(condition);
                super::from_chunks(&[card.as_str()])
                    .unwrap_or_else(|error| panic!("{condition} must load: {error}"));
            }
            for condition in [flyers, total_power] {
                let card = build(condition);
                let error = super::from_chunks(&[card.as_str()])
                    .expect_err(condition)
                    .to_string();
                assert!(
                    error.contains("CR 613.8 dependency ordering"),
                    "{condition}: {error}"
                );
            }
        }
    }

    /// #549: a layered condition is checked against each layer its effect writes. A reading of
    /// an earlier, finished layer is admitted; a reading of the written layer itself is admitted
    /// only where the engine dependency-orders that layer (types, CR 613.8a), and a reading of a
    /// later layer never is. Devotion reads mana costs and control, so the gods stay admitted.
    #[test]
    fn issue_549_layered_conditions_are_checked_per_written_layer() {
        let self_type = |condition: &str| {
            format!(
                r#"(id: "gated_type", name: "Gated Type", face_id: "gated_type",
                mana_cost: "{{G}}", types: ["Creature", "Test"], power: 1, toughness: 1,
                static_abilities: [(ability_id: "static_01", presentation: Fallback,
                    definition: ConditionalSelfModifier(condition: {condition}, remove_creature: true))])"#
            )
        };
        let attached = |modifier: &str, condition: &str| {
            format!(
                r#"(id: "gated_aura", name: "Gated Aura", face_id: "gated_aura",
                mana_cost: "{{2}}", types: ["Artifact", "Equipment"],
                static_abilities: [(ability_id: "static_01", presentation: Fallback,
                    definition: AttachedModifier(condition: Some({condition}), {modifier}))])"#
            )
        };
        let devotion = "Quantity(count: Devotion(color: Green), max: Some(4))";
        let creatures = "Quantity(count: BattlefieldCreatures(filter: (controllers: Controller, matching: (kind: Creature))), min: Some(3))";
        let artifacts = "Quantity(count: BattlefieldPermanents(filter: (controllers: Controller, matching: (kind: AnyPermanent, permanent_types: [Artifact]))), min: Some(2))";
        let permanents = "Quantity(count: BattlefieldPermanents(filter: (controllers: Controller)), min: Some(5))";
        let cheap = "Quantity(count: BattlefieldPermanents(filter: (controllers: Controller, matching: (kind: AnyPermanent, max_mana_value: Some(1)))), min: Some(2))";
        let red = "Quantity(count: BattlefieldPermanents(filter: (controllers: Controller, matching: (kind: AnyPermanent, is_color: Some(Red)))), min: Some(1))";
        let names = "Quantity(count: Cohort(cohort: Battlefield((controllers: Controller)), aggregate: DistinctNames), min: Some(3))";
        let set_name = "set_name: Some(\"Renamed\")";
        let set_colors = "set_colors: Some([Red])";
        let add_artifact = "add_types: (card_types: [Artifact])";

        let admitted = [
            self_type(devotion),
            self_type(creatures),
            self_type(artifacts),
            self_type(permanents),
            attached(add_artifact, artifacts),
            attached(set_colors, creatures),
            attached(set_name, cheap),
            attached(set_name, permanents),
        ];
        for card in &admitted {
            super::from_chunks(&[card.as_str()])
                .unwrap_or_else(|error| panic!("{card} must load: {error}"));
        }
        let rejected = [
            (
                self_type(red),
                "colors (layer 5): that layer is not yet applied",
            ),
            (
                attached(add_artifact, red),
                "colors (layer 5): that layer is not yet applied",
            ),
            (
                attached(set_colors, red),
                "colors (layer 5): it writes that layer itself",
            ),
            (
                attached(set_name, names),
                "names (layer 3): it writes that layer itself",
            ),
            (
                attached(set_name, creatures),
                "types (layer 4): that layer is not yet applied",
            ),
        ];
        for (card, expected) in rejected {
            let error = super::from_chunks(&[card.as_str()])
                .expect_err(&card)
                .to_string();
            assert!(error.contains(expected), "{card}: {error}");
            assert!(error.contains("CR 613.8 dependency ordering"), "{error}");
        }
    }

    #[test]
    fn issue_116_rejects_power_dependent_conditioned_anthems() {
        let power_dependency = r#"(
            id: "bad_conditioned_anthem",
            name: "Bad Conditioned Anthem",
            face_id: "bad_conditioned_anthem",
            mana_cost: "{2}{W}",
            types: ["Creature", "Test"],
            power: 2,
            toughness: 2,
            static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: AnthemKeyword(
                filter: (controller: YouControl),
                condition: Quantity(count: BattlefieldMaximum(filter: (controllers: Controller, matching: (kind: Creature)), characteristic: Power), min: Some(4)),
                keyword: FirstStrike,
            ))],
        )"#;
        let error = super::from_chunks(&[power_dependency])
            .expect_err("power-dependent conditioned anthem");
        assert!(matches!(
            error,
            RegistryError::InvalidCard { reason, .. }
                if reason.contains("CR 613.8 dependency ordering")
        ));

        let tied_power_dependency = r#"(
            id: "bad_tied_power_conditioned_anthem",
            name: "Bad Tied Power Conditioned Anthem",
            face_id: "bad_tied_power_conditioned_anthem",
            mana_cost: "{2}{W}",
            types: ["Creature", "Test"],
            power: 2,
            toughness: 2,
            static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: AnthemKeyword(
                filter: (controller: YouControl),
                condition: ControlsCreatureTiedForGreatestPower,
                keyword: FirstStrike,
            ))],
        )"#;
        let error = super::from_chunks(&[tied_power_dependency])
            .expect_err("greatest-power-conditioned anthem");
        assert!(matches!(
            error,
            RegistryError::InvalidCard { reason, .. }
                if reason.contains("CR 613.8 dependency ordering")
        ));
    }

    #[test]
    fn token_trigger_validation_rejects_empty_effects() {
        let empty_effect = r#"(
            id: "bad_token",
            name: "Bad",
            face_id: "bad",
            types: ["Creature", "Bad"],
            colors: [Red],
            power: 1,
            toughness: 1,
            triggered_abilities: [(
                ability_id: "triggered_01",
                presentation: Fallback,
                trigger: WheneverPlayerCastsSpell(caster: Controller, filter: (card_type: Some(Noncreature))),
                effect: [],
            )],
        )"#;
        let err = CardRegistry::from_chunks_and_tokens(&[], &[empty_effect]).unwrap_err();
        assert!(matches!(
            err,
            RegistryError::InvalidCard { reason, .. }
                if reason.contains("requires exactly one of effect, program, or modal")
        ));
    }

    #[test]
    fn target_filter_rejects_required_and_excluded_keyword_overlap() {
        let bad = r#"(
            id: "contradictory_filter",
            name: "Contradictory Filter",
            face_id: "contradictory_filter",
            mana_cost: "{W}",
            types: ["Instant"],
            spell_effect: [Destroy(subject: Chosen((
                kind: Creature,
                required_keywords: [Flying],
                excluded_keywords: [Flying],
            )))],
        )"#;
        let err = super::from_chunks(&[bad]).expect_err("overlap must be rejected");
        assert!(matches!(
            err,
            RegistryError::InvalidCard { reason, .. }
                if reason.contains("both require and exclude keyword Flying")
        ));
    }

    #[test]
    fn spell_effects_deserialize_from_ron() {
        let reg = crate::registry::from_embedded().unwrap();
        assert_eq!(
            reg.get("angels_mercy").unwrap().primary_face().spell_effect,
            vec![SpellEffectKind::GainLife {
                amount: Amount::Fixed(7),
                who: tricerules_card_model::primitives::PlayerRecipient::Controller,
            }]
        );
        assert_eq!(
            reg.get("lightning_bolt")
                .unwrap()
                .primary_face()
                .spell_effect,
            vec![SpellEffectKind::DamageTarget {
                amount: Amount::Fixed(3),
                target: ObjectFilter {
                    kind: TargetKind::AnyTarget,
                    ..Default::default()
                },
            }]
        );
        assert_eq!(
            reg.get("mind_sculpt").unwrap().primary_face().spell_effect,
            vec![SpellEffectKind::MillTargetPlayer {
                count: crate::primitives::Amount::Fixed(7),
                target: ObjectFilter {
                    kind: TargetKind::OpponentPlayer,
                    ..Default::default()
                },
            }]
        );
        assert_eq!(
            reg.get("crippling_chill")
                .unwrap()
                .primary_face()
                .spell_effect,
            vec![
                SpellEffectKind::Tap {
                    subject: EffectSubject::Chosen(Box::new(ObjectFilter::default_creature())),
                },
                SpellEffectKind::SkipNextUntap {
                    target: ObjectFilter::default_creature(),
                },
                SpellEffectKind::Draw {
                    who: PlayerRecipient::Controller,
                    count: Amount::Fixed(1),
                },
            ]
        );
    }

    #[test]
    fn startup_validation_rejects_incompatible_target_filter() {
        // A player-life effect pointed at a creature is invalid card data.
        let bad = r#"(
            id: "bad_card",
            name: "Bad Card",
            face_id: "bad_card",
            mana_cost: "{W}",
            types: ["Instant"],
            spell_effect: [TargetPlayerGainsLife(amount: 3, target: (kind: Creature))],
        )"#;
        assert!(CardRegistry::from_chunks_and_tokens(&[bad], &[]).is_err());
    }

    #[test]
    fn load_rejects_creature_scoped_combat_prevention_aimed_at_a_player() {
        let bad = r#"(
            id: "bad_combat_prevention",
            name: "Bad Combat Prevention",
            face_id: "bad_combat_prevention",
            mana_cost: "{W}",
            types: ["Instant"],
            spell_effect: [
                PreventAllCombatDamageToTargetTurn(target: (kind: AnyPlayer)),
            ],
        )"#;
        let err = super::from_chunks(&[bad]).unwrap_err();
        assert!(matches!(
            err,
            RegistryError::InvalidCard { ref reason, .. }
                if reason.contains("requires a creature target filter")
        ));
    }

    /// CR 701.19 / 701.20: tapping and untapping act on permanents, so a player-kind filter on
    /// either is invalid card data and must not survive registry load.
    #[test]
    fn load_rejects_tap_or_untap_aimed_at_a_player() {
        for effect in ["Tap", "Untap", "SkipNextUntap"] {
            let bad = format!(
                r#"(
            id: "bad_{}",
            name: "Bad {}",
            face_id: "bad",
            mana_cost: "{{U}}",
            types: ["Instant"],
            spell_effect: [{}({})],
        )"#,
                effect.to_lowercase(),
                effect,
                effect,
                if effect == "SkipNextUntap" {
                    "target: (kind: AnyPlayer)"
                } else {
                    "subject: Chosen((kind: AnyPlayer))"
                }
            );
            let err = super::from_chunks(&[&bad]).unwrap_err();
            assert!(
                matches!(err, RegistryError::InvalidCard { .. }),
                "{effect} at a player should be rejected, got {err:?}"
            );
        }
    }

    #[test]
    fn load_rejects_invalid_intervening_game_condition() {
        let bad = r#"(
            id: "bad_end_step_condition",
            name: "Bad End Step Condition",
            face_id: "bad_end_step_condition",
            mana_cost: "{G}",
            types: ["Creature"],
            power: 1,
            toughness: 1,
            triggered_abilities: [(
                ability_id: "triggered_01",
                presentation: Fallback,
                trigger: AtBeginningOfEndStep(player: Controller),
                intervening_if: Some(Quantity(count: CreatureDeathsThisTurn, min: None, max: None)),
                effect: [Draw(count: 1)],
            )],
        )"#;
        let err = super::from_chunks(&[bad]).unwrap_err();
        assert!(
            matches!(err, RegistryError::InvalidCard { ref reason, .. } if reason.contains("requires at least one"))
        );
    }

    #[test]
    fn load_rejects_source_untap_in_a_spell_definition() {
        let bad = r#"(
            id: "bad_source_untap",
            name: "Bad Source Untap",
            face_id: "bad_source_untap",
            mana_cost: "{G}",
            types: ["Instant"],
            spell_effect: [Untap(subject: Source)],
        )"#;
        let err = super::from_chunks(&[bad]).unwrap_err();
        assert!(
            matches!(err, RegistryError::InvalidCard { ref reason, .. } if reason.contains("source-bound effects"))
        );
    }

    /// `LoseLife(amount: TargetManaValue)` reads a sibling effect's target, so a list without
    /// an object-targeting effect is invalid data — it would silently resolve to 0 life.
    #[test]
    fn load_rejects_target_mana_value_without_an_object_target() {
        let bad = r#"(
            id: "bad_lose_life",
            name: "Bad Lose Life",
            face_id: "bad_lose_life",
            mana_cost: "{B}",
            types: ["Sorcery"],
            spell_effect: [LoseLife(amount: TargetManaValue)],
        )"#;
        let err = super::from_chunks(&[bad]).unwrap_err();
        assert!(matches!(err, RegistryError::InvalidCard { ref id, .. } if id == "bad_lose_life"));

        // A player target is not enough either — players have no mana value.
        let bad_player_target = r#"(
            id: "bad_lose_life_player",
            name: "Bad Lose Life Player",
            face_id: "bad_lose_life_player",
            mana_cost: "{B}",
            types: ["Sorcery"],
            spell_effect: [
                MillTargetPlayer(count: 2, target: (kind: AnyPlayer)),
                LoseLife(amount: TargetManaValue),
            ],
        )"#;
        let err = super::from_chunks(&[bad_player_target]).unwrap_err();
        assert!(
            matches!(err, RegistryError::InvalidCard { ref id, .. } if id == "bad_lose_life_player")
        );

        // Paired with a graveyard-card target (Reanimate's shape) it loads.
        let good = r#"(
            id: "good_lose_life",
            name: "Good Lose Life",
            face_id: "good_lose_life",
            mana_cost: "{B}",
            types: ["Sorcery"],
            spell_effect: [
                MoveGraveyardCards(
                    filter: (owner: AnyPlayer, card: Some((card_type: Some(Creature)))),
                    destination: Battlefield(tapped: false),
                ),
                LoseLife(amount: TargetManaValue),
            ],
        )"#;
        assert!(super::from_chunks(&[good]).is_ok());

        // A fixed amount never needs a target.
        let fixed = r#"(
            id: "fixed_lose_life",
            name: "Fixed Lose Life",
            face_id: "fixed_lose_life",
            mana_cost: "{B}",
            types: ["Sorcery"],
            spell_effect: [LoseLife(amount: Fixed(2))],
        )"#;
        assert!(super::from_chunks(&[fixed]).is_ok());
    }

    #[test]
    fn load_rejects_invalid_triggered_ability_effect() {
        let bad = r#"(
            id: "bad_trigger",
            name: "Bad Trigger",
            face_id: "bad_trigger",
            mana_cost: "{G}",
            types: ["Creature"],
            power: 1,
            toughness: 1,
            triggered_abilities: [
                (
                    ability_id: "triggered_01",
                    presentation: Fallback,
                    trigger: WhenSelfEntersBattlefield,
                    effect: [TargetPlayerGainsLife(amount: 3, target: (kind: Creature))],
                ),
            ],
        )"#;
        let err = super::from_chunks(&[bad]).unwrap_err();
        assert!(matches!(err, RegistryError::InvalidCard { ref id, .. } if id == "bad_trigger"));
    }

    #[test]
    fn load_rejects_attack_recipients_on_triggers_without_combat_context() {
        let bad = r#"(
            id: "bad_defender_recipient",
            name: "Bad Defender Recipient",
            face_id: "bad_defender_recipient",
            mana_cost: "{R}",
            types: ["Creature"],
            power: 1,
            toughness: 1,
            triggered_abilities: [(
                ability_id: "triggered_01",
                presentation: Fallback,
                trigger: WhenSelfEntersBattlefield,
                effect: [DamagePlayer(amount: 1, who: DefendingPlayer)],
            )],
        )"#;
        let err = super::from_chunks(&[bad]).unwrap_err();
        assert!(matches!(
            err,
            RegistryError::InvalidCard { ref id, ref reason }
                if id == "bad_defender_recipient" && reason.contains("defending-player")
        ));
    }

    /// CR 608.2: an ability may carry several effects, resolved in written order — the same
    /// shape as a spell's `spell_effect`. Both ability kinds accept a list, and the per-effect
    /// context validation still runs on every element (the `Source`-in-a-spell rejection below
    /// proves the per-element half).
    #[test]
    fn abilities_accept_multiple_effects() {
        let card = r#"(
            id: "multi_effect",
            name: "Multi Effect",
            face_id: "multi_effect",
            mana_cost: "{B}",
            types: ["Enchantment"],
            activated_abilities: [
                (
                    ability_id: "activated_01",
                    presentation: Fallback,
                    costs: [Mana("{1}")],
                    effect: [Draw(count: 1), LoseLife(amount: Fixed(1))],
                ),
            ],
            triggered_abilities: [
                (
                    ability_id: "triggered_01",
                    presentation: Fallback,
                    trigger: WhenSelfEntersBattlefield,
                    effect: [GainLife(amount: 2), Draw(count: 1)],
                ),
            ],
        )"#;
        let reg = super::from_chunks(&[card]).expect("multi-effect abilities load");
        let def = reg.get("multi_effect").expect("card present");
        let face = def.primary_face();
        assert_eq!(face.activated_abilities[0].effect.len(), 2);
        assert_eq!(face.triggered_abilities[0].effect.len(), 2);
        // Order is the authored order — the engine resolves the list front to back.
        assert!(matches!(
            face.triggered_abilities[0].effect[0],
            SpellEffectKind::GainLife { .. }
        ));
    }

    /// A many-effect ability outside the typed rider vocabulary is *not* a mana ability
    /// (CR 605.1a), so it resolves on the stack. Its mana must use the stack-resolving
    /// `AddMana`; a `ProduceMana` output there would never execute and fails to load.
    #[test]
    fn mana_options_requires_produce_mana_to_be_the_only_effect() {
        let card = |first_effect: &str| {
            format!(
                r#"(
            id: "impure_mana",
            name: "Impure Mana",
            face_id: "impure_mana",
            mana_cost: "{{1}}",
            types: ["Artifact"],
            activated_abilities: [
                (
                    ability_id: "activated_01",
                    presentation: Fallback,
                    costs: [Tap],
                    effect: [{first_effect}, LoseLife(amount: Fixed(1))],
                ),
                (
                    ability_id: "activated_02",
                    presentation: Fallback,
                    costs: [Tap],
                    effect: [ProduceMana(options: [(c: 1)])],
                ),
            ],
        )"#
            )
        };
        let rejected = super::from_chunks(&[&card("ProduceMana(options: [(c: 1)])")])
            .expect_err("a stack ability cannot carry mana-ability output");
        assert!(rejected.to_string().contains("AddMana"), "{rejected}");

        let reg = super::from_chunks(&[&card("AddMana(amount: (c: 1), retention: EndOfStep)")])
            .expect("card loads");
        let face = reg.get("impure_mana").unwrap().primary_face();
        assert!(face.activated_abilities[0].mana_options().is_none());
        assert!(face.activated_abilities[1].mana_options().is_some());
    }

    /// Triggered abilities here always use the stack (CR 605.1b/605.4a immediate triggered mana
    /// abilities are not modeled), so mana-ability output in one would never execute.
    #[test]
    fn triggered_abilities_add_mana_only_with_add_mana() {
        let card = |effect: &str| {
            format!(
                r#"(
            id: "triggered_mana",
            name: "Triggered Mana",
            face_id: "triggered_mana",
            mana_cost: "{{1}}",
            types: ["Artifact"],
            triggered_abilities: [(
                ability_id: "triggered_01",
                presentation: Fallback,
                trigger: WhenSelfEntersBattlefield,
                effect: [{effect}],
            )],
        )"#
            )
        };
        let rejected = super::from_chunks(&[&card("ProduceMana(options: [(g: 1)])")])
            .expect_err("a stack trigger cannot carry mana-ability output");
        assert!(rejected.to_string().contains("AddMana"), "{rejected}");
        super::from_chunks(&[&card("AddMana(amount: (g: 1), retention: EndOfStep)")])
            .expect("a stack trigger adds mana with AddMana");
    }

    /// A self-pump trigger (the replacement for the old `TriggeredEffect::PumpSelf`) loads,
    /// while the same `Source` subject in a spell's effect list is rejected at load.
    #[test]
    fn self_pump_trigger_loads_but_self_in_spell_rejected() {
        let good = r#"(
            id: "self_pumper",
            name: "Self Pumper",
            face_id: "self_pumper",
            mana_cost: "{G}",
            types: ["Creature"],
            power: 1,
            toughness: 1,
            triggered_abilities: [
                (
                    ability_id: "triggered_01",
                    presentation: Fallback,
                    trigger: AtBeginningOfUpkeep(player: Controller),
                    effect: [PumpTarget(power: 1, toughness: 1, subject: Source)],
                ),
            ],
        )"#;
        assert!(super::from_chunks(&[good]).is_ok());

        let bad = r#"(
            id: "self_spell",
            name: "Self Spell",
            face_id: "self_spell",
            mana_cost: "{G}",
            types: ["Instant"],
            spell_effect: [PumpTarget(power: 1, toughness: 1, subject: Source)],
        )"#;
        let err = super::from_chunks(&[bad]).unwrap_err();
        assert!(matches!(err, RegistryError::InvalidCard { ref id, .. } if id == "self_spell"));
    }

    /// Authoring convention (not a wire contract): every card's id is the slug of its name.
    /// Catches id/name typos in current and future RON; Phase 6 codegen reuses `slugify`.
    #[test]
    fn card_ids_follow_slug_convention() {
        let reg = crate::registry::from_embedded().unwrap();
        for def in reg.definitions() {
            assert_eq!(
                def.id,
                crate::slug::slugify(&def.name),
                "card '{}': id does not match slugify(name)",
                def.name
            );
        }
    }

    /// CR 709/712/715: a multi-face card loads with a `faces` vec, resolves to the card id by
    /// either its whole-card `//` name or either face name, and each face exposes its own
    /// characteristics. The slug invariant (tested above) covers the `//` whole-card name.
    #[test]
    fn preparation_inset_name_is_not_an_alias_for_a_physical_deck_card() {
        let registry = crate::registry::from_embedded().unwrap();
        assert_eq!(
            registry.id_for_name("Infirmary Healer"),
            Some("infirmary_healer_stream_of_life")
        );
        assert_eq!(
            registry.id_for_name("Infirmary Healer // Stream of Life"),
            Some("infirmary_healer_stream_of_life")
        );
        assert_eq!(
            registry.id_for_name("Stream of Life"),
            Some("stream_of_life"),
            "the independently printed Stream of Life is registered as its own normal card"
        );
    }

    #[test]
    fn multiface_card_loads_and_resolves_by_face_name() {
        let reg = crate::registry::from_embedded().unwrap();
        let def = reg.get("fire_ice").expect("fire_ice loaded");
        assert_eq!(def.face_count(), 2);
        assert!(def.is_multiface());
        // Whole-card name and both face names all resolve to the one card id.
        assert_eq!(reg.id_for_name("Fire // Ice"), Some("fire_ice"));
        assert_eq!(reg.id_for_name("Fire"), Some("fire_ice"));
        assert_eq!(reg.id_for_name("Ice"), Some("fire_ice"));
        // Each face carries its own cost/types.
        let fire = def.face(0).unwrap();
        let ice = def.face(1).unwrap();
        assert_eq!(fire.name, "Fire");
        assert_eq!(ice.name, "Ice");
        assert!(fire.is_instant && ice.is_instant);
        assert!(!fire.is_permanent() && !ice.is_permanent());
    }

    /// The flat authoring schema (`mana_cost`/`types`/… at the top level) is normalized into
    /// `faces[0]` at load, so the runtime definition is faces-only for single-face cards too.
    #[test]
    fn flat_authoring_becomes_a_single_face() {
        let reg = crate::registry::from_embedded().unwrap();
        let def = reg.get("grizzly_bears").expect("grizzly_bears loaded");
        assert_eq!(def.face_count(), 1);
        assert!(!def.is_multiface());
        let face = def.primary_face();
        assert_eq!(face.name, def.name);
        assert_eq!(face.mana_cost.to_string(), "{1}{G}");
        assert_eq!((face.power, face.toughness), (Some(2), Some(2)));
        assert!(face.is_creature && face.is_permanent());
    }

    /// The layout and the authored `faces` list must agree: a multi-face layout has to author
    /// faces, and a `Normal` card must not (its lone face is the flat fields).
    #[test]
    fn load_rejects_layout_and_faces_disagreement() {
        let faceless_split = r#"(
            id: "faceless_split",
            name: "Faceless Split",
            face_id: "faceless_split",
            layout: Split,
            mana_cost: "{R}",
            types: ["Instant"],
        )"#;
        let err = super::from_chunks(&[faceless_split]).unwrap_err();
        match err {
            RegistryError::InvalidCard { id, reason } => {
                assert_eq!(id, "faceless_split");
                assert!(reason.contains("requires an authored `faces` list"));
            }
            other => panic!("expected InvalidCard, got {other:?}"),
        }

        let normal_with_faces = r#"(
            id: "normal_with_faces",
            name: "Normal With Faces",
            faces: [
                (name: "A", face_id: "a", mana_cost: "{R}", types: ["Instant"]),
                (name: "B", face_id: "b", mana_cost: "{U}", types: ["Instant"]),
            ],
        )"#;
        let err = super::from_chunks(&[normal_with_faces]).unwrap_err();
        match err {
            RegistryError::InvalidCard { id, reason } => {
                assert_eq!(id, "normal_with_faces");
                assert!(reason.contains("Normal-layout card"));
            }
            other => panic!("expected InvalidCard, got {other:?}"),
        }
    }

    #[test]
    fn load_rejects_invalid_room_shape() {
        let one_door = r#"(
            id: "one_door",
            name: "One Door",
            layout: Room,
            faces: [(name: "Only Door", face_id: "only_door", mana_cost: "{2}", types: ["Enchantment", "Room"])],
        )"#;
        let err = super::from_chunks(&[one_door]).unwrap_err();
        assert!(
            matches!(err, RegistryError::InvalidCard { reason, .. } if reason.contains("exactly two doors"))
        );

        let mismatched_types = r#"(
            id: "mismatched_room",
            name: "Mismatched Room",
            layout: Room,
            faces: [
                (name: "Left", face_id: "left", mana_cost: "{2}", types: ["Enchantment", "Room"]),
                (name: "Right", face_id: "right", mana_cost: "{3}", types: ["Artifact"]),
            ],
        )"#;
        let err = super::from_chunks(&[mismatched_types]).unwrap_err();
        assert!(
            matches!(err, RegistryError::InvalidCard { reason, .. } if reason.contains("shared type line"))
        );
    }

    #[test]
    fn id_for_name_normalizes_trim_and_case() {
        let reg = crate::registry::from_embedded().unwrap();
        assert_eq!(reg.id_for_name("Lightning Bolt"), Some("lightning_bolt"));
        assert_eq!(reg.id_for_name("  lightning BOLT "), Some("lightning_bolt"));
        assert_eq!(reg.id_for_name("Pharika's Chosen"), Some("pharikas_chosen"));
        assert_eq!(reg.id_for_name("Black Lotus"), None);
    }

    /// #526: a printed name with `"` keeps the quotes in its id (`id == slugify(name)`) and is
    /// embedded from the portable file stem `kongming,_sleeping_dragon.ron`.
    #[test]
    fn quoted_name_resolves_to_its_quoted_id() {
        let reg = crate::registry::from_embedded().unwrap();
        let name = "Kongming, \"Sleeping Dragon\"";
        let id = "kongming,_\"sleeping_dragon\"";
        assert_eq!(crate::slug::slugify(name), id);
        assert_eq!(reg.id_for_name(name), Some(id));
        assert_eq!(reg.get(id).map(|def| def.name.as_str()), Some(name));
        assert_eq!(
            crate::slug::portable_file_stem(id),
            "kongming,_sleeping_dragon"
        );
        assert!(std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("data/kongming,_sleeping_dragon.ron")
            .is_file());
    }

    #[test]
    fn load_rejects_duplicate_name() {
        let a = r#"(
            id: "dupe_a",
            name: "Dupe",
            face_id: "dupe",
            mana_cost: "",
            types: ["Land"],
        )"#;
        let b = r#"(
            id: "dupe_b",
            name: " DUPE ",
            face_id: "dupe",
            mana_cost: "",
            types: ["Land"],
        )"#;
        let err = super::from_chunks(&[a, b]).unwrap_err();
        match err {
            RegistryError::InvalidCard { id, reason } => {
                assert_eq!(id, "dupe_b");
                assert!(reason.contains("duplicate name"));
            }
            other => panic!("expected InvalidCard, got {other:?}"),
        }
    }

    #[test]
    fn load_rejects_duplicate_id() {
        let card = r#"(
            id: "dupe",
            name: "Dupe",
            face_id: "dupe",
            mana_cost: "",
            types: ["Land"],
        )"#;
        let err = super::from_chunks(&[card, card]).unwrap_err();
        match err {
            RegistryError::InvalidCard { id, reason } => {
                assert_eq!(id, "dupe");
                assert!(reason.contains("duplicate"));
            }
            other => panic!("expected InvalidCard, got {other:?}"),
        }
    }

    #[test]
    fn tokens_load_into_separate_namespace_with_explicit_colors() {
        use crate::primitives::Color;
        let reg = crate::registry::from_embedded().unwrap();
        // A token resolves through get() but is flagged as a token and is not a deck card.
        let soldier = reg.get("soldier_w_1_1").expect("soldier token");
        assert!(reg.is_token("soldier_w_1_1"));
        assert!(!reg.is_token("lightning_bolt"));
        let face = soldier.primary_face();
        assert!(face.is_creature);
        assert_eq!((face.power, face.toughness), (Some(1), Some(1)));
        // CR 111.4: color comes from the creating effect, not a (nonexistent) mana cost.
        assert_eq!(face.colors(), vec![Color::White]);
        // Tokens never appear in the name index or the implemented-card iterator.
        assert_eq!(reg.id_for_name("Soldier"), None);
        assert!(reg.definitions().all(|d| !reg.is_token(&d.id)));
    }

    #[test]
    fn token_ids_extend_name_slug() {
        // A token's name is just its subtype ("Soldier"), but its identity (CR 111.4) is the full
        // characteristic tuple, so several distinct tokens can share a name. Each therefore gets a
        // descriptive id of the form `<name-slug>[_<characteristics...>]` (e.g. `soldier_w_1_1`,
        // `soldier_w_1_1_lifelink`). We can't require id == slugify(name) (that allows only one
        // token per name); instead require slugify(name) to be the id's leading segment, keeping
        // the id traceable to the name. Uniqueness is enforced at load (duplicate token id error).
        let reg = crate::registry::from_embedded().unwrap();
        for chunk in super::EMBEDDED_TOKEN_CHUNKS {
            let token: TokenDefinition = RON_OPTS.from_str(chunk).unwrap();
            let id = &token.id;
            let def = reg.get(id).unwrap();
            let slug = crate::slug::slugify(&def.name);
            let ok = *id == slug
                || id
                    .strip_prefix(&slug)
                    .is_some_and(|rest| rest.starts_with('_'));
            assert!(
                ok,
                "token '{}': id '{id}' must be '{slug}' or start with '{slug}_'",
                def.name
            );
        }
    }

    #[test]
    fn create_tokens_referencing_unknown_token_rejected() {
        let bad = r#"(
            id: "bad_maker",
            name: "Bad Maker",
            face_id: "bad_maker",
            mana_cost: "{W}",
            types: ["Sorcery"],
            spell_effect: [CreateTokens(token: "no_such_token", count: 1)],
        )"#;
        let err = super::from_chunks(&[bad]).unwrap_err();
        assert!(matches!(err, RegistryError::InvalidCard { ref id, .. } if id == "bad_maker"));
    }

    #[test]
    fn heterogeneous_token_batch_rejects_bad_shapes_and_wrong_namespace() {
        for tokens in [
            "[]",
            "[\"soldier_w_1_1\"]",
            "[\"soldier_w_1_1\", \"soldier_w_1_1\"]",
            "[\"soldier_w_1_1\", \" \"]",
            "[\"soldier_w_1_1\", \"unknown_batch_token\"]",
            "[\"soldier_w_1_1\", \"forest\"]",
        ] {
            let draft = format!(
                r#"(id: "batch_maker", name: "Batch Maker", face_id: "batch_maker",
                types: ["Sorcery"], spell_effect: [CreateTokenBatch(tokens: {tokens})])"#
            );
            assert!(
                matches!(
                    CardRegistry::from_chunks_and_tokens(&[&draft], EMBEDDED_TOKEN_CHUNKS),
                    Err(RegistryError::InvalidCard { .. })
                ),
                "must reject {tokens}"
            );
        }
        let nested = r#"(id: "batch_maker", name: "Batch Maker", face_id: "batch_maker", types: ["Sorcery"],
            spell_effect: [CreateTokenBatch(tokens: ["soldier_w_1_1", "unknown_batch_token"])])"#;
        let error =
            CardRegistry::from_chunks_and_tokens(&[nested], EMBEDDED_TOKEN_CHUNKS).unwrap_err();
        assert!(
            matches!(&error, RegistryError::InvalidCard { reason, .. }
            if reason.contains("unknown token 'unknown_batch_token'")),
            "{error:?}"
        );
    }

    #[test]
    fn heterogeneous_token_batch_checks_triggered_modal_namespace() {
        let modal_card = |second: &str| {
            format!(
                r#"(id: "modal_maker", name: "Modal Maker", face_id: "modal_maker",
            types: ["Creature"], power: 1, toughness: 1,
            triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback,
                trigger: WhenSelfEntersBattlefield, modal: Some((min_modes: 1, max_modes: 1,
                    modes: [(mode_id: "mode_01", presentation: Fallback,
                        effects: [CreateTokenBatch(tokens: ["soldier_w_1_1", "{second}"])])])))]
            )"#
            )
        };
        CardRegistry::from_chunks_and_tokens(
            &[&modal_card("golem_c_3_3_flying")],
            EMBEDDED_TOKEN_CHUNKS,
        )
        .expect("a complete modal-trigger batch may use two registered token identities");
        let forest = r#"(id: "forest", name: "Forest", face_id: "forest", types: ["Land"])"#;
        let mut wrongly_accepted = Vec::new();
        for second in ["unknown_batch_token", "forest"] {
            match CardRegistry::from_chunks_and_tokens(
                &[&modal_card(second), forest],
                EMBEDDED_TOKEN_CHUNKS,
            ) {
                Ok(_) => wrongly_accepted.push(second),
                Err(error) => assert!(matches!(error, RegistryError::InvalidCard { reason, .. }
                    if reason.contains(&format!("unknown token '{second}'")))),
            }
        }
        assert!(
            wrongly_accepted.is_empty(),
            "accepted invalid modal token IDs: {wrongly_accepted:?}"
        );
    }

    #[test]
    fn load_rejects_legacy_custom_effect_before_card_admission() {
        // The old marker is parsed for an actionable error, but no custom runtime owner remains.
        let bad = r#"(
            id: "legacy_custom",
            name: "Legacy Custom",
            face_id: "legacy_custom",
            mana_cost: "{U}",
            types: ["Instant"],
            spell_effect: [Draw(count: 1)],
            custom_effect: "brainstorm",
        )"#;
        let err = super::from_chunks(&[bad]).unwrap_err();
        match err {
            RegistryError::InvalidCard { id, reason } => {
                assert_eq!(id, "legacy_custom");
                assert!(reason.contains("custom_effect `brainstorm` is unsupported"));
            }
            other => panic!("expected InvalidCard, got {other:?}"),
        }
    }

    #[test]
    fn issue_174_tokens_preserve_and_validate_static_abilities() {
        let token = r#"(id: "faerie_u_1_1_restricted", name: "Faerie", face_id: "faerie", types: ["Creature", "Faerie"],
            is_color: Some(Blue), power: 1, toughness: 1, keywords: [Flying],
            static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: SelfCombatRestriction(restriction: (
                cant_block_creatures_matching: [(kind: Creature, excluded_keywords: [Flying])]
            )))])"#;
        let registry = CardRegistry::from_chunks_and_tokens(&[], &[token]).unwrap();
        assert_eq!(
            registry
                .get("faerie_u_1_1_restricted")
                .unwrap()
                .primary_face()
                .static_abilities
                .len(),
            1
        );
        let invalid = token.replace("kind: Creature", "kind: AnyPlayer");
        assert!(CardRegistry::from_chunks_and_tokens(&[], &[&invalid]).is_err());
    }

    #[test]
    fn issue_174_composable_combat_restrictions_load() {
        let card = r#"(
            id: "combat_predicates", name: "Combat Predicates", face_id: "combat_predicates",
            types: ["Creature"], power: 2, toughness: 2,
            static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: SelfCombatRestriction(
                restriction: (
                    cant_be_blocked_by: [(kind: Creature, permanent_types: [Artifact])],
                    cant_block_creatures_matching: [(kind: Creature, excluded_keywords: [Flying])],
                    minimum_blockers: Some(3), maximum_blockers: Some(4),
                ),
                condition: Some(Quantity(count: GraveyardCards(owners: Controller), min: Some(7))),
            ))],
        )"#;
        super::from_chunks(&[card]).expect("typed static and conditional combat restrictions");
        for (old, new) in [
            ("minimum_blockers: Some(3)", "minimum_blockers: Some(0)"),
            ("maximum_blockers: Some(4)", "maximum_blockers: Some(2)"),
            (
                "kind: Creature, permanent_types",
                "kind: Creature, controller: Opponent, permanent_types",
            ),
            (
                "excluded_keywords: [Flying]",
                "excluded_keywords: [Flying], required_keywords: [Flying]",
            ),
        ] {
            assert!(
                super::from_chunks(&[&card.replace(old, new)]).is_err(),
                "invalid authored restriction: {new}"
            );
        }
    }

    #[test]
    fn self_combat_restriction_requires_at_least_one_prohibition() {
        let bad = r#"(
            id: "empty_self_combat_restriction",
            name: "Empty Self Combat Restriction",
            face_id: "empty_self_combat_restriction",
            types: ["Creature"],
            power: 1,
            toughness: 1,
            static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: SelfCombatRestriction())],
        )"#;
        let err = super::from_chunks(&[bad]).unwrap_err();
        assert!(matches!(
            err,
            RegistryError::InvalidCard { ref reason, .. }
                if reason.contains("requires at least one restriction")
        ));
    }

    #[test]
    fn vampire_soulcaller_uses_self_combat_restriction() {
        let registry = crate::registry::from_embedded().expect("embedded registry");
        let face = registry
            .get("vampire_soulcaller")
            .expect("Vampire Soulcaller")
            .primary_face();
        let [restriction] = face.static_abilities.as_slice() else {
            panic!("expected one static ability");
        };
        assert!(matches!(
            &restriction.definition,
            StaticAbilityDef::SelfCombatRestriction {
                restriction, condition: None,
            } if restriction.cant_block
        ));
    }

    #[test]
    fn modal_spell_deserializes_and_validates() {
        let good = r#"(
            id: "modal_test",
            name: "Modal Test",
            face_id: "modal_test",
            mana_cost: "{W}",
            types: ["Instant"],
            modal_spell: (
                min_modes: 1,
                max_modes: 2,
                modes: [
                    (mode_id: "mode_01", presentation: OracleLines([1]), effects: [GainLife(amount: 3)]),
                    (mode_id: "mode_02", presentation: OracleLines([2]), effects: [Draw(count: 1)]),
                ],
            ),
        )"#;
        let registry = super::from_chunks(&[good]).unwrap();
        let modal = registry
            .get("modal_test")
            .unwrap()
            .primary_face()
            .modal_spell
            .as_ref()
            .unwrap();
        assert_eq!((modal.min_modes, modal.max_modes), (1, 2));
        assert_eq!(modal.modes.len(), 2);
    }

    #[test]
    fn issue_269_generated_modal_cohort_is_registered_with_exact_bounds_and_targets() {
        use crate::primitives::{
            CompiledInstructionKind, DiscardQuantity, PlayerRecipient, ProgramTargetBinding,
            SpellEffectKind, StackSpellFilter,
        };
        use crate::{AbilityPresentation, Amount, ProgramOwnerId};

        let registry = crate::registry::from_embedded().expect("embedded registry");
        let cards = [
            "confusticate_and_bebother",
            "giantfall",
            "irohs_demonstration",
            "origin_of_metalbending",
            "reroute_systems",
            "reverent_howl",
            "seekers_folly",
            "shredders_revenge",
            "valorous_stance",
            "warg_tactics",
            "azula_always_lies",
            "overwhelming_surge",
        ];
        for card_id in cards {
            let face = registry
                .get(card_id)
                .unwrap_or_else(|| panic!("{card_id} is registered"))
                .primary_face();
            let modal = face
                .modal_spell
                .as_ref()
                .unwrap_or_else(|| panic!("{card_id} is modal"));
            let expected_max = if matches!(card_id, "azula_always_lies" | "overwhelming_surge") {
                2
            } else {
                1
            };
            assert_eq!(
                (modal.min_modes, modal.max_modes),
                (1, expected_max),
                "{card_id}"
            );
            assert_eq!(modal.modes.len(), 2, "{card_id}");
            for (index, mode) in modal.modes.iter().enumerate() {
                assert_eq!(mode.mode_id.as_str(), format!("mode_{:02}", index + 1));
                assert_eq!(
                    mode.presentation,
                    AbilityPresentation::OracleLines(vec![index as u16 + 2])
                );
                if card_id != "confusticate_and_bebother" {
                    assert!(!mode.effects.is_empty(), "{card_id} mode {index}");
                }
            }
        }

        let confusticate = registry
            .get("confusticate_and_bebother")
            .unwrap()
            .primary_face();
        let modal = confusticate.modal_spell.as_ref().unwrap();
        let [counter_mode, draw_discard_mode] = modal.modes.as_slice() else {
            panic!("Confusticate and Bebother has exactly two modes");
        };

        assert!(counter_mode.effects.is_empty() && counter_mode.program.is_some());
        let [counter_target] = counter_mode.targeting.as_ref().unwrap().groups.as_slice() else {
            panic!("Confusticate's counter mode has exactly one target group");
        };
        assert_eq!((counter_target.min, counter_target.max), (1, 1));

        let counter_owner = ProgramOwnerId::face_mode(
            "confusticate_and_bebother",
            confusticate.face_id.clone(),
            counter_mode.mode_id.clone(),
        );
        let compiled_counter = registry
            .compiled_program_for_owner(&counter_owner)
            .expect("counter program compiles under its exact mode owner");
        assert_eq!(compiled_counter.owner, counter_owner);
        assert_eq!(
            compiled_counter.target_bindings,
            [ProgramTargetBinding {
                instruction_address: 0,
                target_group_index: 0,
                role_index: 0,
            }]
        );
        let [compiled_counter_spell] = compiled_counter.body.steps.as_slice() else {
            panic!("compiled counter mode contains exactly one instruction");
        };
        assert!(matches!(
            &compiled_counter_spell.kind,
            CompiledInstructionKind::Perform(effect)
                if **effect == (SpellEffectKind::CounterTargetSpell {
                spell_filter: StackSpellFilter::default(),
                unless_controller_pays: Some(Amount::Fixed(4)),
                unless_controller_pays_by_cast_cost: None,
                destination: crate::primitives::SpellCardDestination::Graveyard,
            })
        ));

        assert!(draw_discard_mode.effects.is_empty());
        assert!(draw_discard_mode.program.is_some() && draw_discard_mode.targeting.is_none());
        let draw_discard_owner = ProgramOwnerId::face_mode(
            "confusticate_and_bebother",
            confusticate.face_id.clone(),
            draw_discard_mode.mode_id.clone(),
        );
        let compiled_draw_discard = registry
            .compiled_program_for_owner(&draw_discard_owner)
            .expect("draw-discard program compiles under its exact mode owner");
        assert_eq!(compiled_draw_discard.owner, draw_discard_owner);
        assert!(compiled_draw_discard.target_bindings.is_empty());
        let [compiled_draw, compiled_discard] = compiled_draw_discard.body.steps.as_slice() else {
            panic!("compiled draw-discard mode preserves both ordered instructions");
        };
        assert!(matches!(
            &compiled_draw.kind,
            CompiledInstructionKind::Perform(effect)
                if **effect == (SpellEffectKind::Draw {
                who: PlayerRecipient::Controller,
                count: Amount::Fixed(2),
            })
        ));
        assert!(matches!(
            &compiled_discard.kind,
            CompiledInstructionKind::Perform(effect)
                if **effect == (SpellEffectKind::Discard {
                who: PlayerRecipient::Controller,
                quantity: DiscardQuantity::Exact(1),
            })
        ));

        let azula = registry
            .get("azula_always_lies")
            .unwrap()
            .primary_face()
            .modal_spell
            .as_ref()
            .unwrap();
        assert!(azula.modes.iter().all(|mode| mode.targeting.is_some()));
        assert!(azula
            .modes
            .iter()
            .all(|mode| mode.targeting.as_ref().unwrap().groups.len() == 1));
    }

    #[test]
    fn divert_disaster_uses_typed_payment_and_preserves_its_inferred_target_contract() {
        use crate::primitives::{
            Amount, CompiledInstructionKind, CompiledProgramCondition,
            CompiledProgramResultCondition, CounterPaymentOutcome, PlayerRecipient,
            ProgramTargetBinding, ResultType, SpellEffectKind, StackSpellFilter, TargetRole,
            TargetSchema,
        };
        use crate::ProgramOwnerId;

        let registry = crate::registry::from_embedded().expect("embedded registry");
        let face = registry
            .get("divert_disaster")
            .expect("Divert Disaster is registered")
            .primary_face();
        assert!(face.spell_effect.is_empty());
        let targeting = face
            .targeting
            .as_ref()
            .expect("Divert has an explicit legacy-equivalent target group");
        let [group] = targeting.groups.as_slice() else {
            panic!("Divert preserves one target group");
        };
        assert_eq!(
            (group.chooser, group.min, group.max, group.prompt.as_str()),
            (
                crate::primitives::TargetChooser::Controller,
                1,
                1,
                "Choose a target"
            )
        );
        assert!(group.effect_indices.is_empty());

        let owner = ProgramOwnerId::face("divert_disaster", face.face_id.clone());
        let compiled = registry
            .compiled_program_for_owner(&owner)
            .expect("Divert's authored program compiles");
        assert_eq!(
            compiled.target_bindings,
            [ProgramTargetBinding {
                instruction_address: 0,
                target_group_index: 0,
                role_index: 0,
            }]
        );
        let [counter, paid_branch] = compiled.body.steps.as_slice() else {
            panic!("Divert is one counter operation followed by one conditional");
        };
        let CompiledInstructionKind::Perform(counter_effect) = &counter.kind else {
            panic!("Divert begins with its counter operation");
        };
        assert!(matches!(
            counter_effect.as_ref(),
            SpellEffectKind::CounterTargetSpell {
                spell_filter,
                unless_controller_pays: Some(Amount::Fixed(2)),
                unless_controller_pays_by_cast_cost: None,
                destination: crate::primitives::SpellCardDestination::Graveyard,
            } if *spell_filter == StackSpellFilter::default()
        ));
        assert_eq!(counter.outputs.len(), 1);
        assert_eq!(
            compiled.slot(counter.outputs[0]).unwrap().result_type,
            ResultType::CounterPaymentOutcome
        );

        let CompiledInstructionKind::If { condition, yes, no } = &paid_branch.kind else {
            panic!("Divert follows the counter with a typed conditional");
        };
        assert!(matches!(
            condition.as_ref(),
            CompiledProgramCondition::Result(
                CompiledProgramResultCondition::CounterPayment {
                    result,
                    outcome: CounterPaymentOutcome::Paid,
                }
            ) if *result == counter.outputs[0]
        ));
        assert!(no.steps.is_empty());
        let [create_lander] = yes.steps.as_slice() else {
            panic!("the paid branch contains exactly one token creation");
        };
        let CompiledInstructionKind::Perform(create_lander_effect) = &create_lander.kind else {
            panic!("the paid branch performs token creation");
        };
        assert!(matches!(
            create_lander_effect.as_ref(),
            SpellEffectKind::CreateTokens {
                token,
                count: Amount::Fixed(1),
                who: PlayerRecipient::Controller,
                ..
            } if token == "lander"
        ));

        let inferred_effects = [SpellEffectKind::CounterTargetSpell {
            spell_filter: StackSpellFilter::default(),
            unless_controller_pays: Some(Amount::Fixed(2)),
            unless_controller_pays_by_cast_cost: None,
            destination: crate::primitives::SpellCardDestination::Graveyard,
        }];
        let inferred = TargetSchema::compile(&inferred_effects, None)
            .expect("the current legacy single-group schema compiles");
        let explicit = TargetSchema::compile_program(compiled, Some(targeting))
            .expect("the explicit authored schema compiles");
        assert_eq!(inferred.groups.len(), 1);
        assert_eq!(explicit.groups.len(), 1);
        let inferred_group = &inferred.groups[0];
        let explicit_group = &explicit.groups[0];
        assert_eq!(
            (
                explicit_group.chooser,
                explicit_group.min,
                explicit_group.max,
                explicit_group.prompt.as_ref(),
                explicit_group.distinct_from.as_ref(),
                explicit_group.relation,
            ),
            (
                inferred_group.chooser,
                inferred_group.min,
                inferred_group.max,
                inferred_group.prompt.as_ref(),
                inferred_group.distinct_from.as_ref(),
                inferred_group.relation,
            )
        );
        assert_eq!(explicit_group.bindings.len(), 1);
        assert!(matches!(
            explicit_group.bindings[0].role,
            TargetRole::StackSpell(filter) if *filter == StackSpellFilter::default()
        ));
    }

    #[test]
    fn issue_276_generated_power_damage_cohort_registers_union_targeting() {
        let registry = crate::registry::from_embedded().expect("embedded registry");
        for card_id in ["bite_down", "hard-hitting_question"] {
            let face = registry
                .get(card_id)
                .unwrap_or_else(|| panic!("{card_id} is registered"))
                .primary_face();
            let [SpellEffectKind::CreatureDealsDamageEqualToPower { source, target, .. }] =
                face.spell_effect.as_slice()
            else {
                panic!("{card_id} must have one power-damage effect");
            };
            assert_eq!(source.kind, TargetKind::Creature, "{card_id}");
            assert_eq!(source.controller, crate::primitives::TargetController::You);
            assert_eq!(target.kind, TargetKind::AnyPermanent, "{card_id}");
            assert_eq!(
                target.controller,
                crate::primitives::TargetController::NotYou
            );
            assert_eq!(
                target.permanent_types,
                [
                    PermanentTypeFilter::Creature,
                    PermanentTypeFilter::Planeswalker
                ],
                "{card_id}"
            );
            let targeting = face
                .targeting
                .as_ref()
                .unwrap_or_else(|| panic!("{card_id} must publish targeting"));
            assert_eq!(targeting.groups.len(), 2, "{card_id}");
            assert_eq!(targeting.groups[0].distinct_from, [1], "{card_id}");
            assert_eq!(targeting.groups[1].distinct_from, [0], "{card_id}");
        }
    }

    #[test]
    fn modal_modes_require_stable_identity_and_external_presentation() {
        let valid = r#"(
            id: "modal_identity", name: "Modal Identity", face_id: "modal_identity",
            types: ["Instant"],
            modal_spell: (
                min_modes: 1,
                max_modes: 1,
                modes: [
                    (mode_id: "mode_01", presentation: OracleLines([2]), effects: [Draw(count: 1)]),
                    (mode_id: "mode_02", presentation: Fallback, effects: [GainLife(amount: 1)]),
                ],
            ),
        )"#;
        super::from_chunks(&[valid]).expect("stable modal identity and presentation should load");

        let invalid_modes = [
            r#"(label: "Draw a card", effects: [Draw(count: 1)])"#,
            r#"(mode_id: "mode_01", effects: [Draw(count: 1)])"#,
            r#"(presentation: Fallback, effects: [Draw(count: 1)])"#,
            r#"(mode_id: "Mode-01", presentation: Fallback, effects: [Draw(count: 1)])"#,
            r#"(mode_id: "fallback", presentation: Fallback, effects: [Draw(count: 1)])"#,
            r#"(mode_id: "mode_01", presentation: OracleLines([0]), effects: [Draw(count: 1)])"#,
        ];
        for mode in invalid_modes {
            let card = format!(
                r#"(
                    id: "bad_modal_identity", name: "Bad Modal Identity",
                    face_id: "bad_modal_identity", types: ["Instant"],
                    modal_spell: (min_modes: 1, max_modes: 1, modes: [{mode}]),
                )"#
            );
            assert!(super::from_chunks(&[&card]).is_err(), "must reject {mode}");
        }

        let duplicate = r#"(
            id: "duplicate_modes", name: "Duplicate Modes", face_id: "duplicate_modes",
            types: ["Instant"],
            modal_spell: (
                min_modes: 1,
                max_modes: 1,
                modes: [
                    (mode_id: "mode_01", presentation: Fallback, effects: [Draw(count: 1)]),
                    (mode_id: "mode_01", presentation: Fallback, effects: [GainLife(amount: 1)]),
                ],
            ),
        )"#;
        assert!(super::from_chunks(&[duplicate]).is_err());
    }

    #[test]
    fn load_rejects_invalid_modal_spell_definitions() {
        let invalid = [
            r#"(
                id: "bad_bounds",
                name: "Bad Bounds",
                face_id: "bad_bounds",
                types: ["Instant"],
                modal_spell: (
                    min_modes: 2,
                    max_modes: 1,
                    modes: [(mode_id: "mode_01", presentation: Fallback, effects: [Draw(count: 1)])],
                ),
            )"#,
            r#"(
                id: "empty_effects",
                name: "Empty Effects",
                face_id: "empty_effects",
                types: ["Instant"],
                modal_spell: (
                    min_modes: 1,
                    max_modes: 1,
                    modes: [(mode_id: "mode_01", presentation: Fallback, effects: [])],
                ),
            )"#,
        ];
        for bad in invalid {
            assert!(
                matches!(
                    super::from_chunks(&[bad]),
                    Err(RegistryError::InvalidCard { .. })
                ),
                "expected invalid modal definition to be rejected"
            );
        }
    }

    #[test]
    fn modal_mode_allowance_rules_are_checked_at_load() {
        // (allowance fields, first mode's budget_cost, second mode's budget_cost, reject reason)
        let cases = [
            ("min_modes: 0, max_modes: 5, mode_budget: Some(5), repeatable_modes: true", 1, 3, None),
            ("min_modes: 3, max_modes: 3, repeatable_modes: true", 0, 0, None),
            (
                "min_modes: 1, max_modes: 2, mode_limit: Some(Count(GraveyardCards(owners: Controller)))",
                0,
                0,
                None,
            ),
            ("min_modes: 0, max_modes: 0", 0, 0, Some("1 <= max_modes")),
            ("min_modes: 0, max_modes: 3", 0, 0, Some("max_modes <= mode count")),
            ("min_modes: 0, max_modes: 2", 1, 0, Some("requires the modal's mode_budget")),
            (
                "min_modes: 0, max_modes: 2, mode_budget: Some(5)",
                1,
                0,
                Some("every mode needs a budget_cost"),
            ),
            (
                "min_modes: 0, max_modes: 2, mode_budget: Some(5)",
                1,
                6,
                Some("every mode needs a budget_cost"),
            ),
            (
                "min_modes: 0, max_modes: 2, mode_budget: Some(3)",
                2,
                2,
                Some("can never be reached"),
            ),
            (
                "min_modes: 0, max_modes: 6, mode_budget: Some(5), repeatable_modes: true",
                1,
                3,
                Some("can never be reached"),
            ),
            (
                "min_modes: 1, max_modes: 2, mode_limit: Some(1)",
                0,
                0,
                Some("must be a Conditional or Count"),
            ),
        ];
        for (allowance, first, second, reason) in cases {
            let card = format!(
                r#"(
                    id: "allowance", name: "Allowance", face_id: "allowance", types: ["Instant"],
                    modal_spell: ({allowance}, modes: [
                        (mode_id: "mode_01", presentation: Fallback, budget_cost: {first}, effects: [Draw(count: 1)]),
                        (mode_id: "mode_02", presentation: Fallback, budget_cost: {second}, effects: [GainLife(amount: 1)]),
                    ]),
                )"#
            );
            match (super::from_chunks(&[&card]), reason) {
                (Ok(_), None) => {}
                (Err(RegistryError::InvalidCard { reason: found, .. }), Some(expected)) => {
                    assert!(found.contains(expected), "{allowance}: {found}");
                }
                (result, _) => panic!("{allowance}: {:?}", result.map(|_| ())),
            }
        }
        // A budget or a repeat belongs to a spell, never to a triggered ability.
        for field in ["mode_budget: Some(1)", "repeatable_modes: true"] {
            let cost = u32::from(field.starts_with("mode_budget"));
            let card = format!(
                r#"(
                    id: "allowance", name: "Allowance", face_id: "allowance", types: ["Creature"],
                    power: 1, toughness: 1,
                    triggered_abilities: [(
                        ability_id: "enters", presentation: Fallback, trigger: WhenSelfEntersBattlefield,
                        modal: Some((min_modes: 1, max_modes: 1, {field}, modes: [
                            (mode_id: "mode_01", presentation: Fallback, budget_cost: {cost}, effects: [Draw(count: 1)]),
                        ])),
                    )],
                )"#
            );
            assert!(
                matches!(super::from_chunks(&[&card]), Err(RegistryError::InvalidCard { ref reason, .. })
                    if reason.contains("only on modal spells")),
                "{field}"
            );
        }
    }

    #[test]
    fn load_rejects_modal_spell_with_another_resolution_owner() {
        let bad = r#"(
            id: "modal_double_owner",
            name: "Modal Double Owner",
            face_id: "modal_double_owner",
            types: ["Instant"],
            spell_effect: [Draw(count: 1)],
            modal_spell: (
                min_modes: 1,
                max_modes: 1,
                modes: [(mode_id: "mode_01", presentation: Fallback, effects: [GainLife(amount: 3)])],
            ),
        )"#;
        let err = super::from_chunks(&[bad]).unwrap_err();
        assert!(
            matches!(err, RegistryError::InvalidCard { ref reason, .. } if reason.contains("one resolution owner"))
        );
    }

    #[test]
    fn issue_50_enters_tapped_card_cohort_has_the_shared_data_shape() {
        let reg = crate::registry::from_embedded().unwrap();
        let gainlands = [
            "blossoming_sands",
            "dismal_backwater",
            "jungle_hollow",
            "rugged_highlands",
            "swiftwater_cliffs",
            "thornwood_falls",
            "tranquil_cove",
            "wind-scarred_crag",
        ];
        let simple_duals = [
            "forsaken_sanctuary",
            "foul_orchard",
            "meandering_river",
            "submerged_boneyard",
            "tranquil_expanse",
            "woodland_stream",
        ];

        for id in gainlands.into_iter().chain(simple_duals) {
            let face = reg.get(id).unwrap().primary_face();
            assert!(face.static_abilities.iter().any(|ability| matches!(
                &ability.definition,
                StaticAbilityDef::EntersTapped {
                    affected: EntersTappedAffected::Self_,
                    ..
                }
            )));
            assert_eq!(face.activated_abilities.len(), 1, "{id}");
            assert_eq!(
                face.activated_abilities[0]
                    .mana_options()
                    .expect("dual-land mana ability")
                    .len(),
                2,
                "{id}"
            );
        }

        for id in gainlands {
            let face = reg.get(id).unwrap().primary_face();
            assert!(
                face.triggered_abilities.iter().any(|ability| {
                    ability.trigger == TriggerCondition::WhenSelfEntersBattlefield
                        && ability.effect
                            == [SpellEffectKind::GainLife {
                                amount: Amount::Fixed(1),
                                who: tricerules_card_model::primitives::PlayerRecipient::Controller,
                            }]
                }),
                "{id}"
            );
        }

        let ghoul = reg.get("diregraf_ghoul").unwrap().primary_face();
        assert!(ghoul.static_abilities.iter().any(|ability| matches!(
            &ability.definition,
            StaticAbilityDef::EntersTapped {
                affected: EntersTappedAffected::Self_,
                ..
            }
        )));
        let orb = reg.get("orb_of_dreams").unwrap().primary_face();
        assert!(orb.static_abilities.iter().any(|ability| matches!(
            &ability.definition,
            StaticAbilityDef::EntersTapped {
                affected: EntersTappedAffected::Permanents,
                ..
            }
        )));
    }

    #[test]
    fn issue_233_multiversal_passage_has_one_combined_entry_replacement() {
        let reg = crate::registry::from_embedded().unwrap();
        let face = reg
            .get("multiversal_passage")
            .expect("Multiversal Passage")
            .primary_face();

        assert!(face.activated_abilities.is_empty());
        assert!(face.triggered_abilities.is_empty());
        assert_eq!(face.static_abilities.len(), 1);
        assert!(matches!(
            face.static_abilities[0].definition,
            StaticAbilityDef::EntersWithChosenBasicLandType {
                untapped_cost: EntryCost::PayLife { amount: 2 }
            }
        ));
    }

    #[test]
    fn issue_209_watery_grave_has_a_typed_positive_entry_cost() {
        let registry = crate::registry::from_embedded().unwrap();
        let face = registry.get("watery_grave").unwrap().primary_face();
        assert!(face.static_abilities.iter().any(|ability| matches!(
            &ability.definition,
            StaticAbilityDef::EntersTapped {
                affected: EntersTappedAffected::Self_,
                unless_cost: Some(EntryCost::PayLife { amount: 2 }),
                ..
            }
        )));
        assert_eq!(face.activated_abilities[0].mana_options().unwrap().len(), 2);

        let zero = r#"(
            id: "zero_entry_cost",
            name: "Zero Entry Cost",
            face_id: "zero_entry_cost",
            types: ["Land"],
            static_abilities: [(
                ability_id: "static_01",
                presentation: Fallback,
                definition: EntersTapped(
                    affected: Self_,
                    unless_cost: Some(PayLife(amount: 0)),
                ),
            )],
        )"#;
        assert!(matches!(
            super::from_chunks(&[zero]),
            Err(RegistryError::InvalidCard { ref reason, .. })
                if reason.contains("positive i32 amount")
        ));
    }

    #[test]
    fn entry_reveal_pair_schema_rejects_unbounded_malformed_and_nonintrinsic_costs() {
        let source = include_str!("../data/game_trail.ron");
        let filter = "any_of: Some([(required_subtypes: [\"Mountain\"]), (required_subtypes: [\"Forest\"])]),";
        assert!(super::from_chunks(&[source]).is_ok());
        for invalid in [
            source.replace(filter, ""),
            source.replace(filter, "any_of: Some([]),"),
            source.replace(filter, "any_of: Some([(required_subtypes: [\"Forest\"]), (min_mana_value: Some(3), max_mana_value: Some(2))]),"),
            source.replace("affected: Self_", "affected: Permanents"),
            source.replace("EntersTapped(affected: Self_, unless_cost: Some(RevealFromHand(filter: (", "EntersWithChosenBasicLandType(untapped_cost: RevealFromHand(filter: (").replace(")))),", "))),"),
        ] {
            assert!(matches!(super::from_chunks(&[&invalid]), Err(RegistryError::InvalidCard { .. })), "{invalid}");
        }
    }

    #[test]
    fn issue_97_entry_replacement_cards_have_exact_shared_data_shapes() {
        let registry = crate::registry::from_embedded().unwrap();
        let expected_condition = GameCondition::Quantity {
            count: CountExpression::PlayerLifeAggregate {
                players: RelativePlayerSet::All,
                aggregate: PlayerLifeAggregate::Minimum,
            },
            min: Some(14),
            max: None,
        };
        let lands = [
            (
                "abandoned_campground",
                [
                    ManaAmount {
                        w: 1,
                        ..ManaAmount::default()
                    },
                    ManaAmount {
                        u: 1,
                        ..ManaAmount::default()
                    },
                ],
            ),
            (
                "bleeding_woods",
                [
                    ManaAmount {
                        r: 1,
                        ..ManaAmount::default()
                    },
                    ManaAmount {
                        g: 1,
                        ..ManaAmount::default()
                    },
                ],
            ),
            (
                "lakeside_shack",
                [
                    ManaAmount {
                        g: 1,
                        ..ManaAmount::default()
                    },
                    ManaAmount {
                        u: 1,
                        ..ManaAmount::default()
                    },
                ],
            ),
            (
                "murky_sewer",
                [
                    ManaAmount {
                        u: 1,
                        ..ManaAmount::default()
                    },
                    ManaAmount {
                        b: 1,
                        ..ManaAmount::default()
                    },
                ],
            ),
            (
                "neglected_manor",
                [
                    ManaAmount {
                        w: 1,
                        ..ManaAmount::default()
                    },
                    ManaAmount {
                        b: 1,
                        ..ManaAmount::default()
                    },
                ],
            ),
            (
                "razortrap_gorge",
                [
                    ManaAmount {
                        b: 1,
                        ..ManaAmount::default()
                    },
                    ManaAmount {
                        r: 1,
                        ..ManaAmount::default()
                    },
                ],
            ),
            (
                "strangled_cemetery",
                [
                    ManaAmount {
                        b: 1,
                        ..ManaAmount::default()
                    },
                    ManaAmount {
                        g: 1,
                        ..ManaAmount::default()
                    },
                ],
            ),
        ];

        for (id, expected_mana) in lands {
            let face = registry.get(id).unwrap().primary_face();
            assert_eq!(
                face.activated_abilities[0].mana_options().unwrap(),
                &expected_mana,
                "{id} mana options"
            );
            assert!(
                face.static_abilities.iter().any(|ability| matches!(
                    &ability.definition,
                    StaticAbilityDef::EntersTapped {
                        affected: EntersTappedAffected::Self_,
                        condition: Some(condition),
                        ..
                    } if condition == &expected_condition
                )),
                "{id} condition"
            );
        }

        let globe = registry.get("dragonstorm_globe").unwrap().primary_face();
        assert_eq!(globe.mana_cost.to_string(), "{3}");
        assert_eq!(
            globe.activated_abilities[0].mana_options().unwrap(),
            &[
                ManaAmount {
                    w: 1,
                    ..ManaAmount::default()
                },
                ManaAmount {
                    u: 1,
                    ..ManaAmount::default()
                },
                ManaAmount {
                    b: 1,
                    ..ManaAmount::default()
                },
                ManaAmount {
                    r: 1,
                    ..ManaAmount::default()
                },
                ManaAmount {
                    g: 1,
                    ..ManaAmount::default()
                },
            ]
        );
        assert!(globe.static_abilities.iter().any(|ability| matches!(
            &ability.definition,
            StaticAbilityDef::EntersWithCounters {
                affected: EntersWithCountersAffected::Creatures(CreatureScopeFilter {
                    controller: Some(CreatureScopeController::YouControl),
                    matching,
                    ..
                }),
                counter: CounterKind::PlusOnePlusOne,
                amount: Amount::Fixed(1),
                ..
            } if matching.required_subtypes == ["Dragon"]
        )));
    }

    #[test]
    fn issue_60_end_step_cards_share_the_trigger_and_condition_shape() {
        let registry = crate::registry::from_embedded().unwrap();
        let death_condition = Some(GameCondition::Quantity {
            count: CountExpression::CreatureDeathsThisTurn,
            min: Some(1),
            max: None,
        });

        let mauler = &registry
            .get("sabertooth_mauler")
            .unwrap()
            .primary_face()
            .triggered_abilities[0];
        assert_eq!(
            mauler.trigger,
            TriggerCondition::AtBeginningOfEndStep {
                player: CastTriggerPlayer::Controller,
            }
        );
        assert_eq!(mauler.intervening_if, death_condition);
        assert_eq!(
            mauler.effect,
            [
                SpellEffectKind::PutCounters {
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                    subject: EffectSubject::Source,
                },
                SpellEffectKind::Untap {
                    subject: EffectSubject::Source,
                },
            ]
        );

        let assassins = &registry
            .get("twinblade_assassins")
            .unwrap()
            .primary_face()
            .triggered_abilities[0];
        assert_eq!(assassins.trigger, mauler.trigger);
        assert_eq!(assassins.intervening_if, death_condition);
        assert_eq!(
            assassins.effect,
            [SpellEffectKind::Draw {
                who: PlayerRecipient::Controller,
                count: Amount::Fixed(1),
            }]
        );
    }

    #[test]
    fn issue_51_dynamic_entry_counter_cards_share_the_amount_vocabulary() {
        let reg = crate::registry::from_embedded().unwrap();
        let controlled_creatures = Amount::Count(CountExpression::BattlefieldCreatures {
            filter: BattlefieldCreatureCountFilter {
                controllers: RelativePlayerSet::Controller,
                exclude_source: false,
                ..Default::default()
            },
        });

        let entry_amount = |id: &str| {
            reg.get(id)
                .unwrap()
                .primary_face()
                .static_abilities
                .iter()
                .find_map(|ability| match &ability.definition {
                    StaticAbilityDef::EntersWithCounters {
                        counter, amount, ..
                    } if *counter == CounterKind::PlusOnePlusOne => Some(amount.clone()),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("{id} lacks its entry-counter ability"))
        };

        assert_eq!(entry_amount("endless_one"), Amount::X);
        assert_eq!(
            entry_amount("squad_captain"),
            Amount::Count(CountExpression::BattlefieldCreatures {
                filter: BattlefieldCreatureCountFilter {
                    controllers: RelativePlayerSet::Controller,
                    exclude_source: true,
                    ..Default::default()
                },
            })
        );
        assert_eq!(
            entry_amount("bloodcrazed_paladin"),
            Amount::Count(CountExpression::CreatureDeathsThisTurn)
        );

        let priest = reg.get("dwarven_priest").unwrap().primary_face();
        assert!(priest.triggered_abilities.iter().any(|ability| {
            ability.trigger == TriggerCondition::WhenSelfEntersBattlefield
                && ability.effect
                    == [SpellEffectKind::GainLife {
                        amount: controlled_creatures.clone(),
                        who: tricerules_card_model::primitives::PlayerRecipient::Controller,
                    }]
        }));
    }

    #[test]
    fn authored_color_indicator_overrides_empty_mana_cost() {
        let reg = crate::registry::from_embedded().unwrap();
        let back = reg
            .get("reckless_waif_merciless_predator")
            .unwrap()
            .face(1)
            .unwrap();
        assert_eq!(back.colors(), vec![crate::primitives::Color::Red]);
    }

    #[test]
    fn face_change_action_must_match_layout() {
        let bad = r#"(
            id: "bad_flip",
            name: "Bad Flip",
            face_id: "bad_flip",
            mana_cost: "{R}",
            types: ["Creature"],
            power: 1,
            toughness: 1,
            triggered_abilities: [(
                ability_id: "triggered_01",
                presentation: Fallback,
                trigger: WheneverSelfAttacks(minimum_other_attackers: 0),
                effect: [ChangeSourceFace(action: Flip)],
            )],
        )"#;
        let err = super::from_chunks(&[bad]).unwrap_err();
        assert!(matches!(err, RegistryError::InvalidCard { ref id, .. } if id == "bad_flip"));
        // The matching observation has the same limit: a flip card never transforms (CR 710).
        let observer = r#"(
            id: "a_b",
            name: "A // B",
            layout: Flip,
            faces: [
                (name: "A", face_id: "a", mana_cost: "{R}", types: ["Creature"], power: 1, toughness: 1),
                (name: "B", face_id: "b", mana_cost: "", types: ["Creature"], power: 1, toughness: 1,
                    triggered_abilities: [(
                        ability_id: "triggered_01",
                        presentation: Fallback,
                        trigger: WhenSelfTransformsIntoThisFace,
                        effect: [Draw(count: 1)],
                    )]),
            ],
        )"#;
        let err = super::from_chunks(&[observer]).unwrap_err();
        assert!(
            matches!(err, RegistryError::InvalidCard { ref reason, .. }
                if reason.contains("WhenSelfTransformsIntoThisFace is incompatible with Flip")),
            "{err:?}"
        );
        super::from_chunks(&[&observer.replace("layout: Flip", "layout: Transform")])
            .expect("a double-faced card can observe its own transformation");
    }

    #[test]
    fn transformed_return_requires_a_transform_card_with_a_permanent_back_face() {
        let bad = r#"(
            id: "bad_return",
            name: "Bad Return",
            face_id: "bad_return",
            mana_cost: "{G}",
            types: ["Sorcery"],
            spell_effect: [ExileSourceThenReturnTransformed(
                controller: Owner,
                entry_counters: [(counter: Finality, count: 1)],
            )],
        )"#;
        let err = super::from_chunks(&[bad]).unwrap_err();
        assert!(matches!(
            err,
            RegistryError::InvalidCard { ref reason, .. }
                if reason.contains("permanent back face")
        ));

        let craft = r#"(
            id: "bad_craft",
            name: "Bad Craft",
            face_id: "bad_craft",
            mana_cost: "{1}",
            types: ["Artifact"],
            activated_abilities: [(
                ability_id: "craft",
                presentation: Fallback,
                costs: [Mana("{1}"), ExileSelf, CraftMaterials((card_type: Some(Artifact)))],
                effect: [ReturnCraftedSource],
                timing: SorcerySpeed,
            )],
        )"#;
        let err = super::from_chunks(&[craft]).unwrap_err();
        assert!(matches!(
            err,
            RegistryError::InvalidCard { ref reason, .. }
                if reason.contains("permanent back face")
        ));
        // Only craft's own cost exiles the card this returns.
        for misplaced in [
            r#"spell_effect: [ReturnCraftedSource], types: ["Sorcery"]"#,
            r#"triggered_abilities: [(ability_id: "enters", presentation: Fallback,
                trigger: WhenSelfEntersBattlefield, effect: [ReturnCraftedSource])], types: ["Artifact"]"#,
        ] {
            let card = format!(
                r#"(id: "misplaced", name: "Misplaced", layout: Transform, faces: [
                    (name: "Front", face_id: "front", mana_cost: "{{1}}", {misplaced}),
                    (name: "Back", face_id: "back", mana_cost: "", types: ["Artifact"])])"#
            );
            let err = super::from_chunks(&[&card]).unwrap_err().to_string();
            assert!(err.contains("only a craft ability"), "{err}");
        }
    }

    #[test]
    fn load_rejects_malformed_adventure_faces() {
        let invalid = [
            r#"(
                id: "one_face_adventure",
                name: "One Face Adventure",
                layout: Adventure,
                faces: [(name: "Creature", face_id: "creature", mana_cost: "{2}{G}", types: ["Creature"])],
            )"#,
            r#"(
                id: "spell_first_adventure",
                name: "Spell First Adventure",
                layout: Adventure,
                faces: [
                    (name: "Spell", face_id: "spell", mana_cost: "{G}", types: ["Instant"]),
                    (name: "Other Spell", face_id: "other_spell", mana_cost: "{1}{G}", types: ["Sorcery"]),
                ],
            )"#,
            r#"(
                id: "permanent_second_adventure",
                name: "Permanent Second Adventure",
                layout: Adventure,
                faces: [
                    (name: "Creature", face_id: "creature", mana_cost: "{2}{G}", types: ["Creature"]),
                    (name: "Other Creature", face_id: "other_creature", mana_cost: "{1}{G}", types: ["Creature"]),
                ],
            )"#,
        ];
        for bad in invalid {
            assert!(
                matches!(
                    super::from_chunks(&[bad]),
                    Err(RegistryError::InvalidCard { .. })
                ),
                "expected malformed Adventure definition to be rejected"
            );
        }
    }

    #[test]
    fn load_rejects_malformed_omen_faces() {
        let invalid = [
            r#"(
                id: "one_face_omen",
                name: "One Face Omen",
                layout: Omen,
                faces: [(name: "Creature", face_id: "creature", mana_cost: "{2}{G}", types: ["Creature"])],
            )"#,
            r#"(
                id: "spell_first_omen",
                name: "Spell First Omen",
                layout: Omen,
                faces: [
                    (name: "Spell", face_id: "spell", mana_cost: "{G}", types: ["Instant"]),
                    (name: "Omen", face_id: "omen", mana_cost: "{1}{G}", types: ["Sorcery", "Omen"]),
                ],
            )"#,
            r#"(
                id: "missing_omen_subtype",
                name: "Missing Omen Subtype",
                layout: Omen,
                faces: [
                    (name: "Creature", face_id: "creature", mana_cost: "{2}{G}", types: ["Creature"]),
                    (name: "Spell", face_id: "spell", mana_cost: "{1}{G}", types: ["Sorcery"]),
                ],
            )"#,
        ];
        for bad in invalid {
            assert!(
                matches!(
                    super::from_chunks(&[bad]),
                    Err(RegistryError::InvalidCard { .. })
                ),
                "expected malformed Omen definition to be rejected"
            );
        }
    }

    #[test]
    fn load_rejects_malformed_attachment_definitions() {
        let invalid = [
            r#"(
                id: "aura_without_enchant",
                name: "Aura Without Enchant",
                face_id: "aura_without_enchant",
                mana_cost: "{W}",
                types: ["Enchantment", "Aura"],
                static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: AttachedModifier(keywords: [Flying]))],
            )"#,
            r#"(
                id: "instant_aura_attach",
                name: "Instant Aura Attach",
                face_id: "instant_aura_attach",
                mana_cost: "{W}",
                types: ["Instant"],
                spell_effect: [AuraAttach(target: (kind: Creature))],
            )"#,
            r#"(
                id: "ordinary_enchantment_modifier",
                name: "Ordinary Enchantment Modifier",
                face_id: "ordinary_enchantment_modifier",
                mana_cost: "{W}",
                types: ["Enchantment"],
                static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: AttachedModifier(keywords: [Flying]))],
            )"#,
            r#"(
                id: "creature_activation_prohibition",
                name: "Creature Activation Prohibition",
                face_id: "creature_activation_prohibition",
                types: ["Creature"],
                power: 1,
                toughness: 1,
                static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: ProhibitActivatedAbilitiesOfAttachedPermanent)],
            )"#,
            r#"(
                id: "equipment_activation_prohibition",
                name: "Equipment Activation Prohibition",
                face_id: "equipment_activation_prohibition",
                types: ["Artifact", "Equipment"],
                static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: ProhibitActivatedAbilitiesOfAttachedPermanent)],
            )"#,
            r#"(
                id: "empty_attachment_modifier",
                name: "Empty Attachment Modifier",
                face_id: "empty_attachment_modifier",
                mana_cost: "{1}",
                types: ["Artifact", "Equipment"],
                static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: AttachedModifier())],
            )"#,
            r#"(
                id: "ordinary_enchantment_attached_subject",
                name: "Ordinary Enchantment Attached Subject",
                face_id: "ordinary_enchantment_attached_subject",
                mana_cost: "{1}{U}",
                types: ["Enchantment"],
                triggered_abilities: [(
                    ability_id: "triggered_01",
                    presentation: Fallback,
                    trigger: WhenSelfEntersBattlefield,
                    effect: [Tap(subject: AttachedObject)],
                )],
            )"#,
            r#"(
                id: "player_aura_attached_object",
                name: "Player Aura Attached Object",
                face_id: "player_aura_attached_object",
                mana_cost: "{1}{U}",
                types: ["Enchantment", "Aura"],
                spell_effect: [AuraAttach(target: (kind: AnyPlayer))],
                triggered_abilities: [(
                    ability_id: "triggered_01",
                    presentation: Fallback,
                    trigger: WhenSelfEntersBattlefield,
                    effect: [Tap(subject: AttachedObject)],
                )],
            )"#,
        ];
        for bad in invalid {
            assert!(
                matches!(
                    super::from_chunks(&[bad]),
                    Err(RegistryError::InvalidCard { .. })
                ),
                "expected malformed attachment definition to be rejected"
            );
        }
    }

    #[test]
    fn attached_activated_ability_prohibition_requires_an_aura_source() {
        let aura = r#"(
            id: "activation_prohibiting_aura",
            name: "Activation Prohibiting Aura",
            face_id: "activation_prohibiting_aura",
            types: ["Enchantment", "Aura"],
            spell_effect: [AuraAttach(target: (kind: Creature))],
            static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: ProhibitActivatedAbilitiesOfAttachedPermanent)],
        )"#;
        let registry = CardRegistry::from_chunks_and_tokens(&[aura], &[])
            .expect("an Aura may prohibit abilities of its enchanted permanent");
        assert!(registry.get("activation_prohibiting_aura").is_some());
    }

    #[test]
    fn issue_216_accepts_typed_attached_combat_restrictions() {
        let card = r#"(
            id: "attached_blocking_restriction",
            name: "Attached Blocking Restriction",
            face_id: "attached_blocking_restriction",
            mana_cost: "{G}",
            types: ["Enchantment", "Aura"],
            spell_effect: [AuraAttach(target: (kind: Creature))],
            static_abilities: [(
                ability_id: "static_01",
                presentation: Fallback,
                definition: AttachedModifier(
                    restriction: (maximum_blockers: Some(1)),
                ),
            )],
        )"#;

        let registry = super::from_chunks(&[card])
            .expect("a typed combat restriction is valid on an attached modifier");
        let restriction = match &registry
            .get("attached_blocking_restriction")
            .expect("test card")
            .primary_face()
            .static_abilities[0]
            .definition
        {
            StaticAbilityDef::AttachedModifier { restriction, .. } => restriction,
            other => panic!("expected attached modifier, got {other:?}"),
        };
        assert_eq!(restriction.maximum_blockers, Some(1));

        for invalid in [
            card.replace(
                "restriction: (maximum_blockers: Some(1)),",
                "restriction: (minimum_blockers: Some(2), maximum_blockers: Some(1)),",
            ),
            card.replace(
                "restriction: (maximum_blockers: Some(1)),",
                "condition: Some(ActivePlayer(players: Controller)), restriction: (maximum_blockers: Some(1)),",
            ),
            card.replace(
                "restriction: (maximum_blockers: Some(1)),",
                "cant_attack: true,",
            ),
        ] {
            assert!(
                super::from_chunks(&[&invalid]).is_err(),
                "malformed attached combat restriction must fail closed"
            );
        }
    }

    #[test]
    fn load_rejects_malformed_type_additions() {
        let invalid = [
            r#"(
                id: "duplicate_added_card_type",
                name: "Duplicate Added Card Type",
                face_id: "duplicate_added_card_type",
                mana_cost: "{1}",
                types: ["Artifact"],
                activated_abilities: [(
                    ability_id: "activated_01",
                    presentation: Fallback,
                    costs: [Tap],
                    effect: [AddTypes(
                        subject: Chosen((kind: AnyPermanent)),
                        addition: (card_types: [Artifact, Artifact]),
                    )],
                )],
            )"#,
            r#"(
                id: "duplicate_added_creature_type",
                name: "Duplicate Added Creature Type",
                face_id: "duplicate_added_creature_type",
                mana_cost: "{W}",
                types: ["Enchantment", "Aura"],
                spell_effect: [AuraAttach(target: (kind: Creature))],
                static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: AttachedModifier(
                    add_types: (creature_types: ["Knight", "Knight"]),
                ))],
            )"#,
            r#"(
                id: "blank_added_creature_type",
                name: "Blank Added Creature Type",
                face_id: "blank_added_creature_type",
                mana_cost: "{W}",
                types: ["Enchantment", "Aura"],
                spell_effect: [AuraAttach(target: (kind: Creature))],
                static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: AttachedModifier(
                    add_types: (creature_types: [" "]),
                ))],
            )"#,
            r#"(
                id: "empty_type_addition",
                name: "Empty Type Addition",
                face_id: "empty_type_addition",
                mana_cost: "{1}",
                types: ["Artifact"],
                activated_abilities: [(
                    ability_id: "activated_01",
                    presentation: Fallback,
                    costs: [Tap],
                    effect: [AddTypes(
                        subject: Chosen((kind: AnyPermanent)),
                        addition: (),
                    )],
                )],
            )"#,
            r#"(
                id: "player_type_addition",
                name: "Player Type Addition",
                face_id: "player_type_addition",
                mana_cost: "{1}",
                types: ["Artifact"],
                activated_abilities: [(
                    ability_id: "activated_01",
                    presentation: Fallback,
                    costs: [Tap],
                    effect: [AddTypes(
                        subject: Chosen((kind: AnyPlayer)),
                        addition: (card_types: [Artifact]),
                    )],
                )],
            )"#,
            r#"(
                id: "mixed_target_type_addition",
                name: "Mixed Target Type Addition",
                face_id: "mixed_target_type_addition",
                mana_cost: "{1}",
                types: ["Artifact"],
                activated_abilities: [(
                    ability_id: "activated_01",
                    presentation: Fallback,
                    costs: [Tap],
                    effect: [AddTypes(
                        subject: Chosen((kind: AnyTarget)),
                        addition: (card_types: [Artifact]),
                    )],
                )],
            )"#,
            r#"(
                id: "subtype_on_noncreature",
                name: "Subtype On Noncreature",
                face_id: "subtype_on_noncreature",
                mana_cost: "{1}",
                types: ["Artifact"],
                activated_abilities: [(
                    ability_id: "activated_01",
                    presentation: Fallback,
                    costs: [Tap],
                    effect: [AddTypes(
                        subject: Chosen((kind: AnyPermanent)),
                        addition: (creature_types: ["Knight"]),
                    )],
                )],
            )"#,
            r#"(
                id: "all_creature_types_on_noncreature",
                name: "All Creature Types On Noncreature",
                face_id: "all_creature_types_on_noncreature",
                mana_cost: "{1}",
                types: ["Artifact"],
                activated_abilities: [(
                    ability_id: "activated_01",
                    presentation: Fallback,
                    costs: [Tap],
                    effect: [AddTypes(
                        subject: Chosen((kind: AnyPermanent)),
                        addition: (all_creature_types: true),
                    )],
                )],
            )"#,
            r#"(
                id: "all_and_listed_creature_types",
                name: "All And Listed Creature Types",
                face_id: "all_and_listed_creature_types",
                mana_cost: "{W}",
                types: ["Enchantment", "Aura"],
                spell_effect: [AuraAttach(target: (kind: Creature))],
                static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: AttachedModifier(
                    add_types: (creature_types: ["Knight"], all_creature_types: true),
                ))],
            )"#,
            r#"(
                id: "copy_adding_all_creature_types",
                name: "Copy Adding All Creature Types",
                face_id: "copy_adding_all_creature_types",
                mana_cost: "{U}",
                types: ["Creature", "Shapeshifter"],
                power: 0,
                toughness: 0,
                static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: EntersAsCopy(
                    filter: (kind: Creature),
                    add_types: (all_creature_types: true),
                ))],
            )"#,
        ];
        for bad in invalid {
            assert!(
                matches!(
                    super::from_chunks(&[bad]),
                    Err(RegistryError::InvalidCard { .. })
                ),
                "expected malformed type addition to be rejected"
            );
        }
    }

    #[test]
    fn source_mana_cost_reduction_rejects_flexible_source_and_ability_symbols() {
        let template = r#"(
            id: "power_up_validation",
            name: "Power Up Validation",
            face_id: "power_up_validation",
            mana_cost: "SOURCE_COST",
            types: ["Creature", "Robot"],
            power: 2,
            toughness: 2,
            activated_abilities: [(
                ability_id: "activated_01",
                presentation: Fallback,
                costs: [Mana("ABILITY_COST")],
                cost_modifiers: [ConditionalSourceManaCostReduction(condition: Quantity(
                  count: PermanentsEnteredThisTurn(controllers: All, filter: (source_only: true)),
                  min: Some(1),
                ))],
                effect: [GainLife(amount: 1)],
            )],
        )"#;
        for (source, ability) in [("{W/U}", "{3}"), ("{2}", "{2/W}"), ("{X}", "{3}")] {
            let card = template
                .replace("SOURCE_COST", source)
                .replace("ABILITY_COST", ability);
            assert!(
                matches!(
                    super::from_chunks(&[&card]),
                    Err(RegistryError::InvalidCard { ref reason, .. })
                        if reason.contains("source mana cost reduction")
                ),
                "must reject source {source} with ability {ability}"
            );
        }
    }

    #[test]
    fn issue_183_power_up_cards_and_tokens_have_complete_registry_shapes() {
        let registry = crate::registry::global();
        for (id, source_cost, activation_cost) in [
            ("ninja_of_the_hand", "{2}{B}", "{4}{B}"),
            ("ultron_drone", "{3}", "{6}"),
            ("hercules,_prince_of_power", "{2}{G}", "{4}{G}"),
            ("white_tiger,_ava_ayala", "{1}{G}", "{5}{G}"),
            ("viv_vision,_teen_synthezoid", "{3}", "{7}"),
        ] {
            let face = registry
                .get(id)
                .unwrap_or_else(|| panic!("missing {id}"))
                .primary_face();
            assert_eq!(face.mana_cost.to_string(), source_cost, "{id}");
            let [ability] = face.activated_abilities.as_slice() else {
                panic!("{id} must have one power-up ability")
            };
            assert!(matches!(
                ability.costs.as_slice(),
                [AbilityCost::Mana(cost)] if cost.to_string() == activation_cost
            ));
            assert!(matches!(
                ability.cost_modifiers.as_slice(),
                [ActivatedCostModifier::ConditionalSourceManaCostReduction { .. }]
            ));
            assert!(matches!(
                ability.activation_limit,
                Some(crate::primitives::ActivationLimit::PerObject { max_activations: 1 })
            ));
        }

        let robot = registry
            .get("robot_villain_c_2_2")
            .expect("Robot Villain token");
        assert!(robot.primary_face().has_subtype("Robot"));
        assert!(robot.primary_face().has_subtype("Villain"));
        let tiger = registry.get("the_tiger_god").expect("The Tiger God token");
        assert!(tiger.primary_face().is_legendary);
        assert!(tiger.primary_face().has_subtype("Cat"));
        assert!(tiger.primary_face().has_subtype("God"));
    }

    #[test]
    fn issue_113_rejects_malformed_characteristic_replacements() {
        let invalid = [
            r#"(
                id: "empty_replacement_name",
                name: "Empty Replacement Name",
                face_id: "empty_replacement_name",
                mana_cost: "{U}",
                types: ["Enchantment", "Aura"],
                spell_effect: [AuraAttach(target: (kind: Creature))],
                static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: AttachedModifier(set_name: Some(" ")))],
            )"#,
            r#"(
                id: "duplicate_replacement_color",
                name: "Duplicate Replacement Color",
                face_id: "duplicate_replacement_color",
                mana_cost: "{U}",
                types: ["Enchantment", "Aura"],
                spell_effect: [AuraAttach(target: (kind: Creature))],
                static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: AttachedModifier(set_colors: Some([White, White])))],
            )"#,
            r#"(
                id: "conflicting_type_operations",
                name: "Conflicting Type Operations",
                face_id: "conflicting_type_operations",
                mana_cost: "{U}",
                types: ["Enchantment", "Aura"],
                spell_effect: [AuraAttach(target: (kind: Creature))],
                static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: AttachedModifier(
                    add_types: (card_types: [Artifact]),
                    set_types: Some((card_types: [Creature])),
                ))],
            )"#,
            r#"(
                id: "creature_subtype_without_creature_type",
                name: "Creature Subtype Without Creature Type",
                face_id: "creature_subtype_without_creature_type",
                mana_cost: "{U}",
                types: ["Enchantment", "Aura"],
                spell_effect: [AuraAttach(target: (kind: Creature))],
                static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: AttachedModifier(set_types: Some(
                    (card_types: [Artifact], creature_types: ["Citizen"])
                )))],
            )"#,
        ];

        for card in invalid {
            assert!(
                matches!(
                    super::from_chunks(&[card]),
                    Err(RegistryError::InvalidCard { .. })
                ),
                "expected malformed characteristic replacement to be rejected"
            );
        }
    }

    #[test]
    fn issue_173_rejects_invalid_snapshot_references_and_definitions() {
        for fields in [
            "cast_conditions: [ActivePlayer(players: Controller)], spell_effect: [GainLife(amount: Conditional(condition: CastSnapshot(index: 1), when_true: 4, otherwise: 2))]",
            "cast_conditions: [CastSnapshot(index: 0)], spell_effect: [GainLife(amount: 2)]",
            "cast_conditions: [Quantity(count: CreatureDeathsThisTurn, min: None, max: None)], spell_effect: [GainLife(amount: 2)]",
            "cast_conditions: [ActivePlayer(players: Controller)], modal_spell: (min_modes: 1, max_modes: 1, modes: [(mode_id: \"mode_01\", presentation: Fallback, effects: [GainLife(amount: Conditional(condition: CastSnapshot(index: 1), when_true: 4, otherwise: 2))])])",
        ] {
            let card = format!("(id: \"snapshot_test\", name: \"Snapshot Test\", types: [\"Instant\"], {fields})");
            assert!(matches!(super::from_chunks(&[&card]), Err(RegistryError::InvalidCard { .. })), "must reject: {fields}");
        }
    }

    #[test]
    fn issue_173_rejects_snapshots_outside_spell_resolution() {
        for fields in [
            "cost_modifiers: [ConditionalGenericReduction(amount: 1, condition: CastSnapshot(index: 0))]",
            "static_abilities: [(ability_id: \"static_01\", presentation: Fallback, definition: ConditionalSelfModifier(condition: CastSnapshot(index: 0), delta_power: 1))]",
            "static_abilities: [(ability_id: \"static_01\", presentation: Fallback, definition: EntersWithCounters(counter: PlusOnePlusOne, amount: Conditional(condition: CastSnapshot(index: 0), when_true: 4, otherwise: 2)))]",
            "activated_abilities: [(ability_id: \"activated_01\", presentation: Fallback, costs: [], effect: [GainLife(amount: Conditional(condition: CastSnapshot(index: 0), when_true: 4, otherwise: 2))])]",
            "activated_abilities: [(ability_id: \"activated_01\", presentation: Fallback, costs: [], conditions: [CastSnapshot(index: 0)], effect: [GainLife(amount: 1)])]",
            "triggered_abilities: [(ability_id: \"triggered_01\", presentation: Fallback, trigger: WhenSelfEntersBattlefield, effect: [GainLife(amount: Conditional(condition: CastSnapshot(index: 0), when_true: 4, otherwise: 2))])]",
            "triggered_abilities: [(ability_id: \"triggered_01\", presentation: Fallback, trigger: WhenSelfEntersBattlefield, intervening_if: Some(CastSnapshot(index: 0)), effect: [GainLife(amount: 1)])]",
            "triggered_abilities: [(ability_id: \"triggered_01\", presentation: Fallback, trigger: WheneverSelfAttacks(minimum_other_attackers: 0), effect: [DamageAttackedPlayerOrPlaneswalker(amount: Conditional(condition: CastSnapshot(index: 0), when_true: 4, otherwise: 2))])]",
            "spell_effect: [GrantTriggeredAbility(subject: Chosen((kind: Creature)), ability: (ability_id: \"triggered_01\", presentation: Fallback, trigger: WhenSelfDies, effect: [GainLife(amount: Conditional(condition: CastSnapshot(index: 0), when_true: 4, otherwise: 2))]))]",
        ] {
            let card = format!("(id: \"snapshot_test\", name: \"Snapshot Test\", face_id: \"snapshot_test\", types: [\"Creature\"], power: 1, toughness: 1, cast_conditions: [ActivePlayer(players: Controller)], {fields})");
            assert!(matches!(super::from_chunks(&[&card]), Err(RegistryError::InvalidCard { .. })), "must reject: {fields}");
        }
    }

    #[test]
    fn issue_289_event_count_loads_only_on_a_trigger_that_supplies_it() {
        let valid = r#"(
            id: "event_count_probe", name: "Event Count Probe", face_id: "event_count_probe",
            types: ["Creature"], power: 1, toughness: 1,
            triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback,
                trigger: WheneverPlayerDiscardsOneOrMoreCards(player: Controller),
                effect: [PutCounters(counter: PlusOnePlusOne, count: EventCount, subject: Source)])],
        )"#;
        super::from_chunks(&[valid])
            .expect("the discard-batch trigger supplies the committed count");

        for fields in [
            "static_abilities: [(ability_id: \"static_01\", presentation: Fallback, definition: EntersWithCounters(counter: PlusOnePlusOne, amount: EventCount))]",
            "static_abilities: [(ability_id: \"static_01\", presentation: Fallback, definition: SpellGenericReduction(casters: Controller, amount: EventCount))]",
            "spell_effect: [GainLife(amount: EventCount)]",
            "activated_abilities: [(ability_id: \"activated_01\", presentation: Fallback, costs: [], effect: [GainLife(amount: EventCount)])]",
            "triggered_abilities: [(ability_id: \"triggered_01\", presentation: Fallback, trigger: WhenSelfEntersBattlefield, effect: [GainLife(amount: EventCount)])]",
        ] {
            let card = format!("(id: \"event_count_probe\", name: \"Event Count Probe\", face_id: \"event_count_probe\", types: [\"Creature\"], power: 1, toughness: 1, {fields})");
            assert!(
                matches!(super::from_chunks(&[&card]), Err(RegistryError::InvalidCard { .. })),
                "must reject event count outside a supplying trigger: {fields}"
            );
        }
    }

    #[test]
    fn content_hash_is_stable_and_well_formed() {
        let h = crate::registry::content_hash();
        assert_eq!(h.len(), 16, "expected 16-char hex digest");
        assert!(h.chars().all(|c| c.is_ascii_hexdigit()));
        // Deterministic within a build (same embedded data → same digest).
        assert_eq!(h, crate::registry::content_hash());
    }

    #[test]
    fn generated_presentation_catalog_covers_normal_and_multiface_cards() {
        let registry = crate::registry::from_embedded().expect("embedded registry");
        for (card_id, face_id, card_name, face_name) in [
            (
                "grow_from_the_ashes",
                "grow_from_the_ashes",
                "Grow from the Ashes",
                "Grow from the Ashes",
            ),
            ("fire_ice", "fire", "Fire // Ice", "Fire"),
            ("fire_ice", "ice", "Fire // Ice", "Ice"),
        ] {
            let metadata = registry
                .presentation_face(card_id, face_id)
                .unwrap_or_else(|| panic!("missing {card_id}/{face_id}"));
            assert_eq!(metadata.card_name, card_name);
            assert_eq!(metadata.face_name, face_name);
            assert_eq!(metadata.oracle_text_sha256.len(), 64);
            assert!(metadata
                .oracle_text_sha256
                .chars()
                .all(|value| value.is_ascii_hexdigit() && !value.is_ascii_uppercase()));
        }
    }

    #[test]
    fn stable_identity_and_external_presentation_schema_is_fail_closed() {
        let missing_identity = r#"(
            id: "schema_probe", name: "Schema Probe", types: ["Creature"],
            power: 1, toughness: 1,
            triggered_abilities: [(
                trigger: WhenSelfEntersBattlefield,
                effect: [GainLife(amount: 1)],
                text: "When this creature enters, you gain 1 life.",
            )],
        )"#;
        assert!(super::from_chunks(&[missing_identity]).is_err());

        let valid_external_mapping = r#"(
            id: "schema_probe", name: "Schema Probe", face_id: "schema_probe",
            types: ["Creature"], power: 1, toughness: 1,
            triggered_abilities: [(
                ability_id: "triggered_01", presentation: OracleLines([1, 3]),
                trigger: WhenSelfEntersBattlefield,
                effect: [GainLife(amount: 1)],
            )],
        )"#;
        super::from_chunks(&[valid_external_mapping])
            .expect("stable identity and external Oracle line references should load");

        let valid_fallback = r#"(
            id: "schema_probe", name: "Schema Probe", face_id: "schema_probe",
            types: ["Creature"], power: 1, toughness: 1,
            activated_abilities: [(
                ability_id: "activated_01", presentation: Fallback,
                costs: [], effect: [GainLife(amount: 1)],
            )],
        )"#;
        super::from_chunks(&[valid_fallback])
            .expect("explicit fallback should load without external Oracle text");

        for invalid_id in ["", "Upper", "has-dash", "two__underscores", "fallback"] {
            let data = format!(
                r#"(
                    id: "schema_probe", name: "Schema Probe", face_id: "schema_probe",
                    types: ["Creature"], power: 1, toughness: 1,
                    activated_abilities: [(
                        ability_id: "{invalid_id}", presentation: Fallback,
                        costs: [], effect: [GainLife(amount: 1)],
                    )],
                )"#
            );
            assert!(super::from_chunks(&[&data]).is_err(), "{invalid_id:?}");
        }

        let duplicate_siblings = r#"(
            id: "schema_probe", name: "Schema Probe", face_id: "schema_probe",
            types: ["Creature"], power: 1, toughness: 1,
            activated_abilities: [
                (ability_id: "ability_01", presentation: Fallback, costs: [], effect: [GainLife(amount: 1)]),
                (ability_id: "ability_01", presentation: Fallback, costs: [], effect: [GainLife(amount: 2)]),
            ],
        )"#;
        assert!(super::from_chunks(&[duplicate_siblings]).is_err());

        let nested_collision = r#"(
            id: "schema_probe", name: "Schema Probe", face_id: "schema_probe",
            types: ["Creature"], power: 1, toughness: 1,
            static_abilities: [(
                ability_id: "static_01", presentation: Fallback,
                definition: AttachedModifier(
                    activated_abilities: [(
                        ability_id: "granted_01", presentation: Fallback,
                        costs: [], effect: [GainLife(amount: 1)],
                    )],
                    triggered_abilities: [(
                        ability_id: "granted_01", presentation: Fallback,
                        trigger: WhenSelfEntersBattlefield, effect: [GainLife(amount: 1)],
                    )],
                ),
            )],
        )"#;
        assert!(super::from_chunks(&[nested_collision]).is_err());

        let absent_presentation = r#"(
            id: "schema_probe", name: "Schema Probe", face_id: "schema_probe",
            types: ["Creature"], power: 1, toughness: 1,
            activated_abilities: [(
                ability_id: "activated_01", costs: [], effect: [GainLife(amount: 1)],
            )],
        )"#;
        assert!(super::from_chunks(&[absent_presentation]).is_err());

        for invalid in [
            "OracleLines([])",
            "OracleLines([0])",
            "OracleLines([2, 1])",
            "OracleLines([1, 1])",
        ] {
            let data = format!(
                r#"(
                    id: "schema_probe", name: "Schema Probe", face_id: "schema_probe",
                    types: ["Creature"], power: 1, toughness: 1,
                    activated_abilities: [(
                        ability_id: "activated_01", presentation: {invalid},
                        costs: [], effect: [GainLife(amount: 1)],
                    )],
                )"#
            );
            assert!(super::from_chunks(&[&data]).is_err(), "{invalid}");
        }

        for obsolete in ["text: \"legacy copy\",", "oracle_text: \"legacy copy\","] {
            let data = format!(
                r#"(
                    id: "schema_probe", name: "Schema Probe", face_id: "schema_probe",
                    types: ["Creature"], power: 1, toughness: 1,
                    activated_abilities: [(
                        ability_id: "activated_01", presentation: Fallback, {obsolete}
                        costs: [], effect: [GainLife(amount: 1)],
                    )],
                )"#
            );
            assert!(super::from_chunks(&[&data]).is_err(), "{obsolete}");
        }
    }

    #[test]
    fn issue_147_rejects_partial_conditional_base_pt_and_unbacked_payment_results() {
        let partial_pt = r#"(
            id: "bad_station_pt", name: "Bad Station PT", face_id: "bad_station_pt",
            types: ["Artifact", "Spacecraft"],
            static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: ConditionalSelfModifier(
                condition: Quantity(count: SourceCounterCount(counter: Charge), min: Some(4)),
                base_power: Some(2),
            ))],
        )"#;
        let error = super::from_chunks(&[partial_pt]).unwrap_err();
        assert!(matches!(
            error,
            RegistryError::InvalidCard { reason, .. }
                if reason.contains("base power and toughness must be provided together")
        ));

        let unbacked_payment = r#"(
            id: "bad_station_payment", name: "Bad Station Payment", face_id: "bad_station_payment",
            types: ["Artifact", "Spacecraft"],
            static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: ConditionalSelfModifier(
                condition: Quantity(count: SourceCounterCount(counter: Charge), min: Some(4)),
                activated_abilities: [(
                    ability_id: "activated_01", presentation: Fallback, costs: [],
                    effect: [PutCounters(
                        counter: Charge,
                        count: Count(CardResultCharacteristicSum(
                            filter: (source: Payment, action: Tap, players: Controller, card_type: Some(Creature)),
                            characteristic: Power,
                        )),
                        subject: Source,
                    )],
                )],
            ))],
        )"#;
        let error = super::from_chunks(&[unbacked_payment]).unwrap_err();
        assert!(matches!(
            error,
            RegistryError::InvalidCard { reason, .. }
                if reason.contains("Payment card result requires a compatible card cost")
        ));
    }

    #[test]
    fn issue_219_allows_only_stack_active_static_abilities_on_instants_and_sorceries() {
        let uncounterable = r#"(
            id: "uncounterable_instant", name: "Uncounterable Instant",
            face_id: "uncounterable_instant", types: ["Instant"],
            static_abilities: [(
                ability_id: "static_01", presentation: Fallback,
                definition: SpellCannotBeCountered,
            )],
        )"#;
        CardRegistry::from_chunks_and_tokens(&[uncounterable], &[])
            .expect("CR 113.6g static ability functions on the stack");

        let battlefield_only = r#"(
            id: "invalid_instant_static", name: "Invalid Instant Static",
            face_id: "invalid_instant_static", types: ["Instant"],
            static_abilities: [(
                ability_id: "static_01", presentation: Fallback, definition: Storied,
            )],
        )"#;
        assert!(CardRegistry::from_chunks_and_tokens(&[battlefield_only], &[]).is_err());
    }

    #[test]
    fn migrated_token_schema_probe() {
        for chunk in EMBEDDED_TOKEN_CHUNKS {
            RON_OPTS
                .from_str::<TokenDefinition>(chunk)
                .unwrap_or_else(|error| panic!("{error}: {chunk}"));
        }
    }

    #[test]
    fn spells_cast_last_turn_requires_an_explicit_aggregate() {
        use crate::primitives::{
            CountExpression, GameCondition, PlayerCountAggregate, RelativePlayerSet,
        };

        assert!(
            RON_OPTS
                .from_str::<GameCondition>(
                    "Quantity(count: SpellsCastLastTurn(players: All), min: Some(2))"
                )
                .is_err(),
            "a missing aggregate must not silently default to a sum"
        );
        let explicit = RON_OPTS
            .from_str::<GameCondition>(
                "Quantity(count: SpellsCastLastTurn(players: All, aggregate: Maximum), min: Some(2))",
            )
            .expect("explicit aggregate parses");
        assert_eq!(
            explicit,
            GameCondition::Quantity {
                count: CountExpression::SpellsCastLastTurn {
                    players: RelativePlayerSet::All,
                    aggregate: PlayerCountAggregate::Maximum,
                    filter: Default::default(),
                },
                min: Some(2),
                max: None,
            }
        );

        let registry = crate::registry::from_embedded().unwrap();
        for card_id in [
            "reckless_waif_merciless_predator",
            "village_ironsmith_ironfang",
            "convicted_killer_branded_howler",
            "grizzled_outcasts_krallenhorde_wantons",
            "solitary_hunter_one_of_the_pack",
            "tormented_pariah_rampaging_werewolf",
            "villagers_of_estwald_howlpack_of_estwald",
        ] {
            let definition = registry.get(card_id).expect("werewolf DFC is registered");
            let back = &definition.faces[1].triggered_abilities[0];
            assert!(
                matches!(
                    back.intervening_if,
                    Some(GameCondition::Quantity {
                        count: CountExpression::SpellsCastLastTurn {
                            aggregate: PlayerCountAggregate::Maximum,
                            ..
                        },
                        min: Some(2),
                        ..
                    })
                ),
                "{card_id} back face uses the per-player maximum: {:?}",
                back.intervening_if
            );
        }
    }
}
