//! Target kinds and composable target filters.

use super::target_prompt::target_group_prompt;
use super::{
    Amount, CastCostReceiptCondition, Color, CompiledBlock, CompiledInstructionKind,
    CompiledProgram, ConditionObjectRef, CounterMoveSource, HandCardAction, HandCardChooser,
    HandChoiceVisibility, Keyword, PermanentChoiceConstraint, PlayerRecipient, SpellEffectKind,
    ZoneCardFilter,
};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::LazyLock;

static PROGRAM_OPPONENT_PLAYER_TARGET_FILTER: LazyLock<ObjectFilter> =
    LazyLock::new(|| ObjectFilter {
        kind: TargetKind::OpponentPlayer,
        ..ObjectFilter::default()
    });

pub(crate) fn is_private_affected_player_discard_profile(effect: &SpellEffectKind) -> bool {
    let SpellEffectKind::ChooseHandCards {
        action,
        count,
        target,
        chooser,
        card_filter,
        optional,
        visibility,
        cast_permission,
        reveals,
    } = effect
    else {
        return false;
    };
    let exact_player_target = matches!(
        target.kind,
        TargetKind::AnyPlayer | TargetKind::OpponentPlayer
    ) && target
        == &ObjectFilter {
            kind: target.kind,
            ..ObjectFilter::default()
        };

    *action == HandCardAction::Discard
        && matches!(count, Amount::Fixed(1..))
        && exact_player_target
        && *chooser == HandCardChooser::AffectedPlayer
        && card_filter.is_none()
        && !*optional
        && *visibility == HandChoiceVisibility::PrivateLook
        && cast_permission.is_none()
        && reveals.is_none()
}

/// How a target group's size follows the announced X.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum XTargetCount {
    /// "Up to X target creatures".
    UpTo,
    /// "X target creature cards".
    Exactly,
}

/// Authored target declaration for one spell, mode, activated ability, or triggered ability.
/// Omit it to retain the legacy single required group containing every targeted effect.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetingDef {
    pub groups: Vec<TargetGroupDef>,
}

/// One independently prompted target group. `effect_indices` names the effects in the sibling
/// effect list that consume this group's ordered targets. Candidate publication intersects the
/// requirements of every referenced effect.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetGroupDef {
    /// "For each opponent, ... up to one target ... that player controls": one optional slot for
    /// each opponent. Vronos, Masked Inquisitor; Kaya, Spirits' Justice. Admitted for the last
    /// group of a flat battlefield activated ability, bound to one return or exile instruction.
    #[serde(default, skip_serializing_if = "is_false")]
    pub for_each_opponent: bool,
    /// Arena and Magus of the Arena delegate this group's announcement under CR 602.3.
    #[serde(default, skip_serializing_if = "TargetChooser::is_controller")]
    pub chooser: TargetChooser,
    /// Arena and Magus of the Arena require the chosen opponent to control their target.
    /// Choosing a target alone imposes no controller restriction (Cuombajj Witches, Diaochan).
    #[serde(default, skip_serializing_if = "is_false")]
    pub controlled_by_chooser: bool,
    pub min: u32,
    pub max: u32,
    /// "Up to X target ..." or "X target ...": the announced X sets how many targets the group
    /// takes. `max` still limits "up to X", but not an exact count. X is announced with a spell's mana cost or a cast-cost option
    /// (Crashing Wave, Foggy Swamp Visions; CR 107.3a), or while turning the source face up for a
    /// "when this is turned face up" ability (Aurelia's Vindicator; CR 107.3f). `min` stays 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count_from_x: Option<XTargetCount>,
    /// "With total mana value 3 or less" (Call of the Death-Dweller) or "X or less" (Fire Lord
    /// Sozin): a limit on the chosen graveyard cards' mana values added together. It restricts
    /// the announcement (CR 601.2c, 603.3d), so it is not checked again at resolution: a card's
    /// mana value can't change while it stays the same object in a graveyard.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_mana_value_at_most: Option<TotalManaValueLimit>,
    /// Optional presentation override for a target group with a generated default.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub prompt: String,
    pub effect_indices: Vec<u32>,
    /// Indices of other groups whose chosen objects must be distinct from this group.
    #[serde(default)]
    pub distinct_from: Vec<u32>,
    /// A relation every target chosen for this group must satisfy together.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relation: Option<TargetGroupRelation>,
    #[serde(default)]
    pub cast_cost_expansion: Option<CastCostTargetExpansion>,
}

/// The bound of [`TargetGroupDef::total_mana_value_at_most`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TotalManaValueLimit {
    Fixed(u32),
    /// The X carried by the triggered ability choosing these targets: the mana paid for "you may
    /// pay {X}. When you do, ..." (CR 107.3, 603.12).
    X,
}

/// CR 115.1 and 601.2c: a printed requirement that relates chosen targets to each other rather
/// than constraining each target alone. Each target contributes one player key from its group's
/// domain (a permanent's controller, a graveyard card's owner); the engine evaluates and
/// publishes those keys, so consumers never derive owner or controller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TargetGroupRelation {
    /// "from a single graveyard": every chosen card has one owner (Arashin Sunshield,
    /// Soul-Shackled Zombie, Griffnaut Tracker, Qutrub Forayer).
    SameGraveyard,
    /// "controlled by different players": no two chosen permanents share a controller
    /// (Run Away Together). A departed target keeps its last-known controller (CR 608.2b).
    DifferentControllers,
    /// "...in that player's graveyard": this group's target shares its player with the target of
    /// the earlier group named here (Goblin Welder: the artifact's controller owns the card).
    SamePlayerAs(u32),
}

/// Which player a related target contributes as its key, fixed by its group's target domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetRelationKey {
    /// The owner of a graveyard card.
    Owner,
    /// The controller of a permanent, or its last-known controller after it leaves.
    Controller,
}

/// How the keys of one group's chosen targets must compare.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetRelationMode {
    AllEqual,
    AllDistinct,
}

/// A permanent-only group keys its targets by controller; a graveyard-card group by owner.
/// A group may relate to one earlier group that declares no relation of its own; each group in
/// the pair keys its targets by one domain.
fn validate_cross_group_relations(groups: &[TargetGroupSchema<'_, '_>]) -> Result<(), String> {
    for (index, group) in groups.iter().enumerate() {
        let Some(other) = group.relation.and_then(TargetGroupRelation::related_group) else {
            continue;
        };
        let referenced = groups
            .get(other)
            .filter(|_| other < index)
            .ok_or("SamePlayerAs must name an earlier target group")?;
        if referenced.relation.is_some()
            || referenced.chooser != TargetChooser::Controller
            || referenced.relation_key().is_none()
        {
            return Err("SamePlayerAs requires an unrelated controller-chosen permanent-only or graveyard-only earlier group".into());
        }
        if groups.iter().enumerate().any(|(other_index, candidate)| {
            other_index != index
                && candidate
                    .relation
                    .and_then(TargetGroupRelation::related_group)
                    == Some(other)
        }) {
            return Err("only one target group may relate to a given earlier group".into());
        }
    }
    Ok(())
}

