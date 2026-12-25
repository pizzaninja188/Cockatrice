//! A player's mana pool (CR 106.4) with per-bucket provenance.
//!
//! Mana carries facts about how it was made that later rules consult:
//! - CR 106.6 spending restrictions (Cavern-style "spend only to cast ..." mana),
//! - CR 107.4h snow sources, which alone can pay `{S}`,
//! - firebending's explicit end-of-combat retention exception to CR 106.4.
//!
//! Every pool rule lives here. The public per-color aggregate that `ManaPoolUpdated` publishes is
//! derived from the buckets and never stored separately, so the subsets cannot drift apart.

use std::collections::BTreeMap;
use tricerules_card_model::primitives::ManaRetention;
use tricerules_card_model::ManaAmount;

/// Mana counts by type: W, U, B, R, G and colorless.
#[derive(serde::Serialize, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ManaCounts {
    pub white: u32,
    pub blue: u32,
    pub black: u32,
    pub red: u32,
    pub green: u32,
    pub colorless: u32,
}

impl ManaCounts {
    /// Indexed `[W, U, B, R, G, C]`, the payment planner's `PoolVec` order.
    pub fn as_array(self) -> [u32; 6] {
        [
            self.white,
            self.blue,
            self.black,
            self.red,
            self.green,
            self.colorless,
        ]
    }

    pub fn from_array(values: [u32; 6]) -> Self {
        let [white, blue, black, red, green, colorless] = values;
        ManaCounts {
            white,
            blue,
            black,
            red,
            green,
            colorless,
        }
    }

    pub fn from_amount(amount: ManaAmount) -> Self {
        Self::from_array([amount.w, amount.u, amount.b, amount.r, amount.g, amount.c])
    }

    pub fn to_amount(self) -> ManaAmount {
        let [w, u, b, r, g, c] = self.as_array();
        ManaAmount { w, u, b, r, g, c }
    }

    pub fn total(self) -> u64 {
        self.as_array().into_iter().map(u64::from).sum()
    }

    pub fn is_empty(self) -> bool {
        self.as_array().iter().all(|count| *count == 0)
    }

    pub fn saturating_add(self, other: Self) -> Self {
        let (a, b) = (self.as_array(), other.as_array());
        Self::from_array(std::array::from_fn(|slot| a[slot].saturating_add(b[slot])))
    }

    /// `None` when any type would go negative.
    pub fn checked_sub(self, other: Self) -> Option<Self> {
        let (a, b) = (self.as_array(), other.as_array());
        let mut out = [0; 6];
        for slot in 0..6 {
            out[slot] = a[slot].checked_sub(b[slot])?;
        }
        Some(Self::from_array(out))
    }

    pub fn contains(self, other: Self) -> bool {
        self.checked_sub(other).is_some()
    }
}

/// How a unit of mana was made, as far as later spending rules care.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ManaProvenance {
    /// CR 107.4h: produced by a snow source. Fixed when the mana is produced.
    pub snow: bool,
    /// When this mana stops being retained (CR 106.4; firebending's end-of-combat exception).
    pub retention: ManaRetention,
    /// CR 106.6: the session-stable restriction group, or `None` for unrestricted mana.
    pub restriction_group_id: Option<u32>,
}

impl ManaProvenance {
    /// Unrestricted, nonsnow mana that empties at the end of the step.
    pub const ORDINARY: ManaProvenance = ManaProvenance {
        snow: false,
        retention: ManaRetention::EndOfStep,
        restriction_group_id: None,
    };

    pub fn new(snow: bool, retention: ManaRetention, restriction_group_id: Option<u32>) -> Self {
        ManaProvenance {
            snow,
            retention,
            restriction_group_id,
        }
    }

    pub fn is_restricted(self) -> bool {
        self.restriction_group_id.is_some()
    }

    /// The order in which unrestricted mana is spent on anything other than `{S}`. Flexible
    /// mana is spent last: snow mana is kept for `{S}` and retained mana for later steps,
    /// the longest retained last.
    pub(crate) fn spend_rank(self) -> u8 {
        let retention = match self.retention {
            ManaRetention::EndOfStep => 0,
            ManaRetention::EndOfCombat => 1,
            ManaRetention::EndOfTurn => 2,
        };
        (retention << 1) | u8::from(self.snow)
    }
}

/// One provenance's mana. Restricted buckets are one per producing activation, so undo can
/// remove that exact contribution.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ManaBucket {
    pub provenance: ManaProvenance,
    pub amount: ManaCounts,
}

/// A read-only view of one restricted contribution (CR 106.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RestrictedManaContribution {
    pub restriction_group_id: u32,
    pub amount: ManaAmount,
    pub snow: bool,
}

