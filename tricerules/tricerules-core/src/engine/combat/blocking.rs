//! CR 509.1b-c complete-declaration feasibility. This graph contains only engine-derived
//! public combat facts; it neither reads card definitions nor mutates game state.
use std::collections::HashMap;

use crate::ObjectId;
use tricerules_proto::ruled::v1::BlockPair;

pub(super) struct BlockGraph {
    pub attackers: Vec<ObjectId>,
    pub blockers: Vec<ObjectId>,
    /// Attacker indices adjacent to each blocker, in deterministic order.
    pub edges: Vec<Vec<usize>>,
    pub minimum: Vec<usize>,
    pub maximum: Vec<Option<usize>>,
    /// Per blocker: "blocks each combat if able" (obeyed by blocking any attacker).
    pub must_block: Vec<bool>,
    /// Per attacker: "must be blocked if able" (obeyed by any nonempty legal blocker group).
    pub must_be_blocked: Vec<bool>,
    /// Per blocker, per attacker: how many "all ... able to block this creature do so" effects
    /// on that attacker name that blocker. Blocking that attacker obeys them all.
    pub pair_requirements: Vec<Vec<usize>>,
}

pub(super) struct BlockAnalysis {
    pub pairs: Vec<BlockPair>,
    pub required: Vec<ObjectId>,
}

impl BlockGraph {
    pub fn count_is_legal(&self, attacker: usize, count: usize) -> bool {
        count == 0
            || (count >= self.minimum[attacker]
                && self.maximum[attacker].is_none_or(|max| count <= max))
    }

    /// Requirements on the blocker that this one block obeys.
    fn edge_requirements(&self, blocker: usize, attacker: usize) -> usize {
        usize::from(self.must_block[blocker]) + self.pair_requirements[blocker][attacker]
    }

    fn has_requirements(&self) -> bool {
        self.must_be_blocked.contains(&true)
            || self
                .edges
                .iter()
                .enumerate()
                .any(|(b, edges)| edges.iter().any(|&a| self.edge_requirements(b, a) > 0))
    }

    /// CR 509.1c: requirements obeyed by a complete declaration of (blocker, attacker) index
    /// pairs. Restrictions are checked separately; this only counts requirements.
    pub fn requirements_obeyed(&self, declaration: &[(usize, usize)]) -> usize {
        let blocking = declaration
            .iter()
            .map(|&(blocker, attacker)| self.edge_requirements(blocker, attacker))
            .sum::<usize>();
        let blocked = (0..self.attackers.len())
            .filter(|&attacker| {
                self.must_be_blocked[attacker]
                    && declaration.iter().any(|(_, blocked)| *blocked == attacker)
            })
            .count();
        blocking + blocked
    }

    /// Requirements of attackers already blocked or still blockable from `available`.
    fn attacker_requirement_bound(&self, counts: &[usize], available: &[usize]) -> usize {
        (0..self.attackers.len())
            .filter(|&a| self.must_be_blocked[a] && (counts[a] > 0 || available[a] > 0))
            .count()
    }

    fn attacker_requirements_obeyed(&self, counts: &[usize]) -> usize {
        (0..self.attackers.len())
            .filter(|&a| self.must_be_blocked[a] && counts[a] > 0)
            .count()
    }

    pub fn maximum_requirements(&self) -> usize {
        self.solve(None, None)
            .expect("empty declaration obeys restrictions")
    }

