use super::board::{Board, display};
use crate::{Recorder, Request};

pub(super) fn run(req: &Request, trace: &mut Recorder) {
    let amount = req.target as usize;
    let coins: Vec<_> = req.input.iter().map(|&c| c as usize).collect();
    // @code
    let mut dp = vec![i32::MAX; amount + 1];
    dp[0] = 0; // @base
    // @hide
    let mut board = Board::new(
        trace,
        ["Số xu"],
        0..=amount,
        "Tiền",
        "Mỗi ô là số xu tối thiểu. ∞ nghĩa là chưa có cách đổi.",
    );
    board.start("base", &dp, [0], "Không cần đồng xu nào để đổi số tiền 0.");
    // @show
    for s in 1..=amount {
        for &coin in &coins {
            if coin > s {
                continue; // @skip
            }
            let rest = dp[s - coin];
            let cost = rest.saturating_add(1);
            dp[s] = dp[s].min(cost); // @choose
            // @hide
            let rem = s - coin;
            let detail = if rest == i32::MAX {
                format!("Chưa đổi được {rem} nên chưa thể dùng xu {coin} để tạo {s}.")
            } else {
                format!(
                    "Thêm xu {coin} vào cách đổi {rem} cần {cost} đồng. Tốt nhất hiện tại là {}.",
                    display(dp[s])
                )
            };
            board.write(
                "choose",
                &dp,
                s,
                &[rem],
                [
                    ("s", s as i32),
                    ("coin", coin as i32),
                    ("rest", rest),
                    ("dp[s]", dp[s]),
                ],
                detail,
            );
            // @show
        }
        // @hide
        if coins.iter().all(|&coin| coin > s) {
            board.write(
                "skip",
                &dp,
                s,
                &[],
                [("s", s as i32), ("dp[s]", dp[s])],
                format!("Mọi mệnh giá đều lớn hơn {s}. Chưa có cách đổi."),
            );
        }
        // @show
    }
    let result = dp[amount]; // @answer
    // @end
    let mut path = Vec::new();
    let message = if result == i32::MAX {
        format!("Không thể đổi đúng {amount} bằng các mệnh giá đã cho.")
    } else if result == 0 {
        "Số tiền 0 cần 0 đồng xu.".into()
    } else {
        let mut s = amount;
        let mut selected = Vec::new();
        while s > 0 {
            let Some(&coin) = coins.iter().find(|&&c| c <= s && dp[s - c] == dp[s] - 1) else {
                break;
            };
            selected.push(coin);
            s -= coin;
            path.push(s);
        }
        format!("Đổi {amount} cần ít nhất {result} đồng xu, có thể chọn {selected:?}.")
    };
    board.finish("answer", &dp, amount, path, message);
}
