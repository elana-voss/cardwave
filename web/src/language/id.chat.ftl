## card-block (card/card-block.ts)

card-block-text = { $madeBy } · { $under }

## coding (chat/coding.ts)

coding-the-team = Tim AI
coding-open-task = Buka tugas coding
coding-undo-all = Batalkan semua
coding-put-the-folder-back = Kembalikan folder seperti sebelum tugas?
coding-add-an-export-of = Tambahkan ekspor chat sebagai Markdown, beserta tesnya.
coding-c-users-you-projects =
    { $system ->
        [linux] /home/kamu/Proyek/app
       *[other] C:\Users\kamu\Proyek\app
    }
coding-start-a-coding-task = Mulai tugas pemrograman
coding-start = Mulai
coding-goal = Tujuan
coding-a-checkpoint-is-kept = Cardwave menyimpan salinan folder sebelum setiap langkah, jadi setiap langkah bisa dibatalkan.

## composer (chat/composer.ts)

composer-whoever-is-named-replies = Yang disebut namanya membalas
composer-the-character-named-in = Karakter yang disebut di pesan terbaru membalas, dan bila tidak ada yang disebut, salah satu yang lain secara acak.
composer-each-replies-in-turn = Bergiliran membalas
composer-the-characters-reply-one = Karakter membalas satu per satu, dalam urutan di panel samping.
composer-a-random-one-replies = Satu yang acak membalas
composer-one-of-the-characters = Salah satu karakter membalas secara acak, bukan yang terakhir berbicara.
composer-keep-replying-by-themselves = Karakter terus mengobrol sendiri
composer-write-for-me = Tuliskan untukku
composer-uses-what-you-typed = AI menulis pesanmu; yang kamu ketik menuntunnya dan tidak dikirim.
composer-improve = Perbaiki pesanku
composer-rewrites-what-you-typed = Menulis ulang yang kamu ketik
composer-attach-picture-or-document = Lampirkan gambar atau dokumen
composer-ai-draws-a-picture = AI menggambar sebuah gambar untuk chat; yang kamu ketik menuntunnya
composer-joins-this-chat = Karakter lain bergabung ke chat ini
composer-add-or-write = Lampirkan, atau biarkan AI menulis
composer-message = Pesan
composer-send = Kirim
composer-writing-your-message = Menulis pesanmu…
composer-who-replies = Siapa yang membalas: { $says }
composer-writes-every-reply = { $name } menulis setiap balasan.
composer-who-replies-group = Siapa yang membalas
composer-joined-the-chat = { $name } bergabung ke chat.
composer-message-improved = Pesan diperbaiki.
composer-message-written-for-you = Pesan ditulis untukmu.
composer-message-2 = Pesan untuk { $whom }
composer-replies = { $name } membalas
composer-remove-the-quote = Hapus kutipan
composer-write-a-message-to-go = Tulis pesan untuk menyertai kutipan

## dictate (chat/dictate.ts)

dictate-dictate = Dikte
mic-none = Mikrofon tidak ditemukan: colokkan satu, lalu coba lagi.
mic-not-allowed-desktop = Cardwave tidak boleh memakai mikrofon: izinkan di pengaturan privasi komputermu, di bagian Mikrofon.
mic-not-allowed-browser = Halaman ini tidak boleh memakai mikrofon: izinkan di pengaturan browser untuk situs ini.
mic-not-started = Mikrofon tidak bisa dinyalakan: tutup program lain yang memakainya, lalu coba lagi.
mic-not-offered = Browser tidak menyediakan mikrofon di alamat ini: pakai mikrofon di komputer tempat Cardwave berjalan.
dictate-dictation-failed = Dikte gagal: { $reason }. Coba lagi.
dictate-writing-what-was-said = Menulis yang diucapkan…
dictate-nothing-was-heard = Tidak ada yang terdengar.
dictate-stop-dictating = Hentikan dikte

## header (chat/header.ts)

header-chat-title = Judul chat
header-the-title-was-not = Judul tidak tersimpan: { $reason }. Coba lagi.
header-automatic = Otomatis
header-automatic-sub = Memilih salah satu mode di bawah dari apa yang kamu tulis
header-new-chat-with-these = Chat baru dengan karakter ini
header-new-chat-with = Chat baru dengan { $name }
header-add-to-favourites = Tambahkan ke Favorit
header-remove-from-favourites = Hapus dari Favorit
header-chat-options = Opsi chat
header-with = dengan { $join }

## messages (chat/messages.ts)