    pub fn analyze(&self) -> BlockAnalysis {
        let mut pairs = Vec::new();
        let mut required = Vec::new();
        if !self.has_requirements() {
            // With no requirements, every other attacker may remain unblocked. A pair needs
            // only enough neighbors for its own minimum and a compatible maximum.
            let available: Vec<_> = (0..self.attackers.len())
                .map(|a| self.edges.iter().filter(|edges| edges.contains(&a)).count())
                .collect();
            for (b, edges) in self.edges.iter().enumerate() {
                for &a in edges {
                    if available[a] >= self.minimum[a]
                        && self.maximum[a].is_none_or(|max| max >= self.minimum[a])
                    {
                        pairs.push(self.pair(b, a));
                    }
                }
            }
        } else {
            let optimum = self.maximum_requirements();
            for (b, edges) in self.edges.iter().enumerate() {
                for &a in edges {
                    if self.solve(Some((b, a)), None) == Some(optimum) {
                        pairs.push(self.pair(b, a));
                    }
                }
                if self.solve(None, Some(b)) != Some(optimum) {
                    required.push(self.blockers[b]);
                }
            }
        }
        pairs.sort_unstable_by_key(|pair| (pair.blocker_id, pair.attacker_id));
        required.sort_unstable();
        BlockAnalysis { pairs, required }
    }

    fn pair(&self, blocker: usize, attacker: usize) -> BlockPair {
        BlockPair {
            blocker_id: self.blockers[blocker],
            attacker_id: self.attackers[attacker],
        }
    }

    /// Maximize the number of blocker and attacker requirements obeyed, optionally forcing one
    /// edge or forbidding one blocker. No heuristic cutoff may change the answer: a branch stops
    /// early only when it reaches an upper bound on the requirements still obeyable.
    fn solve(&self, forced: Option<(usize, usize)>, omitted: Option<usize>) -> Option<usize> {
        if !self.has_requirements() && forced.is_none() {
            return Some(0);
        }
        // The blocks each blocker may still choose, those obeying the most requirements first so
        // that the search reaches its bound early.
        let choices: Vec<Vec<usize>> = (0..self.blockers.len())
            .map(|b| {
                let mut edges = self.edges[b].clone();
                edges.retain(|&a| {
                    omitted != Some(b) && forced.is_none_or(|(fb, fa)| fb != b || fa == a)
                });
                edges.sort_by_key(|&a| std::cmp::Reverse(self.edge_requirements(b, a)));
                edges
            })
            .collect();
        let most = |b: usize| {
            choices[b]
                .first()
                .map_or(0, |&a| self.edge_requirements(b, a))
        };
        let mut order: Vec<_> = (0..self.blockers.len()).collect();
        order.sort_unstable_by_key(|&b| {
            (
                forced.is_none_or(|(fb, _)| fb != b),
                std::cmp::Reverse(most(b)),
                self.edges[b].len(),
                self.blockers[b],
            )
        });
        let mut available = vec![vec![0; self.attackers.len()]; order.len() + 1];
        let mut remaining_required = vec![0; order.len() + 1];
        for position in (0..order.len()).rev() {
            available[position] = available[position + 1].clone();
            let b = order[position];
            remaining_required[position] = remaining_required[position + 1] + most(b);
            for &a in &choices[b] {
                available[position][a] += 1;
            }
        }
        let mut search = Search {
            graph: self,
            choices,
            order,
            available,
            remaining_required,
            forced,
            memo: HashMap::new(),
        };
        search.visit(0, &mut vec![0; self.attackers.len()])
    }
}

struct Search<'a> {
    graph: &'a BlockGraph,
    choices: Vec<Vec<usize>>,
    order: Vec<usize>,
    available: Vec<Vec<usize>>,
    remaining_required: Vec<usize>,
    forced: Option<(usize, usize)>,
    memo: HashMap<(usize, Vec<usize>), Option<usize>>,
}

