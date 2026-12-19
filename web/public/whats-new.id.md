# 0.5.2

Tampilan yang lebih tenang untuk teks sebuah kartu, dan perbaikan.

- Teks sebuah kartu berdiri di atas latar yang lembut, tanpa garis tepi atau garis pemisah di antaranya, di Etalase, Rincian, halaman karakter di samping chat, dan terjemahan. Teks yang kamu tulis hanya punya satu lingkaran di sekelilingnya.
- Di Downtempo, Outrun, dan Retrowave, kolom yang kamu tulis tidak lagi menampilkan dua bingkai.
- Retrowave memakai font biasa aplikasi di mana saja, dan pohon palemnya tidak lagi terpotong.
- Di samping chat, halaman karakter tidak lagi menampilkan "Mulai chat dengan pesan ini"; halaman karakter itu sendiri tetap memilikinya.
- Etalase menampilkan token sebuah kartu dan hari kartu itu diedit, masing-masing di barisnya sendiri.
- Di Rincian, panel Kolom dan tombolnya tetap ada selama terjemahan ditampilkan.
- Kata panjang di judul atau daftar tidak lagi keluar dari teksnya.

# 0.5.1

Perbaikan untuk kesalahan yang ditemukan setelah 0.5.0.

- "Tema aplikasi" dan "Warna pesan chat" di menu Tampilan tetap berada di dalam jendela yang sempit.
- Kembali atau maju ke kartu, lorebook, atau chat yang ditampilkan tab lain kini berpindah ke tab itu.
- Menu klik kanan tertutup saat kamu kembali, maju, atau berpindah tab.
- Menghapus chat yang terbuka dari bilah samping, atau lorebook di editornya, mempertahankan pemberitahuan "dipindahkan ke Sampah" beserta Urungkan-nya.
- Prompt yang diubah, ditambah, atau dihapus di jendela lain langsung tampil; entri prompt yang dihapus lalu dikembalikan dengan Urungkan tetap menyimpan versi sebelumnya.
- Setelah jendela lain menambah atau menghapus bagian sebuah kartu, "Terjemahkan dari [bahasa]" dan alat untuk seluruh kartu bekerja pada teks yang benar.
- Unduhan model yang terputus tepat di akhir tidak lagi mulai ulang dari awal.
- Saat suara dihapus, membacakan tidak lagi bisa dimulai di tengah jalan; bila sebuah berkas tidak bisa dihapus, Cardwave memberi tahu, dan Hapus sekali lagi menyelesaikannya.
- Daftar nama memakai pemisah bahasamu.

# 0.5.0

Preset SillyTavern dapat diimpor sebagai prompt, kartu karakter dalam bahasa lain dapat diterjemahkan saat chat dibuka, dan karakter yang dibuat bersama mengikuti lebih banyak aturan penulisan.

- Pustaka › Prompt mencantumkan prompt. "Impor preset SillyTavern" di Buat membaca berkas preset, beberapa sekaligus. Entri sebuah prompt dapat dinyalakan atau dimatikan, dipindahkan, diedit, ditambah, dan dihapus. "Default" tidak dapat diubah; duplikasi untuk membuat prompt sendiri.
- Sebuah kartu dapat memiliki prompt sendiri, dan sebuah chat dapat memilih satu di panel sampingnya. Setiap kartu tanpa prompt sendiri memakai Default.
- Jika kartu karakter dalam bahasa selain bahasa Cardwave, chat menampilkan "Karakter ini dalam bahasa [bahasa]. Terjemahkan kartunya?" dengan "Terjemahkan" dan "Jangan sekarang".
- "Buat karakter bersama" menulis dengan lebih banyak aturan penulisan dan memeriksa setiap sapaan: apa yang dibuatnya kamu lakukan, lihat, rasakan, atau katakan. Kartu permainan yang pendek tidak lagi dikirim untuk diperbaiki karena panjangnya.
- Pengaturan › Suara membaca dengan model Pocket TTS Kyutai yang lebih baru untuk bahasa Inggris, Prancis, Jerman, Italia, Portugis, dan Spanyol. Saat membuat suara dari rekaman, ada pengingat untuk hanya memakai suara yang boleh disalin.
- Pengaturan › Alat punya "Nama per balasan" dan "Kirim tag nama ke AI" untuk alat nama.
- Jika pembaruan tidak dapat membuka datamu, Cardwave memberi tahu versi mana yang harus dipasang lebih dulu. "Tetap perbarui" membiarkan datamu di komputer, tidak tersentuh.
- Akun › Berbagi memberi tahu bila perangkat lain mengakses Cardwave tanpa enkripsi.
- Banyak kesalahan kecil diperbaiki.