impl RestrictedManaContribution {
    /// The provenance this contribution was produced with (restricted mana empties per step).
    pub fn provenance(&self) -> ManaProvenance {
        ManaProvenance::new(
            self.snow,
            ManaRetention::EndOfStep,
            Some(self.restriction_group_id),
        )
    }
}

/// A player's mana pool.
///
/// Representation invariants, kept by every method so that equal pools compare and serialize
/// equally (stale-payment checks and replay hashes depend on this):
/// - `ordinary` holds all unrestricted, nonsnow, end-of-step mana;
/// - `tagged` holds the other unrestricted provenances, one nonempty bucket each, ordered by
///   [`ManaProvenance::spend_rank`];
/// - `restricted` holds nonempty restricted contributions in production order.
#[derive(serde::Serialize, Debug, Clone, Default, PartialEq, Eq)]
pub struct ManaPool {
    ordinary: ManaCounts,
    tagged: Vec<ManaBucket>,
    restricted: Vec<ManaBucket>,
}

impl ManaPool {
    /// Unrestricted, nonsnow, end-of-step mana. Direct mutation is for developer commands and
    /// test fixtures, which seed ordinary mana; rules producers use [`ManaPool::add`].
    pub fn ordinary_mut(&mut self) -> &mut ManaCounts {
        &mut self.ordinary
    }

    pub fn add(&mut self, provenance: ManaProvenance, amount: ManaCounts) {
        if amount.is_empty() {
            return;
        }
        if provenance.is_restricted() {
            self.restricted.push(ManaBucket { provenance, amount });
        } else if provenance == ManaProvenance::ORDINARY {
            self.ordinary = self.ordinary.saturating_add(amount);
        } else if let Some(bucket) = self
            .tagged
            .iter_mut()
            .find(|bucket| bucket.provenance == provenance)
        {
            bucket.amount = bucket.amount.saturating_add(amount);
        } else {
            let at = self
                .tagged
                .iter()
                .position(|bucket| bucket.provenance.spend_rank() > provenance.spend_rank())
                .unwrap_or(self.tagged.len());
            self.tagged.insert(at, ManaBucket { provenance, amount });
        }
    }

    /// All unrestricted mana: the pool's public aggregate.
    pub fn unrestricted(&self) -> ManaCounts {
        self.tagged.iter().fold(self.ordinary, |total, bucket| {
            total.saturating_add(bucket.amount)
        })
    }

    /// Restricted mana summed per restriction group, in group-id order (the UI columns).
    pub fn restricted_by_group(&self) -> BTreeMap<u32, ManaCounts> {
        let mut groups: BTreeMap<u32, ManaCounts> = BTreeMap::new();
        for bucket in &self.restricted {
            let group_id = bucket
                .provenance
                .restriction_group_id
                .expect("restricted bucket has a group");
            let entry = groups.entry(group_id).or_default();
            *entry = entry.saturating_add(bucket.amount);
        }
        groups
    }

    /// Restricted contributions in production order, one per producing activation.
    pub fn restricted_contributions(&self) -> Vec<RestrictedManaContribution> {
        self.restricted
            .iter()
            .map(|bucket| RestrictedManaContribution {
                restriction_group_id: bucket
                    .provenance
                    .restriction_group_id
                    .expect("restricted bucket has a group"),
                amount: bucket.amount.to_amount(),
                snow: bucket.provenance.snow,
            })
            .collect()
    }

    /// Unrestricted mana that survives step boundaries (firebending, Branch of Vitu-Ghazi).
    pub fn retained(&self) -> ManaCounts {
        self.tagged
            .iter()
            .filter(|bucket| bucket.provenance.retention > ManaRetention::EndOfStep)
            .fold(ManaCounts::default(), |total, bucket| {
                total.saturating_add(bucket.amount)
            })
    }

    /// Every mana unit in the pool, restricted or not.
    pub fn total(&self) -> ManaCounts {
        self.restricted
            .iter()
            .fold(self.unrestricted(), |total, bucket| {
                total.saturating_add(bucket.amount)
            })
    }

    pub fn is_empty(&self) -> bool {
        self.total().is_empty()
    }

    /// Mana per distinct provenance, in a deterministic order: unrestricted by spend rank, then
    /// restricted provenances in order of first production.
    pub fn by_provenance(&self) -> Vec<(ManaProvenance, ManaCounts)> {
        let mut out = Vec::new();
        if !self.ordinary.is_empty() {
            out.push((ManaProvenance::ORDINARY, self.ordinary));
        }
        for bucket in self.tagged.iter().chain(&self.restricted) {
            match out
                .iter_mut()
                .find(|(provenance, _)| *provenance == bucket.provenance)
            {
                Some((_, amount)) => *amount = amount.saturating_add(bucket.amount),
                None => out.push((bucket.provenance, bucket.amount)),
            }
        }
        out
    }

