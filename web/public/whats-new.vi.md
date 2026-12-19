# 0.5.2

Giao diện dịu hơn cho các văn bản của thẻ, và các bản sửa lỗi.

- Các văn bản của thẻ nằm trên nền mềm, không có viền hay đường kẻ giữa chúng, trong Trưng bày, Chi tiết, trang nhân vật bên cạnh một cuộc trò chuyện và bản dịch. Văn bản bạn viết có một vòng viền duy nhất.
- Trong Downtempo, Outrun và Retrowave, một trường bạn viết vào không còn hiện hai khung.
- Retrowave dùng phông chữ thường của ứng dụng ở mọi nơi, và các cây cọ của nó không còn bị cắt.
- Bên cạnh một cuộc trò chuyện, trang nhân vật không còn hiện "Bắt đầu trò chuyện bằng tin nhắn này"; trang riêng của nhân vật vẫn giữ nút đó.
- Trưng bày hiện số token của thẻ và ngày chỉnh sửa, mỗi thứ trên một dòng riêng.
- Trong Chi tiết, bảng Trường và nút của nó vẫn còn khi một bản dịch đang hiện.
- Một từ dài trong tiêu đề hoặc danh sách không còn tràn ra khỏi văn bản.

# 0.5.1

Sửa các lỗi tìm thấy sau 0.5.0.

- "Giao diện ứng dụng" và "Màu tin nhắn trò chuyện" trong menu Hiển thị nằm gọn trong cửa sổ hẹp.
- Khi lùi lại hoặc tiến tới một thẻ, lorebook hay chat mà tab khác đang hiện, Cardwave chuyển sang tab đó.
- Menu chuột phải đóng lại khi bạn lùi lại, tiến tới hoặc đổi tab.
- Khi xóa chat đang mở từ thanh bên, hoặc một lorebook trong trình chỉnh sửa của nó, thông báo "Đã chuyển vào Thùng rác" và nút Hoàn tác vẫn còn.
- Prompt được sửa, thêm hoặc xóa ở cửa sổ khác hiện ra ngay; một mục prompt bị xóa rồi lấy lại bằng Hoàn tác vẫn giữ các phiên bản cũ.
- Sau khi cửa sổ khác thêm hoặc bỏ một phần của thẻ, "Dịch từ [ngôn ngữ]" và các công cụ cho cả thẻ làm việc trên đúng đoạn văn bản.
- Tải mô hình bị ngắt ngay ở cuối không còn tải lại từ đầu.
- Khi gỡ bỏ một giọng, việc đọc to không còn có thể bắt đầu giữa chừng; nếu một tệp không gỡ được, Cardwave sẽ báo, và nhấn Gỡ bỏ lần nữa sẽ hoàn tất.
- Danh sách tên dùng dấu phân cách của ngôn ngữ bạn.

# 0.5.0

Preset của SillyTavern có thể được nhập thành prompt, thẻ của nhân vật bằng ngôn ngữ khác có thể được dịch khi mở chat, và nhân vật tạo cùng nhau theo bộ quy tắc viết dài hơn.

- Thư viện › Prompt liệt kê các prompt. "Nhập preset SillyTavern" trong Tạo đọc các tệp preset, nhiều tệp cùng lúc. Các mục của một prompt có thể bật hoặc tắt, di chuyển, sửa, thêm và xóa. "Default" không thể thay đổi; hãy nhân bản để tạo prompt của riêng bạn.
- Một thẻ có thể có prompt riêng, và một chat có thể chọn một prompt trong bảng bên. Thẻ nào không có prompt riêng sẽ dùng Default.
- Khi thẻ của nhân vật bằng ngôn ngữ khác với Cardwave, chat hiện "Nhân vật này bằng [ngôn ngữ]. Dịch thẻ?" cùng "Dịch" và "Để sau".
- "Cùng nhau tạo nhân vật" viết theo bộ quy tắc viết dài hơn và kiểm tra từng lời chào xem nó bắt bạn làm, thấy, cảm thấy hay nói gì. Thẻ trò chơi ngắn không còn bị gửi đi sửa vì độ dài.
- Cài đặt › Giọng nói đọc bằng các mô hình Pocket TTS mới hơn của Kyutai cho tiếng Anh, Pháp, Đức, Ý, Bồ Đào Nha và Tây Ban Nha. Khi tạo giọng từ bản ghi âm, có lời nhắc chỉ dùng giọng được phép sao chép.
- Cài đặt › Công cụ có "Số tên mỗi câu trả lời" và "Gửi thẻ của tên cho AI" cho công cụ đặt tên.
- Khi một bản cập nhật không mở được dữ liệu của bạn, Cardwave cho biết cần cài phiên bản nào trước. "Vẫn cập nhật" để dữ liệu của bạn nguyên vẹn trên máy.
- Tài khoản › Chia sẻ cho biết khi thiết bị khác truy cập Cardwave mà không mã hóa.
- Đã sửa nhiều lỗi nhỏ.