# 0.4.2

Entri lorebook bisa dirahasiakan dari beberapa karakter, dan model penyunting bisa merapikan balasan karakter sebelum ditampilkan.

- "Pengaturan lain" pada entri lorebook punya "Diketahui oleh": hanya karakter yang kamu sebutkan di sana yang mengenal entri itu. Bila dikosongkan, semua mengenalnya.
- "Bahasa yang lebih rapi" di Pengaturan › Lanjutan membuat model penyunting memangkas bagian yang longgar dari balasan karakter dalam roleplay sebelum ditampilkan.
- "Top K" dan "Min P" di Pengaturan › Lanjutan, untuk model di Komputer ini.
- Jendela pendamping menampilkan Hentikan sebagai ganti Kirim selama balasan ditulis.
- "Dipakai di balasan ini" menampilkan entri lorebook, memori, dan alat dalam kelompok; kelompok yang panjang menampilkan tiga yang pertama, dan "Tampilkan semua" membuka sisanya.
- Bila Windows masih memblokir perangkat lain, Akun › Berbagi menyebutkan di mana mengizinkan Cardwave di Windows Firewall.
- Di Linux, folder yang pernah ditulisi perintah suatu tugas pemrograman tetap tertutup bagi perintah proyek lain setelah cache dibersihkan.
- Banyak kesalahan kecil diperbaiki.

# 0.4.1

Balasan dimulai lebih cepat dan berakhir semestinya, dan perintah dalam tugas pemrograman dipisahkan lebih ketat.

- Balasan tidak lagi menunggu daftar model dimuat, yang dulu bisa menahan balasan pertama pada suatu hari.
- Balasan yang terpotong di batas panjangnya tidak lagi kehilangan akhir sebuah ucapan atau kalimat utuh terakhirnya. Bila saat dilanjutkan tidak ada lagi yang datang, balasan tetap seperti semula.
- Di Pengaturan, Pencarian menyebutkan berapa yang masih harus dibaca sampai semuanya terbaca, dan baru setelah itu bahwa ia siap.
- "Kutip" mengambil teks yang kamu tandai, dan kutipan yang menunggu ikut hilang bersama chatnya.
- Dalam tugas pemrograman, langkah yang balasannya terpotong, tidak terbaca, atau ditolak tidak lagi dihitung selesai.
- Yang ditulis perintah suatu tugas pemrograman tidak lagi membuka folder apa pun bagi perintah proyek lain.
- Di Linux, menghentikan perintah suatu tugas pemrograman mengakhiri semua yang dimulainya, dan program dari paket npm dengan scope bisa berjalan.
- Halaman web dibaca dengan sel tabel yang terpisah, indentasi kodenya, dan judulnya yang benar.
- Bila penyedia menolak mematikan proses berpikir, tingkat yang kamu pilih tetap berlaku.
- Di Linux, Cardwave memberitahumu saat penyimpanan kata sandi komputermu tidak bisa dijangkau.
- Banyak kesalahan kecil diperbaiki.

# 0.4.0

