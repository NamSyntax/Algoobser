//! Eight-node examples with a stable correspondence between input slots, edges and SVG.
use crate::{Frame, Lesson, Recorder, Request};
use serde_json::json;

macro_rules! vars {
    ($($key:literal => $val:expr),* $(,)?) => {
        vec![$(($key, ($val).to_string())),*]
    };
}

mod bellman;
mod breadth;
mod depth;
mod kruskal;
mod prim;
mod shortest;
mod topo;

#[cfg(test)]
mod tests;

const N: usize = 8;
const GOAL: usize = N - 1;
const INF: i32 = i32::MAX;
const XY: [[i32; 2]; N] = [
    [40, 144],
    [160, 64],
    [160, 224],
    [280, 64],
    [280, 224],
    [400, 64],
    [400, 224],
    [520, 144],
];
const LINKS: [(usize, usize); 11] = [
    (0, 1),
    (0, 2),
    (1, 3),
    (1, 4),
    (2, 4),
    (3, 5),
    (4, 5),
    (4, 6),
    (5, 7),
    (6, 7),
    (3, 4),
];
const WEIGHTS: [i32; 11] = [3, 8, 5, 4, 7, 5, 4, 8, 4, 8, 5];
const WEIGHT_HINT: &str = "Đặt trọng số cho từng cạnh. Nhập 0 để bỏ cạnh.";
const LINK_HINT: &str = "Nhập 1 để bật cạnh hoặc 0 để tắt cạnh.";

fn lesson(id: &'static str, name: &'static str, source: &'static str) -> Lesson {
    Lesson {
        id,
        name,
        source,
        category: "graph",
        edges: LINKS
            .iter()
            .map(|&(a, b)| {
                if id == "bellman-ford" && (a, b) == (3, 5) {
                    (b, a)
                } else {
                    (a, b)
                }
            })
            .collect(),
        input: WEIGHTS.to_vec(),
        min_len: LINKS.len(),
        max_len: LINKS.len(),
        min: 0,
        max: 9,
        hint: WEIGHT_HINT,
        time: "O(V + E)",
        space: "O(V)",
        ..Lesson::default()
    }
}

