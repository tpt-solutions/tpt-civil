//! Pipe network graph and full-bore Manning sizing (spec 4.1, Phase 4).
//!
//! The graph is a directed tree-like network: each node has at most one outgoing link, and
//! there are no cycles. Flow runs downstream along links. Shared by drainage and water supply.
//! Hazen-Williams (pressure mains) is not here yet; it arrives with the water-supply app.

pub mod hydraulics;
pub mod tree;

use std::collections::HashMap;

use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq)]
pub enum NetworkError {
    #[error("duplicate node id '{0}'")]
    DuplicateNode(String),

    #[error("link '{link}' refers to unknown node '{node}'")]
    UnknownNode { link: String, node: String },

    #[error("node '{0}' has more than one outgoing link; a drainage tree allows one")]
    TwoOutlets(String),

    #[error("node '{0}' is fed by more than one link; a distribution tree allows one")]
    TwoFeeds(String),

    #[error("a distribution tree needs exactly one source node; found {0} nodes with no feed")]
    MultipleRoots(usize),

    #[error("no source node: every node is fed by another")]
    NoRoot,

    #[error("node '{0}' cannot be reached from the source")]
    Unreachable(String),

    #[error("the network has a cycle through node '{0}'")]
    Cycle(String),

    #[error("link '{0}' length must be positive and finite")]
    BadLength(String),

