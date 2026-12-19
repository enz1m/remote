remote-connections = Koneksi
remote-new-connection = Koneksi baru
remote-search-connections = Cari koneksi…
remote-import = Impor
remote-import-export-tooltip = Impor atau ekspor koneksi
remote-edit = Edit
remote-cancel = Batal
remote-save = Simpan
remote-delete = Hapus
remote-connect = Hubungkan
remote-disconnect = Putuskan
remote-retry = Coba Lagi
remote-forget = Lupa
remote-remove = Hapus
remote-name = Nama
remote-host = Tuan rumah
remote-port = Pelabuhan
remote-username = Nama Pengguna
remote-password = Kata Sandi
remote-connection = Koneksi
remote-credentials = Kredensial
remote-jump-host = Lompat Tuan Rumah
remote-jump-port = Pelabuhan Lompat
remote-jump-username = Lompat Nama Pengguna
remote-display = Tampilan
remote-ssh-tunnel = SSH Terowongan
remote-port-forwarding = Penerusan Pelabuhan
remote-go-up = Naik
remote-refresh = Segarkan
remote-close-browser = Tutup peramban
remote-upload-file = Unggah berkas
remote-ask-where-to-save = Tanyakan di mana menyimpan unduhan
remote-save-screenshot = Simpan tangkapan layar…
remote-cancel-transfer = Batalkan transfer
remote-remote-directory = Direktori jarak jauh
remote-connect-to-the-typed-address = Hubungkan ke alamat yang diketik
remote-send-clipboard-as-keystrokes = Kirim clipboard sebagai penekanan tombol
remote-remove-saved-ssh-password = Hapus kata sandi SSH yang disimpan
remote-saved-ssh-password = Kata sandi SSH tersimpan
remote-quick-connect = Quick Connect
remote-saving-credentials = Menyimpan kredensial
remote-save-disconnect = Simpan & putuskan sambungan
remote-remote-desktop-rdp = Desktop Jarak Jauh (.rdp)…
remote-remmina-profile = Remmina profil…
remote-remote-profiles-json = Profil jarak jauh (.json)…
remote-export-all-profiles = Ekspor semua profil…
remote-keyboard-shortcuts = Pintasan Keyboard
remote-focus-session = Sesi Fokus
remote-not-in-build = Tidak tersedia di build ini
remote-edit-menu = Sunting…
remote-wake = Bangun (WoL)
remote-remove-favorite = Hapus Favorit
remote-add-favorite = Tambahkan Favorit
remote-duplicate = Duplikat
remote-desktop-input = Masukan desktop jarak jauh; Ctrl+Alt+Shift+Escape melepaskan keyboard
remote-recent-header = Koneksi terkini
remote-recent-blurb = Hubungkan kembali ke host terbaru, atau simpan sebagai koneksi.
remote-save-no-session = Simpan sebagai koneksi (tidak ada sesi)
remote-not-saved = tidak disimpan
remote-clear-recents = Hapus semuanya
remote-enter-details = Masukkan detail…
remote-no-recents = Tidak ada koneksi terbaru
remote-no-recents-body = Host yang Anda sambungkan akan muncul di sini.
remote-address = Alamat
remote-address-placeholder = tuan rumah atau tuan rumah:pelabuhan
remote-address-schemes = tuan rumah, tuan rumah:pelabuhan, atau { $schemes } URI
remote-connect-endpoint = Hubungkan ke { $endpoint }
remote-retry-endpoint = Coba lagi simpan { $endpoint }
remote-forget-endpoint = Lupakan { $endpoint }
remote-address-empty = Masukkan host, host:port, atau koneksi URI.
remote-address-no-host = Alamat itu tidak memiliki bagian host.
remote-address-scheme-error = "{ $scheme }" bukan skema koneksi.
remote-address-port-error = "{ $port }" bukan nomor port yang valid.
remote-address-protocol-error = { $protocol }: Tidak tersedia dalam versi ini.
remote-just-now = baru saja
remote-minutes-ago = { $count ->
    [one]{ $count } menit yang lalu
   *[other]{ $count } menit yang lalu
    }