# 0.4.2

Mục lorebook có thể được giữ bí mật với một số nhân vật, và mô hình biên tập có thể làm gọn câu trả lời của nhân vật trước khi hiện ra.

- "Cài đặt khác" của một mục lorebook có "Ai biết": chỉ những nhân vật bạn nêu tên ở đó mới biết mục này. Để trống thì ai cũng biết.
- "Câu chữ gọn hơn" trong Cài đặt › Nâng cao khiến mô hình biên tập cắt phần lỏng lẻo trong câu trả lời của nhân vật khi nhập vai trước khi hiện ra.
- "Top K" và "Min P" trong Cài đặt › Nâng cao, cho các mô hình trên Máy tính này.
- Cửa sổ của bạn đồng hành hiện Dừng thay cho Gửi trong lúc câu trả lời đang được viết.
- "Đã dùng ở câu trả lời này" hiện các mục lorebook, ký ức và công cụ theo nhóm; nhóm dài hiện ba mục đầu, và "Hiện tất cả" mở phần còn lại.
- Khi Windows vẫn chặn các thiết bị khác, Tài khoản › Chia sẻ cho biết nơi cho phép Cardwave trong Tường lửa Windows.
- Trên Linux, thư mục mà lệnh của một tác vụ lập trình đã ghi vào vẫn đóng với lệnh của các dự án khác sau khi bộ nhớ đệm được xóa.
- Đã sửa nhiều lỗi nhỏ.

# 0.4.1

Câu trả lời bắt đầu sớm hơn và kết thúc đúng như cần, và lệnh trong tác vụ lập trình được cách ly chặt hơn.

- Câu trả lời không còn phải chờ tải danh sách mô hình, điều từng có thể làm chậm câu trả lời đầu tiên trong ngày.
- Câu trả lời bị cắt ở giới hạn độ dài không còn mất phần cuối lời thoại hay câu trọn vẹn cuối cùng. Nếu viết tiếp mà không có gì thêm, câu trả lời giữ nguyên.
- Trong Cài đặt, Tìm kiếm cho biết còn bao nhiêu mục phải đọc cho đến khi đọc hết, và chỉ khi đó mới báo sẵn sàng.
- "Trích dẫn" lấy đoạn chữ bạn đã chọn, và trích dẫn đang chờ sẽ mất cùng cuộc trò chuyện của nó.
- Trong tác vụ lập trình, bước có câu trả lời bị cắt, không đọc được hoặc bị từ chối không còn được tính là xong.
- Những gì lệnh của một tác vụ lập trình ghi ra không còn mở thư mục nào cho lệnh của dự án khác.
- Trên Linux, dừng một lệnh của tác vụ lập trình sẽ kết thúc mọi thứ nó đã khởi chạy, và chương trình của các gói npm có scope chạy được.
- Trang web được đọc với các ô bảng tách rời, thụt lề của mã và đúng tiêu đề.
- Khi nhà cung cấp từ chối tắt suy nghĩ, mức bạn đã chọn vẫn được giữ.
- Trên Linux, Cardwave cho bạn biết khi không truy cập được kho mật khẩu của máy tính.
- Đã sửa nhiều lỗi nhỏ.

# 0.4.0

Câu trả lời được đọc to bằng hai giọng, máy tính báo cho bạn khi câu trả lời đã xong, và tìm kiếm tìm được từ trong các cuộc trò chuyện của bạn.