Balasan dibacakan dengan dua suara, komputermu memberitahu saat balasan sudah siap, dan pencarian menemukan kata-kata di chatmu.

- Bacakan kini memakai dua suara: ucapan karakter dengan suaranya sendiri, selebihnya dengan suara bawaan. Karakter tanpa suara otomatis mendapat suara yang cocok; pilih suara lain di halaman Suara, di bawah "Suara karakter".
- Saat kamu berada di program lain, komputermu memberitahu ketika balasan sudah siap atau gagal, atau ketika sebuah alat menunggu izinmu. "Notifikasi" di Pengaturan mematikannya.
- Daftar chat menampilkan tiga titik abu-abu pada chat yang balasannya sedang ditulis, dan satu titik biru sampai kamu membuka balasan barunya.
- Pencarian (Ctrl+K) kini juga menemukan kata di pesan-pesan chatmu, di bawah "Pesan".
- Di halaman Chat, "Pilih" mengarsipkan beberapa chat sekaligus atau memindahkannya ke Sampah.
- Baru di menu pesan: "Kutip" membawanya ke pesanmu berikutnya.
- Halaman karakter menampilkan gambar dari semua chatnya, dengan filter per chat. Gambar terbuka besar, dengan panah dan tautan ke chatnya.
- Baru di menu karakter: "Bermain sebagai karakter ini" menjadikannya salah satu personamu.
- Di bawah "Dipakai di balasan ini", panel samping chat kini juga mencantumkan memori yang dipakai sebuah balasan, dan di bawahnya apa yang diingat dari balasan itu.
- Model chat yang tidak bisa melihat gambar kini mendapat deskripsi setiap gambar, dan di chat yang lebih panjang gambar lama dikirim sebagai deskripsi singkat, yang menghemat token. Penyiapan memilih model pembantu yang bisa melihat gambar jika penyediamu punya yang murah.
- Claude dengan kunci Anthropic milikmu kini punya tingkat berpikir, prompt caching, dan alat, dan kata-katanya muncul selagi ditulis.
- Token sebuah balasan kini adalah hitungan penyediamu sendiri, dan chat menyesuaikan pesan lamanya dengan itu. Di chat panjang dengan panel samping terbuka, baris "Pesan sebelumnya tidak lagi dikirim ke AI" menunjukkan dari mana AI mulai membaca.
- Akun › Berbagi menampilkan kode QR untuk dipindai dengan ponselmu, dan memberitahu ketika Windows Firewall memblokir perangkat lain: "Izinkan di jaringan ini" mengizinkannya masuk.
- "Nama untuk karakter baru" punya daftar yang lebih besar, tidak pernah memberi nama yang sudah ada di chat, dan melewatkan nama yang kamu isi di "Nama yang dikecualikan" di Pengaturan › Lanjutan.
- Setiap tombol dan baris menu yang abu-abu menjelaskan alasannya, dan "Salin" di Tentang Cardwave menyalin versinya.

# 0.3.3

Cardwave kini tahu berapa banyak yang dibaca setiap AI sekaligus, dan kamu bisa memilih seberapa banyak AI berpikir serta mewarnai chatmu.

