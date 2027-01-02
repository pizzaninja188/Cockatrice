//! Rules-visible permanent characteristics.
//!
//! [`GameEngine::characteristics`] is the single engine entry point for derived power,
//! toughness, types, colors, keywords, and controller. It deliberately mirrors the CR 613
//! layer order:
//!
//! 1. copy effects;
//! 2. control-changing effects;
//! 3. text-changing effects;
//! 4. type-changing effects;
//! 5. color-changing effects;
//! 6. ability-adding/removing effects;
//! 7. power/toughness CDAs, setters, modifiers, counters, then switches.
//!
//! Unused layer subparts remain explicit identity stages.
//! CR 613.8 dependency ordering is modeled for layer-4 type-changing effects using a pure
//! evolving battlefield snapshot. Replacement/prevention choice ordering
//! (CR 616) is the separate shared pipeline in `engine/replacement.rs`.
//!
//! The calculation is side-effect-free and depends only on `GameState`, the registry, and the
//! queried object id, which is why `GameEngine::characteristics` can memoize it inside a
//! read-only scope (`read_memo`) without changing callers.

use super::history::{battlefield_quantity_value, cohort_value, relative_player_set_contains};
use super::*;

/// The complete rules-visible characteristic snapshot currently modeled for a permanent.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub struct Characteristics {
    /// Rules-only CR 202.3 mana value; not a new wire field.
    pub mana_value: u32,
    pub controller: PlayerId,
    /// Rules-visible names after copy, face-down, and layer-3 text-changing effects. The vector
    /// preserves nameless and future multi-name objects without conflating names with card ids.
    pub names: Vec<String>,
    pub types: Vec<String>,
    /// CR 702.73 Changeling without materializing the entire CR 205.3m list per snapshot.
    pub all_creature_types: bool,
    pub supertypes: Vec<String>,
    pub colors: Vec<Color>,
    pub keywords: Vec<Keyword>,
    pub protections: Vec<ProtectionQuality>,
    pub evasions: Vec<Evasion>,
    /// CR 702.168: a printed or copied disguise ability. A face-down permanent's own values list
    /// only what turned it face down, and losing all abilities removes it.
    pub(crate) has_disguise: bool,
    /// A granted nonkeyword ability, evaluated with layer-six grants and removals.
    pub(crate) granted_cant_be_blocked: bool,
    /// "This creature can't block" granted by the suspected designation (CR 701.60c), evaluated
    /// with layer-six grants and removals.
    pub(crate) granted_cant_block: bool,
    pub power: Option<u32>,
    pub toughness: Option<u32>,
    /// Signed rules values (CR 208.1) for quantity arithmetic and the public wire projection;
    /// `power`/`toughness` above are their nonnegative damage projections.
    pub(crate) signed_power: Option<i64>,
    pub(crate) signed_toughness: Option<i64>,
    /// Power after layers 7a and 7b (CR 613.4a-b), before anything modifies it.
    pub(crate) signed_base_power: Option<i64>,
}

/// The nonnegative projection used for combat damage and other quantities that cannot be
/// negative (CR 510.1a: a creature with 0 or less power assigns no combat damage).
/// Append the values from `extra` that `into` lacks, keeping first-seen order.
fn merge_unique<T: PartialEq>(into: &mut Vec<T>, extra: Vec<T>) {
    for value in extra {
        if !into.contains(&value) {
            into.push(value);
        }
    }
}

fn unsigned_projection(value: i64) -> u32 {
    value.clamp(0, i64::from(u32::MAX)) as u32
}

impl Characteristics {
    /// Set the pre-layer-7 base power/toughness, keeping the signed rules value and its
    /// nonnegative projection in step.
    pub(crate) fn set_base_power_toughness(&mut self, power: Option<i32>, toughness: Option<i32>) {
        self.signed_power = power.map(i64::from);
        self.signed_base_power = self.signed_power;
        self.signed_toughness = toughness.map(i64::from);
        self.power = self.signed_power.map(unsigned_projection);
        self.toughness = self.signed_toughness.map(unsigned_projection);
    }

    /// Signed current power (CR 208.1); `power` is its nonnegative damage projection.
    pub fn signed_power(&self) -> Option<i64> {
        self.signed_power
    }

    /// "Power greater than its base power" (Kutzil, Malamet Exemplar).
    pub(crate) fn power_above_base(&self) -> bool {
        self.signed_power
            .zip(self.signed_base_power)
            .is_some_and(|(power, base)| power > base)
    }

    /// Signed current toughness (CR 208.1); `toughness` is its nonnegative projection.
    pub fn signed_toughness(&self) -> Option<i64> {
        self.signed_toughness
    }

    pub fn has_name(&self, name: &str) -> bool {
        self.names.iter().any(|candidate| candidate == name)
    }

    /// The values a protection quality compares when this object is the source (CR 702.16a).
    pub fn protection_subject(&self) -> ProtectionSubject<'_> {
        ProtectionSubject {
            colors: &self.colors,
            types: &self.types,
            all_creature_types: self.all_creature_types,
        }
    }

    pub fn primary_name(&self) -> Option<&str> {
        self.names.first().map(String::as_str)
    }

    pub fn has_type(&self, card_type: &str) -> bool {
        self.types.iter().any(|t| t == card_type)
            || (self.all_creature_types && is_creature_type(card_type))
    }

    pub fn is_creature(&self) -> bool {
        self.has_type("Creature")
    }

    pub fn is_artifact(&self) -> bool {
        self.has_type("Artifact")
    }

    pub fn is_aura(&self) -> bool {
        self.has_type("Aura")
    }

    pub fn is_legendary(&self) -> bool {
        self.supertypes.iter().any(|t| t == "Legendary")
    }

    pub fn has_supertype(&self, supertype: &str) -> bool {
        self.supertypes.iter().any(|value| value == supertype)
    }

    /// The one derived-characteristics reading of a [`CardTypeFilter`], shared by permanents,
    /// stack objects and cards in other zones. Outside the battlefield and stack a split card or
    /// Room already carries both halves' types (CR 709.4), so "nonland" means no half is a land.
    pub fn matches_card_type(&self, filter: CardTypeFilter) -> bool {
        let is_land = self.has_type("Land");
        match filter {
            CardTypeFilter::BasicLand => is_land && self.has_supertype("Basic"),
            CardTypeFilter::Land => is_land,
            CardTypeFilter::Enchantment => self.has_type("Enchantment"),
            CardTypeFilter::Instant => self.has_type("Instant"),
            CardTypeFilter::Sorcery => self.has_type("Sorcery"),
            CardTypeFilter::InstantOrSorcery => {
                self.has_type("Instant") || self.has_type("Sorcery")
            }
            CardTypeFilter::Creature => self.is_creature(),
            CardTypeFilter::Artifact => self.is_artifact(),
            CardTypeFilter::Planeswalker => self.has_type("Planeswalker"),
            CardTypeFilter::Battle => self.has_type("Battle"),
            CardTypeFilter::Nonland => !is_land,
            CardTypeFilter::NonlandPermanent => {
                !is_land
                    && tricerules_card_model::primitives::PermanentTypeFilter::ALL
                        .iter()
                        .any(|kind| self.has_type(kind.as_str()))
            }
            CardTypeFilter::Noncreature => !self.is_creature(),
        }
    }

    pub fn has_keyword(&self, keyword: Keyword) -> bool {
        self.keywords.contains(&keyword)
    }
}

pub(super) fn apply_type_line_replacement(
    characteristics: &mut Characteristics,
    replacement: &tricerules_card_model::primitives::TypeLineReplacement,
) {
    characteristics.all_creature_types = false;
    characteristics.types.clear();
    characteristics.types.extend(
        replacement
            .card_types
            .iter()
            .map(|card_type| card_type.as_str().to_string()),
    );
    characteristics
        .types
        .extend(replacement.creature_types.iter().cloned());
    characteristics.types.extend(
        replacement
            .artifact_types
            .iter()
            .map(|subtype| subtype.as_str().to_owned()),
    );
    characteristics.types.extend(
        replacement
            .land_types
            .iter()
            .map(|land_type| land_type.as_str().to_string()),
    );
}

pub(super) fn apply_creature_type_removal(characteristics: &mut Characteristics) {
    characteristics.types.retain(|value| value != "Creature");
    if !characteristics.has_type("Kindred") {
        characteristics.all_creature_types = false;
        characteristics
            .types
            .retain(|value| !is_creature_type(value));
    }
}

const PLANESWALKER_SUBTYPES: &[&str] = &[
    "Ajani",
    "Aminatou",
    "Angrath",
    "Arlinn",
    "Ashiok",
    "Bahamut",
    "Basri",
    "Bolas",
    "Calix",
    "Chandra",
    "Comet",
    "Dack",
    "Dakkon",
    "Daretti",
    "Davriel",
    "Dellian",
    "Dihada",
    "Domri",
    "Dovin",
    "Ellywick",
    "Elminster",
    "Elspeth",
    "Estrid",
    "Freyalise",
    "Garruk",
    "Gideon",
    "Grist",
    "Guff",
    "Huatli",
    "Jace",
    "Jared",
    "Jaya",
    "Jeska",
    "Kaito",
    "Karn",
    "Kasmina",
    "Kaya",
    "Kiora",
    "Koth",
    "Liliana",
    "Lolth",
    "Lukka",
    "Minsc",
    "Mordenkainen",
    "Nahiri",
    "Narset",
    "Niko",
    "Nissa",
    "Nixilis",
    "Oko",
    "Quintorius",
    "Ral",
    "Rowan",
    "Saheeli",
    "Samut",
    "Sarkhan",
    "Serra",
    "Sivitri",
    "Sorin",
    "Szat",
    "Tamiyo",
    "Tasha",
    "Teferi",
    "Teyo",
    "Tezzeret",
    "Tibalt",
    "Tyvar",
    "Ugin",
    "Urza",
    "Venser",
    "Vivien",
    "Vraska",
    "Vronos",
    "Will",
    "Windgrace",
    "Wrenn",
    "Xenagos",
    "Yanggu",
    "Yanling",
    "Zariel",
];

fn is_planeswalker_subtype(value: &str) -> bool {
    PLANESWALKER_SUBTYPES.contains(&value)
}

/// Project CR 205.1a removal so dependency probes distinguish an effective type/subtype change
/// from an instruction tag that is identical across two recipient snapshots. CR 205.3j's names
/// are disjoint from the modeled land and creature subtype sets, but retain the cross-type rule
/// explicitly for any shared subtype.
pub(super) fn planeswalker_removal_signature(
    characteristics: &Characteristics,
) -> (bool, Vec<String>) {
    let keeps_creature_subtypes =
        characteristics.is_creature() || characteristics.has_type("Kindred");
    let keeps_land_subtypes = characteristics.has_type("Land");
    let removed_subtypes = characteristics
        .types
        .iter()
        .filter(|value| is_planeswalker_subtype(value))
        .filter(|value| {
            !(keeps_creature_subtypes && is_creature_type(value)
                || keeps_land_subtypes && is_land_subtype(value))
        })
        .cloned()
        .collect();
    (characteristics.has_type("Planeswalker"), removed_subtypes)
}

pub(super) fn apply_planeswalker_type_removal(characteristics: &mut Characteristics) {
    let (_, removed_subtypes) = planeswalker_removal_signature(characteristics);
    characteristics.types.retain(|value| {
        value != "Planeswalker" && !removed_subtypes.iter().any(|removed| removed == value)
    });
}

pub(super) fn apply_type_line_addition(
    characteristics: &mut Characteristics,
    addition: &tricerules_card_model::TypeLineAddition,
) {
    add_types_to_line(&mut characteristics.types, addition);
    // CR 205.3d: like a listed creature type, this needs a card type that can have one.
    characteristics.all_creature_types |= addition.all_creature_types
        && (characteristics.is_creature() || characteristics.has_type("Kindred"));
}

/// CR 707.9b: write a copy effect's "in addition to its other types" into copiable values.
pub(super) fn add_types_to_copiable_face(
    face: &mut CardFace,
    addition: &tricerules_card_model::TypeLineAddition,
) {
    if !addition.is_empty() {
        add_types_to_line(&mut face.types, addition);
        face.derive_type_flags();
    }
}

/// CR 205.1b, 205.3d: an added subtype applies only where its card type is present.
fn add_types_to_line(types: &mut Vec<String>, addition: &tricerules_card_model::TypeLineAddition) {
    fn add(types: &mut Vec<String>, value: &str) {
        if !types.iter().any(|existing| existing == value) {
            types.push(value.to_string());
        }
    }
    let has = |types: &[String], value: &str| types.iter().any(|existing| existing == value);
    for card_type in &addition.card_types {
        add(types, card_type.as_str());
    }
    if has(types, "Creature") || has(types, "Kindred") {
        for creature_type in &addition.creature_types {
            add(types, creature_type);
        }
    }
    if has(types, "Artifact") {
        for artifact_type in &addition.artifact_types {
            add(types, artifact_type.as_str());
        }
    }
    if has(types, "Land") {
        for land_type in &addition.land_types {
            add(types, land_type.as_str());
        }
    }
}

mod early_layers;
use early_layers::EarlyLayerView;

struct CharacteristicsEvaluator<'a> {
    state: &'a GameState,
    registry: &'static CardRegistry,
    /// Read every nontoken card outside the battlefield and stack as the physical card in its
    /// zone (CR 400.7), ignoring copiable values that an in-flight battlefield entry projects
    /// onto it (CR 614.12). Zone card readers set this; entry projection must not.
    physical_cards: bool,
}

impl<'a> CharacteristicsEvaluator<'a> {
    fn new(state: &'a GameState, registry: &'static CardRegistry) -> Self {
        Self {
            state,
            registry,
            physical_cards: false,
        }
    }

    /// Whether `object` is read from its printed card alone: a nontoken card outside the
    /// battlefield and stack, unless an entry projection's copy applies to it.
    fn is_physical_card_outside_stack(&self, object: &GameObject) -> bool {
        !matches!(object.zone, Zone::Battlefield | Zone::Stack)
            && object.token_origin.is_none()
            && object.token_faces.is_none()
            && (self.physical_cards || object.copiable_values.is_none())
    }

    /// The face whose characteristics `oid` currently has. Outside the battlefield and stack a
    /// card has its front or normal face (CR 710.2, 712.8a, 715.4); a split card or Room combines
    /// both halves ([`Self::combined_halves_outside_stack`]).
    fn face(&self, oid: ObjectId) -> Option<Cow<'a, CardFace>> {
        let object = self.state.objects.get(&oid)?;
        if self.is_physical_card_outside_stack(object) {
            return Some(Cow::Borrowed(
                self.registry.get(&object.card_id)?.primary_face(),
            ));
        }
        effective_face_from(self.state, self.registry, oid)
    }
}

/// CR 700.5a: devotion reads only copy/face-down mana costs and layer-2 control. Calling the
/// full characteristics evaluator here would recurse through the God's own type condition.
pub(super) fn devotion_value(
    state: &GameState,
    registry: &'static CardRegistry,
    controller: PlayerId,
    color: Color,
    excluded_entrant: Option<ObjectId>,
) -> u32 {
    use tricerules_card_model::ManaSymbol;
    let evaluator = CharacteristicsEvaluator::new(state, registry);
    state
        .objects
        .iter()
        .filter(|(oid, object)| {
            object.zone == Zone::Battlefield
                && object.phase_status.is_none()
                && excluded_entrant != Some(**oid)
                && !object.face_down
                && evaluator.layer_2_controller(**oid, &mut Vec::new()) == controller
        })
        .filter_map(|(&oid, object)| {
            let face = effective_face_from(state, registry, oid)?;
            let retained_flip_cost = (object.copiable_values.is_none()
                && object.token_origin.is_none())
            .then(|| registry.get(&object.card_id))
            .flatten()
            .filter(|definition| definition.layout == Layout::Flip)
            .map(|definition| &definition.primary_face().mana_cost);
            let cost = retained_flip_cost.unwrap_or(&face.mana_cost);
            Some(
                cost.pips
                    .iter()
                    .filter(|pip| match pip {
                        ManaSymbol::W => color == Color::White,
                        ManaSymbol::U => color == Color::Blue,
                        ManaSymbol::B => color == Color::Black,
                        ManaSymbol::R => color == Color::Red,
                        ManaSymbol::G => color == Color::Green,
                        ManaSymbol::Hybrid(first, second)
                        | ManaSymbol::HybridPhyrexian(first, second) => {
                            first.color() == color || second.color() == color
                        }
                        ManaSymbol::MonoHybrid(_, pip) | ManaSymbol::Phyrexian(pip) => {
                            pip.color() == color
                        }
                        ManaSymbol::C | ManaSymbol::Generic(_) | ManaSymbol::X | ManaSymbol::S => {
                            false
                        }
                    })
                    .count() as u32,
            )
        })
        .fold(0, u32::saturating_add)
}

pub(super) fn characteristics_from(
    state: &GameState,
    registry: &'static CardRegistry,
    oid: ObjectId,
) -> Option<Characteristics> {
    super::read_memo::count_evaluation();
    if state
        .objects
        .get(&oid)
        .is_some_and(|object| object.phase_status.is_some())
    {
        return None;
    }
    CharacteristicsEvaluator::new(state, registry).characteristics(oid)
}

/// The physical card in its zone, for a nontoken card outside the battlefield and stack: the
/// layer pipeline with any in-flight entry copy ignored (CR 400.7). Zone card readers use this.
pub(super) fn physical_card_characteristics_from(
    state: &GameState,
    registry: &'static CardRegistry,
    oid: ObjectId,
) -> Option<Characteristics> {
    super::read_memo::count_evaluation();
    CharacteristicsEvaluator {
        physical_cards: true,
        ..CharacteristicsEvaluator::new(state, registry)
    }
    .characteristics(oid)
}

/// [`physical_card_characteristics_from`] through CR 613 layer 5: copy, control, text, type and
/// color, without abilities (layer 6) or power and toughness (layer 7). A reader that needs only
/// those characteristics uses this, so a layer-7a characteristic-defining ability that reads the
/// same cards never evaluates itself (CR 604.3, 613.8).
pub(super) fn physical_card_characteristics_through_layer_5(
    state: &GameState,
    registry: &'static CardRegistry,
    oid: ObjectId,
) -> Option<Characteristics> {
    super::read_memo::count_evaluation();
    CharacteristicsEvaluator {
        physical_cards: true,
        ..CharacteristicsEvaluator::new(state, registry)
    }
    .characteristics_through_layer_5(oid)
}

/// [`physical_card_characteristics_through_layer_5`] for several cards outside the battlefield, in
/// ascending ID order. Zone events read every graveyard and exile card this way.
pub(super) fn physical_cards_characteristics_through_layer_5(
    state: &GameState,
    registry: &'static CardRegistry,
    cards: &[ObjectId],
) -> BTreeMap<ObjectId, Characteristics> {
    super::read_memo::count_evaluation();
    CharacteristicsEvaluator {
        physical_cards: true,
        ..CharacteristicsEvaluator::new(state, registry)
    }
    .cards_through_layer_5(cards)
}

/// CR 800.4c's out-of-index reconciliation still needs the controller that live layer-2
/// effects assign to a phased object. Keep this derived value private to that rule hook; a phased
/// permanent has no current characteristics or controller for ordinary game actions.
pub(super) fn phased_out_controller_for_reconciliation(
    state: &GameState,
    registry: &'static CardRegistry,
    oid: ObjectId,
) -> Option<PlayerId> {
    state
        .objects
        .get(&oid)
        .filter(|object| object.zone == Zone::Battlefield && object.phase_status.is_some())?;
    CharacteristicsEvaluator::new(state, registry)
        .characteristics(oid)
        .map(|characteristics| characteristics.controller)
}

pub(super) fn entry_characteristics_through_layer_5(
    state: &GameState,
    registry: &'static CardRegistry,
    event: &BattlefieldEntryEvent,
    face: &CardFace,
    statics: &[(AbilityDefinitionId, &StaticAbilityDef)],
    effects: &[ContinuousEffect],
) -> Option<(Characteristics, bool)> {
    CharacteristicsEvaluator::new(state, registry)
        .evaluate_entry_layers(event, face, statics, effects)
}

/// CR 601.2f: characteristics of a proposed spell while its cost is determined. Legal-action
/// generation evaluates the card before its physical object is moved to the stack, so start from
/// the selected face and apply the type/color layers that the current effect model allows to
/// affect that exact object. Battlefield permanent scopes do not affect a spell candidate, and the
/// card counts as `controller`'s spell even while it is still in the zone it is cast from.
pub(super) fn spell_cast_characteristics(
    state: &GameState,
    registry: &'static CardRegistry,
    oid: ObjectId,
    controller: PlayerId,
    face: &CardFace,
) -> Characteristics {
    let characteristics = Characteristics {
        mana_value: face.mana_cost.mana_value_on_stack(0),
        controller,
        names: vec![face.name.clone()],
        types: face.types.clone(),
        all_creature_types: face
            .characteristic_defining_abilities
            .iter()
            .any(|ability| {
                matches!(
                    &ability.definition,
                    CharacteristicDefiningAbility::Changeling
                )
            }),
        supertypes: face.supertypes.clone(),
        colors: face.colors(),
        keywords: face.keywords.clone(),
        protections: face.protections.clone(),
        evasions: face.evasions.clone(),
        has_disguise: face.disguise_cost.is_some(),
        granted_cant_be_blocked: false,
        granted_cant_block: false,
        power: face
            .power
            .map(|value| unsigned_projection(i64::from(value))),
        toughness: face
            .toughness
            .map(|value| unsigned_projection(i64::from(value))),
        signed_power: face.power.map(i64::from),
        signed_toughness: face.toughness.map(i64::from),
        signed_base_power: face.power.map(i64::from),
    };
    CharacteristicsEvaluator::new(state, registry).evaluate_spell_layers(oid, characteristics)
}

/// CR 208.2a, 604.3: the power of the spell a player would cast with `face`, counted by a power-defining
/// ability where the card is now (Maro reads the hand while it is still in the library).
pub(super) fn proposed_spell_power(
    state: &GameState,
    registry: &'static CardRegistry,
    oid: ObjectId,
    controller: PlayerId,
    face: &CardFace,
) -> Option<i64> {
    let defined = face
        .characteristic_defining_abilities
        .iter()
        .find_map(|ability| match &ability.definition {
            CharacteristicDefiningAbility::CountScaledPowerToughness {
                count,
                power_per_match,
                ..
            } if *power_per_match != 0 => Some((count, *power_per_match)),
            _ => None,
        });
    let Some((count, power_per_match)) = defined else {
        return face.power.map(i64::from);
    };
    let context = ConditionContext {
        controller,
        source_object_id: oid,
        source_zone_change: state.zone_change_generation.get(&oid).copied().unwrap_or(0),
        resolving_spell_id: None,
        stack_item: None,
        previous_effect_result: None,
    };
    let matches = CharacteristicsEvaluator::new(state, registry)
        .static_scaling_count(count, context, None)
        .unwrap_or(0);
    Some(i64::from(power_per_match).saturating_mul(matches))
}

/// CR 105.2/707.10: a spell on the stack uses its selected face, even when it is a copy with no
/// backing GameObject. Only effects that reach spells apply; battlefield creature/permanent scopes
/// must not change a creature/permanent spell. `None` for an ability.
pub(super) fn stack_spell_characteristics(
    state: &GameState,
    registry: &'static CardRegistry,
    item: &StackItem,
) -> Option<Characteristics> {
    if item.ability_text.is_some() {
        return None;
    }
    let face = super::copying::stack_spell_face(registry, item)?;
    let mut characteristics =
        spell_cast_characteristics(state, registry, item.id, item.controller, &face);
    characteristics.mana_value = face.mana_cost.mana_value_on_stack(item.chosen_x);
    Some(characteristics)
}

pub(super) fn stack_spell_colors(
    state: &GameState,
    registry: &'static CardRegistry,
    item: &StackItem,
) -> Option<Vec<Color>> {
    stack_spell_characteristics(state, registry, item).map(|characteristics| characteristics.colors)
}

fn characteristic_condition_requires_world_view(condition: &GameCondition) -> bool {
    match condition {
        GameCondition::Quantity { count, .. } => quantity_reads_battlefield(count),
        GameCondition::ForPlayers { predicate, .. } => predicate.reads_battlefield(),
        GameCondition::AllOf(conditions) | GameCondition::AnyOf(conditions) => conditions
            .iter()
            .any(characteristic_condition_requires_world_view),
        _ => false,
    }
}

fn quantity_reads_battlefield(count: &CountExpression) -> bool {
    match count {
        CountExpression::BattlefieldCreatures { .. } => true,
        CountExpression::PlayersMatching { predicate, .. } => predicate.reads_battlefield(),
        CountExpression::Cohort { cohort, .. } => cohort.reads_battlefield(),
        CountExpression::Affine { terms, .. } => terms
            .iter()
            .any(|term| quantity_reads_battlefield(&term.quantity)),
        _ => false,
    }
}

fn condition_reads_graveyard(condition: &GameCondition) -> bool {
    fn quantity(count: &CountExpression) -> bool {
        match count {
            CountExpression::Cohort { cohort, .. } => cohort.reads_graveyard(),
            CountExpression::Affine { terms, .. } => {
                terms.iter().any(|term| quantity(&term.quantity))
            }
            _ => false,
        }
    }
    match condition {
        GameCondition::Quantity { count, .. } => quantity(count),
        GameCondition::AllOf(conditions) | GameCondition::AnyOf(conditions) => {
            conditions.iter().any(condition_reads_graveyard)
        }
        _ => false,
    }
}