fn relation_key_for(bindings: &[TargetBinding<'_>]) -> Option<TargetRelationKey> {
    if bindings.is_empty() {
        None
    } else if bindings
        .iter()
        .all(|binding| matches!(binding.role, TargetRole::GraveyardCard(_)))
    {
        Some(TargetRelationKey::Owner)
    } else if bindings
        .iter()
        .all(|binding| binding.role.is_permanent_only())
    {
        Some(TargetRelationKey::Controller)
    } else {
        None
    }
}

impl TargetGroupSchema<'_, '_> {
    /// The key each target of this group contributes to a relation that covers it.
    pub fn relation_key(&self) -> Option<TargetRelationKey> {
        relation_key_for(&self.bindings)
    }
}

impl TargetGroupRelation {
    pub fn mode(self) -> TargetRelationMode {
        match self {
            Self::SameGraveyard | Self::SamePlayerAs(_) => TargetRelationMode::AllEqual,
            Self::DifferentControllers => TargetRelationMode::AllDistinct,
        }
    }

    /// The other group whose targets this relation also compares, if it spans groups.
    pub fn related_group(self) -> Option<usize> {
        match self {
            Self::SamePlayerAs(group) => Some(group as usize),
            Self::SameGraveyard | Self::DifferentControllers => None,
        }
    }

    /// Whether `keys`, one per chosen target, satisfy this relation. A missing key never does.
    pub fn is_satisfied_by<K: Eq + std::hash::Hash>(
        self,
        keys: impl IntoIterator<Item = Option<K>>,
    ) -> bool {
        let mut seen = std::collections::HashSet::new();
        for key in keys {
            let Some(key) = key else {
                return false;
            };
            let fresh = seen.insert(key);
            match self.mode() {
                TargetRelationMode::AllEqual if seen.len() > 1 => return false,
                TargetRelationMode::AllDistinct if !fresh => return false,
                _ => {}
            }
        }
        true
    }

    /// Structural admission shared by legacy and Program target groups.
    fn validate(
        self,
        group: &TargetGroupDef,
        bindings: &[TargetBinding<'_>],
    ) -> Result<(), String> {
        match self {
            Self::SameGraveyard => {
                if bindings
                    .iter()
                    .any(|binding| !matches!(binding.role, TargetRole::GraveyardCard(_)))
                {
                    return Err("SameGraveyard requires a graveyard-card target group".into());
                }
            }
            Self::DifferentControllers => {
                if group.max < 2
                    || group.chooser != TargetChooser::Controller
                    || group.for_each_opponent
                    || group.controlled_by_chooser
                    || group.cast_cost_expansion.is_some()
                    || bindings.is_empty()
                    || bindings
                        .iter()
                        .any(|binding| !binding.role.is_permanent_only())
                {
                    return Err("DifferentControllers requires a controller-chosen permanent-only target group with max >= 2".into());
                }
            }
            Self::SamePlayerAs(_) => {
                if group.chooser != TargetChooser::Controller
                    || group.for_each_opponent
                    || group.controlled_by_chooser
                    || relation_key_for(bindings).is_none()
                {
                    return Err("SamePlayerAs requires a controller-chosen permanent-only or graveyard-only target group".into());
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TargetChooser {
    #[default]
    Controller,
    ChosenOpponent,
}

impl TargetChooser {
    fn is_controller(&self) -> bool {
        *self == Self::Controller
    }
}

/// A target group whose shape depends on a cast-cost option. The group itself, with its effect's
/// own filter, is the shape that holds when the option is chosen; `unpaid` is the shape without it.
/// The two shapes are alternatives, so neither has to contain the other.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CastCostTargetExpansion {
    pub condition: CastCostReceiptCondition,
    #[serde(default)]
    pub unpaid: UnpaidTargets,
}

/// What a cost-dependent target group asks for when its cost option isn't chosen (CR 601.2c). The
/// receipts travel with the spell, so the same shape is checked again at resolution (CR 608.2b)
/// and when a copy chooses new targets (CR 707.10c).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum UnpaidTargets {
    /// The spell has no such target: "If this spell was bargained, target land you control
    /// becomes..." (Brave the Wilds), "If the gift was promised, target creature..." (Mind Spiral).
    #[default]
    None,
    /// The same number of permanents matching another filter (Cruel Alliance, Into the Flood Maw).
    Filter(Box<ObjectFilter>),
    /// The same number of spells matching another filter (Long River's Pull).
    StackSpell(StackSpellFilter),
    /// The same number of graveyard cards matching another filter (Too Evil to Stay Dead).
    GraveyardCard(Box<GraveyardFilter>),
    /// Another number of the same targets (Wear Down, Peerless Recycling, Dewdrop Cure).
    Count { min: u32, max: u32 },
}

impl TargetGroupDef {
    /// Whether this group reads the X announced for its spell or carried by its trigger.
    pub(crate) fn reads_x(&self) -> bool {
        self.count_from_x.is_some() || self.total_mana_value_at_most == Some(TotalManaValueLimit::X)
    }

    /// Admit a whole-group mana value limit and give its value before X is known.
    fn unsettled_total_mana_value(
        &self,
        bindings: &[TargetBinding<'_>],
    ) -> Result<Option<u32>, String> {
        let Some(limit) = self.total_mana_value_at_most else {
            return Ok(None);
        };
        if self.max < 2
            || self.chooser != TargetChooser::Controller
            || self.for_each_opponent
            || self.cast_cost_expansion.is_some()
            || self.prompt.trim().is_empty()
            || bindings.is_empty()
            || bindings
                .iter()
                .any(|binding| !matches!(binding.role, TargetRole::GraveyardCard(_)))
        {
            return Err("total_mana_value_at_most requires a prompted, controller-chosen graveyard-card target group with max >= 2".into());
        }
        Ok(Some(match limit {
            TotalManaValueLimit::Fixed(limit) => limit,
            TotalManaValueLimit::X => 0,
        }))
    }

    /// The smallest number of targets this group can ask for, whatever costs were chosen.
    fn unconditional_min(&self) -> u32 {
        self.cast_cost_expansion
            .as_ref()
            .map_or(self.min, |expansion| match expansion.unpaid {
                UnpaidTargets::None => 0,
                UnpaidTargets::Count { min, .. } => min.min(self.min),
                UnpaidTargets::Filter(_)
                | UnpaidTargets::StackSpell(_)
                | UnpaidTargets::GraveyardCard(_) => self.min,
            })
    }

    /// Checks shared by flat and program target groups; `bindings` are the roles it supplies.
    fn validate_cast_cost_expansion(&self, bindings: &[TargetBinding<'_>]) -> Result<(), String> {
        let Some(expansion) = &self.cast_cost_expansion else {
            return Ok(());
        };
        let unrelated = self.relation.is_none()
            && self.distinct_from.is_empty()
            && !self.for_each_opponent
            && self.chooser == TargetChooser::Controller;
        let single_role = || match bindings {
            [binding] => Ok(binding.role),
            _ => Err(String::from(
                "cast-cost target expansion requires exactly one referenced effect or role",
            )),
        };
        match &expansion.unpaid {
            UnpaidTargets::None if unrelated => Ok(()),
            UnpaidTargets::None => Err("a target group that needs its cast cost must be chosen by the caster and unrelated to other targets".into()),
            UnpaidTargets::Filter(filter) => {
                if !single_role()?.is_permanent_only() || !TargetRole::Filtered(filter).is_permanent_only() {
                    return Err("an unpaid target filter replaces a permanent-only target".into());
                }
                filter.validate_target_constraints()?;
                filter.reject_ability_target_constraints()
            }
            UnpaidTargets::StackSpell(_) => match single_role()? {
                TargetRole::StackSpell(_) => Ok(()),
                _ => Err("an unpaid spell filter replaces a target spell".into()),
            },
            UnpaidTargets::GraveyardCard(filter) => match single_role()? {
                TargetRole::GraveyardCard(_) => filter.validate_without_effect_context(),
                _ => Err("an unpaid graveyard filter replaces a target graveyard card".into()),
            },
            UnpaidTargets::Count { min, max } => {
                if min > max || *max == 0 || (*min, *max) == (self.min, self.max) {
                    return Err("an unpaid target count needs min <= max, max > 0 and a different range from the paid group".into());
                }
                if !unrelated {
                    return Err("a cost-dependent target count must be chosen by the caster and unrelated to other targets".into());
                }
                Ok(())
            }
        }
    }
}

/// One semantic target role declared by an effect. Runtime legality consumes this vocabulary for
/// candidate publication, command validation, and CR 608.2b resolution revalidation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetRole<'a> {
    /// A battlefield permanent, player, or either, constrained by a composable target filter.
    Filtered(&'a ObjectFilter),
    /// The legacy creature-only target used by the two simple exile primitives.
    CreaturePermanent,
    /// A spell, never an ability, currently on the stack.
    StackSpell(&'a StackSpellFilter),
    /// An activated or triggered ability, never a spell, currently on the stack. Mana abilities
    /// never use the stack and therefore cannot enter this target role (CR 605.3b).
    StackAbility,
    /// An activated or triggered ability, or a spell that matches the filter.
    StackSpellOrAbility(&'a StackSpellFilter),
    /// "Target spell or ability with a single target" (CR 115.9a): a spell or ability on the stack
    /// for which exactly one target was chosen, counting an object chosen twice as two.
    StackObjectWithSingleTarget,
    /// A card in a graveyard constrained by its owner and card characteristics.
    GraveyardCard(&'a GraveyardFilter),
    /// "Target creature and/or creature card from a graveyard": each target is a permanent the
    /// first filter matches or a graveyard card the second does (Aurelia's Vindicator). A target
    /// keeps the zone it was chosen in (CR 608.2b).
    PermanentOrGraveyardCard(&'a ObjectFilter, &'a GraveyardFilter),
    /// A face-up card in exile constrained by its owner and card characteristics, whoever or
    /// whatever exiled it.
    ExiledCard(&'a ExiledCardFilter),
    /// A face-up card in exile that the source exiled with the named linked ability (CR 607.2a).
    LinkedExileCard {
        producer_ability_id: &'a crate::AbilityId,
        linked_exile_id: &'a crate::AbilityLinkId,
        filter: &'a ZoneCardFilter,
    },
}

/// Only targeting knows whose count to read, and when.
pub(crate) const COUNTED_LIMIT_NEEDS_TARGET: &str =
    "a counted mana value limit is supported only on a spell or ability's own target";

impl TargetRole<'_> {
    /// Whether a mana value limit in this role satisfies `predicate`.
    pub(crate) fn any_mana_value_count(
        self,
        predicate: impl Copy + Fn(&super::CountExpression) -> bool,
    ) -> bool {
        let permanent = |filter: &ObjectFilter| {
            filter.any_terminal_filter_matches(|leaf| {
                leaf.max_mana_value_count.as_deref().is_some_and(predicate)
            })
        };
        let card = |filter: &GraveyardFilter| {
            filter
                .max_mana_value_count
                .as_deref()
                .is_some_and(predicate)
        };
        match self {
            Self::Filtered(filter) => permanent(filter),
            Self::GraveyardCard(filter) => card(filter),
            Self::PermanentOrGraveyardCard(permanents, cards) => {
                permanent(permanents) || card(cards)
            }
            Self::CreaturePermanent
            | Self::StackSpell(_)
            | Self::StackAbility
            | Self::StackSpellOrAbility(_)
            | Self::StackObjectWithSingleTarget
            | Self::ExiledCard(_)
            | Self::LinkedExileCard { .. } => false,
        }
    }

    pub fn targets_an_object(self) -> bool {
        match self {
            Self::Filtered(filter) => !filter.is_player(),
            Self::CreaturePermanent
            | Self::StackSpell(_)
            | Self::StackAbility
            | Self::StackSpellOrAbility(_)
            | Self::StackObjectWithSingleTarget
            | Self::GraveyardCard(_)
            | Self::PermanentOrGraveyardCard(..)
            | Self::ExiledCard(_)
            | Self::LinkedExileCard { .. } => true,
        }
    }

    fn is_permanent_only(self) -> bool {
        match self {
            Self::Filtered(filter) => filter.all_terminal_filters_match(|leaf| {
                matches!(leaf.kind, TargetKind::Creature | TargetKind::AnyPermanent)
            }),
            Self::CreaturePermanent => true,
            Self::StackSpell(_)
            | Self::StackAbility
            | Self::StackSpellOrAbility(_)
            | Self::StackObjectWithSingleTarget
            | Self::GraveyardCard(_)
            | Self::PermanentOrGraveyardCard(..)
            | Self::ExiledCard(_)
            | Self::LinkedExileCard { .. } => false,
        }
    }

    fn is_creature_only(self) -> bool {
        match self {
            Self::Filtered(filter) => {
                filter.all_terminal_filters_match(|leaf| matches!(leaf.kind, TargetKind::Creature))
            }
            Self::CreaturePermanent => true,
            Self::StackSpell(_)
            | Self::StackAbility
            | Self::StackSpellOrAbility(_)
            | Self::StackObjectWithSingleTarget
            | Self::GraveyardCard(_)
            | Self::PermanentOrGraveyardCard(..)
            | Self::ExiledCard(_)
            | Self::LinkedExileCard { .. } => false,
        }
    }
}

/// The target player a Program consequence is applied to: damage (Combustible Gearhulk) or life
/// loss (Thornplate Intimidator) that depends on what the same target chose.
pub(crate) fn program_targeted_player(effect: &SpellEffectKind) -> Option<(u32, TargetKind)> {
    match effect {
        SpellEffectKind::DamagePlayer {
            who: PlayerRecipient::TargetedPlayer { group_index, kind },
            ..
        }
        | SpellEffectKind::LoseLife {
            who: PlayerRecipient::TargetedPlayer { group_index, kind },
            ..
        } => Some((*group_index, *kind)),
        _ => None,
    }
}

/// Program target-role projection for operation-owned bindings. A targeted player's damage or
/// life loss has no role in the public legacy effect vocabulary, so authored Programs supply its
/// canonical opponent role here without changing legacy effect discovery.
pub(crate) fn program_effect_target_roles(effect: &SpellEffectKind) -> Vec<TargetRole<'_>> {
    match program_targeted_player(effect) {
        Some((_, TargetKind::OpponentPlayer)) => {
            vec![TargetRole::Filtered(&PROGRAM_OPPONENT_PLAYER_TARGET_FILTER)]
        }
        _ => effect.target_roles(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TargetBinding<'a> {
    pub effect_index: usize,
    pub role_index: usize,
    pub role: TargetRole<'a>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetGroupSchema<'effects, 'targeting> {
    pub chooser: TargetChooser,
    pub min: u32,
    pub max: u32,
    pub prompt: Cow<'targeting, str>,
    pub distinct_from: Cow<'targeting, [u32]>,
    pub relation: Option<TargetGroupRelation>,
    /// Set until `settle_x` replaces `min` and `max` with the announced X.
    pub count_from_x: Option<XTargetCount>,
    /// The settled whole-group mana value limit. An X limit is 0 until `settle_x`.
    pub total_mana_value_at_most: Option<u32>,
    pub bindings: Vec<TargetBinding<'effects>>,
}

/// Validated, authoritative target contract for one effect list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetSchema<'effects, 'targeting> {
    pub groups: Vec<TargetGroupSchema<'effects, 'targeting>>,
    effect_role_counts: Vec<usize>,
}

impl<'effects, 'targeting> TargetSchema<'effects, 'targeting> {
    pub fn compile(
        effects: &'effects [SpellEffectKind],
        targeting: Option<&'targeting TargetingDef>,
    ) -> Result<Self, String> {
        if targeting.is_some_and(TargetingDef::requires_per_opponent_targets) {
            TargetingDef::validate_per_opponent_profile(targeting.expect("checked"), effects)?;
        }
        let roles = effects
            .iter()
            .map(SpellEffectKind::target_roles)
            .collect::<Vec<_>>();
        let effect_role_counts = roles.iter().map(Vec::len).collect::<Vec<_>>();

        let mut groups = Vec::new();
        if let Some(targeting) = targeting {
            if targeting.groups.is_empty() {
                return Err("targeting requires at least one group".into());
            }
            let mut occurrences = vec![0usize; effects.len()];
            for (group_index, group) in targeting.groups.iter().enumerate() {
                if group.min > group.max || group.max == 0 {
                    return Err("target group requires min <= max and max > 0".into());
                }
                if group.effect_indices.is_empty() {
                    return Err("target group must reference at least one effect".into());
                }
                let mut within_group = std::collections::HashSet::new();
                let mut bindings = Vec::new();
                for &raw_effect_index in &group.effect_indices {
                    let effect_index = raw_effect_index as usize;
                    if !within_group.insert(effect_index) {
                        return Err("target group references an effect more than once".into());
                    }
                    effects
                        .get(effect_index)
                        .ok_or_else(|| "target group references an unknown effect".to_string())?;
                    let effect_roles = roles
                        .get(effect_index)
                        .ok_or_else(|| "target group references an unknown effect".to_string())?;
                    let role_index = occurrences[effect_index];
                    let role = *effect_roles
                        .get(role_index)
                        .ok_or_else(|| "target group references an untargeted effect or repeats all of its target roles".to_string())?;
                    occurrences[effect_index] += 1;
                    bindings.push(TargetBinding {
                        effect_index,
                        role_index,
                        role,
                    });
                }
                let mut distinct = std::collections::HashSet::new();
                for &other in &group.distinct_from {
                    if other as usize >= targeting.groups.len() || other as usize == group_index {
                        return Err("target group has an invalid distinctness reference".into());
                    }
                    if !distinct.insert(other) {
                        return Err("target group repeats a distinctness reference".into());
                    }
                }
                group.validate_cast_cost_expansion(&bindings)?;
                if let Some(relation) = group.relation {
                    relation.validate(group, &bindings)?;
                }
                groups.push(TargetGroupSchema {
                    chooser: group.chooser,
                    min: group.unconditional_min(),
                    max: group.max,
                    prompt: target_group_prompt(
                        &targeting.groups,
                        &bindings,
                        group_index,
                        bindings.iter().any(|binding| {
                            matches!(
                                effects[binding.effect_index],
                                SpellEffectKind::BecomeCopy {
                                    mana_value_is_x: true,
                                    ..
                                }
                            )
                        }),
                    )?,
                    distinct_from: Cow::Borrowed(group.distinct_from.as_slice()),
                    relation: group.relation,
                    count_from_x: group.count_from_x,
                    total_mana_value_at_most: group.unsettled_total_mana_value(&bindings)?,
                    bindings,
                });
            }
            validate_cross_group_relations(&groups)?;
            for (effect_index, (&actual, &expected)) in
                occurrences.iter().zip(&effect_role_counts).enumerate()
            {
                if actual != expected {
                    return Err(format!(
                        "targeted effect {effect_index} must belong to exactly {expected} target group(s)"
                    ));
                }
            }
        } else {
            if effect_role_counts.iter().any(|&count| count > 1) {
                return Err(
                    "an effect with multiple target roles requires grouped targeting".into(),
                );
            }
            let bindings = roles
                .iter()
                .enumerate()
                .filter_map(|(effect_index, roles)| {
                    roles.first().copied().map(|role| TargetBinding {
                        effect_index,
                        role_index: 0,
                        role,
                    })
                })
                .collect::<Vec<_>>();
            if !bindings.is_empty() {
                groups.push(TargetGroupSchema {
                    chooser: TargetChooser::Controller,
                    min: 1,
                    max: 1,
                    prompt: Cow::Borrowed("Choose a target"),
                    distinct_from: Cow::Borrowed(&[]),
                    relation: None,
                    count_from_x: None,
                    total_mana_value_at_most: None,
                    bindings,
                });
            }
        }

        let schema = Self {
            groups,
            effect_role_counts,
        };
        schema.validate_chosen_target_object_references(effects)?;
        for (effect_index, effect) in effects.iter().enumerate() {
            if !matches!(
                effect,
                SpellEffectKind::PutPoisonCountersOnTargetPlayer { .. }
            ) {
                continue;
            }
            let group = schema.groups.iter().find(|group| {
                group
                    .bindings
                    .iter()
                    .any(|binding| binding.effect_index == effect_index)
            });
            if group.is_none_or(|group| group.min != 1 || group.max != 1 || group.chooser != TargetChooser::Controller
                || group.bindings.iter().any(|binding| !matches!(binding.role, TargetRole::Filtered(filter) if filter.is_player()))) {
                return Err("fixed targeted poison requires one mandatory controller-chosen player group".into());
            }
        }
        for (effect_index, effect) in effects.iter().enumerate() {
            if matches!(effect, SpellEffectKind::ExchangeControl { .. })
                && !schema.groups.iter().any(|group| {
                    group.min == 2
                        && group.max == 2
                        && group.chooser == TargetChooser::Controller
                        && group
                            .bindings
                            .iter()
                            .any(|binding| binding.effect_index == effect_index)
                })
            {
                return Err(
                    "ExchangeControl requires one controller-chosen group of exactly two targets"
                        .into(),
                );
            }
        }
        for (effect_index, effect) in effects.iter().enumerate() {
            if matches!(effect, SpellEffectKind::ExchangeArtifactWithGraveyard) {
                let pair = schema.artifact_exchange_groups(effect_index);
                if pair.is_none_or(|(first, second)| {
                    first >= second
                        || [first, second].iter().any(|&index| {
                            let group = &schema.groups[index];
                            group.min != 1
                                || group.max != 1
                                || group.bindings.len() != 1
                                || group.chooser != TargetChooser::Controller
                        })
                        || schema.groups[second].relation
                            != Some(TargetGroupRelation::SamePlayerAs(first as u32))
                }) {
                    return Err(
                        "artifact exchange requires two singleton controller-chosen target groups, the second SamePlayerAs the first"
                            .into(),
                    );
                }
            }
        }
        for (effect_index, effect) in effects.iter().enumerate() {
            let SpellEffectKind::MoveCounter { from, .. } = effect else {
                continue;
            };
            if matches!(from, CounterMoveSource::Source) {
                // "Onto target creature" is one mandatory target of the ability's controller.
                let bound: Vec<_> = schema
                    .groups
                    .iter()
                    .filter(|group| {
                        group
                            .bindings
                            .iter()
                            .any(|binding| binding.effect_index == effect_index)
                    })
                    .collect();
                if !matches!(bound.as_slice(), [group] if group.min == 1
                    && group.max == 1
                    && group.chooser == TargetChooser::Controller)
                {
                    return Err(
                        "moving a counter from the source requires one mandatory target chosen by its controller"
                            .into(),
                    );
                }
                continue;
            }
            let valid_group = |group_index: usize, role_index: usize, other_group: u32| {
                let Some(group) = schema.groups.get(group_index) else {
                    return false;
                };
                group.min == 1
                    && group.max == 1
                    && group.chooser == TargetChooser::Controller
                    && group.bindings.len() == 1
                    && group.distinct_from.as_ref() == [other_group]
                    && group.bindings[0].effect_index == effect_index
                    && group.bindings[0].role_index == role_index
                    && group.bindings[0].role == roles[effect_index][role_index]
            };
            if targeting.is_none()
                || schema.groups.len() != 2
                || !valid_group(0, 0, 1)
                || !valid_group(1, 1, 0)
            {
                return Err(
                    "moving a counter between targets requires exactly two mandatory singleton target groups, source first, each distinct from the other"
                        .into(),
                );
            }
        }
        for (effect_index, effect) in effects.iter().enumerate() {
            let Some((group_index, kind)) = effect.targeted_mass_scope() else {
                continue;
            };
            if !matches!(kind, TargetKind::AnyPlayer | TargetKind::OpponentPlayer) {
                return Err("targeted mass scope requires a player target kind".into());
            }
            if targeting.is_none() {
                return Err("targeted mass scope requires an authored target group".into());
            }
            let group = schema.groups.get(group_index as usize).ok_or_else(|| {
                "targeted mass scope references an absent target group".to_string()
            })?;
            let singleton = group.min == 1 && group.max == 1;
            if !(singleton || effect.targeted_scope_is_plural())
                || !group.bindings.iter().any(|binding| {
                    binding.effect_index == effect_index
                        && matches!(binding.role, TargetRole::Filtered(filter) if filter.is_player())
                })
            {
                return Err("targeted mass scope requires exactly one player target".into());
            }
        }
        schema.validate_player_recipient_groups(effects)?;
        schema.validate_chosen_object_references(effects)?;
        for group in &schema.groups {
            if group.bindings.iter().any(|binding| {
                matches!(
                    effects[binding.effect_index],
                    SpellEffectKind::CreateTokenCopies { .. }
                )
            }) && (group.min != 1 || group.max != 1)
            {
                return Err("CreateTokenCopies requires exactly one source target".into());
            }
        }
        Ok(schema)
    }

    /// Compile the groups for one exact authored program owner. Bindings use precompiled
    /// instruction addresses and roles; legacy effect indices are deliberately rejected.
    pub fn compile_program(
        program: &'effects CompiledProgram,
        targeting: Option<&'targeting TargetingDef>,
    ) -> Result<Self, String> {
        if targeting.is_some_and(TargetingDef::requires_per_opponent_targets) {
            return Err(
                "per-opponent targeting requires a flat battlefield activated ability".into(),
            );
        }
        let mut effects_by_address = HashMap::new();
        let mut roles_by_address = HashMap::new();
        let mut targeted_choosers_by_address = HashMap::new();
        let mut targeted_damages_by_address = HashMap::new();
        collect_program_target_roles(
            &program.body,
            &mut effects_by_address,
            &mut roles_by_address,
            &mut targeted_choosers_by_address,
            &mut targeted_damages_by_address,
        );
        let mut effect_role_counts = vec![
            0usize;
            roles_by_address
                .keys()
                .copied()
                .max()
                .map_or(0, |address| address as usize + 1)
        ];
        for (&address, roles) in &roles_by_address {
            effect_role_counts[address as usize] = roles.len();
        }

        let Some(targeting) = targeting else {
            if !program.target_bindings.is_empty()
                || !targeted_choosers_by_address.is_empty()
                || effect_role_counts.iter().any(|&count| count > 0)
            {
                return Err("targeted program instruction has no authored target group".into());
            }
            validate_program_creature_target_references(&program.body, &[])?;
            return Ok(Self {
                groups: Vec::new(),
                effect_role_counts,
            });
        };
        if targeting.groups.is_empty() {
            return Err("targeting requires at least one group".into());
        }
        if !targeted_choosers_by_address.is_empty() || !targeted_damages_by_address.is_empty() {
            if targeting.groups.len() != 1 {
                return Err(
                    "TargetedPlayer DamagePlayer and Choose require exactly one owner-local target group"
                        .into(),
                );
            }
            for (&chooser_address, &(chooser_group, chooser_kind)) in &targeted_choosers_by_address
            {
                if chooser_kind != TargetKind::OpponentPlayer || chooser_group != 0 {
                    return Err(
                        "TargetedPlayer Choose currently requires its OpponentPlayer target group 0"
                            .into(),
                    );
                }
                let matching_damage_addresses = targeted_damages_by_address
                    .iter()
                    .filter_map(|(&address, &(damage_group, damage_kind))| {
                        (damage_group == chooser_group && damage_kind == chooser_kind)
                            .then_some(address)
                    })
                    .collect::<Vec<_>>();
                if matching_damage_addresses.len() != 1 {
                    return Err(format!(
                        "TargetedPlayer Choose instruction at address {chooser_address} requires exactly one matching DamagePlayer target"
                    ));
                }
                let damage_address = matching_damage_addresses[0];
                let damage_bindings = program
                    .target_bindings
                    .iter()
                    .filter(|binding| {
                        binding.instruction_address == damage_address
                            && binding.target_group_index == chooser_group
                            && binding.role_index == 0
                    })
                    .count();
                if damage_bindings != 1 {
                    return Err(format!(
                        "TargetedPlayer Choose instruction at address {chooser_address} requires the matching DamagePlayer target to own the group-0 Target role"
                    ));
                }
            }
            for (&damage_address, &(damage_group, damage_kind)) in &targeted_damages_by_address {
                if damage_kind != TargetKind::OpponentPlayer || damage_group != 0 {
                    return Err(
                        "TargetedPlayer DamagePlayer currently requires its OpponentPlayer target group 0"
                            .into(),
                    );
                }
                let matching_chooser_count = targeted_choosers_by_address
                    .values()
                    .filter(|(chooser_group, chooser_kind)| {
                        *chooser_group == damage_group && *chooser_kind == damage_kind
                    })
                    .count();
                let damage_bindings = program
                    .target_bindings
                    .iter()
                    .filter(|binding| binding.instruction_address == damage_address)
                    .collect::<Vec<_>>();
                if matching_chooser_count != 1
                    || damage_bindings.len() != 1
                    || damage_bindings[0].target_group_index != damage_group
                    || damage_bindings[0].role_index != 0
                {
                    return Err(format!(
                        "TargetedPlayer DamagePlayer instruction at address {damage_address} requires one matching Choose and its own group-0 Target role"
                    ));
                }
            }
        }

        let mut bound_roles = HashMap::<u32, Vec<bool>>::new();
        for (&address, roles) in &roles_by_address {
            bound_roles.insert(address, vec![false; roles.len()]);
        }
        for &(_, kind) in targeted_choosers_by_address.values() {
            if kind != TargetKind::OpponentPlayer {
                return Err(
                    "TargetedPlayer Choose instruction currently supports only OpponentPlayer targets"
                        .into(),
                );
            }
        }
        let mut groups = Vec::with_capacity(targeting.groups.len());
        for (group_index, group) in targeting.groups.iter().enumerate() {
            if !group.effect_indices.is_empty() {
                return Err("program target group cannot reference legacy effect indices".into());
            }
            let group_program_bindings = program
                .target_bindings
                .iter()
                .filter(|binding| binding.target_group_index as usize == group_index)
                .collect::<Vec<_>>();
            if group_program_bindings.is_empty() {
                return Err(
                    "program target group must reference at least one instruction role".into(),
                );
            }
            if group.min > group.max || group.max == 0 {
                return Err("target group requires min <= max and max > 0".into());
            }
            if group_program_bindings.iter().any(|binding| {
                effects_by_address
                    .get(&binding.instruction_address)
                    .is_some_and(|effect| {
                        matches!(effect, SpellEffectKind::ChooseCohortPartition { .. })
                    })
            }) {
                let chooser_matches_group = group_program_bindings.len() == 1
                    && group.min == 1
                    && group.max == 1
                    && group.chooser == TargetChooser::Controller
                    && group_program_bindings.iter().all(|binding| {
                        effects_by_address
                            .get(&binding.instruction_address)
                            .is_some_and(|effect| {
                                matches!(
                                    effect,
                                    SpellEffectKind::ChooseCohortPartition {
                                        chooser: PlayerRecipient::TargetedPlayer {
                                            group_index: chooser_group,
                                            kind: TargetKind::AnyPlayer | TargetKind::OpponentPlayer,
                                        },
                                        ..
                                    } if *chooser_group as usize == group_index
                                )
                            })
                    });
                if !chooser_matches_group {
                    return Err(
                        "ChooseCohortPartition requires its bound caster-chosen singleton player target group"
                            .into(),
                    );
                }
            }
            if group_program_bindings.iter().any(|binding| {
                effects_by_address
                    .get(&binding.instruction_address)
                    .is_some_and(|effect| matches!(effect, SpellEffectKind::ChooseHandCards { .. }))
            }) {
                let hand_discard_matches_group = group_program_bindings.len() == 1
                    && group.min == 1
                    && group.max == 1
                    && group.chooser == TargetChooser::Controller
                    && group_program_bindings.iter().all(|binding| {
                        effects_by_address
                            .get(&binding.instruction_address)
                            .is_some_and(|effect| {
                                is_private_affected_player_discard_profile(effect)
                            })
                    });
                if !hand_discard_matches_group {
                    return Err(
                        "ChooseHandCards discard requires its own singleton controller-chosen AnyPlayer target group".into(),
                    );
                }
            }
            let targeted_damage_bindings = group_program_bindings
                .iter()
                .filter_map(|binding| {
                    targeted_damages_by_address
                        .get(&binding.instruction_address)
                        .map(|(damage_group, kind)| (binding, *damage_group, *kind))
                })
                .collect::<Vec<_>>();
            if !targeted_damage_bindings.is_empty() {
                let matching_chooser_count = targeted_choosers_by_address
                    .values()
                    .filter(|(chooser_group, kind)| {
                        *chooser_group as usize == group_index
                            && *kind == TargetKind::OpponentPlayer
                    })
                    .count();
                let damage_matches_group = targeted_damage_bindings.len() == 1
                    && targeted_damage_bindings
                        .iter()
                        .all(|(binding, damage_group, kind)| {
                            binding.role_index == 0
                                && *damage_group as usize == group_index
                                && *kind == TargetKind::OpponentPlayer
                        });
                let targeting_profile_matches = targeting.groups.len() == 1
                    && group.min == 1
                    && group.max == 1
                    && group.chooser == TargetChooser::Controller
                    && group_program_bindings.len() == 1
                    && group.distinct_from.is_empty()
                    && group.relation.is_none()
                    && group.cast_cost_expansion.is_none();
                if !damage_matches_group
                    || !targeting_profile_matches
                    || matching_chooser_count != 1
                {
                    return Err(
                        "TargetedPlayer DamagePlayer requires one controller-chosen singleton OpponentPlayer target group bound only to that DamagePlayer and its matching Choose"
                            .into(),
                    );
                }
            }

            let mut bindings = Vec::new();
            for binding in group_program_bindings {
                if effects_by_address
                    .get(&binding.instruction_address)
                    .and_then(|effect| effect.targeted_mass_scope())
                    .is_some_and(|(scope_group, _)| scope_group as usize != group_index)
                {
                    return Err(
                        "targeted-player program instruction must bind its target role to the referenced player group"
                            .into(),
                    );
                }
                let roles = roles_by_address
                    .get(&binding.instruction_address)
                    .ok_or_else(|| {
                        "program target binding references an unknown instruction".to_string()
                    })?;
                let role_index = binding.role_index as usize;
                let role = *roles.get(role_index).ok_or_else(|| {
                    "program target binding references an unknown target role".to_string()
                })?;
                if effects_by_address
                    .get(&binding.instruction_address)
                    .is_some_and(|effect| {
                        matches!(effect, SpellEffectKind::CreateTokenCopies { .. })
                    })
                    && (group.min != 1 || group.max != 1)
                {
                    return Err("CreateTokenCopies requires exactly one source target".into());
                }
                let consumed = bound_roles
                    .get_mut(&binding.instruction_address)
                    .and_then(|roles| roles.get_mut(role_index))
                    .ok_or_else(|| {
                        "program target binding references an unknown target role".to_string()
                    })?;
                if *consumed {
                    return Err("program target role is bound more than once".into());
                }
                *consumed = true;
                bindings.push(TargetBinding {
                    effect_index: binding.instruction_address as usize,
                    role_index,
                    role,
                });
            }
            let mut distinct = std::collections::HashSet::new();
            for &other in &group.distinct_from {
                if other as usize >= targeting.groups.len() || other as usize == group_index {
                    return Err("target group has an invalid distinctness reference".into());
                }
                if !distinct.insert(other) {
                    return Err("target group repeats a distinctness reference".into());
                }
            }
            group.validate_cast_cost_expansion(&bindings)?;
            if let Some(relation) = group.relation {
                relation.validate(group, &bindings)?;
            }
            groups.push(TargetGroupSchema {
                chooser: group.chooser,
                min: group.unconditional_min(),
                max: group.max,
                prompt: target_group_prompt(&targeting.groups, &bindings, group_index, false)?,
                distinct_from: Cow::Borrowed(group.distinct_from.as_slice()),
                relation: group.relation,
                count_from_x: group.count_from_x,
                total_mana_value_at_most: group.unsettled_total_mana_value(&bindings)?,
                bindings,
            });
        }

        validate_cross_group_relations(&groups)?;
        for binding in &program.target_bindings {
            if binding.target_group_index as usize >= groups.len() {
                return Err("program target binding references an unknown target group".into());
            }
        }
        if bound_roles
            .values()
            .any(|roles| roles.iter().any(|bound| !bound))
        {
            return Err(
                "targeted program instruction role must belong to exactly one target group".into(),
            );
        }

        validate_program_creature_target_references(&program.body, &groups)?;
        Ok(Self {
            groups,
            effect_role_counts,
        })
    }

    /// Give each cost-dependent group the shape its chosen costs select. `chosen` reports whether
    /// a condition's option was chosen for this spell.
    pub fn settle_cast_costs(
        &mut self,
        targeting: Option<&'effects TargetingDef>,
        chosen: &dyn Fn(&CastCostReceiptCondition) -> bool,
    ) {
        let authored = targeting.map_or(&[][..], |targeting| &targeting.groups);
        for (group, authored) in self.groups.iter_mut().zip(authored) {
            let Some(expansion) = &authored.cast_cost_expansion else {
                continue;
            };
            (group.min, group.max) = (authored.min, authored.max);
            if chosen(&expansion.condition) {
                continue;
            }
            let replacement = match &expansion.unpaid {
                UnpaidTargets::None => {
                    (group.min, group.max) = (0, 0);
                    continue;
                }
                UnpaidTargets::Count { min, max } => {
                    (group.min, group.max) = (*min, *max);
                    continue;
                }
                UnpaidTargets::Filter(filter) => TargetRole::Filtered(filter),
                UnpaidTargets::StackSpell(filter) => TargetRole::StackSpell(filter),
                UnpaidTargets::GraveyardCard(filter) => TargetRole::GraveyardCard(filter),
            };
            for binding in &mut group.bindings {
                binding.role = replacement;
            }
        }
    }

    /// Bind the announced X to each "X target" count and each "total mana value X or less" limit.
    pub fn settle_x(&mut self, targeting: Option<&TargetingDef>, x: u32) {
        let authored = targeting.map_or(&[][..], |targeting| &targeting.groups);
        for (group, authored) in self.groups.iter_mut().zip(authored) {
            if let Some(count) = group.count_from_x.take() {
                (group.min, group.max) = match count {
                    XTargetCount::UpTo => (group.min, authored.max.min(x)),
                    XTargetCount::Exactly => (x, x),
                };
            }
            if authored.total_mana_value_at_most == Some(TotalManaValueLimit::X) {
                group.total_mana_value_at_most = Some(x);
            }
        }
    }

    fn validate_chosen_target_object_references(
        &self,
        effects: &[SpellEffectKind],
    ) -> Result<(), String> {
        fn collect_effect_references(effect: &SpellEffectKind, references: &mut Vec<(u32, u32)>) {
            match effect {
                SpellEffectKind::PutCounters { count, .. } => {
                    count.chosen_target_object_references(references);
                }
                SpellEffectKind::Conditional { effect, .. }
                | SpellEffectKind::ConditionalCastCost { effect, .. } => {
                    collect_effect_references(effect, references);
                }
                // A reflexive trigger owns a separate target schema compiled with its definition.
                // It must bind its own target-powered amount there, not to this effect list.
                SpellEffectKind::CreateReflexiveTrigger { .. } => {}
                _ => {}
            }
        }

        for (effect_index, effect) in effects.iter().enumerate() {
            let mut references = Vec::new();
            collect_effect_references(effect, &mut references);
            if references.is_empty() {
                continue;
            }

            let roles = effect.target_roles();
            if roles.len() != 1 || !roles[0].is_creature_only() {
                return Err(
                    "a chosen target's characteristic requires one creature-only target on its PutCounters effect"
                        .into(),
                );
            }

            for (group_index, target_index) in references {
                if target_index != 0 {
                    return Err(
                        "a chosen target's characteristic must reference the only target in its group".into(),
                    );
                }
                let group = self.groups.get(group_index as usize).ok_or_else(|| {
                    "a chosen target's characteristic references an absent target group".to_string()
                })?;
                if group.min != 1 || group.max != 1 {
                    return Err(
                        "a chosen target's characteristic requires a mandatory singleton target group".into(),
                    );
                }
                if group.bindings.len() != 1
                    || !group.bindings.iter().any(|binding| {
                        binding.effect_index == effect_index
                            && binding.role_index == 0
                            && binding.role.is_creature_only()
                    })
                {
                    return Err(
                        "a chosen target's characteristic group must bind only its own PutCounters creature target"
                            .into(),
                    );
                }
            }
        }
        Ok(())
    }

    /// Bound role groups of the specialized artifact exchange instruction.
    pub fn artifact_exchange_groups(&self, effect_index: usize) -> Option<(usize, usize)> {
        let group_for = |role_index| {
            self.groups.iter().position(|group| {
                group.bindings.iter().any(|binding| {
                    binding.effect_index == effect_index && binding.role_index == role_index
                })
            })
        };
        Some((group_for(0)?, group_for(1)?))
    }

    pub fn has_targets(&self) -> bool {
        !self.groups.is_empty()
    }

    pub fn effect_is_targeted(&self, effect_index: usize) -> bool {
        self.effect_role_counts
            .get(effect_index)
            .is_some_and(|&count| count > 0)
    }

    fn validate_player_recipient_groups(&self, effects: &[SpellEffectKind]) -> Result<(), String> {
        fn collect_referenced_groups(effect: &SpellEffectKind, groups: &mut Vec<u32>) {
            let referenced_group = match effect {
                SpellEffectKind::CreateTokens {
                    who: super::PlayerRecipient::ControllerOfTargetGroup { group_index },
                    ..
                }
                | SpellEffectKind::Investigate {
                    who: super::PlayerRecipient::ControllerOfTargetGroup { group_index },
                    ..
                }
                | SpellEffectKind::DamagePlayer {
                    who: super::PlayerRecipient::ControllerOfTargetGroup { group_index },
                    ..
                }
                | SpellEffectKind::LoseLife {
                    who: super::PlayerRecipient::ControllerOfTargetGroup { group_index },
                    ..
                }
                | SpellEffectKind::Mill {
                    who: super::PlayerRecipient::ControllerOfTargetGroup { group_index },
                    ..
                }
                | SpellEffectKind::SearchLibrary {
                    who: super::PlayerRecipient::ControllerOfTargetGroup { group_index },
                    ..
                }
                | SpellEffectKind::GrantProtection {
                    chooser: super::PlayerRecipient::ControllerOfTargetGroup { group_index },
                    ..
                } => Some(*group_index),
                _ => None,
            };
            if let Some(group_index) = referenced_group {
                groups.push(group_index);
            }

            if let SpellEffectKind::Conditional { effect, .. } = effect {
                collect_referenced_groups(effect, groups);
            }
        }

        let mut referenced_groups = Vec::new();
        for effect in effects {
            collect_referenced_groups(effect, &mut referenced_groups);
        }

        for group_index in referenced_groups {
            let group = self
                .groups
                .get(group_index as usize)
                .ok_or_else(|| "player recipient references an unknown target group".to_string())?;
            if group.min != 1 || group.max != 1 {
                return Err(
                    "controller-of-target-group recipient requires exactly one target".into(),
                );
            }
            if group.bindings.is_empty()
                || group
                    .bindings
                    .iter()
                    .any(|binding| !binding.role.is_permanent_only())
            {
                return Err(
                    "controller-of-target-group recipient requires a permanent-only target group"
                        .into(),
                );
            }
        }
        Ok(())
    }

    fn validate_chosen_object_references(&self, effects: &[SpellEffectKind]) -> Result<(), String> {
        fn visit(schema: &TargetSchema<'_, '_>, effect: &SpellEffectKind) -> Result<(), String> {
            let SpellEffectKind::ChoosePermanents { constraints, .. } = effect else {
                if let SpellEffectKind::Conditional { condition, effect } = effect {
                    validate_game_condition_target_references(condition, &schema.groups)?;
                    return visit(schema, effect);
                }
                return Ok(());
            };
            for constraint in constraints {
                let PermanentChoiceConstraint::EquipmentAttachableTo { recipient } = constraint
                else {
                    continue;
                };
                let ConditionObjectRef::ChosenTarget {
                    group_index,
                    target_index,
                } = recipient
                else {
                    return Err(
                        "Equipment attachment choice must reference a chosen creature target"
                            .into(),
                    );
                };
                validate_singleton_creature_target_reference(
                    &schema.groups,
                    *group_index,
                    *target_index,
                    false,
                )?;
            }
            Ok(())
        }

        for effect in effects {
            visit(self, effect)?;
        }
        Ok(())
    }
}

fn validate_program_creature_target_references(
    block: &CompiledBlock,
    groups: &[TargetGroupSchema<'_, '_>],
) -> Result<(), String> {
    for instruction in &block.steps {
        match &instruction.kind {
            CompiledInstructionKind::Perform(effect) => {
                validate_program_effect_target_references(effect, groups)?;
            }
            CompiledInstructionKind::If {
                condition, yes, no, ..
            } => {
                validate_program_condition_target_references(condition, groups)?;
                validate_program_creature_target_references(yes, groups)?;
                validate_program_creature_target_references(no, groups)?;
            }
            CompiledInstructionKind::Choose {
                branches,
                otherwise,
                ..
            } => {
                for branch in branches {
                    if let super::CompiledChooseRequirement::GameCondition(condition) =
                        &branch.requirement
                    {
                        validate_game_condition_target_references(condition, groups)?;
                    }
                    validate_program_creature_target_references(&branch.body, groups)?;
                }
                validate_program_creature_target_references(otherwise, groups)?;
            }
            CompiledInstructionKind::ImportCastPayment => {}
        }
    }
    Ok(())
}

fn validate_program_effect_target_references(
    effect: &SpellEffectKind,
    groups: &[TargetGroupSchema<'_, '_>],
) -> Result<(), String> {
    match effect {
        SpellEffectKind::ChoosePermanents { constraints, .. } => {
            for constraint in constraints {
                let PermanentChoiceConstraint::EquipmentAttachableTo { recipient } = constraint
                else {
                    continue;
                };
                let ConditionObjectRef::ChosenTarget {
                    group_index,
                    target_index,
                } = recipient
                else {
                    return Err(
                        "Equipment attachment choice must reference a chosen creature target"
                            .into(),
                    );
                };
                validate_singleton_creature_target_reference(
                    groups,
                    *group_index,
                    *target_index,
                    true,
                )?;
            }
        }
        SpellEffectKind::Conditional { condition, effect } => {
            validate_game_condition_target_references(condition, groups)?;
            validate_program_effect_target_references(effect, groups)?;
        }
        SpellEffectKind::ConditionalCastCost { effect, .. } => {
            validate_program_effect_target_references(effect, groups)?;
        }
        _ => {}
    }
    for amount in effect.amounts() {
        validate_amount_target_references(amount, groups)?;
    }
    Ok(())
}

fn validate_amount_target_references(
    amount: &super::Amount,
    groups: &[TargetGroupSchema<'_, '_>],
) -> Result<(), String> {
    match amount {
        super::Amount::Count(count) => validate_count_target_references(count, groups),
        super::Amount::Conditional { condition, .. } => {
            validate_game_condition_target_references(condition, groups)
        }
        super::Amount::DivideRoundedDown { amount, .. } => {
            validate_amount_target_references(amount, groups)
        }
        super::Amount::CastCost(_)
        | super::Amount::Fixed(_)
        | super::Amount::X
        | super::Amount::EventCount => Ok(()),
    }
}

/// A quantity's exact object (a target's mana value) reads one declared permanent target.
fn validate_count_target_references(
    count: &super::CountExpression,
    groups: &[TargetGroupSchema<'_, '_>],
) -> Result<(), String> {
    for object in count.object_refs() {
        if let ConditionObjectRef::ChosenTarget {
            group_index,
            target_index,
        } = object
        {
            validate_singleton_permanent_target_reference(groups, *group_index, *target_index)?;
        }
    }
    Ok(())
}

fn validate_program_condition_target_references(
    condition: &super::CompiledProgramCondition,
    groups: &[TargetGroupSchema<'_, '_>],
) -> Result<(), String> {
    if let super::CompiledProgramCondition::Game(condition) = condition {
        validate_game_condition_target_references(condition, groups)?;
    }
    Ok(())
}

fn validate_game_condition_target_references(
    condition: &super::GameCondition,
    groups: &[TargetGroupSchema<'_, '_>],
) -> Result<(), String> {
    match condition {
        super::GameCondition::ObjectMatches {
            object:
                ConditionObjectRef::ChosenTarget {
                    group_index,
                    target_index,
                },
            ..
        }
        | super::GameCondition::ObjectControlledBy {
            object:
                ConditionObjectRef::ChosenTarget {
                    group_index,
                    target_index,
                },
            ..
        } => validate_singleton_permanent_target_reference(groups, *group_index, *target_index),
        super::GameCondition::Quantity { count, .. } => {
            validate_count_target_references(count, groups)
        }
        super::GameCondition::AllOf(branches) | super::GameCondition::AnyOf(branches) => {
            for branch in branches {
                validate_game_condition_target_references(branch, groups)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// A bound object's mana value or controller is its current battlefield value, or that generation's
/// last-known value once an earlier instruction moved it (CR 608.2h). `ObjectMatches` reads only the
/// current permanent and is false once it moved. Each needs one optional-or-required singleton
/// permanent target.
fn validate_singleton_permanent_target_reference(
    groups: &[TargetGroupSchema<'_, '_>],
    group_index: u32,
    target_index: u32,
) -> Result<(), String> {
    if target_index != 0 {
        return Err("chosen object reference requires the first target of its group".into());
    }
    let group = groups
        .get(group_index as usize)
        .ok_or_else(|| "chosen object reference uses an unknown target group".to_string())?;
    if group.min > 1
        || group.max != 1
        || group.bindings.is_empty()
        || group
            .bindings
            .iter()
            .any(|binding| !binding.role.is_permanent_only())
    {
        return Err(
            "chosen object reference requires an optional or required singleton permanent target group"
                .into(),
        );
    }
    Ok(())
}

fn validate_singleton_creature_target_reference(
    groups: &[TargetGroupSchema<'_, '_>],
    group_index: u32,
    target_index: u32,
    optional_target_allowed: bool,
) -> Result<(), String> {
    if target_index != 0 {
        return Err("chosen creature reference requires the first target of its group".into());
    }
    let group = groups
        .get(group_index as usize)
        .ok_or_else(|| "chosen creature reference uses an unknown target group".to_string())?;
    if (!optional_target_allowed && group.min != 1)
        || (optional_target_allowed && group.min > 1)
        || group.max != 1
        || group.bindings.is_empty()
        || group
            .bindings
            .iter()
            .any(|binding| !binding.role.is_creature_only())
    {
        let cardinality = if optional_target_allowed {
            "an optional or required singleton"
        } else {
            "a required singleton"
        };
        return Err(format!(
            "chosen creature reference requires {cardinality} creature target group"
        ));
    }
    Ok(())
}

fn collect_program_target_roles<'a>(
    block: &'a CompiledBlock,
    effects: &mut HashMap<u32, &'a SpellEffectKind>,
    roles: &mut HashMap<u32, Vec<TargetRole<'a>>>,
    targeted_choosers: &mut HashMap<u32, (u32, TargetKind)>,
    targeted_damages: &mut HashMap<u32, (u32, TargetKind)>,
) {
    for instruction in &block.steps {
        match &instruction.kind {
            CompiledInstructionKind::ImportCastPayment => {}
            CompiledInstructionKind::Perform(effect) => {
                effects.insert(instruction.instruction_address, effect.as_ref());
                if let Some(target) = program_targeted_player(effect.as_ref()) {
                    targeted_damages.insert(instruction.instruction_address, target);
                }
                let effect_roles = program_effect_target_roles(effect.as_ref());
                roles.insert(instruction.instruction_address, effect_roles);
            }
            CompiledInstructionKind::If { yes, no, .. } => {
                collect_program_target_roles(
                    yes,
                    effects,
                    roles,
                    targeted_choosers,
                    targeted_damages,
                );
                collect_program_target_roles(
                    no,
                    effects,
                    roles,
                    targeted_choosers,
                    targeted_damages,
                );
            }
            CompiledInstructionKind::Choose {
                chooser,
                branches,
                otherwise,
                ..
            } => {
                if let PlayerRecipient::TargetedPlayer { group_index, kind } = chooser {
                    targeted_choosers
                        .insert(instruction.instruction_address, (*group_index, *kind));
                }
                for branch in branches {
                    collect_program_target_roles(
                        &branch.body,
                        effects,
                        roles,
                        targeted_choosers,
                        targeted_damages,
                    );
                }
                collect_program_target_roles(
                    otherwise,
                    effects,
                    roles,
                    targeted_choosers,
                    targeted_damages,
                );
            }
        }
    }
}

impl TargetingDef {
    pub fn requires_per_opponent_targets(&self) -> bool {
        self.groups.iter().any(|group| group.for_each_opponent)
    }

    fn validate_per_opponent_profile(&self, effects: &[SpellEffectKind]) -> Result<(), String> {
        // The expansion appends one group for each opponent, so only the last authored group can
        // be the template: every other group keeps its authored index.
        let Some((group, ordinary)) = self.groups.split_last() else {
            return Err("per-opponent targeting requires a group template".into());
        };
        if !group.for_each_opponent || ordinary.iter().any(|group| group.for_each_opponent) {
            return Err("per-opponent targeting requires one template, as the last group".into());
        }
        let [effect_index] = group.effect_indices.as_slice() else {
            return Err("a per-opponent target group binds exactly one instruction".into());
        };
        if ordinary
            .iter()
            .any(|group| group.effect_indices.contains(effect_index))
        {
            return Err("a per-opponent instruction takes no other target group".into());
        }
        let filter = match effects.get(*effect_index as usize) {
            Some(SpellEffectKind::ReturnToOwnersHand {
                subject: super::EffectSubject::Chosen(filter),
            }) => Some(filter),
            Some(SpellEffectKind::ExilePermanents { subjects }) => match subjects.as_slice() {
                [super::EffectSubject::Chosen(filter)] => Some(filter),
                _ => None,
            },
            _ => None,
        };
        if group.chooser != TargetChooser::Controller
            || group.min != 0
            || group.max != 1
            || !group.distinct_from.is_empty()
            || group.relation.is_some()
            || group.cast_cost_expansion.is_some()
            || !filter.is_some_and(|filter| {
                filter.is_permanent_only() && filter.controller == TargetController::Opponent
            })
        {
            return Err("per-opponent targeting requires an optional controller-chosen opponent permanent and an owner-hand return or an exile".into());
        }
        Ok(())
    }

    pub fn requires_opponent_choice(&self) -> bool {
        self.groups
            .iter()
            .any(|group| group.chooser == TargetChooser::ChosenOpponent)
    }

    pub(crate) fn validate_nonactivated_program(targeting: Option<&Self>) -> Result<(), String> {
        if targeting.is_some_and(Self::requires_per_opponent_targets) {
            return Err(
                "per-opponent targeting requires a flat battlefield activated ability".into(),
            );
        }
        if targeting.is_some_and(Self::requires_opponent_choice) {
            return Err("opponent target choices require a supported activated ability".into());
        }
        Ok(())
    }

    fn validate_kaya_exile_target_binding(
        targeting: Option<&Self>,
        effects: &[SpellEffectKind],
    ) -> Result<(), String> {
        let exile_copy_indices = effects
            .iter()
            .enumerate()
            .filter_map(|(index, effect)| {
                matches!(effect, SpellEffectKind::ExileTargetAndCopyUnlessAura { .. })
                    .then_some(index)
            })
            .collect::<Vec<_>>();
        if exile_copy_indices.is_empty() {
            return Ok(());
        }
        let [effect_index] = exile_copy_indices.as_slice() else {
            return Err(
                "ExileTargetAndCopyUnlessAura requires exactly one target instruction".into(),
            );
        };
        let SpellEffectKind::ExileTargetAndCopyUnlessAura {
            subject: super::EffectSubject::Chosen(filter),
        } = &effects[*effect_index]
        else {
            return Err("ExileTargetAndCopyUnlessAura requires one chosen target".into());
        };
        let expected_filter = ObjectFilter {
            kind: TargetKind::AnyPermanent,
            permanent_types: vec![
                super::PermanentTypeFilter::Creature,
                super::PermanentTypeFilter::Enchantment,
            ],
            ..ObjectFilter::default()
        };
        if **filter != expected_filter {
            return Err(
                "ExileTargetAndCopyUnlessAura requires the Creature-or-Enchantment target filter"
                    .into(),
            );
        }
        let Some(targeting) = targeting else {
            return Err(
                "ExileTargetAndCopyUnlessAura requires one explicit singleton target group".into(),
            );
        };
        let [group] = targeting.groups.as_slice() else {
            return Err("ExileTargetAndCopyUnlessAura requires exactly one target group".into());
        };
        if group.min != 1
            || group.max != 1
            || group.effect_indices.as_slice() != [*effect_index as u32]
            || group.chooser != TargetChooser::Controller
            || !group.distinct_from.is_empty()
            || group.relation.is_some()
            || group.cast_cost_expansion.is_some()
        {
            return Err(
                "ExileTargetAndCopyUnlessAura requires one controller-chosen singleton group bound only to its target role"
                    .into(),
            );
        }
        Ok(())
    }

    pub(crate) fn validate_optional(
        targeting: Option<&Self>,
        effects: &[SpellEffectKind],
    ) -> Result<(), String> {
        if targeting.is_some_and(Self::requires_per_opponent_targets) {
            return Err(
                "per-opponent targeting requires a flat battlefield activated ability".into(),
            );
        }
        if targeting.is_some_and(Self::requires_opponent_choice) {
            return Err("opponent target choices require a supported activated ability".into());
        }
        Self::validate_kaya_exile_target_binding(targeting, effects)?;
        TargetSchema::compile(effects, targeting).map(|_| ())
    }

    pub(crate) fn validate_activation(
        targeting: Option<&Self>,
        effects: &[SpellEffectKind],
        source_zone: super::AbilitySourceZone,
        costs: &[super::AbilityCost],
    ) -> Result<(), String> {
        if targeting.is_some_and(Self::requires_per_opponent_targets)
            && source_zone != super::AbilitySourceZone::Battlefield
        {
            return Err("per-opponent targeting requires a battlefield activated ability".into());
        }
        if targeting.is_some_and(Self::requires_opponent_choice)
            && effects.iter().any(|effect| {
                matches!(
                    effect,
                    SpellEffectKind::DamageTargets {
                        division: super::DamageDivision::ChooseAtCast,
                        ..
                    } | SpellEffectKind::BecomeCopy {
                        mana_value_is_x: true,
                        ..
                    }
                )
            })
        {
            return Err(
                "staged opponent targets do not support damage allocations or X-bound targets"
                    .into(),
            );
        }
        Self::validate_kaya_exile_target_binding(targeting, effects)?;
        let schema = TargetSchema::compile(effects, targeting)?;
        Self::validate_equip_planeswalker_binding(effects, &schema, targeting)?;
        Self::validate_activation_schema(targeting, schema, source_zone, costs)
    }

    fn validate_equip_planeswalker_binding(
        effects: &[SpellEffectKind],
        schema: &TargetSchema<'_, '_>,
        targeting: Option<&Self>,
    ) -> Result<(), String> {
        let mut equip_indices = effects.iter().enumerate().filter_map(|(index, effect)| {
            matches!(effect, SpellEffectKind::EquipPlaneswalker { .. }).then_some(index)
        });
        let Some(effect_index) = equip_indices.next() else {
            return Ok(());
        };
        if equip_indices.next().is_some() {
            return Err("EquipPlaneswalker requires one effect-owned target group".into());
        }
        let [group] = schema.groups.as_slice() else {
            return Err("EquipPlaneswalker requires exactly one target group".into());
        };
        let targeting_group_has_expansion = targeting.is_some_and(|definition| {
            definition.groups.len() != 1 || definition.groups[0].cast_cost_expansion.is_some()
        });
        if group.min != 1
            || group.max != 1
            || group.chooser != TargetChooser::Controller
            || group.bindings.len() != 1
            || group.bindings[0].effect_index != effect_index
            || group.bindings[0].role_index != 0
            || !matches!(group.bindings[0].role, TargetRole::Filtered(_))
            || !group.distinct_from.is_empty()
            || group.relation.is_some()
            || targeting_group_has_expansion
        {
            return Err("EquipPlaneswalker requires one controller-chosen mandatory singleton group bound only to its target role".into());
        }
        Ok(())
    }

    pub(crate) fn validate_activation_program(
        targeting: Option<&Self>,
        program: &CompiledProgram,
        source_zone: super::AbilitySourceZone,
        costs: &[super::AbilityCost],
    ) -> Result<(), String> {
        let schema = TargetSchema::compile_program(program, targeting)?;
        Self::validate_activation_schema(targeting, schema, source_zone, costs)
    }

    fn validate_activation_schema<'effects, 'targeting>(
        targeting: Option<&'targeting Self>,
        schema: TargetSchema<'effects, 'targeting>,
        source_zone: super::AbilitySourceZone,
        costs: &[super::AbilityCost],
    ) -> Result<(), String> {
        if !targeting.is_some_and(Self::requires_opponent_choice) {
            return Ok(());
        }
        let supported_costs = costs.iter().all(|cost| match cost {
            super::AbilityCost::Tap | super::AbilityCost::Untap => true,
            super::AbilityCost::Mana(mana) => !mana.pips.contains(&crate::ManaSymbol::X),
            super::AbilityCost::Loyalty(delta) => *delta > 0,
            _ => false,
        });
        if source_zone != super::AbilitySourceZone::Battlefield || !supported_costs {
            return Err(
                "opponent target choices require battlefield fixed mana, source-tap or positive loyalty costs"
                    .into(),
            );
        }
        // CR 602.3b: controller announcements precede the opponent's announcements.
        // Cardinality and distinctness are the ordinary declared target-group contract.
        let mut opponent_started = false;
        for (index, group) in schema.groups.iter().enumerate() {
            if group.chooser == TargetChooser::ChosenOpponent {
                opponent_started = true;
            } else if opponent_started {
                return Err("controller target groups must precede opponent target groups".into());
            }
            if group.relation.is_some()
                || !group.bindings.iter().all(|binding| {
                    matches!(
                        binding.role,
                        TargetRole::Filtered(_) | TargetRole::CreaturePermanent
                    )
                })
            {
                return Err(
                    "staged opponent choices currently support battlefield and player targets"
                        .into(),
                );
            }
            if targeting.unwrap().groups[index].controlled_by_chooser
                && (group.chooser != TargetChooser::ChosenOpponent
                    || !group
                        .bindings
                        .iter()
                        .all(|binding| binding.role.is_permanent_only()))
            {
                return Err(
                    "chooser-controlled targets require a permanent-only opponent group".into(),
                );
            }
        }
        if targeting
            .into_iter()
            .flat_map(|targeting| &targeting.groups)
            .any(|group| group.cast_cost_expansion.is_some())
        {
            return Err("opponent target choices cannot use spell cast-cost expansion".into());
        }
        Ok(())
    }
}

/// Base kind for a [`ObjectFilter`] — what category of object is targeted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TargetKind {
    /// Player, creature, planeswalker, or battle (CR 115.4).
    #[default]
    AnyTarget,
    /// A creature on the battlefield.
    Creature,
    /// Any player still in the game, including the caster.
    AnyPlayer,
    /// Any player still in the game except the caster.
    OpponentPlayer,
    /// Any permanent on the battlefield (artifact, creature, or land).
    AnyPermanent,
}

/// Card-type predicate shared by spells on the stack and cards in other zones. `None` on a
/// containing field means no type restriction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CardTypeFilter {
    /// A land card with the Basic supertype (Evolving Wilds, Rampant Growth).
    BasicLand,
    /// Any land card, basic or nonbasic.
    Land,
    Enchantment,
    Instant,
    Sorcery,
    /// Matches instants and sorceries (Talrand, Young Pyromancer, Mystical Tutor).
    InstantOrSorcery,
    Creature,
    Artifact,
    /// Matches planeswalker spells and permanents. Loyalty rules remain a separate engine
    /// capability; this vocabulary is also needed by mana restrictions such as Chandra's
    /// Embercat.
    Planeswalker,
    /// Matches battle spells and permanents (CR 310).
    Battle,
    /// Matches any card that does not have the land card type (Coercion, Thoughtseize, and
    /// Cracked Skull).
    Nonland,
    /// Dai Li Indoctrination and Auntie's Sentence exclude both lands and instant/sorcery cards.
    NonlandPermanent,
    /// Matches any object that does not have the creature card type.
    Noncreature,
}

impl CardTypeFilter {
    /// Whether this positive card-type predicate proves that every matching card is a permanent
    /// card (CR 110.4), so it may be put onto the battlefield. Keep the match exhaustive so adding a card-type variant requires an explicit
    /// profile decision.
    pub(crate) const fn proves_permanent_card(self) -> bool {
        match self {
            Self::BasicLand
            | Self::Land
            | Self::Enchantment
            | Self::Creature
            | Self::Artifact
            | Self::Planeswalker
            | Self::Battle
            | Self::NonlandPermanent => true,
            Self::Instant
            | Self::Sorcery
            | Self::InstantOrSorcery
            | Self::Nonland
            | Self::Noncreature => false,
        }
    }
}

/// Characteristics required of a spell target on the stack. Type and inclusive mana-value
/// bounds compose with AND. Equal bounds express an exact mana value (Spell Snare), while a
/// single minimum or maximum supports open-ended filters (Disdainful Stroke).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct StackSpellFilter {
    /// Annul / Get Out type unions and Flashfreeze's color union. As with ObjectFilter,
    /// an OR node has only distinct branches; all leaf fields remain default.
    #[serde(default)]
    pub any_of: Option<Vec<Self>>,
    #[serde(default)]
    pub card_type: Option<CardTypeFilter>,
    /// CR 105.2: matches one of the spell's current colors, including multicolored spells.
    #[serde(default)]
    pub is_color: Option<Color>,
    #[serde(default)]
    pub min_mana_value: Option<u32>,
    #[serde(default)]
    pub max_mana_value: Option<u32>,
    /// The spell's controller relative to the player whose spell or ability uses the filter:
    /// "target spell you control" (Slick Imitator).
    #[serde(default)]
    pub controller: TargetController,
}

/// Spell characteristics that qualify for a source-owned cast-cost reduction (CR 601.2f).
/// Conditions inside one leaf compose with AND; a flat `any_of` composes distinct leaves with OR.
/// This is narrower than [`StackSpellFilter`] because mana-value bounds are not part of the
/// static reduction cohort. Ballyrush Banneret and Dragonlord's Servant use subtype predicates;
/// the five color-crystal reductions use `is_color`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct SpellCostFilter {
    /// A pure, flat OR. Ballyrush Banneret's Kithkin/Soldier clauses share one ability instance,
    /// so a spell matching both alternatives is still one match for that ability.
    #[serde(default)]
    pub any_of: Option<Vec<Self>>,
    #[serde(default)]
    pub card_type: Option<CardTypeFilter>,
    /// CR 105.2: matches one of a spell's current colors, including multicolored spells.
    #[serde(default)]
    pub is_color: Option<Color>,
    /// Every listed subtype must match. Use `any_of` for an Oracle `A or B` sentence.
    #[serde(default)]
    pub required_subtypes: Vec<String>,
}

impl SpellCostFilter {
    pub(crate) fn validate(&self) -> Result<(), String> {
        fn visit<'a>(
            filter: &'a SpellCostFilter,
            leaves: &mut Vec<&'a SpellCostFilter>,
        ) -> Result<(), String> {
            if let Some(branches) = &filter.any_of {
                let mut leaf_fields = filter.clone();
                leaf_fields.any_of = None;
                if leaf_fields != SpellCostFilter::default() || branches.len() < 2 {
                    return Err(
                        "spell cost filter any_of requires a pure OR with at least two alternatives"
                            .into(),
                    );
                }
                for branch in branches {
                    if branch.any_of.is_some() {
                        return Err("spell cost filter any_of must be flat".into());
                    }
                    visit(branch, leaves)?;
                }
                return Ok(());
            }
            if filter.card_type.is_none()
                && filter.is_color.is_none()
                && filter.required_subtypes.is_empty()
            {
                return Err("spell cost filter leaf requires at least one predicate".into());
            }
            if filter
                .required_subtypes
                .iter()
                .any(|subtype| subtype.trim().is_empty())
            {
                return Err("spell cost filter subtype names must not be empty".into());
            }
            let mut subtypes = filter.required_subtypes.iter().collect::<Vec<_>>();
            subtypes.sort_unstable();
            if subtypes.windows(2).any(|pair| pair[0] == pair[1]) {
                return Err("spell cost filter cannot repeat a required subtype".into());
            }
            if leaves.contains(&filter) {
                return Err("spell cost filter cannot repeat an alternative".into());
            }
            leaves.push(filter);
            Ok(())
        }

        visit(self, &mut Vec::new())
    }

    pub fn is_unrestricted(&self) -> bool {
        self == &Self::default()
    }
}

impl StackSpellFilter {
    pub(crate) fn validate(&self) -> Result<(), String> {
        fn visit<'a>(
            filter: &'a StackSpellFilter,
            leaves: &mut Vec<&'a StackSpellFilter>,
        ) -> Result<(), String> {
            if let Some(branches) = &filter.any_of {
                let mut leaf_fields = filter.clone();
                leaf_fields.any_of = None;
                if leaf_fields != StackSpellFilter::default() || branches.len() < 2 {
                    return Err(
                        "stack filter any_of requires a pure OR with at least two alternatives"
                            .into(),
                    );
                }
                for branch in branches {
                    visit(branch, leaves)?;
                }
            } else {
                validate_mana_value_bounds(filter.min_mana_value, filter.max_mana_value)?;
                if filter.controller.requires_trigger_player() {
                    return Err("a stack filter has no trigger player to read".into());
                }
                if leaves.contains(&filter) {
                    return Err("stack filter cannot repeat a terminal filter".into());
                }
                leaves.push(filter);
            }
            Ok(())
        }
        visit(self, &mut Vec::new())
    }

    pub fn is_unrestricted(&self) -> bool {
        self == &Self::default()
    }
}

impl CardTypeFilter {
    /// Short noun phrase for engine-authored cost labels ("Discard a land card"). Engine-authored
    /// display vocabulary, not Oracle prose.
    pub fn noun(self) -> &'static str {
        match self {
            Self::BasicLand => "basic land card",
            Self::Land => "land card",
            Self::Enchantment => "enchantment card",
            Self::Instant => "instant card",
            Self::Sorcery => "sorcery card",
            Self::InstantOrSorcery => "instant or sorcery card",
            Self::Creature => "creature card",
            Self::Artifact => "artifact card",
            Self::Planeswalker => "planeswalker card",
            Self::Battle => "battle card",
            Self::Nonland => "nonland card",
            Self::NonlandPermanent => "nonland permanent card",
            Self::Noncreature => "noncreature card",
        }
    }

    /// Exhaustive list used when an action snapshots the card types it matched at that moment.
    pub const ALL: [Self; 13] = [
        Self::BasicLand,
        Self::Land,
        Self::Enchantment,
        Self::Instant,
        Self::Sorcery,
        Self::InstantOrSorcery,
        Self::Creature,
        Self::Artifact,
        Self::Planeswalker,
        Self::Battle,
        Self::Nonland,
        Self::NonlandPermanent,
        Self::Noncreature,
    ];
}

/// Controller relationship required of a permanent target, relative to the spell or ability
/// controller. This remains independently composable with the other `ObjectFilter` predicates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TargetController {
    /// A permanent controlled by any player.
    #[default]
    Any,
    /// A permanent controlled by the spell or ability's controller ("you control").
    You,
    /// A permanent controlled by an opponent of the spell or ability's controller.
    Opponent,
    /// A permanent not controlled by the spell or ability's controller. Unlike `Opponent`, this
    /// remains correct for teammates in player-set-aware formats.
    NotYou,
    /// A permanent controlled by the event-time defending player of the attack that caused this
    /// triggered ability. Valid only on attack triggers that publish that context.
    DefendingPlayer,
    /// A permanent controlled by the player of the event that caused this triggered ability: "that
    /// player controls", for the player who was dealt the damage (Fear of Burning Alive, Chandra's
    /// Incinerator). Valid only on triggers that publish that player.
    AffectedPlayer,
}

impl TargetController {
    /// Whether this relation reads a player only a trigger event supplies.
    pub(crate) fn requires_trigger_player(self) -> bool {
        matches!(self, Self::DefendingPlayer | Self::AffectedPlayer)
    }
}

/// CR 110.2 ownership is independent of current control. Get Out's targets and Brand's
/// untargeted selection restrict permanents to ones you own under any player's control. Sentinel
/// of Lost Lore's modes restrict exiled cards to ones you own and ones you don't.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TargetOwner {
    #[default]
    Any,
    You,
    NotYou,
}

/// Inclusive comparison against a permanent's current derived power.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PowerComparison {
    AtLeast(u32),
    AtMost(u32),
}

impl PowerComparison {
    /// Compare a signed rules value: a power of -1 is less than 0 (CR 208.1), so a clamped
    /// projection must not be used for these thresholds.
    pub fn matches_signed(self, value: i64) -> bool {
        match self {
            Self::AtLeast(minimum) => value >= i64::from(minimum),
            Self::AtMost(maximum) => value <= i64::from(maximum),
        }
    }
}

/// A noncopiable status designation a permanent can have (CR 701.60b, CR 719.3a). Designations
/// are not abilities and not copiable values: they belong to one battlefield incarnation and end
/// when it leaves (CR 400.7) or when an effect ends them. The engine keeps every designation in
/// one generation-bound store, so filters, conditions and display read them uniformly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PermanentDesignation {
    /// CR 701.60: the suspect keyword action. A suspected permanent has menace and "This creature
    /// can't block" (CR 701.60c) and can't become suspected again (CR 701.60d). Rune-Brand
    /// Juggler's "Sacrifice a suspected creature" cost and Deadly Complication's "target
    /// suspected creature you control" select it through [`ObjectFilter`].
    Suspected,
    /// CR 719.3a: a Case whose solve ability resolved. Only the Case's own solve ability grants it.
    Solved,
    /// CR 702.171b: a permanent whose saddle ability resolved, or that an effect made saddled
    /// (Kolodin, Triumph Caster; Guidelight Matrix). Unlike the other designations it also ends
    /// at the end of the turn (CR 514.2). "Attacks while saddled" triggers and Caustic Bronco's
    /// "if this creature isn't saddled" read it through [`ObjectFilter`].
    Saddled,
}

impl PermanentDesignation {
    /// Public adjective used for display annotations and target prompts.
    pub fn label(self) -> &'static str {
        match self {
            Self::Suspected => "Suspected",
            Self::Solved => "Solved",
            Self::Saddled => "Saddled",
        }
    }

    /// Whether the designation ends during the cleanup step (CR 514.2) as well as when its
    /// permanent leaves the battlefield (CR 400.7).
    pub fn ends_at_cleanup(self) -> bool {
        match self {
            Self::Saddled => true,
            Self::Suspected | Self::Solved => false,
        }
    }
}

/// Authoritative combat designation required by a permanent filter. Keeping the three useful
/// forms in one enum avoids contradictory boolean combinations while covering attacking-only,
/// blocking-only, and the common union used by combat tricks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CombatRole {
    Attacking,
    Blocking,
    AttackingOrBlocking,
}