remote-hours-ago = { $count ->
    [one]{ $count } jam yang lalu
   *[other]{ $count } jam yang lalu
    }
remote-days-ago = { $count ->
    [one]{ $count } hari yang lalu
   *[other]{ $count } hari yang lalu
    }

remote-rustdesk-peer-key = Kunci publik rekan tepercaya
remote-rustdesk-peer-key-hint = Kunci Base64 Ed25519 opsional untuk titik akhir yang dilindungi. Kunci yang dikonfigurasi menolak penurunan versi teks biasa. Akses IP langsung standar tidak terenkripsi dan memerlukan pengakuan eksplisit.
remote-rustdesk-peer-id = Rekan ID (opsional untuk akses langsung)

remote-moonlight-pin = Memasangkan PIN
remote-moonlight-pair-hint = Untuk pemasangan pertama, masukkan empat digit PIN yang sama di sini dan di halaman pemasangan host Sunshine. Identitas berpasangan digunakan kembali pada koneksi selanjutnya.
remote-moonlight-app-id = Sunshine aplikasi desktop ID (opsional)
remote-moonlight-app-id-hint = Biarkan kosong untuk memilih aplikasi Desktop host. Melanjutkan aplikasi yang aktif memerlukan persetujuan Media di bawah.
remote-moonlight-pair-again = Pasangkan lagi dengan host ini
remote-moonlight-pair-again-hint = Menggunakan PIN pada koneksi berikutnya. Identitas yang ada dipertahankan hingga pemasangan baru berhasil.

remote-native-copy-ready = Teks jarak jauh disalin. Siap untuk ditempel.
remote-vnc-sharing-username = Berbagi nama pengguna
remote-vnc-fingerprint = Sidik jari sertifikat
remote-vnc-fingerprint-hint = Salin SHA-256 fingerprint yang ditampilkan di host berbagi. Biarkan kosong untuk menggunakan otoritas sertifikat sistem dan periksa nama host.

# Connection failures
remote-failure-password-needed-title = Diperlukan kata sandi
remote-failure-password-needed-body = { $host } meminta kata sandi. Masukkan di bawah untuk menghubungkan kali ini. Untuk melewati langkah ini nanti, simpan kata sandi di pengaturan koneksi.
remote-failure-password-rejected-title = Kata sandi tidak diterima
remote-failure-password-rejected-body = { $host } tidak menerima kata sandi. Periksa dan masukkan lagi di bawah.
remote-failure-keyring-locked-title = Kata sandi yang disimpan terkunci
remote-failure-keyring-locked-body = Gantungan kunci yang menyimpan kata sandi untuk { $host } terkunci. Masukkan kata sandi di bawah untuk menghubungkan kali ini, atau buka kunci gantungan kunci dan tekan Coba Lagi.
remote-failure-keyring-unavailable-title = Kata sandi tersimpan tidak tersedia
remote-failure-keyring-unavailable-body = Kata sandi yang disimpan untuk { $host } tidak dapat dibaca karena gantungan kunci sistem tidak tersedia. Masukkan kata sandi di bawah untuk menghubungkan kali ini.
remote-failure-keyring-denied-title = Kata sandi yang disimpan tidak dirilis
remote-failure-keyring-denied-body = Gantungan kunci sistem tidak mengeluarkan kata sandi untuk { $host }. Masukkan kata sandi di bawah untuk menghubungkan kali ini, atau izinkan akses di keyring dan tekan Coba lagi.
remote-failure-host-not-found-title = Komputer tidak ditemukan
remote-failure-host-not-found-body = Tidak ada komputer bernama { $host } yang ditemukan. Periksa alamat dan koneksi jaringan Anda, lalu tekan Coba Lagi.
remote-failure-connection-refused-title = Koneksi ditolak
remote-failure-connection-refused-body = { $host } menolak koneksi. Periksa apakah akses jarak jauh diaktifkan di sana dan portnya benar, lalu tekan Coba lagi.
remote-failure-unreachable-title = Komputer tidak dapat dijangkau
remote-failure-unreachable-body = { $host } tidak dapat dijangkau dari jaringan ini. Periksa koneksi jaringan Anda, lalu tekan Coba Lagi.
remote-failure-timed-out-title = Tidak ada tanggapan
remote-failure-timed-out-body = { $host } tidak merespons tepat waktu. Periksa apakah sudah dihidupkan dan dapat dijangkau, lalu tekan Coba Lagi.
remote-failure-secure-channel-title = Koneksi aman gagal
remote-failure-secure-channel-body = Sambungan aman ke { $host } tidak dapat diverifikasi. Periksa pengaturan sertifikat koneksi ini.
remote-failure-closed-title = Koneksi ditutup
remote-failure-closed-body = { $host } menutup koneksi sebelum desktopnya muncul. Tekan Coba Lagi untuk mencoba lagi.
remote-failure-unsupported-title = Tidak Didukung
remote-failure-unsupported-body = { $host } memerlukan metode masuk yang tidak didukung oleh Remote.
remote-failure-declined-title = Koneksi tidak dimulai
remote-failure-declined-body = Koneksi ke { $host } belum dimulai.
remote-failure-other-title = Tidak dapat terhubung
remote-failure-other-body = Koneksi ke { $host } gagal. Tekan Coba Lagi untuk mencoba lagi, atau buka Detail untuk informasi lebih lanjut.
remote-failure-details = Detail
remote-failure-password-connect = Terhubung dengan kata sandi
remote-resize-failed = Desktop jarak jauh tidak dapat diubah ukurannya. Coba sesuaikan tampilan di komputer jarak jauh.