impl CharacteristicsEvaluator<'_> {
    fn characteristics(&self, oid: ObjectId) -> Option<Characteristics> {
        // Layer-7 conditions such as "you control an artifact" need the same full
        // battlefield snapshot that their pre-refactor evaluator used. Duplicant's
        // cross-zone dependency also requires a world view, which evaluate_early_layers
        // detects from its layer-4 component.
        let world_required = self
            .state
            .continuous_effects
            .iter()
            .filter_map(|effect| effect.condition.as_ref())
            .any(characteristic_condition_requires_world_view);
        let early_view = self.evaluate_early_layers(oid, world_required)?;
        self.characteristics_from_early_view(oid, &early_view)
    }

    fn characteristics_from_early_view(
        &self,
        oid: ObjectId,
        early_view: &EarlyLayerView,
    ) -> Option<Characteristics> {
        let object = self.state.objects.get(&oid)?;
        let pre_layer_6 = early_view.objects.get(&oid)?.characteristics.clone();
        let (mut result, layer_6_effects) = self.through_layer_6(object, &pre_layer_6);
        // Layer-7 scopes may inspect current keywords. Resolve their membership only after all
        // layer-6 additions/removals have been applied; a keyword grant in layer 6 and a P/T
        // modifier in layer 7 are in different layers, so this adds no 613.8 dependency.
        let mut ordered_effects = layer_6_effects;
        ordered_effects.extend(self.ordered_layer_7_effects(
            oid,
            &result,
            &pre_layer_6,
            Some(early_view),
        ));
        self.apply_layer_7_power_toughness(oid, object, &mut result, &ordered_effects, early_view);
        Some(result)
    }

    /// `object`'s characteristics with layer 6 applied to `pre_layer_6`, and the effects that
    /// applied. Every scope and condition it evaluates reads at most layer 5.
    fn through_layer_6(
        &self,
        object: &GameObject,
        pre_layer_6: &Characteristics,
    ) -> (Characteristics, Vec<&ContinuousEffect>) {
        let effects = self.ordered_layer_6_effects(object.id, pre_layer_6);
        let mut result = pre_layer_6.clone();
        self.apply_layer_6_abilities(object, &mut result, &effects);
        (result, effects)
    }

    fn duplicant_link_key(
        &self,
        source_id: ObjectId,
        producer_ability_id: &tricerules_card_model::AbilityId,
        linked_exile_id: &tricerules_card_model::AbilityLinkId,
    ) -> Option<LinkedExileKey> {
        printed_exile_link_key(
            self.state,
            self.registry,
            source_id,
            producer_ability_id,
            linked_exile_id,
        )
    }

    pub(super) fn duplicant_linked_creature_object(
        &self,
        source_id: ObjectId,
        producer_ability_id: &tricerules_card_model::AbilityId,
        linked_exile_id: &tricerules_card_model::AbilityLinkId,
        early_view: &EarlyLayerView,
    ) -> Option<ObjectId> {
        let key = self.duplicant_link_key(source_id, producer_ability_id, linked_exile_id)?;
        self.state
            .linked_exile_records
            .get(&key)?
            .iter()
            .rev()
            .find_map(|record| {
                let object = self.state.objects.get(&record.object_id)?;
                let current_generation = self
                    .state
                    .zone_change_generation
                    .get(&record.object_id)
                    .copied()
                    .unwrap_or(0);
                (object.zone == Zone::Exile
                    && current_generation == record.zone_change_generation
                    && early_view
                        .objects
                        .get(&record.object_id)
                        .is_some_and(|linked| linked.characteristics.is_creature()))
                .then_some(record.object_id)
            })
    }

    /// A battlefield object's characteristics for `count`, a static P/T count evaluated in layer
    /// 7: layers 1-5, from the early-layer view when it holds the object, and then layer 6 when
    /// the count reads abilities. Layer 6 never reads a layer-7 result, so a creature may count
    /// itself (CR 613.1f, 613.4a).
    fn static_battlefield_characteristics(
        &self,
        count: &CountExpression,
        early_view: Option<&EarlyLayerView>,
        oid: ObjectId,
    ) -> Option<Characteristics> {
        let pre_layer_6 = early_view
            .and_then(|view| view.objects.get(&oid))
            .map(|object| object.characteristics.clone())
            .or_else(|| self.characteristics_through_layer_5(oid))?;
        if !count.reads_battlefield_abilities() {
            return Some(pre_layer_6);
        }
        let object = self.state.objects.get(&oid)?;
        Some(self.through_layer_6(object, &pre_layer_6).0)
    }

    /// CR 109.5: the "you" of a static count. It is the current controller on the battlefield or
    /// stack, and the owner in a zone where the card has no controller. Stack objects retain
    /// their owner as base_controller, so this reads the actual spell controller.
    fn static_count_player(&self, context: ConditionContext<'_>) -> Option<PlayerId> {
        let object = self.state.objects.get(&context.source_object_id)?;
        Some(match object.zone {
            Zone::Battlefield => context.controller,
            Zone::Stack => self
                .state
                .stack
                .iter()
                .find(|item| item.id == object.id)
                .map(|item| item.controller)
                .or_else(|| {
                    self.state
                        .pending_spell_cast
                        .as_ref()
                        .filter(|pending| pending.reserved_object_id == object.id)
                        .map(|pending| pending.caster)
                })
                .unwrap_or(context.controller),
            _ => object.owner,
        })
    }

    /// Evaluate a public, dependency-free count for a static P/T scaling modifier inside the
    /// layer pipeline. Battlefield counts use pre-layer-7 derived characteristics
    /// ([`Self::static_battlefield_characteristics`]), so a layer-7
    /// effect cannot recurse into itself; graveyard counts read each card's derived
    /// characteristics in the graveyard, which validation keeps acyclic (CR 604.3, 613.8;
    /// `LayeredReads::validate_for`). Mirrors `CountExpression::validate_static_count`. A
    /// type-changing effect's condition is instead evaluated mid-layer-4 against the in-progress
    /// early view, which is why validation lets it read types: `early_layers.rs` orders those
    /// effects by dependency.
    fn static_scaling_count(
        &self,
        expression: &CountExpression,
        context: ConditionContext<'_>,
        early_view: Option<&EarlyLayerView>,
    ) -> Option<i64> {
        match expression {
            CountExpression::CardsInHand {
                players: ConditionPlayerSet::Relative(RelativePlayerSet::Controller),
            } => {
                let player = self.static_count_player(context)?;
                self.state
                    .players
                    .iter()
                    .find(|candidate| candidate.id == player && !candidate.has_lost)
                    .map(|candidate| {
                        i64::from(super::history::clamp_public_count(candidate.hand.len()))
                    })
            }
            CountExpression::ControllerSpeed => Some(super::speed::speed_value(
                self.state,
                self.static_count_player(context)?,
            )),
            CountExpression::BattlefieldCreatures { .. } => {
                battlefield_quantity_value(self.state, self.registry, expression, context, |oid| {
                    self.static_battlefield_characteristics(expression, early_view, oid)
                })
            }
            // Registry admission keeps event-observed cohorts out of static readings.
            CountExpression::Cohort { cohort, aggregate } => cohort_value(
                self.state,
                self.registry,
                cohort,
                *aggregate,
                context,
                None,
                super::history::CohortReaders {
                    battlefield: |oid| {
                        self.static_battlefield_characteristics(expression, early_view, oid)
                    },
                    graveyard: |oid| self.static_graveyard_characteristics(early_view, oid),
                },
            ),
            CountExpression::Affine { constant, terms } => {
                let mut total = i64::from(*constant);
                for term in terms {
                    let value = self.static_scaling_count(&term.quantity, context, early_view)?;
                    total = total.saturating_add(i64::from(term.coefficient).saturating_mul(value));
                }
                Some(total)
            }
            _ => None,
        }
    }

    /// One battlefield object's characteristics as a characteristic condition sees them: the
    /// queried object's own pre-layer-6 characteristics and the early-layer view for every other
    /// object. A projected entrant is not yet on the battlefield, so it is never counted.
    fn static_condition_characteristics(
        view: Option<&EarlyLayerView>,
        queried_oid: ObjectId,
        queried_pre_layer_6: &Characteristics,
        oid: ObjectId,
    ) -> Option<Characteristics> {
        if view.is_some_and(|view| view.projected_entrant == Some(oid)) {
            None
        } else if oid == queried_oid {
            Some(queried_pre_layer_6.clone())
        } else {
            Some(view?.objects.get(&oid)?.characteristics.clone())
        }
    }

    /// One graveyard card's characteristics through layer 5 as a static reading sees them. A view
    /// holds every graveyard card when an effect in layers 3 to 5 has a condition that reads them,
    /// so evaluating that condition never starts the same layers again (CR 613.8). A projected
    /// entrant has left the graveyard by the time its own characteristics apply (CR 614.12).
    fn static_graveyard_characteristics(
        &self,
        view: Option<&EarlyLayerView>,
        oid: ObjectId,
    ) -> Option<Characteristics> {
        if view.is_some_and(|view| view.projected_entrant == Some(oid))
            || !super::card_predicates::is_zone_card_with_characteristics(self.state, oid)
        {
            return None;
        }
        match view.and_then(|view| view.objects.get(&oid)) {
            Some(object) => Some(object.characteristics.clone()),
            None => physical_card_characteristics_through_layer_5(self.state, self.registry, oid),
        }
    }

    /// Evaluate a characteristic-defining condition's quantity inside the layer pipeline
    /// (CR 613.8). Battlefield counts read the queried object's own pre-layer-6 characteristics
    /// and the early-layer view for every other object, and never count a projected entrant, so
    /// the condition cannot recurse into the characteristics being derived. Turn history, counters
    /// and life totals are independent of layers.
    fn static_condition_quantity(
        &self,
        count: &CountExpression,
        context: ConditionContext<'_>,
        view: Option<&EarlyLayerView>,
        queried_oid: ObjectId,
        queried_pre_layer_6: &Characteristics,
    ) -> Option<i64> {
        let controller = context.controller;
        match count {
            CountExpression::BattlefieldCreatures { .. } | CountExpression::Cohort { .. } => {
                let characteristics = |oid| {
                    Self::static_condition_characteristics(
                        view,
                        queried_oid,
                        queried_pre_layer_6,
                        oid,
                    )
                };
                match count {
                    CountExpression::Cohort { cohort, aggregate } => cohort_value(
                        self.state,
                        self.registry,
                        cohort,
                        *aggregate,
                        context,
                        None,
                        super::history::CohortReaders {
                            battlefield: characteristics,
                            graveyard: |oid| self.static_graveyard_characteristics(view, oid),
                        },
                    ),
                    _ => battlefield_quantity_value(
                        self.state,
                        self.registry,
                        count,
                        context,
                        characteristics,
                    ),
                }
            }
            CountExpression::CardsInHand {
                players: ConditionPlayerSet::Relative(RelativePlayerSet::Controller),
            } => self
                .state
                .players
                .iter()
                .find(|player| player.id == controller && !player.has_lost)
                .map(|player| i64::from(super::history::clamp_public_count(player.hand.len()))),
            CountExpression::PlayerLifeAggregate { players, aggregate } => {
                super::history::live_player_life_aggregate(
                    self.state, *players, *aggregate, controller,
                )
                .map(i64::from)
            }
            CountExpression::CreatureDeathsThisTurn => {
                Some(i64::from(self.state.turn_history.current.creatures_died))
            }
            CountExpression::SpellsCastThisTurn {
                players: players @ ConditionPlayerSet::Relative(_),
                filter,
                exclude_source: false,
            } => Some(i64::from(super::history::spell_cast_count(
                self.state, *players, filter, controller, None, false,
            ))),
            CountExpression::CreatureDeathsUnderControlThisTurn { players } => Some(
                super::history::creature_deaths_under_control(self.state, *players, controller),
            ),
            CountExpression::CardsDrawnThisTurn { players } => Some(
                self.state
                    .players
                    .iter()
                    .filter(|player| {
                        relative_player_set_contains(self.state, *players, controller, player.id)
                    })
                    .map(|player| {
                        i64::from(
                            self.state
                                .turn_history
                                .current
                                .player(player.id)
                                .cards_drawn,
                        )
                    })
                    .sum(),
            ),
            CountExpression::SourceCounterCount { counter } => Some(i64::from(
                self.state
                    .objects
                    .get(&context.source_object_id)
                    .filter(|object| object.zone == Zone::Battlefield)
                    .map(|object| object.counter_count(*counter))
                    .unwrap_or(0),
            )),
            CountExpression::SourceTotalCounterCount => Some(i64::from(
                self.state
                    .objects
                    .get(&context.source_object_id)
                    .filter(|object| object.zone == Zone::Battlefield)
                    .map_or(0, |object| {
                        object
                            .counters
                            .values()
                            .copied()
                            .fold(0, u32::saturating_add)
                    }),
            )),
            CountExpression::PlayersInGame { players } => Some(i64::from(
                super::history::live_player_count(self.state, *players, controller),
            )),
            CountExpression::PermanentCardsEnteredGraveyardThisTurn {
                players,
                permanent_type,
            } => Some(i64::from(super::history::permanent_history_count(
                self.state,
                self.state
                    .turn_history
                    .current
                    .permanent_cards_entered_graveyard(),
                *players,
                *permanent_type,
                controller,
            ))),
            CountExpression::PermanentsSacrificedThisTurn {
                players,
                permanent_type,
            } => Some(i64::from(super::history::permanent_history_count(
                self.state,
                &self.state.turn_history.current.permanents_sacrificed,
                *players,
                *permanent_type,
                controller,
            ))),
            CountExpression::SpellsCastLastTurn {
                players,
                aggregate,
                filter,
            } => Some(i64::from(super::history::spells_cast_last_turn_count(
                self.state, *players, filter, *aggregate, controller,
            ))),
            CountExpression::ControllerLifeAboveStartingTotal => Some(
                super::history::life_above_starting_total(self.state, controller),
            ),
            CountExpression::ControllerSpeed => {
                Some(super::speed::speed_value(self.state, controller))
            }
            CountExpression::CrimesCommittedThisTurn { players } => Some(i64::from(
                super::history::crimes_committed_count(self.state, *players, controller),
            )),
            CountExpression::DeclaredAttackers { players, filter } => Some(i64::from(
                super::history::declared_attackers_count(self.state, *players, filter, context),
            )),
            CountExpression::PermanentsEnteredThisTurn {
                controllers,
                filter,
            } => Some(i64::from(super::history::permanent_facts_count(
                self.state,
                &self.state.turn_history.current.permanents_entered,
                *controllers,
                filter,
                context,
            ))),
            CountExpression::PermanentsLeftBattlefieldThisTurn {
                controllers,
                filter,
            } => Some(i64::from(super::history::permanent_facts_count(
                self.state,
                &self.state.turn_history.current.permanents_left_battlefield,
                *controllers,
                filter,
                context,
            ))),
            CountExpression::OpponentsAttacked { window } => Some(i64::from(
                super::history::opponents_attacked_count(self.state, *window, controller),
            )),
            CountExpression::TappedForSourceKeywordThisTurn { keyword, filter } => {
                Some(i64::from(super::history::tapped_for_source_keyword_count(
                    self.state, *keyword, filter, context,
                )))
            }
            // CR 700.5: mana-cost symbols are layer-independent; a projected entrant is not yet
            // on the battlefield, so it never contributes to the devotion that admits it.
            CountExpression::Devotion { color } => Some(i64::from(devotion_value(
                self.state,
                self.registry,
                controller,
                *color,
                view.and_then(|view| view.projected_entrant),
            ))),
            CountExpression::UnlockedRoomDoorCount { controllers } => Some(i64::from(
                super::history::unlocked_room_door_count(self.state, *controllers, controller),
            )),
            CountExpression::PlayersMatching { players, predicate } => Some(i64::from(
                super::history::matching_player_count(self.state, *players, controller, |player| {
                    super::history::player_predicate_holds(
                        self.state,
                        *predicate,
                        player,
                        controller,
                        |player_id, metric| {
                            self.static_player_comparison_value(
                                player_id,
                                metric,
                                view,
                                queried_oid,
                                queried_pre_layer_6,
                            )
                        },
                    )
                }),
            )),
            CountExpression::CreaturesBlocking {
                object: ConditionObjectRef::Source,
            } => Some(super::history::creatures_blocking_count(
                self.state,
                context.source_object_id,
                context.source_zone_change,
            )),
            // A continuous characteristic has no stack-bound object to read.
            CountExpression::ObjectCharacteristic { .. }
            | CountExpression::CreaturesBlocking { .. } => None,
            CountExpression::Affine { constant, terms } => {
                let mut total = i64::from(*constant);
                for term in terms {
                    let value = self.static_condition_quantity(
                        &term.quantity,
                        context,
                        view,
                        queried_oid,
                        queried_pre_layer_6,
                    )?;
                    total = total.saturating_add(i64::from(term.coefficient).saturating_mul(value));
                }
                Some(total)
            }
            _ => self.static_scaling_count(count, context, view),
        }
    }

    /// How many battlefield permanents of one card type a player controls, as a characteristic
    /// condition sees them ([`Self::static_condition_characteristics`]).
    fn static_condition_type_count(
        &self,
        player_id: PlayerId,
        card_type: &str,
        view: Option<&EarlyLayerView>,
        queried_oid: ObjectId,
        queried_pre_layer_6: &Characteristics,
    ) -> i64 {
        let count = self
            .state
            .players
            .iter()
            .flat_map(|player| player.battlefield.iter().copied())
            .filter_map(|oid| {
                Self::static_condition_characteristics(view, queried_oid, queried_pre_layer_6, oid)
            })
            .filter(|characteristics| {
                characteristics.controller == player_id && characteristics.has_type(card_type)
            })
            .count();
        i64::from(super::history::clamp_public_count(count))
    }

    /// One in-game player's [`PlayerComparisonMetric`] value as a characteristic condition sees
    /// it. Types and control come from layers 2 and 4, which precede every layer a
    /// characteristic condition gates (CR 613.8).
    fn static_player_comparison_value(
        &self,
        player_id: PlayerId,
        metric: PlayerComparisonMetric,
        view: Option<&EarlyLayerView>,
        queried_oid: ObjectId,
        queried_pre_layer_6: &Characteristics,
    ) -> Option<i64> {
        let player = self
            .state
            .players
            .iter()
            .find(|player| player.id == player_id && !player.has_lost)?;
        let type_count = |card_type| {
            self.static_condition_type_count(
                player_id,
                card_type,
                view,
                queried_oid,
                queried_pre_layer_6,
            )
        };
        Some(match metric {
            PlayerComparisonMetric::LifeTotal => i64::from(player.life),
            PlayerComparisonMetric::HandSize => {
                i64::try_from(player.hand.len()).unwrap_or(i64::MAX)
            }
            PlayerComparisonMetric::LandCount => type_count("Land"),
            PlayerComparisonMetric::CreatureCount => type_count("Creature"),
        })
    }

    /// Luxior's exact attached-recipient quantity is intentionally separate from the generic
    /// public/static count evaluator. It reads the recipient's physical counter map only after
    /// proving the source incarnation and current attachment relation.
    fn attached_object_counter_count(
        &self,
        effect: &ContinuousEffect,
        recipient_id: ObjectId,
    ) -> Option<i64> {
        let source_id = effect.source_id?;
        if !matches!(
            &effect.affected,
            AffectedScope::AttachedTo(attached_source) if *attached_source == source_id
        ) {
            return None;
        }
        let Some(TriggerAbilityOrigin::StaticGrant {
            source_id: origin_source,
            source_zone_change,
            ..
        }) = effect.trigger_grant_origin.as_ref()
        else {
            return None;
        };
        if *origin_source != source_id
            || self
                .state
                .zone_change_generation
                .get(&source_id)
                .copied()
                .unwrap_or(0)
                != *source_zone_change
        {
            return None;
        }
        let source = self.state.objects.get(&source_id)?;
        let recipient = self.state.objects.get(&recipient_id)?;
        if source.zone != Zone::Battlefield
            || source.phase_status.is_some()
            || recipient.zone != Zone::Battlefield
            || recipient.phase_status.is_some()
            || source.attached_to != Some(AttachmentRecipient::Object(recipient_id))
        {
            return None;
        }
        Some(recipient.counters.values().fold(0_i64, |total, count| {
            total.saturating_add(i64::from(*count))
        }))
    }

    /// Snapshot through CR 613 layer 5. Conditional layer-6/7 effects may inspect controller,
    /// type, and color through this boundary without recursively asking for their own result.
    fn characteristics_through_layer_5(&self, oid: ObjectId) -> Option<Characteristics> {
        self.characteristics_through_layer_5_with_started(oid)
            .map(|(snapshot, _)| snapshot)
    }

    fn characteristics_through_layer_5_with_started(
        &self,
        oid: ObjectId,
    ) -> Option<(Characteristics, Vec<TriggerAbilityOrigin>)> {
        let mut view = self.evaluate_early_layers(oid, false)?;
        let result = view.objects.remove(&oid)?.characteristics;
        Some((result, view.started.remove(&oid).unwrap_or_default()))
    }

    fn base_characteristics_through_layer_2(&self, oid: ObjectId) -> Option<Characteristics> {
        let object = self.state.objects.get(&oid)?;
        let mut result = match self.combined_halves_outside_stack(oid) {
            Some(combined) => combined,
            None => {
                let face = self.face(oid)?;
                self.base_characteristics_from_face(
                    oid,
                    &face,
                    object.face_up_index,
                    object.base_controller,
                    // CR 708.2 / 708.4: face-down spells and permanents alike.
                    object.face_down && matches!(object.zone, Zone::Battlefield | Zone::Stack),
                )?
            }
        };
        self.apply_layer_2_control(oid, &mut result);
        Some(result)
    }

    /// CR 709.4: outside the battlefield and stack, a physical split card or Room has both halves'
    /// combined characteristics: both names, the union of types, supertypes and colors, and the
    /// summed mana value (CR 202.3d). `None` for every other object, which reads its active face.
    fn combined_halves_outside_stack(&self, oid: ObjectId) -> Option<Characteristics> {
        let object = self.state.objects.get(&oid)?;
        if !self.is_physical_card_outside_stack(object) {
            return None;
        }
        let definition = self.registry.get(&object.card_id)?;
        if !matches!(definition.layout, Layout::Split | Layout::Room) {
            return None;
        }
        let mut halves = definition.faces.iter().enumerate().map(|(index, face)| {
            self.base_characteristics_from_face(oid, face, index, object.base_controller, false)
        });
        let mut combined = halves.next()??;
        for half in halves {
            let half = half?;
            combined.mana_value = combined.mana_value.saturating_add(half.mana_value);
            merge_unique(&mut combined.names, half.names);
            merge_unique(&mut combined.types, half.types);
            merge_unique(&mut combined.supertypes, half.supertypes);
            merge_unique(&mut combined.colors, half.colors);
            merge_unique(&mut combined.keywords, half.keywords);
            merge_unique(&mut combined.protections, half.protections);
            merge_unique(&mut combined.evasions, half.evasions);
            combined.all_creature_types |= half.all_creature_types;
            combined.has_disguise |= half.has_disguise;
        }
        Some(combined)
    }

    fn base_characteristics_from_face(
        &self,
        oid: ObjectId,
        face: &CardFace,
        face_index: usize,
        controller: PlayerId,
        face_down: bool,
    ) -> Option<Characteristics> {
        let object = self.state.objects.get(&oid)?;
        let definition = self.registry.get(&object.card_id);
        let copied = object.copiable_values.as_ref();
        let mut result = Characteristics {
            // CR 202.3b/710.2: original transformed/flip cards retain front mana value.
            // A copy of a transforming back face has that face's (normally absent) mana cost.
            mana_value: if object.copiable_values.is_none()
                && object
                    .token_faces
                    .as_ref()
                    .is_some_and(|faces| faces.layout == Layout::Transform)
            {
                object
                    .token_faces
                    .as_ref()
                    .expect("checked token faces")
                    .faces[0]
                    .face
                    .mana_cost
                    .mana_value()
            } else if object.copiable_values.is_none()
                && object.token_origin.is_none()
                && definition
                    .is_some_and(|def| matches!(def.layout, Layout::Transform | Layout::Flip))
            {
                definition
                    .expect("checked definition")
                    .primary_face()
                    .mana_cost
                    .mana_value()
            } else {
                face.mana_cost.mana_value()
            },
            signed_power: None,
            signed_toughness: None,
            signed_base_power: None,
            // CR 110.2 base value set by the instruction that put the object onto the battlefield.
            // Layer 2 below applies control-changing continuous effects on top.
            controller,
            names: (!face.name.is_empty())
                .then(|| face.name.clone())
                .into_iter()
                .collect(),
            types: face.types.to_vec(),
            all_creature_types: face
                .characteristic_defining_abilities
                .iter()
                .any(|ability| {
                    matches!(
                        &ability.definition,
                        CharacteristicDefiningAbility::Changeling
                    )
                }),
            supertypes: face.supertypes.to_vec(),
            colors: if copied.is_none()
                && definition.is_some_and(|definition| definition.layout == Layout::Flip)
                && face_index > 0
            {
                definition
                    .expect("checked flip definition")
                    .primary_face()
                    .colors()
            } else {
                face.colors()
            },
            keywords: face.keywords.to_vec(),
            protections: face.protections.to_vec(),
            evasions: face.evasions.to_vec(),
            has_disguise: face.disguise_cost.is_some(),
            granted_cant_be_blocked: false,
            granted_cant_block: false,
            power: None,
            toughness: None,
        };
        // Object snapshots take precedence for tokens and scenario overrides. Multi-face
        // objects leave these unset and read the active face.
        let (base_power, base_toughness) = if copied.is_some() || object.prototyped {
            (face.power, face.toughness)
        } else {
            (
                object.power.or(face.power),
                object.toughness.or(face.toughness),
            )
        };
        result.set_base_power_toughness(base_power, base_toughness);

        self.apply_layer_1_copy(&mut result);
        self.apply_layer_1b_face_down(face_down, &mut result);
        Some(result)
    }

    // These identity stages are intentionally separate: adding the first effect in a layer must
    // fill its existing slot rather than creating another characteristics path.
    fn apply_layer_1_copy(&self, _result: &mut Characteristics) {
        // The owned snapshot was selected above as the base printed face. Keeping this named
        // stage makes the CR 613 order explicit while avoiding a second characteristics path.
    }

    /// CR 613.2b / 708.2: face-down values are applied after copy effects and before every later
    /// characteristic-changing layer. Later effects therefore modify the public 2/2 instead of
    /// exposing or replacing the underlying printed face.
    fn apply_layer_1b_face_down(&self, face_down: bool, result: &mut Characteristics) {
        if !face_down {
            return;
        }
        apply_face_down_values(result);
    }

    /// CR 613 layer 2 — control-changing continuous effects. This pass is deliberately earlier
    /// than `ordered_effects`: source-relative effects such as Mind Control may depend on the
    /// source Aura's own derived controller. Resolve that dependency recursively, then apply
    /// otherwise independent effects in stable `(timestamp, index)` order (CR 613.7–613.8).
    fn apply_layer_2_control(&self, oid: ObjectId, result: &mut Characteristics) {
        result.controller = self.layer_2_controller(oid, &mut Vec::new());
    }

    fn layer_2_controller(&self, oid: ObjectId, visiting: &mut Vec<ObjectId>) -> PlayerId {
        let Some(object) = self.state.objects.get(&oid) else {
            return 0;
        };
        let base = object.base_controller;
        if visiting.contains(&oid) {
            return base;
        }
        visiting.push(oid);
        let mut controller = base;
        let mut effects: Vec<(usize, &ContinuousEffect)> = self
            .state
            .continuous_effects
            .iter()
            .enumerate()
            .filter(|(_, effect)| {
                matches!(effect.kind, ContinuousEffectKind::Layer2Control { .. })
                    && static_source_identity_is_current(self.state, self.registry, effect)
                    && match effect.affected {
                        AffectedScope::Single(id) => id == oid,
                        AffectedScope::AttachedTo(source_id) => {
                            self.state.objects.get(&source_id).is_some_and(|source| {
                                source.zone == Zone::Battlefield
                                    && source.phase_status.is_none()
                                    && source.attached_to == Some(AttachmentRecipient::Object(oid))
                            })
                        }
                        _ => false,
                    }
            })
            .collect();
        effects.sort_by_key(|(index, effect)| (effect.timestamp, *index));
        for (_, effect) in effects {
            if let ContinuousEffectKind::Layer2Control {
                controller: reference,
            } = effect.kind
            {
                controller = match reference {
                    ControllerReference::Fixed(player) => player,
                    ControllerReference::SourceController => effect
                        .source_id
                        .and_then(|source| {
                            self.state
                                .objects
                                .get(&source)
                                .filter(|object| {
                                    object.zone == Zone::Battlefield
                                        && object.phase_status.is_none()
                                })
                                .map(|_| self.layer_2_controller(source, visiting))
                        })
                        .unwrap_or(controller),
                };
            }
        }
        visiting.pop();
        controller
    }

    /// Whether a one-layer static keyword grant still has its generating ability. Only removal
    /// candidates are examined, from a through-layer-5 snapshot, avoiding a recursive layer-6
    /// query. CR 613.8 makes this grant depend on removal of the source's generating ability.
    fn static_keyword_grant_source_is_active(&self, effect: &ContinuousEffect) -> bool {
        let ContinuousEffectKind::Layer6AddKeywordFromStatic {
            keyword,
            source_zone_change,
        } = effect.kind
        else {
            return true;
        };
        let Some(source) = effect.source_id else {
            return false;
        };
        let Some(object) = self.state.objects.get(&source) else {
            return false;
        };
        if effect.duration == EffectDuration::WhileSourceInGraveyard {
            return self.graveyard_keyword_grant_source_is_active(effect, source, keyword);
        }
        if object.zone != Zone::Battlefield
            || object.face_down
            || self
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0)
                != source_zone_change
            || !printed_rules_text_is_present(self.state, self.registry, source)
        {
            return false;
        }
        let AffectedScope::PermanentsMatching { filter, .. } = &effect.affected else {
            return false;
        };
        let class_level = self.state.class_level(source);
        let still_grants = self.face(source).is_some_and(|face| {
            face.static_abilities
                .iter()
                .chain(
                    face.class_level_bars
                        .iter()
                        .filter(|bar| class_level >= bar.level)
                        .flat_map(|bar| &bar.static_abilities),
                )
                .any(|ability| {
                    matches!(&ability.definition, StaticAbilityDef::GrantKeywordToPermanents {
                            filter: current_filter, keyword: current_keyword,
                        } if current_keyword == &keyword && current_filter == filter.as_ref())
                })
        });
        if !still_grants {
            return false;
        }
        !self.source_has_active_ability_removal(source)
    }

    fn graveyard_keyword_grant_source_is_active(
        &self,
        effect: &ContinuousEffect,
        source: ObjectId,
        keyword: Keyword,
    ) -> bool {
        let Some(TriggerAbilityOrigin::StaticGrant {
            source_id,
            source_zone_change,
            definition,
        }) = &effect.trigger_grant_origin
        else {
            return false;
        };
        if *source_id != source
            || !matches!(effect.kind, ContinuousEffectKind::Layer6AddKeywordFromStatic {
                source_zone_change: generation, ..
            } if generation == *source_zone_change)
            || !static_source_identity_is_current(self.state, self.registry, effect)
        {
            return false;
        }
        let Some(face) = self.face(source) else {
            return false;
        };
        let Some(ability) = face
            .static_abilities
            .iter()
            .find(|ability| definition.ability_path == [ability.ability_id.clone()])
        else {
            return false;
        };
        let expected_definition = super::triggers::ability_definition_from(
            self.state,
            self.registry,
            source,
            self.state.objects[&source].face_up_index,
            vec![ability.ability_id.clone()],
        );
        if *definition != expected_definition {
            return false;
        }
        let StaticAbilityDef::GraveyardAnthemKeyword {
            required_land_type,
            keyword: current_keyword,
        } = ability.definition
        else {
            return false;
        };
        let owner = self.state.objects[&source].owner;
        let expected_filter = ObjectFilter {
            kind: TargetKind::Creature,
            controller: TargetController::You,
            ..ObjectFilter::default()
        };
        if current_keyword != keyword
            || !matches!(&effect.affected, AffectedScope::PermanentsMatching {
                reference_player, filter, exclude: None,
            } if *reference_player == owner && filter.as_ref() == &expected_filter)
        {
            return false;
        }
        self.state.objects.iter().any(|(&id, object)| {
            object.zone == Zone::Battlefield
                && self
                    .characteristics_through_layer_5(id)
                    .is_some_and(|land| {
                        land.controller == owner
                            && land.has_type("Land")
                            && land.has_type(required_land_type.as_str())
                    })
        })
    }

    fn source_has_active_ability_removal(&self, source: ObjectId) -> bool {
        let Some(snapshot) = self.characteristics_through_layer_5(source) else {
            return false;
        };
        self.state.continuous_effects.iter().any(|removal| {
            matches!(removal.kind, ContinuousEffectKind::Layer6RemoveAllAbilities)
                && (removal.duration != EffectDuration::WhileSourceOnBattlefield
                    || removal.source_id.is_some_and(|id| {
                        self.state
                            .objects
                            .get(&id)
                            .is_some_and(|candidate| candidate.zone == Zone::Battlefield)
                        }))
                && static_source_identity_is_current(self.state, self.registry, removal)
                // Raw scope avoids asking whether another source-removal query suppresses
                // this candidate. Authored static removal producers start before layer six;
                // removal-only dependency ordering is a separate, unsupported boundary.
                && effect_scope_affects(self.state, self.registry, removal, source, &snapshot)
                && self.characteristic_effect_condition_holds(removal, source, &snapshot)
        })
    }

    /// Active layer-6 effects in CR 613.7 timestamp order. The original vector index makes equal
    /// timestamps deterministic. Their affected scope is evaluated from the layer-5 snapshot, so
    /// the registry rejects layer-6 scopes that read keywords (`StaticReadConsumer::LayeredEffectScope`).
    fn ordered_layer_6_effects<'a>(
        &'a self,
        oid: ObjectId,
        pre_layer_6: &Characteristics,
    ) -> Vec<&'a ContinuousEffect> {
        let mut effects: Vec<(usize, &ContinuousEffect)> = self
            .state
            .continuous_effects
            .iter()
            .enumerate()
            .filter(|(_, effect)| {
                matches!(
                    effect.kind,
                    ContinuousEffectKind::Layer6RemoveAllAbilities
                        | ContinuousEffectKind::Layer6RemoveKeyword(_)
                        | ContinuousEffectKind::Layer6AddKeyword(_)
                        | ContinuousEffectKind::Layer6AddCantBeBlocked
                        | ContinuousEffectKind::Layer6AddKeywordFromStatic { .. }
                        | ContinuousEffectKind::Layer6AddProtection(_)
                )
            })
            .filter(|(_, effect)| {
                effect_affects(self.state, self.registry, effect, oid, pre_layer_6)
            })
            .filter(|(_, effect)| {
                self.characteristic_effect_condition_holds(effect, oid, pre_layer_6)
            })
            .collect();
        effects.sort_by_key(|(index, effect)| (effect.timestamp, *index));
        effects.into_iter().map(|(_, effect)| effect).collect()
    }

    /// Active layer-7 P/T effects in CR 613.7 timestamp order. Their affected scopes read the
    /// post-layer-6 snapshot, while existing conditional-effect predicates retain their
    /// established pre-layer-6 evaluation.
    fn ordered_layer_7_effects<'a>(
        &'a self,
        oid: ObjectId,
        post_layer_6: &Characteristics,
        pre_layer_6: &Characteristics,
        early_view: Option<&EarlyLayerView>,
    ) -> Vec<&'a ContinuousEffect> {
        let mut effects: Vec<(usize, &ContinuousEffect)> = self
            .state
            .continuous_effects
            .iter()
            .enumerate()
            .filter(|(_, effect)| {
                matches!(
                    effect.kind,
                    ContinuousEffectKind::Layer7bSetPt { .. }
                        | ContinuousEffectKind::DuplicantImprintBasePowerToughness { .. }
                        | ContinuousEffectKind::Layer7bSetPower { .. }
                        | ContinuousEffectKind::Layer7bSetToughness { .. }
                        | ContinuousEffectKind::PtModify { .. }
                        | ContinuousEffectKind::PtModifyByCount { .. }
                )
            })
            .filter(|(_, effect)| {
                effect_affects_with_view(
                    self.state,
                    self.registry,
                    effect,
                    oid,
                    post_layer_6,
                    early_view,
                )
            })
            .filter(|(_, effect)| {
                self.characteristic_effect_condition_holds_in_early_view(
                    effect,
                    oid,
                    pre_layer_6,
                    early_view,
                )
            })
            .collect();
        effects.sort_by_key(|(index, effect)| (effect.timestamp, *index));
        effects.into_iter().map(|(_, effect)| effect).collect()
    }

    fn characteristic_effect_condition_holds(
        &self,
        effect: &ContinuousEffect,
        queried_oid: ObjectId,
        queried_pre_layer_6: &Characteristics,
    ) -> bool {
        self.characteristic_effect_condition_holds_in_early_view(
            effect,
            queried_oid,
            queried_pre_layer_6,
            None,
        )
    }

    fn characteristic_effect_condition_holds_in_early_view(
        &self,
        effect: &ContinuousEffect,
        queried_oid: ObjectId,
        queried_pre_layer_6: &Characteristics,
        early_view: Option<&EarlyLayerView>,
    ) -> bool {
        if static_component_started_for_in_early_view(
            self.state,
            self.registry,
            effect,
            queried_oid,
            early_view,
        ) {
            return true;
        }
        let Some(condition) = effect.condition.as_ref() else {
            return true;
        };
        let Some(source_oid) = effect.source_id else {
            return false;
        };
        let controller = self.layer_2_controller(source_oid, &mut Vec::new());
        if let Some(view) = early_view {
            self.characteristic_condition_holds_in_view(
                condition,
                source_oid,
                controller,
                queried_oid,
                queried_pre_layer_6,
                Some(view),
            )
        } else {
            self.characteristic_condition_holds(
                condition,
                source_oid,
                controller,
                queried_oid,
                queried_pre_layer_6,
            )
        }
    }

    fn characteristic_condition_holds(
        &self,
        condition: &GameCondition,
        source_oid: ObjectId,
        controller: PlayerId,
        queried_oid: ObjectId,
        queried_pre_layer_6: &Characteristics,
    ) -> bool {
        let view = self.evaluate_early_layers(queried_oid, true);
        self.characteristic_condition_holds_in_view(
            condition,
            source_oid,
            controller,
            queried_oid,
            queried_pre_layer_6,
            view.as_ref(),
        )
    }

    fn characteristic_condition_holds_in_view(
        &self,
        condition: &GameCondition,
        source_oid: ObjectId,
        controller: PlayerId,
        queried_oid: ObjectId,
        queried_pre_layer_6: &Characteristics,
        view: Option<&EarlyLayerView>,
    ) -> bool {
        match condition {
            GameCondition::CaseSolved { solved } => {
                self.state.is_case_solved(source_oid) == *solved
            }
            GameCondition::ControllerLibraryEmpty => {
                super::draw::controller_library_empty(self.state, controller)
            }
            // Registry validation rejects this predicate in continuous characteristic conditions
            // until its CR 613 dependency evaluation is implemented.
            GameCondition::ControlsCreatureTiedForGreatestPower => false,
            GameCondition::AllOf(branches) => branches.iter().all(|branch| {
                self.characteristic_condition_holds_in_view(
                    branch,
                    source_oid,
                    controller,
                    queried_oid,
                    queried_pre_layer_6,
                    view,
                )
            }),
            GameCondition::AnyOf(branches) => branches.iter().any(|branch| {
                self.characteristic_condition_holds_in_view(
                    branch,
                    source_oid,
                    controller,
                    queried_oid,
                    queried_pre_layer_6,
                    view,
                )
            }),
            GameCondition::ForPlayers {
                players,
                quantifier,
                predicate,
            } => super::history::for_players_holds(
                self.state,
                *players,
                *quantifier,
                controller,
                None,
                None,
                |player| {
                    super::history::player_predicate_holds(
                        self.state,
                        *predicate,
                        player,
                        controller,
                        |player_id, metric| {
                            self.static_player_comparison_value(
                                player_id,
                                metric,
                                view,
                                queried_oid,
                                queried_pre_layer_6,
                            )
                        },
                    )
                },
            ),
            // Cast snapshots are internal to resolving spells, never continuous characteristics.
            GameCondition::CastSnapshot { .. }
            | GameCondition::SelfWasCast
            | GameCondition::AbilityResolvedThisTurn { .. }
            | GameCondition::SelfCastCostPaid(_)
            | GameCondition::CastOrigin { .. }
            | GameCondition::TriggeringSpellManaSpent { .. }
            | GameCondition::TriggeringSpellMatches { .. }
            | GameCondition::TriggerObjectWasNotPutWithThisAbility
            | GameCondition::TriggerObjectWasCastByController
            | GameCondition::ObjectMatches { .. }
            | GameCondition::ObjectControlledBy { .. } => false,
            GameCondition::Void => self.state.turn_history.current.void_holds(),
            GameCondition::Freerunning => {
                self.state
                    .turn_history
                    .current
                    .player(controller)
                    .freerunning
            }
            GameCondition::ControllerHasNotActivatedPlaneswalkerLoyaltyThisTurn => {
                !self
                    .state
                    .turn_history
                    .current
                    .player(controller)
                    .activated_planeswalker_loyalty
            }
            GameCondition::CurrentPhase { phase } => self.state.current_phase_matches(*phase),
            GameCondition::ActivePlayer { players } => relative_player_set_contains(
                self.state,
                *players,
                controller,
                self.state.active_player_id(),
            ),
            GameCondition::ObjectWasDealtDamageThisTurn { .. }
            | GameCondition::ObjectAttackedOrBlockedThisCombat { .. } => false,
            GameCondition::ObjectTapped { object, tapped } => {
                if !matches!(object, ConditionObjectRef::Source) {
                    return false;
                }
                self.state
                    .objects
                    .get(&source_oid)
                    .filter(|candidate| candidate.zone == Zone::Battlefield)
                    .map(|candidate| candidate.tapped)
                    == Some(*tapped)
            }
            // CR 506.4 / 611.3a: combat status is not a characteristic, so it is read live
            // without dependency ordering. Registry admission binds only the source here.
            GameCondition::ObjectInCombat { object, role } => {
                matches!(object, ConditionObjectRef::Source)
                    && self
                        .state
                        .objects
                        .get(&source_oid)
                        .is_some_and(|candidate| candidate.zone == Zone::Battlefield)
                    && super::combat::has_combat_role(self.state, source_oid, *role)
            }
            GameCondition::ObservedObjectNameIsUnique => false,
            GameCondition::Quantity { count, .. } => {
                let context = ConditionContext {
                    controller,
                    source_object_id: source_oid,
                    source_zone_change: self
                        .state
                        .zone_change_generation
                        .get(&source_oid)
                        .copied()
                        .unwrap_or(0),
                    resolving_spell_id: None,
                    stack_item: None,
                    previous_effect_result: None,
                };
                // Registry admission restricts characteristic conditions to counts this
                // pre-layer-6 evaluator defines; an undefined count fails closed.
                self.static_condition_quantity(
                    count,
                    context,
                    view,
                    queried_oid,
                    queried_pre_layer_6,
                )
                .is_some_and(|value| condition.matches_quantity(value))
            }
        }
    }
}

