<p align="center">
  <img src="assets/icon.png" width="96" alt="Cloq logosu">
</p>

<h1 align="center">Cloq</h1>

<p align="center">
  Windows ve Linux için tek dosyalık saat, kronometre, geri sayım ve pomodoro.
</p>

<p align="center">
  <a href="../../releases/latest"><strong>İndir</strong></a>
</p>

| Saat | Kronometre | Geri sayım | Pomodoro |
|:---:|:---:|:---:|:---:|
| ![](assets/screenshots/01-saat.png) | ![](assets/screenshots/02-kronometre.png) | ![](assets/screenshots/03-geri-sayim.png) | ![](assets/screenshots/04-pomodoro.png) |

## Özellikler

- **Tek dosya** — Windows'ta `Cloq.exe`, Linux'ta `Cloq-*.AppImage`; kurulum, .NET veya WebView gerekmez.
- **Saat** — yerel saat ve Türkçe tarih.
- **Kronometre** — tur süreleri, en iyi/en yavaş tur, panoya kopyalama.
- **Geri sayım** — hazır süreler, ±1 dk ve büyük süreye tıklayıp serbest süre girme
  (`12` = 12 dakika, `8:30` = 8 dakika 30 saniye).
- **Pomodoro** — çalışma/mola süreleri ve tur sayısı ayarlanabilir; molalar otomatik başlar.
- **Görünüm** — koyu/açık tema, tam ekran, her zaman üstte, pencere boyutu hatırlama.
- **Türkçe arayüz**, klavye kısayolları ve bitiş sesi.

## İndirme

[Releases](../../releases/latest) sayfasından işletim sisteminize uygun dosyayı indirin.

**Windows** — `Cloq-*-windows-x64.zip` dosyasını açıp `Cloq.exe`'yi çalıştırın.
Windows 10/11 (64 bit) üzerinde çalışır; USB bellekte de kullanılabilir.
Exe imzasız olduğu için SmartScreen ilk açılışta uyarabilir:
**Ek bilgi** → **Yine de çalıştır**.

**Linux** — `Cloq-*-x86_64.AppImage` dosyasını indirip çalıştırılabilir yapın:

```bash
chmod +x Cloq-1.0.0-x86_64.AppImage
./Cloq-1.0.0-x86_64.AppImage
```

AppImage; X11 veya Wayland ve OpenGL çalışan bir masaüstünde çalışır.
Bazı dağıtımlarda FUSE yoksa `--appimage-extract-and-run` ile açılabilir.

## Kullanım

| Kısayol | İşlev |
|---|---|
| `1` `2` `3` `4` | Saat / Kronometre / Geri sayım / Pomodoro |
| `Boşluk` | Başlat / duraklat |
| `R` | Sıfırla |
| `L` | Tur (kronometre) |
| `C` | Turları panoya kopyala |
| `A` | Pomodoro turunu atla |
| `F11` / `Esc` | Tam ekran |

Geri sayım dururken büyük süreye tıklayarak kendi sürenizi yazabilirsiniz.
`Enter` onaylar, `Esc` iptal eder.

## Yapılandırma

Ayarlar anında `cloq.json` dosyasına kaydedilir. Dosya exe'nin yanında tutulur;
klasör yazılamıyorsa Windows'ta `%APPDATA%\Cloq\cloq.json`, Linux'ta
`~/.config/Cloq/cloq.json` kullanılır. Pencere boyutu ve son sekme hatırlanır.

## Geliştirme

Rust stable gerekir.

```bash
cargo build --release
cargo test
```

Windows çıktısı: `target\release\cloq.exe`. İkon ve sürüm bilgisiyle birlikte
`dist\Cloq.exe` paketlemek için:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\pack.ps1
```

Linux AppImage üretmek için (Ubuntu 22.04 ve üzeri önerilir):

```bash
bash scripts/build-appimage.sh
```

Çıktı: `dist/Cloq-<sürüm>-x86_64.AppImage`. `v*` biçiminde bir etiket
gönderildiğinde GitHub Actions Windows zip dosyasını ve Linux AppImage'ini
otomatik oluşturup release'e ekler.

## Lisans

Kod [MIT](LICENSE) lisansı altındadır. Barlow ve IBM Plex Mono yazı tipleri
SIL Open Font License ile gelir; lisans metinleri `assets/` klasöründedir.
