# Katip

> Bu dosya **README.md** — kurulum, derleme ve geliştirici giriş noktası. Teknik mimari: `ARCHITECTURE.md`. AI asistanlar için özet: `LLM.md`. Arayüz kuralları: `DESIGN.md`. Dil kaynaklarının tasnifi: `KAYNAKLAR.md`.

Çevrimdışı çalışan Türkçe masaüstü metin düzenleyici. İki katmanlı dil desteği sunar:

- **LLM'siz dil araçları** (her zaman hazır): sözlük, eş/zıt anlamlılar, deyimler, atasözleri, kök ve ek çözümleme, çekim tabloları, yazım kılavuzu, yazım denetimi, tekrarlanan kök analizi.
- **Yerel AI düzeltme** (isteğe bağlı): cihazda çalışan `llama-server` + GGUF modelle paragraf iyileştirme, kelime bazlı fark gösterimi ve onay/red akışı.

Veriler cihazdan çıkmaz. Windows, macOS ve Linux hedeflenir; şu an yalnızca Windows'ta derlenip çalıştırılmıştır.

## Özellikler

- **Dil paneli (F7)**: imlecin üzerindeki kelime için tanımlar, eş/zıt anlamlılar (tek tıkla metinde değiştirme), kök ve ekler, çekim tabloları, kelimeyi içeren deyim ve atasözleri, yazım kılavuzu notu
- **Deyim ve atasözü araması**: tam metin arama, Türkçe karakter yazmadan da bulur
- **Metin araçları**: tekrarlanan kökler, ASCII → Türkçe karakter düzeltme
- **Yazım denetimi**: hunspell (WASM), sağ tık önerileri, sık yapılan yanlışlar listesi
- **AI metin iyileştirme**: paragraf ve seçim bazlı, 4 mod (Düzelt / Kısalt / Akıcılaştır / Resmileştir), akış önizlemesi, iptal
- **Toplu tarama** ve **düzeltme paneli**: değişiklik bloğu bazında onay/red
- **Hikâye özeti**, tutarlılık taraması, `.tarz` yayınevi kural profilleri
- **`.kitap` paketleri**: metin, yorumlar, özet ve geçmişi tek dosyada aç/kaydet
- **Yorumlar**, gece/gündüz modu, kurulum sihirbazı, model kataloğu

## Gereksinimler

- [Rust](https://rustup.rs/) (stable)
- [Node.js 20+](https://nodejs.org/)
- Platform bağımlılıkları: [Tauri önkoşulları](https://tauri.app/start/prerequisites/) (Windows: MSVC derleme araçları + WebView2; Linux: `webkit2gtk-4.1`; macOS: Xcode komut satırı araçları)

## Hızlı başlangıç

```bash
git clone <repo-url> katip
cd katip
npm install
npm run tauri dev
```

Üretim derlemesi:

```bash
npm run tauri build
```

Denetimler:

```bash
npm run check                 # Svelte + TypeScript
cd src-tauri && cargo test    # Rust backend testleri
```

## İlk kullanım

Dil paneli ve yazım denetimi kurulum gerektirmez. AI düzeltme için kurulum sihirbazı `llama-server` ve bir GGUF modeli indirir (model ~1–4,5 GB); bu adım atlanabilir ve sonradan Ayarlar'dan yapılabilir.

## Mimari (kısa)

```
Tauri 2
├── Rust backend (src-tauri/)
│   ├── llm/      llama-server süreci, akışlı istemci, indirme
│   ├── dil/      biçimbilim (akana-core)
│   ├── sozluk    veri/sozluk.db okuyucu (crates/katip-sozluk)
│   └── kitap, tarz, diff, hardware, config
└── SvelteKit SPA (src/)   Svelte 5 + TypeScript + shadcn-svelte + TipTap
         ↕ HTTP (OpenAI uyumlu)
    llama-server alt süreci + GGUF model
```

## Proje yapısı

```
katip/
├── src/                      # SvelteKit ön yüz
│   ├── routes/+page.svelte   # uygulama kabuğu
│   └── lib/
│       ├── api/              # Tauri komut sarmalayıcıları ve tipler (sözleşme)
│       ├── components/       # Editor, Toolbar, paneller, dil/, settings/, ui/ (shadcn)
│       ├── editor/           # TipTap eklentileri, fark gösterimi, yazım denetimi
│       └── stores/           # durum (*.svelte.ts)
├── src-tauri/                # Rust backend (Tauri komutları)
├── crates/katip-sozluk/      # sözlük veritabanı şeması ve okuma kitaplığı
├── tools/sozluk-derle/       # kaynakları indirip birleştiren veri hattı
├── veri/                     # sozluk.db, KAYNAKLAR.json, yerel listeler
└── static/dictionaries/      # hunspell tr_TR
```

## Sözlük verisi

`veri/sozluk.db`, 24 etiketli kaynaktan derlenir (131 bin madde başı, 232 bin tanım, 15,7 bin deyim, 4,3 bin atasözü). Her kayıt kaynağıyla etiketlidir. Yeniden derlemek için:

```bash
cd tools/sozluk-derle
cargo run --release -- derle              # kaynakları indirir (veri/.onbellek/)
cargo run --release -- derle --offline    # önbellekten
cargo run --release -- derle --haric <kaynak-kodu>   # bir kaynağı dışarıda bırak
cargo run --release -- sorgula ara emek
```

Kendi listelerinizi `veri/yerel/*.tsv` dosyalarına ekleyebilirsiniz (biçimler: `veri/README.md`). Kaynakların tasnifi, lisansları ve köken notları: **`KAYNAKLAR.md`**.

## Veri depolama

Ayarlar, modeller ve `llama-server` kullanıcı yapılandırma dizininde tutulur:

| Platform | Dizin |
|----------|-------|
| Windows | `%AppData%\Katip\` |
| macOS | `~/Library/Application Support/Katip/` |
| Linux | `~/.config/Katip/` |

## Geliştirme notları

- Svelte 5 runes zorunlu; `$state` kullanan store dosyaları `.svelte.ts` uzantılıdır.
- Ön yüz ile backend arasındaki sözleşme `src/lib/api/` altındadır; `cargo test` komut ve argüman adlarını bu dosyalarla karşılaştırır.
- Arayüz metinleri Türkçedir; bileşenler shadcn-svelte üzerinden eklenir (`npx shadcn-svelte@latest add <ad>`).

## Lisans

Kod **AGPL-3.0** ile lisanslanmıştır (`LICENSE`). Gömülü veriler kendi kaynak lisanslarını korur; ayrıntılar `KAYNAKLAR.md`, `veri/README.md` ve `src-tauri/THIRD_PARTY_NOTICES.md` içindedir.