/// Apply the CR 708.2 battlefield characteristics to a snapshot. Battlefield-entry replacement
/// effects use this helper while the physical object is still in its source zone but has already
/// been designated to enter face down.
pub(super) fn apply_face_down_values(result: &mut Characteristics) {
    result.mana_value = 0;
    result.names.clear();
    result.types = vec!["Creature".to_string()];
    result.all_creature_types = false;
    result.supertypes.clear();
    result.colors.clear();
    result.keywords.clear();
    result.protections.clear();
    result.evasions.clear();
    result.has_disguise = false;
    result.granted_cant_be_blocked = false;
    result.granted_cant_block = false;
    result.set_base_power_toughness(Some(2), Some(2));
}

/// Availability of printed/copied static hooks using the same pure removal predicate as static
/// keyword grants. This does not resolve removal-only dependency cycles.
pub(super) fn printed_static_source_is_available(
    state: &GameState,
    registry: &'static CardRegistry,
    source: ObjectId,
) -> bool {
    super::read_memo::count_evaluation();
    state.objects.get(&source).is_some_and(|object| {
        object.zone == Zone::Battlefield
            && object.phase_status.is_none()
            && !object.face_down
            && printed_rules_text_is_present(state, registry, source)
            && effective_face_from(state, registry, source).is_some()
            && !(CharacteristicsEvaluator::new(state, registry))
                .source_has_active_ability_removal(source)
    })
}

impl super::GameEngine {
    /// Whether a layer-6 effect currently removes `object_id`'s abilities, face up or face down.
    pub(super) fn object_has_lost_abilities(&self, object_id: ObjectId) -> bool {
        CharacteristicsEvaluator::new(&self.state, self.registry)
            .source_has_active_ability_removal(object_id)
    }
}

/// Layer-4 basic-land setting removes printed/copied rules text, independently of layer-6
/// removal. Consumers must preserve independently granted abilities and started effect groups.
pub(super) fn printed_rules_text_is_present(
    state: &GameState,
    registry: &'static CardRegistry,
    source: ObjectId,
) -> bool {
    (CharacteristicsEvaluator::new(state, registry))
        .evaluate_early_layers(source, false)
        .and_then(|view| {
            view.objects
                .get(&source)
                .map(|object| object.printed_rules_text_present)
        })
        .unwrap_or(false)
}

/// Whether an effect applies, evaluated from the relevant characteristic snapshot and direct
/// combat state. Characteristic predicates only depend on controller, types, and colors, avoiding
/// recursive full-characteristic queries. Dependency ordering becomes necessary once scopes can
/// depend on values changed in their layer.
pub(super) fn effect_affects(
    state: &GameState,
    registry: &'static CardRegistry,
    effect: &ContinuousEffect,
    oid: ObjectId,
    characteristics: &Characteristics,
) -> bool {
    effect_affects_with_view(state, registry, effect, oid, characteristics, None)
}

fn effect_affects_with_view(
    state: &GameState,
    registry: &'static CardRegistry,
    effect: &ContinuousEffect,
    oid: ObjectId,
    characteristics: &Characteristics,
    early_view: Option<&EarlyLayerView>,
) -> bool {
    if !static_source_identity_is_current(state, registry, effect) {
        return false;
    }
    if let EffectDuration::WhileSourceControlledBy {
        source_object_id,
        source_zone_change_generation,
        ..
    } = &effect.duration
    {
        let source_is_current = state
            .objects
            .get(source_object_id)
            .is_some_and(|source| source.zone == Zone::Battlefield)
            && state
                .zone_change_generation
                .get(source_object_id)
                .copied()
                .unwrap_or(0)
                == *source_zone_change_generation;
        if !source_is_current {
            return false;
        }
    }
    if !matches!(
        effect.affected,
        AffectedScope::Single(_) | AffectedScope::CardsSpellsAndPermanents
    ) && !state
        .objects
        .get(&oid)
        .is_some_and(|object| object.zone == Zone::Battlefield)
    {
        return false;
    }
    if matches!(effect.affected, AffectedScope::CardsSpellsAndPermanents) {
        // A spell or proposed face is evaluated outside the shared early world view. Ask whether
        // this exact source ability began in layer five, rather than inheriting the separate
        // artifact ability's layer-four start or ignoring a layer-four removal of its text.
        if !global_color_source_started(state, registry, effect) {
            return false;
        }
    }
    // Resolved removal is independent of subsequent source ability loss for every duration.
    let resolved_removal = matches!(effect.kind, ContinuousEffectKind::Layer6RemoveAllAbilities)
        && component_group(state, registry, effect).is_none();
    let recipient_started =
        static_component_started_for_in_early_view(state, registry, effect, oid, early_view);
    let independent_at_this_layer = is_earlier_characteristic_component(&effect.kind)
        || resolved_removal
        || matches!(
            effect.kind,
            ContinuousEffectKind::Layer6AddKeywordFromStatic { .. }
        )
        || recipient_started;
    if !independent_at_this_layer
        && component_group(state, registry, effect).is_some()
        && effect
            .source_id
            .is_some_and(|source| !printed_rules_text_is_present(state, registry, source))
    {
        return false;
    }
    if effect.duration == EffectDuration::WhileSourceOnBattlefield
        && !independent_at_this_layer
        && effect.source_id.is_some_and(|source_id| {
            if component_group(state, registry, effect).is_some()
                && !matches!(effect.kind, ContinuousEffectKind::Layer6RemoveAllAbilities)
            {
                // A refreshed unstarted component still depends on its generating ability.
                // Removal components keep their existing same-layer boundary; this does not
                // add an algorithm for removal-only static dependency cycles.
                (CharacteristicsEvaluator::new(state, registry))
                    .source_has_active_ability_removal(source_id)
            } else {
                latest_remove_all_abilities_timestamp(state, source_id)
                    .is_some_and(|removed_at| effect.timestamp <= removed_at)
            }
        })
    {
        return false;
    }
    if !(CharacteristicsEvaluator::new(state, registry))
        .static_keyword_grant_source_is_active(effect)
    {
        return false;
    }
    // CR 613.6: once this grouped static effect starts applying to an object in layer 4, its
    // later-layer components affect that same object during this characteristics evaluation even
    // if its own layer-4 type addition makes the dynamic scope filter fail. A new evaluation
    // rebuilds the early view, so game-state changes immediately recalculate membership.
    if recipient_started {
        return true;
    }
    effect_scope_affects(state, registry, effect, oid, characteristics)
}

fn global_color_source_started(
    state: &GameState,
    registry: &'static CardRegistry,
    effect: &ContinuousEffect,
) -> bool {
    if !static_source_identity_is_current(state, registry, effect) {
        return false;
    }
    let Some(origin) = component_group(state, registry, effect) else {
        return false;
    };
    let Some(source) = effect.source_id else {
        return false;
    };
    (CharacteristicsEvaluator::new(state, registry))
        .evaluate_early_layers(source, true)
        .is_some_and(|view| {
            view.started
                .get(&source)
                .is_some_and(|started| started.contains(&origin))
        })
}

fn effect_scope_affects(
    state: &GameState,
    registry: &'static CardRegistry,
    effect: &ContinuousEffect,
    oid: ObjectId,
    characteristics: &Characteristics,
) -> bool {
    effect_scope_affects_with_reference(state, registry, effect, oid, characteristics, None)
}

