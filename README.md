# Jeffry Purwanto – Portfolio (Dioxus)

## Jalankan lokal
```bash
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli --version 0.7.9 --locked   # atau: cargo binstall dioxus-cli@0.7.9
dx serve                                            # buka http://localhost:8080
```

## Deploy ke GitHub Pages
1. Buat repo di GitHub (mis. `jeffry-portfolio`), lalu push folder ini ke branch `main`.
2. Di `Dioxus.toml`, set `base_path` = nama repo.
   Kalau repo bernama `username.github.io`, hapus baris `base_path`.
3. GitHub repo → Settings → Pages → Source: **GitHub Actions**.
4. Setiap push ke `main`, workflow `.github/workflows/deploy.yml` akan build dan deploy.
   Hasil: `https://username.github.io/jeffry-portfolio/`

## Struktur
- `src/main.rs` – seluruh halaman dalam RSX (data skills/pengalaman/sertifikat ada di konstanta atas file)
- `assets/main.css` – style
- `assets/effects.js` – scroll reveal, perubahan warna latar, nav aktif, tilt kartu
- `assets/jeffry.jpg` – foto