- Đọc to giờ dùng hai giọng: lời thoại của nhân vật bằng giọng của chính nhân vật, phần còn lại bằng giọng mặc định. Nhân vật chưa có giọng sẽ tự được một giọng phù hợp; chọn giọng khác ở trang Giọng nói, trong "Giọng nói của nhân vật".
- Khi bạn đang ở chương trình khác, máy tính báo cho bạn khi câu trả lời đã xong hoặc thất bại, hoặc khi một công cụ đang chờ bạn cho phép. "Thông báo" trong Cài đặt tắt việc này.
- Danh sách trò chuyện hiện ba chấm xám ở cuộc trò chuyện đang được viết câu trả lời, và một chấm xanh dương cho đến khi bạn mở câu trả lời mới.
- Tìm kiếm (Ctrl+K) giờ cũng tìm được từ trong tin nhắn của các cuộc trò chuyện, ở mục "Tin nhắn".
- Ở trang Trò chuyện, "Chọn" lưu trữ nhiều cuộc trò chuyện cùng lúc hoặc chuyển chúng vào Thùng rác.
- Mới trong menu của tin nhắn: "Trích dẫn" đưa nó vào tin nhắn tiếp theo của bạn.
- Trang của nhân vật hiện hình ảnh từ mọi cuộc trò chuyện của nhân vật đó, có bộ lọc theo cuộc trò chuyện. Hình mở ra lớn, có mũi tên và liên kết tới cuộc trò chuyện của nó.
- Mới trong menu của nhân vật: "Nhập vai nhân vật này" biến nhân vật thành một trong các persona của bạn.
- Trong "Đã dùng ở câu trả lời này", bảng bên của cuộc trò chuyện giờ cũng liệt kê các ký ức mà câu trả lời đã dùng, và bên dưới là những gì đã ghi nhớ từ đó.
- Mô hình trò chuyện không xem được hình giờ nhận mô tả của từng hình, và trong cuộc trò chuyện dài, hình cũ được gửi dưới dạng mô tả ngắn, giúp tiết kiệm token. Phần thiết lập ban đầu chọn mô hình phụ trợ xem được hình nếu nhà cung cấp của bạn có mô hình rẻ như vậy.
- Claude với khóa Anthropic của riêng bạn giờ có các mức suy nghĩ, bộ nhớ đệm prompt và công cụ, và chữ hiện ra ngay khi được viết.
- Số token của câu trả lời giờ là số do chính nhà cung cấp đếm, và cuộc trò chuyện điều chỉnh các tin nhắn cũ theo đó. Trong cuộc trò chuyện dài khi bảng bên đang mở, dòng "Các tin nhắn trước không còn được gửi cho AI" cho biết AI bắt đầu đọc từ đâu.
- Tài khoản › Chia sẻ hiện mã QR để quét bằng điện thoại, và cho biết khi Tường lửa Windows chặn thiết bị khác: "Cho phép trong mạng này" để chúng kết nối được.
- "Tên cho nhân vật mới" có danh sách lớn hơn, không bao giờ đặt tên đã có trong cuộc trò chuyện, và bỏ qua những tên bạn nhập ở "Tên bị loại trừ" trong Cài đặt › Nâng cao.
- Mọi nút và dòng menu bị mờ đều cho biết lý do, và "Sao chép" trong Giới thiệu Cardwave sao chép phiên bản.

# 0.3.3

Cardwave giờ biết mỗi AI đọc được bao nhiêu một lần, và bạn chọn mức AI suy nghĩ cũng như tô màu cho các cuộc trò chuyện.

- Trong Cài đặt › Nhà cung cấp, mô hình có thể suy nghĩ nhiều hơn hoặc ít hơn giờ có các lựa chọn Tắt, Nhẹ, Bình thường hoặc Sâu, được nhớ cho từng mô hình. Khi nhà cung cấp không thể tắt suy nghĩ cho một mô hình, Cardwave sẽ nói cho bạn biết.
- Mới trong menu hiển thị: "Màu tin nhắn trò chuyện" (Tắt, Sáng hoặc Tối) hiện lời thoại trong dấu ngoặc kép, chữ nghiêng, chữ đậm, liên kết và mã bằng màu riêng, trong cuộc trò chuyện với nhân vật và trong bạn đồng hành.
- Câu trả lời bị cắt ở giới hạn độ dài giờ kết thúc ở câu trọn vẹn cuối cùng. Câu trả lời dừng ở giới hạn riêng của AI được giữ nguyên như khi đến, kèm một dòng xám bên dưới nói rõ điều đó, và "Viết tiếp câu trả lời này" tiếp tục từ từ cuối cùng của nó.
- Khi mô hình phụ không thể giữ bộ nhớ của cuộc trò chuyện, cuộc trò chuyện sẽ cho bạn biết lý do.
- Các cuộc trò chuyện dài với mô hình Claude qua OpenRouter hoặc NanoGPT tốn ít hơn và trả lời sớm hơn nhờ lưu đệm lời nhắc.
- Trong nhiệm vụ lập trình, các dòng của mỗi bước hiện bằng ngôn ngữ của bạn, và các trang web được đọc chính xác hơn.
- Mỗi câu trả lời vừa với lượng mà mô hình của nó đọc được. Cardwave lấy kích thước từ danh sách mô hình có sẵn, hoặc hỏi thẳng AI chạy trên máy tính (LM Studio, Ollama hoặc KoboldCpp) hay mạng nội bộ của bạn. Trước đây, mô hình nào cũng được tính 128.000 token.
- Một cuộc trò chuyện dài với mô hình đọc được nhiều hơn giờ giữ lại nhiều lịch sử hơn.
- Khi chưa biết kích thước của một AI, câu trả lời sẽ báo cho bạn, và bạn đặt nó một lần làm kích thước ngữ cảnh trong Cài đặt › Nâng cao. Cho đến lúc đó, không có gì được gửi đi.
- Kích thước ngữ cảnh trong Cài đặt › Nâng cao giờ giới hạn những gì được gửi tới bất kỳ mô hình nào.