    /// Mana available with exactly this provenance.
    pub fn available(&self, provenance: ManaProvenance) -> ManaCounts {
        self.by_provenance()
            .into_iter()
            .find(|(candidate, _)| *candidate == provenance)
            .map(|(_, amount)| amount)
            .unwrap_or_default()
    }

    /// Spend `amount` of mana with this provenance. Restricted contributions are drained oldest
    /// first. Returns `false`, changing nothing, when that much is not available.
    pub fn debit(&mut self, provenance: ManaProvenance, amount: ManaCounts) -> bool {
        if !self.available(provenance).contains(amount) {
            return false;
        }
        if provenance == ManaProvenance::ORDINARY {
            self.ordinary = self
                .ordinary
                .checked_sub(amount)
                .expect("checked available");
            return true;
        }
        let buckets = if provenance.is_restricted() {
            &mut self.restricted
        } else {
            &mut self.tagged
        };
        let mut left = amount.as_array();
        for bucket in buckets
            .iter_mut()
            .filter(|bucket| bucket.provenance == provenance)
        {
            let mut have = bucket.amount.as_array();
            for slot in 0..6 {
                let take = left[slot].min(have[slot]);
                have[slot] -= take;
                left[slot] -= take;
            }
            bucket.amount = ManaCounts::from_array(have);
        }
        debug_assert!(left.iter().all(|count| *count == 0));
        buckets.retain(|bucket| !bucket.amount.is_empty());
        true
    }

    /// Undo one production (CR 605 mana-ability undo). Unrestricted mana is removed from its
    /// provenance's bucket; a restricted production removes its own most recent contribution.
    /// A production of no mana ([`ManaPool::add`] stores none) is always undoable.
    pub fn remove_exact(&mut self, provenance: ManaProvenance, amount: ManaCounts) -> bool {
        if amount.is_empty() {
            return true;
        }
        if !provenance.is_restricted() {
            return self.debit(provenance, amount);
        }
        let Some(index) = self
            .restricted
            .iter()
            .rposition(|bucket| bucket.provenance == provenance && bucket.amount == amount)
        else {
            return false;
        };
        self.restricted.remove(index);
        true
    }

    /// CR 106.4: empty the pool.
    pub fn clear(&mut self) {
        *self = ManaPool::default();
    }

