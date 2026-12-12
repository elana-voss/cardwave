

## card-block (card/card-block.ts)

card-block-text = { $madeBy } · { $under }

## coding (chat/coding.ts)

coding-the-team = Nhóm AI
coding-open-task = Mở tác vụ lập trình
coding-undo-all = Hoàn tác tất cả
coding-put-the-folder-back = Đưa thư mục về như trước khi làm nhiệm vụ?
coding-add-an-export-of = Thêm chức năng xuất cuộc trò chuyện dạng Markdown, kèm một bài kiểm thử.
coding-c-users-you-projects =
    { $system ->
        [linux] /home/ban/Projects/app
       *[other] C:\Users\ban\Projects\app
    }
coding-start-a-coding-task = Bắt đầu nhiệm vụ lập trình
coding-start = Bắt đầu
coding-goal = Mục tiêu
coding-a-checkpoint-is-kept = Cardwave giữ một bản sao của thư mục trước mỗi bước, nên bước nào cũng có thể hoàn tác.

## composer (chat/composer.ts)

composer-whoever-is-named-replies = Ai được nhắc tên thì trả lời
composer-the-character-named-in = Nhân vật được nhắc tên trong các tin nhắn mới nhất sẽ trả lời; nếu không ai được nhắc tên, một trong số các nhân vật khác trả lời ngẫu nhiên.
composer-each-replies-in-turn = Lần lượt từng nhân vật trả lời
composer-the-characters-reply-one = Các nhân vật trả lời lần lượt, theo thứ tự trong bảng bên.
composer-a-random-one-replies = Một nhân vật ngẫu nhiên trả lời
composer-one-of-the-characters = Một trong các nhân vật trả lời ngẫu nhiên, không phải nhân vật vừa nói.
composer-keep-replying-by-themselves = Các nhân vật tự tiếp tục trò chuyện
composer-write-for-me = Viết giúp tôi
composer-uses-what-you-typed = AI viết tin nhắn của bạn; những gì bạn đã gõ định hướng cho nó và không được gửi.
composer-improve = Cải thiện tin nhắn của tôi
composer-rewrites-what-you-typed = Viết lại những gì bạn đã gõ
composer-attach-picture-or-document = Đính kèm hình ảnh hoặc tài liệu
composer-ai-draws-a-picture = AI vẽ một bức ảnh cho cuộc trò chuyện; những gì bạn đã gõ định hướng cho nó
composer-joins-this-chat = Một nhân vật khác tham gia cuộc trò chuyện này
composer-add-or-write = Đính kèm, hoặc để AI viết
composer-message = Tin nhắn
composer-send = Gửi
composer-writing-your-message = Đang viết tin nhắn của bạn…
composer-who-replies = Ai trả lời: { $says }
composer-writes-every-reply = { $name } viết mọi câu trả lời.
composer-who-replies-group = Ai trả lời
composer-joined-the-chat = { $name } đã tham gia cuộc trò chuyện.
composer-message-improved = Đã cải thiện tin nhắn.
composer-message-written-for-you = Đã viết tin nhắn giúp bạn.
composer-message-2 = Nhắn cho { $whom }
composer-replies = { $name } trả lời
composer-remove-the-quote = Bỏ trích dẫn
composer-write-a-message-to-go = Viết tin nhắn kèm theo trích dẫn

## dictate (chat/dictate.ts)

dictate-dictate = Đọc chính tả
mic-none = Không tìm thấy micrô: hãy cắm một micrô vào rồi thử lại.
mic-not-allowed-desktop = Cardwave không được dùng micrô: hãy cho phép trong cài đặt quyền riêng tư của máy tính, mục Micrô.
mic-not-allowed-browser = Trang này không được dùng micrô: hãy cho phép trong cài đặt của trình duyệt cho trang web này.
mic-not-started = Không bật được micrô: hãy đóng các chương trình khác đang dùng nó rồi thử lại.
mic-not-offered = Ở địa chỉ này trình duyệt không cho dùng micrô: hãy dùng micrô trên máy tính chạy Cardwave.
dictate-dictation-failed = Đọc chính tả thất bại: { $reason }. Hãy thử lại.
dictate-writing-what-was-said = Đang ghi lại lời đã nói…
dictate-nothing-was-heard = Không nghe thấy gì.
dictate-stop-dictating = Dừng đọc chính tả

## header (chat/header.ts)

header-chat-title = Tiêu đề cuộc trò chuyện
header-the-title-was-not = Chưa lưu được tiêu đề: { $reason }. Hãy thử lại.
header-automatic = Tự động
header-automatic-sub = Chọn một trong các chế độ bên dưới theo những gì bạn viết
header-new-chat-with-these = Cuộc trò chuyện mới với các nhân vật này
header-new-chat-with = Cuộc trò chuyện mới với { $name }
header-add-to-favourites = Thêm vào Yêu thích
header-remove-from-favourites = Bỏ khỏi Yêu thích
header-chat-options = Tùy chọn cuộc trò chuyện
header-with = với { $join }