- Di Pengaturan › Penyedia, model yang bisa berpikir lebih banyak atau lebih sedikit kini menawarkan Mati, Ringan, Normal, atau Mendalam, diingat untuk setiap model. Jika penyedia tidak bisa mematikan pemikiran untuk sebuah model, Cardwave memberitahumu.
- Baru di menu tampilan: "Warna pesan chat" (Mati, Terang, atau Gelap) menampilkan ucapan dalam tanda kutip, huruf miring, huruf tebal, tautan, dan kode dengan warnanya sendiri, di chat karakter dan di pendamping.
- Balasan yang terpotong di batas panjangnya kini berakhir di kalimat utuh terakhirnya. Balasan yang berhenti di batas AI sendiri disimpan apa adanya, dengan garis abu-abu di bawahnya yang menyatakannya, dan "Lanjutkan balasan ini" melanjutkan dari kata terakhirnya.
- Saat model pembantu tidak bisa menjaga memori chat, chat memberitahumu alasannya.
- Chat panjang dengan model Claude lewat OpenRouter atau NanoGPT lebih murah dan menjawab lebih cepat, berkat prompt caching.
- Di tugas pemrograman, baris setiap langkah memakai bahasamu, dan halaman web dibaca dengan lebih akurat.
- Setiap balasan pas dengan yang bisa dibaca modelnya. Cardwave mengambil ukurannya dari daftar model bawaannya, atau menanyakannya langsung ke AI di komputermu (LM Studio, Ollama, atau KoboldCpp) atau jaringan lokalmu. Sebelumnya, setiap model diberi 128.000 token.
- Obrolan panjang dengan model yang membaca lebih banyak kini menyimpan lebih banyak riwayatnya.
- Jika ukuran sebuah AI tidak diketahui, balasannya memberitahumu, dan kamu mengaturnya sekali sebagai ukuran konteks di Pengaturan › Lanjutan. Sampai saat itu tidak ada yang dikirim.
- Ukuran konteks di Pengaturan › Lanjutan kini membatasi apa yang dikirim ke model mana pun.

# 0.3.2

Wajah pendamping jadi hidup, dan ia menanggapi sentuhanmu.

- Figur 3D dengan bentuk wajah berkedip, menatapmu, dan menunjukkan perasaan dan suaranya di wajahnya, untuk VRM, GLB, dan FBX.
- Tanpa suara, bibir pendamping tetap bergerak selama balasan masuk.
- Klik kepala pendamping, tangannya, atau bagian tubuh lain: ia terkejut, dan karakternya menjawab di gelembung bicaranya. Klik ganda tetap membuka obrolan.
- Di setiap ukuran, pendamping berdiri, berbaring, dan berjalan dengan kaki di tepi bawah jendela, dan tidak lagi tergelincir saat berjalan.
- Figur VRM yang kamu tambahkan menyebut pembuatnya.
- Panel samping obrolan mencantumkan setiap alat yang dipakai sebuah balasan, di bawah "Dipakai di balasan ini".
- Baru di Pengaturan › Lanjutan › Alat untuk AI: "Nama untuk karakter baru" membuat AI mengambil nama setiap karakter baru dari daftar besar yang cocok dengan budaya, zaman, dan genre.

# 0.3.1

Perbaikan kecil untuk Linux.

- Jika fitur membacakan tidak bisa dimulai di Linux, Cardwave sekarang memintamu memasangnya ulang, bukan meminta komponen Microsoft yang tidak ada di Linux.

# 0.3.0

Cardwave di Linux.

- Cardwave berjalan di Linux: halaman rilis menyediakan AppImage, yang berjalan di sebagian besar komputer Linux, dan .deb, yang terpasang di Ubuntu dan Debian.
- Di Linux juga, wajah dicari di kartu grafismu, mikrofon berfungsi di jendela Cardwave, dan alat pemrograman AI menjalankan perintah.
- Perbaikan kecil: tombol di bagian atas halaman muat di jendela yang sempit, dan menu akun tetap terbuka selama akunmu dimuat.

# 0.2.0

Cardwave di ponselmu, dan banyak perbaikan.

- Buka Cardwave dari mana saja: dengan Tailscale, Akun › Berbagi menampilkan alamat untuk membukanya di ponsel atau komputer lain, dan setiap layar pas di ponsel.
- Kenangan milik sebuah karakter dan personamu: mengganti persona sebuah chat memulai kenangan baru, dan saat kembali, kenangan lama ditemukan lagi.
- Pendamping lebih banyak bergerak: jauh lebih banyak gerakan, dipilih menurut suasana hatinya, dan empat perasaan baru: takut, jenaka, malu, dan lelah.
- Figur 3D digambar dengan WebGPU jika komputermu mendukungnya.
- Cadangan bisa dipulihkan langsung saat pertama kali dimulai, dan cadangan yang dipulihkan tetap memakai kata sandinya.
- Pengaturan lebih rapi: alat AI pindah ke Lanjutan, dan tab bisa dimatikan di Pengaturan › Tampilan.
- Teks karakter menampilkan "Klik untuk mengubah" saat kamu menunjuknya, dan ikon di bilah tugas memenuhi kotaknya.
- Banyak perbaikan dari penelusuran seluruh aplikasi.