/// Which player's graveyard a [`GraveyardFilter`] targets. Defaults to [`Controller`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GraveyardOwner {
    /// Only the effect controller's own graveyard ("your graveyard" — Raise Dead, Disentomb).
    #[default]
    Controller,
    /// Any player's graveyard ("a graveyard" — Grim Return, Beacon of Unrest).
    AnyPlayer,
    /// Carrion Locust and Disposal Mummy: a card owned by any opponent.
    Opponent,
    /// "That player's graveyard": the player its trigger's event affected, such as the one dealt
    /// combat damage (Fire Lord Sozin). Only for abilities whose trigger supplies that player.
    AffectedPlayer,
}

/// Relative object identities, shared by Pegasus Courser/Myr Retriever (Source) and
/// Due Diligence (AttachedObject). These are exclusions, never additional targets.
///
/// `TriggerObject` is "other than that creature": the exact incarnation the trigger observed
/// (Pawpatch Recruit). Only a target filter of an ability whose trigger supplies that object may
/// name it; every other filter consumer has no trigger to read and rejects it at load.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetObjectExclusion {
    Source,
    AttachedObject,
    TriggerObject,
}

/// Shared typed target predicate for cost modifiers: Luminous Rebuke inspects a permanent,
/// while No One Left Behind inspects a graveyard card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetMatchFilter {
    Battlefield(ObjectFilter),
    Graveyard(GraveyardFilter),
}