## messages (chat/messages.ts)

messages-ai = AI
messages-you-2 = Bạn
messages-writing = Đang viết…
messages-message-and-the-after = Đã xóa tin nhắn và { $after } sau nó.
messages-message-deleted = Đã xóa tin nhắn.
messages-branch-from-here = Thử hướng khác từ đây
messages-edit-message = Sửa tin nhắn
messages-quote = Trích dẫn
messages-stop-reading = Dừng đọc
messages-read-aloud = Đọc to
messages-message-options = Tùy chọn tin nhắn
messages-previous-version = Phiên bản trước
messages-next-version = Phiên bản sau
messages-write-again = Viết lại
messages-continue-reply = Viết tiếp câu trả lời này
messages-version-of = Phiên bản { $at } trên { $count }
messages-delete-versions = Xóa, cùng mọi phiên bản ({ $count })
messages-delete-version = Xóa phiên bản này
messages-continue-uses-what-you = Tiếp tục câu trả lời này · chữ trong ô sẽ định hướng nó
messages-generate-reply = Tạo câu trả lời

## narration (narration.ts)

narration-show-pictures-from-the = Hiện hình ảnh từ web
narration-a-picture-from-another = Một hình ảnh từ trang web khác đang bị ẩn: tải nó sẽ cho trang web đó biết cuộc trò chuyện đã được mở.
narration-you-can-change-this = Bạn có thể đổi điều này trong Cài đặt › Giao diện bất cứ lúc nào.

## panel (chat/panel.ts)