pub fn catalog() -> Vec<Lesson> {
    vec![
        Lesson {
            summary: "Duyệt từng lớp từ đỉnh 0 bằng hàng đợi, đỉnh gần được thăm trước.",
            idea: "BFS đánh dấu mỗi đỉnh ngay khi đưa vào hàng đợi. Đỉnh vào trước được lấy ra trước. Số lớp từ đỉnh 0 cũng là số cạnh ít nhất cần đi qua.",
            hint: LINK_HINT,
            input: vec![1; LINKS.len()],
            max: 1,
            ..lesson("bfs", "Breadth-First Search", include_str!("breadth.rs"))
        },
        Lesson {
            summary: "Đi sâu theo một nhánh rồi quay lại bằng ngăn xếp để thử nhánh kế.",
            idea: "DFS ưu tiên đỉnh được đưa vào ngăn xếp sau cùng. Cạnh đến một đỉnh có thể xuất hiện nhiều lần trên ngăn xếp, nhưng ta chỉ xử lý lần lấy ra đầu tiên.",
            hint: LINK_HINT,
            input: vec![1; LINKS.len()],
            max: 1,
            space: "O(V + E)",
            ..lesson("dfs", "Depth-First Search", include_str!("depth.rs"))
        },
        Lesson {
            summary: "Tìm đường đi ít tốn kém nhất từ 0 đến 7 với trọng số không âm.",
            idea: "Luôn lấy đỉnh chưa chốt có tổng chi phí nhỏ nhất. Với trọng số không âm, khoảng cách đến đỉnh đó đã tối ưu. Dừng khi lấy được đỉnh 7 rồi lần ngược các cạnh đã lưu.",
            time: "O((V + E) log V)",
            space: "O(V + E)",
            ..lesson("dijkstra", "Dijkstra", include_str!("shortest.rs"))
        },
        Lesson {
            summary: "Ưu tiên đường đi có triển vọng dựa trên chi phí và khoảng cách tới đích.",
            idea: "A* ưu tiên tổng chi phí đã đi g và ước lượng còn lại h. Ở đây h là khoảng cách thẳng tới đỉnh 7 nhân trọng số nhỏ nhất, chia cho độ dài tối đa một cạnh (200) rồi làm tròn xuống. Mỗi cạnh đủ chi trả cho phần ước lượng giảm đi, nên có thể chốt từng đỉnh như Dijkstra.",
            time: "O((V + E) log V)",
            space: "O(V + E)",
            ..lesson("a-star", "A* Search", include_str!("shortest.rs"))
        },
        Lesson {
            summary: "Mở rộng cây khung từ đỉnh 0 bằng cạnh rẻ nhất nối ra bên ngoài.",
            idea: "Prim duy trì một cây liên thông. Hàng đợi ưu tiên lưu những cạnh đi ra từ cây, bỏ qua cạnh có cả hai đầu đã thuộc cây. Khi cây có đủ tám đỉnh, tổng trọng số là nhỏ nhất.",
            time: "O(E log E)",
            space: "O(V + E)",
            ..lesson("prim", "Prim", include_str!("prim.rs"))
        },
        Lesson {
            summary: "Ghép các thành phần rời nhau theo thứ tự cạnh từ nhẹ đến nặng.",
            idea: "Kruskal xét các cạnh theo trọng số tăng dần. Cấu trúc tập hợp rời nhau lưu đại diện của mỗi thành phần. Chỉ chọn cạnh khi hai đầu có đại diện khác nhau để tránh tạo chu trình.",
            time: "O(E log E)",
            space: "O(V + E)",
            ..lesson("kruskal", "Kruskal", include_str!("kruskal.rs"))
        },
        Lesson {
            summary: "Nới lỏng từng cạnh có hướng, tìm đường ngắn nhất và phát hiện chu trình âm.",
            idea: "Sau tối đa V − 1 lượt, mọi đường đi đơn từ 0 đã được xét. Nếu vẫn giảm được một chi phí ở lượt tiếp theo thì có chu trình âm đi tới được từ 0. Thử đặt trọng số cạnh 53 thành −9.",
            input: vec![3, 8, 5, 4, 7, -3, 2, 8, 4, 8, 4],
            min: -9,
            hint: "Đặt trọng số cho từng cạnh có hướng. Nhập 0 để bỏ cạnh, số âm để giảm chi phí.",
            time: "O(VE)",
            ..lesson("bellman-ford", "Bellman–Ford", include_str!("bellman.rs"))
        },
        Lesson {
            summary: "Xếp các đỉnh theo quan hệ phụ thuộc, phát hiện thứ tự bất khả thi.",
            idea: "Thuật toán Kahn lấy từng đỉnh không còn cạnh đi vào rồi xóa các phụ thuộc từ đỉnh đó. Nếu hàng đợi rỗng khi vẫn còn đỉnh, đồ thị có chu trình. Thử đảo chiều cạnh 35.",
            input: vec![1; LINKS.len()],
            min: -1,
            max: 1,
            hint: "Nhập 1 để giữ chiều, −1 để đảo chiều, 0 để bỏ cạnh.",
            ..lesson(
                "topological-sort",
                "Topological Sort",
                include_str!("topo.rs"),
            )
        },
    ]
}

#[derive(Clone, Copy, Debug)]
struct Edge {
    id: usize,
    from: usize,
    to: usize,
    weight: i32,
}

struct Graph {
    edges: Vec<Edge>,
    adj: [Vec<Edge>; N],
    directed: bool,
    weighted: bool,
}

impl Graph {
    fn new(req: &Request) -> Self {
        let directed = matches!(req.id.as_str(), "bellman-ford" | "topological-sort");
        let weighted = !matches!(req.id.as_str(), "bfs" | "dfs" | "topological-sort");
        let mut edges = Vec::with_capacity(LINKS.len());
        let mut adj = std::array::from_fn(|_| Vec::new());
        for (id, (&(mut from, mut to), &weight)) in LINKS.iter().zip(&req.input).enumerate() {
            if weight == 0 {
                continue;
            }
            // Bellman–Ford has a directed cycle 3 → 4 → 5 → 3.
            if (req.id == "bellman-ford" && (from, to) == (3, 5))
                || (req.id == "topological-sort" && weight < 0)
            {
                std::mem::swap(&mut from, &mut to);
            }
            let edge = Edge {
                id,
                from,
                to,
                weight,
            };
            edges.push(edge);
            adj[from].push(edge);
            if !directed {
                adj[to].push(Edge {
                    from: to,
                    to: from,
                    ..edge
                });
            }
        }
        Self {
            edges,
            adj,
            directed,
            weighted,
        }
    }
}