impl TargetMatchFilter {
    pub fn role(&self) -> TargetRole<'_> {
        match self {
            Self::Battlefield(filter) => TargetRole::Filtered(filter),
            Self::Graveyard(filter) => TargetRole::GraveyardCard(filter),
        }
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        match self {
            Self::Battlefield(filter) => {
                filter.validate_target_constraints()?;
                filter.reject_ability_target_constraints()?;
                if !filter.is_permanent_only() {
                    return Err(
                        "target-matching reduction requires permanent or graveyard targets".into(),
                    );
                }
                Ok(())
            }
            Self::Graveyard(filter) => filter.validate_without_effect_context(),
        }
    }
}

fn is_false(value: &bool) -> bool {
    !value
}

/// Graveyard target context, composed with a non-targeting printed-card predicate.
/// Raise Dead restricts the owner and card type; Hoarding Recluse excludes its source identity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct GraveyardFilter {
    #[serde(default)]
    pub excluded_objects: Vec<TargetObjectExclusion>,
    #[serde(default)]
    pub owner: GraveyardOwner,
    /// None permits any printed card; context checks still apply.
    #[serde(default)]
    pub card: Option<ZoneCardFilter>,
    /// Restrict to cards with strictly lower mana value than the exact battlefield event object.
    /// Only supported by `WhenSelfDies` and per-object battlefield departure triggers.
    #[serde(default, skip_serializing_if = "is_false")]
    pub mana_value_less_than_trigger_object: bool,
    /// The card was put into the graveyard this turn from one of these zones. Night Nurse asks for
    /// `Any` ("from anywhere"); Samwise the Stouthearted for `OneOf([Battlefield])`. It reads the
    /// exact object the move made (CR 400.7), so a card that left and came back answers for its
    /// latest entry only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entered_this_turn_from: Option<super::EventZoneSet>,
    /// "With mana value less than or equal to the number of ...", in addition to any bound in
    /// `card`: Squirming Emergence counts the permanent cards in your graveyard. Counted like
    /// [`ObjectFilter::max_mana_value_count`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_mana_value_count: Option<Box<super::CountExpression>>,
}

