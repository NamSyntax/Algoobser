use super::board::{borders, paired};
use crate::{Recorder, Request};

pub(super) fn run(req: &Request, trace: &mut Recorder) {
    let (a, b) = req.input.split_at(req.target as usize);
    // @code
    let cols = b.len() + 1;
    let mut dp = vec![0; (a.len() + 1) * cols];
    for i in 0..=a.len() {
        dp[i * cols] = i as i32;
    }
    for (j, value) in dp[..cols].iter_mut().enumerate() {
        *value = j as i32; // @base
    }
    // @hide
    let mut board = paired(trace, a, b);
    board.start(
        "base",
        &dp,
        borders(a.len(), b.len()),
        "Cột đầu đếm số lần xóa để về dãy rỗng. Hàng đầu đếm số lần chèn vào dãy rỗng.",
    );
    // @show
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let k = i * cols + j;
            let (x, y) = (a[i - 1], b[j - 1]);
            let diag = dp[k - cols - 1];
            if x == y {
                dp[k] = diag; // @same
                // @hide
                board.write(
                    "same",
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
                    format!("Giữ nguyên {x}. Chi phí bằng ô chéo phía trên là {diag}."),
                );
                // @show
            } else {
                let del = dp[k - cols];
                let ins = dp[k - 1];
                dp[k] = 1 + del.min(ins).min(diag); // @edit
                // @hide
                board.write(
                    "edit",
                    &dp,
                    k,
                    &[k - cols, k - 1, k - cols - 1],
                    [
                        ("i", i as i32),
                        ("j", j as i32),
                        ("x", x),
                        ("y", y),
                        ("dp[k]", dp[k]),
                    ],
                    format!(
                        "Xóa tốn {}, chèn tốn {}, thay tốn {}. Chọn chi phí {}.",
                        del + 1,
                        ins + 1,
                        diag + 1,
                        dp[k]
                    ),
                );
                // @show
            }
        }
    }
    let result = dp[a.len() * cols + b.len()]; // @answer
    // @end
    let (mut i, mut j) = (a.len(), b.len());
    let (mut insert, mut remove, mut replace) = (0, 0, 0);
    let mut path = Vec::new();
    while i > 0 || j > 0 {
        let k = i * cols + j;
        if i > 0 && j > 0 && a[i - 1] == b[j - 1] {
            i -= 1;
            j -= 1;
        } else if i > 0 && j > 0 && dp[k] == dp[k - cols - 1] + 1 {
            i -= 1;
            j -= 1;
            replace += 1;
        } else if i > 0 && dp[k] == dp[k - cols] + 1 {
            i -= 1;
            remove += 1;
        } else {
            j -= 1;
            insert += 1;
        }
        path.push(i * cols + j);
    }
    board.finish("answer", &dp, dp.len()-1, path, format!("Tối thiểu {result} lần chỉnh sửa. Một cách làm gồm {remove} lần xóa, {insert} lần chèn và {replace} lần thay."));
}