// Visualization state does not participate in algorithm decisions.
#[derive(Default)]
struct Marks {
    active: Vec<usize>,
    done: Vec<usize>,
    marked: Vec<usize>,
    edges: Vec<usize>,
    focus: Option<usize>,
    metric: &'static str,
    values: Vec<i32>,
    row_name: &'static str,
    row: Vec<usize>,
}

struct Board<'a> {
    graph: &'a Graph,
    recorder: &'a mut Recorder,
    marks: Marks,
}

impl Board<'_> {
    fn show(
        &mut self,
        marker: &'static str,
        kind: &'static str,
        message: impl Into<String>,
        vars: Vec<(&'static str, String)>,
    ) {
        let m = &self.marks;
        let links: Vec<_> = self
            .graph
            .edges
            .iter()
            .map(|e| (e.id, e.from, e.to, e.weight))
            .collect();
        self.recorder.push(
            marker,
            Frame {
                values: m.values.clone(),
                active: m.active.clone(),
                marked: m.marked.clone(),
                done: m.done.clone(),
                vars,
                kind,
                message: message.into(),
                extra: json!({
                    "xy": XY, "links": links,
                    "directed": self.graph.directed, "weighted": self.graph.weighted,
                    "edges": m.edges, "focus": m.focus, "metric": m.metric,
                    "rowName": m.row_name, "row": m.row,
                }),
                ..Frame::default()
            },
        );
    }

    fn edge(&mut self, e: Edge) {
        self.marks.focus = Some(e.id);
        self.marks.active = vec![e.from, e.to];
    }

    fn node(&mut self, u: usize) {
        self.marks.focus = None;
        self.marks.active = vec![u];
    }

    fn clear(&mut self) {
        self.marks.active.clear();
        self.marks.focus = None;
        self.marks.marked.clear();
    }

    fn order(&mut self, output: Vec<usize>) {
        self.clear();
        self.marks.row_name = "Thứ tự";
        self.marks.row = output;
    }

    fn result_path(&mut self, parent: &[Option<Edge>; N], cost: i32) {
        self.clear();
        self.marks.edges.clear();
        self.marks.row_name = "Đường đi";
        self.marks.row.clear();
        if cost == INF {
            self.show(
                "complete",
                "finish",
                "Không có đường đi từ 0 đến 7.",
                vars!("d[7]" => "∞"),
            );
            return;
        }
        let mut u = GOAL;
        self.marks.row.push(u);
        while let Some(e) = parent[u] {
            self.marks.edges.push(e.id);
            self.marks.row.push(e.from);
            u = e.from;
        }
        self.marks.row.reverse();
        self.marks.done.clone_from(&self.marks.row);
        self.show(
            "complete",
            "finish",
            format!("Đường ngắn nhất từ 0 đến 7 có tổng chi phí {cost}."),
            vars!("d[7]" => cost),
        );
    }
}

pub fn run(req: &Request, trace: &mut Recorder) -> Result<(), String> {
    let graph = Graph::new(req);
    let mut board = Board {
        graph: &graph,
        recorder: trace,
        marks: Marks::default(),
    };
    match req.id.as_str() {
        "bfs" => breadth::run(&graph, &mut board),
        "dfs" => depth::run(&graph, &mut board),
        "dijkstra" | "a-star" => shortest::run(&graph, &mut board, req.id == "a-star"),
        "prim" => prim::run(&graph, &mut board),
        "kruskal" => kruskal::run(&graph, &mut board),
        "bellman-ford" => bellman::run(&graph, &mut board),
        "topological-sort" => topo::run(&graph, &mut board),
        _ => return Err("Thuật toán đồ thị không hợp lệ.".into()),
    }
    Ok(())
}