    #[error("link '{link}' does not fall: invert drop {drop_m:.3} m over {length_m:.2} m")]
    NoFall {
        link: String,
        drop_m: f64,
        length_m: f64,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub id: String,
    pub ground_m: f64,
    /// Invert (bottom of the pipe) at this node.
    pub invert_m: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Link {
    pub id: String,
    pub from: String,
    pub to: String,
    pub length_m: f64,
}

/// A checked network. Nodes are stored in upstream-first (topological) order.
#[derive(Debug, Clone, PartialEq)]
pub struct Network {
    nodes: Vec<Node>,
    links: Vec<Link>,
    /// For each link, the indices of its from and to nodes in `nodes`.
    link_ends: Vec<(usize, usize)>,
    /// Node indices, upstream first.
    order: Vec<usize>,
    /// For each node, the link leaving it, if any.
    outgoing: Vec<Option<usize>>,
    /// For each node, the links entering it.
    incoming: Vec<Vec<usize>>,
}

impl Network {
    pub fn new(nodes: Vec<Node>, links: Vec<Link>) -> Result<Self, NetworkError> {
        let mut index = HashMap::new();
        for (i, n) in nodes.iter().enumerate() {
            if index.insert(n.id.clone(), i).is_some() {
                return Err(NetworkError::DuplicateNode(n.id.clone()));
            }
        }
        let n = nodes.len();
        let mut outgoing = vec![None; n];
        let mut incoming = vec![Vec::new(); n];
        let mut link_ends = Vec::with_capacity(links.len());
        for (li, l) in links.iter().enumerate() {
            if !(l.length_m > 0.0 && l.length_m.is_finite()) {
                return Err(NetworkError::BadLength(l.id.clone()));
            }
            let find = |name: &str| {
                index
                    .get(name)
                    .copied()
                    .ok_or_else(|| NetworkError::UnknownNode {
                        link: l.id.clone(),
                        node: name.to_string(),
                    })
            };
            let (from, to) = (find(&l.from)?, find(&l.to)?);
            if outgoing[from].is_some() {
                return Err(NetworkError::TwoOutlets(nodes[from].id.clone()));
            }
            outgoing[from] = Some(li);
            incoming[to].push(li);
            link_ends.push((from, to));
        }

        // Kahn's algorithm: upstream nodes (no incoming links left) first.
        let mut indegree: Vec<usize> = incoming.iter().map(Vec::len).collect();
        let mut queue: Vec<usize> = (0..n).filter(|&i| indegree[i] == 0).collect();
        let mut order = Vec::with_capacity(n);
        while let Some(i) = queue.pop() {
            order.push(i);
            if let Some(li) = outgoing[i] {
                let to = link_ends[li].1;
                indegree[to] -= 1;
                if indegree[to] == 0 {
                    queue.push(to);
                }
            }
        }
        if order.len() != n {
            let stuck = (0..n).find(|&i| indegree[i] > 0).unwrap_or(0);
            return Err(NetworkError::Cycle(nodes[stuck].id.clone()));
        }

        let net = Network {
            nodes,
            links,
            link_ends,
            order,
            outgoing,
            incoming,
        };
        for li in 0..net.links.len() {
            let (f, t) = net.link_ends[li];
            let drop = net.nodes[f].invert_m - net.nodes[t].invert_m;
            if drop <= 0.0 {
                return Err(NetworkError::NoFall {
                    link: net.links[li].id.clone(),
                    drop_m: drop,
                    length_m: net.links[li].length_m,
                });
            }
        }
        Ok(net)
    }

    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    pub fn links(&self) -> &[Link] {
        &self.links
    }

    /// Node indices, upstream first.
    pub fn order(&self) -> &[usize] {
        &self.order
    }

    /// (from, to) node indices of a link.
    pub fn ends(&self, link: usize) -> (usize, usize) {
        self.link_ends[link]
    }

    /// Links entering a node.
    pub fn incoming(&self, node: usize) -> &[usize] {
        &self.incoming[node]
    }

    /// The single outgoing link of a node, if any. Nodes without one are outfalls.
    pub fn outgoing(&self, node: usize) -> Option<usize> {
        self.outgoing[node]
    }

    /// Fall of a link: (invert at upstream) minus (invert at downstream), over its length.
    pub fn slope(&self, link: usize) -> f64 {
        let (f, t) = self.link_ends[link];
        (self.nodes[f].invert_m - self.nodes[t].invert_m) / self.links[link].length_m
    }

    /// Cumulative total at each node: its own value plus everything upstream of it.
    pub fn accumulate_upstream(&self, values: &[f64]) -> Vec<f64> {
        let mut total = values.to_vec();
        for &i in &self.order {
            if let Some(li) = self.outgoing[i] {
                let to = self.link_ends[li].1;
                total[to] += total[i];
            }
        }
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: &str, invert: f64) -> Node {
        Node {
            id: id.into(),
            ground_m: invert + 2.0,
            invert_m: invert,
        }
    }

    fn link(id: &str, from: &str, to: &str, len: f64) -> Link {
        Link {
            id: id.into(),
            from: from.into(),
            to: to.into(),
            length_m: len,
        }
    }

    fn chain() -> Network {
        // A -> B -> C (outfall), falling inverts.
        Network::new(
            vec![node("A", 10.0), node("B", 9.0), node("C", 8.0)],
            vec![link("ab", "A", "B", 100.0), link("bc", "B", "C", 100.0)],
        )
        .unwrap()
    }

    #[test]
    fn orders_upstream_first_and_finds_the_outfall() {
        let n = chain();
        let names: Vec<&str> = n
            .order()
            .iter()
            .map(|&i| n.nodes()[i].id.as_str())
            .collect();
        assert_eq!(names, vec!["A", "B", "C"]);
        assert!(n.outgoing(2).is_none(), "C is the outfall");
    }

    #[test]
    fn accumulates_upstream_totals() {
        let n = chain();
        // Values A=1, B=2, C=4 accumulate to A=1, B=3, C=7.
        assert_eq!(n.accumulate_upstream(&[1.0, 2.0, 4.0]), vec![1.0, 3.0, 7.0]);
    }

    #[test]
    fn slope_is_fall_over_length() {
        let n = chain();
        assert!((n.slope(0) - 0.01).abs() < 1e-12);
    }

    #[test]
    fn rejects_cycles_two_outlets_unknown_nodes_and_flat_pipes() {
        let cyc = Network::new(
            vec![node("A", 10.0), node("B", 9.0)],
            vec![link("ab", "A", "B", 10.0), link("ba", "B", "A", 10.0)],
        );
        assert!(matches!(cyc, Err(NetworkError::Cycle(_))));
        let two = Network::new(
            vec![node("A", 10.0), node("B", 9.0), node("C", 8.0)],
            vec![link("ab", "A", "B", 10.0), link("ac", "A", "C", 10.0)],
        );
        assert_eq!(two.unwrap_err(), NetworkError::TwoOutlets("A".into()));
        let unknown = Network::new(vec![node("A", 10.0)], vec![link("ax", "A", "X", 10.0)]);
        assert!(matches!(unknown, Err(NetworkError::UnknownNode { .. })));
        let flat = Network::new(
            vec![node("A", 10.0), node("B", 10.0)],
            vec![link("ab", "A", "B", 10.0)],
        );
        assert!(matches!(flat, Err(NetworkError::NoFall { .. })));
        let dup = Network::new(vec![node("A", 10.0), node("A", 9.0)], vec![]);
        assert!(matches!(dup, Err(NetworkError::DuplicateNode(_))));
    }
}