messages-ai = AI
messages-you-2 = Kamu
messages-writing = Menulis…
messages-message-and-the-after = Pesan itu dan { $after } setelahnya dihapus.
messages-message-deleted = Pesan dihapus.
messages-branch-from-here = Coba jalan lain dari sini
messages-edit-message = Sunting pesan
messages-quote = Kutip
messages-stop-reading = Berhenti membacakan
messages-read-aloud = Bacakan
messages-message-options = Opsi pesan
messages-previous-version = Versi sebelumnya
messages-next-version = Versi berikutnya
messages-write-again = Tulis ulang
messages-continue-reply = Lanjutkan balasan ini
messages-version-of = Versi { $at } dari { $count }
messages-delete-versions = Hapus, beserta semua versinya ({ $count })
messages-delete-version = Hapus versi ini
messages-continue-uses-what-you = Lanjutkan balasan ini · kata-kata di kolom mengarahkannya
messages-generate-reply = Buat balasan

## narration (narration.ts)

narration-show-pictures-from-the = Tampilkan gambar dari web
narration-a-picture-from-another = Gambar dari situs web lain disembunyikan: memuatnya memberi tahu situs web itu bahwa chat dibuka.
narration-you-can-change-this = Kamu dapat mengubahnya kapan saja di Pengaturan › Tampilan.

## panel (chat/panel.ts)

