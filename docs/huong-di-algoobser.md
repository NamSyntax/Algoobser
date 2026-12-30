# Algoobser v2 · Học cách tìm lỗi thuật toán từ một lần chạy

**Đề xuất để thử nghiệm** · Mốc khảo sát [`72c73e6`](https://github.com/NamSyntax/Algoobser/tree/72c73e6a11eb77e9d6afee57fa77608d24a26eaf) · Tài liệu khảo sát trước khi chuyển sang Rust. Xem [kiến trúc hiện tại](architecture.md).

**Quyết định đề xuất** — Làm một phòng thực hành thuật toán trên web. Viết lõi thuật toán và kiểm tra tính đúng bằng Rust, biên dịch sang WebAssembly. Mở đầu bằng một bài tìm lỗi trong bước phân hoạch của Quick Sort. Người học có thể gửi cho bạn mình một đường dẫn dừng ở đúng bước đang tranh luận.

Giả định ban đầu là một người phát triển, ưu tiên người đã biết vòng lặp và mảng, đọc được code nhưng hay mắc lỗi về chỉ số. Bài đầu dùng tiếng Việt. Nếu ưu tiên hàng đầu là gỡ lỗi ngay trên file cá nhân, hãy thử luồng nhập bản ghi từ CLI ở mục 6 trước khi đầu tư vào thư viện bài học.

## 1. Khoảnh khắc cần làm cho thật tốt

**Tại sao số 3 lại ở bên phải chốt 4?** Cho mảng `[7, 2, 5, 3, 4]`, chọn chốt ở cuối. Trong bài tập, người soạn cố ý làm sai cận trên của vòng lặp. Đây là lỗi giả lập, độc lập với lỗi nhập liệu trong ứng dụng hiện tại.

| Bước quan sát | Bản bỏ sót một phần tử | Bản đã sửa |
|---|---|---|
| Duyệt khi `p = 4` | `0..p - 1` duyệt 0, 1, 2 | `0..p` duyệt 0, 1, 2, 3 |
| Trước khi đặt chốt | `[2, 7, 5, 3, 4]` | `[2, 3, 5, 7, 4]` |
| Sau khi đặt chốt | `[2, 4, 5, 3, 7]` | `[2, 3, 4, 7, 5]` |
| Kiểm tra | Số 3 nhỏ hơn 4 ở phía phải | Các phần tử bên trái đều nhỏ hơn 4, bên phải đều lớn hơn hoặc bằng 4 |

Đây là **một lần phân hoạch**. Phần bên phải `[7, 5]` có thể chưa được sắp xếp. Bài dùng biến thể Lomuto với phép so sánh `<`, chốt cuối và mảng có ít nhất hai phần tử. Trong bản Rust dự kiến, `i` là vị trí tiếp theo để đặt phần tử nhỏ hơn chốt. Nó tương ứng với `self.i + 1` trong vòng quét của bản Python khi đoạn bắt đầu ở 0.

1. **Dự đoán.** Dừng trước lần đổi chỗ cuối. Người học chọn vị trí mà chốt sắp tới.
2. **Quan sát.** Chạy tiếp, đánh dấu số 3 và dòng đặt chốt. Giải thích điều kiện vừa kiểm tra bằng chính hai giá trị đang thấy.
3. **Truy ngược.** Trở lại lần kết thúc vòng lặp. Chỉ số 3 chưa được xét. Dòng phát hiện sai và dòng đặt cận sai là hai vị trí khác nhau.
4. **Sửa và thử lại.** Đổi đúng một cận, giữ nguyên đầu vào, nhảy về cùng mốc sau khi đặt chốt. Thử tiếp `[3, 4]` và `[4, 3]`. Chỉ một trong hai làm lộ lỗi.

Ở phiên bản đầu, tác giả bài học gắn sẵn mốc giải thích cho biến thể lỗi. Bộ kiểm tra tự tìm phần tử vi phạm. Với mã bất kỳ, chỉ kết luận điều quan sát được. Một khác biệt giữa hai lần chạy chưa đủ để xác định nguyên nhân.

## 2. Dữ liệu từ chính repo

Đã khởi tạo cửa sổ bằng PyQt5 5.15.13 và Qt 5.15.19 ở chế độ `offscreen`. Đã gọi các nút nhập, bắt đầu, đặt lại và chủ động gọi `sort_step()` để kiểm tra trạng thái. Các phép kiểm tra này không đo tốc độ vẽ trên màn hình thật.

| Quan sát tái hiện được | Nơi phát sinh | Yêu cầu cho bản mới |
|---|---|---|
| Nhập `3 1 2` hoặc yêu cầu 4 số ngẫu nhiên, Quick Sort vẫn nhận 50 số mới | [Trang nhập](../legacy/pyqt/src/visualizer_page.py#L76-L100) gọi [reset của Quick Sort](../legacy/pyqt/src/algorithms/quick_sort_canvas.py#L17-L22) | Tách tạo dữ liệu khỏi bắt đầu và tua lại. Giữ một bản đầu vào gốc. |
| Bubble Sort chạy xong rồi Reset vẫn có `[1, 2, 3]` | [reset của Bubble Sort](../legacy/pyqt/src/algorithms/bubble_sort_canvas.py#L17-L22) | Tua về bước 0 khôi phục thứ tự ban đầu. |
| Cả hai hiển thị 70 ms. Bấm Start khiến bộ hẹn giờ chuyển thành 30 hoặc 50 ms | [Trang điều khiển](../legacy/pyqt/src/visualizer_page.py#L120-L141), [Bubble](../legacy/pyqt/src/algorithms/bubble_sort_canvas.py#L24-L25), [Quick](../legacy/pyqt/src/algorithms/quick_sort_canvas.py#L24-L25) | Một bộ phát duy nhất quản lý tốc độ, tạm dừng và chạy lại. |
| Gợi ý cho phép dấu phẩy nhưng `3, 1, 2` bị từ chối | [Gợi ý](../legacy/pyqt/src/visualizer_page.py#L21), [parser](../legacy/pyqt/src/visualizer_page.py#L88-L100) | Một bộ đọc dùng chung, kiểm thử cả dấu phẩy và khoảng trắng. |
| Sau lần đổi chốt, `self.pivot` vẫn chỉ vị trí cũ cho đến khi được gán lại | [Cập nhật và vẽ](../legacy/pyqt/src/algorithms/quick_sort_canvas.py#L39-L74) | Theo dõi định danh của phần tử chốt, cập nhật vị trí trong cùng thao tác đổi chỗ. |

**Kết quả thuật toán.** Khi cấp thẳng đầu vào cho từng canvas và khởi tạo lại stack của Quick Sort, cả hai khớp `sorted()` trên toàn bộ 3.279 mảng độ dài 1–7 từ tập `{-1, 0, 1}`. Đây là kiểm thử có giới hạn. Nó không bao phủ mọi số nguyên hay xác nhận mọi hình vẽ. Với 50 số giảm dần, Bubble dùng 2.402 lần gọi `sort_step()`, Quick dùng 1.374. Có cả nhịp kiểm tra và kết thúc. Người học cần nhảy thẳng tới một thao tác quan trọng.

**Một thử nghiệm riêng cho thiết kế bài học.** Mô phỏng hai cận vòng lặp ở mục 1 bằng Python trên 3.276 mảng độ dài 2–7 cùng tập giá trị. Bản chuẩn đạt điều kiện phân hoạch ở cả 3.276 ca. Bản cố ý sai bị phát hiện 1.092 lần và vẫn qua 2.184 lần. Lý do là lỗi chỉ lộ khi phần tử ngay trước chốt nhỏ hơn chốt. Tỉ lệ này phụ thuộc bộ dữ liệu. Đây là lý do nên cho học viên tìm một ví dụ làm lộ lỗi.

## 3. Những gì đã có trên thị trường

| Tham chiếu | Điều đáng học | Hệ quả cho Algoobser |
|---|---|---|
| [VisuAlgo](https://visualgo.net/en/sorting) và [thuattoan.dev](https://thuattoan.dev/) | Điều khiển từng bước, dữ liệu mẫu, mã đồng bộ. Đã có sản phẩm tiếng Việt kèm bài luyện. | Giữ trải nghiệm xem thuật toán đơn giản. Dồn công sức vào bài tập giải thích và sửa lỗi. |
| [Python Tutor](https://pythontutor.com/visualize.html) và [AlgoLens](https://marketplace.visualstudio.com/items?itemName=algolens.algolensorg) | Quan sát mã người học chạy, biến và cấu trúc dữ liệu. AlgoLens giới thiệu tích hợp VS Code. | Thiết kế bản ghi đủ để sau này nhận dữ liệu thực thi từ bên ngoài. |
| [TraceDiff](https://andrewhead.info/assets/pdf/synthesis-and-debugging.pdf) và [CP Lang](https://cp-lang.org/learn/read/stress-and-trace/) | Đối chiếu hai lần chạy, tìm và thu nhỏ đầu vào làm lộ lỗi. | Thử với hai biến thể có cùng mục tiêu. Cho thấy điều kiện bị phá vỡ ở mốc nào. |
| [Aquascope](https://cel.cs.brown.edu/aquascope/) và [RustViz](https://rustviz.github.io/) | Hai ví dụ chuyên sâu về trạng thái thực thi hoặc quyền sở hữu trong Rust. | Nếu sau này dạy ownership, tách riêng thông tin biên dịch và thông tin lúc chạy. |

Khảo sát trên dựa vào tài liệu công khai của từng dự án. Chưa có bằng chứng người học sẽ chọn Algoobser. [Tổng hợp 24 nghiên cứu của Hundhausen và cộng sự](https://www.sciencedirect.com/science/article/pii/S1045926X02902375) nhấn mạnh cách người học sử dụng công cụ. [Thử nghiệm với 421 sinh viên của Hassan và Zilles](https://doi.org/10.1145/3649409.3691095) ghi nhận kết quả nhìn chung tương đương giữa trình trực quan và trình gỡ lỗi, với tín hiệu tích cực khi mã phức tạp hơn. Trong [nghiên cứu TraceDiff](https://andrewhead.info/assets/pdf/synthesis-and-debugging.pdf), 17 người tham gia ưa thích công cụ nhưng các khác biệt định lượng chưa đạt ý nghĩa thống kê. Vì vậy, hãy đo khả năng tự giải thích và sửa một trường hợp mới.

## 4. Rust nên đảm nhiệm phần nào?

**Chọn web tĩnh trước** để người học mở một liên kết và tái hiện cùng bài. Chọn Rust cho phần cần kiểm tra chặt, dùng được trong trình duyệt và trên máy cá nhân. Chưa có dữ liệu cho thấy CPU là nút thắt của bản PyQt5.

| Phương án | Lợi ích | Chi phí và lúc nên chọn |
|---|---|---|
| **Rust → Wasm + TypeScript, [Svelte](https://svelte.dev/docs/svelte/overview) và [Vite](https://vite.dev/guide/features.html)** | Dùng lại lõi cho CLI, kiểm thử native và web. UI truy cập trực tiếp DOM, SVG, bàn phím và hệ sinh thái editor. | Hai bộ công cụ build và một giao diện trao đổi dữ liệu cần kiểm thử. Chọn nếu muốn phát triển sản phẩm lẫn kỹ năng Rust. |
| Rust toàn bộ với [Leptos CSR](https://book.leptos.dev/deployment/csr.html) | Cùng ngôn ngữ cho giao diện và lõi, vẫn có thể phát hành web tĩnh. | Chọn nếu học Rust toàn diện là ưu tiên cao nhất. Thử tích hợp editor JavaScript và đo tải đầu trang trước. |
| TypeScript thuần | Thử bài học với chi phí thiết lập thấp nhất. | Hợp lý khi chưa chắc người học cần sản phẩm. Có thể dựng UI từ một bản ghi mẫu trước khi nối Wasm. |
| Desktop với [Tauri 2](https://v2.tauri.app/concept/process-model/) | Dùng lại UI web, thêm chức năng hệ điều hành. | Chỉ thêm khi quy trình mở dự án cục bộ hoặc tích hợp debugger tạo ra nhu cầu rõ ràng. |

**Cấu trúc tối thiểu dự kiến**

```text
crates/engine/   Rust thuần, thuật toán, sự kiện, kiểm tra, dựng lại trạng thái
crates/web/      wasm-bindgen, chuyển đổi dữ liệu giữa Rust và JavaScript
apps/web/        Svelte + TypeScript, điều khiển, hình vẽ, mã nguồn và bài học
fixtures/        đầu vào, kết quả và bản ghi ngắn dùng chung cho kiểm thử
```

Dùng Rust stable, [edition 2024](https://doc.rust-lang.org/edition-guide/rust-2024/index.html), khóa toolchain đã chạy qua CI và lưu lockfile. Đích [`wasm32-unknown-unknown`](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html) có giới hạn về tệp và luồng. Giữ I/O ngoài lõi. Dùng [wasm-bindgen](https://wasm-bindgen.github.io/wasm-bindgen/reference/deployment.html) và [serde-wasm-bindgen](https://wasm-bindgen.github.io/wasm-bindgen/reference/arbitrary-data-with-serde.html) để chuyển dữ liệu có cấu trúc. Bắt đầu bằng DOM cho mảng và mã, SVG khi cần vẽ cạnh. Đo trước khi thêm WebGPU, luồng nền hay bộ nhớ đệm phức tạp.

## 5. Một bản ghi, nhiều cách quan sát

Một **trace** là bản ghi có thứ tự các thao tác của một lần chạy. Mượn ý tưởng tách nơi ghi dữ liệu và nơi xem từ [Rerun](https://docs.rerun.io/dev/concepts/how-does-rerun-work/). Dữ liệu đầu vào và bản ghi là nguồn sự thật cho từng bước.

```text
input + lessonVersion + variant
          ↓
thuật toán Rust → trace → kiểm tra tại các mốc
                    ↓
               seek(k) → mảng, biến, dòng nguồn, kết quả kiểm tra
```

- **Định danh.** Mỗi phần tử có giá trị và ID gốc. Mỗi sự kiện có thứ tự, loại thao tác, vị trí mã và thay đổi dữ liệu. Dùng `Compare`, `Swap`, `AdvanceBoundary`, `ScanEnded`, `PlacePivot` trước. `PlacePivot` tự đổi chỗ và cập nhật chốt đúng một lần.
- **Quy ước thời điểm.** Bước 0 là đầu vào. Bước k là trạng thái sau k sự kiện. So sánh ghi hai toán hạng và kết quả, giữ nguyên mảng. Đổi chỗ thể hiện mảng sau thao tác. Khi hỏi dự đoán, dừng ngay trước sự kiện cần đoán.
- **Ánh xạ mã.** Nhúng chính file Rust của bài bằng [`include_str!`](https://doc.rust-lang.org/std/macro.include_str.html). Đánh dấu câu lệnh bằng ID bền như `partition.scan`. Khi build, tạo bảng ID → khoảng dòng, kiểm tra ID thiếu và trùng. Nếu ẩn dòng ghi sự kiện, ánh xạ lại sang bản hiển thị. Ghi rõ đây là từng thao tác đã chọn trong bài mẫu.
- **Phát lại.** Rust giữ bản ghi, UI chỉ điều khiển con trỏ và yêu cầu `seek(k)`. Ban đầu dựng lại từ đầu. Khi phép đo cho thấy cần tối ưu, lưu trạng thái trung gian định kỳ hoặc trả về cả lô bước. Đổi tốc độ không chạy lại thuật toán. Đổi đầu vào tạo lượt mới.
- **Đối chiếu.** Ghép hai biến thể tại cùng mốc, chẳng hạn lần đặt chốt thứ nhất trên cùng đoạn. Nếu đường đi tách hẳn, hiển thị riêng. Với hai thuật toán khác nhau, so sánh kết quả, tính ổn định và số phép toán được định nghĩa giống nhau.
- **Chia sẻ.** Với bài dựng sẵn, lưu phiên bản bài, mảng cụ thể, biến thể và mốc vào phần sau dấu `#` của URL. Khi thiếu phiên bản, báo không thể tái hiện. Chỉ chia sẻ dữ liệu mẫu hoặc dữ liệu người học chủ động chọn. Không tự chạy mã từ link.

Bài thứ hai tận dụng chính hai thuật toán hiện có. Trên `[2ₐ, 1, 2ᵦ]`, cả hai chỉ so giá trị. Đã kiểm tra Bubble cho `[1, 2ₐ, 2ᵦ]`, Quick cho `[1, 2ᵦ, 2ₐ]`. Tua đến lúc đặt chốt để giải thích tại sao cả hai sắp xếp đúng, trong khi Quick ở ví dụ này đảo thứ tự hai khóa bằng nhau.

## 6. Từ mã mẫu đến mã tự viết

1. **Mã mẫu có thể thay một lựa chọn.** Biên dịch trước các biến thể. Người học đổi cận, toán tử hoặc cách chọn chốt. Hiển thị rõ phạm vi chỉnh sửa. Không cần máy chủ thực thi.
2. **Mã cá nhân chạy cục bộ.** Cho nhập tệp trace có phiên bản từ CLI. Thử thư viện Rust nhỏ cho phép gắn sự kiện vào đoạn code tin cậy. Với Python, thử [`sys.settrace`](https://docs.python.org/3/library/sys.html#sys.settrace) cho một file, giới hạn kiểu dữ liệu và độ sâu. Sự kiện `line` xảy ra trước khi thực thi dòng. Phân biệt bản ghi dòng lệnh với thao tác do tác giả gắn nhãn, tránh suy đoán `Swap` hay `Pivot` chỉ từ hai ảnh trạng thái.
3. **Gỡ lỗi bên trong dự án.** Nếu người dùng cần xem biến và call stack trong IDE, thử một adapter [Debug Adapter Protocol](https://microsoft.github.io/debug-adapter-protocol/overview). Vẫn cần ghi lại trạng thái để tua ngược khi debugger không hỗ trợ.

Chạy mã lạ là một quyết định vận hành riêng. [Web Worker](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Using_web_workers) giữ UI phản hồi nhưng vẫn có thể truy cập mạng và lưu trữ. [Cargo có thể thực thi mã ở bước build](https://blog.rust-lang.org/2022/09/14/cargo-cves/) qua build script và procedural macro. [Rust Playground](https://github.com/rust-lang/rust-playground#resource-limits) giới hạn mạng, thời gian và bộ nhớ cho môi trường biên dịch và chạy. Hoãn dịch vụ công cộng đến khi có thể cách ly cả hai giai đoạn, dừng tác vụ quá hạn và kiểm soát chi phí.

Nếu thêm AI, giới hạn vào gợi ý dựa trên mốc và giá trị có thật trong trace. Bộ kiểm tra quyết định đạt hay sai. Thử lời giải thích viết tay trước để có cơ sở đánh giá chất lượng và chi phí.

## 7. Thứ tự refactor và tiêu chí dừng

Giữ ứng dụng Python làm đối chiếu trong lúc xây bản web cạnh bên. Mỗi mốc nên gộp được độc lập. Thứ tự này ưu tiên kiểm chứng rủi ro, chưa phải cam kết thời gian.

| Mốc | Phạm vi | Điều kiện hoàn thành |
|---|---|---|
| 0 · Ghi nhận hành vi | Lưu ca kiểm thử đầu vào, tách hành vi mong muốn khỏi lỗi đã biết. Xử lý [quy tắc bỏ qua `tests/`](https://github.com/NamSyntax/Algoobser/blob/72c73e6/.gitignore#L53) trước khi thêm integration test của Cargo. | Git theo dõi được test. Chốt ví dụ đúng, sai và lỗi bị che khuất. |
| 1 · Lõi Rust | Một lần phân hoạch, hai biến thể, ánh xạ dòng, kiểm tra điều kiện sau phân hoạch và phát lại. | Mọi bước có thể dựng lại. Bản chuẩn qua bộ 3.276 ca. Bản lỗi lộ ở `[3, 4]`, qua ở `[4, 3]`. Cùng đầu vào cho cùng trace trên native và Wasm. |
| 2 · Một bài web | Mã, mảng, chốt, biến, dự đoán, tua, đổi cận, chia sẻ đúng bước. | Reset khôi phục dữ liệu. Mở link ở tab mới thấy cùng mốc. Dùng được bằng bàn phím, có nhãn ngoài màu và hỗ trợ giảm chuyển động. |
| 3 · Kiểm tra với người học | Mời 5 người đã biết vòng lặp, cho mỗi người thử một bài và giải một ca mới không gợi ý. | Ngưỡng thử nghiệm đề xuất là 4/5 người tự giải thích được phần tử bị bỏ sót và sửa đúng. Nếu hụt, quan sát chỗ vướng và sửa bài. Mẫu nhỏ chỉ giúp ra quyết định thiết kế. |
| 4 · Kiểm tra khả năng mở rộng | Hoàn thiện Quick Sort và Bubble Sort. Thêm tìm kiếm nhị phân với lỗi khoảng tìm kiếm không thu hẹp. | Tái dùng cùng bộ phát. Khi có nhu cầu nguồn ngoài, ưu tiên nhập trace từ CLI trước khi thêm nhiều bài. |

Ban đầu giới hạn bài tương tác ở 2–32 phần tử, có giới hạn số bước và kích thước bản ghi. Với mảng rỗng hoặc một phần tử, lớp sort trả kết quả ngay và không gọi phân hoạch. Dùng [Proptest](https://proptest-rs.github.io/proptest/intro.html) để kiểm tra tính chất và thu nhỏ ca lỗi. Đo thời gian tải, thời gian sinh trace, độ trễ tua và dung lượng bản ghi trên một máy tham chiếu trước khi đặt mục tiêu tối ưu.

**Việc đầu tiên đáng làm** là một test Rust thể hiện `[3, 4]` trở thành `[4, 3]` khi thiếu lần xét cuối, sau đó kiểm tra tua ngược và định vị đúng câu lệnh. Khi cùng dữ liệu đó giải thích được lỗi trên web, dự án đã có hạt nhân để phát triển tiếp.

<details>
<summary>Phụ lục · Chạy lại phép thử trên commit 72c73e6</summary>

Chạy trong thư mục `legacy/pyqt` bằng Bash với môi trường đã cài `requirements.txt`. Phần đầu gọi trực tiếp code dự án, bỏ qua trang nhập. Phần sau là mô hình độc lập của bài tập, chỉ thực hiện một lần phân hoạch. Kết quả mong đợi lần lượt là 3.279 ca đúng cho mỗi canvas, 3.276 ca phân hoạch và 1.092 ca phát hiện cận sai.

```bash
QT_QPA_PLATFORM=offscreen python3 -B - <<'PY'
from itertools import product
from PyQt5.QtWidgets import QApplication
from src.algorithms.bubble_sort_canvas import BubbleSortCanvas
from src.algorithms.quick_sort_canvas import QuickSortCanvas

app = QApplication([])
cases = [xs for n in range(1, 8) for xs in product((-1, 0, 1), repeat=n)]

def run(canvas, xs):
    canvas.reset()
    canvas.array = list(xs)
    if isinstance(canvas, QuickSortCanvas):
        canvas.stack = [(0, len(xs) - 1)]
    canvas.start()
    for step in range(1, 5001):
        canvas.sort_step()
        if not canvas.timer.isActive():
            assert canvas.array == sorted(xs), xs
            return step
    raise AssertionError(xs)

for canvas in (BubbleSortCanvas(), QuickSortCanvas()):
    for xs in cases:
        run(canvas, xs)
    print(type(canvas).__name__, len(cases), run(canvas, range(50, 0, -1)))

def passes(xs, skip):
    a = list(xs)
    p = len(a) - 1
    i = 0
    for j in range(p - skip):
        if a[j] < a[p]:
            a[i], a[j] = a[j], a[i]
            i += 1
    a[i], a[p] = a[p], a[i]
    return (a[i] == xs[-1] and sorted(a) == sorted(xs)
            and all(v < a[i] for v in a[:i])
            and all(v >= a[i] for v in a[i + 1:]))

parts = [xs for xs in cases if len(xs) >= 2]
assert all(passes(xs, 0) for xs in parts)
failed = [xs for xs in parts if not passes(xs, 1)]
assert failed == [xs for xs in parts if xs[-2] < xs[-1]]
print(len(parts), len(failed))
PY
```

</details>