fn effect_scope_affects_with_reference(
    state: &GameState,
    registry: &'static CardRegistry,
    effect: &ContinuousEffect,
    oid: ObjectId,
    characteristics: &Characteristics,
    reference_override: Option<PlayerId>,
) -> bool {
    match &effect.affected {
        AffectedScope::Single(id) => *id == oid,
        AffectedScope::AllCreatures => characteristics.is_creature(),
        AffectedScope::CardsSpellsAndPermanents => {
            state
                .objects
                .get(&oid)
                .is_some_and(|object| object.zone == Zone::Battlefield || state.is_card_object(oid))
                || state
                    .stack
                    .iter()
                    .any(|item| item.id == oid && item.ability_text.is_none())
        }
        AffectedScope::AttachedTo(source_oid) => {
            state.objects.get(source_oid).is_some_and(|attachment| {
                attachment.zone == Zone::Battlefield
                    && attachment.attached_to == Some(AttachmentRecipient::Object(oid))
            })
        }
        AffectedScope::CreaturesMatching {
            reference_player,
            filter,
            exclude,
        } => {
            let current_reference = if filter.controller.is_some()
                && effect.duration == EffectDuration::WhileSourceOnBattlefield
            {
                reference_override
                    .or_else(|| {
                        effect.source_id.map(|source| {
                            CharacteristicsEvaluator::new(state, registry)
                                .layer_2_controller(source, &mut Vec::new())
                        })
                    })
                    .unwrap_or(*reference_player)
            } else {
                *reference_player
            };
            creature_matches_scope(
                state,
                registry,
                filter,
                current_reference,
                *exclude,
                oid,
                characteristics,
            )
        }
        AffectedScope::PermanentsSpellsAndOwnedCards {
            reference_player,
            filter,
        } => permanent_matches_target_scope(
            state,
            registry,
            filter,
            reference_override.unwrap_or(*reference_player),
            None,
            oid,
            characteristics,
        ),
        AffectedScope::PermanentsMatching {
            reference_player,
            filter,
            exclude,
        } => {
            let current_reference = if effect.duration == EffectDuration::WhileSourceOnBattlefield {
                reference_override
                    .or_else(|| {
                        effect.source_id.map(|source| {
                            CharacteristicsEvaluator::new(state, registry)
                                .layer_2_controller(source, &mut Vec::new())
                        })
                    })
                    .unwrap_or(*reference_player)
            } else {
                *reference_player
            };
            permanent_matches_target_scope(
                state,
                registry,
                filter,
                current_reference,
                *exclude,
                oid,
                characteristics,
            )
        }
        AffectedScope::Player(_) => false,
    }
}

fn static_source_identity_is_current(
    state: &GameState,
    registry: &'static CardRegistry,
    effect: &ContinuousEffect,
) -> bool {
    let Some(TriggerAbilityOrigin::StaticGrant {
        source_id,
        source_zone_change,
        ..
    }) = &effect.trigger_grant_origin
    else {
        return true;
    };
    state.objects.get(source_id).is_some_and(|source| {
        source.zone
            == if effect.duration == EffectDuration::WhileSourceInGraveyard
                && matches!(
                    effect.kind,
                    ContinuousEffectKind::Layer6AddKeywordFromStatic { .. }
                )
            {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
            && !source.face_down
            && source.phase_status.is_none()
            && state
                .zone_change_generation
                .get(source_id)
                .copied()
                .unwrap_or(0)
                == *source_zone_change
    }) && component_group(state, registry, effect).is_some()
}

fn is_earlier_characteristic_component(kind: &ContinuousEffectKind) -> bool {
    matches!(
        kind,
        ContinuousEffectKind::Layer3SetName(_)
            | ContinuousEffectKind::Layer4AddTypes(_)
            | ContinuousEffectKind::Layer4RemoveCreature
            | ContinuousEffectKind::Layer4RemovePlaneswalker
            | ContinuousEffectKind::Layer4SetTypeLine(_)
            | ContinuousEffectKind::Layer4SetBasicLandType(_)
            | ContinuousEffectKind::Layer4SetCreatureTypes(_)
            | ContinuousEffectKind::DuplicantImprintCreatureTypes { .. }
            | ContinuousEffectKind::Layer5SetColors(_)
    )
}

fn is_characteristic_component(kind: &ContinuousEffectKind) -> bool {
    is_earlier_characteristic_component(kind)
        || matches!(
            kind,
            ContinuousEffectKind::Layer6RemoveAllAbilities
                | ContinuousEffectKind::Layer6RemoveKeyword(_)
                | ContinuousEffectKind::Layer6AddKeyword(_)
                | ContinuousEffectKind::Layer6AddCantBeBlocked
                | ContinuousEffectKind::Layer6AddProtection(_)
                | ContinuousEffectKind::GrantActivatedAbility(_)
                | ContinuousEffectKind::GrantActivatedAbilitiesOfGraveyardCards { .. }
                | ContinuousEffectKind::GrantTriggeredAbility(_)
                | ContinuousEffectKind::DuplicantImprintBasePowerToughness { .. }
                | ContinuousEffectKind::Layer7bSetPt { .. }
                | ContinuousEffectKind::Layer7bSetPower { .. }
                | ContinuousEffectKind::Layer7bSetToughness { .. }
                | ContinuousEffectKind::PtModify { .. }
                | ContinuousEffectKind::PtModifyByCount { .. }
        )
}

/// The CR 607.2a link between an ability printed on `source_id` as it exists now, by copy or by
/// nature, and the cards that ability exiles.
pub(super) fn printed_exile_link_key(
    state: &GameState,
    registry: &'static CardRegistry,
    source_id: ObjectId,
    producer_ability_id: &tricerules_card_model::AbilityId,
    linked_exile_id: &tricerules_card_model::AbilityLinkId,
) -> Option<LinkedExileKey> {
    let object = state.objects.get(&source_id)?;
    let (card_id, face_index) = object
        .copiable_values
        .as_ref()
        .or(object.token_origin.as_ref())
        .map(|values| (values.source_card_id.as_str(), values.source_face_index))
        .unwrap_or((object.card_id.as_str(), object.face_up_index));
    let face = registry.get(card_id)?.faces.get(face_index)?;
    let occurrence = if object.copiable_values.is_some() {
        LinkedExileOccurrence::AcquiredCopy(
            object
                .active_copy_occurrence
                .unwrap_or(object.copy_revision),
        )
    } else {
        LinkedExileOccurrence::NativeOrTokenBase
    };
    Some(LinkedExileKey {
        source_object_id: source_id,
        source_zone_change: state
            .zone_change_generation
            .get(&source_id)
            .copied()
            .unwrap_or(0),
        producer: AbilityDefinitionId {
            card_id: card_id.to_string(),
            face_id: face.face_id.clone(),
            ability_path: vec![producer_ability_id.clone()],
        },
        ability_link_id: linked_exile_id.clone(),
        occurrence,
    })
}

/// Validate raw source identity and normalize a nested grant to its containing static ability.
/// An unrelated ability on the same permanent remains a separate logical effect.
fn component_group(
    state: &GameState,
    registry: &'static CardRegistry,
    effect: &ContinuousEffect,
) -> Option<TriggerAbilityOrigin> {
    let origin = effect.trigger_grant_origin.as_ref()?;
    let TriggerAbilityOrigin::StaticGrant { source_id, .. } = origin else {
        return None;
    };
    if effect.source_id != Some(*source_id)
        || !matches!(
            effect.duration,
            EffectDuration::WhileSourceOnBattlefield | EffectDuration::WhileSourceInGraveyard
        )
    {
        return None;
    }
    normalized_static_origin(state, registry, origin)
}

pub(super) fn normalized_static_origin(
    state: &GameState,
    registry: &'static CardRegistry,
    origin: &TriggerAbilityOrigin,
) -> Option<TriggerAbilityOrigin> {
    let TriggerAbilityOrigin::StaticGrant {
        source_id,
        source_zone_change,
        definition,
    } = origin
    else {
        return None;
    };
    let object = state.objects.get(source_id)?;
    if state
        .zone_change_generation
        .get(source_id)
        .copied()
        .unwrap_or(0)
        != *source_zone_change
    {
        return None;
    }
    let card_id = object
        .copiable_values
        .as_ref()
        .or(object.token_origin.as_ref())
        .filter(|values| !values.source_card_id.is_empty())
        .map(|values| values.source_card_id.as_str())
        .unwrap_or(&object.card_id);
    let room_faces = object
        .copiable_values
        .as_ref()
        .or(object.token_origin.as_ref())
        .map(|values| values.room_faces.as_deref())
        .unwrap_or_else(|| {
            registry
                .get(&object.card_id)
                .and_then(|card| (card.layout == Layout::Room).then_some(card.faces.as_slice()))
        });
    let face = if object.zone == Zone::Battlefield {
        if let Some(faces) = room_faces {
            let door = faces
                .iter()
                .position(|face| face.face_id == definition.face_id)?;
            if !state
                .room_states
                .get(source_id)
                .copied()
                .unwrap_or_default()
                .unlocked_indices()
                .any(|index| index == door)
            {
                return None;
            }
            Cow::Borrowed(&faces[door])
        } else {
            effective_face_from(state, registry, *source_id)?
        }
    } else {
        effective_face_from(state, registry, *source_id)?
    };
    if card_id != definition.card_id || face.face_id != definition.face_id {
        return None;
    }
    let outer = definition.ability_path.first()?;
    let class_bar_ability = face.class_level_bars.iter().find_map(|bar| {
        bar.static_abilities
            .iter()
            .find(|ability| &ability.ability_id == outer)
            .map(|ability| (bar.level, ability))
    });
    let ability = if let Some((level, ability)) = class_bar_ability {
        if object.zone != Zone::Battlefield || state.class_level(*source_id) < level {
            return None;
        }
        ability
    } else {
        face.static_abilities
            .iter()
            .find(|ability| &ability.ability_id == outer)?
    };
    let mut outer_definition = definition.clone();
    outer_definition.ability_path = vec![ability.ability_id.clone()];
    Some(TriggerAbilityOrigin::StaticGrant {
        source_id: *source_id,
        source_zone_change: *source_zone_change,
        definition: outer_definition,
    })
}

/// Pure, recipient-specific CR 613.6 start lookup. Earlier passes never ask about layer-six
/// suppression, so recomputing this boundary cannot recurse through a later-layer component.
pub(super) fn static_component_started_for(
    state: &GameState,
    registry: &'static CardRegistry,
    effect: &ContinuousEffect,
    oid: ObjectId,
) -> bool {
    static_component_started_for_in_early_view(state, registry, effect, oid, None)
}

fn static_component_started_for_in_early_view(
    state: &GameState,
    registry: &'static CardRegistry,
    effect: &ContinuousEffect,
    oid: ObjectId,
    early_view: Option<&EarlyLayerView>,
) -> bool {
    if !is_characteristic_component(&effect.kind)
        || is_earlier_characteristic_component(&effect.kind)
    {
        return false;
    }
    let Some(origin) = component_group(state, registry, effect) else {
        return false;
    };
    early_view.map_or_else(
        || {
            (CharacteristicsEvaluator::new(state, registry))
                .characteristics_through_layer_5_with_started(oid)
                .is_some_and(|(_, started)| started.contains(&origin))
        },
        |view| {
            view.started
                .get(&oid)
                .is_some_and(|started| started.contains(&origin))
        },
    )
}

/// Latest remove-all-abilities timestamp for the scopes currently capable of creating that
/// effect. Kept side-effect-free so ability enumeration and source-effect suppression consume the
/// same layer-6 decision without recursively evaluating the full characteristics pipeline.
pub(super) fn latest_remove_all_abilities_timestamp(
    state: &GameState,
    oid: ObjectId,
) -> Option<u64> {
    state
        .continuous_effects
        .iter()
        .filter(|effect| matches!(effect.kind, ContinuousEffectKind::Layer6RemoveAllAbilities))
        .filter(|effect| match effect.affected {
            AffectedScope::Single(affected) => affected == oid,
            AffectedScope::AttachedTo(source_id) => {
                state.objects.get(&source_id).is_some_and(|source| {
                    source.zone == Zone::Battlefield
                        && source.attached_to == Some(AttachmentRecipient::Object(oid))
                })
            }
            _ => false,
        })
        .map(|effect| effect.timestamp)
        .max()
}

pub(super) fn latest_active_ability_removal(
    state: &GameState,
    registry: &'static CardRegistry,
    oid: ObjectId,
) -> Option<(u64, usize)> {
    if !state
        .continuous_effects
        .iter()
        .any(|effect| matches!(effect.kind, ContinuousEffectKind::Layer6RemoveAllAbilities))
    {
        return None;
    }
    let evaluator = CharacteristicsEvaluator::new(state, registry);
    let snapshot = evaluator.characteristics_through_layer_5(oid)?;
    state
        .continuous_effects
        .iter()
        .enumerate()
        .filter(|(_, effect)| matches!(effect.kind, ContinuousEffectKind::Layer6RemoveAllAbilities))
        .filter(|(_, effect)| match (&effect.duration, effect.source_id) {
            (EffectDuration::WhileSourceOnBattlefield, Some(source)) => state
                .objects
                .get(&source)
                .is_some_and(|object| object.zone == Zone::Battlefield),
            (EffectDuration::WhileSourceInGraveyard, Some(source)) => state
                .objects
                .get(&source)
                .is_some_and(|object| object.zone == Zone::Graveyard),
            _ => true,
        })
        .filter(|(_, effect)| {
            effect_affects(state, registry, effect, oid, &snapshot)
                && evaluator.characteristic_effect_condition_holds(effect, oid, &snapshot)
        })
        .map(|(index, effect)| (effect.timestamp, index))
        .max()
}

const LAND_SUBTYPES: &[&str] = &[
    "Cave",
    "Desert",
    "Forest",
    "Gate",
    "Island",
    "Lair",
    "Locus",
    "Mine",
    "Mountain",
    "Plains",
    "Planet",
    "Power-Plant",
    "Sphere",
    "Swamp",
    "Tower",
    "Town",
    "Urza's",
];

pub(super) fn is_land_subtype(value: &str) -> bool {
    LAND_SUBTYPES.contains(&value)
}

pub(super) fn apply_basic_land_type(result: &mut Characteristics, land_type: BasicLandType) {
    result.types.retain(|value| !is_land_subtype(value));
    result.types.push(land_type.as_str().to_string());
}

/// The last active CR 305.7 setting operation for this object. Equal timestamps use insertion
/// order, matching the layer-4 characteristics pass.
pub(super) fn basic_land_type_setting(
    state: &GameState,
    oid: ObjectId,
) -> Option<(u64, usize, BasicLandType)> {
    state
        .continuous_effects
        .iter()
        .enumerate()
        .filter_map(|(index, effect)| {
            let ContinuousEffectKind::Layer4SetBasicLandType(land_type) = effect.kind else {
                return None;
            };
            matches!(effect.affected, AffectedScope::Single(affected) if affected == oid)
                .then_some((effect.timestamp, index, land_type))
        })
        .max_by_key(|(timestamp, index, _)| (*timestamp, *index))
}

pub(super) fn permanent_matches_target_scope(
    state: &GameState,
    registry: &'static CardRegistry,
    filter: &ObjectFilter,
    reference_player: PlayerId,
    source: Option<ObjectId>,
    oid: ObjectId,
    characteristics: &Characteristics,
) -> bool {
    if let Some(branches) = &filter.any_of {
        return branches.iter().any(|branch| {
            permanent_matches_target_scope(
                state,
                registry,
                branch,
                reference_player,
                source,
                oid,
                characteristics,
            )
        });
    }
    let kind_matches = match filter.kind {
        TargetKind::Creature => characteristics.is_creature(),
        TargetKind::AnyPermanent => true,
        _ => false,
    };
    let controller_matches = match filter.controller {
        TargetController::Any => true,
        TargetController::You => characteristics.controller == reference_player,
        TargetController::Opponent => {
            state.are_opponents(characteristics.controller, reference_player)
        }
        TargetController::NotYou => characteristics.controller != reference_player,
        TargetController::DefendingPlayer | TargetController::AffectedPlayer => false,
    };
    (!filter
        .excluded_objects
        .contains(&tricerules_card_model::TargetObjectExclusion::Source)
        || source != Some(oid))
        && kind_matches
        && controller_matches
        && super::targeting::target_owner_matches(state, filter.owner, reference_player, oid)
        && permanent_matches_filter_characteristics(state, registry, filter, oid, characteristics)
}

/// CR 303.4b: whether an Aura is attached to `oid`. Being an Aura is a subtype (layer 4), read from
/// the attachment's finished layer-5 snapshot so that layer 6 and 7 scopes can ask this without
/// evaluating themselves; `ObjectFilter::read_layer` refuses the question to earlier layers.
fn is_enchanted(state: &GameState, registry: &'static CardRegistry, oid: ObjectId) -> bool {
    state.objects.iter().any(|(&attachment, object)| {
        object.zone == Zone::Battlefield
            && object.phase_status.is_none()
            && object.attached_to == Some(AttachmentRecipient::Object(oid))
            && CharacteristicsEvaluator::new(state, registry)
                .characteristics_through_layer_5(attachment)
                .is_some_and(|characteristics| characteristics.is_aura())
    })
}

/// Characteristic predicates shared by targeted filters and dynamic rule-changing scopes. The
/// caller separately owns kind, controller, source exclusion, and targetability because those
/// differ between targeted and untargeted effects.
pub(super) fn permanent_matches_filter_characteristics(
    state: &GameState,
    registry: &'static CardRegistry,
    filter: &ObjectFilter,
    oid: ObjectId,
    characteristics: &Characteristics,
) -> bool {
    if let Some(branches) = &filter.any_of {
        return branches.iter().any(|branch| {
            permanent_matches_filter_characteristics(state, registry, branch, oid, characteristics)
        });
    }
    // CR 607.2d: an unbound link has no recorded choice, so nothing has the chosen quality.
    if filter.source_chosen_quality.is_some() {
        return false;
    }
    // Targeting narrows a counted limit to a number first; no other reader knows the source.
    if filter.max_mana_value_count.is_some() {
        return false;
    }
    let Some(object) = state.objects.get(&oid) else {
        return false;
    };
    if filter.token.is_some_and(|token| object.is_token() != token)
        || filter
            .min_mana_value
            .is_some_and(|min| characteristics.mana_value < min)
        || filter
            .max_mana_value
            .is_some_and(|max| characteristics.mana_value > max)
        || filter.excluded_permanent_types.iter().any(|kind| {
            characteristics.has_type(match kind {
                PermanentTypeFilter::Creature => "Creature",
                PermanentTypeFilter::Artifact => "Artifact",
                PermanentTypeFilter::Enchantment => "Enchantment",
                PermanentTypeFilter::Land => "Land",
                PermanentTypeFilter::Planeswalker => "Planeswalker",
                PermanentTypeFilter::Battle => "Battle",
            })
        })
        || filter.was_dealt_damage_this_turn.is_some_and(|required| {
            let generation = state.zone_change_generation.get(&oid).copied().unwrap_or(0);
            state
                .turn_history
                .current
                .damaged_objects
                .contains(&(oid, generation))
                != required
        })
        || filter.dealt_damage_this_turn.is_some_and(|required| {
            let generation = state.zone_change_generation.get(&oid).copied().unwrap_or(0);
            state
                .turn_history
                .current
                .dealt_damage_objects
                .contains(&(oid, generation))
                != required
        })
        || filter.attacked_this_turn.is_some_and(|required| {
            (super::history::times_attacked_this_turn(state, oid) > 0) != required
        })
        || (filter.requires_any_counter && !object.has_any_counter())
        || filter
            .required_counter
            .is_some_and(|counter| object.counter_count(counter) == 0)
        || filter
            .required_designations
            .iter()
            .any(|designation| !state.has_designation(oid, *designation))
        || filter
            .excluded_designations
            .iter()
            .any(|designation| state.has_designation(oid, *designation))
    {
        return false;
    }
    if !filter.permanent_types.is_empty()
        && !filter.permanent_types.iter().any(|kind| match kind {
            PermanentTypeFilter::Creature => characteristics.is_creature(),
            PermanentTypeFilter::Artifact => characteristics.is_artifact(),
            PermanentTypeFilter::Enchantment => characteristics.has_type("Enchantment"),
            PermanentTypeFilter::Land => characteristics.has_type("Land"),
            PermanentTypeFilter::Planeswalker => characteristics.has_type("Planeswalker"),
            PermanentTypeFilter::Battle => characteristics.has_type("Battle"),
        })
    {
        return false;
    }
    if !filter
        .required_subtypes
        .iter()
        .all(|subtype| characteristics.has_type(subtype))
    {
        return false;
    }
    if filter
        .excluded_subtypes
        .iter()
        .any(|subtype| characteristics.has_type(subtype))
    {
        return false;
    }
    if !filter
        .required_supertypes
        .iter()
        .all(|supertype| characteristics.supertypes.contains(supertype))
    {
        return false;
    }
    if filter
        .excluded_supertypes
        .iter()
        .any(|supertype| characteristics.supertypes.contains(supertype))
    {
        return false;
    }
    if !filter
        .required_keywords
        .iter()
        .all(|keyword| characteristics.has_keyword(*keyword))
    {
        return false;
    }
    if filter
        .excluded_keywords
        .iter()
        .any(|keyword| characteristics.has_keyword(*keyword))
    {
        return false;
    }
    if let Some(comparison) = filter.power {
        let Some(power) = characteristics.signed_power else {
            return false;
        };
        if !comparison.matches_signed(power) {
            return false;
        }
    }
    if let Some(comparison) = filter.toughness {
        let Some(toughness) = characteristics.signed_toughness else {
            return false;
        };
        if !comparison.matches_signed(toughness) {
            return false;
        }
    }
    if filter
        .tapped
        .is_some_and(|required| object.tapped != required)
        || filter
            .face_down
            .is_some_and(|required| object.face_down != required)
        || (filter.has_disguise && !characteristics.has_disguise)
        || filter
            .enchanted
            .is_some_and(|required| is_enchanted(state, registry, oid) != required)
    {
        return false;
    }
    if filter
        .name
        .as_ref()
        .is_some_and(|required| !characteristics.has_name(required))
    {
        return false;
    }
    if filter
        .not_color
        .is_some_and(|color| characteristics.colors.contains(&color))
    {
        return false;
    }
    if filter
        .is_color
        .is_some_and(|color| !characteristics.colors.contains(&color))
    {
        return false;
    }
    if filter.min_colors.is_some() || filter.max_colors.is_some() {
        // CR 105.2/105.2b: count distinct derived colors after copy and color-setting effects.
        let count = [
            Color::White,
            Color::Blue,
            Color::Black,
            Color::Red,
            Color::Green,
        ]
        .iter()
        .filter(|color| characteristics.colors.contains(color))
        .count() as u8;
        if filter.min_colors.is_some_and(|min| count < min)
            || filter.max_colors.is_some_and(|max| count > max)
        {
            return false;
        }
    }
    if let Some(role) = filter.combat_role {
        if !super::combat::has_combat_role(state, oid, role) {
            return false;
        }
    }
    true
}

pub(super) fn creature_matches_scope(
    state: &GameState,
    registry: &'static CardRegistry,
    filter: &CreatureScopeFilter,
    reference_player: PlayerId,
    exclude: Option<ObjectId>,
    oid: ObjectId,
    characteristics: &Characteristics,
) -> bool {
    // Scope-relative parts first; every descriptive predicate is the shared matcher's.
    exclude != Some(oid)
        && match filter.controller {
            None => true,
            Some(CreatureScopeController::YouControl) => {
                characteristics.controller == reference_player
            }
            Some(CreatureScopeController::Opponents) => {
                state.are_opponents(characteristics.controller, reference_player)
            }
            Some(CreatureScopeController::TargetedPlayer { .. }) => false,
        }
        && characteristics.is_creature()
        && permanent_matches_filter_characteristics(
            state,
            registry,
            &filter.matching,
            oid,
            characteristics,
        )
}

impl CharacteristicsEvaluator<'_> {
    fn apply_layer_6_abilities(
        &self,
        object: &GameObject,
        result: &mut Characteristics,
        effects: &[&ContinuousEffect],
    ) {
        if !printed_rules_text_is_present(self.state, self.registry, object.id) {
            result.keywords.clear();
            result.protections.clear();
            result.evasions.clear();
            result.has_disguise = false;
            result.granted_cant_be_blocked = false;
        }
        let mut last_removal_timestamp = None;
        // Effects arrive in timestamp order, so each keyword keeps its latest removal.
        let mut keyword_removals: Vec<(Keyword, _)> = Vec::new();
        for effect in effects {
            if let ContinuousEffectKind::Layer6RemoveKeyword(keyword) = effect.kind {
                result.keywords.retain(|present| *present != keyword);
                keyword_removals.retain(|(removed, _)| *removed != keyword);
                keyword_removals.push((keyword, effect.timestamp));
            }
            if matches!(effect.kind, ContinuousEffectKind::Layer6RemoveAllAbilities) {
                result.keywords.clear();
                result.protections.clear();
                result.evasions.clear();
                result.has_disguise = false;
                result.granted_cant_be_blocked = false;
                last_removal_timestamp = Some(effect.timestamp);
            }
            if matches!(effect.kind, ContinuousEffectKind::Layer6AddCantBeBlocked) {
                result.granted_cant_be_blocked = true;
            }
            if let ContinuousEffectKind::Layer6AddKeyword(keyword)
            | ContinuousEffectKind::Layer6AddKeywordFromStatic { keyword, .. } = effect.kind
            {
                if !result.keywords.contains(&keyword) {
                    result.keywords.push(keyword);
                }
            }
            if let ContinuousEffectKind::Layer6AddProtection(protection) = &effect.kind {
                if !result.protections.contains(protection) {
                    result.protections.push(protection.clone());
                }
            }
        }
        // CR 613.1f / 122.1b: keyword counters grant abilities in timestamp order. A counter
        // created after the latest effect that removes its keyword survives; an earlier one is
        // removed.
        let survives_removal = |keyword: Keyword, timestamp| {
            last_removal_timestamp.is_none_or(|removal| timestamp > removal)
                && keyword_removals
                    .iter()
                    .all(|(removed, removal)| *removed != keyword || timestamp > *removal)
        };
        for (counter, count) in &object.counters {
            let CounterKind::Keyword(keyword) = counter else {
                continue;
            };
            let timestamp = object.counter_timestamps.get(counter).copied().unwrap_or(0);
            if *count > 0
                && survives_removal(*keyword, timestamp)
                && !result.keywords.contains(keyword)
            {
                result.keywords.push(*keyword);
            }
        }
        // CR 701.60c: a suspected permanent has menace and "This creature can't block". Like a
        // keyword counter, the grant dates from when the permanent became suspected: a later
        // remove-all effect removes both abilities but not the designation (2024-02-02 ruling).
        if let Some(record) = self.state.designation_record(
            object.id,
            tricerules_card_model::PermanentDesignation::Suspected,
        ) {
            if last_removal_timestamp.is_none_or(|removal| record.timestamp > removal) {
                if survives_removal(Keyword::Menace, record.timestamp)
                    && !result.keywords.contains(&Keyword::Menace)
                {
                    result.keywords.push(Keyword::Menace);
                }
                result.granted_cant_block = true;
            }
        }
    }

    fn apply_layer_7_power_toughness(
        &self,
        oid: ObjectId,
        object: &GameObject,
        result: &mut Characteristics,
        effects: &[&ContinuousEffect],
        early_view: &EarlyLayerView,
    ) {
        // CR 613.4a/613.3: characteristic-defining abilities apply before setters. A layer-6
        // remove-all effect suppresses a P/T CDA, while a face-down object uses its layer-1b 2/2.
        let abilities_removed = effects
            .iter()
            .any(|effect| matches!(effect.kind, ContinuousEffectKind::Layer6RemoveAllAbilities));
        // CR 208.5: a creature with an undefined power or toughness uses zero.
        // This also supplies the base values when layer 6 removes a */* CDA.
        let creature_default = result.is_creature().then_some(0);
        // The signed base keeps a negative printed value (Char-Rumbler's -1, CR 208.1).
        let mut power = result.signed_power.or(creature_default);
        let mut toughness = result.signed_toughness.or(creature_default);
        if !object.face_down
            && !abilities_removed
            && printed_rules_text_is_present(self.state, self.registry, oid)
        {
            if let Some(face) = self.face(oid) {
                for ability in &face.characteristic_defining_abilities {
                    let CharacteristicDefiningAbility::CountScaledPowerToughness {
                        count,
                        power_per_match,
                        toughness_per_match,
                    } = &ability.definition
                    else {
                        continue;
                    };
                    let context = ConditionContext {
                        controller: result.controller,
                        source_object_id: oid,
                        source_zone_change: self
                            .state
                            .zone_change_generation
                            .get(&oid)
                            .copied()
                            .unwrap_or(0),
                        resolving_spell_id: None,
                        stack_item: None,
                        previous_effect_result: None,
                    };
                    let matches = self
                        .static_scaling_count(count, context, Some(early_view))
                        .unwrap_or(0);
                    if *power_per_match != 0 {
                        power = Some(i64::from(*power_per_match).saturating_mul(matches));
                    }
                    if *toughness_per_match != 0 {
                        toughness = Some(i64::from(*toughness_per_match).saturating_mul(matches));
                    }
                }
            }
        }
        for effect in effects {
            match effect.kind {
                ContinuousEffectKind::Layer7bSetPt {
                    power: set_power,
                    toughness: set_toughness,
                } => {
                    power = Some(set_power);
                    toughness = Some(set_toughness);
                }
                ContinuousEffectKind::DuplicantImprintBasePowerToughness {
                    ref producer_ability_id,
                    ref linked_exile_id,
                } => {
                    let Some(linked_id) = self.duplicant_linked_creature_object(
                        oid,
                        producer_ability_id,
                        linked_exile_id,
                        early_view,
                    ) else {
                        continue;
                    };
                    let Some(linked) = self.characteristics_from_early_view(linked_id, early_view)
                    else {
                        continue;
                    };
                    power = Some(linked.signed_power.unwrap_or(0));
                    toughness = Some(linked.signed_toughness.unwrap_or(0));
                }
                ContinuousEffectKind::Layer7bSetPower { power: set_power } => {
                    power = Some(set_power);
                }
                ContinuousEffectKind::Layer7bSetToughness {
                    toughness: set_toughness,
                } => {
                    toughness = Some(set_toughness);
                }
                _ => {}
            }
        }

        let mut base_power = power;

        // CR 613.4c: modifying effects and P/T counters. Both are additive here, so applying the
        // counters after the other modifiers within the sublayer does not change the result.
        for effect in effects {
            if let ContinuousEffectKind::PtModify {
                delta_power,
                delta_toughness,
            } = effect.kind
            {
                if let Some(value) = &mut power {
                    *value = value.saturating_add(delta_power as i64);
                }
                if let Some(value) = &mut toughness {
                    *value = value.saturating_add(delta_toughness as i64);
                }
            }
            if let ContinuousEffectKind::PtModifyByCount {
                ref count,
                power_per_match,
                toughness_per_match,
            } = effect.kind
            {
                let Some(source_id) = effect.source_id else {
                    continue;
                };
                let count = if matches!(count, CountExpression::AttachedObjectCounterCount) {
                    self.attached_object_counter_count(effect, oid).unwrap_or(0)
                } else if matches!(count, CountExpression::AffectedCreatureAttacksThisTurn) {
                    super::history::times_attacked_this_turn(self.state, oid) as i64
                } else {
                    let source_controller = self.layer_2_controller(source_id, &mut Vec::new());
                    let context = ConditionContext {
                        controller: source_controller,
                        source_object_id: source_id,
                        source_zone_change: self
                            .state
                            .zone_change_generation
                            .get(&source_id)
                            .copied()
                            .unwrap_or(0),
                        resolving_spell_id: None,
                        stack_item: None,
                        previous_effect_result: None,
                    };
                    // CR 107.1b: "+X/+X" with a negative X (a graveyard creature card's
                    // negative greatest power) uses 0.
                    self.static_scaling_count(count, context, Some(early_view))
                        .unwrap_or(0)
                        .max(0)
                };
                if let Some(value) = &mut power {
                    *value = value.saturating_add((power_per_match as i64).saturating_mul(count));
                }
                if let Some(value) = &mut toughness {
                    *value =
                        value.saturating_add((toughness_per_match as i64).saturating_mul(count));
                }
            }
        }

        // CR 122.1a / 613.4c: every +X/+Y and -X/-Y counter applies in layer 7c.
        let (counter_power, counter_toughness) = object.counter_pt_delta();
        if let Some(value) = &mut power {
            *value = value.saturating_add(counter_power);
        }
        if let Some(value) = &mut toughness {
            *value = value.saturating_add(counter_toughness);
        }
        // CR 613.4d: P/T-switching effects. None modeled yet.

        // CR 208.3: a noncreature permanent has no power or toughness. Printed/CDA values remain
        // available in other zones and reappear if a layer-4 effect makes the permanent a creature.
        if object.zone == Zone::Battlefield && !result.is_creature() {
            power = None;
            toughness = None;
            base_power = None;
        }
        result.signed_base_power = base_power;
        result.signed_power = power;
        result.signed_toughness = toughness;
        result.power = power.map(unsigned_projection);
        result.toughness = toughness.map(unsigned_projection);
    }
}

