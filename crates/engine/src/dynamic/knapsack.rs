use super::board::Board;
use crate::{Recorder, Request};

pub(super) fn run(req: &Request, trace: &mut Recorder) {
    let capacity = req.target as usize;
    let items: Vec<_> = req
        .input
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| (pair[0] as usize, pair[1]))
        .collect();
    // @code
    let cols = capacity + 1;
    let mut dp = vec![0; (items.len() + 1) * cols]; // @base
    // @hide
    let rows =
        std::iter::once("∅".to_string()).chain(items.iter().map(|(w, v)| format!("{w} · {v}")));
    let mut board = Board::new(
        trace,
        rows,
        0..=capacity,
        "w · v",
        "Hàng thêm vật có khối lượng w và giá trị v. Cột là sức chứa.",
    );
    let empty = (0..cols).chain((1..=items.len()).map(|i| i * cols));
    board.start(
        "base",
        &dp,
        empty,
        "Khi chưa có vật hoặc sức chứa bằng 0, giá trị tốt nhất luôn bằng 0.",
    );
    // @show
    for (i, &(w, v)) in items.iter().enumerate() {
        for c in 1..=capacity {
            let up = i * cols + c;
            let k = up + cols;
            dp[k] = dp[up]; // @skip
            if w <= c {
                let take = v + dp[up - w];
                dp[k] = dp[k].max(take); // @choose
                // @hide
                let choice = if take > dp[up] {
                    "Chọn vật"
                } else {
                    "Bỏ qua vật"
                };
                board.write(
                    "choose",
                    &dp,
                    k,
                    &[up, up - w],
                    [
                        ("i", i as i32),
                        ("c", c as i32),
                        ("w", w as i32),
                        ("v", v),
                        ("take", take),
                    ],
                    format!(
                        "{choice} thứ {}. Lấy vật được {take}, bỏ qua được {}.",
                        i + 1,
                        dp[up]
                    ),
                );
            } else {
                board.write(
                    "skip",
                    &dp,
                    k,
                    &[up],
                    [("i", i as i32), ("c", c as i32), ("w", w as i32), ("v", v)],
                    format!(
                        "Vật nặng {w} vượt sức chứa {c}. Giữ giá trị {} từ hàng trước.",
                        dp[up]
                    ),
                );
                // @show
            }
        }
    }
    let result = dp[items.len() * cols + capacity]; // @answer
    // @end
    let mut c = capacity;
    let mut chosen = Vec::new();
    let mut path = Vec::new();
    for (i, &(w, _)) in items.iter().enumerate().rev() {
        let up = i * cols + c;
        if dp[up + cols] > dp[up] {
            chosen.push(i + 1);
            c -= w;
        }
        path.push(i * cols + c);
    }
    chosen.reverse();
    let message = if chosen.is_empty() {
        "Không vật nào vừa túi. Giá trị tối đa là 0.".into()
    } else {
        format!(
            "Chọn vật số {chosen:?}, tổng khối lượng {} và giá trị tối đa {result}.",
            capacity - c
        )
    };
    board.finish("answer", &dp, dp.len() - 1, path, message);
}
