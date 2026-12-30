use super::board::Board;
use crate::{Recorder, Request};

pub(super) fn run(req: &Request, trace: &mut Recorder) {
    let n = req.input[0] as usize;
    // @code
    let mut f = vec![0; n + 1]; // @base
    // @hide
    let mut board = Board::new(
        trace,
        ["F(i)"],
        0..=n,
        "i",
        "Mỗi cột là một chỉ số trong dãy Fibonacci.",
    );
    board.start("base", &f, [0], "Bắt đầu với F(0) = 0.");
    // @show
    if n >= 1 {
        f[1] = 1; // @one
        // @hide
        board.write(
            "one",
            &f,
            1,
            &[],
            [("i", 1), ("F(i)", 1)],
            "Cơ sở thứ hai là F(1) = 1.",
        );
        // @show
    }
    for i in 2..=n {
        f[i] = f[i - 2] + f[i - 1]; // @sum
        // @hide
        board.write(
            "sum",
            &f,
            i,
            &[i - 2, i - 1],
            [
                ("i", i as i32),
                ("F(i−2)", f[i - 2]),
                ("F(i−1)", f[i - 1]),
                ("F(i)", f[i]),
            ],
            format!("F({i}) = {} + {} = {}.", f[i - 2], f[i - 1], f[i]),
        );
        // @show
    }
    let result = f[n]; // @answer
    // @end
    board.finish(
        "answer",
        &f,
        n,
        [],
        format!("Đã tính đến chỉ số {n}. F({n}) = {result}."),
    );
}
