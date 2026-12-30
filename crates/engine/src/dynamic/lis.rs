use super::board::Board;
use crate::{Recorder, Request};

pub(super) fn run(req: &Request, trace: &mut Recorder) {
    let a = &req.input;
    // @code
    let mut dp = vec![1; a.len()]; // @base
    let mut end = 0;
    // @hide
    let mut board = Board::new(
        trace,
        ["Độ dài"],
        a,
        "a[i]",
        "Mỗi ô là độ dài dãy con tăng tốt nhất kết thúc tại cột đó.",
    );
    board.start(
        "base",
        &dp,
        0..a.len(),
        "Mỗi phần tử tự tạo thành một dãy con độ dài 1.",
    );
    let mut prev = vec![None; a.len()];
    // @show
    for i in 1..a.len() {
        for j in 0..i {
            let improves = a[j] < a[i] && dp[j] >= dp[i]; // @test
            if improves {
                dp[i] = dp[j] + 1; // @extend
                // @hide
                prev[i] = Some(j);
                board.write(
                    "extend",
                    &dp,
                    i,
                    &[j],
                    [("i", i as i32), ("j", j as i32), ("dp[i]", dp[i])],
                    format!(
                        "{} < {}. Nối tiếp dãy kết thúc ở {j} để đạt độ dài {}.",
                        a[j], a[i], dp[i]
                    ),
                );
            } else {
                let detail = if a[j] >= a[i] {
                    format!("{} ≥ {} nên không thể nối vào dãy tăng.", a[j], a[i])
                } else {
                    format!(
                        "Dãy qua chỉ số {j} dài {}. Giữ độ dài tốt nhất là {}.",
                        dp[j] + 1,
                        dp[i]
                    )
                };
                board.write(
                    "test",
                    &dp,
                    i,
                    &[j],
                    [("i", i as i32), ("j", j as i32), ("dp[i]", dp[i])],
                    detail,
                );
                // @show
            }
        }
        if dp[i] > dp[end] {
            end = i;
        }
    }
    let result = dp[end]; // @answer
    // @end
    let mut path = Vec::new();
    let mut next = Some(end);
    while let Some(i) = next {
        path.push(i);
        next = prev[i];
    }
    let sequence: Vec<_> = path.iter().rev().map(|&i| a[i]).collect();
    board.finish(
        "answer",
        &dp,
        end,
        path,
        format!("Một dãy tăng dài nhất là {sequence:?}, gồm {result} phần tử."),
    );
}