panel-in-trash = { " " }(trong Thùng rác)
panel-remove-from-this-chat = Gỡ khỏi cuộc trò chuyện này
panel-chat-details = Chi tiết cuộc trò chuyện
panel-in-trash-locked = Trong Thùng rác: hãy khôi phục cuộc trò chuyện để thay đổi.
nodes-part = Đạo diễn câu chuyện
nodes-dial = Mức độ
nodes-dial-off = Tắt
nodes-dial-gentle = Nhẹ nhàng
nodes-dial-balanced = Cân bằng
nodes-dial-bold = Táo bạo
nodes-dial-total-chaos = Hỗn loạn hoàn toàn
nodes-rhythm = Tần suất chạy
nodes-rhythm-every1 = Mỗi câu trả lời
nodes-rhythm-every2 = Mỗi 2 câu trả lời
nodes-rhythm-every3 = Mỗi 3 câu trả lời
nodes-rhythm-every5 = Mỗi 5 câu trả lời
nodes-show = Hiện những gì nó làm
nodes-none = Chưa có trạng thái đạo diễn: câu trả lời tiếp theo sẽ tạo nó.
nodes-turn = Lượt { $turn }
nodes-goal = Mục tiêu: { $goal }
nodes-phase = Giai đoạn: { $phase }
nodes-scene = Cảnh: { $place }, { $time }; có mặt: { $present }
nodes-characters = Nhân vật
nodes-pool = Kho
nodes-node = { $kind } · khả năng { $chance } · chờ { $wait } · kéo dài { $lifetime } · im đến { $quiet }
nodes-holds = đang thỏa
nodes-holds-not = không thỏa
nodes-record = Lượt đó
nodes-roll = Lượt gieo với khả năng { $likelihood } (tỉ lệ { $rate }, áp lực { $pressure }): { $won ->
    [yes] thắng
    [no] thua
   *[other] { $won }
}
nodes-roll-second = Lượt gieo thứ hai với khả năng { $likelihood }: { $won ->
    [yes] thắng
    [no] thua
   *[other] { $won }
}
nodes-ready = Sẵn sàng: { $nodes }
nodes-ready-none = Sẵn sàng: không có
nodes-drawn = Được chọn: { $node }
nodes-drawn-none = Được chọn: không có
nodes-fired = Đã kích hoạt: { $nodes }
nodes-effects = { $node } đã đổi: { $changes }
nodes-effects-none = { $node } không đổi gì
nodes-effect-know = biết { $topic }: { $value } (chắc chắn { $sure })
nodes-effect-flag = cờ { $name }: { $value }
nodes-effect-event = nhật ký sự kiện: { $line }
nodes-effect-goal = mục tiêu: { $goal }
nodes-effect-phase = giai đoạn: { $phase }
nodes-effect-scene = cảnh đổi
nodes-phase-ended = Giai đoạn đã kết thúc
nodes-scene-ended = Cảnh đã đổi
nodes-follow-ups = Phần tiếp theo được thêm: { $nodes }
nodes-pushed-out = Bị đẩy ra: { $nodes }
nodes-not-applied = Không áp dụng: { $changes }
nodes-dropped-no-character = { $character } không có trong cuộc trò chuyện
nodes-dropped-locked = { $emotion } đang bị khóa
nodes-dropped-flags-full = cờ { $name }: không còn chỗ cho cờ mới
nodes-block = Khối như đã gửi
nodes-block-none = Không gửi khối nào
nodes-answer = Câu trả lời của đạo diễn
nodes-not-due = Lượt này chưa đến phiên
nodes-setup-run = Lần chạy thiết lập
nodes-outcome = { $outcome ->
    [ran] Đã chạy
    [failed] Thất bại: lệnh gọi thất bại
    [timed_out] Thất bại: hết thời gian
    [unreadable] Thất bại: không đọc được câu trả lời
    [cut] Thất bại: câu trả lời bị cắt
    [played_again] Phát lại: câu trả lời đã giữ
   *[other] { $outcome }
}
nodes-unread = Vì sao không đọc được: { $why ->
    [no_object] không có đối tượng JSON
    [not_json] đối tượng không phải JSON hợp lệ
   *[other] { $why }
}
nodes-verdict = { $verdict ->
    [mended] đã sửa
    [refused] bị từ chối
    [dropped] bị bỏ
    [cut] bị cắt
   *[other] { $verdict }
}
nodes-why = { $code ->
    [not_a_part] không câu trả lời nào có phần này
    [not_a_list] không phải danh sách
    [not_a_text] không phải văn bản
    [not_true_or_false] không đúng cũng không sai
    [not_an_object] không phải đối tượng
    [unreadable] không đọc được dạng của nó
    [not_a_phase] không phải giai đoạn
    [not_a_time_of_day] không phải thời điểm trong ngày
    [not_in_pool] kho không có nút nào tên này
    [no_text] không có văn bản
    [condition_not_a_text] điều kiện không phải văn bản
    [not_a_value] không phải giá trị mà nút có thể đổi
    [not_a_flag] không phải cờ của cuộc trò chuyện hay nhân vật
    [unknown_name] nêu thứ mà không điều kiện nào đọc được
    [no_character] nêu nhân vật không có trong cuộc trò chuyện
    [bad_name] tên quá dài hoặc có ký hiệu ngoài chữ cái, chữ số và dấu gạch dưới
    [condition_unreadable] không đọc được điều kiện
    [usual_taken] không đọc được: lấy giá trị thường dùng
    [limited] đặt về giới hạn gần nhất, hoặc nâng theo một quy tắc
    [unknown_word] một từ không thuộc phần này: lấy giá trị thường dùng
    [name_missing_or_taken] thiếu tên hoặc tên đã có: đã đặt một tên
    [scene_change_at_gentle] đổi cảnh, bị bỏ ở mức { nodes-dial-gentle }
    [over_follow_ups] vượt quá số phần tiếp theo tối đa của một nút
    [follow_up_of_follow_up] phần tiếp theo bên dưới phần tiếp theo của một phần tiếp theo
    [wrong_type] hiệu ứng sai kiểu
   *[other] { $code }
}
nodes-left = { $why ->
    [over_count] vượt quá số nút cho phép
    [over_drop] vượt quá số tên được bỏ tối đa
    [not_asked] lần chạy này không yêu cầu
    [quoted] có dấu ngoặc kép
    [line_too_soon] một câu thoại đã được hiện ở một trong hai lượt trước
    [repeated] tên cần bỏ được nêu lại
   *[other] { $why }
}
nodes-no-answer = Không có gì được lưu
nodes-start-over = Bắt đầu lại
nodes-start-over-ask = Xóa trạng thái đạo diễn ở mọi nhánh của cuộc trò chuyện này? Không thể hoàn tác.
panel-as-an-assistant = Tính cách khi làm trợ lý
panel-kept-with-the-character = Được giữ cùng nhân vật, cho mọi cuộc trò chuyện với nhân vật này.
panel-memory = Ký ức
panel-move-up = Chuyển lên
panel-move-down = Chuyển xuống
panel-in-speaking-order = Theo thứ tự nói
panel-options-for = Tùy chọn cho { $name }
panel-user = { card-user-stand-in }
panel-new-persona = Persona mới…
panel-not-used-this-model = Không dùng: mô hình này tự quyết độ dài câu trả lời
panel-not-used-while-a = Không dùng khi AI đang dùng công cụ
panel-very-short = Rất ngắn
panel-short = Ngắn
panel-medium = Vừa
panel-long = Dài
panel-very-long = Rất dài
panel-pause-between-replies = Khoảng nghỉ giữa các câu trả lời
panel-seconds-when-they-reply = Tính bằng giây; chỉ khi các nhân vật tự trò chuyện
panel-replies-in-a-row = Số câu trả lời liên tiếp
panel-by-themselves-then-they = Tự trả lời, rồi dừng lại
panel-reply-length = Độ dài câu trả lời
panel-small-tools-then-kept = AI có thể tự viết những chương trình nhỏ để tra cứu hoặc tính toán; chúng vẫn dùng được trong mọi cuộc trò chuyện
panel-the-characters-bring-none = Các nhân vật không mang theo sổ bối cảnh nào.
panel-restore = Khôi phục
panel-put-back-2 = Đưa { $name } trở lại
panel-left-out = Không dùng trong cuộc trò chuyện này
panel-in-trash-2 = Trong Thùng rác
panel-used-in-last-reply = Đã dùng ở câu trả lời trước
panel-used-in-this-reply = Đã dùng ở câu trả lời này
panel-memorized-from-last-reply = Đã ghi nhớ từ câu trả lời trước
panel-memorized-from-this-reply = Đã ghi nhớ từ câu trả lời này
panel-tools-used = Công cụ đã dùng
panel-lorebook-entries = Mục sổ bối cảnh
panel-memories = Ký ức
panel-group-count = { $name } · { $count }
panel-show-all = Hiện tất cả
panel-show-fewer = Hiện ít hơn
panel-call-not-allowed = không được phép
panel-call-failed = thất bại
panel-call-stopped = đã dừng
panel-tool-dice = Xúc xắc
panel-tool-names = Tên cho nhân vật mới
panel-tool-web-search = Tìm trên web
panel-tool-read-web-page = Trang web
panel-tool-list-files = Liệt kê tệp
panel-tool-read-file = Đọc tệp
panel-tool-write-file = Ghi tệp
panel-tool-run-command = Chạy lệnh
panel-tool-coding-task = Tác vụ lập trình
panel-tool-make-picture = Tạo ảnh
panel-tool-make-tool = Tạo công cụ
panel-tool-cardwave = Cardwave
panel-tool-cardwave-help = Trợ giúp Cardwave
panel-this-character-has-no = Nhân vật này không có ảnh.
panel-show-portrait = Hiện ảnh nhân vật
panel-add-lorebook-to-chat = Thêm một sổ bối cảnh vào cuộc trò chuyện này
panel-portrait-beside = Bên cạnh cuộc trò chuyện
panel-remove-from-this-chat-2 = Gỡ { $name } khỏi cuộc trò chuyện này
panel-remove-lorebook-from-this = Gỡ sổ bối cảnh { $name } khỏi cuộc trò chuyện này

