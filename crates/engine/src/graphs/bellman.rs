use super::{Board, GOAL, Graph, INF, N};

pub(super) fn run(graph: &Graph, ui: &mut Board<'_>) {
    // @code
    let mut distance = [INF; N];
    let mut parent = [None; N];
    distance[0] = 0; // @start
    // @hide
    ui.marks.metric = "Chi phí";
    ui.marks.values = distance.to_vec();
    ui.show(
        "start",
        "start",
        "Đặt chi phí tại 0 bằng 0. Mọi đỉnh khác chưa có đường đi.",
        vars!("d[0]" => 0),
    );
    // @show
    for pass in 1..=N {
        let mut changed = false;
        for &edge in &graph.edges {
            let u = edge.from;
            let v = edge.to;
            if distance[u] == INF {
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
                format!(
                    "Lượt {pass}, thử đi từ {u} đến {v} với chi phí mới {cost} thay cho {old}."
                ),
                vars!("lượt" => pass, "u" => u, "v" => v, "cost" => cost),
            );
            // @show
            if cost < distance[v] {
                // @try
                if pass == N {
                    // @cycle
                    // @hide
                    ui.show("cycle", "error", "Lượt thứ 8 vẫn giảm được chi phí. Chu trình âm 3 → 4 → 5 → 3 đi tới được từ đỉnh 0.", vars!("lượt" => pass, "u" => u, "v" => v));
                    // @show
                    return;
                }
                distance[v] = cost;
                parent[v] = Some(edge);
                changed = true; // @relax
                // @hide
                ui.marks.values[v] = cost;
                ui.marks.edges = parent.iter().flatten().map(|e| e.id).collect();
                ui.show(
                    "relax",
                    "write",
                    format!("Cập nhật chi phí đến đỉnh {v} thành {cost}."),
                    vars!("lượt" => pass, "v" => v, "d[v]" => cost),
                );
                // @show
            }
        }
        // @hide
        ui.clear();
        let status = if changed {
            "Chi phí đã đổi, cần quét lại."
        } else {
            "Mọi chi phí đều giữ nguyên, có thể dừng."
        };
        ui.show(
            "check",
            "check",
            format!("Hết lượt {pass}. {status}"),
            vars!("lượt" => pass, "changed" => changed),
        );
        // @show
        if !changed {
            // @check
            break;
        }
    } // @complete
    // @end
    ui.result_path(&parent, distance[GOAL]);
}
