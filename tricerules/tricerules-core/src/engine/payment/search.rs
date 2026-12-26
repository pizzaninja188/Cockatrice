//! Bounded search over future mana activations, shared by every action one player could take.
//!
//! The positions reachable by activating mana abilities do not depend on what the mana is for, so
//! one report builds them once: [`PaymentSearch`] is a lazily grown tree whose nodes are engines
//! after one more real activation. Each action walks the tree in the same order and asks only
//! whether the node's pool pays its own cost. The expensive part, cloning and activating, is thus
//! bounded per report, not per spell.
//!
//! The search proves only positive witnesses. A failure is `Unknown` unless [`ManaCeiling`]
//! proves the cost unreachable, which is checked first because it needs no probes.
use super::super::action_availability::proofs::ManaCeiling;
use super::super::read_memo::FrozenEngine;
use super::super::*;
use super::candidates::AbilityInventory;
use super::feasibility::PaymentWitness;
use super::transaction::PreparedPaymentCosts;
use std::cell::{Cell, OnceCell};

/// Probe engines one report may create, across all of its actions.
pub(in crate::engine) const PROBE_LIMIT: usize = 512;

/// Positions one action may check, across all of its announcements.
pub(in crate::engine) const VISIT_LIMIT: usize = 512;

/// Longest chain of mana activations one witness may use. Each level is one small
/// `PaymentSearch::visit` frame (the probe engine is boxed), so a full-depth chain fits a 2 MB
/// thread stack even in debug builds; `board_scaling_tests` holds that bound.
const MAX_ACTIVATION_DEPTH: usize = 64;

pub(in crate::engine) enum SourcePaymentFeasibility {
    Payable,
    Impossible,
    Unknown,
}

/// One candidate mana activation.
pub(super) struct ManaActivation {
    pub oid: ObjectId,
    pub slot: u32,
    pub option: u32,
    pub x: u32,
    pub split: u32,
    pub selections: Vec<rv1::CostSelection>,
    pub flex: Vec<rv1::FlexPipPayment>,
    pub witness: PaymentWitness,
}

/// The mana ability activated to reach a node.
#[derive(Clone, Copy)]
struct Step {
    oid: ObjectId,
    slot: u32,
    option: u32,
}

struct Node {
    engine: FrozenEngine,
    branches: Branches,
}

/// The unexplored and explored continuations of one position.
#[derive(Default)]
struct Branches {
    path: Vec<Step>,
    sources: OnceCell<Vec<Source>>,
}

struct Source {
    oid: ObjectId,
    ability: EffectiveActivatedAbility,
    activations: OnceCell<Vec<Branch>>,
}

struct Branch {
    activation: ManaActivation,
    /// `None` inside the cell: the engine rejected the activation.
    node: OnceCell<Option<Box<Node>>>,
}

/// What one action asks of each position.
struct Query<'a> {
    cost: &'a PreparedPaymentCosts,
    source: rv1::CostObjectRef,
    convoke: bool,
    eligible: &'a dyn Fn(&GameEngine) -> Vec<u32>,
}

pub(in crate::engine) struct PaymentSearch<'a> {
    engine: &'a GameEngine,
    player: PlayerId,
    /// The player's battlefield abilities in the root position.
    inventory: &'a AbilityInventory,
    ceiling: OnceCell<Option<ManaCeiling>>,
    classes: OnceCell<HashMap<ObjectId, ObjectId>>,
    root: Branches,
    probes_left: Cell<usize>,
}

impl<'a> PaymentSearch<'a> {
    pub(in crate::engine) fn new(
        engine: &'a GameEngine,
        player: PlayerId,
        inventory: &'a AbilityInventory,
    ) -> Self {
        Self {
            engine,
            player,
            inventory,
            ceiling: OnceCell::new(),
            classes: OnceCell::new(),
            root: Branches::default(),
            probes_left: Cell::new(PROBE_LIMIT),
        }
    }