# 0.3.2

Khuôn mặt của người bạn đồng hành trở nên sống động, và nó đáp lại khi bạn chạm vào.

- Nhân vật 3D có hình dạng khuôn mặt sẽ chớp mắt, nhìn bạn, và thể hiện cảm xúc cùng giọng nói trên khuôn mặt, với VRM, GLB và FBX.
- Dù không có giọng đọc, môi của người bạn đồng hành vẫn chuyển động khi câu trả lời đang đến.
- Nhấp vào đầu, tay hoặc phần khác trên cơ thể người bạn đồng hành: nó giật mình, và nhân vật trả lời trong bong bóng lời thoại. Nhấp đúp vẫn mở cuộc trò chuyện.
- Ở mọi kích thước, người bạn đồng hành đứng, nằm và đi với chân trên mép dưới cửa sổ, và không còn trượt khi đi.
- Nhân vật VRM bạn thêm vào sẽ ghi tên người tạo ra nó.
- Bảng bên của cuộc trò chuyện liệt kê mọi công cụ mà một câu trả lời đã dùng, trong "Đã dùng ở câu trả lời này".
- Mới trong Cài đặt › Nâng cao › Công cụ cho AI: "Tên cho nhân vật mới" giúp AI lấy tên mỗi nhân vật mới từ một danh sách lớn phù hợp với văn hóa, thời đại và thể loại.

# 0.3.1

Một bản sửa nhỏ cho Linux.

- Khi tính năng đọc to không thể bắt đầu trên Linux, Cardwave giờ đề nghị bạn cài đặt lại nó, thay vì yêu cầu một thành phần của Microsoft mà Linux không có.

# 0.3.0

Cardwave trên Linux.

- Cardwave chạy trên Linux: trang phát hành có một AppImage, chạy trên hầu hết máy tính Linux, và một .deb, cài đặt trên Ubuntu và Debian.
- Trên Linux cũng vậy, khuôn mặt được tìm trên card đồ họa của bạn, micro hoạt động trong cửa sổ của Cardwave, và các công cụ lập trình của AI chạy lệnh.
- Sửa lỗi nhỏ: các nút ở đầu trang vừa với cửa sổ hẹp, và menu tài khoản vẫn mở trong khi các tài khoản của bạn đang tải.

# 0.2.0

Cardwave trên điện thoại của bạn, và nhiều bản sửa lỗi.

- Mở Cardwave từ bất cứ đâu: với Tailscale, Tài khoản › Chia sẻ hiển thị địa chỉ để mở nó trên điện thoại hoặc máy tính khác, và mọi màn hình đều vừa với điện thoại.
- Ký ức thuộc về một nhân vật và persona của bạn: đổi persona của một cuộc trò chuyện sẽ bắt đầu ký ức mới, và đổi lại sẽ tìm thấy ký ức cũ.
- Người bạn đồng hành cử động nhiều hơn: thêm rất nhiều động tác, chọn theo tâm trạng, và bốn cảm xúc mới: sợ hãi, tinh nghịch, ngượng ngùng và mệt mỏi.
- Hình 3D được vẽ bằng WebGPU nếu máy tính của bạn hỗ trợ.
- Có thể khôi phục bản sao lưu ngay khi khởi động lần đầu, và bản sao lưu đã khôi phục giữ nguyên mật khẩu của nó.
- Cài đặt gọn gàng hơn: công cụ của AI đã chuyển sang Nâng cao, và có thể tắt các thẻ trong Cài đặt › Giao diện.
- Văn bản của nhân vật hiện "Nhấp để sửa" khi bạn trỏ vào, và biểu tượng trên thanh tác vụ lấp đầy ô của nó.
- Nhiều bản sửa lỗi tìm được khi rà soát toàn bộ ứng dụng.