impl GameEngine {
    /// Compute the rules-visible characteristics of `oid` through the ordered layer pipeline.
    pub fn characteristics(&self, oid: ObjectId) -> Option<Characteristics> {
        self.memoized_characteristics(oid, || {
            characteristics_from(&self.state, self.registry, oid)
        })
    }

    /// Project an object through the copy, control, text, type, and color layers used by
    /// battlefield-entry replacement predicates (CR 614.12).
    #[cfg(test)]
    pub(super) fn characteristics_through_layer_5(&self, oid: ObjectId) -> Option<Characteristics> {
        CharacteristicsEvaluator::new(&self.state, self.registry)
            .characteristics_through_layer_5(oid)
    }

    /// CR 110.2 controller of `oid`, through the layer pipeline.
    ///
    /// Prefer this over reading `GameObject::owner` anywhere the question is "whose permanent is
    /// this?" — owner and controller coincide only until a permanent changes hands. Hot loops that
    /// run per-permanent per-event may read the `controller` field directly instead (it is the
    /// layer-2 base value, identical while no continuous control effect exists) rather than paying
    /// for a characteristics computation outside a read-memo scope.
    pub(super) fn controller_of(&self, oid: ObjectId) -> Option<PlayerId> {
        self.characteristics(oid).map(|c| c.controller)
    }

    /// Compatibility query retained for scenario helpers and callers that only need power.
    pub fn effective_power(&self, oid: ObjectId) -> Option<u32> {
        self.characteristics(oid)?.power
    }

    /// Compatibility query retained for scenario helpers and callers that only need toughness.
    pub fn effective_toughness(&self, oid: ObjectId) -> Option<u32> {
        self.characteristics(oid)?.toughness
    }

