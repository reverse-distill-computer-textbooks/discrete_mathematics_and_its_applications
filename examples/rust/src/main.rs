//! Breadth-first coloring, or a closed odd cycle when coloring is impossible.
use std::collections::VecDeque;

enum Witness {
    Colors(Vec<u8>),
    OddCycle(Vec<usize>),
}

fn bipartite(n: usize, edges: &[(usize, usize)]) -> Witness {
    let mut graph = vec![Vec::new(); n];
    for &(u, v) in edges {
        graph[u].push(v);
        graph[v].push(u);
    }
    let mut color = vec![None; n];
    let mut parent: Vec<_> = (0..n).collect();
    for root in 0..n {
        if color[root].is_some() {
            continue;
        }
        color[root] = Some(0u8);
        let mut queue = VecDeque::from([root]);
        while let Some(u) = queue.pop_front() {
            let c = color[u].unwrap();
            for &v in &graph[u] {
                match color[v] {
                    None => {
                        color[v] = Some(1-c);
                        parent[v] = u;
                        queue.push_back(v);
                    }
                    Some(other) if other == c => {
                        let mut from_u = vec![u];
                        let mut index = vec![None; n];
                        index[u] = Some(0);
                        while let Some(&x) = from_u.last() {
                            let p = parent[x];
                            if p == x {
                                break;
                            }
                            index[p] = Some(from_u.len());
                            from_u.push(p);
                        }
                        let (mut from_v, mut x) = (Vec::new(), v);
                        while index[x].is_none() {
                            from_v.push(x);
                            x = parent[x];
                        }
                        from_u.truncate(index[x].unwrap()+1);
                        from_u.extend(from_v.into_iter().rev());
                        from_u.push(u);
                        return Witness::OddCycle(from_u);
                    }
                    Some(_) => {}
                }
            }
        }
    }
    Witness::Colors(color.into_iter().map(Option::unwrap).collect())
}

fn check(n: usize, edges: &[(usize, usize)]) -> bool {
    let brute = (0..1usize<<n).any(|mask| {
        edges.iter().all(|&(u,v)| ((mask>>u) ^ (mask>>v)) & 1 == 1)
    });
    match bipartite(n,edges) {
        Witness::Colors(colors) => {
            assert!(brute);
            assert_eq!(colors.len(),n);
            assert!(colors.iter().all(|&x| x <= 1));
            assert!(edges.iter().all(|&(u,v)| colors[u] != colors[v]));
            true
        }
        Witness::OddCycle(cycle) => {
            assert!(!brute);
            assert_eq!(cycle.first(),cycle.last());
            assert_eq!((cycle.len()-1)%2,1);
            let mut seen = vec![false;n];
            for pair in cycle.windows(2) {
                let (u,v) = (pair[0],pair[1]);
                assert!(!seen[u]);
                seen[u] = true;
                assert!(edges.contains(&(u,v)) || edges.contains(&(v,u)));
            }
            false
        }
    }
}

fn verify() {
    let (mut total,mut positives) = (0,0);
    for n in 0..=6 {
        let options: Vec<_> = (0..n).flat_map(|u| (u+1..n).map(move |v| (u,v))).collect();
        for mask in 0..(1usize<<options.len()) {
            let edges: Vec<_> = options.iter().copied().enumerate()
                .filter_map(|(i,edge)| (mask>>i & 1 == 1).then_some(edge)).collect();
            positives += usize::from(check(n,&edges));
            total += 1;
        }
    }
    assert!(!check(1,&[(0,0)]));
    assert_eq!(total,33868);
    println!("{total} simple graphs; {positives} colorings; {} odd cycles; self-loop checked",total-positives);
}
fn main() { verify(); }
#[test]
fn exhaustive_graphs() { verify(); }