panel-in-trash = { " " }(di Sampah)
panel-remove-from-this-chat = Keluarkan dari chat ini
panel-chat-details = Detail chat
panel-in-trash-locked = Di Sampah: pulihkan chat untuk mengubahnya.
nodes-part = Sutradara cerita
nodes-dial = Kekuatan
nodes-dial-off = Mati
nodes-dial-gentle = Lembut
nodes-dial-balanced = Seimbang
nodes-dial-bold = Berani
nodes-dial-total-chaos = Kacau total
nodes-rhythm = Seberapa sering berjalan
nodes-rhythm-every1 = Setiap balasan
nodes-rhythm-every2 = Setiap 2 balasan
nodes-rhythm-every3 = Setiap 3 balasan
nodes-rhythm-every5 = Setiap 5 balasan
nodes-show = Tampilkan apa yang dilakukannya
nodes-none = Belum ada keadaan sutradara cerita: balasan berikutnya akan menyiapkannya.
nodes-turn = Giliran { $turn }
nodes-goal = Tujuan: { $goal }
nodes-phase = Fase: { $phase }
nodes-scene = Adegan: { $place }, { $time }; hadir: { $present }
nodes-characters = Karakter
nodes-pool = Kumpulan
nodes-node = { $kind } · peluang { $chance } · tunggu { $wait } · bertahan { $lifetime } · diam hingga { $quiet }
nodes-holds = berlaku sekarang
nodes-holds-not = tidak berlaku
nodes-record = Giliran itu
nodes-roll = Lemparan dengan kemungkinan { $likelihood } (laju { $rate }, tekanan { $pressure }): { $won ->
    [yes] menang
    [no] kalah
   *[other] { $won }
}
nodes-roll-second = Lemparan kedua dengan kemungkinan { $likelihood }: { $won ->
    [yes] menang
    [no] kalah
   *[other] { $won }
}
nodes-ready = Siap: { $nodes }
nodes-ready-none = Siap: tidak ada
nodes-drawn = Terpilih: { $node }
nodes-drawn-none = Terpilih: tidak ada
nodes-fired = Terpicu: { $nodes }
nodes-effects = { $node } mengubah: { $changes }
nodes-effects-none = { $node } tidak mengubah apa pun
nodes-effect-know = tahu { $topic }: { $value } (yakin { $sure })
nodes-effect-flag = penanda { $name }: { $value }
nodes-effect-event = log kejadian: { $line }
nodes-effect-goal = tujuan: { $goal }
nodes-effect-phase = fase: { $phase }
nodes-effect-scene = adegan berganti
nodes-phase-ended = Fase berakhir
nodes-scene-ended = Adegan berganti
nodes-follow-ups = Lanjutan masuk: { $nodes }
nodes-pushed-out = Tergeser: { $nodes }
nodes-not-applied = Tidak diterapkan: { $changes }
nodes-dropped-no-character = { $character } tidak ada di chat
nodes-dropped-locked = { $emotion } terkunci
nodes-dropped-flags-full = penanda { $name }: tidak ada tempat untuk penanda baru
nodes-block = Blok seperti dikirim
nodes-block-none = Tidak ada yang dikirim
nodes-answer = Jawaban sutradara
nodes-not-due = Tidak dijadwalkan di giliran ini
nodes-setup-run = Jalankan penyiapan
nodes-outcome = { $outcome ->
    [ran] Sudah berjalan
    [failed] Gagal: panggilan gagal
    [timed_out] Gagal: waktu habis
    [unreadable] Gagal: jawabannya tidak bisa dibaca
    [cut] Gagal: jawabannya terpotong
    [played_again] Diputar ulang: jawaban yang disimpan
   *[other] { $outcome }
}
nodes-unread = Mengapa tidak bisa dibaca: { $why ->
    [no_object] tidak memuat objek JSON
    [not_json] objeknya bukan JSON yang sah
   *[other] { $why }
}
nodes-verdict = { $verdict ->
    [mended] diperbaiki
    [refused] ditolak
    [dropped] dibuang
    [cut] dipotong
   *[other] { $verdict }
}
nodes-why = { $code ->
    [not_a_part] tidak ada jawaban yang memuat bagian ini
    [not_a_list] bukan daftar
    [not_a_text] bukan teks
    [not_true_or_false] bukan benar atau salah
    [not_an_object] bukan objek
    [unreadable] bentuknya tidak dapat dibaca
    [not_a_phase] bukan fase
    [not_a_time_of_day] bukan waktu dalam hari
    [not_in_pool] tidak ada node di kumpulan dengan nama ini
    [no_text] tidak punya teks
    [condition_not_a_text] syaratnya bukan teks
    [not_a_value] bukan nilai yang dapat diubah node
    [not_a_flag] bukan penanda chat atau karakter
    [unknown_name] menyebut sesuatu yang tidak dapat dibaca syarat mana pun
    [no_character] menyebut karakter yang tidak ada di chat
    [bad_name] nama terlalu panjang atau berisi tanda selain huruf, angka, dan garis bawah
    [condition_unreadable] syaratnya tidak dapat dibaca
    [usual_taken] tidak terbaca: nilai biasa diambil
    [limited] diatur ke batas terdekat, atau dinaikkan oleh aturan
    [unknown_word] kata yang bukan miliknya: nilai biasa diambil
    [name_missing_or_taken] namanya tidak ada atau sudah dipakai: diberi nama
    [scene_change_at_gentle] perubahan adegan, dihilangkan pada { nodes-dial-gentle }
    [over_follow_ups] melebihi batas lanjutan sebuah node
    [follow_up_of_follow_up] lanjutan di bawah lanjutan dari sebuah lanjutan
    [wrong_type] efek dengan jenis yang salah
   *[other] { $code }
}
nodes-left = { $why ->
    [over_count] melebihi jumlah node yang berlaku
    [over_drop] melebihi batas nama yang dibuang
    [not_asked] tidak diminta di jalankan ini
    [quoted] berisi tanda kutip
    [line_too_soon] sebuah baris ditampilkan di salah satu dari dua giliran sebelumnya
    [repeated] nama yang dibuang diberikan lagi
   *[other] { $why }
}
nodes-no-answer = Tidak ada yang disimpan
nodes-start-over = Mulai ulang
nodes-start-over-ask = Hapus keadaan sutradara cerita di setiap cabang chat ini? Ini tidak bisa dibatalkan.
panel-as-an-assistant = Kepribadian sebagai asisten
panel-kept-with-the-character = Disimpan bersama karakter, untuk setiap chat dengan karakter ini.
panel-memory = Memori
panel-move-up = Naikkan
panel-move-down = Turunkan
panel-in-speaking-order = Sesuai urutan bicara
panel-options-for = Opsi untuk { $name }
panel-user = { card-user-stand-in }
panel-new-persona = Persona baru…
panel-not-used-this-model = Tidak dipakai: model ini menentukan panjang balasannya sendiri
panel-not-used-while-a = Tidak dipakai selama AI memakai alat
panel-very-short = Sangat pendek
panel-short = Pendek
panel-medium = Sedang
panel-long = Panjang
panel-very-long = Sangat panjang
panel-pause-between-replies = Jeda antarbalasan
panel-seconds-when-they-reply = Dalam detik; hanya selama karakter mengobrol sendiri
panel-replies-in-a-row = Balasan berturut-turut
panel-by-themselves-then-they = Dengan sendirinya, lalu mereka berhenti
panel-reply-length = Panjang balasan
panel-small-tools-then-kept = AI boleh menulis program kecil sendiri untuk mencari atau menghitung sesuatu; program itu tetap bisa dipakai di setiap chat
panel-the-characters-bring-none = Para karakter tidak membawa lorebook.
panel-restore = Pulihkan
panel-put-back-2 = Kembalikan { $name }
panel-left-out = Tidak dipakai di chat ini
panel-in-trash-2 = Di Sampah
panel-used-in-last-reply = Dipakai di balasan terakhir
panel-used-in-this-reply = Dipakai di balasan ini
panel-memorized-from-last-reply = Diingat dari balasan terakhir
panel-memorized-from-this-reply = Diingat dari balasan ini
panel-tools-used = Alat yang dipakai
panel-lorebook-entries = Entri lorebook
panel-memories = Memori
panel-group-count = { $name } · { $count }
panel-show-all = Tampilkan semua
panel-show-fewer = Tampilkan lebih sedikit
panel-call-not-allowed = tidak diizinkan
panel-call-failed = gagal
panel-call-stopped = dihentikan
panel-tool-dice = Dadu
panel-tool-names = Nama untuk karakter baru
panel-tool-web-search = Pencarian web
panel-tool-read-web-page = Halaman web
panel-tool-list-files = Daftar file
panel-tool-read-file = Baca file
panel-tool-write-file = Tulis file
panel-tool-run-command = Jalankan perintah
panel-tool-coding-task = Tugas pemrograman
panel-tool-make-picture = Buat gambar
panel-tool-make-tool = Buat alat
panel-tool-cardwave = Cardwave
panel-tool-cardwave-help = Bantuan Cardwave
panel-this-character-has-no = Karakter ini tidak punya gambar.
panel-show-portrait = Tampilkan gambar karakter
panel-add-lorebook-to-chat = Tambahkan lorebook ke chat ini
panel-portrait-beside = Di samping chat
panel-remove-from-this-chat-2 = Keluarkan { $name } dari chat ini
panel-remove-lorebook-from-this = Keluarkan lorebook { $name } dari chat ini