## pictures (chat/pictures.ts)

pictures-open-the-picture = Mở ảnh
pictures-change-prompt = Sửa mô tả
pictures-save-picture = Lưu ảnh
pictures-picture-options = Tùy chọn ảnh
pictures-prompt = Mô tả
pictures-make-again = Tạo lại

## split (chat/split.ts)

split-open-card-page = Mở trang nhân vật
split-hide-card-editor = Ẩn trang nhân vật
split-card-editor = Trang nhân vật
split-changes-are-used-from = Thay đổi được dùng từ câu trả lời tiếp theo
split-this-card-is-in = Nhân vật này đang ở trong Thùng rác.

## stats (chat/stats.ts)

stats-chat-history = Các tin nhắn trước
stats-story-director = Đạo diễn câu chuyện
stats-reply-statistics = Về câu trả lời này
stats-context-used = Đã dùng bao nhiêu trong lượng AI có thể đọc
stats-sent-to-the-ai = Đã gửi cho AI · { $count } token
stats-in-all = Tổng cộng { $seconds }
stats-to-the-first-word = { $seconds } đến chữ đầu tiên · { $all }

## talk (chat/talk.ts)

talk-the-characters-stopped-after = Các nhân vật đã dừng sau { $asked } câu trả lời.
talk-go-on = Tiếp tục

## title (chat-title.ts)

title-new-chat = Cuộc trò chuyện mới

## chat (companion/chat.ts)

chat-open-in-cardwave = Mở trong Cardwave
chat-compact-chat = Trò chuyện với bạn đồng hành
chat-read-replies-aloud = Đọc to câu trả lời
chat-reading-start = Các tin nhắn trước không còn được gửi cho AI
chat-no-voice = Chưa thiết lập giọng nói: hãy chọn một giọng trong Cài đặt › Giọng nói
chat-the-card-has-no = Thẻ này không có nhân vật để trò chuyện. Hãy chọn nhân vật khác bằng Đổi nhân vật.
chat-message = Nhắn cho { $name }

## main (companion/main.ts)

main-open-chat = Mở cuộc trò chuyện
main-figure-hint = Nhấp đúp để trò chuyện, nhấp chuột phải để xem thêm
main-walk-around = Đi dạo
main-sit-still = Ngồi yên
main-change-character = Đổi nhân vật
main-hide-until-tomorrow = Ẩn đến ngày mai
main-quit-companion = Đóng bạn đồng hành

## dialogs (dialogs.ts)

dialogs-folder-on-this-computer = Thư mục trên máy tính này

## dom (dom.ts)

dom-text = { $name }: { $reason }
dom-keep-all = Giữ mọi thay đổi
dom-chosen-by-you = Do bạn chọn
dom-address-copied = Đã sao chép địa chỉ.
dom-the-browser-did-not = không được phép sao chép ở đây; hãy chọn văn bản rồi nhấn Ctrl+C

## edit-form (edit-form.ts)

edit-form-from-to = Từ { $least } đến { $most }
edit-form-a-whole-number-from = Một số nguyên từ { $least }