    /// CR 106.4 as a step, combat or turn ends: only unrestricted mana kept beyond `boundary`
    /// survives.
    pub fn clear_through(&mut self, boundary: ManaRetention) {
        self.ordinary = ManaCounts::default();
        self.restricted.clear();
        self.tagged
            .retain(|bucket| bucket.provenance.retention > boundary);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counts(values: [u32; 6]) -> ManaCounts {
        ManaCounts::from_array(values)
    }

    const SNOW: ManaProvenance = ManaProvenance {
        snow: true,
        retention: ManaRetention::EndOfStep,
        restriction_group_id: None,
    };
    const RETAINED: ManaProvenance = ManaProvenance {
        snow: false,
        retention: ManaRetention::EndOfCombat,
        restriction_group_id: None,
    };

    fn restricted(group: u32, snow: bool) -> ManaProvenance {
        ManaProvenance::new(snow, ManaRetention::EndOfStep, Some(group))
    }

    #[test]
    fn mana_kept_until_end_of_turn_is_spent_after_mana_kept_until_end_of_combat() {
        let until_end_of_turn = ManaProvenance::new(false, ManaRetention::EndOfTurn, None);
        for order in [[until_end_of_turn, RETAINED], [RETAINED, until_end_of_turn]] {
            let mut pool = ManaPool::default();
            for provenance in order {
                pool.add(provenance, counts([0, 0, 0, 1, 0, 0]));
            }
            let spent_in: Vec<_> = pool.tagged.iter().map(|b| b.provenance).collect();
            assert_eq!(spent_in, [RETAINED, until_end_of_turn]);
        }
    }

    #[test]
    fn equal_contents_have_one_representation_regardless_of_production_order() {
        let mut a = ManaPool::default();
        a.add(RETAINED, counts([0, 0, 0, 1, 0, 0]));
        a.add(SNOW, counts([0, 0, 1, 0, 0, 0]));
        a.add(ManaProvenance::ORDINARY, counts([0, 0, 1, 0, 0, 0]));
        let mut b = ManaPool::default();
        b.add(ManaProvenance::ORDINARY, counts([0, 0, 1, 0, 0, 0]));
        b.add(SNOW, counts([0, 0, 1, 0, 0, 0]));
        b.add(RETAINED, counts([0, 0, 0, 1, 0, 0]));
        assert_eq!(a, b);
        assert_eq!(a.unrestricted(), counts([0, 0, 2, 1, 0, 0]));
        assert_eq!(
            serde_json::to_string(&a).unwrap(),
            serde_json::to_string(&b).unwrap()
        );
    }

    #[test]
    fn restricted_mana_is_outside_the_unrestricted_aggregate_and_grouped_for_display() {
        let mut pool = ManaPool::default();
        pool.ordinary_mut().green = 1;
        pool.add(restricted(2, false), counts([0, 0, 0, 0, 1, 0]));
        pool.add(restricted(1, false), counts([0, 0, 0, 0, 0, 2]));
        pool.add(restricted(2, true), counts([0, 0, 0, 0, 1, 0]));
        assert_eq!(pool.unrestricted(), counts([0, 0, 0, 0, 1, 0]));
        let groups: Vec<_> = pool.restricted_by_group().into_iter().collect();
        assert_eq!(
            groups,
            vec![
                (1, counts([0, 0, 0, 0, 0, 2])),
                (2, counts([0, 0, 0, 0, 2, 0]))
            ]
        );
        assert_eq!(pool.total(), counts([0, 0, 0, 0, 3, 2]));
    }

    #[test]
    fn clearing_a_boundary_keeps_only_unrestricted_mana_retained_beyond_it() {
        let mut pool = ManaPool::default();
        pool.ordinary_mut().red = 2;
        pool.add(SNOW, counts([0, 0, 1, 0, 0, 0]));
        pool.add(RETAINED, counts([0, 0, 0, 1, 0, 0]));
        pool.add(restricted(1, false), counts([1, 0, 0, 0, 0, 0]));
        let turn = ManaProvenance::new(false, ManaRetention::EndOfTurn, None);
        pool.add(turn, counts([0, 0, 0, 0, 1, 0]));
        pool.clear_through(ManaRetention::EndOfStep);
        assert_eq!(pool.unrestricted(), counts([0, 0, 0, 1, 1, 0]));
        assert!(pool.restricted_by_group().is_empty());
        pool.clear_through(ManaRetention::EndOfCombat);
        assert_eq!(pool.unrestricted(), counts([0, 0, 0, 0, 1, 0]));
        pool.clear();
        assert_eq!(pool, ManaPool::default());
    }

    #[test]
    fn debit_spends_only_the_named_provenance_and_fails_without_change() {
        let mut pool = ManaPool::default();
        pool.ordinary_mut().black = 1;
        pool.add(SNOW, counts([0, 0, 1, 0, 0, 0]));
        let before = pool.clone();
        assert!(!pool.debit(SNOW, counts([0, 0, 2, 0, 0, 0])));
        assert_eq!(pool, before);
        assert!(pool.debit(SNOW, counts([0, 0, 1, 0, 0, 0])));
        assert_eq!(pool.available(SNOW), ManaCounts::default());
        assert_eq!(pool.unrestricted(), counts([0, 0, 1, 0, 0, 0]));
        let mut expected = ManaPool::default();
        expected.ordinary_mut().black = 1;
        assert_eq!(pool, expected, "an emptied bucket leaves no trace");
    }

    #[test]
    fn restricted_debits_drain_oldest_contribution_first() {
        let mut pool = ManaPool::default();
        pool.add(restricted(3, false), counts([0, 0, 0, 0, 1, 0]));
        pool.add(restricted(3, false), counts([0, 0, 0, 0, 1, 0]));
        assert!(pool.debit(restricted(3, false), counts([0, 0, 0, 0, 1, 0])));
        assert_eq!(pool.restricted.len(), 1);
        assert!(!pool.debit(restricted(3, true), counts([0, 0, 0, 0, 1, 0])));
    }

    #[test]
    fn remove_exact_undoes_one_production_without_touching_other_provenance() {
        let mut pool = ManaPool::default();
        pool.ordinary_mut().green = 1;
        pool.add(SNOW, counts([0, 0, 0, 0, 1, 0]));
        pool.add(restricted(1, false), counts([0, 0, 0, 0, 1, 0]));
        assert!(!pool.remove_exact(RETAINED, counts([0, 0, 0, 0, 1, 0])));
        assert!(pool.remove_exact(SNOW, counts([0, 0, 0, 0, 1, 0])));
        assert!(!pool.remove_exact(restricted(1, false), counts([0, 0, 0, 0, 2, 0])));
        assert!(pool.remove_exact(restricted(1, false), counts([0, 0, 0, 0, 1, 0])));
        assert_eq!(pool.total(), counts([0, 0, 0, 0, 1, 0]));
    }
}