## pictures (chat/pictures.ts)

pictures-open-the-picture = Buka gambar
pictures-change-prompt = Edit deskripsi
pictures-save-picture = Simpan gambar
pictures-picture-options = Opsi gambar
pictures-prompt = Deskripsi
pictures-make-again = Buat lagi

## split (chat/split.ts)

split-open-card-page = Buka halaman karakter
split-hide-card-editor = Sembunyikan halaman karakter
split-card-editor = Halaman karakter
split-changes-are-used-from = Perubahan dipakai mulai balasan berikutnya
split-this-card-is-in = Karakter ini ada di Sampah.

## stats (chat/stats.ts)

stats-chat-history = Pesan sebelumnya
stats-story-director = Sutradara cerita
stats-reply-statistics = Tentang balasan ini
stats-context-used = Seberapa banyak dari yang bisa dibaca AI sudah terpakai
stats-sent-to-the-ai = Dikirim ke AI · { $count } token
stats-in-all = Seluruhnya { $seconds }
stats-to-the-first-word = { $seconds } sampai kata pertama · { $all }

## talk (chat/talk.ts)

talk-the-characters-stopped-after = Karakter berhenti setelah { $asked } balasan.
talk-go-on = Lanjutkan

## title (chat-title.ts)

title-new-chat = Chat baru

## chat (companion/chat.ts)

chat-open-in-cardwave = Buka di Cardwave
chat-compact-chat = Mengobrol dengan pendampingmu
chat-read-replies-aloud = Bacakan balasan
chat-reading-start = Pesan sebelumnya tidak lagi dikirim ke AI
chat-no-voice = Belum ada suara yang disiapkan: pilih satu di Pengaturan › Suara
chat-the-card-has-no = Kartu ini tidak punya karakter untuk diajak mengobrol. Pilih yang lain dengan Ganti karakter.
chat-message = Pesan untuk { $name }

## main (companion/main.ts)

main-open-chat = Buka chat
main-figure-hint = Klik dua kali untuk mengobrol, klik kanan untuk lainnya
main-walk-around = Berjalan-jalan
main-sit-still = Duduk diam
main-change-character = Ganti karakter
main-hide-until-tomorrow = Sembunyikan sampai besok
main-quit-companion = Tutup pendamping

## dialogs (dialogs.ts)

dialogs-folder-on-this-computer = Folder di komputer ini

## dom (dom.ts)

dom-text = { $name }: { $reason }
dom-keep-all = Simpan semua perubahan
dom-chosen-by-you = Dipilih olehmu
dom-address-copied = Alamat disalin.
dom-the-browser-did-not = menyalin tidak diizinkan di sini; pilih teksnya lalu tekan Ctrl+C