impl GraveyardFilter {
    /// For a filter outside an effect, which has no trigger object or counted limit to read: a
    /// cost reduction's targets, or the unpaid shape of a cost-dependent target.
    pub(crate) fn validate_without_effect_context(&self) -> Result<(), String> {
        if self.mana_value_less_than_trigger_object {
            return Err(
                "a trigger-object mana value predicate is supported only on a triggered ability's own target"
                    .into(),
            );
        }
        if self.owner == GraveyardOwner::AffectedPlayer {
            return Err(
                "only a triggered ability's own target can name its affected player".into(),
            );
        }
        if self.max_mana_value_count.is_some() {
            return Err(COUNTED_LIMIT_NEEDS_TARGET.into());
        }
        self.validate()
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        if has_duplicates(&self.excluded_objects)
            || self
                .excluded_objects
                .iter()
                .any(|excluded| *excluded != TargetObjectExclusion::Source)
        {
            return Err("graveyard filter requires unique Source exclusions".into());
        }
        if let Some(origins) = &self.entered_this_turn_from {
            origins.validate()?;
        }
        if let Some(count) = &self.max_mana_value_count {
            count.validate_target_limit()?;
        }
        self.card.as_ref().map_or(Ok(()), ZoneCardFilter::validate)
    }
}

/// "Target exiled card with warp" (Blade of the Swarm), "target card you own in exile that has an
/// Adventure" (Sentinel of Lost Lore). `card` is required because a face-down exiled card has no
/// characteristics (CR 406.3a), so it never matches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExiledCardFilter {
    #[serde(default)]
    pub owner: TargetOwner,
    pub card: ZoneCardFilter,
}

/// Where a targeted exiled card goes. Blade of the Swarm uses the library, Runic Repetition the
/// hand, and Sentinel of Lost Lore each of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExiledCardDestination {
    /// The card goes to its owner's hand.
    Hand,
    /// The card goes on the bottom of its owner's library.
    LibraryBottom,
}

/// Where a card returned from the graveyard lands (CR 400.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GraveyardDestination {
    /// The card goes to its owner's hand (Raise Dead, Disentomb, Gravedigger ETB).
    Hand,
    /// The card enters the battlefield under the caster's control. Zombify/Reanimate use the
    /// untapped default; Altanak's hand ability instructs the returned land to enter tapped.
    Battlefield {
        #[serde(default)]
        tapped: bool,
    },
    /// Exile the card.
    Exile,
    /// Put the card on top of its owner's library.
    LibraryTop,
    /// Put the card on the bottom of its owner's library.
    LibraryBottom,
}

fn default_creature_filter() -> ObjectFilter {
    ObjectFilter {
        kind: TargetKind::Creature,
        ..ObjectFilter::default()
    }
}

/// The general, composable object predicate shared by targets, untargeted selections, creature
/// scopes and battlefield counts. Matching an object is only the descriptive half: targeting
/// legality (hexproof, shroud, ward, protection, resolution rechecks; CR 115, 608.2b) stays with
/// the targeting consumers, and wrappers such as [`CreatureScopeFilter`](super::CreatureScopeFilter) own their own relations.
///
/// A leaf combines its base [`TargetKind`] and optional characteristic constraints with AND. An
/// `any_of` node is a pure recursive OR whose other fields remain default. Use only `kind` to get
/// the same semantics as the original five TargetSpec variants; add constraints to narrow further.
///
/// Example RON:
/// - `(kind: AnyTarget)` — any creature or player
/// - `(kind: Creature, excluded_permanent_types: [Artifact])` — non-artifact creature
/// - `(kind: Creature, tapped: true)` — tapped creature (for future use)
/// - `(kind: Creature, not_color: Black)` — nonblack creature (Doom Blade, Terror)
/// - `(kind: Creature, is_color: Green)` — green creature (Perish, Virtue's Ruin)
/// - `(kind: Creature, combat_role: AttackingOrBlocking)` — Divine Verdict, Hunt Down
/// - `(kind: Creature, combat_role: Blocking)` — Dark Endurance
/// - `(kind: Creature, face_down: Some(true))` — "target face-down creature" (Break Open)
/// - `(kind: Creature, controller: You)` — "target creature you control" (Equip, Regenerate,
///   many activated abilities). Enforced at targeting time relative to the activating player.
/// - `(kind: AnyPermanent, controller: Opponent, permanent_types: [Artifact, Enchantment])` —
///   Rambunctious Mutt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ObjectFilter {
    /// A pure disjunction of two or more recursively validated filters. When present, every
    /// leaf field on this node must retain its default value.
    #[serde(default)]
    pub any_of: Option<Vec<Self>>,
    #[serde(default)]
    pub kind: TargetKind,
    /// If Some(true), target must be tapped; Some(false) must be untapped; None = either.
    #[serde(default)]
    pub tapped: Option<bool>,
    /// CR 508/509: optional current combat designation. Combat-only removal and tricks use the
    /// union; Dark Endurance uses the blocking-only form for its target-dependent reduction.
    #[serde(default)]
    pub combat_role: Option<CombatRole>,
    /// CR 105/202.2: if `Some`, the target must NOT be of this color (derived from its mana cost).
    /// Doom Blade ("nonblack creature"), Terror ("nonblack" plus an Artifact exclusion).
    #[serde(default)]
    pub not_color: Option<Color>,
    /// CR 105/202.2: if `Some`, the object must BE of this color — the inclusive mirror of
    /// `not_color`. Perish ("all green creatures") and Virtue's Ruin ("all white creatures") on
    /// the untargeted side; Hydroblast / Pyroblast ("target red permanent") on the targeted side.
    #[serde(default)]
    pub is_color: Option<Color>,
    /// Inclusive lower bound on the number of distinct derived colors (CR 105.2). Multicolored
    /// (CR 105.2b, Infinite Guideline Station) is `Some(2)`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_colors: Option<u8>,
    /// Inclusive upper bound on the number of distinct derived colors. "Exactly two colors"
    /// (Niv-Mizzet, Guildpact) pairs `Some(2)` with `min_colors: Some(2)`; colorless is `Some(0)`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_colors: Option<u8>,
    /// Controller relationship for a permanent target, relative to the spell or ability's
    /// controller. Covers "you control" (Equipment, regeneration) and "an opponent controls"
    /// (Glaring Aegis, Rambunctious Mutt) while composing with every other filter field.
    #[serde(default)]
    pub controller: TargetController,
    /// Relative to the effect controller, independently of `controller` and characteristics.
    #[serde(default)]
    pub owner: TargetOwner,
    /// If true, the object that sourced this spell or ability is not a legal target. The engine
    /// compares full object identity (ObjectId plus zone-change generation), so a card that leaves
    /// and returns is a new object under CR 400.7 and is no longer excluded.
    #[serde(default)]
    pub excluded_objects: Vec<TargetObjectExclusion>,
    /// Optional OR-combined permanent type restriction. For example, Icy Manipulator uses
    /// `[Artifact, Creature, Land]`; an empty list means no additional type restriction.
    #[serde(default)]
    pub permanent_types: Vec<super::PermanentTypeFilter>,
    /// Subtypes every matching permanent must currently have. Behold uses this for choosing a
    /// Dragon you control without turning the selection into a target.
    #[serde(default)]
    pub required_subtypes: Vec<String>,
    /// Subtypes that disqualify the target (for example, Eyeblight's Ending's "non-Elf"
    /// restriction). Empty means no excluded subtypes.
    #[serde(default)]
    pub excluded_subtypes: Vec<String>,
    /// Supertypes every matching permanent must currently have. Legendary-targeting effects use
    /// the positive form; the negative form below expresses nonbasic lands without confusing
    /// Basic with a land subtype.
    #[serde(default)]
    pub required_supertypes: Vec<String>,
    /// Supertypes that disqualify the target. Demolition Field and Ghost Quarter exclude Basic.
    #[serde(default)]
    pub excluded_supertypes: Vec<String>,
    /// If `Some`, only objects whose current layer-one copiable face has this name. Pack Mastiff
    /// and Cylian Sunsinger use name-selected scopes; copied permanents match the name they
    /// acquired rather than their physical card definition id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Optional comparison against current derived power. A noncreature has no power and cannot
    /// match a power-constrained filter.
    #[serde(default)]
    pub power: Option<PowerComparison>,
    /// Optional comparison against current derived toughness. A noncreature has no toughness and
    /// cannot match a toughness-constrained filter. This is deliberately separate from `power`:
    /// CR 608.2b rechecks the characteristic named by the spell, and effects such as Valorous
    /// Stance must not accidentally use power when Oracle says toughness.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toughness: Option<PowerComparison>,
    /// Keywords every matching permanent must currently have. Shared by targeted, untargeted,
    /// and cost-selection predicates (for example Defender on Portcullis Vine / Run Afoul).
    #[serde(default)]
    pub required_keywords: Vec<Keyword>,
    /// Keywords every matching permanent must currently lack. This is the negative counterpart
    /// to `required_keywords` and is shared by targets and untargeted selections.
    #[serde(default)]
    pub excluded_keywords: Vec<Keyword>,
    /// Kraul Whipcracker / Hivespine Wolverine and token sacrifice costs.
    #[serde(default)]
    pub token: Option<bool>,
    /// Haywire Mite and Crush exclude creature artifacts from otherwise matching targets.
    #[serde(default)]
    pub excluded_permanent_types: Vec<super::PermanentTypeFilter>,
    /// Feed the Cauldron and Fatal Push use current mana value, including copy and face rules.
    #[serde(default)]
    pub min_mana_value: Option<u32>,
    #[serde(default)]
    pub max_mana_value: Option<u32>,
    /// "With mana value less than or equal to the number of ...": a target limit that is counted
    /// live, both as the target is chosen and when CR 608.2b rechecks it. Sundering Archaic counts
    /// the colors spent to cast its source, which a spell's own targets cannot. The engine narrows
    /// it to `max_mana_value` where the controller and source are known; anywhere else the filter
    /// matches nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_mana_value_count: Option<Box<super::CountExpression>>,
    /// Rooftop Assassin / Downwind Ambusher observe actual damage to this incarnation.
    #[serde(default)]
    pub was_dealt_damage_this_turn: Option<bool>,
    /// Treacherous Greed / Red Guardian observe this incarnation as a source of actual damage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dealt_damage_this_turn: Option<bool>,
    /// "Creatures that attacked this turn": this incarnation was declared as an attacker in any
    /// combat this turn. One put onto the battlefield attacking never was (CR 508.4). Relentless
    /// Assault, Full Throttle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attacked_this_turn: Option<bool>,
    /// A permanent must currently carry at least one counter of this kind. Floodpits Drowner and
    /// Bounty Hunter targeting use the same physical counter predicate as event filters.
    #[serde(default)]
    pub required_counter: Option<super::CounterKind>,
    /// A permanent must currently carry at least one physical counter of any kind. It is
    /// mutually exclusive with `required_counter`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub requires_any_counter: bool,
    /// Designations every matching permanent must currently have on its current battlefield
    /// incarnation. Rune-Brand Juggler's sacrifice cost and Deadly Complication's target use
    /// `[Suspected]`. A designation is not a characteristic, so this reads no layer.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub required_designations: Vec<PermanentDesignation>,
    /// Designations every matching permanent must currently lack: Rubblebelt Braggart's "if it's
    /// not suspected". The negative counterpart to `required_designations`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub excluded_designations: Vec<PermanentDesignation>,
    /// CR 110.5 / 708.2: if `Some(true)`, the permanent must currently be face down; `Some(false)`
    /// requires face up. Face-up/face-down is a status, not a characteristic, so this reads no
    /// layer. Break Open and Ixidor, Reality Sculptor target face-down creatures; Ixidor's
    /// anthem also scopes "face-down creatures" with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face_down: Option<bool>,
    /// CR 702.168: the permanent must currently have a disguise ability. A face-down permanent
    /// has only the abilities the effect that turned it face down lists, so it never matches.
    /// Expose the Culprit chooses "face-up creatures you control with disguise".
    #[serde(default, skip_serializing_if = "is_false")]
    pub has_disguise: bool,
    /// CR 303.4b: whether an Aura is attached to the permanent, whoever controls that Aura.
    /// Enchanted Being and Wall of Putrid Flesh name damage from "enchanted creatures"; Ramses
    /// Overdark and Venomous Vines target them. `Some(false)` is "that isn't enchanted"
    /// (Brainspoil). Being an Aura is a subtype, so this reads the attachment's own types.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enchanted: Option<bool>,
    /// CR 702.171c / 702.122b-c: the permanent was tapped this turn, as this same object, to pay
    /// the cost of the given keyword ability of this spell or ability's source, as that source
    /// existed (CR 400.7). Giant Beaver's "target creature that saddled it this turn" and The
    /// Gitrog's "a creature that saddled it this turn" use `Saddle`. Like `excluded_objects`, it
    /// is a relation to the source's identity, so it is accepted only where that identity is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tapped_for_source_keyword: Option<super::ActivatedKeyword>,
    /// CR 607.2d: the object must have the quality (creature type or color) chosen by this
    /// source's linked [`super::StaticAbilityDef::AsEntersChoose`] ability: Patchwork Banner's
    /// "creatures you control of the chosen type", Heraldic Banner's "of the chosen color". The
    /// engine narrows the filter to the recorded value, so until then, and when nothing was
    /// recorded, it matches nothing. Only a printed static anthem's scope accepts it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_chosen_quality: Option<crate::AbilityLinkId>,
}

impl ObjectFilter {
    /// True when a terminal predicate relates the object to the source's own identity:
    /// excluding the source or its attached object, or having paid one of its keyword costs.
    /// Untargeted mass wrappers that carry no source identity reject these.
    pub fn has_source_relation(&self) -> bool {
        self.any_terminal_filter_matches(|leaf| {
            !leaf.excluded_objects.is_empty() || leaf.tapped_for_source_keyword.is_some()
        })
    }