## load (figures/load.ts)

load-this-figure-has-no = Cardwave không thể làm hình 3D này chuyển động. Hình làm cho Mixamo, VRChat, Unity hoặc Ready Player Me thì được.

## format (format.ts)

format-today = Hôm nay
format-comma = { ", " }
format-day-at = { $day }, { $time }
format-yesterday = Hôm qua
format-kb = { $kb } KB
format-seconds = { $seconds } giây

## downloaded (models/downloaded.ts)

downloaded-set-up = Thiết lập
downloaded-text = { $action } { $toLowerCase }
downloaded-local = Trên máy tính này

## fit-models (models/fit-models.ts)

fit-models-cancel = Hủy { $name }
fit-models-download = Tải xuống { $name }
fit-models-model-menu-delete = Menu mô hình: xóa { $name }
fit-models-delete-this-model = Xóa mô hình này khỏi máy tính này? Sẽ giải phóng { $size }.
fit-models-gb-of-memory = { $round } GB RAM · { $folder }
fit-models-downloading = { $fits } · đang tải { $percent }%
fit-models-downloaded = { $fits } · đã tải
fit-models-model-deleted = Đã xóa mô hình “{ $name }”.

## images-setup (models/images-setup.ts)

images-setup-image-model = Mô hình hình ảnh
images-not-set-up = Hình ảnh nhân vật của bạn · chưa thiết lập

## kinds (models/kinds.ts)

kinds-chat-model = Mô hình trò chuyện
kinds-models-from-all-your = Các mô hình viết chữ từ mọi nhà cung cấp của bạn. Mô hình bạn chọn sẽ viết các cuộc trò chuyện, dù đến từ nhà cung cấp nào.
kinds-models-from-all-your-2 = Các mô hình viết chữ từ mọi nhà cung cấp của bạn. Mô hình bạn chọn là mô hình trợ giúp, dù đến từ nhà cung cấp nào.
kinds-models-from-all-your-edits = Các mô hình viết chữ từ mọi nhà cung cấp của bạn. Mô hình bạn chọn là mô hình biên tập, dù đến từ nhà cung cấp nào.
kinds-images-model = Mô hình hình ảnh
kinds-models-from-all-your-3 = Các mô hình tạo hình ảnh từ mọi nhà cung cấp của bạn. Mô hình bạn chọn sẽ tạo hình ảnh, dù đến từ nhà cung cấp nào.
kinds-search-model = Mô hình tìm kiếm
kinds-models-on-this-computer = Các mô hình trên máy tính này và từ mọi nhà cung cấp của bạn, tìm văn bản theo ý nghĩa. Mô hình bạn chọn sẽ thực hiện việc tìm kiếm, dù đến từ đâu.
kinds-models-on-this-computer-2 = Các mô hình trên máy tính này và từ mọi nhà cung cấp của bạn, đọc to tin nhắn. Mô hình bạn chọn sẽ đọc tin nhắn, dù đến từ đâu.
kinds-loading-models = Đang tải mô hình…
kinds-couldnt-load-the-models = Không tải được các mô hình.
kinds-search-the-models = Tìm mô hình
kinds-use-this-model = Dùng mô hình này
kinds-model = Mô hình
kinds-type-unknown = Không rõ có làm được việc này không
kinds-this-computer = Một chương trình trên máy tính này
kinds-asking-the-provider = Đang hỏi nhà cung cấp…
kinds-own-on-this-computer = { $own } · trên máy tính này
kinds-none-of-the-kind = Không nhà cung cấp nào của bạn có mô hình làm được việc này.

## language-line (models/language-line.ts, settings/app-language.ts)

language-line-taken-from-this-computer = Giống máy tính này cho đến khi bạn chọn ngôn ngữ khác
language-line-follows-the-app = Theo ngôn ngữ của ứng dụng cho đến khi bạn đổi

## models-group (models/models-group.ts)

models-group-not-configured = Chưa thiết lập
models-group-no-longer-offered = Nhà cung cấp của bạn không còn cung cấp mô hình này: hãy chọn mô hình khác.

## provider-form (models/provider-form.ts)

provider-form-a-key-is-saved = Đã lưu một khóa
provider-form-asking-the-provider-for = Đang hỏi nhà cung cấp danh sách mô hình…
provider-form-the-provider-lists-no = Nhà cung cấp không liệt kê mô hình nào. Hãy gõ tên mô hình đúng như trang của nhà cung cấp ghi.
provider-form-no-image-models = Nhà cung cấp không liệt kê mô hình nào tạo ảnh. Hãy gõ tên mô hình đúng như trang của nhà cung cấp ghi.
provider-form-text = { $action } { $what }
provider-form-test-passed = { " " }· đã thử thành công
provider-form-testing = { " " }· đang thử…
provider-form-is-saved = Đã lưu ····{ $key_end }
provider-form-or-type-the-models = { $listedCount }{ $have }. Hoặc gõ tên mô hình đúng như trang của nhà cung cấp ghi.
provider-form-test-failed = Thử thất bại: { $failed }. Hãy kiểm tra khóa và địa chỉ.
provider-form-test-failed-own = Thử thất bại: { $failed }. Hãy chọn mô hình khác, hoặc tải lại mô hình này.

