// SPDX-License-Identifier: Apache-2.0
//! What a plan's pieces and milestones need of one another, and the circles in it: pieces and milestones that each wait, through the others, for itself, so that none of them is ever cut.
//!
//! A piece needs what its `needs` names, and a milestone what its `after` names. An id that names nothing of the plan is left out here: a refusal of its own says so.

use std::collections::BTreeSet;

use wire::board::plan::{Id, Plan};

use crate::plan::listed;

/// A piece or a milestone of a plan, by its index in the plan's pieces or in its milestones.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PieceOrMilestone {
    /// The piece at this index of the plan's pieces.
    Piece(usize),
    /// The milestone at this index of the plan's milestones.
    Milestone(usize),
}

impl PieceOrMilestone {
    /// Returns the key of the plan's list that holds it, `piece` or `milestone`, and its index there.
    pub(crate) const fn in_plan(self) -> (&'static str, usize) {
        match self {
            Self::Piece(index) => ("piece", index),
            Self::Milestone(index) => ("milestone", index),
        }
    }
}

/// Returns each circle of `plan`: the pieces and the milestones that need one another, each in the order of the plan, its pieces before its milestones; the circles in the order of their first members. A piece or a milestone that needs itself is a circle of one. Where one id names two of them, its first alone is in the graph.
#[must_use]
pub fn circles(plan: &Plan) -> Vec<Vec<PieceOrMilestone>> {
    let mut nodes: Vec<(PieceOrMilestone, &Id)> = Vec::new();
    for (node, id) in listed(plan) {
        if nodes.iter().all(|(_, seen)| *seen != id) {
            nodes.push((node, id));
        }
    }
    let index_of = |id: &Id| nodes.iter().position(|(_, node)| node == &id);
    let edges: Vec<Vec<usize>> = nodes
        .iter()
        .map(|(node, _)| {
            let (needed, pieces_only) = match node {
                PieceOrMilestone::Piece(index) => {
                    (plan.piece.get(*index).map(|piece| &piece.needs), false)
                }
                PieceOrMilestone::Milestone(index) => (
                    plan.milestone.get(*index).map(|milestone| &milestone.after),
                    true,
                ),
            };
            needed
                .into_iter()
                .flatten()
                .filter_map(index_of)
                .filter(|to| {
                    !pieces_only || nodes.get(*to).is_some_and(|(node, _)| is_piece(*node))
                })
                .collect()
        })
        .collect();
    let reach: Vec<BTreeSet<usize>> = (0..nodes.len()).map(|from| reached(&edges, from)).collect();
    let mut found: Vec<Vec<PieceOrMilestone>> = Vec::new();
    let mut taken: BTreeSet<usize> = BTreeSet::new();
    for (from, reached_from) in reach.iter().enumerate() {
        if taken.contains(&from) || !reached_from.contains(&from) {
            continue;
        }
        let members: Vec<usize> = (0..nodes.len())
            .filter(|to| {
                reached_from.contains(to) && reach.get(*to).is_some_and(|back| back.contains(&from))
            })
            .collect();
        taken.extend(members.iter().copied());
        found.push(
            members
                .iter()
                .filter_map(|member| nodes.get(*member).map(|(node, _)| *node))
                .collect(),
        );
    }
    found
}

/// Returns whether `node` is a piece.
const fn is_piece(node: PieceOrMilestone) -> bool {
    match node {
        PieceOrMilestone::Piece(_) => true,
        PieceOrMilestone::Milestone(_) => false,
    }
}

/// Returns every node that a path of one edge or more leads to from `from`, through `edges`.
fn reached(edges: &[Vec<usize>], from: usize) -> BTreeSet<usize> {
    let mut seen = BTreeSet::new();
    let mut ahead: Vec<usize> = edges.get(from).cloned().unwrap_or_default();
    while let Some(node) = ahead.pop() {
        if seen.insert(node) {
            ahead.extend(edges.get(node).into_iter().flatten().copied());
        }
    }
    seen
}
