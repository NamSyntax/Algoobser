use super::board::Board;
use crate::{Recorder, Request};

pub(super) fn run(req: &Request, trace: &mut Recorder) {
    let a = &req.input;
    // @code
    let mut dp = vec![0; a.len()];
    dp[0] = a[0]; // @base
    let mut end = 0;
    // @hide
    let mut board = Board::new(
        trace,
        ["Tổng"],
        a,
        "a[i]",
        "Mỗi ô là tổng lớn nhất của một đoạn kết thúc đúng tại cột đó.",
    );
    board.start(
        "base",
        &dp,
        [0],
        format!("Đoạn đầu tiên chỉ có một phần tử, tổng bằng {}.", a[0]),
    );
    let (mut start, mut left) = (0, 0);
    // @show
    for i in 1..a.len() {
        let extend = dp[i - 1] + a[i];
        dp[i] = a[i].max(extend); // @choose
        // @hide
        let action = if a[i] > extend {
            start = i;
            "Bắt đầu đoạn mới"
        } else {
            "Nối dài đoạn trước"
        };
        board.write(
            "choose",
            &dp,
            i,
            &[i - 1],
            [
                ("i", i as i32),
                ("a[i]", a[i]),
                ("extend", extend),
                ("dp[i]", dp[i]),
            ],
            format!(
                "{action} tại i = {i}. Chọn giá trị lớn hơn giữa {} và {extend}.",
                a[i]
            ),
        );
        // @show
        if dp[i] > dp[end] {
            end = i; // @best
            // @hide
            left = start;
            board.write(
                "best",
                &dp,
                end,
                &[],
                [("end", end as i32), ("dp[end]", dp[end])],
                format!(
                    "Đoạn từ chỉ số {left} đến {end} có tổng tốt nhất đến lúc này là {}.",
                    dp[end]
                ),
            );
            // @show
        }
    }
    let result = dp[end]; // @answer
    // @end
    board.finish(
        "answer",
        &dp,
        end,
        left..=end,
        format!("Tổng lớn nhất là {result}, từ chỉ số {left} đến {end} (tính từ 0)."),
    );
}
