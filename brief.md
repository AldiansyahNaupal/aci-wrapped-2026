# ACI Wrapped 2026 — Brief & Beat Sheet
*Motion graphic ala Spotify Wrapped • Pendamping file `Template_Data_ACI_Wrapped_2026.xlsx` dan `data-dummy.json`*

> ⚠️ **Semua angka di dokumen ini dan di `data-dummy.json` adalah DUMMY** untuk test animasi. Angka resmi hanya dari kolom **FINAL (hijau)** di sheet `01_Data_Utama` pada file Excel, setelah disetujui approver data.

---

## 1. Brief (kunci dulu sebelum produksi)

| Item | Keputusan awal | Status |
|---|---|---|
| Judul | ACI Wrapped 2026 | Contoh — konfirmasi |
| Scope karyawan | **ACI saja — satu entitas** | **TERKUNCI — diputuskan user 1 Des 2026. Angka MMP/KPS/MAU tidak dimasukkan** |
| Periode data | 1 Jan – 31 Des 2026 | Contoh |
| Format utama | 16:9, 1920×1080 | Sesuai stage bang-motion |
| Format turunan | 9:16 (potongan) | Setelah 16:9 disetujui |
| Durasi target | **120 detik** (rentang aman 90–150 detik) | Beat sheet di bawah = persis 120 detik |
| Voice over | **Tanpa VO** — teks kinetik + musik | Rekomendasi. Kalau pakai VO, naskah wajib final sebelum animasi |
| Musik | 1 track instrumental upbeat, BPM ±110–130, lisensi internal jelas | Belum dipilih — pilih sebelum animasi, cut mengikuti beat |
| Warna & font | Dari brand guideline resmi | **Jangan biarkan AI menebak hex/font** |
| Engine | bang-motion (skill) | vox-explainer & claude-drawing = cadangan/selingan saja |
| MCP | **Tidak perlu** | Opsional hanya untuk generate gambar / After Effects |

## 2. Beat Sheet — 12 beat, 120 detik

| Beat | Timecode | Dtk | Segmen | Teks di layar | Visual / motion | Aset |
|---|---|---|---|---|---|---|
| 1 | 00:00–00:08 | 8 | Opening | WRAPPED 2026 | Kinetic typography, color-block ganti warna per ketukan | Logo |
| 2 | 00:08–00:18 | 10 | Total Karyawan | KITA SEKARANG **[X]** ORANG | Count-up raksasa + bar per divisi | Foto grup |
| 3 | 00:18–00:28 | 10 | Karyawan Baru | **[X]** WAJAH BARU BERGABUNG | Count-up + batang per bulan, bulan puncak disorot | Foto onboarding |
| 4 | 00:28–00:40 | 12 | Generasi | SATU KANTOR, **[X]** GENERASI | Donut chart animasi 4 generasi | Full grafis |
| 5 | 00:40–00:50 | 10 | Masa Kerja Terlama | **[X]** TAHUN — SATU ORANG, SATU LOYALITAS | Angka raksasa → foto + nama fade-in pelan (satu-satunya beat lambat) | Foto orangnya — **wajib izin** |
| 6 | 00:50–01:02 | 12 | Training & Kegiatan | **[X]** TRAINING • **[X]** JAM • **[X]** PESERTA | Tiga count-up berurutan + nama Top Learner | Foto training |
| 7 | 01:02–01:14 | 12 | Sistem Baru | **[X]** SISTEM BARU HIDUP TAHUN INI | Kartu sistem muncul satu-satu + angka dampak per kartu | Screenshot/logo sistem |
| 8 | 01:14–01:22 | 8 | Menu Favorit | JUARA MAKAN SIANG: **[MENU #1]** | Podium Top 3 (dari polling) | Foto menu / doodle |
| 9 | 01:22–01:32 | 10 | Jumat Bugar | HARI PALING DITUNGGU: JUMAT — **[X]** KALI KITA BUGAR BARENG | Kalender Jumat menyala satu-satu + count-up sesi | Foto Jumat Bugar |
| 10 | 01:32–01:42 | 10 | Event Terbesar | MOMEN TERBESAR: **[NAMA EVENT]** — **[X]** ORANG | Full-bleed foto event, angka di atas foto | Foto grup event |
| 11 | 01:42–01:50 | 8 | Rekap Superlatif | KOPI **[X]%** — TEH **[Y]%** • JARGON KITA: '**[KATA]**' | Fun fact kilat bergantian (hasil polling) | Full grafis |
| 12 | 01:50–02:00 | 10 | Closing | TERIMA KASIH, 2026. SATU TIM, BABAK BARU — 2027 | Teks penutup + logo ACI + kata harapan 2027 | Logo |

**Aturan beat:** 1 beat = 1 angka utama. Jangan tambah angka baru di closing. Klaim "hari paling ditunggu" dan semua fun fact harus dari polling (sheet `02_Polling_Karyawan` di Excel), bukan asumsi.

## 3. Cara pakai — test adil Claude vs Gemini

1. Buat folder project yang sama untuk dua test:
   ```
   aci-wrapped/
   ├── brief.md        (file ini)
   ├── data.json       (salin data-dummy.json)
   └── assets/
       ├── logo/
       ├── foto/
       └── audio/
   ```
2. Install **hanya bang-motion** dulu di masing-masing agent (satu salinan saja — plugin + folder manual bersamaan akan konflik).
3. Beri prompt yang **persis sama** ke Claude Code dan Gemini CLI/Antigravity, hanya minta **Beat 2 + Beat 7** (±22 detik) dengan data dummy. Dua beat itu yang paling mewakili: count-up + chart sederhana, dan kartu kompleks.
4. Bandingkan: keterbacaan angka, rasa "bukan slide", konsistensi warna brand, kemudahan iterasi. Pilih engine dari hasil test, bukan dari klaim.
5. Setelah engine dipilih dan data FINAL terkunci (QC sheet `05` di Excel semua ✓), baru produksi 12 beat penuh.

## 4. Yang mengisi data (ringkasan sheet 01)

- **HR:** total karyawan + breakdown, karyawan baru, generasi (kunci definisi tahun lahir dulu), masa kerja, training & Top Learner
- **IT:** sistem baru — nama, tanggal go-live, jumlah user, angka dampak per sistem
- **Panitia Jumat Bugar:** total sesi, total kehadiran, sesi teramai
- **Panitia event:** event terbesar + jumlah peserta
- **Polling karyawan:** menu favorit Top 3, kopi vs teh, jargon, lagu kantor, hari paling ditunggu, momen berkesan, harapan 2027 (target responden ≥50% total karyawan)

## 5. Garis merah data

- Tidak tampil: gaji, penilaian kinerja individu, absensi terburuk
- Nama + foto individu (masa kerja terlama, Top Learner): wajib izin orangnya
- Persentase harus total 100% (generasi; kopi + teh)
- Video hasil test dummy **tidak boleh ditayangkan** — dummy hanya untuk memilih engine & style
