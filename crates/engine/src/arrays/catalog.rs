use super::Lesson;

fn sort(id: &'static str, name: &'static str, source: &'static str) -> Lesson {
    Lesson {
        id,
        name,
        source,
        category: "sort",
        input: vec![7, 2, 9, 4, 6, 1, 8, 3, 5],
        min_len: 2,
        max_len: 32,
        min: -99,
        max: 99,
        hint: "Nhập 2–32 số nguyên từ −99 đến 99, cách nhau bằng dấu phẩy hoặc khoảng trắng.",
        time: "O(n²)",
        space: "O(1)",
        ..Lesson::default()
    }
}

fn search(id: &'static str, name: &'static str, source: &'static str) -> Lesson {
    Lesson {
        category: "search",
        input: vec![2, 5, 9, 12, 18, 21, 23, 28, 37, 44, 51],
        target: Some(23),
        target_min: -99,
        target_max: 99,
        target_label: "Giá trị cần tìm",
        hint: "Dùng 2–32 số nguyên từ −99 đến 99, sắp xếp theo thứ tự tăng dần.",
        time: "O(log n)",
        ..sort(id, name, source)
    }
}

pub fn catalog() -> Vec<Lesson> {
    vec![
        Lesson {
            summary: "Chọn chốt và chia mảng thành hai miền để sắp xếp độc lập.",
            idea: "Chọn phần tử cuối làm chốt. Khi quét, đưa các giá trị nhỏ hơn chốt về bên trái. Đặt chốt tại ranh giới rồi xử lý miền nhỏ trước để giới hạn độ sâu ngăn xếp. Thời gian trung bình là O(n log n), xấu nhất O(n²).",
            time: "O(n log n)",
            space: "O(log n)",
            bug: "Bỏ sót phần tử ngay trước chốt khi phân hoạch. Thử mảng 7, 2, 5, 3, 4.",
            ..sort("quick-sort", "Quick Sort", include_str!("quick.rs"))
        },
        Lesson {
            summary: "Trộn từng cặp dãy có thứ tự, tăng gấp đôi độ dài sau mỗi lượt.",
            idea: "Mỗi phần tử riêng lẻ đã có thứ tự. Trộn hai dãy kề nhau bằng cách lấy phần tử đầu nhỏ hơn. Khi hai giá trị bằng nhau, ưu tiên dãy bên trái để giữ thứ tự ban đầu.",
            time: "O(n log n)",
            space: "O(n)",
            ..sort("merge-sort", "Merge Sort", include_str!("merge.rs"))
        },
        Lesson {
            summary: "Đổi chỗ hai số liền kề để đưa số lớn nhất dần về cuối mảng.",
            idea: "Sau mỗi lượt quét từ trái sang phải, số lớn nhất trong phần chưa sắp xếp nằm ở cuối phần đó. Khi một lượt không đổi chỗ lần nào, mảng đã có thứ tự. Những số bằng nhau giữ nguyên thứ tự tương đối.",
            ..sort("bubble-sort", "Bubble Sort", include_str!("bubble.rs"))
        },
        Lesson {
            summary: "Chọn số nhỏ nhất còn lại để lấp từng vị trí từ trái sang phải.",
            idea: "Tìm chỉ số của số nhỏ nhất trong đoạn chưa sắp xếp. Đưa số đó về đầu đoạn bằng một lần đổi chỗ. Đoạn đã hoàn thành ở bên trái dài thêm một phần tử.",
            ..sort(
                "selection-sort",
                "Selection Sort",
                include_str!("selection.rs"),
            )
        },
        Lesson {
            summary: "Chèn từng phần tử vào đúng vị trí trong đoạn đã sắp xếp.",
            idea: "Mở rộng đoạn có thứ tự từ bên trái. Dịch phần tử mới sang trái cho tới khi gặp số nhỏ hơn hoặc bằng nó. Mảng gần đúng thứ tự chỉ cần ít lần đổi chỗ.",
            ..sort(
                "insertion-sort",
                "Insertion Sort",
                include_str!("insertion.rs"),
            )
        },
        Lesson {
            summary: "Xây đống cực đại rồi chuyển phần tử gốc về cuối mảng.",
            idea: "Xem mảng như một cây nhị phân với hai con của nút i tại 2i + 1 và 2i + 2. Trong đống cực đại, nút cha luôn lớn hơn hoặc bằng mỗi nút con. Mỗi lần lấy gốc ra, đẩy gốc mới xuống để khôi phục tính chất này.",
            time: "O(n log n)",
            ..sort("heap-sort", "Heap Sort", include_str!("heap.rs"))
        },
        Lesson {
            summary: "Sắp xếp chèn với khoảng cách giảm dần giữa các phần tử.",
            idea: "Trước tiên đưa những phần tử ở xa về gần vị trí đích. Mỗi lượt giảm khoảng cách đi một nửa. Lượt cuối với khoảng cách 1 chính là sắp xếp chèn.",
            ..sort("shell-sort", "Shell Sort", include_str!("shell.rs"))
        },
        Lesson {
            summary: "Đếm tần suất từng giá trị để tìm vị trí của nó trong mảng kết quả.",
            idea: "Đếm số lần xuất hiện rồi cộng dồn để biết vị trí kết thúc của mỗi nhóm. Đi ngược mảng để đặt từng số vào vị trí còn trống cuối cùng trong nhóm. k là số giá trị có thể có từ 0 tới số lớn nhất.",
            time: "O(n + k)",
            space: "O(n + k)",
            min: 0,
            input: vec![4, 2, 2, 8, 3, 3, 1, 0, 6, 4],
            hint: "Nhập 2–32 số nguyên từ 0 đến 99. Thử lặp lại cùng một giá trị.",
            ..sort(
                "counting-sort",
                "Counting Sort",
                include_str!("counting.rs"),
            )
        },
        Lesson {
            summary: "Phân nhóm các số theo từng chữ số, bắt đầu từ hàng đơn vị.",
            idea: "Đưa mỗi số vào một trong mười nhóm theo chữ số đang xét. Nối các nhóm từ 0 tới 9, giữ thứ tự trong từng nhóm. Lặp lại cho các hàng cao hơn đến khi đã xét đủ d chữ số.",
            time: "O(d · n)",
            space: "O(n)",
            min: 0,
            input: vec![42, 15, 71, 9, 34, 19, 56, 31, 8],
            hint: "Nhập 2–32 số nguyên từ 0 đến 99. Thử các số có cùng chữ số hàng đơn vị.",
            ..sort("radix-sort", "Radix Sort", include_str!("radix.rs"))
        },
        Lesson {
            summary: "Quét hai chiều để đẩy số lớn về cuối và kéo số nhỏ về đầu.",
            idea: "Mỗi lượt đi đưa số lớn nhất về bên phải. Lượt về đưa số nhỏ nhất về bên trái. Sau mỗi lượt, thu hẹp đoạn chưa sắp xếp và dừng nếu không còn lần đổi chỗ nào.",
            ..sort(
                "cocktail-sort",
                "Cocktail Sort",
                include_str!("cocktail.rs"),
            )
        },
        Lesson {
            summary: "Dựa vào phần tử giữa để loại một nửa khoảng tìm kiếm.",
            idea: "Xét khoảng từ lo đến trước hi trên mảng đã sắp xếp. So sánh phần tử giữa với mục tiêu rồi bỏ nửa chắc chắn không chứa nó. Độ dài khoảng phải giảm sau mỗi lần tìm chưa thành công.",
            bug: "Đặt lo = mid thay vì mid + 1, khiến khoảng tìm kiếm có thể đứng yên. Thử tìm 3 trong 1, 2.",
            ..search("binary-search", "Binary Search", include_str!("binary.rs"))
        },
        Lesson {
            summary: "Xét lần lượt từng phần tử cho đến khi gặp giá trị cần tìm.",
            idea: "Bắt đầu từ vị trí đầu tiên, dừng ngay khi tìm được mục tiêu. Có thể dùng trên mảng chưa sắp xếp. Nếu có nhiều kết quả, trả về vị trí đầu tiên.",
            time: "O(n)",
            input: vec![19, 4, 31, 2, 14, 23, 11, 23, 9],
            hint: "Nhập 2–32 số nguyên từ −99 đến 99 theo thứ tự bất kỳ.",
            ..search("linear-search", "Linear Search", include_str!("linear.rs"))
        },
        Lesson {
            summary: "Nhảy qua từng khối rồi quét khối có thể chứa mục tiêu.",
            idea: "So sánh mục tiêu với số cuối mỗi khối có độ dài xấp xỉ căn bậc hai của n. Khi số cuối khối đủ lớn, tìm tuần tự bên trong khối đó.",
            time: "O(√n)",
            ..search("jump-search", "Jump Search", include_str!("jump.rs"))
        },
        Lesson {
            summary: "Ước lượng vị trí cần tìm dựa vào giá trị ở hai đầu khoảng.",
            idea: "Mục tiêu càng gần giá trị đầu khoảng thì vị trí dò càng gần đầu khoảng. Với các số phân bố đều, thời gian trung bình có thể đạt O(log log n). Khi phân bố lệch, trường hợp xấu nhất cần O(n).",
            time: "O(n)",
            ..search(
                "interpolation-search",
                "Interpolation Search",
                include_str!("interpolation.rs"),
            )
        },
        Lesson {
            summary: "Nhân đôi phạm vi dò rồi tìm kiếm nhị phân trong khối vừa xác định.",
            idea: "Kiểm tra vị trí cuối của các đoạn dài 1, 2, 4, 8… tới khi cận trên đủ lớn hoặc đã chạm cuối mảng. Dùng tìm kiếm nhị phân trong phần còn lại. Cách này đặc biệt hữu ích khi mục tiêu gần đầu mảng.",
            ..search(
                "exponential-search",
                "Exponential Search",
                include_str!("exponential.rs"),
            )
        },
    ]
}
