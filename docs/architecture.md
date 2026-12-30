# Kiến trúc Algoobser

## Đường đi của một lần chạy

```text
Request → kiểm tra giới hạn → thuật toán Rust → Recorder → Recording
                                                              ↓
mảng / bảng / đồ thị ← frame hiện tại ← Player ← Web Worker + Wasm
                            ↓
                     dòng mã và biến
```

| Thành phần | Trách nhiệm |
| --- | --- |
| [algo-engine](../crates/engine/src/lib.rs) | Đăng ký bài, xác thực yêu cầu, tạo bản ghi và kiểm tra kết thúc. Không truy cập DOM, tệp hoặc đồng hồ. |
| [source.rs](../crates/engine/src/source.rs) | Ghép mốc trong thuật toán vào dòng hiển thị sau khi ẩn phần ghi dữ liệu. |
| [algo-web](../crates/web/src/lib.rs) | Hai hàm Wasm `lessons()` và `run(json)`. Giới hạn chuỗi yêu cầu ở 2.048 byte. |
| [wasm.mjs](../scripts/wasm.mjs) | Biên dịch, sinh binding và trích danh mục từ chính bản Wasm vừa dựng. |
| [Library](../apps/web/src/Library.svelte) | Tìm kiếm, lọc và hiển thị danh mục. Dấu trang, lịch sử và giao diện lưu cục bộ. |
| [Worker](../apps/web/src/runner.worker.ts) | Khởi tạo Wasm khi mở bài. Sinh và giải mã bản ghi ngoài luồng giao diện, trả kết quả theo lô. |
| [Player](../apps/web/src/player.svelte.ts) | Quản lý vị trí, tốc độ và yêu cầu đang chạy. Số thứ tự yêu cầu giúp loại kết quả cũ. |
| [Studio](../apps/web/src/Studio.svelte) | Ghép hình, mã, chú thích, câu hỏi và các điều khiển. |

### Trạng thái và tính đúng

`Request` chứa mã bài, mảng số nguyên, đích và cờ biến thể lỗi. Một yêu cầu hợp lệ tạo ra `Recording { code, frames }`. Bước 0 là trạng thái ban đầu. Mỗi bước tiếp theo chứa giá trị sau thao tác được mô tả. So sánh giữ nguyên mảng. Đổi chỗ hiển thị thứ tự mới.

`Frame.site` xác định câu lệnh trong bài. `Frame.line` là dòng hiển thị tính từ 1. Nhiều bước có thể cùng trỏ vào một dòng. Khi chọn dòng, trình xem dùng danh sách lần thực thi để nhảy tới lần kế tiếp rồi vòng về đầu. Dòng không có mốc vẫn được đọc bình thường.

- Mảng lưu thêm ID của từng phần tử ở `extra.ids`. Điều này giúp phân biệt hai số bằng nhau và giữ đúng danh tính khi chuyển động.
- Đồ thị dùng ID cạnh ổn định kể cả khi một cạnh bị tắt. Bản ghi có thể chứa hàng đợi, cạnh đang xét và chi phí.
- Bảng lưu thứ tự theo hàng. Trong dữ liệu bảng, `i32::MIN` dành cho ô chưa tính và `i32::MAX` biểu diễn vô cực. Miền giá trị của bài phải loại hai giá trị đó khỏi kết quả hữu hạn.
- Quick Sort đối chiếu ở cùng lần phân hoạch. Binary Search kiểm tra khoảng có thu hẹp hay không. Việc truy về nguyên nhân dựa trên vị trí đã biết của hai lỗi mẫu.

Trình duyệt chỉ thực thi các thuật toán đã biên dịch. Link v1 gồm mã bài và các tham số `a`, `t`, `b`, `s` cho đầu vào, đích, biến thể và bước. Nếu đổi thứ tự bước hoặc ngữ nghĩa của bài, tăng phiên bản trong [run.ts](../apps/web/src/run.ts) và xử lý liên kết cũ rõ ràng. Dữ liệu chia sẻ có thể được người nhận đọc trực tiếp từ URL.

### Chi phí

Trong một bài có F bước và trung bình S dữ liệu mỗi bước, bản ghi chiếm O(F × S). Chọn frame theo chỉ số tốn O(1), cập nhật hình còn tùy số phần tử. Chi phí lưu và vẽ bản ghi tách biệt với độ phức tạp của thuật toán hiển thị trong bài.

Bộ ghi từ chối bản ghi vượt 5.000 bước. Từng bài phải giới hạn đầu vào và tự bảo đảm tiến triển vì giới hạn bộ ghi không tự dừng một vòng lặp. Player dừng worker khi quá 20 giây. Test Wasm áp ngân sách 2 MiB cho từng ví dụ thử tải đã chọn. Nếu tăng kích thước đầu vào, đo lại thời gian sinh, chi phí chuyển qua worker và bộ nhớ trước khi chuyển sang checkpoint hoặc lưu thay đổi.

## Thêm bài

1. Chọn một nhóm trong [arrays](../crates/engine/src/arrays), [graphs](../crates/engine/src/graphs) hoặc [dynamic](../crates/engine/src/dynamic). Thêm file Rust, mục `Lesson` và nhánh gọi trong `run` của nhóm. Dùng ID bền và giới hạn đủ nhỏ.
2. Dùng `include_str!` để lấy file chứa thuật toán. Đánh dấu trích đoạn bằng `// @code` và `// @end`. Ẩn lệnh ghi bước giữa `// @hide` và `// @show`. Đặt mốc duy nhất sau câu lệnh cần quan sát, ví dụ `a.swap(i, j); // @exchange`. Khi rustfmt đẩy mốc xuống dòng, nó thuộc dòng hiển thị trước đó.
3. Ghi `start`, các thao tác chính và `finish` hoặc `error`. Kiểm tra riêng trường hợp biên và dữ liệu trùng. Mỗi frame phải cho phép dựng lại giao diện mà không cần xem bước trước.
4. Thêm thứ tự đề xuất và từ khóa trong [catalog.ts](../apps/web/src/catalog.ts). Cập nhật số lượng bài, hình minh họa và dữ liệu thử tải nếu cần. Không sửa trực tiếp thư mục `apps/web/src/wasm` do script sinh lại.
5. Chạy `pnpm verify`. So sánh đầu ra Rust native và Wasm với [bài kiểm thử tích hợp](../tests/engine.test.mjs). Kiểm tra trình xem với bàn phím và màn hình nhỏ.
