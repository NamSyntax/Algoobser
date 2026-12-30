use super::{Board, GOAL, Graph, INF, N, XY};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

// Each edge spans at most 200 SVG units. Hence the decrease in this scaled
// potential along an edge is at most the integer cost of that edge.
pub(super) fn heuristic(graph: &Graph) -> [i32; N] {
    let min = graph.edges.iter().map(|e| e.weight).min().unwrap_or(0);
    let [xg, yg] = XY[GOAL];
    XY.map(|[x, y]| {
        let squared = (xg - x).pow(2) + (yg - y).pow(2);
        (squared * min * min).isqrt() / 200
    })
}

pub(super) fn run(graph: &Graph, ui: &mut Board<'_>, astar: bool) {
    // @code
    let h = if astar { heuristic(graph) } else { [0; N] };
    let mut distance = [INF; N];
    let mut closed = [false; N];
    let mut parent = [None; N];
    let mut heap = BinaryHeap::new();
    distance[0] = 0; // @start
    heap.push(Reverse((h[0], 0)));
    // @hide
    ui.marks.metric = "Chi phí";
    ui.marks.values = distance.to_vec();
    ui.marks.marked.push(0);
    ui.marks.row_name = "Đã chốt";
    let message = if astar {
        "Khởi đầu ở 0. Ưu tiên tổng chi phí đã đi và ước lượng tới 7."
    } else {
        "Khởi đầu ở 0. Ưu tiên đỉnh có chi phí thấp nhất."
    };
    ui.show(
        "start",
        "start",
        message,
        vars!("đích" => GOAL, "d[0]" => 0),
    );
    // @show
    while let Some(Reverse((_, u))) = heap.pop() {
        if closed[u] {
            continue;
        }
        closed[u] = true; // @settle
        // @hide
        ui.node(u);
        ui.marks.marked.retain(|&v| v != u);
        ui.marks.done.push(u);
        ui.marks.row.push(u);
        let scores = if astar {
            vars!("u" => u, "g" => distance[u], "h" => h[u], "f" => distance[u] + h[u])
        } else {
            vars!("u" => u, "d[u]" => distance[u])
        };
        ui.show(
            "settle",
            "visit",
            format!("Chốt đỉnh {u} với chi phí {} từ đỉnh 0.", distance[u]),
            scores,
        );
        // @show
        if u == GOAL {
            break;
        }
        for &edge in &graph.adj[u] {
            let v = edge.to;
            if closed[v] {
                continue;
            }
            let cost = distance[u] + edge.weight;
            // @hide
            ui.edge(edge);
            let old = if distance[v] == INF {
                "∞".into()
            } else {
                distance[v].to_string()
            };
            ui.show(
                "try",
                "compare",
                format!("Đi qua {u} tới {v} tốn {cost}. Chi phí đang lưu là {old}."),
                vars!("u" => u, "v" => v, "cost" => cost, "d[v]" => old),
            );
            // @show
            if cost < distance[v] {
                // @try
                distance[v] = cost;
                parent[v] = Some(edge);
                heap.push(Reverse((cost + h[v], v))); // @push
                // @hide
                ui.marks.values[v] = cost;
                if !ui.marks.marked.contains(&v) {
                    ui.marks.marked.push(v);
                }
                ui.marks.edges = parent.iter().flatten().map(|e| e.id).collect();
                let scores = if astar {
                    vars!("v" => v, "g" => cost, "h" => h[v], "f" => cost + h[v])
                } else {
                    vars!("v" => v, "d[v]" => cost)
                };
                ui.show(
                    "push",
                    "write",
                    format!("Đã tìm được đường rẻ hơn tới {v}. Lưu cạnh {u} → {v}."),
                    scores,
                );
                // @show
            }
        }
    } // @complete
    // @end
    ui.result_path(&parent, distance[GOAL]);
}
