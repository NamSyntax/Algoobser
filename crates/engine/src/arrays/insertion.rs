use super::{Request, Steps};

pub(super) fn run(req: &Request, t: &mut Steps<'_>) -> Vec<i32> {
    // @code
    let mut a = req.input.clone(); // @start
    for i in 1..a.len() {
        let mut j = i;
        while j > 0 {
            // @hide
            t.at("cmp", &a)
                .active([j - 1])
                .marked([j])
                .var("i", i)
                .var("j", j)
                .var("key", a[j])
                .emit(
                    "compare",
                    format!("So sánh {} với số đứng trước là {}.", a[j], a[j - 1]),
                );
            // @show
            if a[j - 1] <= a[j] {
                // @cmp
                break;
            }
            a.swap(j - 1, j); // @swap
            // @hide
            t.ids.swap(j - 1, j);
            t.at("swap", &a)
                .active([j])
                .marked([j - 1])
                .var("i", i)
                .var("j", j)
                .var("key", a[j - 1])
                .emit("swap", format!("Dịch {} sang trái một vị trí.", a[j - 1]));
            // @show
            j -= 1;
        }
    }
    a // @finish
    // @end
}