    /// The designations this filter asks for when it asks nothing else, so that they can be
    /// answered from last known information (CR 608.2h).
    pub fn only_designations(&self) -> Option<&[PermanentDesignation]> {
        let bare = Self {
            kind: self.kind,
            required_designations: self.required_designations.clone(),
            ..Self::default()
        };
        (matches!(self.kind, TargetKind::AnyPermanent | TargetKind::Creature)
            && !self.required_designations.is_empty()
            && *self == bare)
            .then_some(self.required_designations.as_slice())
    }

    /// Whether a terminal predicate limits mana value by a live count.
    pub fn bounds_mana_value_by_count(&self) -> bool {
        self.any_terminal_filter_matches(|leaf| leaf.max_mana_value_count.is_some())
    }

    /// Whether a terminal predicate excludes the object the ability's trigger observed.
    pub fn excludes_trigger_object(&self) -> bool {
        self.any_terminal_filter_matches(|leaf| {
            leaf.excluded_objects
                .contains(&TargetObjectExclusion::TriggerObject)
        })
    }

    /// For selections other than a spell or ability's own targets. Nothing there binds a trigger's
    /// observed object, so its exclusion would silently match everything, or supplies the source
    /// for a counted mana value limit, which would match nothing.
    pub(crate) fn reject_ability_target_constraints(&self) -> Result<(), String> {
        if self.excludes_trigger_object() {
            return Err(
                "excluding the trigger object requires a triggered ability's target filter".into(),
            );
        }
        if self.bounds_mana_value_by_count() {
            return Err(COUNTED_LIMIT_NEEDS_TARGET.into());
        }
        Ok(())
    }

    /// Default: any creature (the most common implicit filter).
    pub fn default_creature() -> Self {
        default_creature_filter()
    }

    /// Default filter for the equip ability: "target creature you control" (CR 702.6a).
    pub fn default_equip() -> Self {
        ObjectFilter {
            kind: TargetKind::Creature,
            controller: TargetController::You,
            ..ObjectFilter::default()
        }
    }

    /// Validate constraints that depend on the filter representing an actual target. Player and
    /// `AnyTarget` filters cannot carry a permanent-controller predicate, while source exclusion
    /// is meaningful for every object-capable kind (including `AnyTarget`) but never player-only
    /// kinds.
    pub(crate) fn validate_target_constraints(&self) -> Result<(), String> {
        self.reject_linked_choice()?;
        self.validate_tree(true)?;
        self.reject_duplicate_terminal_filters()?;
        Ok(())
    }

    fn validate_target_leaf(&self) -> Result<(), String> {
        self.validate_characteristic_leaf_inner()?;
        if let Some(count) = &self.max_mana_value_count {
            if self.max_mana_value.is_some()
                || !matches!(self.kind, TargetKind::Creature | TargetKind::AnyPermanent)
            {
                return Err(
                    "a counted mana value limit replaces max_mana_value on a permanent target"
                        .into(),
                );
            }
            count.validate_target_limit()?;
        }
        if self.tapped_for_source_keyword.is_some()
            && !matches!(self.kind, TargetKind::Creature | TargetKind::AnyPermanent)
        {
            return Err(format!(
                "keyword-payer filter requires Creature or AnyPermanent kind, got {:?}",
                self.kind
            ));
        }
        if self.controller != TargetController::Any
            && !matches!(self.kind, TargetKind::Creature | TargetKind::AnyPermanent)
        {
            return Err(format!(
                "controller-relative target filter requires Creature or AnyPermanent kind, got {:?}",
                self.kind
            ));
        }
        if !self.excluded_objects.is_empty() && self.is_player() {
            return Err(format!(
                "source-excluding target filter requires an object-capable kind, got {:?}",
                self.kind
            ));
        }
        Ok(())
    }

    /// Reject contradictory characteristic predicates wherever this filter is used, including
    /// untargeted mass effects and sacrifice selections.
    pub(crate) fn validate_characteristic_constraints(&self) -> Result<(), String> {
        self.reject_linked_choice()?;
        self.validate_linked_characteristic_constraints()
    }

    /// As [`Self::validate_characteristic_constraints`], for a consumer whose source's linked
    /// choice the engine binds. The face validator matches the link to its printed choice.
    pub(crate) fn validate_linked_characteristic_constraints(&self) -> Result<(), String> {
        self.reject_ability_target_constraints()?;
        self.validate_tree(false)?;
        self.reject_duplicate_terminal_filters()
    }

    fn reject_linked_choice(&self) -> Result<(), String> {
        if self.any_terminal_filter_matches(|leaf| leaf.source_chosen_quality.is_some()) {
            return Err("source_chosen_quality is only read by a printed anthem's scope".into());
        }
        Ok(())
    }

    fn validate_tree(&self, target_context: bool) -> Result<(), String> {
        if let Some(branches) = &self.any_of {
            let mut leaf_fields = self.clone();
            leaf_fields.any_of = None;
            if leaf_fields != Self::default() {
                return Err("target filter any_of must be a pure OR node".into());
            }
            if branches.len() < 2 {
                return Err("target filter any_of requires at least two alternatives".into());
            }
            for branch in branches {
                branch.validate_tree(target_context)?;
            }
            return Ok(());
        }

        if target_context {
            self.validate_target_leaf()
        } else {
            self.validate_characteristic_leaf()
        }
    }

    fn validate_characteristic_leaf(&self) -> Result<(), String> {
        if self.tapped_for_source_keyword.is_some() {
            return Err(
                "tapped_for_source_keyword relates an object to its source and needs a targeted or \
                 source-identified selection"
                    .into(),
            );
        }
        self.validate_characteristic_leaf_inner()
    }

    fn validate_characteristic_leaf_inner(&self) -> Result<(), String> {
        if self.requires_any_counter && self.required_counter.is_some() {
            return Err(
                "target filter cannot combine any-counter and specific-counter requirements".into(),
            );
        }
        if self.owner != TargetOwner::Any
            && !matches!(self.kind, TargetKind::Creature | TargetKind::AnyPermanent)
        {
            return Err("owner-relative filter requires Creature or AnyPermanent kind".into());
        }
        if self.kind == TargetKind::AnyTarget
            && (self.token.is_some()
                || !self.excluded_permanent_types.is_empty()
                || self.min_mana_value.is_some()
                || self.max_mana_value.is_some()
                || self.was_dealt_damage_this_turn.is_some()
                || self.dealt_damage_this_turn.is_some()
                || self.attacked_this_turn.is_some()
                || self.required_counter.is_some()
                || self.requires_any_counter
                || !self.required_designations.is_empty()
                || !self.excluded_designations.is_empty()
                || self.face_down.is_some()
                || self.has_disguise
                || self.enchanted.is_some()
                || self
                    .excluded_objects
                    .iter()
                    .any(|excluded| *excluded != TargetObjectExclusion::Source))
        {
            return Err(
                "zone characteristic and attachment predicates require a permanent-only kind"
                    .into(),
            );
        }
        if has_duplicates(&self.excluded_objects) {
            return Err("target filter cannot repeat an object exclusion".into());
        }
        validate_mana_value_bounds(self.min_mana_value, self.max_mana_value)?;
        if has_duplicates(&self.excluded_permanent_types) {
            return Err("target filter cannot repeat an excluded permanent type".into());
        }
        if (self.kind == TargetKind::Creature
            && self
                .excluded_permanent_types
                .contains(&super::PermanentTypeFilter::Creature))
            || (!self.permanent_types.is_empty()
                && self
                    .permanent_types
                    .iter()
                    .all(|kind| self.excluded_permanent_types.contains(kind)))
        {
            return Err("target filter excludes every required permanent type".into());
        }
        if self.is_player() && self.has_permanent_only_constraints() {
            return Err(format!(
                "player-only target filter cannot carry permanent-only constraints, got {:?}",
                self.kind
            ));
        }
        if self.min_colors == Some(0) {
            return Err("target filter min_colors must be at least one".into());
        }
        if self.min_colors.is_some_and(|min| min > 5) || self.max_colors.is_some_and(|max| max > 5)
        {
            return Err("target filter color bounds cannot exceed five".into());
        }
        if self
            .min_colors
            .zip(self.max_colors)
            .is_some_and(|(min, max)| min > max)
        {
            return Err("target filter min_colors cannot exceed max_colors".into());
        }
        if self.is_color.is_some() && self.is_color == self.not_color {
            return Err("target filter cannot both require and exclude the same color".into());
        }
        if has_duplicates(&self.permanent_types) {
            return Err("target filter cannot repeat a required permanent type".into());
        }
        if has_duplicates(&self.required_keywords) {
            return Err("target filter cannot repeat a required keyword".into());
        }
        if has_duplicates(&self.excluded_keywords) {
            return Err("target filter cannot repeat an excluded keyword".into());
        }
        if let Some(keyword) = self
            .required_keywords
            .iter()
            .find(|keyword| self.excluded_keywords.contains(keyword))
        {
            return Err(format!(
                "target filter cannot both require and exclude keyword {keyword:?}"
            ));
        }
        if has_duplicates(&self.required_designations)
            || has_duplicates(&self.excluded_designations)
        {
            return Err("target filter cannot repeat a designation predicate".into());
        }
        if let Some(designation) = self
            .required_designations
            .iter()
            .find(|designation| self.excluded_designations.contains(designation))
        {
            return Err(format!(
                "target filter cannot both require and exclude designation {designation:?}"
            ));
        }
        if self
            .required_subtypes
            .iter()
            .chain(self.excluded_subtypes.iter())
            .any(|subtype| subtype.trim().is_empty())
        {
            return Err("target filter subtype names must not be empty".into());
        }
        if has_duplicates(&self.required_subtypes) || has_duplicates(&self.excluded_subtypes) {
            return Err("target filter cannot repeat a subtype predicate".into());
        }
        if self
            .required_subtypes
            .iter()
            .any(|subtype| self.excluded_subtypes.contains(subtype))
        {
            return Err("target filter cannot both require and exclude a subtype".into());
        }
        if self
            .required_supertypes
            .iter()
            .chain(self.excluded_supertypes.iter())
            .any(|supertype| supertype.trim().is_empty())
        {
            return Err("target filter supertype names must not be empty".into());
        }
        if self
            .name
            .as_ref()
            .is_some_and(|name| name.trim().is_empty())
        {
            return Err("target filter name must not be empty".into());
        }
        if has_duplicates(&self.required_supertypes) || has_duplicates(&self.excluded_supertypes) {
            return Err("target filter cannot repeat a supertype predicate".into());
        }
        if self
            .required_supertypes
            .iter()
            .any(|supertype| self.excluded_supertypes.contains(supertype))
        {
            return Err("target filter cannot both require and exclude a supertype".into());
        }
        Ok(())
    }

    fn has_permanent_only_constraints(&self) -> bool {
        self.token.is_some()
            || !self.excluded_permanent_types.is_empty()
            || self.min_mana_value.is_some()
            || self.max_mana_value.is_some()
            || self.max_mana_value_count.is_some()
            || self.was_dealt_damage_this_turn.is_some()
            || self.dealt_damage_this_turn.is_some()
            || self.attacked_this_turn.is_some()
            || self.required_counter.is_some()
            || self.requires_any_counter
            || !self.required_designations.is_empty()
            || !self.excluded_designations.is_empty()
            || self.face_down.is_some()
            || self.has_disguise
            || self.enchanted.is_some()
            || self.tapped_for_source_keyword.is_some()
            || self.tapped.is_some()
            || self.combat_role.is_some()
            || self.not_color.is_some()
            || self.is_color.is_some()
            || self.min_colors.is_some()
            || self.max_colors.is_some()
            || self.controller != TargetController::Any
            || self.owner != TargetOwner::Any
            || !self.excluded_objects.is_empty()
            || !self.permanent_types.is_empty()
            || !self.required_subtypes.is_empty()
            || !self.excluded_subtypes.is_empty()
            || !self.required_supertypes.is_empty()
            || !self.excluded_supertypes.is_empty()
            || self.name.is_some()
            || self.power.is_some()
            || self.toughness.is_some()
            || !self.required_keywords.is_empty()
            || !self.excluded_keywords.is_empty()
            || self.source_chosen_quality.is_some()
    }

    fn reject_duplicate_terminal_filters(&self) -> Result<(), String> {
        let mut leaves = Vec::new();
        self.collect_terminal_filters(&mut leaves);
        if terminal_filters_have_duplicates(&leaves) {
            return Err("target filter cannot contain duplicate terminal predicates".into());
        }
        Ok(())
    }

    fn collect_terminal_filters<'a>(&'a self, out: &mut Vec<&'a Self>) {
        if let Some(branches) = &self.any_of {
            for branch in branches {
                branch.collect_terminal_filters(out);
            }
        } else {
            out.push(self);
        }
    }

    /// True when every terminal predicate satisfies `predicate`.
    pub fn all_terminal_filters_match(&self, predicate: impl Fn(&Self) -> bool + Copy) -> bool {
        self.any_of.as_ref().map_or_else(
            || predicate(self),
            |branches| {
                branches
                    .iter()
                    .all(|branch| branch.all_terminal_filters_match(predicate))
            },
        )
    }

    /// True when at least one terminal predicate satisfies `predicate`.
    pub fn any_terminal_filter_matches(&self, predicate: impl Fn(&Self) -> bool + Copy) -> bool {
        self.any_of.as_ref().map_or_else(
            || predicate(self),
            |branches| {
                branches
                    .iter()
                    .any(|branch| branch.any_terminal_filter_matches(predicate))
            },
        )
    }

    /// True when matching depends on current keywords. Continuous consumers decide with
    /// [`Self::read_layer`] instead, which covers every characteristic.
    pub fn reads_keywords(&self) -> bool {
        self.any_terminal_filter_matches(|leaf| {
            !leaf.required_keywords.is_empty() || !leaf.excluded_keywords.is_empty()
        })
    }

    /// True when matching depends on current power or toughness, which are only final after
    /// layer 7. Continuous layer consumers must reject this.
    pub fn reads_power_or_toughness(&self) -> bool {
        self.read_layer() == Some(super::CharacteristicLayer::PowerToughness)
    }

    /// Admits this predicate as the recipient scope of a continuous effect applied in `writes`
    /// (CR 613.8: see [`super::StaticReadConsumer::LayeredEffectScope`]).
    pub(crate) fn validate_layered_scope(
        &self,
        writes: super::CharacteristicLayer,
    ) -> Result<(), String> {
        super::LayeredReads::battlefield(self.read_layer())
            .validate_for(super::StaticReadConsumer::LayeredEffectScope { writes })
    }

    /// The deepest CR 613.1 layer this predicate's matching reads, or `None` when it reads no
    /// characteristic (tapped status, counters, combat role and history are not characteristics).
    /// Every leaf field is named so a new field cannot compile without a layer decision.
    pub(crate) fn read_layer(&self) -> Option<super::CharacteristicLayer> {
        use super::CharacteristicLayer::{
            Ability, Color, Control, Copy, PowerToughness, Text, Type,
        };
        if let Some(branches) = &self.any_of {
            return branches.iter().map(Self::read_layer).max().flatten();
        }
        let Self {
            any_of: _,
            kind,
            tapped: _,
            combat_role: _,
            not_color,
            is_color,
            min_colors,
            max_colors,
            controller,
            owner: _,
            excluded_objects: _,
            permanent_types,
            required_subtypes,
            excluded_subtypes,
            required_supertypes,
            excluded_supertypes,
            name,
            power,
            toughness,
            required_keywords,
            excluded_keywords,
            token: _,
            excluded_permanent_types,
            min_mana_value,
            max_mana_value,
            max_mana_value_count,
            was_dealt_damage_this_turn: _,
            dealt_damage_this_turn: _,
            attacked_this_turn: _,
            required_counter: _,
            requires_any_counter: _,
            required_designations: _,
            excluded_designations: _,
            face_down: _,
            has_disguise,
            enchanted,
            tapped_for_source_keyword: _,
            source_chosen_quality,
        } = self;
        // Ownership never changes (CR 108.3); counters, damage history, tokenness and
        // designations (CR 701.60b) are not characteristics.
        let reads_types = !matches!(
            kind,
            TargetKind::AnyPermanent | TargetKind::AnyPlayer | TargetKind::OpponentPlayer
        ) || !permanent_types.is_empty()
            || !excluded_permanent_types.is_empty()
            || !required_subtypes.is_empty()
            || !excluded_subtypes.is_empty()
            || !required_supertypes.is_empty()
            || !excluded_supertypes.is_empty();
        [
            (power.is_some() || toughness.is_some(), PowerToughness),
            (
                !required_keywords.is_empty() || !excluded_keywords.is_empty() || *has_disguise,
                Ability,
            ),
            (
                not_color.is_some()
                    || is_color.is_some()
                    || min_colors.is_some()
                    || max_colors.is_some()
                    // A color or a creature type; the later of their layers covers both.
                    || source_chosen_quality.is_some()
                    // Another object's subtype, which the matcher reads from that object's
                    // finished layer-5 snapshot. An earlier layer would have to ask for its own
                    // result, so only layer 6 and later may depend on it.
                    || enchanted.is_some(),
                Color,
            ),
            (reads_types, Type),
            (name.is_some(), Text),
            (*controller != TargetController::Any, Control),
            (
                min_mana_value.is_some()
                    || max_mana_value.is_some()
                    || max_mana_value_count.is_some(),
                Copy,
            ),
        ]
        .into_iter()
        .find_map(|(reads, layer)| reads.then_some(layer))
    }

    /// True when every terminal predicate leaves controller, owner and object exclusions at
    /// their defaults. Untargeted wrappers that own those relations themselves require this.
    pub fn leaves_relations_to_wrapper(&self) -> bool {
        self.all_terminal_filters_match(|leaf| {
            leaf.controller == TargetController::Any
                && leaf.owner == TargetOwner::Any
                && leaf.excluded_objects.is_empty()
                && leaf.tapped_for_source_keyword.is_none()
        })
    }

    /// True for player-only kinds (used by startup validation).
    pub fn is_player(&self) -> bool {
        self.all_terminal_filters_match(|filter| {
            matches!(
                filter.kind,
                TargetKind::AnyPlayer | TargetKind::OpponentPlayer
            )
        })
    }

    /// True when every terminal predicate selects battlefield permanents only.
    pub fn is_permanent_only(&self) -> bool {
        self.all_terminal_filters_match(|filter| {
            matches!(filter.kind, TargetKind::Creature | TargetKind::AnyPermanent)
        })
    }
}

pub(super) fn has_duplicates<T: PartialEq>(values: &[T]) -> bool {
    values
        .iter()
        .enumerate()
        .any(|(index, value)| values[..index].contains(value))
}

pub(super) fn validate_mana_value_bounds(min: Option<u32>, max: Option<u32>) -> Result<(), String> {
    if min.zip(max).is_some_and(|(min, max)| min > max) {
        return Err("filter minimum mana value exceeds maximum".into());
    }
    Ok(())
}

pub(super) fn validate_subtype_predicates(
    required: &[String],
    excluded: &[String],
) -> Result<(), String> {
    if required
        .iter()
        .chain(excluded)
        .any(|value| value.trim().is_empty())
        || has_duplicates(required)
        || has_duplicates(excluded)
        || required.iter().any(|value| excluded.contains(value))
    {
        return Err("filter has empty, duplicate, or contradictory subtype predicates".into());
    }
    Ok(())
}

pub(super) fn terminal_filters_have_duplicates<T: PartialEq>(leaves: &[&T]) -> bool {
    leaves
        .iter()
        .enumerate()
        .any(|(index, leaf)| leaves[..index].contains(leaf))
}

#[cfg(test)]
mod tests {
    #[test]
    fn issue_464_optional_source_damage_filter_preserves_legacy_ron() {
        let filter = ObjectFilter::default();
        let serialized = ron::to_string(&filter).expect("serialize default target filter");
        let has_source_damage_field = |serialized: &str| {
            serialized
                .split(',')
                .any(|field| field.starts_with("dealt_damage_this_turn:"))
        };
        assert!(
            !has_source_damage_field(&serialized),
            "the absent optional predicate must not churn existing generated RON: {serialized}"
        );

        let filter = ObjectFilter {
            dealt_damage_this_turn: Some(true),
            ..ObjectFilter::default()
        };
        let serialized = ron::to_string(&filter).expect("serialize source-damage filter");
        assert!(has_source_damage_field(&serialized));
    }