## search-setup (models/search-setup.ts)

search-setup-not-downloaded = Chưa tải
search-setup-ready = Sẵn sàng
search-setup-on-this-computer-download = { $name } · trên máy tính này · tải { $bytes }
search-setup-the-librarys-search-then = Khi đó tìm kiếm trong thư viện sẽ tìm nhân vật theo ý nghĩa, không chỉ theo từ ngữ.
search-setup-reading-left = { " " }· đang đọc, còn { $left }
search-setup-reading-left-2 = Đang đọc · còn { $left }

## find (shell/find.ts)

find-pages = Trang
find-messages = Tin nhắn
find-page = Trang

## search-panel (shell/search-panel.ts)

search-panel-nothing-found-for = Không tìm thấy gì cho “{ $asked }”.
search-panel-show-all = Hiện cả { $count }
search-panel-open-in-a-new = Mở trong tab mới
search-panel-what = Nhân vật, cuộc trò chuyện và tin nhắn, sổ bối cảnh, ký ức, tài liệu và trang

## advanced (views/advanced.ts)

advanced-sillytavern-v3 = SillyTavern V3
advanced-ccv4 = Character Card V4

## chat (views/chat.ts)

chat-your-next-message-starts = Tin nhắn tiếp theo của bạn sẽ thử hướng khác từ tin nhắn được đánh dấu.{ " " }
chat-this-chat-is-in = Cuộc trò chuyện này đang ở trong Thùng rác. Hãy khôi phục để viết tiếp.
chat-hide-side-panel = Ẩn bảng bên
chat-show-side-panel = Hiện bảng bên
chat-show-card-editor = Hiện trang nhân vật
chat-set-up-a-model = Thiết lập mô hình
chat-the-characters-keep-replying = Các nhân vật đang tự tiếp tục trả lời: { $asked } trên { $talk_replies } câu trả lời.{ " " }

## chats (views/chats.ts)

chats-last-message = Tin nhắn cuối
chats-date-started = Ngày bắt đầu
chats-no-chats-yet = Chưa có cuộc trò chuyện nào.
chats-search-chats = Tìm cuộc trò chuyện
chats-couldnt-load = Không tải được các cuộc trò chuyện của bạn.
chats-chat-character-or-card = Tìm cuộc trò chuyện hoặc nhân vật
chats-with = với { $others }
chats-from = trong Nhân vật là { $join }
chats-select = Chọn
chats-select-chats = Chọn cuộc trò chuyện
chats-selected = { $count ->
   *[other] Đã chọn { $count }
}
chats-select-all = Chọn tất cả
chats-select-none = Bỏ chọn tất cả
chats-select-first = Hãy chọn một cuộc trò chuyện trước
chats-done-archived = { $count ->
   *[other] Đã lưu trữ { $count } cuộc trò chuyện.
}
chats-done-unarchived = { $count ->
   *[other] Đã bỏ lưu trữ { $count } cuộc trò chuyện.
}
chats-done-trashed = { $count ->
   *[other] Đã chuyển { $count } cuộc trò chuyện vào Thùng rác.
}

## coding-task (views/coding-task.ts)

coding-task-checkpoints = Điểm hoàn tác
coding-task-put-the-folder-back = Đưa thư mục về { $toLowerCase }?
coding-task-none-yet = Chưa có
coding-task-changed-files = Tệp đã thay đổi
coding-task-text = { " " }· { $stepSays }
coding-task-team-started = { $folder } · nhóm { $team } · bắt đầu { $format } ·{ " " }
coding-task-steps = Các bước
coding-task-undone = { $detail } · đã hoàn tác

## documents (views/documents.ts)

documents-no-documents-yet-a = Chưa có tài liệu nào. Thêm tại đây, hoặc đính kèm trong một cuộc chat.
documents-needs-an-owner = Tài liệu thuộc về một nhân vật hoặc một cuộc chat. Hãy tạo một trong hai trước.
documents-what-they-are = AI đọc các tệp này khi trả lời: tệp của một nhân vật trong mọi cuộc chat với nhân vật đó, tệp của một cuộc chat trong chính cuộc chat đó.
documents-found-by-meaning-once = AI tìm đúng phần theo ý nghĩa khi đã thiết lập Tìm kiếm.
documents-set-up-search = Thiết lập Tìm kiếm trong Cài đặt
documents-no-document-found = Không tìm thấy tài liệu nào.
documents-search-documents = Tìm tài liệu
documents-name-chat-or-character = Tên, cuộc trò chuyện hoặc nhân vật
documents-document-deleted = Đã xóa tài liệu.
documents-for-the-character = Cho nhân vật{ " " }
documents-for-the-chat = Cho cuộc trò chuyện{ " " }

