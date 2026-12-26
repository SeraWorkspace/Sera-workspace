use std::collections::HashMap;

pub struct Tree {
    pub parent: Vec<Option<usize>>,
    pub children: Vec<Vec<usize>>,
    pub roots: Vec<usize>,
}

impl Tree {
    pub fn new(labels: &[String], parents: &[String]) -> Self {
        let labels = &labels[..labels.len().min(parents.len())];
        let known: HashMap<&str, usize> = labels
            .iter()
            .enumerate()
            .map(|(at, label)| (label.as_str(), at))
            .collect();

        let mut parent: Vec<Option<usize>> = parents[..labels.len()]
            .iter()
            .map(|name| known.get(name.as_str()).filter(|_| !name.is_empty()).copied())
            .collect();

        open_loops(&mut parent);

        let mut children = vec![Vec::new(); parent.len()];
        let mut roots = Vec::new();

        for (at, up) in parent.iter().enumerate() {
            match up {
                Some(up) => children[*up].push(at),
                None => roots.push(at),
            }
        }

        Self {
            parent,
            children,
            roots,
        }
    }
}

fn open_loops(parent: &mut [Option<usize>]) {
    let mut walked_from = vec![None; parent.len()];

    for start in 0..parent.len() {
        let mut at = start;

        while walked_from[at].is_none() {
            walked_from[at] = Some(start);

            match parent[at] {
                Some(up) if walked_from[up] == Some(start) => parent[up] = None,
                Some(up) => at = up,
                None => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Tree;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|name| name.to_string()).collect()
    }

    #[test]
    fn children_follow_the_order_of_their_labels() {
        let tree = Tree::new(&names(&["r", "a", "b"]), &names(&["", "r", "r"]));

        assert_eq!(tree.roots, [0]);
        assert_eq!(tree.children[0], [1, 2]);
        assert_eq!(tree.parent, [None, Some(0), Some(0)]);
    }

    #[test]
    fn a_loop_opens_at_one_node_and_keeps_the_others() {
        let tree = Tree::new(&names(&["a", "b", "leaf"]), &names(&["b", "a", "a"]));

        assert_eq!(tree.roots, [0]);
        assert_eq!(tree.children[0], [1, 2]);
    }

    #[test]
    fn a_node_that_names_itself_or_an_unknown_parent_is_a_root() {
        let tree = Tree::new(&names(&["a", "b"]), &names(&["a", "nowhere"]));

        assert_eq!(tree.roots, [0, 1]);
    }

    #[test]
    fn labels_without_a_parent_entry_are_left_out() {
        let tree = Tree::new(&names(&["a", "b", "c"]), &names(&["c", "a"]));

        assert_eq!(tree.parent, [None, Some(0)]);
    }

    #[test]
    fn every_node_is_reached_from_a_root() {
        let labels: Vec<String> = (0..60).map(|at| at.to_string()).collect();
        let parents: Vec<String> = (0..60).map(|at| (at * 7 % 61).to_string()).collect();
        let tree = Tree::new(&labels, &parents);
        let mut reached = tree.roots.clone();
        let mut at = 0;

        while at < reached.len() {
            reached.extend(&tree.children[reached[at]]);
            at += 1;
        }

        reached.sort_unstable();
        assert_eq!(reached, (0..60).collect::<Vec<_>>());
    }
}