## edit-form (edit-form.ts)

edit-form-from-to = Dari { $least } sampai { $most }
edit-form-a-whole-number-from = Bilangan bulat mulai { $least }

## load (figures/load.ts)

load-this-figure-has-no = Cardwave tidak dapat menggerakkan figur ini. Figur yang dibuat untuk Mixamo, VRChat, Unity, atau Ready Player Me bisa.

## format (format.ts)

format-today = Hari ini
format-comma = { ", " }
format-day-at = { $day }, { $time }
format-yesterday = Kemarin
format-kb = { $kb } KB
format-seconds = { $seconds } dtk

## downloaded (models/downloaded.ts)

downloaded-set-up = Siapkan
downloaded-text = { $action } { $toLowerCase }
downloaded-local = Di komputer ini

## fit-models (models/fit-models.ts)

fit-models-cancel = Batalkan { $name }
fit-models-download = Unduh { $name }
fit-models-model-menu-delete = Menu model: hapus { $name }
fit-models-delete-this-model = Hapus model ini dari komputer ini? Ini mengosongkan { $size }.
fit-models-gb-of-memory = RAM { $round } GB · { $folder }
fit-models-downloading = { $fits } · mengunduh { $percent }%
fit-models-downloaded = { $fits } · sudah diunduh
fit-models-model-deleted = Model “{ $name }” dihapus.

## images-setup (models/images-setup.ts)

images-setup-image-model = Model gambar
images-not-set-up = Gambar karaktermu · belum diatur

## kinds (models/kinds.ts)

kinds-chat-model = Model chat
kinds-models-from-all-your = Model dari semua penyediamu yang menulis teks. Yang kamu pilih menulis chat, dari penyedia mana pun asalnya.
kinds-models-from-all-your-2 = Model dari semua penyediamu yang menulis teks. Yang kamu pilih menjadi model pembantu, dari penyedia mana pun asalnya.
kinds-models-from-all-your-edits = Model dari semua penyediamu yang menulis teks. Yang kamu pilih menjadi model penyunting, dari penyedia mana pun asalnya.
kinds-images-model = Model gambar
kinds-models-from-all-your-3 = Model dari semua penyediamu yang membuat gambar. Yang kamu pilih membuat gambarnya, dari penyedia mana pun asalnya.
kinds-search-model = Model pencarian
kinds-models-on-this-computer = Model di komputer ini dan dari semua penyediamu yang menemukan teks menurut maknanya. Yang kamu pilih melakukan pencarian, dari mana pun asalnya.
kinds-models-on-this-computer-2 = Model di komputer ini dan dari semua penyediamu yang membacakan pesan. Yang kamu pilih membacakan pesannya, dari mana pun asalnya.
kinds-loading-models = Memuat model…
kinds-couldnt-load-the-models = Tidak dapat memuat model.
kinds-search-the-models = Cari model
kinds-use-this-model = Pakai model ini
kinds-model = Model
kinds-type-unknown = Belum tentu bisa melakukannya
kinds-this-computer = Program di komputer ini
kinds-asking-the-provider = Menanyai penyedia…
kinds-own-on-this-computer = { $own } · di komputer ini
kinds-none-of-the-kind = Tidak ada penyediamu yang punya model untuk ini.

## language-line (models/language-line.ts, settings/app-language.ts)

language-line-taken-from-this-computer = Sama dengan komputer ini sampai kamu memilih yang lain
language-line-follows-the-app = Mengikuti bahasa aplikasi sampai kamu mengubahnya

## models-group (models/models-group.ts)

models-group-not-configured = Belum disiapkan
models-group-no-longer-offered = Penyedia kamu tidak lagi menawarkan model ini: pilih yang lain.

## provider-form (models/provider-form.ts)

provider-form-a-key-is-saved = Sebuah kunci tersimpan
provider-form-asking-the-provider-for = Meminta daftar model kepada penyedia…
provider-form-the-provider-lists-no = Penyedia tidak mencantumkan model. Ketik nama model persis seperti yang tertulis di situs penyedia.
provider-form-no-image-models = Penyedia tidak mencantumkan model yang membuat gambar. Ketik nama model persis seperti yang tertulis di situs penyedia.
provider-form-text = { $action } { $what }
provider-form-test-passed = { " " }· tes lulus
provider-form-testing = { " " }· menguji…
provider-form-is-saved = ····{ $key_end } tersimpan
provider-form-or-type-the-models = { $listedCount }{ $have }. Atau ketik nama model persis seperti yang tertulis di situs penyedia.
provider-form-test-failed = Tes gagal: { $failed }. Periksa kunci dan alamatnya.
provider-form-test-failed-own = Tes gagal: { $failed }. Pilih model lain, atau unduh model ini lagi.

