use super::{Request, Steps};

pub(super) fn run(req: &Request, t: &mut Steps<'_>) -> Vec<i32> {
    // @code
    let mut a = req.input.clone(); // @start
    let max = a.iter().copied().max().unwrap_or(0);
    let mut place = 1;
    while place <= max {
        let mut bins = vec![Vec::new(); 10];
        // @hide
        let mut ids = vec![Vec::new(); 10];
        // @show
        for (i, &value) in a.iter().enumerate() {
            let digit = (value / place % 10) as usize;
            bins[digit].push(value); // @bucket
            // @hide
            ids[digit].push(t.ids[i]);
            t.at("bucket", &a)
                .active([i])
                .var("i", i)
                .var("place", place)
                .var("digit", digit)
                .emit(
                    "write",
                    format!(
                        "Xét hàng {} của {value}. Nhóm {digit} hiện có {} số.",
                        if place == 1 { "đơn vị" } else { "chục" },
                        bins[digit].len()
                    ),
                );
            // @show
        }
        a = bins.into_iter().flatten().collect(); // @collect
        // @hide
        t.ids = ids.into_iter().flatten().collect();
        t.at("collect", &a)
            .active(0..a.len())
            .var("place", place)
            .emit(
                "write",
                "Ghép lần lượt các nhóm 0 đến 9, giữ nguyên thứ tự bên trong từng nhóm.",
            );
        // @show
        place *= 10;
    }
    a // @finish
    // @end
}
