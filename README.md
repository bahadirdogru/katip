# Katip

**Siz tuşlarsınız, Katip yazar.**

> Bu dosya **README.md** — kurulum, derleme ve geliştirici giriş noktası. Site: <https://katip.bahadirdogru.com>. Teknik mimari: `docs/mimari.md`. AI asistanlar için özet: `LLM.md`. Arayüz kuralları: `docs/tasarim.md`. Dil kaynaklarının tasnifi: `docs/kaynaklar.md`.

Çevrimdışı çalışan Türkçe masaüstü metin düzenleyici. İki katmanlı dil desteği sunar:

- **1. nesil, LLM'siz dil araçları** (sözlükler ve NLP; her zaman hazır): sözlük, eş/zıt anlamlılar, deyimler, atasözleri, kök ve ek çözümleme, çekim tabloları, yazım kılavuzu, yazım denetimi, metin çözümlemesi; isteğe bağlı küçük bir modelle dil bilgisi denetimi.
- **2. nesil, yerel AI düzeltme** (LLM desteği; isteğe bağlı): cihazda çalışan `llama-server` + GGUF modelle paragraf iyileştirme, kelime bazlı fark gösterimi ve onay/red akışı.

Veriler cihazdan çıkmaz. Windows, macOS ve Linux için [paket sunulur](https://github.com/bahadirdogru/katip/releases/latest); şu an yalnızca Windows x64'te çalıştırılıp denenmiştir.

## Özellikler

Görüntüler Windows'ta alınmıştır; dil bilgisi, metin çözümlemesi ve ayarlar 0.3.0, ötekiler 0.1.0 sürümündendir.

### 1. Dil paneli: sözlük, eş ve zıt anlamlılar

`F7` ile ya da sağ üstteki **Dil** sekmesiyle açılır. İmlecin üzerinde durduğu kelimeyi kendiliğinden izler; arama kutusu yazarken öneri verir.

- Tanımlar sözcük türüne göre gruplanır; örnek cümleler ve varsa yazarı gösterilir.
- Eş ve zıt anlamlılar tıklanabilir: tıklayınca o kelimeye bakılır, üzerindeki **değiştir** simgesi metindeki kelimeyi tek adımda (geri alınabilir biçimde) değiştirir.
- Her tanımın hangi kaynaktan geldiği yanındaki bilgi simgesinde görünür.
- **Cümleye göre sıralama** (isteğe bağlı, LLM'siz): BERTurk modeli (424 MB) kuruluysa eş anlamlılar imlecin bulunduğu cümleye en iyi oturandan başlayarak sıralanır ve kelimenin ekleriyle çekimlenir (*Kapıda fakirler oturuyordu* → *yoksullar*). 60 cümlelik denemede ilk öneri 46 cümlede cümleye uygundu; sözlük sırasında bu sayı 18'di.

![Dil paneli: "emek" maddesi](docs/ekran/02-dil-kelime.png)

### 2. Kök ve ekler

Çekimli bir kelime sorulduğunda sözlük köke yönlendirir («gözlerimizden» → **göz**) ve kelime eklerine ayrılır. Her ekin Türkçe adı (çoğul, 1. çoğul iyelik, ayrılma hâli…) ve kelimenin heceleri gösterilir. Birden çok çözümü olan kelimelerde hepsi listelenir.

Aynı ekranda kelimeyi içeren deyimler ve atasözleri, yazım kılavuzu notu, sıklık sırası ve birleşik sözler de yer alır.

![Kök ve ekler: "gözlerimizden"](docs/ekran/03-dil-kok-ekler.png)

### 3. Çekim tabloları

Adlar için hâl ve iyelik ekleri; fiiller için şimdiki, geniş, görülen geçmiş, duyulan geçmiş ve gelecek zaman ile dilek-şart, gereklilik, istek, emir ve yeterlik kipleri — olumlu ve olumsuz, altı kişi için. Bir biçime tıklamak onu panoya kopyalar. Hem ad hem fiil olabilen kelimelerde (ör. *yüz*) tür seçilir.

![Çekim tablosu: "gitmek"](docs/ekran/04-dil-cekim.png)

### 4. Deyim ve atasözü araması

15 binden fazla deyim ve 4 binden fazla atasözünde tam metin arama. Türkçe karakter yazmadan da bulur (`goz` → *göz*). Sonuçlar deyim/atasözü olarak süzülebilir, anlam ve örnekleriyle açılır, tek tıkla metne eklenir. **Rastgele atasözü** düğmesi de buradadır.

![Deyim ve atasözü araması](docs/ekran/05-deyimler.png)

### 5. Metin çözümlemesi

- **İstatistikler:** toplam kelime ve harf, farklı kavram, deyim ve atasözü sayısı. Deyimler çekimli hâlleriyle de bulunur (*göz attılar* → **göz atmak**); bulunanlar anlamlarıyla listelenir. Kavram, sözlükte tanımı olan farklı kelimedir; etkisiz kelimeler (ve, bir, bu…) sayılmaz.
- **Okunabilirlik:** Ateşman puanı (kolay / orta / zor), en zor cümleler ve tahminî okuma süresi.
- **Anlamsal arama** (isteğe bağlı): metni anlama göre arar; aranan kelimeler geçmese de o konudaki paragraflar bulunur. TÜBİTAK BİLGEM'in Bilge-embedding-1B modeli (793 MB) `llama-server` ile çalışır. Bilge ile geliştirilmiştir ([lisans](https://bilge.gov.tr/license)).
- **Yakın tekrarlar:** birkaç cümle içinde yinelenen kelimeler; eş anlamlıları metindeki ekleriyle önerilir (*bahçenin* → *bostanın*) ve tek tıkla değiştirilir.
- **Az bilinen kelimeler:** sıklık listesine göre okurun bilmeyebileceği kelimeler, tanımlarıyla.
- **Üslup:** kelime çeşitliliği, edilgen cümle oranı, cümle ritmi, art arda aynı zamanla biten cümleler, köken dağılımı ve başlıklara göre bölüm karşılaştırması. Yalnızca seçili bölüm de incelenebilir.
- **Tekrarlanan kökler:** belgedeki kelimeler köklerine indirgenip sayılır; *ev, evden, evin, evi* tek kök olarak görünür. Bir köke tıklayınca metindeki sıradaki geçişi seçilir. Etkisiz kelimeler (ve, bir, bu…) gizlenebilir.
- **ASCII → Türkçe:** Türkçe karakter olmadan yazılmış seçimi düzeltir (*cok guzel* → *çok güzel*); uygulamadan önce önizleme gösterir.

![Metin istatistikleri, okunabilirlik ve yakın tekrarlar](docs/ekran/13-istatistik.png)

![Metindeki deyimler, az bilinen kelimeler ve üslup](docs/ekran/14-uslup.png)

![Tekrarlanan kökler](docs/ekran/06-metin.png)

### 6. Yazım denetimi

Yazım hataları dalgalı çizgiyle işaretlenir. Sağ tık menüsünde öneriler çıkar; sık yapılan yanlışlar (*herkez* → *herkes*) listenin başında ve etiketli gelir. Aynı menüden kelime sözlükte aranabilir ya da kişisel sözlüğe eklenebilir.

![Yazım önerileri ve tekrarlanan kökler](docs/ekran/08-yazim.png)

#### Dil bilgisi denetimi (isteğe bağlı, LLM'siz)

**Düzeltmeler** panelindeki **Dil bilgisini denetle** düğmesi belgenin tamamını tarar: ayrı/bitişik yazılan *de*, *ki*, *mi*, birleşik fiiller ve kelimeler, ünlü düşmesi, ünsüz yumuşaması (*geliyormusun* → *geliyor musun*, *red etti* → *reddetti*). Her bulgu tek tek onaylanır, kendiliğinden uygulanmaz.

Model (GECTurk, 420 MB) **Ayarlar › Model Merkezi**'nden bir kez indirilir; `llama-server` gerektirmez, yalnızca işlemcide çalışır. "sen de kalmış → sende" türü düzeltmeler doğru yazılmış *de/da*'yı da işaretleyebildiği için ayrı bir anahtarla açılır. Ölçümler: `crates/katip-dilbilgisi/README.md`.

![Dil bilgisi denetimi](docs/ekran/12-dilbilgisi.png)

### 7. Yerel AI ile metin iyileştirme

Cihazda çalışan bir dil modeli paragrafı ya da seçimi düzeltir; öneri, kelime bazlı farkla hem metnin içinde hem sağdaki **Düzeltmeler** panelinde gösterilir.

- Dört mod: **Düzelt**, **Kısalt**, **Akıcılaştır**, **Resmileştir**.
- Önerinin tümü ya da her değişiklik ayrı ayrı onaylanabilir/reddedilebilir.
- **Tümünü Tara** belgedeki bütün paragrafları sırayla denetler; duraklatılıp sürdürülebilir.
- Yanıt gelirken canlı önizleme ve **İptal** düğmesi görünür.
- Kısayollar: `Ctrl+Shift+I` iyileştir, `Ctrl+Enter` onayla, `Esc` reddet.

![Düzeltme önerisi ve fark gösterimi](docs/ekran/01-duzeltme.png)

> Bu görüntüdeki öneri, arayüzü göstermek için elle eklenmiş bir örnektir; görüntü alınırken model kurulu değildi ("AI Kapalı"). Bu sürümde AI akışı gerçek bir modelle uçtan uca denenmemiştir.

### 8. Model ve sunucu yönetimi

**Ayarlar** penceresinde model kataloğu (donanıma göre "sığar" rozetiyle), HuggingFace'ten GGUF içe aktarma, sunucuyu başlatma/durdurma, sunucu günlüğü, donanım özeti, yazı tipi ve gelişmiş ayarlar bulunur.

![Ayarlar: model merkezi](docs/ekran/10-ayarlar.png)

### 9. Kurulum sihirbazı

İlk açılışta donanımı tanır, uygun modeli önerir ve AI bileşenlerini indirir. Bu adım atlanabilir: dil paneli ve yazım denetimi kurulum gerektirmez.

![Kurulum sihirbazı](docs/ekran/09-kurulum.png)

### 10. Kaynaklar ve atıflar

Sözlükteki her kaydın kaynağı bellidir. **Kaynaklar** sekmesi her kaynağın adını, lisansını, köken notunu ve katkı sayılarını listeler.

![Kaynaklar sekmesi](docs/ekran/07-kaynaklar.png)

### 11. Koyu tema

Bütün arayüz açık ve koyu temada çalışır; tercih hatırlanır.

![Koyu tema](docs/ekran/11-koyu-tema.png)

### Diğer

- **`.kitap` paketleri:** metin, yorumlar, hikâye özeti ve geçmişi tek dosyada aç/kaydet (`Ctrl+O`, `Ctrl+S`); kaydedilmemiş değişiklikle çıkarken onay.
- **İçe aktarma:** Word (.docx), PDF ve düz metin dosyaları **Dosya › İçe aktar** ile ya da pencereye sürüklenerek açılır. Word'den başlık ve biçimler gelir; PDF'ten yalnızca metin (paragraflar tahminî).
- **Yorumlar:** metne bağlı, çıktıya yansımayan notlar (`Ctrl+Alt+C`).
- **Hikâye özeti, tutarlılık taraması ve `.tarz` profilleri:** yayınevi yazım kurallarına göre denetim.

## Sistem gereksinimleri

**macOS:** en az **macOS 13.3 (Ventura)**; Intel ve Apple Silicon. Daha eski sürümler (macOS 10.15 Catalina, 11 Big Sur, 12 Monterey) desteklenmez: arayüz, sistemle gelen WebKit'in Safari 16.4 düzeyinde olmasını gerektirir.

## Geliştirme gereksinimleri

- [Rust](https://rustup.rs/) (stable)
- [Node.js 20+](https://nodejs.org/)
- Platform bağımlılıkları: [Tauri önkoşulları](https://tauri.app/start/prerequisites/) (Windows: MSVC derleme araçları + WebView2; Linux: `webkit2gtk-4.1`; macOS: Xcode komut satırı araçları)

## Hızlı başlangıç

```bash
git clone https://github.com/bahadirdogru/katip.git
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
cd crates/katip-dilbilgisi && cargo test --release    # dil bilgisi denetimi
```

## İlk kullanım

Dil paneli ve yazım denetimi kurulum gerektirmez. AI düzeltme için kurulum sihirbazı `llama-server` ve bir GGUF modeli indirir (model ~1–4,5 GB); bu adım atlanabilir ve sonradan Ayarlar'dan yapılabilir. Dil bilgisi denetiminin modeli (420 MB) eş anlamlıları cümleye göre sıralayan BERTurk modeli (424 MB) ve anlamsal arama modeli Bilge-embedding-1B (793 MB; `llama-server` ister) ayrıdır ve Ayarlar › Model Merkezi'nden indirilir.

Katip açılışta GitHub'daki son sürüme bakar ve yeni sürüm varsa güncellemeyi önerir; onaylarsanız imzası doğrulanmış paketi kurup yeniden açılır. Bu denetim Ayarlar › Gelişmiş'ten kapatılabilir. Metniniz hiçbir zaman gönderilmez.

Katip ilk açılışta (sonraki sürümden itibaren) örnek bir metinle gelir; aynı metin **Dosya › Örnek metin** ile yeniden açılır: Ömer Seyfettin'in *Pembe İncili Kaftan* hikâyesinden kamu malı bir bölüm ([`ornekler/`](ornekler/README.md)).

## Mimari (kısa)

```
Tauri 2
├── Rust backend (src-tauri/)
│   ├── llm/      llama-server süreci, akışlı istemci, indirme
│   ├── dil/      biçimbilim (akana-core)
│   ├── sozluk    veri/sozluk.db okuyucu (crates/katip-sozluk)
│   ├── dilbilgisi  LLM'siz dil bilgisi denetimi (crates/katip-dilbilgisi)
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
├── crates/katip-dilbilgisi/  # dil bilgisi denetimi: model çıkarımı (candle) ve düzeltme kuralları
├── tools/sozluk-derle/       # kaynakları indirip birleştiren veri hattı
├── veri/                     # sozluk.db, KAYNAKLAR.json, yerel listeler
└── static/dictionaries/      # hunspell tr_TR
```

## Sözlük verisi

`veri/sozluk.db`, 27 etiketli kaynaktan derlenir (131 bin madde başı, 232 bin tanım, 15,7 bin deyim, 4,3 bin atasözü). Her kayıt kaynağıyla etiketlidir. Yeniden derlemek için:

```bash
cd tools/sozluk-derle
cargo run --release -- derle              # kaynakları indirir (veri/.onbellek/)
cargo run --release -- derle --offline    # önbellekten
cargo run --release -- derle --haric <kaynak-kodu>   # bir kaynağı dışarıda bırak
cargo run --release -- sorgula ara emek
```

Kendi listelerinizi `veri/yerel/*.tsv` dosyalarına ekleyebilirsiniz (biçimler: `veri/README.md`). Kaynakların tasnifi, lisansları ve köken notları: **`docs/kaynaklar.md`**.

## Veri depolama

Ayarlar, modeller (dil bilgisi modeli dâhil) ve `llama-server` kullanıcı yapılandırma dizininde tutulur:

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

Kod **AGPL-3.0** ile lisanslanmıştır (`LICENSE`). Gömülü veriler kendi kaynak lisanslarını korur; ayrıntılar `docs/kaynaklar.md`, `veri/README.md` ve `src-tauri/THIRD_PARTY_NOTICES.md` içindedir.