## memories (views/memories.ts)

memories-nothing-remembered-yet = Chưa có ký ức nào.
memories-come-from-chats = Ký ức đến từ các cuộc trò chuyện của bạn: cứ mỗi 20 tin nhắn, Cardwave giữ lại những gì mỗi nhân vật cần nhớ. Bạn có thể sửa hoặc xóa chúng ở đây.
memories-no-memory-found = Không tìm thấy ký ức nào.
memories-search-memories = Tìm ký ức
memories-text-chat-or-character = Văn bản, cuộc trò chuyện hoặc nhân vật
memories-known-by = Ai biết
memories-known-by-hint = Ai trong cuộc trò chuyện biết điều này và có thể nhắc đến.
memories-you = bạn
memories-you-alone = Bạn
memories-edit-memory = Sửa ký ức
memories-memory-deleted = Đã xóa ký ức.
memories-from-the-chat = { " " }· Từ cuộc trò chuyện{ " " }
memories-from-your-chat-with = { " " }· Từ cuộc trò chuyện của bạn với{ " " }
memories-because = vì { $end }
memories-so = nên { $end }

## dictation-setup (voice/dictation-setup.ts)

dictation-setup-on-this-computers-graphics = { $name } · trên card đồ họa của máy tính này · { $bytes }
dictation-setup-the-microphone-beside-the = Khi đó micrô cạnh ô tin nhắn sẽ viết lại những gì bạn nói, bằng tiếng Việt, tiếng Anh và các ngôn ngữ khác. Những gì bạn nói chỉ ở trên máy tính này.

## make-voice (voice/make-voice.ts)

make-voice-my-voice = Giọng của tôi
make-voice-make-voice = Tạo giọng nói
make-voice-choose-a-file = Chọn tệp
make-voice-record = Ghi âm
make-voice-play-back = Phát lại
make-voice-record-again = Ghi âm lại
make-voice-the-recording-is-too = Bản ghi âm quá ngắn: cần ít nhất { $SHORTEST } giây.
make-voice-cardwave-cant-read-choose = Cardwave không đọc được “{ $name }”. Hãy chọn tệp WAV hoặc MP3.
make-voice-recording = Bản ghi âm
make-voice-a-short-recording-of = Một bản ghi âm ngắn của một người nói rõ ràng: từ 10 đến { $LONGEST } giây. WAV hoặc MP3.
make-voice-consent = Chỉ dùng giọng của chính bạn, hoặc giọng của người đã đồng ý rõ ràng cho sao chép giọng mình.
make-voice-give-the-voice-a = Hãy đặt tên cho giọng nói.

## voice-setup (voice/voice-setup.ts)

voice-setup-made-from-your-recording = Tạo từ bản ghi âm của bạn
voice-setup-on-this-computer-download = Trên máy tính này · tải { $bytes }
voice-setup-play-a-sample-of = Phát mẫu của { $name }
voice-setup-stop-the-sample-of = Dừng mẫu của { $name }
voice-setup-messages-are-read-aloud = Tin nhắn được đọc to bằng tiếng Anh, trên máy tính này.
voice-setup-use-this-voice = Dùng giọng nói này
voice-setup-hello-im-this-is = Xin chào, tôi là { $name }. Tin nhắn của bạn sẽ nghe như thế này khi được đọc to.

## voice (voice/voice.ts)

voice-the-voice-stopped-answering = Giọng nói đã ngừng phản hồi. Hãy thử lại, hoặc chọn giọng khác trong Cài đặt › Giọng nói.
voice-this-window-cannot-play = Cửa sổ này không phát được âm thanh: { $reason }. Hãy kiểm tra đầu ra âm thanh của thiết bị này.

## Written by hand: plurals, conditions and numbers

client-backup-failed = Không tạo được bản sao lưu. Hãy kiểm tra thư mục có ghi được không, rồi thử lại.
composer-tokens-of = { NUMBER($used, useGrouping: "auto") } trên { NUMBER($size, useGrouping: "auto") } token
header-chat = Trò chuyện
header-chat-archived = Đã lưu trữ cuộc trò chuyện.
header-chat-unarchived = Cuộc trò chuyện đã ra khỏi kho lưu trữ.
messages-tokens = { $count ->
   *[other] { NUMBER($count, useGrouping: "auto") } token
  }
dom-texts-changed-by-ai = { $count ->
   *[other] { $count } văn bản
  } được AI thay đổi
format-days-ago = { $count ->
   *[other] { $count } ngày trước
  }
format-weeks-ago = { $count ->
   *[other] { $count } tuần trước
  }
format-months-ago = { $count ->
   *[other] { $count } tháng trước
  }
format-years-ago = { $count ->
   *[other] { $count } năm trước
  }
