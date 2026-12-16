# GhostLyrics

Widget Windows 10/11 dengan pemutar media, lirik transparan, pengingat minum dan berdiri, serta catatan lokal.

## Penggunaan

- Buka Pengaturan lalu pilih **Hitam** atau **Putih** di bagian atas. Tema berlaku untuk kapsul, panel, dan pengingat. Pilihan tersimpan otomatis.

- Widget mulai di tengah atas. Saat membuka dan menciutkan panel, titik tengah dipertahankan selama panel muat di layar. Untuk kembali ke posisi awal, klik kanan ikon tray lalu pilih **Center Widget at Top**.
- Saat pin mati, aplikasi lain bisa menutupi widget. Saat desktop ditampilkan dengan **Win + D**, widget muncul kembali tanpa mengambil fokus. Widget yang sengaja disembunyikan lewat tray tetap tersembunyi.
- Klik kapsul atau arahkan kursor selama 600 ms untuk membuka panel horizontal. Geser maskot besar di kiri untuk memindahkan widget. Pemutar dan timer ada di tengah, catatan di kanan. Klik panah atas untuk menciutkan.
- Saat bekerja tanpa musik, maskot memegang buku dan pensil. Setelah 5 menit tanpa input di Windows, maskot tidur sampai ada input lagi. Pengingat dan peregangan tetap diutamakan. Jeda atau tunda pengingat tidak membuat maskot tidur. Nonaktifkan **Warna aksen maskot** untuk tampilan monokrom. Animasi maskot mengikuti preferensi pengurangan gerakan Windows.
- Ikon pin mengatur apakah widget selalu di atas. Ikon lirik mengatur overlay terpisah yang meneruskan klik ke aplikasi di belakangnya.
- Klik indikator status di kiri atas untuk menjeda atau melanjutkan kedua pengingat. Tombol Jeda pada kartu berdiri hanya mengontrol timer berdiri.
- Target awal 2.000 ml per hari dengan satu gelas 250 ml. Undo membatalkan gelas terakhir. Progres minum direset tengah malam waktu lokal.
- Pengingat minum muncul setiap 60 menit sampai target tercapai. Setelah duduk 45 menit, pilih Mulai untuk peregangan 2 menit atau tunda 10 menit. Kapsul pengingat yang diabaikan selama 30 detik ditunda otomatis. Saat kartu terbuka, pengingat tetap tampil di modulnya.
- Di **Checklist**, ketik tugas lalu tekan Enter atau klik **+**. Klik ikon tempat sampah untuk menghapus tugas itu saja. Gunakan **Catatan** untuk teks bebas. Isi tab Ide versi lama dipindahkan ke akhir Catatan.
- Klik kanan ikon tray untuk membuka pengaturan, mengatur tampilan lirik, menjeda pengingat, atau keluar.

| Pintasan | Fungsi |
| --- | --- |
| Ctrl + Alt + P | Tampilkan atau sembunyikan widget |
| Ctrl + Alt + L | Tampilkan atau sembunyikan lirik |
| Ctrl + Alt + M | Buka atau kunci posisi dan kontrol overlay lirik |

Pada peluncuran pertama versi rilis, aplikasi mendaftarkan dirinya agar berjalan saat login Windows. Matikan **Mulai saat masuk Windows** di pengaturan sebelum menghapus versi portabel.

## Data lokal

Catatan, pengaturan, timer, dan posisi widget disimpan sebagai teks JSON tanpa enkripsi di `%LOCALAPPDATA%\com.ghostlyrics.app\state.json`. Build debug menggunakan `state.dev.json`. Pengaturan overlay tetap di `%APPDATA%\com.ghostlyrics.app\config.json`. Catatan disimpan setelah jeda mengetik 350 ms. Timer disimpan berkala dan saat keluar melalui tray.

Musik mengikuti sesi media Windows (SMTC). Pencarian lirik yang belum ada di cache membutuhkan internet. Pengingat dan catatan dapat digunakan tanpa koneksi.

## Pengembangan

Gunakan Node.js 24, Rust stable, WebView2, dan toolchain Windows untuk Tauri v2.

```powershell
npm ci
npm run tauri dev
```

Untuk memeriksa tampilan saja, jalankan `npm run dev` dan buka `http://localhost:1420/?view=mini-player`. Pratinjau browser memakai localStorage dan tidak terhubung ke fitur Windows.

```powershell
node --test wellness.test.mjs
npm run build
cargo check --manifest-path src-tauri/Cargo.toml --locked
npm run tauri build
```