    #[test]
    fn innkeepers_talent_any_counter_predicate_round_trips_and_omits_false() {
        let with_any_counter = target_filter("(kind: AnyPermanent, requires_any_counter: true)");
        let serialized =
            ron::to_string(&with_any_counter).expect("serialize any-counter target filter");
        assert!(
            serialized.contains("requires_any_counter:true")
                || serialized.contains("requires_any_counter: true"),
            "the true predicate must survive RON serialization: {serialized}"
        );

        let legacy: ObjectFilter =
            ron::from_str("(kind: AnyPermanent)").expect("deserialize the legacy permanent filter");
        let explicit_false = target_filter("(kind: AnyPermanent, requires_any_counter: false)");
        let legacy_ron = ron::to_string(&legacy).expect("serialize legacy filter");
        let false_ron = ron::to_string(&explicit_false).expect("serialize false predicate");
        assert_eq!(
            false_ron, legacy_ron,
            "an absent or false predicate must preserve the legacy filter RON"
        );
        assert!(
            !false_ron.contains("requires_any_counter"),
            "the default false predicate must be omitted: {false_ron}"
        );
    }

    #[test]
    fn innkeepers_talent_any_counter_predicate_validates_permanent_filters_recursively() {
        let valid = target_filter("(kind: AnyPermanent, requires_any_counter: true)");
        assert!(valid.validate_target_constraints().is_ok());

        for source in [
            "(kind: AnyPermanent, requires_any_counter: true, required_counter: Some(PlusOnePlusOne))",
            "(kind: AnyPlayer, requires_any_counter: true)",
            "(kind: AnyTarget, requires_any_counter: true)",
        ] {
            let filter = target_filter(source);
            assert!(
                filter.validate_target_constraints().is_err(),
                "invalid any-counter filter should be rejected: {source}"
            );
        }

        let valid_recursive = target_filter(
            "(any_of: Some([(any_of: Some([(kind: AnyPermanent, requires_any_counter: true), (kind: AnyPermanent, permanent_types: [Artifact])])), (kind: Creature)]))",
        );
        assert!(valid_recursive.validate_target_constraints().is_ok());

        for source in [
            "(any_of: Some([(kind: Creature), (any_of: Some([(kind: AnyPermanent), (kind: AnyPlayer, requires_any_counter: true)]))]))",
            "(requires_any_counter: true, any_of: Some([(kind: AnyPermanent), (kind: Creature)]))",
        ] {
            let filter = target_filter(source);
            assert!(
                filter.validate_target_constraints().is_err(),
                "invalid recursive any-counter filter should be rejected: {source}"
            );
        }
    }

    #[test]
    fn issue_176_rejects_contradictory_characteristic_filters() {
        for source in [
            "(min_mana_value: Some(3), max_mana_value: Some(2))",
            "(kind: Creature, excluded_permanent_types: [Creature])",
            "(kind: AnyPlayer, token: Some(true))",
            "(kind: AnyPlayer, was_dealt_damage_this_turn: Some(true))",
            "(kind: AnyPlayer, dealt_damage_this_turn: Some(true))",
            "(kind: AnyPlayer, attacked_this_turn: Some(true))",
            "(kind: AnyTarget, token: Some(true))",
            "(kind: AnyTarget, max_mana_value: Some(3))",
            "(kind: AnyTarget, dealt_damage_this_turn: Some(true))",
            "(kind: AnyTarget, excluded_objects: [AttachedObject])",
            "(excluded_objects: [Source, Source])",
            "(token: Some(true), any_of: Some([(kind: Creature), (kind: AnyPermanent)]))",
        ] {
            let filter: ObjectFilter = ron::from_str(source).unwrap();
            assert!(filter.validate_target_constraints().is_err(), "{source}");
        }
        for source in [
            "(card: Some((min_mana_value: Some(3), max_mana_value: Some(2))))",
            "(card: Some((required_subtypes: [\"Bear\"], excluded_subtypes: [\"Bear\"])))",
            "(card: Some((required_subtypes: [\"\"])))",
            "(excluded_objects: [AttachedObject])",
            "(excluded_objects: [Source, Source])",
            "(card: Some((has_adventure: Some(true), any_of: Some([(card_type: Some(Creature)), (card_type: Some(Land))]))))",
        ] {
            let filter: GraveyardFilter = ron::from_str(source).unwrap();
            assert!(filter.validate().is_err(), "{source}");
        }
    }
    #[test]
    fn issue_176_rejects_unbound_object_exclusions() {
        for body in [
            "spell_effect: [ApplyCombatRestriction(scope: Matching((kind: Creature, excluded_objects: [AttachedObject])), restriction: (cant_block: true))]",
            "static_abilities: [(ability_id: \"static_01\", presentation: Fallback, definition: ProhibitPermanentChange(change: TurnFaceUp, affected: Permanents((kind: AnyPermanent, excluded_objects: [AttachedObject]))))]",
        ] {
            let card = format!(r#"(id: "test", name: "Test", face_id: "test", types: ["Enchantment"], {body})"#);
            let error = crate::CardRegistry::from_chunks_and_tokens(&[&card], &[]).unwrap_err();
            assert!(matches!(error, crate::registry::RegistryError::InvalidCard { .. }), "{error}");
        }
    }
    use super::*;
    use crate::primitives::EffectContext;
    use crate::primitives::{
        Amount, CountExpression, EffectSubject, PermanentTypeFilter, PlayerRecipient,
        RelativePlayerSet,
    };
    use crate::CounterKind;

    fn target_filter(ron: &str) -> ObjectFilter {
        ron::from_str(ron).expect("deserialize target filter")
    }

    fn graveyard_filter(ron: &str) -> GraveyardFilter {
        ron::from_str(ron).expect("deserialize graveyard filter")
    }

    fn chosen_power_counter_effect(
        group_index: u32,
        target_index: u32,
        target_kind: TargetKind,
    ) -> SpellEffectKind {
        SpellEffectKind::PutCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Count(CountExpression::ObjectCharacteristic {
                characteristic: crate::primitives::ObjectCharacteristic::Power,
                object: ConditionObjectRef::ChosenTarget {
                    group_index,
                    target_index,
                },
            }),
            subject: EffectSubject::Chosen(Box::new(ObjectFilter {
                kind: target_kind,
                ..Default::default()
            })),
        }
    }

    fn target_group(min: u32, max: u32, effect_indices: Vec<u32>) -> TargetingDef {
        TargetingDef {
            groups: vec![TargetGroupDef {
                controlled_by_chooser: false,
                for_each_opponent: false,
                chooser: TargetChooser::Controller,
                min,
                max,
                count_from_x: None,
                total_mana_value_at_most: None,
                prompt: "Choose target creature".into(),
                effect_indices,
                distinct_from: Vec::new(),
                relation: None,
                cast_cost_expansion: None,
            }],
        }
    }

    fn two_target_counter_move() -> SpellEffectKind {
        ron::from_str(
            "MoveCounter(from: Chosen((kind: AnyPermanent, controller: You)), to: (kind: AnyPermanent))",
        )
        .expect("Nesting Grounds' effect")
    }

    #[test]
    fn moving_a_counter_from_the_source_takes_one_mandatory_permanent_target() {
        let cache = |to: &str| -> SpellEffectKind {
            ron::from_str(&format!(
                "MoveCounter(counter: Some(PlusOnePlusOne), from: Source, to: (kind: {to}))"
            ))
            .unwrap()
        };
        let effect = cache("Creature");
        assert!(effect.validate(EffectContext::Ability).is_ok());
        assert!(
            effect.validate(EffectContext::Spell).is_err(),
            "a spell has no source permanent"
        );
        assert!(cache("AnyTarget").validate(EffectContext::Ability).is_err());

        let effects = vec![effect];
        assert!(TargetSchema::compile(&effects, None).is_ok());
        let mut group = counter_move_targeting().groups.remove(0);
        group.distinct_from.clear();
        let compiles = |group: TargetGroupDef| {
            let targeting = TargetingDef {
                groups: vec![group],
            };
            TargetSchema::compile(&effects, Some(&targeting)).is_ok()
        };
        assert!(compiles(group.clone()));
        assert!(!compiles(TargetGroupDef {
            min: 0,
            ..group.clone()
        }));
        assert!(!compiles(TargetGroupDef { max: 2, ..group }));
    }

    fn counter_move_targeting() -> TargetingDef {
        let group = |prompt: &str, distinct_from| TargetGroupDef {
            controlled_by_chooser: false,
            for_each_opponent: false,
            chooser: TargetChooser::Controller,
            min: 1,
            max: 1,
            count_from_x: None,
            total_mana_value_at_most: None,
            prompt: prompt.into(),
            effect_indices: vec![0],
            distinct_from,
            relation: None,
            cast_cost_expansion: None,
        };
        TargetingDef {
            groups: vec![
                group("Choose target permanent you control", vec![1]),
                group("Choose another target permanent", vec![0]),
            ],
        }
    }

    #[test]
    fn nesting_grounds_schema_requires_two_mandatory_distinct_permanent_targets() {
        let effects = vec![two_target_counter_move()];
        let valid = counter_move_targeting();
        assert!(TargetSchema::compile(&effects, Some(&valid)).is_ok());
        assert!(TargetSchema::compile(&effects, None).is_err());

        let mut optional = valid.clone();
        optional.groups[0].min = 0;
        assert!(TargetSchema::compile(&effects, Some(&optional)).is_err());

        let mut multiple = valid.clone();
        multiple.groups[1].max = 2;
        assert!(TargetSchema::compile(&effects, Some(&multiple)).is_err());

        let mut delegated = valid.clone();
        delegated.groups[0].chooser = TargetChooser::ChosenOpponent;
        assert!(TargetSchema::compile(&effects, Some(&delegated)).is_err());

        let mut not_distinct = valid.clone();
        not_distinct.groups[1].distinct_from.clear();
        assert!(TargetSchema::compile(&effects, Some(&not_distinct)).is_err());

        let mut extra_group = valid.clone();
        extra_group.groups.push(TargetGroupDef {
            controlled_by_chooser: false,
            for_each_opponent: false,
            chooser: TargetChooser::Controller,
            min: 1,
            max: 1,
            count_from_x: None,
            total_mana_value_at_most: None,
            prompt: "Unexpected target".into(),
            effect_indices: vec![0],
            distinct_from: Vec::new(),
            relation: None,
            cast_cost_expansion: None,
        });
        assert!(TargetSchema::compile(&effects, Some(&extra_group)).is_err());

        let non_permanent_group = vec![
            two_target_counter_move(),
            SpellEffectKind::DamageTarget {
                amount: Amount::Fixed(1),
                target: ObjectFilter {
                    kind: TargetKind::AnyPlayer,
                    ..Default::default()
                },
            },
        ];
        let mut wrong_effect_role = valid;
        wrong_effect_role.groups[1].effect_indices = vec![1];
        assert!(TargetSchema::compile(&non_permanent_group, Some(&wrong_effect_role)).is_err());
    }

    #[test]
    fn chosen_target_power_schema_requires_its_mandatory_singleton_creature_target() {
        let valid = vec![chosen_power_counter_effect(0, 0, TargetKind::Creature)];
        assert!(TargetSchema::compile(&valid, Some(&target_group(1, 1, vec![0]))).is_ok());

        for effect in [
            chosen_power_counter_effect(1, 0, TargetKind::Creature),
            chosen_power_counter_effect(0, 1, TargetKind::Creature),
        ] {
            assert!(
                TargetSchema::compile(&[effect], Some(&target_group(1, 1, vec![0]))).is_err(),
                "out-of-range target coordinates are rejected"
            );
        }
        assert!(
            TargetSchema::compile(
                &[SpellEffectKind::PutCounters {
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Count(CountExpression::ObjectCharacteristic {
                        characteristic: crate::primitives::ObjectCharacteristic::Power,
                        object: ConditionObjectRef::ChosenTarget {
                            group_index: 0,
                            target_index: 0,
                        }
                    }),
                    subject: EffectSubject::Source,
                }],
                None,
            )
            .is_err(),
            "an unbound count cannot fall back to zero"
        );

        for (min, max) in [(0, 1), (1, 2)] {
            assert!(
                TargetSchema::compile(&valid, Some(&target_group(min, max, vec![0]))).is_err(),
                "optional and multiple target slots are rejected"
            );
        }
        for target_kind in [TargetKind::AnyPlayer, TargetKind::AnyPermanent] {
            let effect = vec![chosen_power_counter_effect(0, 0, target_kind)];
            assert!(
                TargetSchema::compile(&effect, Some(&target_group(1, 1, vec![0]))).is_err(),
                "only a creature target can supply the amount"
            );
        }
    }

    #[test]
    fn chosen_target_power_schema_checks_wrapped_amounts_and_exclusive_effect_binding() {
        let nested = vec![SpellEffectKind::PutCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::DivideRoundedDown {
                amount: Box::new(Amount::Count(CountExpression::Affine {
                    constant: 0,
                    terms: vec![crate::primitives::QuantityTerm {
                        coefficient: 1,
                        quantity: CountExpression::ObjectCharacteristic {
                            characteristic: crate::primitives::ObjectCharacteristic::Power,
                            object: ConditionObjectRef::ChosenTarget {
                                group_index: 0,
                                target_index: 0,
                            },
                        },
                    }],
                })),
                divisor: 2,
            },
            subject: EffectSubject::Chosen(Box::new(ObjectFilter {
                kind: TargetKind::Creature,
                ..Default::default()
            })),
        }];
        assert!(TargetSchema::compile(&nested, Some(&target_group(1, 1, vec![0]))).is_ok());

        let mismatched_nested = vec![SpellEffectKind::Conditional {
            condition: crate::primitives::GameCondition::ControllerLibraryEmpty,
            effect: Box::new(chosen_power_counter_effect(1, 0, TargetKind::Creature)),
        }];
        assert!(
            TargetSchema::compile(&mismatched_nested, Some(&target_group(1, 1, vec![0]))).is_err()
        );