impl Search<'_> {
    fn visit(&mut self, position: usize, counts: &mut [usize]) -> Option<usize> {
        for (a, &count) in counts.iter().enumerate() {
            if count > 0
                && (count + self.available[position][a] < self.graph.minimum[a]
                    || self.graph.maximum[a].is_some_and(|max| max < self.graph.minimum[a]))
            {
                return None;
            }
        }
        if position == self.order.len() {
            return Some(self.graph.attacker_requirements_obeyed(counts));
        }
        // Once an uncapped attacker meets its minimum, extra blockers do not change future
        // feasibility, and one that a single creature may block matters only if it must be
        // blocked. Normalize those counts to share equivalent search states.
        let key = (
            position,
            counts
                .iter()
                .enumerate()
                .map(|(a, &count)| {
                    if self.graph.maximum[a].is_none() {
                        if self.graph.minimum[a] <= 1 && !self.graph.must_be_blocked[a] {
                            return 0;
                        }
                        count.min(self.graph.minimum[a])
                    } else {
                        count
                    }
                })
                .collect(),
        );
        if let Some(value) = self.memo.get(&key) {
            return *value;
        }
        let b = self.order[position];
        let bound = self.remaining_required[position]
            + self
                .graph
                .attacker_requirement_bound(counts, &self.available[position]);
        let mut best = None;
        for choice in 0..self.choices[b].len() {
            let a = self.choices[b][choice];
            if self.graph.maximum[a].is_some_and(|max| counts[a] >= max) {
                continue;
            }
            counts[a] += 1;
            if let Some(score) = self.visit(position + 1, counts) {
                best = best.max(Some(score + self.graph.edge_requirements(b, a)));
            }
            counts[a] -= 1;
            if best == Some(bound) {
                break;
            }
        }
        if self.forced.is_none_or(|(fb, _)| fb != b) && best != Some(bound) {
            best = best.max(self.visit(position + 1, counts));
        }
        self.memo.insert(key, best);
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    // Independent exhaustive oracle: enumerate every assignment, then apply CR 509.1b-c.
    fn declarations(
        graph: &BlockGraph,
        b: usize,
        selected: &mut Vec<(usize, usize)>,
        out: &mut Vec<Vec<(usize, usize)>>,
    ) {
        if b == graph.blockers.len() {
            if (0..graph.attackers.len()).all(|a| {
                let count = selected.iter().filter(|(_, target)| *target == a).count();
                count == 0
                    || (count >= graph.minimum[a]
                        && graph.maximum[a].is_none_or(|max| count <= max))
            }) {
                out.push(selected.clone());
            }
            return;
        }
        declarations(graph, b + 1, selected, out);
        for &a in &graph.edges[b] {
            selected.push((b, a));
            declarations(graph, b + 1, selected, out);
            selected.pop();
        }
    }

    #[test]
    fn issue_174_graph_matches_exhaustive_declarations() {
        let mut seed = 174_u64;
        let mut next = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed >> 32) as usize
        };
        for _ in 0..512 {
            let graph = BlockGraph {
                attackers: vec![10, 20, 30],
                blockers: vec![40, 50, 60, 70],
                edges: (0..4)
                    .map(|_| (0..3).filter(|_| next() % 3 != 0).collect())
                    .collect(),
                minimum: (0..3).map(|_| 1 + next() % 3).collect(),
                maximum: (0..3)
                    .map(|_| match next() % 4 {
                        3 => None,
                        n => Some(n),
                    })
                    .collect(),
                must_block: (0..4).map(|_| next() % 2 == 0).collect(),
                must_be_blocked: (0..3).map(|_| next() % 3 == 0).collect(),
                pair_requirements: (0..4)
                    .map(|_| (0..3).map(|_| (next() % 5).saturating_sub(2)).collect())
                    .collect(),
            };
            let mut all = Vec::new();
            declarations(&graph, 0, &mut Vec::new(), &mut all);
            // Independent CR 509.1c count: each must-block blocker that blocks, plus each
            // must-be-blocked attacker with at least one blocker, plus every requirement of a
            // blocker to block the attacker it blocks.
            let score = |declaration: &Vec<(usize, usize)>| {
                let blocking = declaration
                    .iter()
                    .filter(|(b, _)| graph.must_block[*b])
                    .count();
                let blocked: BTreeSet<_> = declaration
                    .iter()
                    .filter(|(_, a)| graph.must_be_blocked[*a])
                    .map(|(_, a)| *a)
                    .collect();
                let named: usize = declaration
                    .iter()
                    .map(|&(b, a)| graph.pair_requirements[b][a])
                    .sum();
                blocking + blocked.len() + named
            };
            let optimum = all.iter().map(score).max().unwrap();
            all.retain(|d| score(d) == optimum);
            let expected_pairs: BTreeSet<_> = all
                .iter()
                .flatten()
                .map(|&(b, a)| (graph.blockers[b], graph.attackers[a]))
                .collect();
            let expected_required: Vec<_> = (0..4)
                .filter(|b| all.iter().all(|d| d.iter().any(|(chosen, _)| chosen == b)))
                .map(|b| graph.blockers[b])
                .collect();
            let result = graph.analyze();
            assert_eq!(graph.maximum_requirements(), optimum);
            for declaration in &all {
                assert_eq!(graph.requirements_obeyed(declaration), optimum);
            }
            assert_eq!(
                result
                    .pairs
                    .iter()
                    .map(|p| (p.blocker_id, p.attacker_id))
                    .collect::<BTreeSet<_>>(),
                expected_pairs
            );
            assert_eq!(result.required, expected_required);
        }
    }

    #[test]
    fn issue_174_pair_must_extend_to_a_requirement_maximizing_declaration() {
        let graph = BlockGraph {
            attackers: vec![10, 20],
            blockers: vec![30, 40],
            edges: vec![vec![0], vec![0, 1]],
            minimum: vec![2, 1],
            maximum: vec![None, None],
            must_block: vec![true, false],
            must_be_blocked: vec![false, false],
            pair_requirements: vec![vec![0; 2]; 2],
        };
        let result = graph.analyze();
        assert_eq!(
            result
                .pairs
                .iter()
                .map(|p| (p.blocker_id, p.attacker_id))
                .collect::<Vec<_>>(),
            vec![(30, 10), (40, 10)]
        );
        assert_eq!(result.required, vec![30, 40]);
    }

    #[test]
    fn issue_174_competing_requirements_performance() {
        let graph = BlockGraph {
            attackers: vec![10, 20, 30, 40],
            blockers: (100..118).collect(),
            edges: vec![vec![0, 1, 2, 3]; 18],
            minimum: vec![3; 4],
            maximum: vec![Some(3); 4],
            must_block: vec![true; 18],
            must_be_blocked: vec![false; 4],
            pair_requirements: vec![vec![0; 4]; 18],
        };
        let start = std::time::Instant::now();
        let result = graph.analyze();
        assert_eq!(graph.maximum_requirements(), 12);
        assert_eq!(result.pairs.len(), 72);
        assert!(result.required.is_empty());
        if !cfg!(debug_assertions) {
            assert!(
                start.elapsed() < std::time::Duration::from_secs(2),
                "complete-declaration analysis took {:?}",
                start.elapsed()
            );
        }
    }

    fn pairs(result: &BlockAnalysis) -> Vec<(ObjectId, ObjectId)> {
        result
            .pairs
            .iter()
            .map(|p| (p.blocker_id, p.attacker_id))
            .collect()
    }

    /// Gaea's Protector rulings (2018-04-27): one blocker obeys "must be blocked if able"; the
    /// other blocker may block another attacker or not block at all.
    #[test]
    fn issue_331_one_blocker_obeys_must_be_blocked_and_the_rest_are_free() {
        let graph = BlockGraph {
            attackers: vec![10, 20],
            blockers: vec![30, 40],
            edges: vec![vec![0, 1], vec![0, 1]],
            minimum: vec![1, 1],
            maximum: vec![None, None],
            must_block: vec![false, false],
            must_be_blocked: vec![true, false],
            pair_requirements: vec![vec![0; 2]; 2],
        };
        let result = graph.analyze();
        assert_eq!(graph.maximum_requirements(), 1);
        assert_eq!(pairs(&result), vec![(30, 10), (30, 20), (40, 10), (40, 20)]);
        assert!(result.required.is_empty(), "either blocker may obey it");
        assert_eq!(graph.requirements_obeyed(&[]), 0);
        assert_eq!(graph.requirements_obeyed(&[(1, 0)]), 1);
        assert_eq!(graph.requirements_obeyed(&[(0, 0), (1, 0)]), 1);
        assert_eq!(graph.requirements_obeyed(&[(0, 1)]), 0);
    }

    #[test]
    fn issue_331_the_only_able_blocker_is_required_and_cannot_block_elsewhere() {
        let graph = BlockGraph {
            attackers: vec![10, 20],
            blockers: vec![30],
            edges: vec![vec![0, 1]],
            minimum: vec![1, 1],
            maximum: vec![None, None],
            must_block: vec![false],
            must_be_blocked: vec![true, false],
            pair_requirements: vec![vec![0; 2]; 1],
        };
        let result = graph.analyze();
        assert_eq!(pairs(&result), vec![(30, 10)]);
        assert_eq!(result.required, vec![30]);
    }

    /// CR 509.1c: blocking the must-be-blocked attacker with a "blocks each combat if able"
    /// creature obeys both requirements, so that is the only maximal declaration.
    #[test]
    fn issue_331_blocker_and_attacker_requirements_count_together() {
        let graph = BlockGraph {
            attackers: vec![10, 20],
            blockers: vec![30],
            edges: vec![vec![0, 1]],
            minimum: vec![1, 1],
            maximum: vec![None, None],
            must_block: vec![true],
            must_be_blocked: vec![false, true],
            pair_requirements: vec![vec![0; 2]; 1],
        };
        assert_eq!(graph.maximum_requirements(), 2);
        assert_eq!(pairs(&graph.analyze()), vec![(30, 20)]);
    }

    /// Restrictions bound requirements: a must-be-blocked attacker with menace and one able
    /// blocker cannot be blocked, so no declaration is required.
    #[test]
    fn issue_331_menace_restriction_relaxes_an_unobeyable_requirement() {
        let graph = BlockGraph {
            attackers: vec![10],
            blockers: vec![30],
            edges: vec![vec![0]],
            minimum: vec![2],
            maximum: vec![None],
            must_block: vec![false],
            must_be_blocked: vec![true],
            pair_requirements: vec![vec![0; 1]; 1],
        };
        let result = graph.analyze();
        assert_eq!(graph.maximum_requirements(), 0);
        assert!(result.pairs.is_empty());
        assert!(result.required.is_empty());
    }

    /// Marble Priest beside a second attacker: the Wall has to block the Priest, even with menace
    /// once a partner makes that possible; the other creature is free.
    #[test]
    fn issue_542_named_blockers_must_block_that_attacker() {
        let mut graph = BlockGraph {
            attackers: vec![10, 20],
            blockers: vec![30, 40],
            edges: vec![vec![0, 1], vec![0, 1]],
            minimum: vec![1, 1],
            maximum: vec![None, None],
            must_block: vec![false, false],
            must_be_blocked: vec![false, false],
            pair_requirements: vec![vec![1, 0], vec![0, 0]],
        };
        let result = graph.analyze();
        assert_eq!(pairs(&result), vec![(30, 10), (40, 10), (40, 20)]);
        assert_eq!(result.required, vec![30]);

        graph.minimum[0] = 2;
        let result = graph.analyze();
        assert_eq!(pairs(&result), vec![(30, 10), (40, 10)]);
        assert_eq!(result.required, vec![30, 40]);
    }

    /// Many attackers that everything must block: the search stays small.
    #[test]
    fn issue_542_named_blockers_performance() {
        let graph = BlockGraph {
            attackers: (0..12).collect(),
            blockers: (100..120).collect(),
            edges: vec![(0..12).collect(); 20],
            minimum: vec![1; 12],
            maximum: vec![None; 12],
            must_block: vec![false; 20],
            must_be_blocked: vec![false; 12],
            pair_requirements: (0..20)
                .map(|b| {
                    (0..12)
                        .map(|a| usize::from(a == 11 || a == b % 11))
                        .collect()
                })
                .collect(),
        };
        let start = std::time::Instant::now();
        let result = graph.analyze();
        assert_eq!(graph.maximum_requirements(), 20);
        assert_eq!(result.pairs.len(), 40);
        assert_eq!(result.required.len(), 20);
        if !cfg!(debug_assertions) {
            assert!(start.elapsed() < std::time::Duration::from_secs(2));
        }
    }
}
