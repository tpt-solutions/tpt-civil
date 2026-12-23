//! Distribution tree for pressure mains: one root (the source), every other node fed by exactly
//! one incoming link, branching allowed. Links point outward from the source. No fall is
//! required, since pressure mains may rise. Drainage uses `Network` (converging, falls only).

use std::collections::VecDeque;

use crate::{Link, NetworkError, Node};

#[derive(Debug, Clone, PartialEq)]
pub struct Tree {
    nodes: Vec<Node>,
    links: Vec<Link>,
    /// (parent node, child node) for each link.
    ends: Vec<(usize, usize)>,
    root: usize,
    parent_link: Vec<Option<usize>>,
    children: Vec<Vec<usize>>,
    /// Nodes, root first, breadth first.
    order: Vec<usize>,
}

impl Tree {
    pub fn new(nodes: Vec<Node>, links: Vec<Link>) -> Result<Self, NetworkError> {
        let mut index = std::collections::HashMap::new();
        for (i, n) in nodes.iter().enumerate() {
            if index.insert(n.id.clone(), i).is_some() {
                return Err(NetworkError::DuplicateNode(n.id.clone()));
            }
        }
        let n = nodes.len();
        let mut parent_link: Vec<Option<usize>> = vec![None; n];
        let mut children = vec![Vec::new(); n];
        let mut ends = Vec::with_capacity(links.len());
        let mut out_links = vec![Vec::new(); n];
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
            if parent_link[to].is_some() {
                return Err(NetworkError::TwoFeeds(nodes[to].id.clone()));
            }
            parent_link[to] = Some(li);
            children[from].push(to);
            out_links[from].push(li);
            ends.push((from, to));
        }
        let roots: Vec<usize> = (0..n).filter(|&i| parent_link[i].is_none()).collect();
        let root = match roots.as_slice() {
            [r] => *r,
            [] => return Err(NetworkError::NoRoot),
            _ => return Err(NetworkError::MultipleRoots(roots.len())),
        };
        let mut order = Vec::with_capacity(n);
        let mut seen = vec![false; n];
        let mut queue = VecDeque::from([root]);
        seen[root] = true;
        while let Some(i) = queue.pop_front() {
            order.push(i);
            for &c in &children[i] {
                if !seen[c] {
                    seen[c] = true;
                    queue.push_back(c);
                }
            }
        }
        if order.len() != n {
            let stranded = (0..n).find(|&i| !seen[i]).unwrap_or(0);
            return Err(NetworkError::Unreachable(nodes[stranded].id.clone()));
        }
        Ok(Tree {
            nodes,
            links,
            ends,
            root,
            parent_link,
            children,
            order,
        })
    }

    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    pub fn links(&self) -> &[Link] {
        &self.links
    }

    pub fn root(&self) -> usize {
        self.root
    }

    /// Nodes, root first.
    pub fn order(&self) -> &[usize] {
        &self.order
    }

    /// (parent, child) node indices of a link.
    pub fn ends(&self, link: usize) -> (usize, usize) {
        self.ends[link]
    }

    /// The link feeding a node (None for the root).
    pub fn feed(&self, node: usize) -> Option<usize> {
        self.parent_link[node]
    }

    pub fn children(&self, node: usize) -> &[usize] {
        &self.children[node]
    }

    /// Sum of `values` over each node and everything downstream of it.
    pub fn subtree_sum(&self, values: &[f64]) -> Vec<f64> {
        let mut total = values.to_vec();
        for &i in self.order.iter().rev() {
            if let Some(li) = self.parent_link[i] {
                let parent = self.ends[li].0;
                total[parent] += total[i];
            }
        }
        total
    }

    /// True when `node` is `ancestor` or lies downstream of it.
    pub fn is_at_or_below(&self, node: usize, ancestor: usize) -> bool {
        let mut cur = Some(node);
        while let Some(c) = cur {
            if c == ancestor {
                return true;
            }
            cur = self.parent_link[c].map(|li| self.ends[li].0);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: &str) -> Node {
        Node {
            id: id.into(),
            ground_m: 50.0,
            invert_m: 48.8,
        }
    }

    fn link(id: &str, from: &str, to: &str) -> Link {
        Link {
            id: id.into(),
            from: from.into(),
            to: to.into(),
            length_m: 100.0,
        }
    }

    fn branched() -> Tree {
        // R -> J -> {A, B}; B -> C
        Tree::new(
            vec![node("R"), node("J"), node("A"), node("B"), node("C")],
            vec![
                link("RJ", "R", "J"),
                link("JA", "J", "A"),
                link("JB", "J", "B"),
                link("BC", "B", "C"),
            ],
        )
        .unwrap()
    }

    #[test]
    fn finds_root_and_orders_outward() {
        let t = branched();
        assert_eq!(t.nodes()[t.root()].id, "R");
        assert_eq!(t.order()[0], t.root());
        assert_eq!(t.children(1).len(), 2, "J branches to A and B");
    }

    #[test]
    fn subtree_sums_add_demands_below_each_node() {
        let t = branched();
        // Demands: R 0, J 1, A 2, B 3, C 4.
        let s = t.subtree_sum(&[0.0, 1.0, 2.0, 3.0, 4.0]);
        assert_eq!(s[0], 10.0); // whole system
        assert_eq!(s[1], 10.0); // J and everything below
        assert_eq!(s[3], 7.0); // B and C
        assert_eq!(s[2], 2.0); // A alone
    }

    #[test]
    fn downstream_membership() {
        let t = branched();
        let idx = |id: &str| t.nodes().iter().position(|n| n.id == id).unwrap();
        assert!(t.is_at_or_below(idx("C"), idx("B")));
        assert!(t.is_at_or_below(idx("B"), idx("B")));
        assert!(!t.is_at_or_below(idx("A"), idx("B")));
    }

    #[test]
    fn rejects_two_feeds_two_roots_unreachable_and_bad_length() {
        let two_feeds = Tree::new(
            vec![node("R"), node("A"), node("B")],
            vec![link("RA", "R", "A"), link("BA", "B", "A")],
        );
        assert_eq!(two_feeds.unwrap_err(), NetworkError::TwoFeeds("A".into()));
        let two_roots = Tree::new(vec![node("R"), node("S")], vec![]);
        assert_eq!(two_roots.unwrap_err(), NetworkError::MultipleRoots(2));
        let island = Tree::new(
            vec![node("R"), node("A"), node("X"), node("Y")],
            vec![
                link("RA", "R", "A"),
                link("XY", "X", "Y"),
                link("YX", "Y", "X"),
            ],
        );
        assert!(island.is_err(), "a cycle with no root is rejected");
        let mut bad = link("RA", "R", "A");
        bad.length_m = 0.0;
        assert!(matches!(
            Tree::new(vec![node("R"), node("A")], vec![bad]),
            Err(NetworkError::BadLength(_))
        ));
    }
}
