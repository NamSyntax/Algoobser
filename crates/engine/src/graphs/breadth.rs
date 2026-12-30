use super::{Board, Graph, INF, N};
use std::collections::VecDeque;

pub(super) fn run(graph: &Graph, ui: &mut Board<'_>) {
    // @code
    let mut queue = VecDeque::from([0]); // @start
    let mut depth = [INF; N];
    let mut order = Vec::new();
    depth[0] = 0;
    // @hide
    ui.marks.metric = "Lớp";
    ui.marks.values = depth.to_vec();
    ui.marks.row_name = "Hàng đợi";
    ui.marks.marked.push(0);
    ui.marks.row.push(0);
    ui.show(
        "start",
        "start",
        "Đưa đỉnh 0 vào hàng đợi. Đây là lớp đầu tiên.",
        vars!("lớp" => 0),
    );
    // @show
    while let Some(u) = queue.pop_front() {
        order.push(u); // @visit
        // @hide
        ui.node(u);
        ui.marks.done.push(u);
        ui.marks.row = queue.iter().copied().collect();
        ui.marks.marked.clone_from(&ui.marks.row);
        ui.show(
            "visit",
            "visit",
            format!("Lấy đỉnh {u} ở đầu hàng đợi."),
            vars!("u" => u, "lớp" => depth[u]),
        );
        // @show
        for edge in &graph.adj[u] {
            let v = edge.to;
            if depth[v] == INF {
                depth[v] = depth[u] + 1;
                queue.push_back(v); // @push
                // @hide
                ui.edge(*edge);
                ui.marks.edges.push(edge.id);
                ui.marks.row.push(v);
                ui.marks.marked.push(v);
                ui.marks.values[v] = depth[v];
                ui.show(
                    "push",
                    "write",
                    format!(
                        "Phát hiện đỉnh {v} ở lớp {}, đưa vào cuối hàng đợi.",
                        depth[v]
                    ),
                    vars!("u" => u, "v" => v, "lớp" => depth[v]),
                );
                // @show
            }
        }
    } // @complete
    // @end
    let count = order.len();
    ui.order(order);
    ui.show(
        "complete",
        "finish",
        format!("Đã thăm {count} trong {N} đỉnh từ 0 theo từng lớp."),
        vars!("đã thăm" => count),
    );
}