        let extra_binding = vec![
            chosen_power_counter_effect(0, 0, TargetKind::Creature),
            SpellEffectKind::Destroy {
                subject: EffectSubject::Chosen(Box::new(ObjectFilter {
                    kind: TargetKind::Creature,
                    ..Default::default()
                })),
            },
        ];
        assert!(
            TargetSchema::compile(&extra_binding, Some(&target_group(1, 1, vec![0, 1]))).is_err()
        );
    }

    #[test]
    fn chosen_target_power_is_rejected_outside_put_counters_even_when_wrapped() {
        let amount = Amount::DivideRoundedDown {
            amount: Box::new(Amount::Count(CountExpression::Affine {
                constant: 0,
                terms: vec![crate::primitives::QuantityTerm {
                    coefficient: 1,
                    quantity: CountExpression::ObjectCharacteristic {
                        characteristic: crate::primitives::ObjectCharacteristic::Power,
                        object: ConditionObjectRef::ChosenTarget {
                            group_index: 0,
                            target_index: 0,
                        },
                    },
                }],
            })),
            divisor: 2,
        };
        let effect = SpellEffectKind::GainLife {
            amount,
            who: super::PlayerRecipient::Controller,
        };
        assert!(effect
            .validate(crate::primitives::EffectContext::Ability)
            .is_err());
    }

    fn controller_of_target_effects(
        target_kind: TargetKind,
        group_index: u32,
    ) -> Vec<SpellEffectKind> {
        vec![
            SpellEffectKind::DamageTarget {
                amount: Amount::Fixed(4),
                target: ObjectFilter {
                    kind: target_kind,
                    ..Default::default()
                },
            },
            SpellEffectKind::DamagePlayer {
                amount: Amount::Fixed(2),
                who: PlayerRecipient::ControllerOfTargetGroup { group_index },
            },
        ]
    }

    #[test]
    fn controller_of_target_group_requires_an_existing_permanent_only_group() {
        assert!(TargetingDef::validate_optional(
            None,
            &controller_of_target_effects(TargetKind::Creature, 0)
        )
        .is_ok());
        assert!(TargetingDef::validate_optional(
            None,
            &controller_of_target_effects(TargetKind::Creature, 1)
        )
        .is_err());
        assert!(TargetingDef::validate_optional(
            None,
            &controller_of_target_effects(TargetKind::AnyPlayer, 0)
        )
        .is_err());
    }

    #[test]
    fn controller_of_target_group_rejects_optional_or_multiple_targets() {
        let effects = controller_of_target_effects(TargetKind::Creature, 0);
        for (min, max) in [(0, 1), (1, 2)] {
            let targeting = TargetingDef {
                groups: vec![TargetGroupDef {
                    controlled_by_chooser: false,
                    for_each_opponent: false,
                    chooser: Default::default(),
                    min,
                    max,
                    count_from_x: None,
                    total_mana_value_at_most: None,
                    prompt: "Choose a creature".into(),
                    effect_indices: vec![0],
                    distinct_from: Vec::new(),
                    relation: None,
                    cast_cost_expansion: None,
                }],
            };
            assert!(TargetingDef::validate_optional(Some(&targeting), &effects).is_err());
        }
    }

    #[test]
    fn targeted_player_permanent_choice_and_shuffle_are_not_flat_list_operations() {
        let effects = vec![
            SpellEffectKind::ChoosePermanents {
                chooser: PlayerRecipient::TargetedPlayer {
                    group_index: 0,
                    kind: TargetKind::OpponentPlayer,
                },
                filter: ObjectFilter {
                    kind: TargetKind::AnyPermanent,
                    controller: TargetController::You,
                    ..Default::default()
                },
                min: 1,
                max: 1,
                constraints: Vec::new(),
            },
            SpellEffectKind::ReturnToOwnersHand {
                subject: EffectSubject::PreviousEffectObject,
            },
            SpellEffectKind::ShuffleNonlandPermanentsIntoOwnersLibraries {
                players: RelativePlayerSet::TargetedPlayer {
                    group_index: 0,
                    kind: TargetKind::OpponentPlayer,
                },
            },
        ];
        let targeting = TargetingDef {
            groups: vec![TargetGroupDef {
                controlled_by_chooser: false,
                for_each_opponent: false,
                chooser: TargetChooser::Controller,
                min: 1,
                max: 1,
                count_from_x: None,
                total_mana_value_at_most: None,
                prompt: "Choose target opponent".into(),
                effect_indices: vec![0, 2],
                distinct_from: Vec::new(),
                relation: None,
                cast_cost_expansion: None,
            }],
        };
        assert!(TargetingDef::validate_optional(Some(&targeting), &effects).is_ok());
        assert!(SpellEffectKind::validate_list(&effects).is_err());

        let mut mismatched = effects.clone();
        mismatched[2] = SpellEffectKind::ShuffleNonlandPermanentsIntoOwnersLibraries {
            players: RelativePlayerSet::TargetedPlayer {
                group_index: 1,
                kind: TargetKind::OpponentPlayer,
            },
        };
        assert!(TargetingDef::validate_optional(Some(&targeting), &mismatched).is_err());
        assert!(SpellEffectKind::validate_list(&mismatched).is_err());
    }

    #[test]
    fn issue_444_mass_scope_requires_exact_player_group() {
        let effects: Vec<SpellEffectKind> = ron::from_str(
            "[DamageAll(amount: 2, players: TargetedPlayer(group_index: 0, kind: AnyPlayer))]",
        )
        .expect("targeted mass scope parses");
        assert!(
            TargetSchema::compile(&effects, None).is_err(),
            "absent group"
        );
        let group = |min, max| TargetingDef {
            groups: vec![TargetGroupDef {
                controlled_by_chooser: false,
                for_each_opponent: false,
                chooser: Default::default(),
                min,
                max,
                count_from_x: None,
                total_mana_value_at_most: None,
                prompt: "Choose target player".into(),
                effect_indices: vec![0],
                distinct_from: Vec::new(),
                relation: None,
                cast_cost_expansion: None,
            }],
        };
        assert!(TargetSchema::compile(&effects, Some(&group(1, 1))).is_ok());
        assert!(TargetSchema::compile(&effects, Some(&group(0, 1))).is_err());
        assert!(TargetSchema::compile(&effects, Some(&group(1, 2))).is_err());
        let wrong: Vec<SpellEffectKind> = ron::from_str(
            "[DamageAll(amount: 2, players: TargetedPlayer(group_index: 0, kind: Creature))]",
        )
        .expect("wrong kind parses for validation");
        assert!(wrong[0]
            .validate(super::super::EffectContext::Spell)
            .is_err());
        assert!(TargetSchema::compile(&wrong, Some(&group(1, 1))).is_err());
    }

    #[test]
    fn issue_445_targeted_token_recipient_owns_one_player_target() {
        let effects: Vec<SpellEffectKind> = ron::from_str(
            r#"[CreateTokens(token: "treasure", count: 2, who: TargetedPlayer(group_index: 0, kind: AnyPlayer))]"#,
        )
        .expect("targeted token recipient parses");
        assert!(effects[0].needs_target(), "the recipient is a target role");
        assert!(
            TargetSchema::compile(&effects, None).is_err(),
            "an untargeted authoring cannot bind the recipient"
        );
        let group = |min, max, group_count: usize| TargetingDef {
            groups: (0..group_count)
                .map(|_| TargetGroupDef {
                    controlled_by_chooser: false,
                    for_each_opponent: false,
                    chooser: Default::default(),
                    min,
                    max,
                    count_from_x: None,
                    total_mana_value_at_most: None,
                    prompt: "Choose target player".into(),
                    effect_indices: vec![0],
                    distinct_from: Vec::new(),
                    relation: None,
                    cast_cost_expansion: None,
                })
                .collect(),
        };
        assert!(TargetSchema::compile(&effects, Some(&group(1, 1, 1))).is_ok());
        assert!(TargetSchema::compile(&effects, Some(&group(0, 1, 1))).is_err());
        assert!(TargetSchema::compile(&effects, Some(&group(1, 2, 1))).is_err());
        assert!(TargetSchema::compile(&effects, Some(&group(1, 1, 2))).is_err());

        let mismatched: Vec<SpellEffectKind> = ron::from_str(
            r#"[CreateTokens(token: "treasure", count: 2, who: TargetedPlayer(group_index: 1, kind: AnyPlayer))]"#,
        )
        .expect("mismatched group parses for validation");
        assert!(TargetSchema::compile(&mismatched, Some(&group(1, 1, 1))).is_err());

        let wrong: Vec<SpellEffectKind> = ron::from_str(
            r#"[CreateTokens(token: "treasure", count: 2, who: TargetedPlayer(group_index: 0, kind: Creature))]"#,
        )
        .expect("wrong kind parses for validation");
        assert!(wrong[0]
            .validate(super::super::EffectContext::Spell)
            .is_err());
    }

    #[test]
    fn issue_114_disjunctive_filter_shapes_deserialize_and_validate() {
        let make_your_move = target_filter(
            "(any_of: Some([(kind: AnyPermanent, permanent_types: [Artifact]), (kind: AnyPermanent, permanent_types: [Enchantment]), (kind: Creature, power: Some(AtLeast(4)))]))",
        );
        assert!(make_your_move.validate_target_constraints().is_ok());

        let broken_wings = target_filter(
            "(any_of: Some([(kind: AnyPermanent, permanent_types: [Artifact]), (kind: AnyPermanent, permanent_types: [Enchantment]), (kind: Creature, required_keywords: [Flying])]))",
        );
        assert!(broken_wings.validate_target_constraints().is_ok());

        let say_its_name = graveyard_filter(
            "(card: Some((any_of: Some([(card_type: Some(Creature)), (card_type: Some(Land))]))))",
        );
        assert!(say_its_name.validate().is_ok());

        let monastery_messenger = graveyard_filter(
            "(card: Some((card_type: Some(Noncreature), excluded_card_types: [Land])))",
        );
        assert!(monastery_messenger.validate().is_ok());
        assert_eq!(
            monastery_messenger.card.unwrap().excluded_card_types,
            vec![CardTypeFilter::Land]
        );
    }

    #[test]
    fn issue_114_rejects_malformed_target_or_nodes() {
        for (ron, expected) in [
            ("(any_of: Some([]))", "at least two"),
            ("(any_of: Some([(kind: Creature)]))", "at least two"),
            (
                "(kind: Creature, any_of: Some([(kind: Creature), (kind: AnyPermanent)]))",
                "pure OR node",
            ),
            (
                "(any_of: Some([(kind: Creature), (kind: Creature)]))",
                "duplicate terminal",
            ),
            (
                "(any_of: Some([(kind: Creature), (any_of: Some([(kind: AnyPermanent)]))]))",
                "at least two",
            ),
        ] {
            let error = target_filter(ron)
                .validate_target_constraints()
                .expect_err("malformed target filter should fail");
            assert!(
                error.contains(expected),
                "{error:?} did not contain {expected:?}"
            );
        }
    }

    #[test]
    fn issue_114_rejects_contradictory_or_redundant_target_leaves() {
        let invalid = [
            ObjectFilter {
                is_color: Some(Color::Green),
                not_color: Some(Color::Green),
                ..Default::default()
            },
            ObjectFilter {
                permanent_types: vec![PermanentTypeFilter::Artifact],
                excluded_permanent_types: vec![PermanentTypeFilter::Artifact],
                ..Default::default()
            },
            ObjectFilter {
                permanent_types: vec![PermanentTypeFilter::Land],
                excluded_permanent_types: vec![PermanentTypeFilter::Land],
                ..Default::default()
            },
            ObjectFilter {
                permanent_types: vec![PermanentTypeFilter::Creature, PermanentTypeFilter::Creature],
                ..Default::default()
            },
            ObjectFilter {
                required_keywords: vec![Keyword::Flying, Keyword::Flying],
                ..Default::default()
            },
            ObjectFilter {
                excluded_keywords: vec![Keyword::Flying, Keyword::Flying],
                ..Default::default()
            },
            ObjectFilter {
                required_keywords: vec![Keyword::Flying],
                excluded_keywords: vec![Keyword::Flying],
                ..Default::default()
            },
            ObjectFilter {
                excluded_subtypes: vec!["  ".into()],
                ..Default::default()
            },
            ObjectFilter {
                kind: TargetKind::AnyPlayer,
                power: Some(PowerComparison::AtLeast(4)),
                ..Default::default()
            },
            ObjectFilter {
                kind: TargetKind::AnyPlayer,
                toughness: Some(PowerComparison::AtLeast(4)),
                ..Default::default()
            },
        ];

        for filter in invalid {
            assert!(
                filter.validate_target_constraints().is_err(),
                "invalid target leaf unexpectedly passed: {filter:?}"
            );
        }
    }

    #[test]
    fn issue_114_rejects_malformed_or_contradictory_graveyard_filters() {
        for (ron, expected) in [
            ("(card: Some((any_of: Some([]))))", "at least two"),
            ("(card: Some((any_of: Some([(card_type: Some(Creature))]))))", "at least two"),
            (
                "(card: Some((card_type: Some(Artifact), any_of: Some([(card_type: Some(Creature)), (card_type: Some(Land))]))))",
                "pure OR node",
            ),
            (
                "(card: Some((any_of: Some([(card_type: Some(Creature)), (card_type: Some(Creature))]))))",
                "duplicate terminal",
            ),
            (
                "(card: Some((card_type: Some(Land), excluded_card_types: [Land])))",
                "require and exclude",
            ),
            (
                "(card: Some((excluded_card_types: [Creature, Creature])))",
                "duplicate excluded card type",
            ),
        ] {
            let error = graveyard_filter(ron)
                .validate()
                .expect_err("malformed graveyard filter should fail");
            assert!(error.contains(expected), "{error:?} did not contain {expected:?}");
        }
    }

    #[test]
    fn issue_141_target_schema_binds_every_role_exactly_once() {
        let effects = vec![SpellEffectKind::CreatureDealsDamageEqualToPower {
            source: ObjectFilter {
                kind: TargetKind::Creature,
                controller: TargetController::You,
                ..ObjectFilter::default()
            },
            target: ObjectFilter {
                kind: TargetKind::Creature,
                controller: TargetController::Opponent,
                ..ObjectFilter::default()
            },
            power_multiplier: 1,
        }];
        let targeting = TargetingDef {
            groups: vec![
                TargetGroupDef {
                    controlled_by_chooser: false,
                    for_each_opponent: false,
                    chooser: Default::default(),
                    min: 1,
                    max: 1,
                    count_from_x: None,
                    total_mana_value_at_most: None,
                    prompt: "Choose a creature you control".into(),
                    effect_indices: vec![0],
                    distinct_from: vec![1],
                    relation: None,
                    cast_cost_expansion: None,
                },
                TargetGroupDef {
                    controlled_by_chooser: false,
                    for_each_opponent: false,
                    chooser: Default::default(),
                    min: 1,
                    max: 1,
                    count_from_x: None,
                    total_mana_value_at_most: None,
                    prompt: "Choose a creature an opponent controls".into(),
                    effect_indices: vec![0],
                    distinct_from: vec![0],
                    relation: None,
                    cast_cost_expansion: None,
                },
            ],
        };

        let schema = TargetSchema::compile(&effects, Some(&targeting)).expect("valid schema");
        assert_eq!(schema.groups.len(), 2);
        assert_eq!(schema.groups[0].bindings[0].effect_index, 0);
        assert_eq!(schema.groups[0].bindings[0].role_index, 0);
        assert_eq!(schema.groups[1].bindings[0].effect_index, 0);
        assert_eq!(schema.groups[1].bindings[0].role_index, 1);
        assert_eq!(schema.groups[0].distinct_from.as_ref(), [1]);
        assert_eq!(schema.groups[1].distinct_from.as_ref(), [0]);
    }

    #[test]
    fn issue_141_target_roles_cover_each_target_domain() {
        let permanent = SpellEffectKind::DamageTarget {
            amount: crate::primitives::Amount::Fixed(1),
            target: ObjectFilter::default_creature(),
        };
        let creature = SpellEffectKind::Exile {
            subject: EffectSubject::Chosen(Box::new(ObjectFilter::default_creature())),
            linked_exile_id: None,
        };
        let stack = SpellEffectKind::CounterTargetSpell {
            spell_filter: StackSpellFilter {
                card_type: Some(CardTypeFilter::Creature),
                ..Default::default()
            },
            unless_controller_pays: None,
            unless_controller_pays_by_cast_cost: None,
            destination: crate::primitives::SpellCardDestination::Graveyard,
        };
        let graveyard = SpellEffectKind::MoveGraveyardCards {
            filter: GraveyardFilter::default(),
            destination: GraveyardDestination::Hand,
            linked_exile_id: None,
            entry_modifiers: Vec::new(),
            modified_cards: None,
            one_to_battlefield: None,
            attached_to: None,
        };
        assert!(matches!(
            permanent.target_roles().as_slice(),
            [TargetRole::Filtered(_)]
        ));
        assert!(matches!(
            creature.target_roles().as_slice(),
            [TargetRole::Filtered(filter)] if *filter == &ObjectFilter::default_creature()
        ));
        assert!(matches!(
            stack.target_roles().as_slice(),
            [TargetRole::StackSpell(StackSpellFilter {
                card_type: Some(CardTypeFilter::Creature),
                ..
            })]
        ));
        assert!(matches!(
            graveyard.target_roles().as_slice(),
            [TargetRole::GraveyardCard(_)]
        ));

        let effects = vec![permanent];
        let implicit = TargetSchema::compile(&effects, None).expect("implicit schema");
        assert_eq!(implicit.groups.len(), 1);
        assert_eq!(implicit.groups[0].min, 1);
        assert_eq!(implicit.groups[0].max, 1);
        assert_eq!(implicit.groups[0].prompt, "Choose a target");
    }

    #[test]
    fn omitted_target_prompt_uses_validated_group_and_keeps_authored_overrides() {
        let effects = [SpellEffectKind::DamageTarget {
            amount: Amount::Fixed(1),
            target: ObjectFilter {
                controller: TargetController::You,
                ..ObjectFilter::default_creature()
            },
        }];
        let mut targeting: TargetingDef =
            ron::from_str("(groups: [(min: 0, max: 2, effect_indices: [0])])")
                .expect("targeting can omit its prompt");
        let schema = TargetSchema::compile(&effects, Some(&targeting)).unwrap();
        assert_eq!(
            schema.groups[0].prompt,
            "Choose up to two target creatures you control"
        );

        targeting.groups[0].min = 1;
        let schema = TargetSchema::compile(&effects, Some(&targeting)).unwrap();
        assert_eq!(
            schema.groups[0].prompt,
            "Choose one or two target creatures you control"
        );

        let mut restricted = effects.clone();
        let SpellEffectKind::DamageTarget { target, .. } = &mut restricted[0] else {
            unreachable!()
        };
        target.power = Some(PowerComparison::AtLeast(4));
        let schema = TargetSchema::compile(&restricted, Some(&targeting)).unwrap();
        assert_eq!(
            schema.groups[0].prompt,
            "Choose one or two target creatures you control with power 4 or greater"
        );
        targeting.groups[0].prompt = "Choose creatures for this instruction".into();
        let schema = TargetSchema::compile(&restricted, Some(&targeting)).unwrap();
        assert_eq!(
            schema.groups[0].prompt,
            "Choose creatures for this instruction"
        );
    }

    #[test]
    fn issue_107_same_graveyard_is_only_valid_for_graveyard_target_groups() {
        let graveyard_effects = vec![SpellEffectKind::MoveGraveyardCards {
            filter: GraveyardFilter {
                owner: GraveyardOwner::AnyPlayer,
                ..GraveyardFilter::default()
            },
            destination: GraveyardDestination::Exile,
            linked_exile_id: None,
            entry_modifiers: Vec::new(),
            modified_cards: None,
            one_to_battlefield: None,
            attached_to: None,
        }];
        let same_graveyard = TargetingDef {
            groups: vec![TargetGroupDef {
                controlled_by_chooser: false,
                for_each_opponent: false,
                chooser: Default::default(),
                min: 0,
                max: 2,
                count_from_x: None,
                total_mana_value_at_most: None,
                prompt: String::new(),
                effect_indices: vec![0],
                distinct_from: Vec::new(),
                relation: Some(TargetGroupRelation::SameGraveyard),
                cast_cost_expansion: None,
            }],
        };
        let schema = TargetSchema::compile(&graveyard_effects, Some(&same_graveyard)).unwrap();
        assert_eq!(
            schema.groups[0].prompt,
            "Choose up to two target cards from a single graveyard"
        );

        let permanent_effects = vec![SpellEffectKind::DamageTarget {
            amount: Amount::Fixed(1),
            target: ObjectFilter::default_creature(),
        }];
        assert!(TargetSchema::compile(&permanent_effects, Some(&same_graveyard)).is_err());
    }

    #[test]
    fn issue_485_different_controllers_requires_a_multi_target_permanent_group() {
        let bounce = vec![SpellEffectKind::ReturnToOwnersHand {
            subject: super::super::EffectSubject::Chosen(
                Box::new(ObjectFilter::default_creature()),
            ),
        }];
        let group = |min, max| TargetGroupDef {
            controlled_by_chooser: false,
            for_each_opponent: false,
            chooser: Default::default(),
            min,
            max,
            count_from_x: None,
            total_mana_value_at_most: None,
            prompt: String::new(),
            effect_indices: vec![0],
            distinct_from: Vec::new(),
            relation: Some(TargetGroupRelation::DifferentControllers),
            cast_cost_expansion: None,
        };
        let targeting = |group| TargetingDef {
            groups: vec![group],
        };

        let pair = targeting(group(2, 2));
        let schema = TargetSchema::compile(&bounce, Some(&pair)).unwrap();
        assert_eq!(
            schema.groups[0].relation,
            Some(TargetGroupRelation::DifferentControllers)
        );
        assert_eq!(
            schema.groups[0].prompt,
            "Choose 2 target creatures controlled by different players"
        );

        assert!(
            TargetSchema::compile(&bounce, Some(&targeting(group(1, 1)))).is_err(),
            "one target cannot relate to another"
        );
        let mut opponent_chosen = group(2, 2);
        opponent_chosen.chooser = TargetChooser::ChosenOpponent;
        assert!(TargetSchema::compile(&bounce, Some(&targeting(opponent_chosen))).is_err());

        let graveyard = vec![SpellEffectKind::MoveGraveyardCards {
            filter: GraveyardFilter {
                owner: GraveyardOwner::AnyPlayer,
                ..GraveyardFilter::default()
            },
            destination: GraveyardDestination::Exile,
            linked_exile_id: None,
            entry_modifiers: Vec::new(),
            modified_cards: None,
            one_to_battlefield: None,
            attached_to: None,
        }];
        assert!(
            TargetSchema::compile(&graveyard, Some(&targeting(group(2, 2)))).is_err(),
            "graveyard cards have no controller"
        );
        let players = vec![SpellEffectKind::DamageTarget {
            amount: Amount::Fixed(1),
            target: ObjectFilter {
                kind: TargetKind::AnyTarget,
                ..ObjectFilter::default_creature()
            },
        }];
        assert!(
            TargetSchema::compile(&players, Some(&targeting(group(2, 2)))).is_err(),
            "players are not controlled permanents"
        );
    }

    #[test]
    fn same_player_as_must_relate_to_an_earlier_unrelated_single_domain_group() {
        let effects = vec![
            SpellEffectKind::ReturnToOwnersHand {
                subject: super::super::EffectSubject::Chosen(Box::new(
                    ObjectFilter::default_creature(),
                )),
            },
            SpellEffectKind::MoveGraveyardCards {
                filter: GraveyardFilter {
                    owner: GraveyardOwner::AnyPlayer,
                    ..GraveyardFilter::default()
                },
                destination: GraveyardDestination::Exile,
                linked_exile_id: None,
                entry_modifiers: Vec::new(),
                modified_cards: None,
                one_to_battlefield: None,
                attached_to: None,
            },
        ];
        let group = |effect, relation| TargetGroupDef {
            controlled_by_chooser: false,
            for_each_opponent: false,
            chooser: Default::default(),
            min: 1,
            max: 1,
            count_from_x: None,
            total_mana_value_at_most: None,
            prompt: "Choose".into(),
            effect_indices: vec![effect],
            distinct_from: Vec::new(),
            relation,
            cast_cost_expansion: None,
        };
        let compile =
            |groups| TargetSchema::compile(&effects, Some(&TargetingDef { groups })).is_ok();
        use TargetGroupRelation::SamePlayerAs;
        assert!(compile(vec![
            group(0, None),
            group(1, Some(SamePlayerAs(0)))
        ]));
        assert!(
            !compile(vec![group(0, Some(SamePlayerAs(1))), group(1, None)]),
            "must name an earlier group"
        );
        assert!(
            !compile(vec![group(0, None), group(1, Some(SamePlayerAs(1)))]),
            "never itself"
        );
        assert!(
            !compile(vec![group(0, None), group(1, Some(SamePlayerAs(7)))]),
            "a known group"
        );
        assert!(
            !compile(vec![
                group(0, Some(TargetGroupRelation::SameGraveyard)),
                group(1, Some(SamePlayerAs(0)))
            ]),
            "the referenced group declares no relation of its own"
        );
    }

    #[test]
    fn issue_485_relation_satisfaction_compares_every_key_and_fails_closed() {
        use TargetGroupRelation::*;
        assert!(DifferentControllers.is_satisfied_by([Some(1), Some(2), Some(3)]));
        assert!(!DifferentControllers.is_satisfied_by([Some(1), Some(2), Some(1)]));
        assert!(!DifferentControllers.is_satisfied_by([Some(1), None]));
        assert!(SameGraveyard.is_satisfied_by([Some(4), Some(4)]));
        assert!(!SameGraveyard.is_satisfied_by([Some(4), Some(5)]));
        assert!(SameGraveyard.is_satisfied_by(std::iter::empty::<Option<u32>>()));
    }
}
