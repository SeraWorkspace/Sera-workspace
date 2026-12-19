use std::collections::{HashMap, HashSet, VecDeque};

pub struct Wire<'a> {
    pub inputs: &'a [String],
    pub outputs: &'a [String],
}

impl Wire<'_> {
    fn feeds(&self, other: &Wire<'_>) -> bool {
        self.outputs.iter().any(|o| other.inputs.contains(o))
    }
}

fn reachable(wires: &[Wire<'_>], trigger: &str) -> Vec<usize> {
    let mut hit = HashSet::new();
    let mut seen: HashSet<&str> = HashSet::from([trigger]);
    let mut queue = VecDeque::from([trigger]);
    while let Some(id) = queue.pop_front() {
        for (i, w) in wires.iter().enumerate() {
            if w.inputs.iter().any(|x| x == id) && hit.insert(i) {
                for o in w.outputs {
                    if seen.insert(o.as_str()) {
                        queue.push_back(o.as_str());
                    }
                }
            }
        }
    }
    let mut out: Vec<usize> = hit.into_iter().collect();
    out.sort_unstable();
    out
}

pub fn plan(wires: &[Wire<'_>], trigger: &str) -> Vec<usize> {
    let reach = reachable(wires, trigger);
    let edge = |a: usize, b: usize| a != b && wires[a].feeds(&wires[b]);
    let mut indeg: HashMap<usize, usize> =
        reach.iter().map(|&b| (b, reach.iter().filter(|&&a| edge(a, b)).count())).collect();
    let mut ready: VecDeque<usize> = reach.iter().copied().filter(|b| indeg[b] == 0).collect();
    let mut order = Vec::with_capacity(reach.len());
    while let Some(a) = ready.pop_front() {
        order.push(a);
        for &b in &reach {
            if edge(a, b) {
                let d = indeg.get_mut(&b).unwrap();
                *d -= 1;
                if *d == 0 {
                    ready.push_back(b);
                }
            }
        }
    }
    let stuck: Vec<usize> = reach.into_iter().filter(|i| !order.contains(i)).collect();
    order.extend(stuck);
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn wires<'a>(spec: &'a [(Vec<String>, Vec<String>)]) -> Vec<Wire<'a>> {
        spec.iter().map(|(i, o)| Wire { inputs: i, outputs: o }).collect()
    }

    #[test]
    fn only_callbacks_downstream_of_the_trigger_are_planned() {
        let spec = vec![(ids(&["a"]), ids(&["x"])), (ids(&["b"]), ids(&["y"])), (ids(&["x"]), ids(&["z"]))];
        assert_eq!(plan(&wires(&spec), "a"), vec![0, 2]);
        assert_eq!(plan(&wires(&spec), "b"), vec![1]);
        assert!(plan(&wires(&spec), "nothing").is_empty());
    }

    #[test]
    fn a_callback_waits_for_every_upstream_callback_that_feeds_it() {
        let spec = vec![
            (ids(&["store", "a"]), ids(&["chart"])),
            (ids(&["a"]), ids(&["store"])),
        ];
        assert_eq!(plan(&wires(&spec), "a"), vec![1, 0]);
    }

    #[test]
    fn cycles_terminate_and_still_run_every_reachable_callback_once() {
        let spec = vec![(ids(&["a"]), ids(&["b"])), (ids(&["b"]), ids(&["a"]))];
        let order = plan(&wires(&spec), "a");
        assert_eq!(order.len(), 2);
        assert!(order.contains(&0) && order.contains(&1));
    }
}