remote-moonlight-udp-note = Moonlight membutuhkan UDP. Gunakan VPN; penerusan SSH TCP biasa tidak dapat merutekan alirannya.
remote-protocols-summary = VNC, RDP, SPICE, RustDesk akses langsung atau ID/relai, dan desktop Sunshine/Moonlight berpasangan. Terowongan SSH tersedia untuk koneksi TCP.
remote-rustdesk-host-hint = Host numerik menggunakan penemuan ID secara otomatis. Pengaturan server kosong menggunakan layanan resmi RustDesk.
remote-ssh-jump-host-hint = Terowongan melalui host ini terlebih dahulu. Kosong berarti tidak ada terowongan.
remote-ssh-key-hint = Kosong menggunakan agen SSH atau kunci default Anda. Kunci host harus sudah dipercaya di OpenSSH.
remote-ssh-password-unsupported = Login kata sandi tidak didukung untuk terowongan SSH.
remote-ssh-jump-host = SSH tuan rumah lompat
remote-group-path-hint = Jalur yang dibatasi garis miring untuk pengelompokan sidebar. Kosong tidak dikelompokkan.
remote-disable-clipboard-hint = Sesi baru untuk koneksi ini dimulai dengan clipboard nonaktif.
remote-wol-hint = Untuk Bangun-LAN.
remote-view-only-hint = Sesi baru dimulai hanya lihat: tidak ada keyboard atau penunjuk yang diteruskan.
remote-reconnect-hint = Setelah pemutusan sambungan yang tidak terduga, coba lagi dengan penundaan yang semakin lama.
remote-reconnect-attempts-hint = Berapa kali mencoba sebelum menyerah.
remote-reconnect-max-delay-hint = Penundaan berhenti bertambah di sini.
remote-moonlight-clipboard-hint = Tindakan teks papan klip Ketik akan dimasukkan ke dalam aplikasi jarak jauh. Moonlight tidak menyinkronkan papan klip di kedua arah.
remote-vnc-tls-hint = Membutuhkan sertifikat host tepercaya dan VeNCrypt 0.2. Menolak penurunan versi teks biasa.
remote-display-resize-hint = Memerlukan dukungan kontrol tampilan host atau agen tamu SPICE. Dinonaktifkan dalam sesi hanya lihat.
remote-port-forwarding-hint = Aturan penerusan TCP tambahan dijalankan saat koneksi ini aktif.
remote-port-forwarding-desc = SSH aturan terowongan (-L, -R, -D)
remote-port-forwarding-title = Penerusan port
