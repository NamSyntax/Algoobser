use super::board::{borders, paired};
use crate::{Recorder, Request};

pub(super) fn run(req: &Request, trace: &mut Recorder) {
    let (a, b) = req.input.split_at(req.target as usize);
    // @code
    let cols = b.len() + 1;
    let mut dp = vec![0; (a.len() + 1) * cols]; // @base
    // @hide
    let mut board = paired(trace, a, b);
    board.start(
        "base",
        &dp,
        borders(a.len(), b.len()),
        "Khi một dãy rỗng, độ dài dãy con chung là 0.",
    );
    // @show
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let k = i * cols + j;
            let (x, y) = (a[i - 1], b[j - 1]);
            if x == y {
                dp[k] = dp[k - cols - 1] + 1; // @match
                // @hide
                board.write(
                    "match",
                    &dp,
                    k,
                    &[k - cols - 1],
                    [
                        ("i", i as i32),
                        ("j", j as i32),
                        ("x", x),
                        ("y", y),
                        ("dp[k]", dp[k]),
                    ],
                    format!(
                        "Cùng gặp {x}. Nối vào dãy của ô chéo để đạt độ dài {}.",
                        dp[k]
                    ),
                );
                // @show
            } else {
                dp[k] = dp[k - cols].max(dp[k - 1]); // @skip
                // @hide
                board.write(
                    "skip",
                    &dp,
                    k,
                    &[k - cols, k - 1],
                    [
                        ("i", i as i32),
                        ("j", j as i32),
                        ("x", x),
                        ("y", y),
                        ("dp[k]", dp[k]),
                    ],
                    format!(
                        "{x} khác {y}. Chọn độ dài lớn hơn từ ô trên ({}) và ô trái ({}).",
                        dp[k - cols],
                        dp[k - 1]
                    ),
                );
                // @show
            }
        }
    }
    let result = dp[a.len() * cols + b.len()]; // @answer
    // @end
    let (mut i, mut j) = (a.len(), b.len());
    let mut path = Vec::new();
    let mut sequence = Vec::new();
    while i > 0 && j > 0 {
        let k = i * cols + j;
        if a[i - 1] == b[j - 1] {
            path.push(k);
            sequence.push(a[i - 1]);
            i -= 1;
            j -= 1;
        } else if dp[k - cols] >= dp[k - 1] {
            i -= 1;
        } else {
            j -= 1;
        }
    }
    sequence.reverse();
    let message = if result == 0 {
        "Hai dãy không có phần tử chung. Độ dài là 0.".into()
    } else {
        format!("Một dãy con chung dài nhất là {sequence:?}, có độ dài {result}.")
    };
    board.finish("answer", &dp, dp.len() - 1, path, message);
}