## search-setup (models/search-setup.ts)

search-setup-not-downloaded = Belum diunduh
search-setup-ready = Siap
search-setup-on-this-computer-download = { $name } · di komputer ini · unduhan { $bytes }
search-setup-the-librarys-search-then = Pencarian pustaka lalu menemukan karakter menurut isinya, tidak hanya menurut kata-katanya.
search-setup-reading-left = { " " }· membaca, sisa { $left }
search-setup-reading-left-2 = Membaca · sisa { $left }

## find (shell/find.ts)

find-pages = Halaman
find-messages = Pesan
find-page = Halaman

## search-panel (shell/search-panel.ts)

search-panel-nothing-found-for = Tidak ada yang ditemukan untuk “{ $asked }”.
search-panel-show-all = Tampilkan semua { $count }
search-panel-open-in-a-new = Buka di tab baru
search-panel-what = Karakter, obrolan dan pesannya, lorebook, memori, dokumen, dan halaman

## advanced (views/advanced.ts)

advanced-sillytavern-v3 = SillyTavern V3
advanced-ccv4 = Character Card V4

## chat (views/chat.ts)

chat-your-next-message-starts = Pesanmu berikutnya mencoba jalan lain dari pesan yang ditandai.{ " " }
chat-this-chat-is-in = Chat ini ada di Sampah. Pulihkan untuk lanjut menulis.
chat-hide-side-panel = Sembunyikan panel samping
chat-show-side-panel = Tampilkan panel samping
chat-show-card-editor = Tampilkan halaman karakter
chat-set-up-a-model = Siapkan model
chat-the-characters-keep-replying = Karakter terus membalas sendiri: { $asked } dari { $talk_replies } balasan.{ " " }

## chats (views/chats.ts)

chats-last-message = Pesan terakhir
chats-date-started = Tanggal dimulai
chats-no-chats-yet = Belum ada chat.
chats-search-chats = Cari chat
chats-couldnt-load = Chat-mu tidak bisa dimuat.
chats-chat-character-or-card = Cari chat atau karakter
chats-with = dengan { $others }
chats-from = di Karakter sebagai { $join }
chats-select = Pilih
chats-select-chats = Pilih chat
chats-selected = { $count ->
   *[other] { $count } dipilih
}
chats-select-all = Pilih semua
chats-select-none = Jangan pilih satu pun
chats-select-first = Pilih chat dulu
chats-done-archived = { $count ->
   *[other] { $count } chat diarsipkan.
}
chats-done-unarchived = { $count ->
   *[other] { $count } chat dikeluarkan dari arsip.
}
chats-done-trashed = { $count ->
   *[other] { $count } chat dipindahkan ke Sampah.
}

## coding-task (views/coding-task.ts)

coding-task-checkpoints = Titik batal
coding-task-put-the-folder-back = Kembalikan folder ke { $toLowerCase }?
coding-task-none-yet = Belum ada
coding-task-changed-files = Berkas yang diubah
coding-task-text = { " " }· { $stepSays }
coding-task-team-started = { $folder } · tim { $team } · dimulai { $format } ·{ " " }
coding-task-steps = Langkah
coding-task-undone = { $detail } · dibatalkan

## documents (views/documents.ts)

documents-no-documents-yet-a = Belum ada dokumen. Tambahkan di sini, atau lampirkan di chat.
documents-needs-an-owner = Dokumen milik sebuah karakter atau chat. Buat salah satunya dulu.
documents-what-they-are = AI membaca file ini saat menjawab: milik karakter di setiap chat dengannya, milik chat di chat itu.
documents-found-by-meaning-once = AI menemukan bagian yang tepat menurut makna setelah Pencarian disiapkan.
documents-set-up-search = Siapkan Pencarian di Pengaturan
documents-no-document-found = Tidak ada dokumen yang ditemukan.
documents-search-documents = Cari dokumen
documents-name-chat-or-character = Nama, chat, atau karakter
documents-document-deleted = Dokumen dihapus.
documents-for-the-character = Untuk karakter{ " " }
documents-for-the-chat = Untuk chat{ " " }

## memories (views/memories.ts)

