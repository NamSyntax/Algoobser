# Kế hoạch triển khai Algoobser

Mục tiêu của bản web đầu tiên là giúp người học mở một thuật toán, thay dữ liệu và theo dõi thay đổi trên hình vẽ cùng dòng Rust tương ứng. Thực thi cục bộ trong trình duyệt. Giữ bản PyQt ở `legacy/pyqt` để đối chiếu.

| Mốc | Phạm vi | Tiêu chí kiểm tra |
| --- | --- | --- |
| 1 | Tách ứng dụng cũ, xác định hợp đồng giữa các module | Có kế hoạch và cách chạy đối chiếu. Git theo dõi thư mục test. |
| 2 | Lõi Rust, bộ ghi trạng thái, ánh xạ mã nguồn | Mỗi bước có dòng hợp lệ, giới hạn thao tác, không phụ thuộc DOM hoặc thời gian. |
| 3 | 10 thuật toán sắp xếp và 5 tìm kiếm | So với kết quả chuẩn, có số âm, trùng, đã sắp xếp và không tìm thấy. |
| 4 | 8 thuật toán đồ thị | Kiểm tra cạnh, đường đi, chi phí và đồ thị rời rạc theo từng bài. |
| 5 | 7 bài quy hoạch động | Đối chiếu kết quả, các bảng và trường hợp biên. |
| 6 | Cầu nối WebAssembly và bản dựng phát hành | Biên dịch được cùng lõi cho native và web, thử tải module thật, kiểm tra giới hạn dữ liệu. |
| 7 | Trang chủ, tìm kiếm, lọc và mở nhanh bài học | 30 bài đều có ví dụ, liên kết trực tiếp và điều hướng bằng bàn phím. |
| 8 | Phòng thực hành | Phát, dừng, tua, đổi tốc độ, thay dữ liệu, mã đồng bộ, chia sẻ, thử lỗi và sửa. Giao diện sáng, tối, màn hình nhỏ. |
| 9 | Kiểm thử trình duyệt và hiệu năng | Duyệt hết danh mục trên bản dựng tĩnh, đo kích thước và thử phát lại. |
| 10 | Pipeline và tài liệu vận hành | Lint, test, build, lưu bản tĩnh và hướng dẫn phát hành. |

## Nguyên tắc thiết kế

- Rust là nơi tính toán thuật toán. Giao diện chỉ đọc kết quả và điều khiển con trỏ phát lại.
- Mỗi bài định nghĩa dữ liệu mẫu, giới hạn, hướng dẫn, tính chất cần kiểm tra và mã nguồn. Mã hiển thị phải gắn với các thao tác thực sự chạy.
- Với dữ liệu nhỏ có giới hạn, lưu trạng thái theo bước để tua trực tiếp. Đo chi phí trước khi chuyển sang lưu chênh lệch và checkpoint.
- Không nhận mã tùy ý từ đường dẫn. Chia sẻ các tham số đã kiểm tra và chỉ số bước. Khi đổi định dạng cần tăng phiên bản.
- Theo dõi lỗi Quick Sort và Binary Search bằng biến thể có sẵn. Thử với một đầu vào làm lộ lỗi và một đầu vào khác vẫn đi qua.
- Sau bản đầu, thử với năm người học. Ghi nhận họ có tự giải thích và sửa được lỗi trên dữ liệu mới không. Ưu tiên cải thiện phần khó hiểu trước khi mở rộng sang CLI, nhập trace hoặc tích hợp IDE.
