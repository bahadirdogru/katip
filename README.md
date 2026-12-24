# Katip

**Siz tuşlarsınız, Katip yazar.**

> Bu dosya **README.md** — kurulum, derleme ve geliştirici giriş noktası. Site: <https://katip.bahadirdogru.com>. Teknik mimari: `docs/mimari.md`. AI asistanlar için özet: `LLM.md`. Arayüz kuralları: `docs/tasarim.md`. Dil kaynaklarının tasnifi: `docs/kaynaklar.md`.

Çevrimdışı çalışan Türkçe masaüstü metin düzenleyici. İki katmanlı dil desteği sunar:

- **1. nesil, LLM'siz dil araçları** (sözlükler ve NLP; her zaman hazır): sözlük, eş/zıt anlamlılar, deyimler, atasözleri, kök ve ek çözümleme, çekim tabloları, yazım kılavuzu, yazım denetimi, yazım tutarlılığı, metin çözümlemesi; isteğe bağlı, işlemcide çalışan küçük modellerle dil bilgisi ve noktalama denetimi, cümleye göre eş anlamlı, kişiler ve yerler, duygu akışı, anlamsal arama, anlam benzerliği ve taranmış sayfalar için metin tanıma (OCR). Bu modeller ilk açılışta birlikte indirilebilir.
- **2. nesil, yerel AI düzeltme** (LLM desteği; isteğe bağlı): cihazda çalışan `llama-server` + GGUF modelle paragraf iyileştirme, kelime bazlı fark gösterimi ve onay/red akışı. Katalogda ölçülerek seçilmiş iki model vardır: Trendyol-LLM-8B-T1 ve Gemma 4 12B.