format-mb = { NUMBER($mb, minimumFractionDigits: 1, maximumFractionDigits: 1) } MB
format-gb = { NUMBER($gb, minimumFractionDigits: 1, maximumFractionDigits: 1) } GB
fit-models-fits = Chạy được trên máy tính này
fit-models-too-large = Quá lớn cho máy tính này
fit-models-sized = { $size } · { $says }
fit-models-used-for = { $fits } · dùng cho { $kinds }
provider-form-models = { $count ->
   *[other] { NUMBER($count, useGrouping: "auto") } mô hình
  }
provider-form-listed = { $count ->
   *[other] Có { NUMBER($count, useGrouping: "auto") } mô hình
  } trong danh sách
provider-form-listed-not-all = { $count ->
   *[other] Có { NUMBER($count, useGrouping: "auto") } mô hình
  } trong danh sách; không tải được phần còn lại
provider-form-have = ; { NUMBER($count, useGrouping: "auto") } mô hình có “{ $part }”
coding-task-verdict-passed = Kết luận của người kiểm tra: đạt
coding-task-verdict-not-passed = Kết luận của người kiểm tra: không đạt
documents-words = { $count ->
   *[other] { NUMBER($count, useGrouping: "auto") } từ
  }
memories-known-by-everyone = Ai cũng biết
memories-known-by-these = { $names } biết
memories-known-by-nobody = Không ai biết
lore-tools-entries-changed-by-ai = { $count ->
   *[other] { $count } mục
  } được AI thay đổi
coding-failed-with-error = Thất bại: { $error }
coding-planner-doing = Người lập kế hoạch: { $what }
coding-step-doing = Bước { $begun } trên { $planned } · { $who }: { $what }
coding-worker = Người thực hiện { $number }
coding-plans = Lập kế hoạch các bước
coding-planned = { $steps ->
   *[other] Đã lập kế hoạch { $steps } bước
  }
coding-fixes = Sửa những gì người kiểm tra tìm thấy
coding-checks-step = Kiểm tra bước { $step }
coding-checks-all = Kiểm tra từng bước và chạy các bài kiểm thử
coding-verdict-tests = { $said } · { $tests }
coding-show-plan = Xem kế hoạch
coding-before-step = Trước bước { $step }
coding-before-fix = Trước khi sửa
coding-looking-at-folder = Đang xem thư mục
coding-looking-at = Đang xem { $target }
coding-reading = Đang đọc { $target }
coding-writing = Đang ghi { $target }
coding-running-command = Đang chạy: { $target }
coding-installing = Đang cài đặt: { $target }
coding-searching-web = Đang tìm trên web: { $target }
coding-files = { $files ->
   *[other] { $files } tệp
  }
coding-no-files-changed = Không có tệp nào thay đổi
coding-lines-files = { $lines } · { $files }
coding-output-cut-off = (Câu trả lời đã chạm giới hạn độ dài của mô hình.)
coding-output-plan = Kế hoạch:
coding-output-tests = Kiểm thử: { $command }
coding-output-refused = Bạn đã không cho phép việc này.
coding-output-cut-text = … (cắt ở { $kept } trên { $whole } ký tự)
coding-output-empty-folder = Thư mục trống.
coding-output-more = [thêm { $more }]
coding-output-wrote = Đã ghi { $size } vào { $path }.
coding-output-no-results = Không có kết quả cho “{ $query }”.
coding-output-exit-code = Mã thoát { $code }.
coding-output-stopped-after = Đã dừng sau { $seconds } giây.
coding-output-drive-refused = (Hộp cát không cho lệnh nào đọc ổ đĩa.)
messages-copy-refused = không được phép sao chép ở đây; hãy chọn văn bản rồi nhấn Ctrl+C
panel-book-persona = persona
panel-book-every-chat = mọi cuộc trò chuyện
stats-model = Mô hình
stats-response-time = Thời gian phản hồi
stats-context = Ngữ cảnh
stats-context-says = Đã dùng { $used } trên { $size } token · còn trống { $free }
documents-the-chat = cuộc trò chuyện
models-download-recommended = Tìm nhân vật theo nội dung của họ · tải { $size } · nên dùng
search-model-name = Tìm nhân vật theo nội dung của họ
models-downloading = { $name } · đang tải { $percent }%
models-on-this-computer = { $name } · Máy tính này{ $reading }
voice-setup-voice-download = Đọc to câu trả lời · { $name } ({ $about }) · tải { $size }
voice-setup-downloading = Đang tải { $percent }%
panel-persona-default = Dùng cho cuộc trò chuyện mới
panel-prompt-about = AI được đưa gì, và theo thứ tự nào
panel-prompt-cards = { $name } (của thẻ)
panel-prompt-default-cards = Mặc định (của thẻ)
panel-prompt-each-own = Của riêng từng nhân vật
panel-who-you-are-in-this-chat = Bạn là ai trong cuộc trò chuyện này
panel-use-in-this-chat = Dùng trong cuộc trò chuyện này
panel-click-a-reply = Nhấp vào một câu trả lời để xem nó đã dùng gì.
chat-translate-offer = Nhân vật này bằng { $name }. Dịch thẻ?
