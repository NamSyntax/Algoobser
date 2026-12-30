use crate::{Lesson, Recorder, Request};

mod board;
mod coin_change;
mod edit_distance;
mod fibonacci;
mod kadane;
mod knapsack;
mod lcs;
mod lis;

#[cfg(test)]
mod tests;

pub fn catalog() -> Vec<Lesson> {
    let sequence = |id, name, summary, idea, source| Lesson {
        id,
        name,
        category: "dp",
        summary,
        idea,
        time: "O(mn)",
        space: "O(mn)",
        min_len: 2,
        max_len: 16,
        min: 0,
        max: 9,
        target_min: 1,
        target_max: 15,
        target_label: "Độ dài dãy A",
        hint: "Ghép dãy A rồi đến dãy B. Chọn độ dài A sao cho cả hai dãy đều có phần tử.",
        source,
        ..Lesson::default()
    };
    vec![
        Lesson {
            id: "fibonacci",
            name: "Fibonacci",
            category: "dp",
            summary: "Tính từng số Fibonacci từ tổng của hai số đứng trước.",
            idea: "Bắt đầu với F(0) = 0 và F(1) = 1. Mỗi số tiếp theo dùng lại hai kết quả đã biết. Bảng lưu toàn bộ dãy để bạn có thể theo dõi từng phép cộng.",
            time: "O(n)",
            space: "O(n)",
            input: vec![8],
            min_len: 1,
            max_len: 1,
            min: 0,
            max: 24,
            hint: "Nhập một chỉ số n từ 0 đến 24. Phần tử đầu tiên là F(0).",
            source: include_str!("fibonacci.rs"),
            ..Lesson::default()
        },
        Lesson {
            id: "lis",
            name: "Longest Increasing Subsequence",
            category: "dp",
            summary: "Tìm dãy con tăng nghiêm ngặt dài nhất, có thể bỏ qua phần tử.",
            idea: "Ở vị trí i, thử nối phần tử hiện tại vào mỗi dãy kết thúc trước nó có giá trị cuối nhỏ hơn. Lưu độ dài tốt nhất và vị trí liền trước để truy vết. Đáp án có thể kết thúc ở bất kỳ vị trí nào.",
            time: "O(n²)",
            space: "O(n)",
            input: vec![3, 1, 5, 2, 6, 4, 9],
            min_len: 1,
            max_len: 16,
            min: -99,
            max: 99,
            hint: "Nhập 1–16 số nguyên. Hai giá trị bằng nhau không tạo thành một bước tăng.",
            source: include_str!("lis.rs"),
            ..Lesson::default()
        },
        Lesson {
            id: "knapsack",
            name: "0/1 Knapsack",
            category: "dp",
            summary: "Chọn đồ có tổng giá trị cao nhất trong giới hạn khối lượng.",
            idea: "Mỗi hàng xét thêm một vật. Ở sức chứa c, so sánh bỏ qua vật với lấy vật và dùng phần sức chứa còn lại. Cả hai phương án đều tra hàng trước nên mỗi vật chỉ được lấy một lần.",
            time: "O(nW)",
            space: "O(nW)",
            input: vec![2, 3, 3, 4, 4, 5, 5, 8],
            min_len: 2,
            max_len: 12,
            min: 1,
            max: 30,
            target: Some(7),
            target_min: 0,
            target_max: 16,
            target_label: "Sức chứa W",
            hint: "Nhập 1–6 cặp khối lượng và giá trị. Ví dụ 2, 3, 5, 8 là hai vật nặng 2 và 5, giá trị 3 và 8.",
            source: include_str!("knapsack.rs"),
            ..Lesson::default()
        },
        Lesson {
            id: "coin-change",
            name: "Coin Change",
            category: "dp",
            summary: "Đổi đúng số tiền cần tìm bằng ít đồng xu nhất có thể.",
            idea: "Để tạo số tiền s, thử dùng từng mệnh giá làm đồng cuối cùng. Nếu phần tiền còn lại đổi được, cộng một vào số đồng đã dùng rồi lấy phương án nhỏ nhất. Có thể dùng lại cùng một mệnh giá.",
            time: "O(nS)",
            space: "O(S)",
            input: vec![1, 3, 4],
            min_len: 1,
            max_len: 8,
            min: 1,
            max: 20,
            target: Some(6),
            target_min: 0,
            target_max: 24,
            target_label: "Số tiền S",
            hint: "Nhập 1–8 mệnh giá nguyên dương. Số lượng xu mỗi loại không giới hạn.",
            source: include_str!("coin_change.rs"),
            ..Lesson::default()
        },
        Lesson {
            input: vec![1, 2, 3, 2, 4, 2, 1, 2, 4],
            target: Some(5),
            ..sequence(
                "lcs",
                "Longest Common Subsequence",
                "Tìm dãy con chung dài nhất vẫn giữ thứ tự trong hai dãy.",
                "Mỗi ô xét hai đoạn đầu của A và B. Nếu hai phần tử cuối giống nhau, nối chúng vào lời giải ở ô chéo. Nếu khác nhau, thử bỏ phần tử cuối của một trong hai dãy và chọn độ dài lớn hơn.",
                include_str!("lcs.rs"),
            )
        },
        Lesson {
            input: vec![1, 2, 3, 4, 1, 3, 5],
            target: Some(4),
            ..sequence(
                "edit-distance",
                "Edit Distance",
                "Đếm ít nhất bao nhiêu lần chèn, xóa hoặc thay để biến A thành B.",
                "Khoảng cách Levenshtein tính mỗi lần chỉnh sửa là một đơn vị. Nếu hai phần tử cuối giống nhau, giữ chi phí của ô chéo. Nếu khác, chọn phép chèn, xóa hoặc thay thế có tổng chi phí thấp nhất.",
                include_str!("edit_distance.rs"),
            )
        },
        Lesson {
            id: "kadane",
            name: "Kadane’s Algorithm",
            category: "dp",
            summary: "Tìm đoạn liên tiếp không rỗng có tổng lớn nhất trong mảng.",
            idea: "Tại mỗi phần tử, chọn mở đoạn mới hoặc nối dài đoạn tốt nhất ngay trước đó. Lưu lại tổng lớn nhất từng gặp. Khi toàn bộ mảng là số âm, kết quả là phần tử lớn nhất.",
            time: "O(n)",
            space: "O(n)",
            input: vec![-2, 1, -3, 4, -1, 2, 1, -5, 4],
            min_len: 1,
            max_len: 16,
            min: -99,
            max: 99,
            hint: "Nhập 1–16 số nguyên. Thử một dãy toàn số âm để xem thuật toán chọn điểm bắt đầu.",
            source: include_str!("kadane.rs"),
            ..Lesson::default()
        },
    ]
}

pub fn run(req: &Request, trace: &mut Recorder) -> Result<(), String> {
    match req.id.as_str() {
        "fibonacci" => fibonacci::run(req, trace),
        "lis" => lis::run(req, trace),
        "knapsack" => {
            if !req.input.len().is_multiple_of(2) {
                return Err(
                    "Mỗi vật cần hai số gồm khối lượng và giá trị. Hãy nhập đủ cặp.".into(),
                );
            }
            knapsack::run(req, trace);
        }
        "coin-change" => coin_change::run(req, trace),
        "lcs" | "edit-distance" => {
            if req.target as usize >= req.input.len() || req.target < 1 {
                return Err(
                    "Độ dài A phải từ 1 đến số phần tử trừ một để B còn ít nhất một phần tử."
                        .into(),
                );
            }
            if req.id == "lcs" {
                lcs::run(req, trace);
            } else {
                edit_distance::run(req, trace);
            }
        }
        "kadane" => kadane::run(req, trace),
        _ => return Err("Không tìm thấy bài quy hoạch động.".into()),
    }
    Ok(())
}
