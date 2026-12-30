use super::{Request, Steps};

pub(super) fn run(req: &Request, t: &mut Steps<'_>) -> Vec<i32> {
    // @code
    let mut a = req.input.clone(); // @start
    let mut width = 1;
    let mut tmp = Vec::with_capacity(a.len());
    // @hide
    let mut ids = Vec::with_capacity(a.len());
    // @show
    while width < a.len() {
        for lo in (0..a.len() - width).step_by(2 * width) {
            let mid = lo + width;
            let hi = (mid + width).min(a.len());
            let (mut i, mut j) = (lo, mid); // @split
            // @hide
            ids.clear();
            t.at("split", &a)
                .active(lo..mid)
                .marked(mid..hi)
                .var("lo", lo)
                .var("mid", mid)
                .var("hi", hi)
                .emit(
                    "visit",
                    format!("Chuẩn bị trộn hai đoạn [{lo}, {mid}) và [{mid}, {hi})."),
                );
            // @show
            tmp.clear();
            while i < mid || j < hi {
                // @hide
                if i < mid && j < hi {
                    t.at("cmp", &a)
                        .active([i, j])
                        .var("i", i)
                        .var("j", j)
                        .var("width", width)
                        .emit(
                            "compare",
                            format!("So sánh {} và {} ở đầu hai đoạn còn lại.", a[i], a[j]),
                        );
                }
                // @show
                let k = if j == hi || (i < mid && a[i] <= a[j]) {
                    // @cmp
                    i += 1;
                    i - 1
                } else {
                    j += 1;
                    j - 1
                };
                tmp.push(a[k]); // @append
                // @hide
                ids.push(t.ids[k]);
                t.at("append", &a)
                    .marked([k])
                    .var("k", k)
                    .var("tmp.len()", tmp.len())
                    .emit(
                        "write",
                        format!("Ghi {} vào chỉ số {} trong bộ đệm.", a[k], tmp.len() - 1),
                    );
                // @show
            }
            a[lo..hi].copy_from_slice(&tmp); // @merge
            // @hide
            t.ids[lo..hi].copy_from_slice(&ids);
            t.at("merge", &a)
                .active(lo..hi)
                .var("lo", lo)
                .var("hi", hi)
                .var("width", width)
                .emit(
                    "write",
                    format!(
                        "Chép đoạn đã trộn về mảng chính. Các số trong [{lo}, {hi}) đã tăng dần."
                    ),
                );
            // @show
        }
        width *= 2;
    }
    a // @finish
    // @end
}