# 0.1.3

Perbaikan kecil.

- Membuka Cardwave saat sudah terbuka membawa jendelanya ke depan, dan saat tidak bisa dimulai karena program lain memakai port-nya, Cardwave memberitahukannya.
- Lebih mudah dibaca: kata pada tombol biru dan petunjuk kolom kosong di tema gelap, inisialmu di tema terang.
- Obrolan: dadu, pilihan acak, dan variabel dalam pesan yang terkirim tetap sama di setiap balasan berikutnya.
- Tanggal dan waktu di perpustakaan dan di halaman karakter mengikuti bahasamu.
- Dikte mendengar bahkan satu kata pendek, dan kalimat panjang tanpa tanda baca dibacakan utuh.

# 0.1.2

Perbaikan lagi, dari putaran pengujian ketiga.

- Ingatan: yang kamu ubah atau hapus tetap seperti itu saat pesan sebelumnya disunting, dan mengganti nama karakter atau persona tetap menyimpan ingatan mereka.
- Obrolan: kata yang diketik saat pesan dikirim tetap ada di kolom, dikte menyimpan kata terakhirnya saat kamu berpindah tab, dan tanggal dalam sapaan mengikuti bahasamu.
- Pesan yang lebih jelas saat model di komputer ini gagal dalam ujinya, saat server unduhan gagal, dan saat pemeriksaan pembaruan tidak bisa selesai.
- Tab muat di jendela yang sempit, bagaimanapun jendela itu menjadi sempit.

# 0.1.1

Perbaikan dari putaran pengujian kedua.

- Cadangan: pemulihan menunggu pekerjaan yang masih berjalan, dan file cadangan dinamai dengan tanggalmu sendiri.
- Mulai pertama: penyedia yang ditambahkan di Pengaturan lanjut ke pemilihan modelnya, kunci yang ditolak disebut ditolak, dan menyiapkan lagi dengan kunci yang diperbaiki tetap satu penyedia.
- Obrolan: karakter yang terlalu panjang untuk model diberitahukan, bukan dihilangkan; gambar lampiran diperkecil sekali, dan tetap terlampir saat kamu meninggalkan obrolan.
- Layar kata sandi dan masuk dari perangkat lain dalam bahasamu, dan pengaturan yang muat di lebar ponsel.
- Banyak perbaikan kecil pada teks, tab, gambar, dan impor.

# 0.1.0

Cardwave, dibuat ulang dari awal: mengobrol dengan karakter di pustakamu, dengan model di komputer ini atau di penyedia.

- Pustakamu: impor kartu SillyTavern dan CCV4 atau buat sendiri, lalu temukan lewat kata-katanya atau maknanya.
- Obrolan dengan satu karakter atau beberapa, yang bergiliran atau membalas sendiri, dengan versi, jalan cerita lain, persona, dan lorebook.
- Penyedia apa pun: tempel kunci API dan Cardwave tahu milik siapa, atau pilih model GGUF di komputer ini.
- Memori: karakter mengingat apa yang terjadi dalam obrolanmu.
- Suara: balasan dibacakan di komputer ini dengan suara khas tiap karakter, juga dikte.
- Alat, sesuai yang kamu nyalakan: pencarian web, file dari satu folder, gambar.
- Dua belas bahasa, tema terang dan gelap, kata sandi, dan cadangan.