Veriler cihazdan çıkmaz. Windows, macOS ve Linux için [paket sunulur](https://github.com/bahadirdogru/katip/releases/latest); şu an yalnızca Windows x64'te çalıştırılıp denenmiştir.

## Özellikler

Görüntüler Windows'ta, 0.7.0 sürümünden alınmıştır.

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
- **Anlam benzerliği** (isteğe bağlı, aynı model): imlecin bulunduğu paragrafa benzeyen paragraflar, metnin uzak yerlerinde tekrarlanan sahneler ve her bölüme en çok benzeyen öteki bölüm.
- **Kişiler ve yerler** (isteğe bağlı, LLM'siz): kişi, yer ve kurum adları geçiş sayılarıyla; tıklayınca geçişler arasında gezinilir. Benzer yazılmış adlar uyarılır (*Boz dağı* ≈ *Bozdağı*), tireyle ya da tırnakla başlayan konuşmalar adıyla anılan konuşmacıya kurallarla atanır ve kaçının atanabildiği gösterilir. Model: `akdeniz27/bert-base-turkish-cased-ner` (420 MB, MIT).
- **Duygu akışı** (isteğe bağlı, LLM'siz): kitap boyunca paragrafların olumlu/olumsuz tonunu kayan ortalamalı bir grafikle, bölüm sınırlarıyla çizer; en olumlu ve en olumsuz paragrafları listeler. Tahminî bir eğilimdir, tek paragrafa güvenilmemelidir. Model: `emrecan/bert-base-turkish-cased-allnli_tr` (422 MB, MIT; sıfır atışlı doğal dil çıkarımı).
- **Yakın tekrarlar:** birkaç cümle içinde yinelenen kelimeler; eş anlamlıları metindeki ekleriyle önerilir (*bahçenin* → *bostanın*) ve tek tıkla değiştirilir.
- **Az bilinen kelimeler:** sıklık listesine göre okurun bilmeyebileceği kelimeler, tanımlarıyla.
- **Yazım tutarlılığı:** aynı kelimenin farklı yazılışları: şapkalı/şapkasız (*hâlâ* / *hala*), bitişik/ayrı/kısa çizgili (*birşey* / *bir şey*), özel adın kesmesiz eki (*Ali'nin* varken *Alinin*), cümle ortasında büyük/küçük harf (*Paşa* / *paşa*). En sık biçim kalın gösterilir.
- **Üslup:** kelime çeşitliliği, edilgen cümle oranı, cümle ritmi, art arda aynı zamanla biten ya da aynı kelimeyle başlayan cümleler, sık kullanılan bağlaç ve dolgu kelimeleri, köken dağılımı ve başlıklara göre bölüm karşılaştırması. Yalnızca seçili bölüm de incelenebilir.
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

Model (GECTurk, 420 MB) ilk açılışta ya da **Ayarlar › Model Merkezi**'nden bir kez indirilir; `llama-server` gerektirmez, yalnızca işlemcide çalışır. "sen de kalmış → sende" türü düzeltmeler doğru yazılmış *de/da*'yı da işaretleyebildiği için ayrı bir anahtarla açılır. Ölçümler: `crates/katip-dilbilgisi/README.md`.

![Dil bilgisi denetimi](docs/ekran/12-dilbilgisi.png)

#### Noktalama önerisi (isteğe bağlı, LLM'siz)

Aynı paneldeki **Noktalamayı denetle** düğmesi eksik virgülü, eksik noktayı (yalnızca sonraki kelime büyük harfle başlıyorsa) ve soru işareti olması gereken noktayı önerir; yazarın virgülünü silmeyi önermez. Eşikler yüksektir (virgül 0,85, nokta ve soru 0,95): 8 Ömer Seyfettin hikâyesi ve Pembe İncili Kaftan'da yazarın virgüllerinin %62'sini %75 kesinlikle buldu. Model: `uygarkurt/bert-restore-punctuation-turkish` (420 MB, MIT).

### 7. Yerel AI ile metin iyileştirme

Cihazda çalışan bir dil modeli paragrafı ya da seçimi düzeltir; öneri, kelime bazlı farkla hem metnin içinde hem sağdaki **Düzeltmeler** panelinde gösterilir.

- Dört mod: **Düzelt**, **Kısalt**, **Akıcılaştır**, **Resmileştir**.
- **AI İyileştir** imlecin bulunduğu paragrafı, **Seçimi İyileştir** seçili metni işler.
- Önerinin tümü ya da her değişiklik ayrı ayrı onaylanabilir/reddedilebilir.
- **Tümünü Tara** belgedeki bütün paragrafları sırayla denetler; duraklatılıp sürdürülebilir.
- Yanıt gelirken canlı önizleme ve **İptal** düğmesi görünür.
- Kısayollar: `Ctrl+Shift+I` iyileştir, `Ctrl+Enter` onayla, `Esc` reddet.

![Düzeltme önerisi ve fark gösterimi](docs/ekran/01-duzeltme.png)

> Bu görüntüdeki öneri, arayüzü göstermek için elle yazılmış bir örnektir; görüntü alınırken sohbet modeli kurulu değildi, sunucu durumu ("AI Hazır") ve modelin yanıtı taklit edildi.

**Hangi model:** katalogda iki sohbet modeli vardır. İkisi de 0.7.0'dan önce Katip'in kendi düzeltme isteği ve indirdiği `llama-server` ile 12 örnek paragrafta (toplam 30 hata) ölçüldü; ölçüm betikle yapıldı ve yalnızca **Düzelt** kipini kapsar ([`testler/model-olcumu`](testler/model-olcumu/README.md)).

| Model | Dosya | Bellek | Ölçümde |
|-------|-------|--------|---------|
| **Trendyol-LLM-8B-T1** (varsayılan; 14 GB altı bellekte önerilir) | ~5 GB | 8 GB | 30 hatanın 18'ini düzeltti; hatasız metinlere dokunmadı |
| **Gemma 4 12B** (14 GB ve üstü bellekte önerilir) | ~7 GB | 16 GB | 30 hatanın 30'unu düzeltti; 12 örneğin 2'sinde metne gereksiz dokundu |

İki model de hata yapabilir ve işlemcide yavaştır (kısa bir paragraf 20–30 saniye); önerileri okumadan toplu onaylamayın. Önceki sürümlerdeki Turkcell-LLM-7b-v1, OpenR1-Qwen-7B-Turkish, Qwen2.5-3B-Instruct ve BitNet metni bozdukları ya da çalışmadıkları için katalogdan çıkarıldı. Arayüzdeki akış ve öteki kipler gerçek modelle otomatik denetlenmez; arayüz testleri sohbet modeli yanıtlarına bakmaz ([`testler/README.md`](testler/README.md)).

### 8. Model ve sunucu yönetimi

**Ayarlar** penceresinde beş sekme vardır: **Model Merkezi**, **Motor & Sunucu**, **Donanım**, **Görünüm**, **Gelişmiş**. Model kataloğu (donanıma göre **Sığar**, **Yavaş olabilir** ya da **Sığmaz** rozetiyle), HuggingFace'ten GGUF içe aktarma, sunucuyu başlatma/durdurma, sunucu günlüğü, donanım özeti, yazı tipi ve gelişmiş ayarlar buradadır.

![Ayarlar: model merkezi](docs/ekran/10-ayarlar.png)

### 9. İlk açılış: akıllı özellikleri indir

İlk açılışta LLM gerektirmeyen modeller boyutlarıyla listelenir ve hepsi seçili gelir (toplam yaklaşık 2,9 GB; hepsi işlemcide çalışır). **Seçilenleri indir** ile arka planda sırayla inerler, bu sırada editör kullanılabilir; sol altta ilerleme kartı görünür. Uygulama kapanırsa kalan modeller sonraki açılışta iner. Bilge seçilince `llama-server` da seçilir. **Şimdi değil** denirse pencere bir daha çıkmaz; modeller Ayarlar › Model Merkezi'nden tek tek indirilir. Sohbet modeli (LLM) bu pencerede yoktur, Ayarlar'dan kurulur.

### 10. Kaynaklar ve atıflar

Sözlükteki her kaydın kaynağı bellidir. **Kaynaklar** sekmesi her kaynağın adını, lisansını, köken notunu ve katkı sayılarını listeler.

![Kaynaklar sekmesi](docs/ekran/07-kaynaklar.png)

### 11. Koyu tema

Bütün arayüz açık ve koyu temada çalışır; başlıktaki **Gece modu** / **Gündüz modu** düğmesiyle değiştirilir, tercih hatırlanır.

![Koyu tema](docs/ekran/11-koyu-tema.png)

### Diğer

- **`.kitap` paketleri:** metin, yorumlar, hikâye özeti ve geçmişi tek dosyada aç/kaydet (`Ctrl+O`, `Ctrl+S`); kaydedilmemiş değişiklikle çıkarken onay.
- **İçe aktarma:** Word (.docx), InDesign (.icml), PDF ve düz metin (.txt, .md) dosyaları **Dosya › İçe aktar** ile ya da pencereye sürüklenerek açılır. Dışa aktarılan her biçim geri alınabilir; Word ve InDesign'dan başlıklar, biçimler, alıntılar, dipnotlar ve yabancı söz işaretleri gelir; PDF'ten yalnızca metin (paragraflar tahminî).
- **Metin tanıma (OCR)** (isteğe bağlı, LLM'siz): taranmış PDF'ler ve görüntüler (PNG, JPEG, TIFF, BMP, WebP) aynı menüden metne çevrilir; metni olan PDF sayfaları olduğu gibi alınır. Tesseract 5 uygulamanın içindedir, Türkçe modeli (4,3 MB) bir kez indirilir; sayfalar cihazdan çıkmaz. Sentetik sekiz sayfa görüntüsünde (gerçek tarama değil) karakter hatası %0,94, süre sayfa başına yaklaşık bir saniyeydi (i7-6700). Okunan metin gözden geçirilmelidir.
- **Bul ve değiştir** (`Ctrl+F`, `Ctrl+H`): düz metin, düzenli ifade ya da bir kelimenin bütün çekimleriyle arama (*ev* → *evler, evimizin*); çekimli değiştirmede yeni kelime eşleşmenin ekleriyle çekimlenir. Türkçe büyük/küçük harf, tam kelime, yalnızca seçimde; hepsini tek adımda değiştirme.
- **Editör okuması** (LLM'siz): Dil panelinin **Editör** sekmesi bir editörün beş aşamasını toplar: noktalama ve dil bilgisi, devrik cümleler / kip ve kişi geçişleri / yarım kalanlar, kişi özelliklerinde çelişki ve zaman ifadeleri, hedef okura (6–8 yaş, 9–11 yaş, 12–14 yaş, Yetişkin) yabancı kalabilecek kelimeler ve uzun cümleler, bölümler arası üslup farkı.
- **Noktalama kuralları** (modelsiz): yanlış yerdeki noktalı virgül, `..`, bozuk üç nokta, işaret çevresindeki boşluklar.
- **Dipnot** (`Ctrl+Alt+F`) ve **yabancı dildeki söz** işareti; ikisi de Word'e ve InDesign'a aktarılır.
- **InDesign'a aktarma:** .icml dosyası adlı paragraf ve karakter stilleriyle (Gövde, Başlık 1…6, Alıntı, Dipnot, Kalın, İtalik, Yabancı) ve gerçek dipnotlarla gelir; InDesign'da **Yerleştir** ile alınır.
- **Dışa aktarma:** **Dosya › Dışa aktar (Word, InDesign, metin)...** belgeyi .docx, .icml ya da .txt olarak kaydeder; başlıklar ve biçimler korunur. **Dışa aktarırken hecele** (varsayılan açık) Türkçe hece kurallarıyla yumuşak tire koyar; altı harften kısa kelimeler, kısaltmalar, sayılar ve adresler hecelenmez.
- **Yorumlar:** metne bağlı, çıktıya yansımayan notlar (`Ctrl+Alt+C`).
- **Hikâye özeti ve tutarlılık taraması:** **Özet** panelinde özet elle yazılır ya da **Otomatik Bağlam Çıkar** ile modele çıkarttırılır; **Tutarlılık Tara** paragrafları özetle karşılaştırır. İkisi de yapay zekâ sunucusu ister; tutarlılık taraması yalnızca ilk beş paragrafa bakar.
- **`.tarz` profilleri:** aynı paneldeki **Tarz Denetimi** yayınevi yazım kurallarını paragraflara uygular; LLM gerektirmez.

## Sistem gereksinimleri

**macOS:** en az **macOS 13.3 (Ventura)**; Intel ve Apple Silicon. Daha eski sürümler (macOS 10.15 Catalina, 11 Big Sur, 12 Monterey) desteklenmez: arayüz, sistemle gelen WebKit'in Safari 16.4 düzeyinde olmasını gerektirir.

## Geliştirme gereksinimleri

- [Rust](https://rustup.rs/) (stable, en az 1.92)
- [Node.js 20+](https://nodejs.org/)
- Platform bağımlılıkları: [Tauri önkoşulları](https://tauri.app/start/prerequisites/) (Windows: MSVC derleme araçları + WebView2; Linux: `webkit2gtk-4.1`; macOS: Xcode komut satırı araçları)
- [CMake](https://cmake.org/) ve C++17 derleyicisi: metin tanıma için Tesseract ve Leptonica kaynaktan derlenir. İlk derleme kaynakları GitHub'dan indirir ve birkaç dakika uzun sürer (i7-6700'de yaklaşık 5,5 dakika); sonuç kullanıcı dizininde önbelleğe alınır (Windows: `%AppData%\tesseract-rs`).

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
npm run surum-denetimi        # sürümden önce: hepsi birden (bkz. testler/README.md)
npm run check                 # Svelte + TypeScript
cd src-tauri && cargo test    # Rust backend testleri
cd crates/katip-dilbilgisi && cargo test --release    # dil bilgisi denetimi
```

## İlk kullanım

Dil paneli ve yazım denetimi kurulum gerektirmez. İlk açılışta **Akıllı özellikleri indir** penceresi LLM'siz modelleri önerir: GECTurk dil bilgisi (420 MB), noktalama (420 MB), metin tanıma (4,3 MB), BERTurk cümleye göre eş anlamlı (424 MB), kişi ve yer adları (420 MB), duygu akışı (422 MB), `llama-server` (~40 MB) ve Bilge-embedding-1B anlamsal arama (793 MB). Hepsi seçili gelir, arka planda sırayla iner; istenirse atlanır ve sonradan Ayarlar › Model Merkezi'nden tek tek indirilir.

AI düzeltme isteğe bağlıdır ve ilk açılışta indirilmez: GGUF sohbet modeli (5 ya da 7 GB) Ayarlar › Model Merkezi'nden, `llama-server` gerekiyorsa Motor & Sunucu'dan kurulur.

Katip açılışta GitHub'daki son sürüme bakar ve yeni sürüm varsa güncellemeyi önerir; onaylarsanız imzası doğrulanmış paketi kurup yeniden açılır. Bu denetim Ayarlar › Gelişmiş'ten kapatılabilir. Metniniz hiçbir zaman gönderilmez.

Katip ilk açılışta örnek bir metinle gelir; aynı metin **Dosya › Örnek metin** ile yeniden açılır: Ömer Seyfettin'in *Pembe İncili Kaftan* hikâyesinden kamu malı bir bölüm ([`ornekler/`](ornekler/README.md)).

## Mimari (kısa)

```
Tauri 2
├── Rust backend (src-tauri/)
│   ├── llm/      llama-server süreci, akışlı istemci, indirme
│   ├── dil/      biçimbilim (akana-core)
│   ├── sozluk    veri/sozluk.db okuyucu (crates/katip-sozluk)
│   ├── dilbilgisi  LLM'siz dil bilgisi denetimi (crates/katip-dilbilgisi)
│   ├── cozumleme   kişi/yer, noktalama, duygu (crates/katip-dilbilgisi)
│   ├── anlam       Bilge-embedding-1B, ayrı llama-server (gömme)
│   ├── ice_aktar, icml_oku, disa_aktar, icml   docx/icml/pdf/txt içe; docx/icml/txt dışa
│   ├── ocr/        metin tanıma: taranmış PDF ve görüntü (Tesseract, hayro)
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
├── crates/katip-dilbilgisi/  # LLM'siz modeller: dil bilgisi, eş anlamlı sıralama, kişi/yer, noktalama, duygu (candle) ve düzeltme kuralları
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

Ayarlar, modeller (dil bilgisi ve metin tanıma modelleri dâhil) ve `llama-server` kullanıcı yapılandırma dizininde tutulur:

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
