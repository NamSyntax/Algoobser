use super::*;

fn recording(id: &str, input: &[i32]) -> Vec<Frame> {
    crate::record(&Request {
        id: id.to_owned(),
        input: input.to_vec(),
        ..Request::default()
    })
    .unwrap()
}

fn last(id: &str, input: &[i32]) -> Frame {
    recording(id, input).pop().unwrap()
}

#[test]
fn each_lesson_records_a_complete_trace() {
    for lesson in catalog() {
        let frames = recording(lesson.id, &lesson.input);
        assert_eq!(frames[0].kind, "start", "{}", lesson.id);
        assert_eq!(frames.last().unwrap().kind, "finish", "{}", lesson.id);
        for f in frames {
            assert!(
                f.active
                    .iter()
                    .chain(&f.marked)
                    .chain(&f.done)
                    .all(|&v| v < N)
            );
            assert!(f.values.is_empty() || f.values.len() == N);
            assert!(f.line > 0);
        }
    }
}

#[test]
fn traversal_orders_and_layer_distances() {
    let bfs = last("bfs", &[1; 11]);
    assert_eq!(bfs.done, (0..N).collect::<Vec<_>>());
    assert_eq!(bfs.values, [0, 1, 1, 2, 2, 3, 3, 4]);
    let dfs = last("dfs", &[1; 11]);
    assert_eq!(dfs.done, [0, 1, 3, 5, 4, 2, 6, 7]);
    for id in ["bfs", "dfs"] {
        assert_eq!(last(id, &[0; 11]).done, [0]);
    }
}

#[test]
fn directed_cycles_and_unreachable_negative_edges() {
    let mut directions = [1; 11];
    let order = last("topological-sort", &directions).done;
    let index = |n| order.iter().position(|&v| n == v).unwrap();
    assert!(LINKS.iter().all(|&(u, v)| index(u) < index(v)));
    directions[5] = -1;
    assert_eq!(last("topological-sort", &directions).kind, "error");

    let mut costs = [3, 8, 5, 4, 7, -3, 2, 8, 4, 8, 4];
    assert_eq!(
        last("bellman-ford", &costs).values,
        [0, 3, 8, 6, 7, 9, 15, 13]
    );
    costs[5] = -9;
    assert_eq!(last("bellman-ford", &costs).kind, "error");
    costs[0..2].fill(0);
    let unreachable = last("bellman-ford", &costs);
    assert_eq!(unreachable.kind, "finish");
    assert_eq!(unreachable.values[GOAL], INF);
}

#[test]
fn minimum_spanning_trees_match_and_disconnection_is_reported() {
    for id in ["prim", "kruskal"] {
        let complete = last(id, &WEIGHTS);
        assert_eq!(complete.vars[0].1, "35");
        assert_eq!(complete.extra["edges"].as_array().unwrap().len(), N - 1);
        assert_eq!(last(id, &[0; 11]).kind, "error");
    }
}

#[test]
fn astar_consistency_and_cross_checks_on_weighted_subgraphs() {
    let mut seed = 83u32;
    let mut inputs = vec![WEIGHTS, [0; 11], [1; 11], [9; 11]];
    for _ in 0..32 {
        inputs.push(std::array::from_fn(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            ((seed >> 16) % 10) as i32
        }));
    }
    for costs in inputs {
        let graph = Graph::new(&Request {
            id: "a-star".into(),
            input: costs.to_vec(),
            ..Request::default()
        });
        let h = shortest::heuristic(&graph);
        assert_eq!(h[GOAL], 0);
        for e in graph.edges {
            assert!((h[e.from] - h[e.to]).abs() <= e.weight);
        }
        let d = last("dijkstra", &costs);
        let a = last("a-star", &costs);
        assert_eq!(d.values[GOAL], a.values[GOAL]);
        for f in [a, d] {
            let edges = f.extra["edges"].as_array().unwrap();
            if f.values[GOAL] != INF {
                let cost: i32 = edges
                    .iter()
                    .map(|i| costs[i.as_u64().unwrap() as usize])
                    .sum();
                assert_eq!(cost, f.values[GOAL]);
            } else {
                assert!(edges.is_empty());
            }
        }
        let p = last("prim", &costs);
        let k = last("kruskal", &costs);
        assert_eq!(p.kind, k.kind);
        if p.kind == "finish" {
            assert_eq!(p.vars[0].1, k.vars[0].1);
        }
    }
}