# 0.1.3

Các sửa lỗi nhỏ.

- Mở Cardwave khi nó đang mở sẽ đưa cửa sổ của nó lên trước, và khi không thể khởi động vì chương trình khác đang dùng cổng của nó, Cardwave sẽ báo cho bạn.
- Dễ đọc hơn: chữ trên nút màu xanh và gợi ý ô trống trong giao diện tối, chữ viết tắt tên bạn trong giao diện sáng.
- Trò chuyện: xúc xắc, lựa chọn ngẫu nhiên và biến trong tin nhắn đã gửi giữ nguyên trong mọi câu trả lời sau đó.
- Ngày và giờ trong thư viện và trên trang nhân vật theo ngôn ngữ của bạn.
- Đọc chính tả nghe được cả một từ ngắn, và câu dài không có dấu câu được đọc to trọn vẹn.

# 0.1.2

Thêm các sửa lỗi từ vòng kiểm thử thứ ba.

- Ký ức: những gì bạn đã sửa hoặc xóa vẫn giữ nguyên khi một tin nhắn trước đó được chỉnh sửa, và đổi tên nhân vật hay persona vẫn giữ những gì họ nhớ.
- Trò chuyện: chữ gõ trong lúc đang gửi tin nhắn vẫn ở trong ô, đọc chính tả giữ lại những chữ cuối khi bạn chuyển thẻ, và ngày trong lời chào theo ngôn ngữ của bạn.
- Thông báo rõ ràng hơn khi một mô hình trên máy tính này không qua bài kiểm tra, khi máy chủ của một lượt tải xuống gặp lỗi, và khi việc kiểm tra cập nhật không thể hoàn tất.
- Các thẻ vừa với cửa sổ hẹp, dù cửa sổ hẹp lại theo cách nào.

# 0.1.1

Các sửa lỗi từ vòng kiểm thử thứ hai.

- Sao lưu: việc khôi phục chờ công việc đang chạy, và tệp sao lưu được đặt tên theo ngày của bạn.
- Lần chạy đầu: nhà cung cấp thêm trong Cài đặt sẽ chuyển sang chọn mô hình, khóa bị từ chối được báo là bị từ chối, và thiết lập lại với khóa đã sửa vẫn giữ một nhà cung cấp.
- Trò chuyện: nhân vật quá dài so với mô hình được thông báo chứ không bị bỏ qua; ảnh đính kèm được thu nhỏ một lần và vẫn đính kèm khi bạn rời cuộc trò chuyện.
- Màn hình mật khẩu và đăng nhập trên thiết bị khác bằng ngôn ngữ của bạn, và phần cài đặt vừa với chiều rộng điện thoại.
- Nhiều sửa lỗi nhỏ về văn bản, thẻ, hình ảnh và nhập.

# 0.1.0

Cardwave, làm lại hoàn toàn từ đầu: trò chuyện với các nhân vật trong thư viện của bạn, với mô hình trên máy tính này hoặc ở một nhà cung cấp.

- Thư viện của bạn: nhập thẻ SillyTavern và CCV4 hoặc tự tạo thẻ, rồi tìm chúng theo từ ngữ hoặc theo ý nghĩa.
- Trò chuyện với một hay nhiều nhân vật, lần lượt trả lời hoặc tự trả lời, có phiên bản, hướng khác, persona và sổ bối cảnh.
- Nhà cung cấp nào cũng được: dán khóa API và Cardwave biết khóa đó của ai, hoặc chọn một mô hình GGUF trên máy tính này.
- Ký ức: nhân vật nhớ những gì đã xảy ra trong các cuộc trò chuyện của bạn.
- Giọng nói: câu trả lời được đọc to trên máy tính này bằng giọng riêng của từng nhân vật, kèm đọc chính tả.
- Công cụ, theo những gì bạn bật: tìm kiếm web, các tệp của một thư mục, hình ảnh.
- Mười hai ngôn ngữ, chủ đề sáng và tối, mật khẩu và sao lưu.
