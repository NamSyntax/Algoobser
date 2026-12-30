use super::{Board, Graph, N};
use std::collections::VecDeque;

pub(super) fn run(graph: &Graph, ui: &mut Board<'_>) {
    // @code
    let mut degree = [0; N];
    for edge in &graph.edges {
        degree[edge.to] += 1;
    }
    let mut queue = VecDeque::new(); // @start
    for (u, &d) in degree.iter().enumerate() {
        if d == 0 {
            queue.push_back(u);
        }
    }
    // @hide
    ui.marks.metric = "Bậc vào";
    ui.marks.values = degree.to_vec();
    ui.marks.row_name = "Hàng đợi";
    ui.marks.row = queue.iter().copied().collect();
    ui.marks.marked.clone_from(&ui.marks.row);
    ui.show(
        "start",
        "start",
        "Tính bậc vào và xếp những đỉnh không có phụ thuộc vào hàng đợi.",
        vars!("sẵn sàng" => queue.len()),
    );
    // @show
    let mut order = Vec::new();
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
            format!("Đặt đỉnh {u} vào vị trí thứ {}.", order.len()),
            vars!("u" => u, "đã xếp" => order.len()),
        );
        // @show
        for edge in &graph.adj[u] {
            let v = edge.to;
            degree[v] -= 1; // @drop
            // @hide
            ui.edge(*edge);
            ui.marks.edges.push(edge.id);
            ui.marks.values[v] = degree[v];
            ui.show(
                "drop",
                "write",
                format!(
                    "Gỡ phụ thuộc {u} → {v}. Đỉnh {v} còn {} cạnh đi vào.",
                    degree[v]
                ),
                vars!("u" => u, "v" => v, "bậc vào" => degree[v]),
            );
            // @show
            if degree[v] == 0 {
                queue.push_back(v); // @ready
                // @hide
                ui.node(v);
                ui.marks.row.push(v);
                ui.marks.marked.push(v);
                ui.show(
                    "ready",
                    "visit",
                    format!("Đỉnh {v} không còn phụ thuộc, đưa vào hàng đợi."),
                    vars!("v" => v, "sẵn sàng" => queue.len()),
                );
                // @show
            }
        }
    }
    let complete = order.len() == N; // @complete
    // @end
    let count = order.len();
    ui.order(order);
    if complete {
        ui.show(
            "complete",
            "finish",
            "Đã xếp đủ các đỉnh. Mọi cạnh đều đi từ đỉnh đứng trước đến đỉnh đứng sau.",
            vars!("đã xếp" => count),
        );
    } else {
        ui.marks.active = (0..N).filter(|&u| degree[u] > 0).collect();
        ui.show(
            "complete",
            "error",
            format!(
                "Có chu trình nên {} đỉnh còn phụ thuộc và chưa thể xếp.",
                N - count
            ),
            vars!("đã xếp" => count, "còn lại" => N - count),
        );
    }
}