memories-nothing-remembered-yet = Belum ada yang diingat.
memories-come-from-chats = Memori berasal dari chat kamu: setiap 20 pesan, Cardwave menyimpan apa yang perlu diingat setiap karakter. Kamu bisa mengubah atau menghapusnya di sini.
memories-no-memory-found = Tidak ada memori yang ditemukan.
memories-search-memories = Cari memori
memories-text-chat-or-character = Teks, chat, atau karakter
memories-known-by = Diketahui oleh
memories-known-by-hint = Siapa di chat yang tahu ini dan bisa menyebutnya.
memories-you = kamu
memories-you-alone = Kamu
memories-edit-memory = Sunting memori
memories-memory-deleted = Memori dihapus.
memories-from-the-chat = { " " }· Dari chat{ " " }
memories-from-your-chat-with = { " " }· Dari chat kamu dengan{ " " }
memories-because = karena { $end }
memories-so = jadi { $end }

## dictation-setup (voice/dictation-setup.ts)

dictation-setup-on-this-computers-graphics = { $name } · di kartu grafis komputer ini · { $bytes }
dictation-setup-the-microphone-beside-the = Mikrofon di samping kolom pesan lalu menuliskan apa yang kamu ucapkan, dalam bahasa Indonesia, Inggris, dan bahasa lain. Ucapanmu tetap di komputer ini.

## make-voice (voice/make-voice.ts)

make-voice-my-voice = Suaraku
make-voice-make-voice = Buat suara
make-voice-choose-a-file = Pilih berkas
make-voice-record = Rekam
make-voice-play-back = Putar ulang
make-voice-record-again = Rekam lagi
make-voice-the-recording-is-too = Rekamannya terlalu pendek: paling sedikit { $SHORTEST } detik.
make-voice-cardwave-cant-read-choose = Cardwave tidak dapat membaca “{ $name }”. Pilih berkas WAV atau MP3.
make-voice-recording = Rekaman
make-voice-a-short-recording-of = Rekaman pendek satu orang yang berbicara dengan jelas: 10 sampai { $LONGEST } detik. WAV atau MP3.
make-voice-consent = Pakai hanya suaramu sendiri, atau suara orang yang dengan tegas setuju suaranya ditiru.
make-voice-give-the-voice-a = Beri nama suaranya.

## voice-setup (voice/voice-setup.ts)

voice-setup-made-from-your-recording = Dibuat dari rekamanmu
voice-setup-on-this-computer-download = Di komputer ini · unduhan { $bytes }
voice-setup-play-a-sample-of = Putar contoh { $name }
voice-setup-stop-the-sample-of = Hentikan contoh { $name }
voice-setup-messages-are-read-aloud = Pesan dibacakan dalam bahasa Inggris, di komputer ini.
voice-setup-use-this-voice = Pakai suara ini
voice-setup-hello-im-this-is = Halo, aku { $name }. Beginilah pesanmu terdengar saat dibacakan.

## voice (voice/voice.ts)

voice-the-voice-stopped-answering = Suaranya berhenti merespons. Coba lagi, atau pilih suara lain di Pengaturan › Suara.
voice-this-window-cannot-play = Jendela ini tidak bisa memutar suara: { $reason }. Periksa keluaran suara perangkat ini.

## Written by hand: plurals, conditions and numbers

client-backup-failed = Cadangan tidak bisa dibuat. Pastikan folder itu bisa ditulisi, lalu coba lagi.
composer-tokens-of = { NUMBER($used, useGrouping: "auto") } dari { NUMBER($size, useGrouping: "auto") } token
header-chat = Chat
header-chat-archived = Chat diarsipkan.
header-chat-unarchived = Chat kembali dari arsip.
messages-tokens = { $count ->
   *[other] { NUMBER($count, useGrouping: "auto") } token
  }
dom-texts-changed-by-ai = { $count ->
   *[other] { $count } teks
  } diubah oleh AI
format-days-ago = { $count ->
   *[other] { $count } hari lalu
  }
format-weeks-ago = { $count ->
   *[other] { $count } minggu lalu
  }
format-months-ago = { $count ->
   *[other] { $count } bulan lalu
  }
format-years-ago = { $count ->
   *[other] { $count } tahun lalu
  }
format-mb = { NUMBER($mb, minimumFractionDigits: 1, maximumFractionDigits: 1) } MB
format-gb = { NUMBER($gb, minimumFractionDigits: 1, maximumFractionDigits: 1) } GB
fit-models-fits = Berjalan di komputer ini
fit-models-too-large = Terlalu besar untuk komputer ini
fit-models-sized = { $size } · { $says }
fit-models-used-for = { $fits } · dipakai untuk { $kinds }
provider-form-models = { $count ->
   *[other] { NUMBER($count, useGrouping: "auto") } model
  }
