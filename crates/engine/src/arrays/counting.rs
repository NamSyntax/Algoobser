use super::{Request, Steps};

pub(super) fn run(req: &Request, t: &mut Steps<'_>) -> Vec<i32> {
    // @code
    let a = req.input.clone(); // @start
    let max = a.iter().copied().max().unwrap_or(0);
    let mut count = vec![0; max as usize + 1];
    for (i, &value) in a.iter().enumerate() {
        count[value as usize] += 1; // @count
        // @hide
        let frequency = count[value as usize];
        t.at("count", &a)
            .active([i])
            .var("i", i)
            .var("value", value)
            .var("count", frequency)
            .emit(
                "write",
                format!("Đã đếm được {frequency} lần xuất hiện của số {value}."),
            );
        // @show
    }
    for k in 1..count.len() {
        count[k] += count[k - 1]; // @sum
        // @hide
        if count[k] > count[k - 1] {
            t.at("sum", &a)
                .marked((0..a.len()).filter(|&i| a[i] == k as i32))
                .var("k", k)
                .var("count[k]", count[k])
                .emit(
                    "write",
                    format!("Có {} phần tử nhỏ hơn hoặc bằng {k}.", count[k]),
                );
        }
        // @show
    }
    let mut out = vec![0; a.len()];
    // @hide
    let mut ids = vec![0; a.len()];
    // @show
    for (i, &value) in a.iter().enumerate().rev() {
        let key = value as usize;
        count[key] -= 1;
        out[count[key]] = value; // @place
        // @hide
        ids[count[key]] = t.ids[i];
        t.at("place", &a)
            .active([i])
            .var("i", i)
            .var("value", value)
            .var("out", count[key])
            .emit(
                "write",
                format!("Ghi {value} vào ô {} của mảng phụ.", count[key]),
            );
        // @show
    }
    // @hide
    t.ids = ids;
    // @show
    out // @finish
    // @end
}