    /// Compatibility query retained for callers that only need one keyword.
    pub fn effective_has_keyword(&self, oid: ObjectId, keyword: Keyword) -> bool {
        self.characteristics(oid)
            .is_some_and(|result| result.has_keyword(keyword))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn treasure_type_replacement_reaches_derived_and_early_layer_views() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            305_150,
            &[0, 1],
            20,
        )
        .unwrap();
        let oid = insert_fixture(&mut engine, 0, "llanowar_elves", Zone::Battlefield);
        let replacement =
            ron::from_str("(card_types: [Artifact], artifact_types: [Treasure])").unwrap();
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(oid),
            kind: ContinuousEffectKind::Layer4SetTypeLine(replacement),
            condition: None,
            duration: EffectDuration::Indefinite,
            timestamp: 1,
        });
        let result = engine.characteristics(oid).unwrap();
        assert_eq!(result.types, ["Artifact", "Treasure"]);
        assert!(!result.is_creature());
        assert!(!result.has_type("Elf"));
        assert_eq!(result.controller, 0);
        let view = engine.ev_zone_view_sync();
        let Some(rv1::ruled_event::Ev::ZoneView(view)) = view.ev else {
            panic!("zone view");
        };
        let public = view
            .per_player
            .iter()
            .flat_map(|player| &player.battlefield_objects)
            .find(|object| object.object_id == oid)
            .unwrap();
        assert!(public
            .rules_annotation_labels
            .iter()
            .any(|label| label == "Types: Artifact, Treasure"));
    }

    use super::*;
    use tricerules_card_model::{CharacteristicDefiningAbility, TypeLineAddition};

    mod devotion_tests;
    mod luxior_tests;
    mod type_condition_tests;

    fn early_layer_type_effect(
        affected: AffectedScope,
        kind: ContinuousEffectKind,
        timestamp: u64,
    ) -> ContinuousEffect {
        ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected,
            kind,
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp,
        }
    }

    fn insert_exiled_characteristic_fixture(engine: &mut GameEngine, card_id: &str) -> ObjectId {
        let object_id = insert_fixture(engine, 0, card_id, Zone::Exile);
        engine.state.players[0].exile.push(object_id);
        engine.state.zone_change_generation.insert(object_id, 1);
        let object = engine
            .state
            .objects
            .get_mut(&object_id)
            .expect("exiled characteristic fixture");
        object.power = None;
        object.toughness = None;
        object_id
    }

    fn move_exiled_fixture_to_graveyard(engine: &mut GameEngine, object_id: ObjectId) {
        engine.state.players[0]
            .exile
            .retain(|candidate| *candidate != object_id);
        engine.state.players[0].graveyard.push(object_id);
        engine.state.objects.get_mut(&object_id).unwrap().zone = Zone::Graveyard;
        engine.state.zone_change_generation.insert(object_id, 2);
    }

    #[test]
    fn phased_out_goblin_chieftain_suppresses_and_restores_materialized_grants() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            30_510,
            &[0, 1],
            20,
        )
        .expect("engine");
        let recipient = insert_fixture(&mut engine, 1, "goblin_trailblazer", Zone::Battlefield);
        let source = insert_fixture(&mut engine, 1, "goblin_chieftain", Zone::Battlefield);
        engine.emit_static_abilities_on_enter(source);
        assert_eq!(engine.effective_power(recipient), Some(2));
        assert!(engine.effective_has_keyword(recipient, Keyword::Haste));

        let mut events = Vec::new();
        assert!(engine
            .phase_out_chosen_creature(source, 0, &mut events)
            .expect("phase out the opponent's Goblin Chieftain"));
        assert_eq!(
            engine.effective_power(recipient),
            Some(1),
            "the phased-out Chieftain no longer contributes its +1/+1 grant"
        );
        assert!(!engine.effective_has_keyword(recipient, Keyword::Haste));

        engine.phase_in_due_permanents(1, &mut events).unwrap();
        assert_eq!(engine.effective_power(recipient), Some(2));
        assert!(engine.effective_has_keyword(recipient, Keyword::Haste));
    }

    #[test]
    fn duplicant_uses_latest_valid_linked_creature_and_falls_back_when_it_leaves_exile() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            305_100,
            &[0, 1],
            20,
        )
        .expect("engine");
        let duplicant = insert_fixture(&mut engine, 0, "duplicant", Zone::Battlefield);
        {
            let object = engine.state.objects.get_mut(&duplicant).unwrap();
            object.power = None;
            object.toughness = None;
        }
        engine.emit_static_abilities_on_enter(duplicant);

        let giant = insert_exiled_characteristic_fixture(&mut engine, "hill_giant");
        let bear = insert_exiled_characteristic_fixture(&mut engine, "grizzly_bears");
        let newest_noncreature = insert_exiled_characteristic_fixture(&mut engine, "sol_ring");
        let producer = tricerules_card_model::AbilityId::new("imprint")
            .expect("Duplicant producer ability id");
        let link = tricerules_card_model::AbilityLinkId::new("imprinted_creature")
            .expect("Duplicant linked ability id");
        let key =
            printed_exile_link_key(&engine.state, engine.registry, duplicant, &producer, &link)
                .expect("Duplicant linked-pair key");
        engine.state.linked_exile_records.insert(
            key,
            vec![
                LinkedExiledObject {
                    object_id: giant,
                    zone_change_generation: 1,
                },
                LinkedExiledObject {
                    object_id: bear,
                    zone_change_generation: 1,
                },
                LinkedExiledObject {
                    object_id: newest_noncreature,
                    zone_change_generation: 1,
                },
            ],
        );

        let latest_creature = engine.characteristics(duplicant).expect("linked Duplicant");
        assert!(latest_creature.has_type("Bear"));
        assert!(latest_creature.has_type("Shapeshifter"));
        assert!(!latest_creature.has_type("Giant"));
        assert_eq!(
            (latest_creature.power, latest_creature.toughness),
            (Some(2), Some(2)),
            "a later linked noncreature does not mask the last linked creature card"
        );

        move_exiled_fixture_to_graveyard(&mut engine, bear);
        let fallback = engine
            .characteristics(duplicant)
            .expect("fallback Duplicant");
        assert!(fallback.has_type("Giant"));
        assert!(!fallback.has_type("Bear"));
        assert_eq!((fallback.power, fallback.toughness), (Some(3), Some(3)));

        move_exiled_fixture_to_graveyard(&mut engine, giant);
        let printed = engine
            .characteristics(duplicant)
            .expect("unlinked Duplicant");
        assert!(!printed.has_type("Giant"));
        assert!(!printed.has_type("Bear"));
        assert!(printed.has_type("Shapeshifter"));
        assert_eq!((printed.power, printed.toughness), (Some(2), Some(4)));
    }

    #[test]
    fn class_section_static_abilities_stay_dormant_until_level_and_keep_entry_timestamp() {
        let class = r#"(
            id: "class_static_fixture", name: "Class Static Fixture", face_id: "class_static_fixture",
            mana_cost: "{U}", types: ["Enchantment", "Class"],
            class_level_bars: [(
                level: 2,
                level_ability: (ability_id: "level_two", presentation: Fallback,
                    costs: [Mana("{2}{U}")], effect: [SetClassLevel(level: 2)],
                    timing: SorcerySpeed),
                static_abilities: [
                    (ability_id: "max_hand", presentation: Fallback,
                        definition: MaximumHandSize(players: Controller, maximum: Unlimited)),
                    (ability_id: "anthem", presentation: Fallback,
                        definition: AnthemPt(filter: (controller: Some(YouControl)),
                            delta_power: 1, delta_toughness: 0)),
                ],
            ), (
                level: 3,
                level_ability: (ability_id: "level_three", presentation: Fallback,
                    costs: [Mana("{4}{U}")], effect: [SetClassLevel(level: 3)],
                    timing: SorcerySpeed),
            )],
        )"#;
        let registry = CardRegistry::from_chunks_and_tokens(
            &[
                class,
                include_str!("../../../tricerules-cards/data/grizzly_bears.ron"),
            ],
            &[],
        )
        .unwrap();
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            305_099,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        engine.registry = Box::leak(Box::new(registry));
        let source = insert_fixture(&mut engine, 0, "class_static_fixture", Zone::Battlefield);
        let creature = insert_fixture(&mut engine, 0, "grizzly_bears", Zone::Battlefield);
        engine.state.command_index = 11;
        engine.emit_static_abilities_on_enter(source);

        assert_eq!(engine.state.class_level(source), 1);
        assert_eq!(engine.maximum_hand_size(0), 7);
        assert_eq!(engine.effective_power(creature), Some(1));
        let anthem = engine
            .state
            .continuous_effects
            .iter()
            .find(|effect| effect.source_id == Some(source))
            .expect("the dormant section static is registered at entry");
        assert_eq!(anthem.timestamp, 11);

        let generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        assert!(engine.change_class_level(source, generation, 2).is_some());
        assert_eq!(engine.maximum_hand_size(0), usize::MAX);
        assert_eq!(engine.effective_power(creature), Some(2));
        assert_eq!(
            engine
                .state
                .continuous_effects
                .iter()
                .find(|effect| effect.source_id == Some(source))
                .expect("the section static remains registered")
                .timestamp,
            11,
            "level changes do not refresh the static effect timestamp"
        );
    }

    /// #543: layer-6/7 effects gated on battlefield type counts read the through-layer-5 view
    /// (CR 613.8 adds no dependency across layers), both as a creature count and as a
    /// per-player land or creature comparison.
    #[test]
    fn issue_543_layered_conditions_read_earlier_layer_battlefield_counts() {
        let anthem = r#"(
            id: "outnumbered_anthem", name: "Outnumbered Anthem", face_id: "outnumbered_anthem",
            mana_cost: "{W}", types: ["Enchantment"],
            static_abilities: [(ability_id: "static_01", presentation: Fallback,
                definition: AnthemPt(filter: (controller: Some(YouControl)),
                    delta_power: 1, delta_toughness: 0,
                    condition: Some(ForPlayers(players: Relative(Opponents), quantifier: Any,
                        predicate: HasMoreThanController(metric: CreatureCount)))))],
        )"#;
        let crowd = r#"(
            id: "crowd_soldier", name: "Crowd Soldier", face_id: "crowd_soldier",
            mana_cost: "{W}", types: ["Creature", "Soldier"], power: 1, toughness: 1,
            static_abilities: [(ability_id: "static_01", presentation: Fallback,
                definition: ConditionalSelfModifier(
                    condition: Quantity(count: BattlefieldCreatures(filter: (controllers: Controller,
                        matching: (kind: Creature))), min: Some(3)),
                    delta_toughness: 2))],
        )"#;
        let registry = CardRegistry::from_chunks_and_tokens(
            &[
                anthem,
                crowd,
                include_str!("../../../tricerules-cards/data/grizzly_bears.ron"),
            ],
            &[],
        )
        .unwrap();
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            543_001,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        engine.registry = Box::leak(Box::new(registry));
        let source = insert_fixture(&mut engine, 0, "outnumbered_anthem", Zone::Battlefield);
        engine.emit_static_abilities_on_enter(source);
        let soldier = insert_fixture(&mut engine, 0, "crowd_soldier", Zone::Battlefield);
        engine.emit_static_abilities_on_enter(soldier);

        // One creature each side: the opponent has no more creatures, and the soldier is alone.
        insert_fixture(&mut engine, 1, "grizzly_bears", Zone::Battlefield);
        assert_eq!(engine.effective_power(soldier), Some(1));
        assert_eq!(engine.effective_toughness(soldier), Some(1));

        insert_fixture(&mut engine, 1, "grizzly_bears", Zone::Battlefield);
        assert_eq!(
            engine.effective_power(soldier),
            Some(2),
            "an opponent controlling more creatures turns the anthem on"
        );

        insert_fixture(&mut engine, 0, "grizzly_bears", Zone::Battlefield);
        insert_fixture(&mut engine, 0, "grizzly_bears", Zone::Battlefield);
        assert_eq!(engine.effective_power(soldier), Some(1));
        assert_eq!(
            engine.effective_toughness(soldier),
            Some(3),
            "three creatures you control turn the self modifier on"
        );
    }

    #[test]
    fn copied_class_bars_do_not_copy_level_and_same_object_keeps_its_level() {
        let class = r#"(
            id: "class_copy_fixture", name: "Class Copy Fixture", face_id: "class_copy_fixture",
            mana_cost: "{U}", types: ["Enchantment", "Class"],
            class_level_bars: [(
                level: 2,
                level_ability: (ability_id: "level_two", presentation: Fallback,
                    costs: [Mana("{2}{U}")], effect: [SetClassLevel(level: 2)],
                    timing: SorcerySpeed),
                static_abilities: [(ability_id: "anthem", presentation: Fallback,
                    definition: AnthemPt(filter: (controller: Some(YouControl)),
                        delta_power: 1, delta_toughness: 0))],
            ), (
                level: 3,
                level_ability: (ability_id: "level_three", presentation: Fallback,
                    costs: [Mana("{4}{U}")], effect: [SetClassLevel(level: 3)],
                    timing: SorcerySpeed),
            )],
        )"#;
        let registry = CardRegistry::from_chunks_and_tokens(
            &[
                class,
                include_str!("../../../tricerules-cards/data/grizzly_bears.ron"),
            ],
            &[],
        )
        .unwrap();
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            305_100,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        engine.registry = Box::leak(Box::new(registry));
        let source = insert_fixture(&mut engine, 0, "class_copy_fixture", Zone::Battlefield);
        let creature = insert_fixture(&mut engine, 0, "grizzly_bears", Zone::Battlefield);
        engine.emit_static_abilities_on_enter(source);
        let source_generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        assert!(engine
            .change_class_level(source, source_generation, 2)
            .is_some());

        let copy = insert_fixture(&mut engine, 0, "grizzly_bears", Zone::Battlefield);
        let class_values = engine.copiable_values_for(source).unwrap();
        engine.state.objects.get_mut(&copy).unwrap().copiable_values = Some(class_values);
        engine.refresh_source_static_abilities(copy);
        assert_eq!(engine.state.class_level(copy), 1);
        assert_eq!(engine.effective_power(creature), Some(2));

        let copy_generation = engine
            .state
            .zone_change_generation
            .get(&copy)
            .copied()
            .unwrap_or(0);
        assert!(engine
            .change_class_level(copy, copy_generation, 2)
            .is_some());
        assert_eq!(engine.effective_power(creature), Some(3));

        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(copy),
            kind: ContinuousEffectKind::Layer4SetTypeLine(
                tricerules_card_model::TypeLineReplacement {
                    artifact_types: Vec::new(),
                    card_types: vec![PermanentTypeFilter::Artifact],
                    creature_types: Vec::new(),
                    land_types: Vec::new(),
                },
            ),
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 100,
        });
        let copy_characteristics = engine.characteristics(copy).unwrap();
        assert!(copy_characteristics.is_artifact());
        assert!(!copy_characteristics.has_type("Class"));
        assert_eq!(engine.effective_power(creature), Some(3));
        assert!(engine
            .change_class_level(copy, copy_generation, 3)
            .is_some());

        let bear_values = engine.copiable_values_for(creature).unwrap();
        engine.state.objects.get_mut(&copy).unwrap().copiable_values = Some(bear_values);
        engine.refresh_source_static_abilities(copy);
        assert_eq!(
            engine.state.class_level(copy),
            3,
            "a same-object copy change does not copy or reset the level designation"
        );
        assert_eq!(engine.effective_power(creature), Some(2));
    }

    fn early_layer_type_scope(kind: PermanentTypeFilter) -> AffectedScope {
        AffectedScope::PermanentsMatching {
            reference_player: 0,
            filter: Box::new(ObjectFilter {
                kind: TargetKind::AnyPermanent,
                permanent_types: vec![kind],
                ..ObjectFilter::default()
            }),
            exclude: None,
        }
    }

    #[test]
    fn grouped_transformation_keeps_layer4_recipient_after_its_filter_changes() {
        let source = r#"(
            id: "layered_transformer_fixture",
            name: "Layered Transformer Fixture",
            face_id: "layered_transformer_fixture",
            types: ["Creature"], power: 1, toughness: 1,
            static_abilities: [(ability_id: "static_01", presentation: Fallback,
                definition: PermanentTransformation(
                    filter: (kind: AnyPermanent, controller: You,
                        excluded_permanent_types: [Creature]),
                    condition: Some(ActivePlayer(players: Controller)),
                    add_types: (card_types: [Creature]),
                    base_power: Some(4), base_toughness: Some(4),
                    keywords: [Haste],
                    triggered_abilities: [(ability_id: "triggered_01",
                        presentation: Fallback,
                        trigger: WheneverSelfDealsCombatDamageToPlayer,
                        effect: [Draw(count: 1)])],
                ))],
        )"#;
        let target = r#"(
            id: "layered_artifact_fixture", name: "Layered Artifact Fixture",
            face_id: "layered_artifact_fixture", types: ["Artifact"]
        )"#;
        let registry = Box::leak(Box::new(
            tricerules_cards::CardRegistry::from_chunks_and_tokens(&[source, target], &[])
                .expect("grouped transformation fixtures are valid"),
        ));
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            305_009,
            &[0, 1],
            20,
        )
        .unwrap();
        engine.registry = registry;
        let source = insert_fixture(
            &mut engine,
            0,
            "layered_transformer_fixture",
            Zone::Battlefield,
        );
        let target = insert_fixture(
            &mut engine,
            0,
            "layered_artifact_fixture",
            Zone::Battlefield,
        );
        engine.emit_static_abilities_on_enter(source);
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(source),
            kind: ContinuousEffectKind::Layer6RemoveAllAbilities,
            condition: None,
            duration: EffectDuration::Indefinite,
            timestamp: 0,
        });

        let characteristics = engine.characteristics(target).unwrap();
        assert!(characteristics.is_creature());
        assert_eq!(
            (characteristics.power, characteristics.toughness),
            (Some(4), Some(4))
        );
        assert!(characteristics.has_keyword(Keyword::Haste));
        assert_eq!(
            engine.effective_triggered_abilities(target, "layered_artifact_fixture", 0).len(),
            1,
            "the self-trigger keeps the same CR 613.6 recipient even after its added type excludes it"
        );

        engine.state.active_player_idx = 1;
        let next_turn = engine.characteristics(target).unwrap();
        assert!(!next_turn.is_creature());
        assert_eq!((next_turn.power, next_turn.toughness), (None, None));
        assert!(!next_turn.has_keyword(Keyword::Haste));
        assert!(engine
            .effective_triggered_abilities(target, "layered_artifact_fixture", 0)
            .is_empty());
    }

    #[test]
    fn early_layer_scopes_honor_an_explicit_source_exclusion() {
        // "Other creatures ..." in layers 4 and 5, for one-layer and multi-layer statics.
        let source = r#"(
            id: "other_creatures_fixture", name: "Other Creatures Fixture",
            face_id: "other_creatures_fixture", types: ["Creature"], power: 1, toughness: 1,
            static_abilities: [
                (ability_id: "static_01", presentation: Fallback, definition: AddTypesToPermanents(
                    filter: (kind: Creature, excluded_objects: [Source]),
                    addition: (card_types: [Enchantment]))),
                (ability_id: "static_02", presentation: Fallback, definition: SetColorsOfPermanents(
                    filter: (kind: Creature, excluded_objects: [Source]), colors: [Black])),
                (ability_id: "static_03", presentation: Fallback,
                    definition: PermanentTransformation(
                        filter: (kind: Creature, excluded_objects: [Source]),
                        add_types: (card_types: [Artifact], artifact_types: [Food]),
                        keywords: [Haste])),
            ],
        )"#;
        let other = r#"(id: "other_fixture", name: "Other Fixture", face_id: "other_fixture",
            types: ["Creature"], power: 1, toughness: 1)"#;
        let registry = Box::leak(Box::new(
            tricerules_cards::CardRegistry::from_chunks_and_tokens(&[source, other], &[])
                .expect("source-exclusion fixtures are valid"),
        ));
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            340_001,
            &[0, 1],
            20,
        )
        .unwrap();
        engine.registry = registry;
        let source = insert_fixture(&mut engine, 0, "other_creatures_fixture", Zone::Battlefield);
        let other = insert_fixture(&mut engine, 1, "other_fixture", Zone::Battlefield);
        engine.emit_static_abilities_on_enter(source);
        for (object, changed) in [(source, false), (other, true)] {
            let actual = engine.characteristics(object).unwrap();
            for card_type in ["Enchantment", "Artifact", "Food"] {
                assert_eq!(actual.has_type(card_type), changed, "{object} {card_type}");
            }
            assert_eq!(actual.colors == vec![Color::Black], changed, "{object}");
            assert_eq!(actual.has_keyword(Keyword::Haste), changed, "{object}");
        }
    }

    #[test]
    fn separate_static_origins_grant_distinct_triggered_abilities() {
        // Bello is legendary, so two literal copies cannot coexist under CR 704.5j. Use two
        // differently named nonlegendary fixture sources to verify that independent ability
        // occurrences each grant their own trigger to a shared recipient.
        const STATIC_SOURCE: &str = r#"
            types: ["Enchantment"],
            static_abilities: [(ability_id: "static_01", presentation: Fallback,
                definition: PermanentTransformation(
                    filter: (kind: AnyPermanent, controller: You, permanent_types: [Artifact]),
                    condition: Some(ActivePlayer(players: Controller)),
                    add_types: (card_types: [Creature]),
                    base_power: Some(4), base_toughness: Some(4),
                    keywords: [Haste],
                    triggered_abilities: [(ability_id: "triggered_01",
                        presentation: Fallback,
                        trigger: WheneverSelfDealsCombatDamageToPlayer,
                        effect: [Draw(count: 1)])],
                ))],
        "#;
        let first = format!(
            "(id: \"first_transformer_fixture\", name: \"First Transformer Fixture\", face_id: \"first_transformer_fixture\", {STATIC_SOURCE})"
        );
        let second = format!(
            "(id: \"second_transformer_fixture\", name: \"Second Transformer Fixture\", face_id: \"second_transformer_fixture\", {STATIC_SOURCE})"
        );
        let target = r#"(
            id: "shared_artifact_fixture", name: "Shared Artifact Fixture",
            face_id: "shared_artifact_fixture", types: ["Artifact"]
        )"#;
        let registry = Box::leak(Box::new(
            tricerules_cards::CardRegistry::from_chunks_and_tokens(&[&first, &second, target], &[])
                .expect("separate-origin transformation fixtures are valid"),
        ));
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            305_011,
            &[0, 1],
            20,
        )
        .unwrap();
        engine.registry = registry;
        let first_source = insert_fixture(
            &mut engine,
            0,
            "first_transformer_fixture",
            Zone::Battlefield,
        );
        let second_source = insert_fixture(
            &mut engine,
            0,
            "second_transformer_fixture",
            Zone::Battlefield,
        );
        let target = insert_fixture(&mut engine, 0, "shared_artifact_fixture", Zone::Battlefield);
        engine.emit_static_abilities_on_enter(first_source);
        engine.emit_static_abilities_on_enter(second_source);

        let characteristics = engine.characteristics(target).unwrap();
        assert!(characteristics.is_creature());
        assert_eq!(
            (characteristics.power, characteristics.toughness),
            (Some(4), Some(4))
        );
        let grants = engine.effective_triggered_abilities(target, "shared_artifact_fixture", 0);
        assert_eq!(grants.len(), 2);
        assert_ne!(grants[0].2, grants[1].2);
        assert!(grants.iter().any(|(_, _, origin)| matches!(
            origin,
            TriggerAbilityOrigin::StaticGrant { source_id, .. } if *source_id == first_source
        )));
        assert!(grants.iter().any(|(_, _, origin)| matches!(
            origin,
            TriggerAbilityOrigin::StaticGrant { source_id, .. } if *source_id == second_source
        )));
    }

    #[test]
    fn bello_filter_preserves_its_artifact_and_enchantment_branches() {
        const FIXTURES: [&str; 6] = [
            r#"(id: "bello_artifact_four", name: "Bello Artifact Four", face_id: "bello_artifact_four", mana_cost: "{4}", types: ["Artifact"])"#,
            r#"(id: "bello_enchantment_four", name: "Bello Enchantment Four", face_id: "bello_enchantment_four", mana_cost: "{3}{G}", types: ["Enchantment"])"#,
            r#"(id: "bello_equipment_four", name: "Bello Equipment Four", face_id: "bello_equipment_four", mana_cost: "{4}", types: ["Artifact", "Equipment"])"#,
            r#"(id: "bello_aura_four", name: "Bello Aura Four", face_id: "bello_aura_four", mana_cost: "{3}{W}", types: ["Enchantment", "Aura"], spell_effect: [AuraAttach(target: (kind: Creature))])"#,
            r#"(id: "bello_dual_equipment_four", name: "Bello Dual Equipment Four", face_id: "bello_dual_equipment_four", mana_cost: "{4}", types: ["Artifact", "Enchantment", "Equipment"])"#,
            r#"(id: "bello_artifact_three", name: "Bello Artifact Three", face_id: "bello_artifact_three", mana_cost: "{3}", types: ["Artifact"])"#,
        ];
        let chunks = [
            include_str!("../../../tricerules-cards/data/bello,_bard_of_the_brambles.ron"),
            FIXTURES[0],
            FIXTURES[1],
            FIXTURES[2],
            FIXTURES[3],
            FIXTURES[4],
            FIXTURES[5],
        ];
        let registry = Box::leak(Box::new(
            tricerules_cards::CardRegistry::from_chunks_and_tokens(&chunks, &[])
                .expect("Bello filter fixtures are valid"),
        ));
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            305_010,
            &[0, 1],
            20,
        )
        .unwrap();
        engine.registry = registry;
        let bello = insert_fixture(
            &mut engine,
            0,
            "bello,_bard_of_the_brambles",
            Zone::Battlefield,
        );
        let artifact = insert_fixture(&mut engine, 0, "bello_artifact_four", Zone::Battlefield);
        let enchantment =
            insert_fixture(&mut engine, 0, "bello_enchantment_four", Zone::Battlefield);
        let equipment = insert_fixture(&mut engine, 0, "bello_equipment_four", Zone::Battlefield);
        let aura = insert_fixture(&mut engine, 0, "bello_aura_four", Zone::Battlefield);
        let dual = insert_fixture(
            &mut engine,
            0,
            "bello_dual_equipment_four",
            Zone::Battlefield,
        );
        let cheap = insert_fixture(&mut engine, 0, "bello_artifact_three", Zone::Battlefield);
        let opponent = insert_fixture(&mut engine, 1, "bello_artifact_four", Zone::Battlefield);
        engine.state.objects.get_mut(&aura).unwrap().attached_to =
            Some(AttachmentRecipient::Object(bello));
        engine.emit_static_abilities_on_enter(bello);

        for recipient in [artifact, enchantment, dual] {
            let result = engine.characteristics(recipient).unwrap();
            assert!(
                result.is_creature(),
                "{recipient} is an eligible OR-branch recipient"
            );
            assert_eq!((result.power, result.toughness), (Some(4), Some(4)));
        }
        for excluded in [equipment, aura, cheap, opponent] {
            let result = engine.characteristics(excluded).unwrap();
            assert!(
                !result.is_creature(),
                "{excluded} fails the exact Bello recipient filter: {:?}",
                result.types
            );
            assert_eq!((result.power, result.toughness), (None, None));
        }
    }

    #[test]
    fn bello_scope_tracks_its_current_controller() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            305_012,
            &[0, 1],
            20,
        )
        .unwrap();
        let bello = insert_fixture(
            &mut engine,
            0,
            "bello,_bard_of_the_brambles",
            Zone::Battlefield,
        );
        let previous_controller_artifact =
            insert_fixture(&mut engine, 0, "gilded_lotus", Zone::Battlefield);
        let current_controller_artifact =
            insert_fixture(&mut engine, 1, "gilded_lotus", Zone::Battlefield);
        engine.emit_static_abilities_on_enter(bello);

        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(bello),
            kind: ContinuousEffectKind::Layer2Control {
                controller: ControllerReference::Fixed(1),
            },
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 1,
        });
        engine.state.active_player_idx = 1;

        assert!(!engine
            .characteristics(previous_controller_artifact)
            .unwrap()
            .is_creature());
        assert!(engine
            .characteristics(current_controller_artifact)
            .unwrap()
            .is_creature());
    }

    #[test]
    fn early_layer_scope_observes_later_land_creation() {
        for (addition_time, setting_time) in [(1, 2), (2, 1)] {
            let mut engine = GameEngine::new_with_default_decks(
                tricerules_cards::registry::global(),
                305_001,
                &[0, 1],
                20,
            )
            .unwrap();
            let oid = insert_fixture(&mut engine, 0, "grizzly_bears", Zone::Battlefield);
            engine.state.continuous_effects.extend([
                early_layer_type_effect(
                    early_layer_type_scope(PermanentTypeFilter::Land),
                    ContinuousEffectKind::Layer4AddTypes(TypeLineAddition {
                        card_types: vec![PermanentTypeFilter::Artifact],
                        ..Default::default()
                    }),
                    addition_time,
                ),
                early_layer_type_effect(
                    AffectedScope::Single(oid),
                    ContinuousEffectKind::Layer4SetTypeLine(
                        tricerules_card_model::TypeLineReplacement {
                            artifact_types: Vec::new(),
                            card_types: vec![PermanentTypeFilter::Land],
                            creature_types: Vec::new(),
                            land_types: Vec::new(),
                        },
                    ),
                    setting_time,
                ),
            ]);
            let result = engine.characteristics(oid).unwrap();
            assert!(
                result.has_type("Land") && result.has_type("Artifact"),
                "land creation precedes its dependent land scope in either timestamp order: {:?}",
                result.types
            );
            assert!(!result.has_type("Creature"));
        }
    }

    #[test]
    fn early_layer_type_scope_loop_uses_timestamp_order() {
        for (artifact_to_land, land_to_artifact, expected) in
            [(1, 2, "Artifact"), (2, 1, "Land"), (1, 1, "Artifact")]
        {
            let mut engine = GameEngine::new_with_default_decks(
                tricerules_cards::registry::global(),
                305_002,
                &[0, 1],
                20,
            )
            .unwrap();
            let artifact = insert_fixture(&mut engine, 0, "sol_ring", Zone::Battlefield);
            let land = insert_fixture(&mut engine, 1, "forest", Zone::Battlefield);
            engine.state.continuous_effects.extend([
                early_layer_type_effect(
                    early_layer_type_scope(PermanentTypeFilter::Artifact),
                    ContinuousEffectKind::Layer4SetTypeLine(
                        tricerules_card_model::TypeLineReplacement {
                            artifact_types: Vec::new(),
                            card_types: vec![PermanentTypeFilter::Land],
                            creature_types: Vec::new(),
                            land_types: Vec::new(),
                        },
                    ),
                    artifact_to_land,
                ),
                early_layer_type_effect(
                    early_layer_type_scope(PermanentTypeFilter::Land),
                    ContinuousEffectKind::Layer4SetTypeLine(
                        tricerules_card_model::TypeLineReplacement {
                            artifact_types: Vec::new(),
                            card_types: vec![PermanentTypeFilter::Artifact],
                            creature_types: Vec::new(),
                            land_types: Vec::new(),
                        },
                    ),
                    land_to_artifact,
                ),
            ]);
            for oid in [artifact, land] {
                assert_eq!(
                    engine.characteristics(oid).unwrap().types,
                    vec![expected.to_string()],
                    "dependency-loop members use timestamp then insertion order"
                );
            }
        }
    }

    #[test]
    fn early_layer_subtype_additions_require_their_card_type() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            305_003,
            &[0, 1],
            20,
        )
        .unwrap();
        let land = insert_fixture(&mut engine, 0, "island", Zone::Battlefield);
        let creature = insert_fixture(&mut engine, 1, "grizzly_bears", Zone::Battlefield);
        for oid in [land, creature] {
            engine
                .state
                .continuous_effects
                .push(early_layer_type_effect(
                    AffectedScope::Single(oid),
                    ContinuousEffectKind::Layer4AddTypes(TypeLineAddition {
                        land_types: vec![BasicLandType::Forest],
                        ..Default::default()
                    }),
                    1,
                ));
        }
        let result = engine.characteristics(land).unwrap();
        assert!(result.has_type("Island") && result.has_type("Forest"));
        assert!(!engine.characteristics(creature).unwrap().has_type("Forest"));

        // CR 205.3d: likewise, all creature types need a creature (or kindred) object.
        for oid in [land, creature] {
            engine
                .state
                .continuous_effects
                .push(early_layer_type_effect(
                    AffectedScope::Single(oid),
                    ContinuousEffectKind::Layer4AddTypes(TypeLineAddition {
                        all_creature_types: true,
                        ..Default::default()
                    }),
                    2,
                ));
        }
        assert!(!engine.characteristics(land).unwrap().all_creature_types);
        let bears = engine.characteristics(creature).unwrap();
        assert!(bears.all_creature_types && bears.has_type("Goblin"));
    }

    fn early_layer_static_land_fixture(timestamp: u64) -> (GameEngine, ObjectId) {
        let card = r#"(
            id: "early_static_land", name: "Early Static Land", face_id: "early_static_land",
            types: ["Land"],
            static_abilities: [(ability_id: "static_01", presentation: Fallback,
                definition: ConditionalSelfModifier(condition: ActivePlayer(players: Controller),
                    add_types: (card_types: [Artifact])))],
        )"#;
        let registry = CardRegistry::from_chunks_and_tokens(&[card], &[]).unwrap();
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            305_004,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        engine.registry = Box::leak(Box::new(registry));
        let source = insert_fixture(&mut engine, 0, "early_static_land", Zone::Battlefield);
        engine.state.command_index = timestamp;
        engine.emit_static_abilities_on_enter(source);
        assert!(engine.characteristics(source).unwrap().has_type("Artifact"));
        (engine, source)
    }

    #[test]
    fn early_layer_source_text_suppression_precedes_static_type_effect() {
        for (static_time, setting_time) in [(1, 2), (2, 1)] {
            let (mut engine, source) = early_layer_static_land_fixture(static_time);
            engine
                .state
                .continuous_effects
                .push(early_layer_type_effect(
                    AffectedScope::Single(source),
                    ContinuousEffectKind::Layer4SetBasicLandType(BasicLandType::Forest),
                    setting_time,
                ));
            let result = engine.characteristics(source).unwrap();
            assert!(result.has_type("Land") && result.has_type("Forest"));
            assert!(!result.has_type("Artifact"), "setting a basic land type removes the generating printed ability before its type effect");
            engine.state.continuous_effects.retain(|effect| {
                !matches!(effect.kind, ContinuousEffectKind::Layer4SetBasicLandType(_))
            });
            assert!(
                engine.characteristics(source).unwrap().has_type("Artifact"),
                "retained static records restore after suppression expires"
            );
        }
    }

    #[test]
    fn early_layer_resolved_basic_land_setting_survives_static_refresh() {
        let (mut engine, source) = early_layer_static_land_fixture(1);
        let mut setter = early_layer_type_effect(
            AffectedScope::Single(source),
            ContinuousEffectKind::Layer4SetBasicLandType(BasicLandType::Forest),
            2,
        );
        setter.source_id = Some(source);
        setter.duration = EffectDuration::WhileSourceOnBattlefield;
        engine.state.continuous_effects.push(setter);
        engine.refresh_source_static_abilities(source);
        assert!(
            engine
                .state
                .continuous_effects
                .iter()
                .any(|effect| effect.source_id == Some(source)
                    && effect.trigger_grant_origin.is_none()
                    && matches!(
                        effect.kind,
                        ContinuousEffectKind::Layer4SetBasicLandType(BasicLandType::Forest)
                    )),
            "an entry-created resolved setter is independent of printed static abilities"
        );
        let result = engine.characteristics(source).unwrap();
        assert!(result.has_type("Forest") && !result.has_type("Artifact"));
        engine.state.continuous_effects.retain(|effect| {
            !matches!(effect.kind, ContinuousEffectKind::Layer4SetBasicLandType(_))
        });
        assert!(
            engine.characteristics(source).unwrap().has_type("Artifact"),
            "refresh during temporary suppression retains the static record for restoration"
        );
    }

    #[test]
    fn early_layer_basic_setting_preserves_nonland_creature_subtypes() {
        for changeling in [true, false] {
            let mut engine = GameEngine::new_with_default_decks(
                tricerules_cards::registry::global(),
                305_005,
                &[0, 1],
                20,
            )
            .unwrap();
            let source = insert_fixture(&mut engine, 0, "dryad_arbor", Zone::Battlefield);
            if changeling {
                let mut values = engine.copiable_values_for(source).unwrap();
                values.face.characteristic_defining_abilities.push(
                    tricerules_card_model::IdentifiedAbility::fallback(
                        "changeling",
                        CharacteristicDefiningAbility::Changeling,
                    )
                    .unwrap(),
                );
                engine
                    .state
                    .objects
                    .get_mut(&source)
                    .unwrap()
                    .copiable_values = Some(values);
            } else {
                engine
                    .state
                    .continuous_effects
                    .push(early_layer_type_effect(
                        AffectedScope::Single(source),
                        ContinuousEffectKind::Layer4AddTypes(TypeLineAddition {
                            all_creature_types: true,
                            ..Default::default()
                        }),
                        1,
                    ));
            }
            engine
                .state
                .continuous_effects
                .push(early_layer_type_effect(
                    AffectedScope::Single(source),
                    ContinuousEffectKind::Layer4SetBasicLandType(BasicLandType::Island),
                    2,
                ));
            let result = engine.characteristics(source).unwrap();
            assert!(
                result.is_creature() && result.has_type("Island") && !result.has_type("Forest")
            );
            assert!(result.all_creature_types,
                "a subtype-only basic-land setting preserves creature types already established in layer 4");
            engine
                .state
                .continuous_effects
                .push(early_layer_type_effect(
                    AffectedScope::Single(source),
                    ContinuousEffectKind::Layer4SetTypeLine(
                        tricerules_card_model::TypeLineReplacement {
                            artifact_types: Vec::new(),
                            card_types: vec![PermanentTypeFilter::Land],
                            creature_types: Vec::new(),
                            land_types: vec![BasicLandType::Forest],
                        },
                    ),
                    3,
                ));
            let result = engine.characteristics(source).unwrap();
            assert!(
                result.has_type("Forest") && !result.is_creature() && !result.all_creature_types,
                "a full type-line replacement removes creature types with their card type"
            );
        }
    }

    #[test]
    fn early_layer_loop_before_independent_addition_retains_later_type() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            305_006,
            &[0, 1],
            20,
        )
        .unwrap();
        insert_fixture(&mut engine, 0, "forest", Zone::Battlefield);
        insert_fixture(&mut engine, 1, "sol_ring", Zone::Battlefield);
        let hybrid = insert_fixture(&mut engine, 0, "darksteel_citadel", Zone::Battlefield);
        engine.state.continuous_effects.extend([
            early_layer_type_effect(
                early_layer_type_scope(PermanentTypeFilter::Land),
                ContinuousEffectKind::Layer4SetTypeLine(
                    tricerules_card_model::TypeLineReplacement {
                        artifact_types: Vec::new(),
                        card_types: vec![PermanentTypeFilter::Artifact],
                        creature_types: Vec::new(),
                        land_types: Vec::new(),
                    },
                ),
                1,
            ),
            early_layer_type_effect(
                early_layer_type_scope(PermanentTypeFilter::Artifact),
                ContinuousEffectKind::Layer4SetTypeLine(
                    tricerules_card_model::TypeLineReplacement {
                        artifact_types: Vec::new(),
                        card_types: vec![PermanentTypeFilter::Land],
                        creature_types: Vec::new(),
                        land_types: Vec::new(),
                    },
                ),
                2,
            ),
            early_layer_type_effect(
                AffectedScope::Single(hybrid),
                ContinuousEffectKind::Layer4AddTypes(TypeLineAddition {
                    card_types: vec![PermanentTypeFilter::Enchantment],
                    ..Default::default()
                }),
                3,
            ),
        ]);
        assert_eq!(
            engine.characteristics(hybrid).unwrap().types,
            ["Land", "Enchantment"],
            "an available earlier loop precedes an independent later type addition"
        );
    }

    #[test]
    fn early_layer_unstarted_static_keyword_is_suppressed_and_restored() {
        let card = r#"(
            id: "early_static_land", name: "Early Static Land", face_id: "early_static_land",
            types: ["Land"],
            static_abilities: [(ability_id: "static_01", presentation: Fallback,
                definition: ConditionalSelfModifier(condition: ActivePlayer(players: Controller),
                    keywords: [Flying]))],
        )"#;
        let registry = CardRegistry::from_chunks_and_tokens(&[card], &[]).unwrap();
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            305_007,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        engine.registry = Box::leak(Box::new(registry));
        let source = insert_fixture(&mut engine, 0, "early_static_land", Zone::Battlefield);
        engine.emit_static_abilities_on_enter(source);
        assert!(engine
            .characteristics(source)
            .unwrap()
            .has_keyword(Keyword::Flying));
        engine
            .state
            .continuous_effects
            .push(early_layer_type_effect(
                AffectedScope::Single(source),
                ContinuousEffectKind::Layer4SetBasicLandType(BasicLandType::Forest),
                2,
            ));
        engine.refresh_source_static_abilities(source);
        assert!(
            !engine
                .characteristics(source)
                .unwrap()
                .has_keyword(Keyword::Flying),
            "an unstarted layer-6 static component loses its generating printed ability in layer 4"
        );
        engine.state.continuous_effects.retain(|effect| {
            !matches!(effect.kind, ContinuousEffectKind::Layer4SetBasicLandType(_))
        });
        assert!(engine
            .characteristics(source)
            .unwrap()
            .has_keyword(Keyword::Flying));
    }

    #[test]
    fn early_layer_world_count_reads_evolving_nonrecursive_snapshot() {
        let first = r#"(
            id: "early_artifact", name: "Early Artifact", face_id: "early_artifact",
            types: ["Creature"], power: 1, toughness: 1,
            static_abilities: [(ability_id: "static_01", presentation: Fallback,
                definition: ConditionalSelfModifier(
                    condition: Quantity(count: BattlefieldPermanents(filter: (controllers: All, matching: (kind: AnyPermanent, permanent_types: [Land]))), min: Some(1)), add_types: (card_types: [Artifact])))],
        )"#;
        let second = first
            .replace("early_artifact", "early_enchantment")
            .replace("Early Artifact", "Early Enchantment")
            .replace("[Artifact]", "[Enchantment]");
        let third = r#"(id: "early_creature", name: "Early Creature", face_id: "early_creature",
            types: ["Creature"], power: 1, toughness: 1)"#;
        let registry = CardRegistry::from_chunks_and_tokens(&[first, &second, third], &[]).unwrap();
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            305_008,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        engine.registry = Box::leak(Box::new(registry));
        let a = insert_fixture(&mut engine, 0, "early_artifact", Zone::Battlefield);
        let b = insert_fixture(&mut engine, 1, "early_enchantment", Zone::Battlefield);
        let c = insert_fixture(&mut engine, 0, "early_creature", Zone::Battlefield);
        engine.emit_static_abilities_on_enter(a);
        engine.emit_static_abilities_on_enter(b);
        assert!(!engine.characteristics(a).unwrap().has_type("Artifact"));
        assert!(!engine.characteristics(b).unwrap().has_type("Enchantment"));
        engine
            .state
            .continuous_effects
            .push(early_layer_type_effect(
                AffectedScope::Single(c),
                ContinuousEffectKind::Layer4SetTypeLine(
                    tricerules_card_model::TypeLineReplacement {
                        artifact_types: Vec::new(),
                        card_types: vec![PermanentTypeFilter::Land],
                        creature_types: Vec::new(),
                        land_types: Vec::new(),
                    },
                ),
                10,
            ));
        for order in [[a, b], [b, a]] {
            for oid in order {
                assert!(engine.characteristics(oid).unwrap().has_type(if oid == a {
                    "Artifact"
                } else {
                    "Enchantment"
                }));
            }
        }
        engine.state.players[0].battlefield.retain(|&oid| oid != c);
        engine.state.objects.get_mut(&c).unwrap().zone = Zone::Hand;
        assert!(
            engine.characteristics(c).unwrap().has_type("Land"),
            "a queried hand object still has its single-object effect"
        );
        assert!(
            !engine.characteristics(a).unwrap().has_type("Artifact"),
            "query-only hand objects never enter battlefield counts"
        );
        assert!(!engine.characteristics(b).unwrap().has_type("Enchantment"));
        engine
            .state
            .continuous_effects
            .retain(|effect| !matches!(effect.kind, ContinuousEffectKind::Layer4SetTypeLine(_)));
        engine.state.objects.get_mut(&c).unwrap().zone = Zone::Battlefield;
        engine.state.players[0].battlefield.push(c);
        assert!(!engine.characteristics(a).unwrap().has_type("Artifact"));
        assert!(!engine.characteristics(b).unwrap().has_type("Enchantment"));
    }

    #[test]
    fn early_layer_printed_ability_readers_share_type_setting_suppression() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            305_009,
            &[0, 1],
            20,
        )
        .unwrap();
        let mana = insert_fixture(&mut engine, 0, "sol_ring", Zone::Battlefield);
        let trigger = insert_fixture(&mut engine, 0, "psychosis_crawler", Zone::Battlefield);
        let counter_lock = insert_fixture(&mut engine, 0, "tatterkite", Zone::Battlefield);
        let forge = insert_fixture(&mut engine, 0, "darksteel_forge", Zone::Battlefield);
        let recipient = insert_fixture(&mut engine, 1, "sol_ring", Zone::Battlefield);
        // The forge grants only to its controller; keep a separate unsuppressed artifact there.
        engine
            .state
            .objects
            .get_mut(&recipient)
            .unwrap()
            .base_controller = 0;
        engine.state.objects.get_mut(&recipient).unwrap().controller = 0;
        engine.emit_static_abilities_on_enter(forge);
        engine.reconcile_activated_ability_slots();
        assert!(!engine.effective_activated_abilities(mana).is_empty());
        assert!(!engine
            .effective_triggered_abilities(trigger, "psychosis_crawler", 0)
            .is_empty());
        assert!(!engine.can_receive_counters(counter_lock));
        assert!(engine
            .characteristics(recipient)
            .unwrap()
            .has_keyword(Keyword::Indestructible));
        assert!(engine.effective_power(trigger).unwrap() > 0);
        for oid in [mana, trigger, counter_lock, forge] {
            engine
                .state
                .continuous_effects
                .push(early_layer_type_effect(
                    AffectedScope::Single(oid),
                    ContinuousEffectKind::Layer4SetTypeLine(
                        tricerules_card_model::TypeLineReplacement {
                            artifact_types: Vec::new(),
                            card_types: vec![PermanentTypeFilter::Land],
                            creature_types: Vec::new(),
                            land_types: vec![BasicLandType::Forest],
                        },
                    ),
                    5,
                ));
        }
        let mana_abilities = engine.effective_activated_abilities(mana);
        assert_eq!(mana_abilities.len(), 1);
        assert!(
            mana_abilities[0].definition.intrinsic_land_mana,
            "the printed ability disappears; the resulting Forest derives its own mana ability"
        );
        assert_eq!(
            mana_abilities[0].definition.mana_options(),
            Some(&vec![BasicLandType::Forest.mana()])
        );
        assert!(
            engine
                .effective_triggered_abilities(trigger, "psychosis_crawler", 0)
                .is_empty(),
            "printed damage trigger disappears"
        );
        assert!(
            engine.can_receive_counters(counter_lock),
            "printed static prohibition disappears"
        );
        assert!(engine.active_static_ability_definitions(forge).is_empty());
        assert!(
            !engine
                .characteristics(recipient)
                .unwrap()
                .has_keyword(Keyword::Indestructible),
            "one-layer global grant loses its printed source"
        );
        assert_eq!(
            engine.effective_power(trigger),
            None,
            "a noncreature no longer applies its printed power CDA"
        );
        engine
            .state
            .continuous_effects
            .retain(|effect| !matches!(effect.kind, ContinuousEffectKind::Layer4SetTypeLine(_)));
        assert!(!engine.effective_activated_abilities(mana).is_empty());
        assert!(!engine
            .effective_triggered_abilities(trigger, "psychosis_crawler", 0)
            .is_empty());
        assert!(!engine.can_receive_counters(counter_lock));
        assert!(engine
            .characteristics(recipient)
            .unwrap()
            .has_keyword(Keyword::Indestructible));
        assert!(engine.effective_power(trigger).unwrap() > 0);
    }

    #[test]
    fn early_layer_life_prohibition_tracks_printed_text_restoration() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            305_011,
            &[0, 1],
            20,
        )
        .unwrap();
        let source = insert_fixture(&mut engine, 0, "giant_cindermaw", Zone::Battlefield);
        assert!(!engine.can_player_gain_life(1));
        engine
            .state
            .continuous_effects
            .push(early_layer_type_effect(
                AffectedScope::Single(source),
                ContinuousEffectKind::Layer4SetTypeLine(
                    tricerules_card_model::TypeLineReplacement {
                        artifact_types: Vec::new(),
                        card_types: vec![PermanentTypeFilter::Land],
                        creature_types: Vec::new(),
                        land_types: vec![BasicLandType::Forest],
                    },
                ),
                5,
            ));
        assert!(
            engine.can_player_gain_life(1),
            "printed life-gain prohibition disappears"
        );
        engine.state.continuous_effects.clear();
        assert!(!engine.can_player_gain_life(1));
    }

    #[test]
    fn early_layer_hand_rules_track_printed_text_restoration() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            305_012,
            &[0, 1],
            20,
        )
        .unwrap();
        let vessel = insert_fixture(&mut engine, 0, "thought_vessel", Zone::Battlefield);
        let library = insert_fixture(&mut engine, 0, "library_of_leng", Zone::Battlefield);
        assert_eq!(engine.maximum_hand_size(0), usize::MAX);
        assert!(engine.has_discard_library_replacement(0));
        for oid in [vessel, library] {
            engine
                .state
                .continuous_effects
                .push(early_layer_type_effect(
                    AffectedScope::Single(oid),
                    ContinuousEffectKind::Layer4SetTypeLine(
                        tricerules_card_model::TypeLineReplacement {
                            artifact_types: Vec::new(),
                            card_types: vec![PermanentTypeFilter::Land],
                            creature_types: Vec::new(),
                            land_types: vec![BasicLandType::Forest],
                        },
                    ),
                    5,
                ));
        }
        assert_eq!(engine.maximum_hand_size(0), 7);
        assert!(!engine.has_discard_library_replacement(0));
        engine.state.continuous_effects.clear();
        assert_eq!(engine.maximum_hand_size(0), usize::MAX);
        assert!(engine.has_discard_library_replacement(0));
    }

    #[test]
    fn early_layer_live_land_subtype_static_tracks_scope_source_and_incarnation() {
        let source_card = r#"(id: "type_addition_source", name: "Type Addition Source", face_id: "type_addition_source",
            supertypes: ["Legendary"], types: ["Land"],
            static_abilities: [(ability_id: "static_01", presentation: Fallback,
                definition: AddTypesToPermanents(filter: (kind: AnyPermanent, permanent_types: [Land]),
                    addition: (land_types: [Forest])))])"#;
        let island_card = r#"(id: "type_addition_island", name: "Type Addition Island", face_id: "type_addition_island", types: ["Land", "Island"])"#;
        let creature_card = r#"(id: "type_addition_creature", name: "Type Addition Creature", face_id: "type_addition_creature", types: ["Creature"], power: 2, toughness: 2)"#;
        for setting_time in [0, 5] {
            let registry = CardRegistry::from_chunks_and_tokens(
                &[source_card, island_card, creature_card],
                &[],
            )
            .unwrap();
            let mut engine = GameEngine::new(
                tricerules_cards::registry::global(),
                305_013,
                &[0, 1],
                20,
                None,
                true,
            )
            .unwrap();
            engine.registry = Box::leak(Box::new(registry));
            let source = insert_fixture(&mut engine, 0, "type_addition_source", Zone::Battlefield);
            let opponent_land =
                insert_fixture(&mut engine, 1, "type_addition_island", Zone::Battlefield);
            let creature =
                insert_fixture(&mut engine, 1, "type_addition_creature", Zone::Battlefield);
            let hand = insert_fixture(&mut engine, 0, "type_addition_island", Zone::Hand);
            let graveyard = insert_fixture(&mut engine, 1, "type_addition_island", Zone::Graveyard);
            engine.state.command_index = 1;
            engine.emit_static_abilities_on_enter(source);
            assert!(engine.characteristics(source).unwrap().has_type("Forest"));
            let result = engine.characteristics(opponent_land).unwrap();
            assert!(result.has_type("Island") && result.has_type("Forest"));
            for oid in [creature, hand, graveyard] {
                assert!(!engine.characteristics(oid).unwrap().has_type("Forest"));
            }
            engine
                .state
                .continuous_effects
                .push(early_layer_type_effect(
                    AffectedScope::Single(creature),
                    ContinuousEffectKind::Layer4SetTypeLine(
                        tricerules_card_model::TypeLineReplacement {
                            artifact_types: Vec::new(),
                            card_types: vec![PermanentTypeFilter::Land],
                            creature_types: Vec::new(),
                            land_types: Vec::new(),
                        },
                    ),
                    3,
                ));
            assert!(
                engine.characteristics(creature).unwrap().has_type("Forest"),
                "an older global scope observes new lands"
            );
            engine
                .state
                .continuous_effects
                .push(early_layer_type_effect(
                    AffectedScope::Single(source),
                    ContinuousEffectKind::Layer4SetTypeLine(
                        tricerules_card_model::TypeLineReplacement {
                            artifact_types: Vec::new(),
                            card_types: vec![PermanentTypeFilter::Land],
                            creature_types: Vec::new(),
                            land_types: vec![BasicLandType::Swamp],
                        },
                    ),
                    setting_time,
                ));
            assert!(
                !engine
                    .characteristics(opponent_land)
                    .unwrap()
                    .has_type("Forest"),
                "printed-source suppression precedes its global effect in either timestamp order"
            );
            assert!(!engine.characteristics(creature).unwrap().has_type("Forest"));
            engine.state.continuous_effects.retain(|effect| {
                !(effect.affected == AffectedScope::Single(source)
                    && matches!(effect.kind, ContinuousEffectKind::Layer4SetTypeLine(_)))
            });
            assert!(engine
                .characteristics(opponent_land)
                .unwrap()
                .has_type("Forest"));
            *engine
                .state
                .zone_change_generation
                .entry(source)
                .or_default() += 1;
            assert!(
                !engine
                    .characteristics(opponent_land)
                    .unwrap()
                    .has_type("Forest"),
                "a static effect cannot bind to a later source incarnation"
            );
            engine.refresh_source_static_abilities(source);
            assert!(engine
                .characteristics(opponent_land)
                .unwrap()
                .has_type("Forest"));
        }
    }

    #[test]
    fn static_opponent_comparisons_support_live_life_and_hand_values() {
        fn holds(engine: &GameEngine, metric: PlayerComparisonMetric) -> bool {
            let queried_oid = engine.state.players[0].library[0];
            let queried = engine
                .characteristics(queried_oid)
                .expect("library object characteristics");
            CharacteristicsEvaluator::new(&engine.state, engine.registry)
                .characteristic_condition_holds(
                    &GameCondition::ForPlayers {
                        players: ConditionPlayerSet::Relative(RelativePlayerSet::Opponents),
                        quantifier: PlayerQuantifier::Any,
                        predicate: PlayerPredicate::HasMoreThanController { metric },
                    },
                    queried_oid,
                    engine.state.players[0].id,
                    queried_oid,
                    &queried,
                )
        }

        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            490_105,
            &[0, 1],
            20,
        )
        .expect("new engine");
        assert!(!holds(&engine, PlayerComparisonMetric::LifeTotal));
        engine.state.players[1].life += 1;
        assert!(holds(&engine, PlayerComparisonMetric::LifeTotal));
        engine.state.players[1].life -= 1;

        assert!(!holds(&engine, PlayerComparisonMetric::HandSize));
        let drawn = engine.state.players[1]
            .library
            .pop_front()
            .expect("card to move into the opponent hand");
        engine.state.players[1].hand.push(drawn);
        engine
            .state
            .objects
            .get_mut(&drawn)
            .expect("drawn card")
            .zone = Zone::Hand;
        assert!(holds(&engine, PlayerComparisonMetric::HandSize));
        engine.state.players[1].has_lost = true;
        assert!(!holds(&engine, PlayerComparisonMetric::HandSize));
    }

    #[test]
    fn static_player_counts_compare_each_opponent_strictly_and_skip_departed_players() {
        fn count(engine: &GameEngine, predicate: PlayerPredicate) -> i64 {
            let queried_oid = engine.state.players[0].library[0];
            let queried = engine
                .characteristics(queried_oid)
                .expect("library object characteristics");
            let evaluator = CharacteristicsEvaluator::new(&engine.state, engine.registry);
            let view = evaluator.evaluate_early_layers(queried_oid, true);
            evaluator
                .static_condition_quantity(
                    &CountExpression::PlayersMatching {
                        players: RelativePlayerSet::Opponents,
                        predicate,
                    },
                    ConditionContext {
                        controller: engine.state.players[0].id,
                        source_object_id: queried_oid,
                        source_zone_change: 0,
                        resolving_spell_id: None,
                        stack_item: None,
                        previous_effect_result: None,
                    },
                    view.as_ref(),
                    queried_oid,
                    &queried,
                )
                .expect("a public player count")
        }
        let fewer_life = PlayerPredicate::HasFewerThanController {
            metric: PlayerComparisonMetric::LifeTotal,
        };
        let more_life = PlayerPredicate::HasMoreThanController {
            metric: PlayerComparisonMetric::LifeTotal,
        };

        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            560_501,
            &[0, 1, 2],
            20,
            None,
            true,
        )
        .expect("three-player engine");
        assert_eq!(
            count(&engine, fewer_life),
            0,
            "ties are neither fewer nor more"
        );
        assert_eq!(count(&engine, more_life), 0);
        engine.state.players[1].life = 19;
        engine.state.players[2].life = 18;
        assert_eq!(count(&engine, fewer_life), 2);
        assert_eq!(count(&engine, more_life), 0);
        engine.state.players[2].life = 25;
        assert_eq!(count(&engine, fewer_life), 1);
        assert_eq!(count(&engine, more_life), 1);
        engine.state.players[2].has_lost = true;
        assert_eq!(count(&engine, more_life), 0, "CR 800.4a");
    }

    #[test]
    fn static_most_and_fewest_include_ties_and_skip_departed_players() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            561_501,
            &[0, 1, 2],
            20,
            None,
            true,
        )
        .expect("three-player engine");
        let holds = |engine: &GameEngine, predicate: PlayerPredicate, player: usize| {
            let player = &engine.state.players[player];
            super::super::history::player_predicate_holds(
                &engine.state,
                predicate,
                player,
                engine.state.players[0].id,
                |player_id, metric| {
                    let player = engine
                        .state
                        .players
                        .iter()
                        .find(|player| player.id == player_id && !player.has_lost)?;
                    (metric == PlayerComparisonMetric::LifeTotal).then_some(i64::from(player.life))
                },
            )
        };
        let most = PlayerPredicate::HasMost {
            metric: PlayerComparisonMetric::LifeTotal,
        };
        let fewest = PlayerPredicate::HasFewest {
            metric: PlayerComparisonMetric::LifeTotal,
        };
        assert!((0..3).all(|player| holds(&engine, most, player) && holds(&engine, fewest, player)));
        engine.state.players[1].life = 25;
        engine.state.players[2].life = 15;
        assert_eq!(
            (0..3)
                .map(|player| holds(&engine, most, player))
                .collect::<Vec<_>>(),
            [false, true, false]
        );
        assert_eq!(
            (0..3)
                .map(|player| holds(&engine, fewest, player))
                .collect::<Vec<_>>(),
            [false, false, true]
        );
        engine.state.players[1].has_lost = true;
        assert!(
            holds(&engine, most, 0),
            "a departed player's total no longer counts"
        );
    }

    fn install_changeling_face(engine: &mut GameEngine, face_down: bool) -> ObjectId {
        let oid = engine.state.players[0].library[0];
        let mut face = engine
            .registry
            .get("cavalry_drillmaster")
            .expect("Cavalry Drillmaster definition")
            .primary_face()
            .clone();
        face.characteristic_defining_abilities =
            vec![tricerules_card_model::IdentifiedAbility::fallback(
                "characteristic_01",
                CharacteristicDefiningAbility::Changeling,
            )
            .unwrap()];
        let object = engine.state.objects.get_mut(&oid).expect("library object");
        object.zone = Zone::Battlefield;
        object.face_down = face_down;
        object.copiable_values = Some(CopiableValues {
            prototyped: false,
            source_card_id: "cavalry_drillmaster".into(),
            source_face_index: 0,
            face,
            room_faces: None,
            display_name: "Cavalry Drillmaster".into(),
        });
        engine.state.players[0].battlefield.push(oid);
        oid
    }

    #[test]
    fn color_defining_cda_sets_base_color_before_layer_five_effects() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            903_401,
            &[0, 1],
            20,
        )
        .expect("new engine");
        let oid = engine.state.players[0].library[0];
        let mut face = engine
            .registry
            .get("grizzly_bears")
            .expect("Grizzly Bears definition")
            .primary_face()
            .clone();
        face.characteristic_defining_abilities =
            vec![tricerules_card_model::IdentifiedAbility::fallback(
                "defines_colors",
                CharacteristicDefiningAbility::DefinesColors {
                    colors: vec![Color::Blue, Color::White],
                },
            )
            .unwrap()];
        let object = engine.state.objects.get_mut(&oid).expect("library object");
        object.zone = Zone::Battlefield;
        object.copiable_values = Some(CopiableValues {
            prototyped: false,
            source_card_id: "grizzly_bears".into(),
            source_face_index: 0,
            face,
            room_faces: None,
            display_name: "Grizzly Bears with a color CDA".into(),
        });
        engine.state.players[0].battlefield.push(oid);

        assert_eq!(
            engine.characteristics(oid).expect("characteristics").colors,
            vec![Color::Blue, Color::White]
        );
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(oid),
            kind: ContinuousEffectKind::Layer5SetColors(vec![Color::Red]),
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 0,
        });
        assert_eq!(
            engine
                .characteristics(oid)
                .expect("characteristics after layer 5")
                .colors,
            vec![Color::Red]
        );
    }

    #[test]
    fn devoid_remains_applied_after_layer_six_ability_removal() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            903_402,
            &[0, 1],
            20,
        )
        .expect("new engine");
        let oid = engine.state.players[0].library[0];
        let mut face = engine
            .registry
            .get("spyglass_siren")
            .expect("Spyglass Siren definition")
            .primary_face()
            .clone();
        face.characteristic_defining_abilities =
            vec![tricerules_card_model::IdentifiedAbility::fallback(
                "devoid",
                CharacteristicDefiningAbility::Devoid,
            )
            .unwrap()];
        let object = engine.state.objects.get_mut(&oid).expect("library object");
        object.zone = Zone::Battlefield;
        object.copiable_values = Some(CopiableValues {
            prototyped: false,
            source_card_id: "spyglass_siren".into(),
            source_face_index: 0,
            face,
            room_faces: None,
            display_name: "Spyglass Siren with Devoid".into(),
        });
        engine.state.players[0].battlefield.push(oid);
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(oid),
            kind: ContinuousEffectKind::Layer6RemoveAllAbilities,
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 0,
        });

        let characteristics = engine.characteristics(oid).expect("characteristics");
        assert!(characteristics.colors.is_empty());
        assert!(!characteristics.has_keyword(Keyword::Flying));

        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(oid),
            kind: ContinuousEffectKind::Layer5SetColors(vec![Color::Red]),
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 1,
        });
        assert_eq!(
            engine
                .characteristics(oid)
                .expect("characteristics after layer 5")
                .colors,
            vec![Color::Red]
        );
    }

    #[test]
    fn changeling_is_a_layer_4_cda_and_type_setting_overwrites_it() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            154_001,
            &[0, 1],
            20,
        )
        .expect("new engine");
        let oid = install_changeling_face(&mut engine, false);

        let characteristics = engine.characteristics(oid).expect("changeling");
        assert!(characteristics.all_creature_types);
        assert!(characteristics.has_type("Goblin"));
        assert!(!characteristics.has_type("Forest"));

        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(oid),
            kind: ContinuousEffectKind::Layer4SetCreatureTypes(vec!["Frog".into()]),
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 1,
        });

        let characteristics = engine.characteristics(oid).expect("type-set changeling");
        assert!(!characteristics.all_creature_types);
        assert!(characteristics.has_type("Frog"));
        assert!(!characteristics.has_type("Goblin"));
        assert!(characteristics.has_type("Creature"));

        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(oid),
            kind: ContinuousEffectKind::Layer4SetCreatureTypes(Vec::new()),
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 2,
        });
        let characteristics = engine
            .characteristics(oid)
            .expect("Changeling with no creature types");
        assert!(!characteristics.all_creature_types);
        assert!(!characteristics.has_type("Frog"));
        assert!(!characteristics.has_type("Goblin"));
        assert!(characteristics.has_type("Creature"));
    }

    #[test]
    fn ability_removal_keeps_changeling_types_but_face_down_values_do_not() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            154_002,
            &[0, 1],
            20,
        )
        .expect("new engine");
        let oid = install_changeling_face(&mut engine, false);
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(oid),
            kind: ContinuousEffectKind::Layer6RemoveAllAbilities,
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 1,
        });
        assert!(engine
            .characteristics(oid)
            .expect("ability-removed changeling")
            .has_type("Elf"));

        engine
            .state
            .objects
            .get_mut(&oid)
            .expect("changeling")
            .face_down = true;
        let face_down = engine.characteristics(oid).expect("face-down changeling");
        assert!(!face_down.all_creature_types);
        assert!(!face_down.has_type("Elf"));
    }

    #[test]
    fn layer_4_additions_are_ordered_deduplicated_and_feed_later_scopes() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            81_003,
            &[0, 1],
            20,
        )
        .expect("new engine");
        let oid = engine.state.next_object_id;
        engine.state.next_object_id += 1;
        engine.state.objects.insert(
            oid,
            GameObject {
                prototyped: false,
                id: oid,
                owner: 0,
                base_controller: 0,
                controller: 0,
                card_id: "cavalry_drillmaster".to_string(),
                token_origin: None,
                token_faces: None,
                copiable_values: None,
                copy_revision: 0,
                active_copy_occurrence: None,
                zone: Zone::Battlefield,
                tapped: false,
                summoning_sick: false,
                power: Some(2),
                toughness: Some(2),
                damage: 0,
                deathtouch_damage: false,
                counters: BTreeMap::new(),
                counter_timestamps: BTreeMap::new(),
                attached_to: None,
                regeneration_shields: 0,
                face_up_index: 0,
                face_down: false,
                face_down_effect: None,
                phase_status: None,
            },
        );
        engine.state.players[0].battlefield.push(oid);
        engine.state.continuous_effects.extend([
            ContinuousEffect {
                trigger_grant_origin: None,
                source_id: None,
                affected: AffectedScope::Single(oid),
                kind: ContinuousEffectKind::Layer4AddTypes(TypeLineAddition {
                    all_creature_types: false,
                    artifact_types: Vec::new(),
                    land_types: Vec::new(),
                    card_types: vec![PermanentTypeFilter::Artifact],
                    creature_types: vec!["Knight".to_string()],
                }),
                condition: None,
                duration: EffectDuration::UntilEndOfTurn,
                timestamp: 2,
            },
            ContinuousEffect {
                trigger_grant_origin: None,
                source_id: None,
                affected: AffectedScope::Single(oid),
                kind: ContinuousEffectKind::Layer4AddTypes(TypeLineAddition {
                    all_creature_types: false,
                    artifact_types: Vec::new(),
                    land_types: Vec::new(),
                    card_types: vec![PermanentTypeFilter::Enchantment],
                    creature_types: vec!["Knight".to_string()],
                }),
                condition: None,
                duration: EffectDuration::UntilEndOfTurn,
                timestamp: 1,
            },
            ContinuousEffect {
                trigger_grant_origin: None,
                source_id: None,
                affected: AffectedScope::Single(oid),
                kind: ContinuousEffectKind::Layer4AddTypes(TypeLineAddition {
                    all_creature_types: false,
                    artifact_types: Vec::new(),
                    land_types: Vec::new(),
                    card_types: vec![PermanentTypeFilter::Artifact],
                    creature_types: vec!["Knight".to_string()],
                }),
                condition: None,
                duration: EffectDuration::UntilEndOfTurn,
                timestamp: 2,
            },
            ContinuousEffect {
                trigger_grant_origin: None,
                source_id: None,
                affected: AffectedScope::CreaturesMatching {
                    reference_player: 0,
                    filter: CreatureScopeFilter {
                        matching: Box::new(tricerules_card_model::primitives::ObjectFilter {
                            kind: tricerules_card_model::primitives::TargetKind::Creature,
                            required_subtypes: vec!["Knight".to_string()],
                            ..Default::default()
                        }),
                        ..CreatureScopeFilter::default()
                    },
                    exclude: None,
                },
                kind: ContinuousEffectKind::PtModify {
                    delta_power: 1,
                    delta_toughness: 1,
                },
                condition: None,
                duration: EffectDuration::UntilEndOfTurn,
                timestamp: 3,
            },
        ]);

        let characteristics = engine.characteristics(oid).expect("bear characteristics");
        assert_eq!(
            characteristics.types,
            vec!["Creature", "Human", "Knight", "Enchantment", "Artifact"]
        );
        assert_eq!(
            characteristics
                .types
                .iter()
                .filter(|value| value.as_str() == "Knight")
                .count(),
            1
        );
        assert_eq!(engine.effective_power(oid), Some(3));
        assert_eq!(engine.effective_toughness(oid), Some(3));
    }

    #[test]
    fn one_snapshot_applies_types_colors_layer_6_and_layer_7() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            613,
            &[0, 1],
            20,
        )
        .expect("new engine");
        let oid = engine.state.next_object_id;
        engine.state.next_object_id += 1;
        engine.state.objects.insert(
            oid,
            GameObject {
                prototyped: false,
                id: oid,
                owner: 0,
                base_controller: 0,
                controller: 0,
                card_id: "grizzly_bears".to_string(),
                token_origin: None,
                token_faces: None,
                copiable_values: None,
                copy_revision: 0,
                active_copy_occurrence: None,
                zone: Zone::Battlefield,
                tapped: false,
                summoning_sick: false,
                power: Some(2),
                toughness: Some(2),
                damage: 0,
                deathtouch_damage: false,
                counters: BTreeMap::from([(CounterKind::PlusOnePlusOne, 1)]),
                counter_timestamps: BTreeMap::from([(CounterKind::PlusOnePlusOne, 0)]),
                attached_to: None,
                regeneration_shields: 0,
                face_up_index: 0,
                face_down: false,
                face_down_effect: None,
                phase_status: None,
            },
        );
        engine.state.continuous_effects.extend([
            ContinuousEffect {
                trigger_grant_origin: None,
                source_id: None,
                affected: AffectedScope::AllCreatures,
                kind: ContinuousEffectKind::PtModify {
                    delta_power: 2,
                    delta_toughness: 1,
                },
                condition: None,
                duration: EffectDuration::UntilEndOfTurn,
                timestamp: 2,
            },
            ContinuousEffect {
                trigger_grant_origin: None,
                source_id: None,
                affected: AffectedScope::AllCreatures,
                kind: ContinuousEffectKind::Layer6AddKeyword(Keyword::Haste),
                condition: None,
                duration: EffectDuration::UntilEndOfTurn,
                timestamp: 1,
            },
        ]);

        let characteristics = engine.characteristics(oid).expect("characteristics");
        assert_eq!(characteristics.controller, 0);
        assert!(characteristics.is_creature());
        assert!(characteristics.types.contains(&"Bear".to_string()));
        assert_eq!(characteristics.colors, vec![Color::Green]);
        assert!(characteristics.has_keyword(Keyword::Haste));
        assert_eq!(characteristics.power, Some(5));
        assert_eq!(characteristics.toughness, Some(4));
    }

    #[test]
    fn layer_2_control_changes_the_derived_controller() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            614,
            &[0, 1],
            20,
        )
        .expect("new engine");
        let oid = engine.state.next_object_id;
        engine.state.next_object_id += 1;
        engine.state.objects.insert(
            oid,
            GameObject {
                prototyped: false,
                id: oid,
                owner: 0,
                base_controller: 0,
                controller: 0,
                card_id: "grizzly_bears".to_string(),
                token_origin: None,
                token_faces: None,
                copiable_values: None,
                copy_revision: 0,
                active_copy_occurrence: None,
                zone: Zone::Battlefield,
                tapped: false,
                summoning_sick: false,
                power: Some(2),
                toughness: Some(2),
                damage: 0,
                deathtouch_damage: false,
                counters: BTreeMap::new(),
                counter_timestamps: BTreeMap::new(),
                attached_to: None,
                regeneration_shields: 0,
                face_up_index: 0,
                face_down: false,
                face_down_effect: None,
                phase_status: None,
            },
        );
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(oid),
            kind: ContinuousEffectKind::Layer2Control {
                controller: ControllerReference::Fixed(1),
            },
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 0,
        });

        assert_eq!(
            engine
                .characteristics(oid)
                .expect("characteristics")
                .controller,
            1
        );
    }

    #[test]
    fn source_controller_dependency_is_evaluated_before_attached_control() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            615,
            &[0, 1],
            20,
        )
        .expect("new engine");
        let make_object = |id, owner, attached_to| GameObject {
            prototyped: false,
            id,
            owner,
            base_controller: owner,
            controller: owner,
            card_id: "grizzly_bears".to_string(),
            token_origin: None,
            token_faces: None,
            copiable_values: None,
            copy_revision: 0,
            active_copy_occurrence: None,
            zone: Zone::Battlefield,
            tapped: false,
            summoning_sick: false,
            power: Some(2),
            toughness: Some(2),
            damage: 0,
            deathtouch_damage: false,
            counters: BTreeMap::new(),
            counter_timestamps: BTreeMap::new(),
            attached_to,
            regeneration_shields: 0,
            face_up_index: 0,
            face_down: false,
            face_down_effect: None,
            phase_status: None,
        };
        let target = engine.state.next_object_id;
        let control_aura = target + 1;
        let aura_thief = target + 2;
        engine.state.next_object_id += 3;
        engine
            .state
            .objects
            .insert(target, make_object(target, 0, None));
        engine.state.objects.insert(
            control_aura,
            make_object(control_aura, 0, Some(AttachmentRecipient::Object(target))),
        );
        engine.state.objects.insert(
            aura_thief,
            make_object(
                aura_thief,
                1,
                Some(AttachmentRecipient::Object(control_aura)),
            ),
        );
        engine.state.continuous_effects.extend([
            ContinuousEffect {
                trigger_grant_origin: None,
                source_id: Some(control_aura),
                affected: AffectedScope::AttachedTo(control_aura),
                kind: ContinuousEffectKind::Layer2Control {
                    controller: ControllerReference::SourceController,
                },
                condition: None,
                duration: EffectDuration::WhileSourceOnBattlefield,
                timestamp: 1,
            },
            ContinuousEffect {
                trigger_grant_origin: None,
                source_id: Some(aura_thief),
                affected: AffectedScope::AttachedTo(aura_thief),
                kind: ContinuousEffectKind::Layer2Control {
                    controller: ControllerReference::SourceController,
                },
                condition: None,
                duration: EffectDuration::WhileSourceOnBattlefield,
                timestamp: 2,
            },
        ]);

        assert_eq!(engine.controller_of(control_aura), Some(1));
        assert_eq!(engine.controller_of(target), Some(1));
    }

    #[test]
    fn later_layer_2_effect_wins_and_earlier_effect_resumes() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            616,
            &[0, 1],
            20,
        )
        .expect("new engine");
        let oid = engine.state.next_object_id;
        engine.state.next_object_id += 1;
        engine.state.objects.insert(
            oid,
            GameObject {
                prototyped: false,
                id: oid,
                owner: 0,
                base_controller: 0,
                controller: 0,
                card_id: "grizzly_bears".to_string(),
                token_origin: None,
                token_faces: None,
                copiable_values: None,
                copy_revision: 0,
                active_copy_occurrence: None,
                zone: Zone::Battlefield,
                tapped: false,
                summoning_sick: false,
                power: Some(2),
                toughness: Some(2),
                damage: 0,
                deathtouch_damage: false,
                counters: BTreeMap::new(),
                counter_timestamps: BTreeMap::new(),
                attached_to: None,
                regeneration_shields: 0,
                face_up_index: 0,
                face_down: false,
                face_down_effect: None,
                phase_status: None,
            },
        );
        for (timestamp, controller) in [(1, 1), (2, 0)] {
            engine.state.continuous_effects.push(ContinuousEffect {
                trigger_grant_origin: None,
                source_id: None,
                affected: AffectedScope::Single(oid),
                kind: ContinuousEffectKind::Layer2Control {
                    controller: ControllerReference::Fixed(controller),
                },
                condition: None,
                duration: EffectDuration::UntilEndOfTurn,
                timestamp,
            });
        }
        assert_eq!(engine.controller_of(oid), Some(0));
        engine.state.continuous_effects.pop();
        assert_eq!(engine.controller_of(oid), Some(1));
    }

    #[test]
    fn issue_75_static_opponent_scope_tracks_the_sources_current_controller() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            75_003,
            &[0, 1],
            20,
        )
        .expect("new engine");
        let make_object = |id: ObjectId,
                           controller: PlayerId,
                           card_id: &str,
                           power: Option<i32>,
                           toughness: Option<i32>| GameObject {
            prototyped: false,
            id,
            owner: controller,
            base_controller: controller,
            controller,
            card_id: card_id.to_string(),
            token_origin: None,
            token_faces: None,
            copiable_values: None,
            copy_revision: 0,
            active_copy_occurrence: None,
            zone: Zone::Battlefield,
            tapped: false,
            summoning_sick: false,
            power,
            toughness,
            damage: 0,
            deathtouch_damage: false,
            counters: BTreeMap::new(),
            counter_timestamps: BTreeMap::new(),
            attached_to: None,
            regeneration_shields: 0,
            face_up_index: 0,
            face_down: false,
            face_down_effect: None,
            phase_status: None,
        };
        let source = engine.state.next_object_id;
        let mine = source + 1;
        let theirs = source + 2;
        let late = source + 3;
        engine.state.next_object_id += 4;
        engine.state.objects.insert(
            source,
            make_object(source, 0, "glorious_anthem", None, None),
        );
        engine.state.objects.insert(
            mine,
            make_object(mine, 0, "grizzly_bears", Some(2), Some(2)),
        );
        engine.state.objects.insert(
            theirs,
            make_object(theirs, 1, "grizzly_bears", Some(2), Some(2)),
        );
        engine.state.players[0].battlefield.extend([source, mine]);
        engine.state.players[1].battlefield.push(theirs);
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: Some(source),
            affected: AffectedScope::CreaturesMatching {
                reference_player: 0,
                filter: CreatureScopeFilter {
                    controller: Some(CreatureScopeController::Opponents),
                    ..CreatureScopeFilter::default()
                },
                exclude: None,
            },
            kind: ContinuousEffectKind::PtModify {
                delta_power: -1,
                delta_toughness: 0,
            },
            condition: None,
            duration: EffectDuration::WhileSourceOnBattlefield,
            timestamp: 0,
        });

        assert_eq!(engine.effective_power(mine), Some(2));
        assert_eq!(engine.effective_power(theirs), Some(1));
        engine.state.objects.insert(
            late,
            make_object(late, 1, "grizzly_bears", Some(2), Some(2)),
        );
        engine.state.players[1].battlefield.push(late);
        assert_eq!(
            engine.effective_power(late),
            Some(1),
            "static scopes include later qualifying entrants"
        );

        engine.state.players[0]
            .battlefield
            .retain(|oid| *oid != source);
        engine.state.players[1].battlefield.push(source);
        let source_object = engine.state.objects.get_mut(&source).expect("source");
        source_object.base_controller = 1;
        source_object.controller = 1;
        assert_eq!(
            engine.effective_power(mine),
            Some(1),
            "the old controller is now the source controller's opponent"
        );
        assert_eq!(engine.effective_power(theirs), Some(2));
        assert_eq!(engine.effective_power(late), Some(2));
    }

    /// Issue #577: a layer-7 count reads keywords after layer 6, here a count-scaled modifier and a
    /// characteristic-defining ability that see a static keyword grant come and go. The grant's
    /// own recipients include both counting creatures, which must not recurse.
    #[test]
    fn issue_577_layer_7_counts_read_keywords_granted_in_layer_6() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            577_001,
            &[0, 1],
            20,
        )
        .expect("new engine");
        engine.registry = Box::leak(Box::new(
            CardRegistry::from_chunks_and_tokens(
                &[
                    r#"(id: "modifier", name: "Modifier", face_id: "modifier", types: ["Creature"], power: 1, toughness: 1,
                        static_abilities: [(ability_id: "static_01", presentation: Fallback,
                            definition: CountScaledSelfPt(count: BattlefieldCreatures(filter: (controllers: All, matching: (kind: Creature, required_keywords: [Flying]))), power_per_match: 1, toughness_per_match: 1))])"#,
                    r#"(id: "definer", name: "Definer", face_id: "definer", types: ["Creature"],
                        characteristic_defining_abilities: [(ability_id: "characteristic_01", presentation: Fallback,
                            definition: CountScaledPowerToughness(count: Affine(constant: 1, terms: [(coefficient: 2, quantity: BattlefieldPermanents(filter: (controllers: All, matching: (kind: AnyPermanent, required_keywords: [Flying]))))]), power_per_match: 1, toughness_per_match: 1))])"#,
                    r#"(id: "flyer", name: "Flyer", face_id: "flyer", types: ["Creature"], power: 1, toughness: 1, keywords: [Flying])"#,
                    r#"(id: "granter", name: "Granter", face_id: "granter", types: ["Enchantment"],
                        static_abilities: [(ability_id: "static_01", presentation: Fallback,
                            definition: GrantKeywordToPermanents(filter: (kind: Creature, controller: You), keyword: Flying))])"#,
                ],
                &[],
            )
            .expect("keyword-count fixtures"),
        ));
        let modifier = insert_fixture(&mut engine, 0, "modifier", Zone::Battlefield);
        engine.emit_static_abilities_on_enter(modifier);
        let definer = insert_fixture(&mut engine, 0, "definer", Zone::Battlefield);
        insert_fixture(&mut engine, 1, "flyer", Zone::Battlefield);
        let powers = |engine: &GameEngine| {
            (
                engine.effective_power(modifier),
                engine.effective_power(definer),
            )
        };
        assert_eq!(powers(&engine), (Some(2), Some(3)), "one printed flyer");

        let granter = insert_fixture(&mut engine, 0, "granter", Zone::Battlefield);
        engine.emit_static_abilities_on_enter(granter);
        assert_eq!(powers(&engine), (Some(4), Some(7)), "both counters now fly");

        engine
            .state
            .continuous_effects
            .retain(|effect| effect.source_id != Some(granter));
        assert_eq!(powers(&engine), (Some(2), Some(3)));
    }

    /// Issue #342: a registry whose only cards are fixtures for public graveyard counts.
    fn graveyard_scaling_engine(seed: u64) -> GameEngine {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            seed,
            &[0, 1],
            20,
        )
        .expect("new engine");
        engine.registry = Box::leak(Box::new(
            CardRegistry::from_chunks_and_tokens(
                &[
                    r#"(id: "gy_source", name: "Gy Source", face_id: "gy_source", types: ["Creature"], power: 1, toughness: 1,
                        static_abilities: [(ability_id: "static_01", presentation: Fallback,
                            definition: CountScaledSelfPt(count: GraveyardCards(owners: Controller, filter: Some((card_type: Some(Creature)))), power_per_match: 1, toughness_per_match: 1))])"#,
                    r#"(id: "gy_named_source", name: "Gy Named Source", face_id: "gy_named_source", types: ["Creature"], power: 1, toughness: 1,
                        static_abilities: [(ability_id: "static_01", presentation: Fallback,
                            definition: CountScaledSelfPt(count: GraveyardCards(owners: Controller, filter: Some((exact_name: Some("Gy Creature")))), power_per_match: 1, toughness_per_match: 1))])"#,
                    r#"(id: "gy_affine", name: "Gy Affine", face_id: "gy_affine", types: ["Creature"], power: 1, toughness: 1,
                        static_abilities: [(ability_id: "static_01", presentation: Fallback,
                            definition: CountScaledSelfPt(count: Affine(constant: 0, terms: [(coefficient: 1, quantity: BattlefieldCreatures(filter: (controllers: Controller))), (coefficient: 1, quantity: GraveyardCards(owners: Controller, filter: Some((card_type: Some(Creature)))))]), power_per_match: 1, toughness_per_match: 1))])"#,
                    r#"(id: "gy_aura", name: "Gy Aura", face_id: "gy_aura", types: ["Enchantment", "Aura"],
                        spell_effect: [AuraAttach(target: (kind: Creature))],
                        static_abilities: [(ability_id: "static_01", presentation: Fallback,
                            definition: AttachedModifier(count: GraveyardCards(owners: Controller, filter: Some((card_type: Some(Creature)))), power_per_match: 1, toughness_per_match: 1))])"#,
                    r#"(id: "gy_creature", name: "Gy Creature", face_id: "gy_creature", types: ["Creature"], power: 1, toughness: 1)"#,
                    r#"(id: "gy_other_creature", name: "Other Gy Creature", face_id: "gy_other_creature", types: ["Creature"], power: 1, toughness: 1)"#,
                    r#"(id: "gy_land", name: "Gy Land", face_id: "gy_land", types: ["Land"])"#,
                ],
                &[],
            )
            .expect("graveyard-scaling fixtures"),
        ));
        engine
    }

    fn insert_fixture(
        engine: &mut GameEngine,
        controller: PlayerId,
        card_id: &str,
        zone: Zone,
    ) -> ObjectId {
        let oid = engine.state.next_object_id;
        engine.state.next_object_id += 1;
        engine.state.objects.insert(
            oid,
            GameObject {
                prototyped: false,
                id: oid,
                owner: controller,
                base_controller: controller,
                controller,
                card_id: card_id.to_string(),
                token_origin: None,
                token_faces: None,
                copiable_values: None,
                copy_revision: 0,
                active_copy_occurrence: None,
                zone,
                tapped: false,
                summoning_sick: false,
                power: Some(1),
                toughness: Some(1),
                damage: 0,
                deathtouch_damage: false,
                counters: BTreeMap::new(),
                counter_timestamps: BTreeMap::new(),
                attached_to: None,
                regeneration_shields: 0,
                face_up_index: 0,
                face_down: false,
                face_down_effect: None,
                phase_status: None,
            },
        );
        match zone {
            Zone::Battlefield => engine.state.players[controller as usize]
                .battlefield
                .push(oid),
            Zone::Graveyard => engine.state.players[controller as usize]
                .graveyard
                .push(oid),
            _ => {}
        }
        oid
    }

    #[test]
    fn issue_342_graveyard_counts_scale_static_and_attached_pt() {
        let mut engine = graveyard_scaling_engine(342_001);
        let source = insert_fixture(&mut engine, 0, "gy_source", Zone::Battlefield);
        engine.emit_static_abilities_on_enter(source);
        assert_eq!(
            (
                engine.effective_power(source),
                engine.effective_toughness(source)
            ),
            (Some(1), Some(1)),
            "an empty graveyard contributes nothing"
        );

        insert_fixture(&mut engine, 0, "gy_creature", Zone::Graveyard);
        insert_fixture(&mut engine, 0, "gy_land", Zone::Graveyard);
        insert_fixture(&mut engine, 1, "gy_creature", Zone::Graveyard);
        assert_eq!(
            (
                engine.effective_power(source),
                engine.effective_toughness(source)
            ),
            (Some(2), Some(2)),
            "only the controller's graveyard creature cards count"
        );

        let aura = insert_fixture(&mut engine, 0, "gy_aura", Zone::Battlefield);
        engine.emit_static_abilities_on_enter(aura);
        assert_eq!(
            (
                engine.effective_power(source),
                engine.effective_toughness(source)
            ),
            (Some(2), Some(2)),
            "an unattached Aura contributes nothing"
        );
        engine
            .state
            .objects
            .get_mut(&aura)
            .expect("aura")
            .attached_to = Some(AttachmentRecipient::Object(source));
        assert_eq!(
            (
                engine.effective_power(source),
                engine.effective_toughness(source)
            ),
            (Some(3), Some(3)),
            "the attached graveyard count scaling adds a second point"
        );
    }

    #[test]
    fn issue_342_exact_name_graveyard_count_scales_static_pt() {
        let mut engine = graveyard_scaling_engine(342_003);
        let source = insert_fixture(&mut engine, 0, "gy_named_source", Zone::Battlefield);
        engine.emit_static_abilities_on_enter(source);
        assert_eq!(engine.effective_power(source), Some(1));

        insert_fixture(&mut engine, 0, "gy_creature", Zone::Graveyard);
        insert_fixture(&mut engine, 0, "gy_other_creature", Zone::Graveyard);
        insert_fixture(&mut engine, 1, "gy_creature", Zone::Graveyard);
        assert_eq!(
            (
                engine.effective_power(source),
                engine.effective_toughness(source)
            ),
            (Some(2), Some(2)),
            "the static count includes the exact-name card in its controller's graveyard only"
        );
    }

    #[test]
    fn issue_342_affine_static_scaling_combines_battlefield_and_graveyard() {
        let mut engine = graveyard_scaling_engine(342_002);
        let source = insert_fixture(&mut engine, 0, "gy_affine", Zone::Battlefield);
        engine.emit_static_abilities_on_enter(source);
        assert_eq!(
            engine.effective_power(source),
            Some(2),
            "the source counts itself as one battlefield creature"
        );

        insert_fixture(&mut engine, 0, "gy_creature", Zone::Battlefield);
        insert_fixture(&mut engine, 0, "gy_creature", Zone::Graveyard);
        assert_eq!(
            engine.effective_power(source),
            Some(4),
            "battlefield and graveyard terms both add"
        );

        insert_fixture(&mut engine, 1, "gy_creature", Zone::Battlefield);
        assert_eq!(
            engine.effective_power(source),
            Some(4),
            "opponents' permanents do not count"
        );
    }

    #[test]
    fn innkeepers_talent_any_counter_filter_matches_countered_noncreature_only() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            26_102_701,
            &[0, 1],
            20,
        )
        .expect("two-player counter-filter engine");
        let countered_noncreature =
            insert_fixture(&mut engine, 0, "everflowing_chalice", Zone::Battlefield);
        let counterless_noncreature = insert_fixture(&mut engine, 0, "sol_ring", Zone::Battlefield);
        engine
            .state
            .objects
            .get_mut(&countered_noncreature)
            .expect("Everflowing Chalice fixture")
            .counters
            .insert(CounterKind::Charge, 1);

        let filter: ObjectFilter =
            ron::from_str("(kind: AnyPermanent, requires_any_counter: true)")
                .expect("deserialize any-counter permanent filter");
        assert!(super::super::targeting::filter_characteristics_match(
            &engine,
            &filter,
            countered_noncreature,
        ));
        assert!(
            !super::super::targeting::filter_characteristics_match(
                &engine,
                &filter,
                counterless_noncreature,
            ),
            "a counterless noncreature permanent must not match"
        );
    }
}