provider-form-listed = { $count ->
   *[other] { NUMBER($count, useGrouping: "auto") } model
  } tercantum
provider-form-listed-not-all = { $count ->
   *[other] { NUMBER($count, useGrouping: "auto") } model
  } tercantum; sisanya tidak dapat dimuat
provider-form-have = ; { NUMBER($count, useGrouping: "auto") } mengandung “{ $part }”
coding-task-verdict-passed = Putusan auditor: lulus
coding-task-verdict-not-passed = Putusan auditor: tidak lulus
documents-words = { $count ->
   *[other] { NUMBER($count, useGrouping: "auto") } kata
  }
memories-known-by-everyone = Diketahui semua orang
memories-known-by-these = Diketahui oleh { $names }
memories-known-by-nobody = Tidak diketahui siapa pun
lore-tools-entries-changed-by-ai = { $count ->
   *[other] { $count } entri
  } diubah oleh AI
coding-failed-with-error = Gagal: { $error }
coding-planner-doing = Perencana: { $what }
coding-step-doing = Langkah { $begun } dari { $planned } · { $who }: { $what }
coding-worker = Pekerja { $number }
coding-plans = Merencanakan langkah-langkah
coding-planned = { $steps ->
   *[other] { $steps } langkah direncanakan
  }
coding-fixes = Memperbaiki temuan auditor
coding-checks-step = Memeriksa langkah { $step }
coding-checks-all = Memeriksa setiap langkah dan menjalankan tes
coding-verdict-tests = { $said } · { $tests }
coding-show-plan = Tampilkan rencana
coding-before-step = Sebelum langkah { $step }
coding-before-fix = Sebelum perbaikan
coding-looking-at-folder = Melihat folder
coding-looking-at = Melihat { $target }
coding-reading = Membaca { $target }
coding-writing = Menulis { $target }
coding-running-command = Menjalankan: { $target }
coding-installing = Memasang: { $target }
coding-searching-web = Mencari di web: { $target }
coding-files = { $files ->
   *[other] { $files } berkas
  }
coding-no-files-changed = Tidak ada berkas yang diubah
coding-lines-files = { $lines } · { $files }
coding-output-cut-off = (Balasan mencapai batas panjang model.)
coding-output-plan = Rencananya:
coding-output-tests = Tes: { $command }
coding-output-refused = Kamu tidak mengizinkannya.
coding-output-cut-text = … (dipotong di { $kept } dari { $whole } karakter)
coding-output-empty-folder = Folder ini kosong.
coding-output-more = [{ $more } lagi]
coding-output-wrote = Menulis { $size } ke { $path }.
coding-output-no-results = Tidak ada hasil untuk “{ $query }”.
coding-output-exit-code = Kode keluar { $code }.
coding-output-stopped-after = Dihentikan setelah { $seconds } dtk.
coding-output-drive-refused = (Sandbox tidak mengizinkan perintah apa pun membaca drive.)
messages-copy-refused = menyalin tidak diizinkan di sini; pilih teksnya lalu tekan Ctrl+C
panel-book-persona = persona
panel-book-every-chat = setiap chat
stats-model = Model
stats-response-time = Waktu respons
stats-context = Konteks
stats-context-says = { $used } dari { $size } token terpakai · { $free } tersisa
documents-the-chat = chat
models-download-recommended = Menemukan karakter menurut isinya · unduhan { $size } · disarankan
search-model-name = Menemukan karakter menurut isinya
models-downloading = { $name } · mengunduh { $percent }%
models-on-this-computer = { $name } · Komputer ini{ $reading }
voice-setup-voice-download = Membacakan balasan · { $name } ({ $about }) · unduhan { $size }
voice-setup-downloading = Mengunduh { $percent }%
panel-persona-default = Dipakai untuk chat baru
panel-prompt-about = Apa yang diberikan kepada AI, dan dalam urutan apa
panel-prompt-cards = { $name } (milik kartu)
panel-prompt-default-cards = Bawaan (milik kartu)
panel-prompt-each-own = Milik tiap karakter
panel-who-you-are-in-this-chat = Siapa kamu di chat ini
panel-use-in-this-chat = Pakai di chat ini
panel-click-a-reply = Klik sebuah balasan untuk melihat apa yang dipakainya.
chat-translate-offer = Karakter ini dalam bahasa { $name }. Terjemahkan kartunya?