    pub(in crate::engine) fn inventory(&self) -> &'a AbilityInventory {
        self.inventory
    }

    /// Whether `cost` can be paid from the pool after some sequence of mana activations.
    /// `visits` is the action's remaining [`VISIT_LIMIT`].
    pub(in crate::engine) fn feasibility(
        &self,
        cost: &PreparedPaymentCosts,
        source: rv1::CostObjectRef,
        convoke: bool,
        eligible: &dyn Fn(&GameEngine) -> Vec<u32>,
        visits: &mut usize,
    ) -> SourcePaymentFeasibility {
        debug_assert_eq!(cost.transaction.player(), self.player);
        let ceiling = self
            .ceiling
            .get_or_init(|| ManaCeiling::new(self.engine, self.player, self.inventory));
        if ceiling
            .as_ref()
            .is_some_and(|ceiling| ceiling.excludes(self.engine, cost, convoke))
        {
            // Announcements proved impossible still count, so an action with many stays bounded.
            *visits = visits.saturating_sub(1);
            return SourcePaymentFeasibility::Impossible;
        }
        let query = Query {
            cost,
            source,
            convoke,
            eligible,
        };
        if self.visit(self.engine, &self.root, &query, visits) {
            SourcePaymentFeasibility::Payable
        } else {
            SourcePaymentFeasibility::Unknown
        }
    }

    /// Depth-first walk. This frame recurses once per activation, so it holds only handles; the
    /// temporaries live in non-inlined helpers whose frames are gone before the next level.
    fn visit(
        &self,
        engine: &GameEngine,
        branches: &Branches,
        query: &Query<'_>,
        visits: &mut usize,
    ) -> bool {
        if *visits == 0 {
            return false;
        }
        *visits -= 1;
        if engine.current_pool_pays(query.cost, query.source, query.convoke, query.eligible) {
            return true;
        }
        // Children of the deepest node would be rejected unexamined; don't clone for them.
        if branches.path.len() + 1 == MAX_ACTIVATION_DEPTH {
            return false;
        }
        for source in branches
            .sources
            .get_or_init(|| self.sources(engine, branches))
        {
            for branch in source
                .activations
                .get_or_init(|| self.activations(engine, branches, source))
            {
                if *visits == 0 {
                    return false;
                }
                if branch.node.get().is_none() {
                    if self.probes_left.get() == 0 {
                        // Nothing later in this order has been explored either.
                        return false;
                    }
                    self.probe(engine, branches, branch);
                }
                if let Some(Some(node)) = branch.node.get() {
                    if self.visit(&node.engine, &node.branches, query, visits) {
                        return true;
                    }
                }
            }
        }
        false
    }

    #[inline(never)]
    fn probe(&self, engine: &GameEngine, branches: &Branches, branch: &Branch) {
        self.probes_left.set(self.probes_left.get() - 1);
        let activation = &branch.activation;
        let node = engine
            .mana_activation_probe(self.player, activation)
            .map(|next| {
                let mut path = branches.path.clone();
                path.push(Step {
                    oid: activation.oid,
                    slot: activation.slot,
                    option: activation.option,
                });
                Box::new(Node {
                    engine: FrozenEngine::new(next),
                    branches: Branches {
                        path,
                        sources: OnceCell::new(),
                    },
                })
            });
        let _ = branch.node.set(node);
    }

    /// The mana abilities to try next. Activations are searched in one canonical order, so each
    /// set of activations is tried once instead of once per ordering, and among interchangeable
    /// sources only the first unused one is tried.
    #[inline(never)]
    fn sources(&self, engine: &GameEngine, branches: &Branches) -> Vec<Source> {
        let Some(idx) = engine.state.player_idx(self.player) else {
            return Vec::new();
        };
        let recomputed;
        let inventory = if branches.path.is_empty() {
            self.inventory
        } else {
            recomputed = engine.state.players[idx]
                .battlefield
                .iter()
                .map(|&oid| (oid, engine.effective_activated_abilities(oid)))
                .collect::<Vec<_>>();
            &recomputed
        };
        let classes = self.classes.get_or_init(|| self.interchangeable_sources());
        let last = branches.path.last().map(|step| (step.oid, step.slot));
        let mut seen = HashSet::new();
        let mut by_id = inventory.iter().collect::<Vec<_>>();
        by_id.sort_by_key(|(oid, _)| *oid);
        let mut skipped = HashSet::new();
        for (oid, abilities) in by_id {
            let usable = abilities.iter().any(|ability| {
                engine.ability_activatable(*oid, ability.slot as usize, &ability.definition)
            });
            if let Some(class) = classes.get(oid).filter(|_| usable) {
                if !seen.insert(*class) {
                    skipped.insert(*oid);
                }
            }
        }
        inventory
            .iter()
            .filter(|(oid, _)| !skipped.contains(oid))
            .flat_map(|(oid, abilities)| abilities.iter().map(move |ability| (*oid, ability)))
            .filter(|&(oid, ability)| {
                ability.definition.is_mana_ability()
                    && last.map_or(true, |last| (oid, ability.slot) >= last)
                    // A tapped or otherwise unactivatable source would only cost a probe for
                    // `activate_ability` to reject it.
                    && engine.ability_activatable(oid, ability.slot as usize, &ability.definition)
            })
            .map(|(oid, ability)| Source {
                oid,
                ability: ability.clone(),
                activations: OnceCell::new(),
            })
            .collect()
    }

    #[inline(never)]
    fn activations(
        &self,
        engine: &GameEngine,
        branches: &Branches,
        source: &Source,
    ) -> Vec<Branch> {
        let Some(idx) = engine.state.player_idx(self.player) else {
            return Vec::new();
        };
        let (oid, ability) = (source.oid, &source.ability);
        // Interchangeable sources make their choices in nondecreasing order: Treasures for red
        // then green are the same as green then red.
        let classes = self.classes.get_or_init(|| self.interchangeable_sources());
        let floor = classes.get(&oid).and_then(|class| {
            branches
                .path
                .iter()
                .rev()
                .find(|step| classes.get(&step.oid) == Some(class))
                .map(|step| (step.slot, step.option))
        });
        let outputs = engine.mana_activation_outputs(oid, &ability.definition);
        let mut branches = Vec::new();
        for selections in engine.mana_activation_selections(self.player, oid, ability) {
            for &(option, x, split) in &outputs {
                if floor.is_some_and(|floor| (ability.slot, option) < floor) {
                    continue;
                }
                for (flex, witness) in
                    engine.mana_activation_witnesses(self.player, idx, oid, ability, &selections, x)
                {
                    branches.push(Branch {
                        activation: ManaActivation {
                            oid,
                            slot: ability.slot,
                            option,
                            x,
                            split,
                            selections: selections.clone(),
                            flex,
                            witness,
                        },
                        node: OnceCell::new(),
                    });
                }
            }
        }
        branches
    }

    /// Sources that differ only in identity, each mapped to the first of its class.
    ///
    /// Only sources whose every activated ability is a mana ability costing just {T} or their own
    /// sacrifice qualify. Any other ability could be the one being paid for, and then it matters
    /// which copy was tapped for mana (two Mind Stones, one drawing with the other's mana).
    #[inline(never)]
    fn interchangeable_sources(&self) -> HashMap<ObjectId, ObjectId> {
        let engine = self.engine;
        let attached_to = engine
            .state
            .objects
            .values()
            .filter_map(|object| match object.attached_to {
                Some(crate::state::AttachmentRecipient::Object(oid)) => Some(oid),
                _ => None,
            })
            .collect::<HashSet<_>>();
        let mut candidates = self
            .inventory
            .iter()
            .filter(|(oid, abilities)| {
                let object = &engine.state.objects[oid];
                !abilities.is_empty()
                    && abilities.iter().all(|ability| {
                        ability.definition.mana_options().is_some()
                            && ability.definition.costs.iter().all(|cost| {
                                matches!(cost, AbilityCost::Tap | AbilityCost::SacrificeSelf)
                            })
                            && ability.definition.activation_limit.is_none()
                    })
                    // One use each: Horn of Ramos taps for mana and is then sacrificed for more,
                    // which the nondecreasing order of choices would lose.
                    && [AbilityCost::Tap, AbilityCost::SacrificeSelf].iter().any(|cost| {
                        abilities
                            .iter()
                            .all(|ability| ability.definition.costs.contains(cost))
                    })
                    && object.counters.is_empty()
                    && object.attached_to.is_none()
                    && object.copiable_values.is_none()
                    && !object.face_down
                    && object.phase_status.is_none()
                    && !attached_to.contains(oid)
            })
            .collect::<Vec<_>>();
        candidates.sort_by_key(|(oid, _)| *oid);
        let same = |a: &(ObjectId, Vec<EffectiveActivatedAbility>),
                    b: &(ObjectId, Vec<EffectiveActivatedAbility>)| {
            let (x, y) = (&engine.state.objects[&a.0], &engine.state.objects[&b.0]);
            x.card_id == y.card_id
                && x.face_up_index == y.face_up_index
                && x.prototyped == y.prototyped
                && x.token_origin.is_some() == y.token_origin.is_some()
                && (x.owner, x.base_controller, x.controller)
                    == (y.owner, y.base_controller, y.controller)
                && (x.tapped, x.summoning_sick) == (y.tapped, y.summoning_sick)
                && a.1.len() == b.1.len()
                && a.1.iter().zip(&b.1).all(|(p, q)| {
                    p.slot == q.slot
                        && p.definition == q.definition
                        && engine.active_mana_options(a.0, &p.definition)
                            == engine.active_mana_options(b.0, &q.definition)
                })
                && engine.characteristics(a.0) == engine.characteristics(b.0)
        };
        let mut firsts: Vec<&(ObjectId, Vec<EffectiveActivatedAbility>)> = Vec::new();
        let mut classes = HashMap::new();
        for candidate in candidates {
            let first = firsts
                .iter()
                .find(|first| same(first, candidate))
                .map(|first| first.0);
            if first.is_none() {
                firsts.push(candidate);
            }
            classes.insert(candidate.0, first.unwrap_or(candidate.0));
        }
        classes
    }
}
