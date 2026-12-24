---
title: "Mimari"
description: "Katip'in teknik mimarisi, teknoloji kararları, veri akışları ve bilinen sınırlamaları."
---
# Katip — Teknik Mimari

> Bu dosya **Mimari** — sistemin teknik mimarisi, teknoloji kararları ve veri akışları. Kurulum: [README](https://github.com/bahadirdogru/katip/blob/main/README.md). AI asistan özeti: [LLM.md](https://github.com/bahadirdogru/katip/blob/main/LLM.md). Arayüz: [Tasarım rehberi](tasarim.md). Veri kaynakları: [Veri kaynakları](kaynaklar.md).

## 1. Vizyon

Katip, bireysel yazar ve editörün metne odaklanmasını hedefleyen, tamamen çevrimdışı bir Türkçe metin düzenleyicidir. Dil desteği iki katmandır: her zaman hazır olan **LLM'siz dil araçları** (dil bilgisi, noktalama, eş anlamlı sıralama, kişi/yer, duygu, metin tanıma ve anlamsal araçlar isteğe bağlı küçük modeller indirir; ilk açılışta hepsi birlikte önerilir) ve isteğe bağlı **yerel LLM düzeltme**. İşbirliği, her şeyi tek dosyada taşıyan `.kitap` paketleriyle e-posta üzerinden yürür; takım/yetki yönetimi ve eşzamanlı düzenleme kapsam dışıdır.

## 2. Teknoloji kararları

| Karar | Gerekçe |
|-------|---------|
| **Tauri 2 + Rust** (önceki sürüm Go/Wails v3) | Kararlı masaüstü çatı, tipli komut arayüzü, küçük ikili, tek dilde backend ve veri araçları |
| **SvelteKit statik SPA** (`adapter-static`, SSR kapalı) | Dosya tabanlı yapı ve `$lib` düzeni; sunucu yok |
| **shadcn-svelte + Tailwind 4** | Erişilebilir, kopyalanabilir bileşenler; tema belirteçleri `src/app.css` içinde |
| **TipTap 2 / ProseMirror** | Zengin metin; fark, yazım ve yorum gösterimleri dekorasyon eklentileriyle |
| **llama-server alt süreci** | OpenAI uyumlu HTTP; modelden bağımsız (herhangi bir GGUF); C bağlaması yok |
| **akana-core** (biçimbilim) | Saf Rust, Zemberek kök sözlüğü üzerine çözümleyici + üretici; JVM/Python gerektirmez |
| **candle** (dil bilgisi denetimi, bağlama göre sıralama, noktalama, kişi/yer tanıma, duygu tonu) | BERT modellerini saf Rust'ta, işlemcide çalıştırır; ONNX Runtime, Python ya da ek DLL gerektirmez. GECTurk etiketleyicisi, BERTurk dil modeli ve BERTurk tabanlı üç sınıflandırıcı (kelime etiketleyici ve dizi sınıflandırıcı) aynı gövde kodunu paylaşır |
| **Tesseract 5 + tessdata_fast** (metin tanıma; `tesseract-rs`, statik bağlı) | Türkçe modeli 4,3 MB, işlemcide sayfa başına ~1 sn; sistemde kurulu Tesseract ya da ek DLL gerekmez. Bedeli: C++ derlemesi (CMake) |
| **hayro** (PDF sayfası çizimi) | Taranmış sayfaları saf Rust'ta görüntüye çevirir; PDFium gibi ek bir ikili gerekmez |
| **SQLite** (`veri/sozluk.db`) | Tek dosya, salt okunur, indeksli ve tam metin aramalı; bellek yüklemez |
| **hunspell-wasm + hunspell-tr** | Yazım denetimi web görünümünde, backend'e gidip gelmeden |

## 3. Sistem

```
┌──────────────────────────── Tauri 2 ────────────────────────────┐
│  Rust backend (src-tauri)            SvelteKit SPA (src)         │
│  ├ commands.rs  ◄──── invoke/olay ────► lib/api/*.ts             │
│  ├ llm/   istemci, süreç, indirme       routes/+page.svelte      │
│  ├ dil/   kök, ek, çekim, hece          components/ (paneller)   │
│  ├ sozluk veri/sozluk.db okuyucu        editor/ (TipTap)         │
│  ├ dilbilgisi  GECTurk ve BERTurk modelleri (candle)             │
│  ├ cozumleme  kişi/yer, noktalama, duygu (candle, önbellekli)   │
│  ├ anlam  Bilge-embedding-1B, ayrı llama-server (gömme kipi)    │
│  ├ ice_aktar, disa_aktar  docx/pdf/txt ↔ HTML / docx/txt        │
│  ├ ocr/  metin tanıma (Tesseract), sayfa çizimi (hayro)         │
│  └ kitap, tarz, diff, hardware, config  stores/                  │
│        │ HTTP /v1/chat/completions (SSE)                         │
│        ▼                                                         │
│  llama-server alt süreci + GGUF model                            │
└──────────────────────────────────────────────────────────────────┘
        veri hattı (derleme zamanı): tools/sozluk-derle → veri/sozluk.db
```

**Sözleşme:** `src/lib/api/{types,commands,events,dil,dilbilgisi,cozumleme,sozluk}.ts`. Her sarmalayıcı aynı adlı bir `#[tauri::command]` ile eşleşir; `cargo test` komut ve argüman adlarını bu dosyalardan okuyup karşılaştırır. Komutlar `Result<T, String>` döner; hata metinleri kullanıcıya gösterilen Türkçe cümlelerdir.

## 4. Veri akışları

### 4.1 AI iyileştirme

```
Araç çubuğu / kısayol → aiReviewService.requestImprovement
  → improve_paragraph | improve_selection (metin, özet, mod)
  → sistem istemi (kurallar + mod + hikâye özeti) + kullanıcı mesajı <DÜZELT>…</DÜZELT>
  → llama-server (stream) → "improve-stream" olayı ile canlı önizleme
  → çıktı temizliği → kelime bazlı fark → DiffResult
  → reviewStore → editörde fark dekorasyonu → kart bazında / blok bazında onay-red
```

Modlar: `fix`, `shorten`, `flow`, `formal`. İptal, süren HTTP isteğini keser. Toplu tarama paragrafları sırayla işler (llama-server tek istek işler); duraklatılıp sürdürülebilir.

### 4.2 llama-server yaşam döngüsü

Başlatma → sağlık yoklaması → `get_llm_status`. Çıktılar halka tamponda tutulur; çökme durumunda günlük kalıplarından hata türü çıkarılır (bellek yetersiz, model bozuk, port kullanımda). Uygulama kapanırken süreç sonlandırılır.

### 4.3 İndirme

`llama-server`: GitHub sürümlerinden işletim sistemi/mimari/backend'e göre arşiv seçilir (CUDA için çalışma zamanı arşivi de), açılır, yol ayarlara yazılır. Model: HuggingFace'ten `.part` dosyasına, `Range` ile kaldığı yerden. Dil bilgisi, bağlam, noktalama, kişi/yer, duygu ve anlamsal arama modelleri: HuggingFace'teki sabit bir sürümden (`ModelDosyasi`: ad, URL, bayt boyutu, SHA-256), aynı `.part` düzeniyle; kurulmadan önce SHA-256 ile doğrulanır. Metin tanıma modeli de aynı düzenle, GitHub'daki `tessdata_fast` deposunun sabit bir işlemesinden (commit) iner. Model, dosyası beklenen boyuttaysa kurulu sayılır. İlerleme `download-progress` olayıyla bildirilir.

**İlk açılış indirmesi** (`src/lib/stores/ilkKurulumStore.svelte.ts`, `src/lib/components/IlkKurulum.svelte`): açılışta, masaüstünde ve daha önce sorulmadıysa, LLM'siz modellerin ve `llama-server`'ın kurulu olup olmadığına bakılır; eksikler hepsi seçili bir pencerede boyutlarıyla listelenir. Sıra sabittir: GECTurk (440.256.301 bayt), noktalama (440.191.469), metin tanıma (4.550.554), BERTurk (444.996.256), kişi/yer (440.156.076), duygu (442.562.733), `llama-server` (≈ 40 MB), Bilge-embedding-1B (831.922.496); toplam ≈ 3,08 milyar bayt, arayüzde (1024 tabanlı) 2,9 GB. `llama-server` Bilge'den önce iner ve Bilge seçilince birlikte seçilir. Seçilenler var olan indirme komutlarıyla (`dilbilgisi_indir`, `kucuk_model_indir`, `baglam_indir`, `download_llama_server`, `anlam_indir`) arka planda tek tek indirilir; her biri `DownloadTracker` ile izlenir, aynı model Ayarlar'dan zaten iniyorsa o beklenir. Kalan sıra yerel depoya (`katip-ilk-kurulum-sira`) yazılır, uygulama kapanırsa sonraki açılışta sürer; pencere bir kez sorulur (`katip-ilk-kurulum-soruldu`). Sohbet modeli bu akışta yoktur; Ayarlar › Model Merkezi'nden kurulur. Eski kurulum sihirbazı (`SetupWizard`) kaldırılmıştır.

Uygulama güncellemesi (`tauri-plugin-updater`): açılıştan 5 sn sonra (kapatılmadıysa) `releases/latest/download/latest.json` okunur. Yeni sürüm varsa kullanıcıya sorulur; onaylanırsa paket indirilir, `tauri.conf.json`'daki açık anahtarla imzası doğrulanır, kurulur ve uygulama yeniden başlatılır (`tauri-plugin-process`). `latest.json` ve `.sig` dosyalarını sürüm iş akışı (`tauri-action`) üretir; gizli imza anahtarı GitHub depo sırrıdır (`TAURI_SIGNING_PRIVATE_KEY`).

### 4.4 Dil paneli (LLM'siz)

```
İmleçteki kelime / arama / F7
  ├ sozluk_ara  → tanımlar, eş/zıt anlamlılar, deyimler, atasözleri, yazım notu
  └ dil_cozumle → kök + ekler (Türkçe açıklamalı), heceler
        (çekimli biçimde sözlük köke yönlendirilir: «gözlerimizden» → göz)
  dil_cekimle   → hâl / iyelik ya da zaman-kip × kişi tabloları (istek üzerine)
  sozluk_deyim_ara → deyim ve atasözlerinde tam metin arama (aksansız eşleşme)
  dil_kok_sayimi   → metindeki tekrarlanan kökler
  sozluk_metin_istatistigi → sayılar, deyimler (çekimli hâlleriyle), az bilinen kelimeler, köken, okunabilirlik, üslup, yakın tekrarlar
  dil_uyarla       → eş anlamlıyı metindeki kelimenin ekleriyle çekimler (güzeldi + hoş → hoştu)
  dil_bolum_olcumleri → başlıklara göre bölüm karşılaştırması
```

Biçimbilim motoru ilk kullanımda yüklenir (~0,2 sn) ve arka plan iş parçacığında çalışır. Sözlük veritabanı ilk sorguda salt okunur açılır; bulunamazsa panel bunu bildirir, uygulamanın geri kalanı çalışır.

### 4.5 Dil bilgisi denetimi (LLM'siz)

```
Düzeltmeler paneli → dilBilgisiStore → dilbilgisi_denetle (paragraflar, "-de/-da" anahtarı)
  → cümlelere bölme → WordPiece → GECTurk BERT etiketleyicisi (kelime başına 25 kural + güven)
  → kurala göre yeni yazım → güven eşiği ve biçimbilim doğrulaması (akana-core)
  → bulgu: konum, asıl, öneri, açıklama → reviewStore → tek tek onay-red
```

Model uygulamayla dağıtılmaz. İlk denetimde yüklenir (~0,6 sn), iki dakika kullanılmayınca bellekten bırakılır. Onaylanan bulgu yalnızca ilgili kelimeyi değiştirir; kalın ve italik yazı korunur. Eşikler, ölçümler ve sınama: [`crates/katip-dilbilgisi/README.md`](https://github.com/bahadirdogru/katip/blob/main/crates/katip-dilbilgisi/README.md).

### 4.6 Eş anlamlıları cümleye göre sıralama (LLM'siz)

```
Dil paneli (Eş anlamlılar) ya da Metin › Yakın tekrarlar → baglamStore
  → baglam_sirala (hedefin paragrafta önü ve ardı, hedef kelime, kök, sözlükteki eş anlamlılar)
  → bağlam hedefin cümlesine indirilir → adaylar hedefin ekleriyle çekimlenir (dil::uyarla)
  → BERTurk: hedefin yeri adayın parça sayısı kadar [MASK] ile doldurulur, her parça sayısı için tek geçiş
  → puan: adayın parçalarının log olasılık ortalaması → sıralı liste (kelime, çekimli biçim, puan)
```

Model ilk sıralamada yüklenir (~0,6 sn), beş dakika kullanılmayınca bellekten bırakılır. Sonuçlar arayüzde önbelleğe alınır; model kurulu değilse ya da sıralama yapılamazsa sözlük sırası korunur.

### 4.7 Kitap çözümlemesi modelleri: kişi/yer, noktalama, duygu (LLM'siz)

Çıkarım `crates/katip-dilbilgisi` içindedir (`varlik.rs`, `noktalama.rs`, `duygu.rs`; kelime düzeyi pencereleme `siniflama.rs`); model yaşam döngüsü, paragraf önbelleği ve kitap geneli birleştirme `src-tauri/src/cozumleme.rs`'tedir. Üç model de BERTurk tabanlıdır, MIT lisanslıdır ve sabit sürümden indirilir.

| Tür (`tur`) | Model | Yöntem |
|-------------|-------|--------|
| `varlik` | `akdeniz27/bert-base-turkish-cased-ner` | Kelime etiketleyici (kişi/kurum/yer, B/I), ilk parça; 96 kelimelik örtüşen pencereler |
| `noktalama` | `uygarkurt/bert-restore-punctuation-turkish` | Kelime etiketleyici (yok/nokta/virgül/soru), son parça; noktalaması arındırılmış kelimelerle 60 kelimelik pencereler |
| `duygu` | `emrecan/bert-base-turkish-cased-allnli_tr` | Dizi sınıflandırıcı (NLI), sıfır atış; paragrafın ilk 256 parçası |

```
Metin › Kişiler ve yerler → adlar_tara (16'şar paragraf, ilerleme için) → adlar_dizini (bütün paragraflar)
  → önbellekte olmayan paragraflar: Varlikci → kelime olasılıkları → ad geçişleri
  → kitap geneli dizin: tür oylaması, kaçırılan büyük harfli geçişler, tek geçişli düşük güvenli adlar atılır,
    benzer yazımlar (katlanmış anahtar aynı, tek harf farklı ya da biri ötekinin parçası)
  → konuşma atfı (kural tabanlı): söyleme fiilinin ardındaki kişi adı; iki noktayla biten önceki anlatı;
    art arda konuşmada sıra değişimi (tahmin) → AdDizini { adlar, konusmalar, atanan }

Düzeltmeler › Noktalamayı denetle → dilBilgisiStore (tur: noktalama) → noktalama_denetle (paragraflar)
  → eşikler: virgül 0,85 (ardında işaret yoksa), nokta 0,95 (sonraki kelime büyük harfliyse), soru 0,95 (noktanın yerine)
  → DilBilgisiBulgusu → reviewStore → tek tek onay-red

Metin › Duygu akışı → duygu_tara (8'er paragraf, ≥ 4 kelime)
  → P(gerektirir) / (P(gerektirir) + P(çelişir)) iki önerme için: "Bu metin olumlu/olumsuz bir duygu içerir."
  → ton = olumlu − olumsuz (-1 … +1) → ön yüzde kelime ağırlıklı kayan ortalama (pencere ≈ %5) ve SVG grafik
```

İndirme, durum ve silme tek komut ailesiyle yapılır: `kucuk_model_durumu`, `kucuk_model_indir`, `kucuk_model_indirme_durumu`, `kucuk_model_sil` (argüman `tur`: `varlik` | `noktalama` | `duygu` | `ocr`; sonuncusu [metin tanıma](#413-metin-tanıma-ocr) modelidir); her türün kendi indirme yuvası vardır.

**Önbellek:** ad ve duygu sonuçları paragraf metninin özetiyle (`DefaultHasher`) bellekte tutulur; kitap yeniden tarandığında yalnızca değişen paragraflar modele gider. Önbellek 100.000 paragrafı aşınca boşaltılır, model silinince temizlenir; diske yazılmaz. Noktalama önerileri önbelleğe alınmaz.

**Yaşam döngüsü:** model ilk kullanımda yüklenir (`YerelModel`, dil bilgisi ve bağlam modelleriyle aynı yapı). Her komuttan sonra bir zamanlayıcı kurulur; beş dakika (`COZUMLEME_BOSTA`) içinde yeniden kullanılmadıysa model bellekten (~450 MB) bırakılır. Ölçümler ve seçim gerekçeleri modüllerin belgelerindedir.

### 4.8 Anlamsal arama ve anlam benzerliği

```
Metin › Anlamsal arama → paragraflar (≥ 4 kelime) 16'şar 16'şar anlam_dizinle → anlam_ara
  → paragraf metninin özeti önbellekte yoksa: ikinci bir llama-server (gömme kipi, kendi boş portunda)
    -m bilge-embedding-1b-q4_k_m.gguf --embedding --pooling mean
    --override-kv tokenizer.ggml.pre=str:llama-bpe
  → /v1/embeddings → L2 normalle → <Katip>/anlam/vektorler.bin'e ekle
  → sorgu "Yönerge: Bir soru verildiğinde, soruyu yanıtlayan pasajları getirin\nSorgu: " önekiyle gömülür
  → kosinüs benzerliği → en yakın 8 paragraf
```

Model çift yönlü dikkatli bir Llama'dır (1,27 milyar parametre, 2048 boyutlu vektör). Gömme sunucusu sohbet sunucusundan bağımsızdır; ilk aramada açılır, on dakika kullanılmayınca ve uygulama kapanırken kapatılır. Resmî llama.cpp Bilge'nin kesme işaretinden sonraki ekleri bölme kuralını (`bilge`) henüz tanımadığı için en yakın kural (`llama-bpe`) zorlanır; yalnızca kesme işaretli satırlarda vektör çok az değişir.

**Anlam benzerliği** (`src/lib/components/dil/AnlamsalBenzerlik.svelte`) aynı vektörleri kullanır: `anlam_benzerler` (hedef paragrafa en yakınlar; kendisi ve komşuları hariç, kosinüs ≥ 0,55, en çok 8), `anlam_tekrarlar` (en az 3 paragraf arayla, ≥ 8 kelimelik paragraflarda kosinüs ≥ 0,75 olan çiftler, en çok 30), `anlam_bolum_benzerligi` (bölüm vektörü: paragraf vektörlerinin uzunluk ağırlıklı, normalleştirilmiş ortalaması; her bölüm için en benzer öteki bölüm). Eşikler 8 Ömer Seyfettin hikâyesi ve Pembe İncili Kaftan'daki 382 paragrafla ölçüldü (`anlam.rs`). Ön yüz eksik vektörleri önce `anlam_dizinle` ile tamamlar; anlamsal arama ile benzerlik araçları aynı anda çalışmaz.

Aynı model saf Rust'ta (candle) da denendi: vektörler llama.cpp ile 0,99995 benzerlikte çıktı, ama candle'ın nicemlenmiş çarpımı ağırlıkları her token için yeniden okuduğundan 3 ile 10 kat yavaştı (i7-6700'de saniyede 10–37 token; llama.cpp ~98). Bu yüzden `llama-server` seçildi.

### 4.9 Sözlük veri hattı

`tools/sozluk-derle` kaynakları `veri/.onbellek/` altına indirir (sha256 kaydıyla), `veri/yerel/` altındaki yerel dosyaları okur, ayrıştırır ve birleştirir:

- Madde başları Türkçeye duyarlı biçimde normalleştirilir (İ→i, I→ı); aksansız anahtar ayrıca tutulur.
- Aynı tanım birden çok kaynakta varsa tek kayıt kalır, tüm kaynakları bit maskesiyle etiketlenir; yakın yinelenenler de birleştirilir.
- Eş/zıt anlam çiftleri sırasız ve tekil saklanır; çelişkiler kaynak önceliğine göre çözülür.
- Çıktı belirlenimlidir: aynı girdiler birebir aynı dosyayı üretir. `--haric <kod>` bir kaynağı dışarıda bırakır.

Şema ve kaynak tablosu: `crates/katip-sozluk/src/sema.rs`. Kaynak dökümü: `veri/KAYNAKLAR.json`.

### 4.10 `.kitap` paketi

ZIP içinde meta veri (`metadata.json`: başlık, yazar, özet, yazı tipi), içerik (`content.html`), yorumlar (`comments.json`) ve geçmiş (`history.json`). İçerik TipTap'in ürettiği HTML'dir; dipnot `<span data-dipnot role="doc-footnote">metin</span>`, yabancı söz `<span lang="en" class="yabanci">` olarak saklanır (`src/lib/editor/dipnot.ts`, `yabanci.ts`). 0.5.0 ve öncesi aynı HTML'i `content.md` adıyla yazardı; okuyucu iki adı da kabul eder (ikisi de varsa yenisi geçerlidir), yazıcı eski sürümler boş belge açmasın diye ikisini de yazar. Kaydetme geçici dosya + yeniden adlandırma ile yapılır. Go sürümünün dosyalarıyla uyumludur.

### 4.11 Dışa aktarma

```
Dosya › Dışa aktar (Word, InDesign, metin)... → kitapFile.exportDocument → TipTap JSON
  → bloklar (h1 | h2 | p; düzey, ortalı, hiza, alıntı; parçalar: kalın, italik, altı/üstü çizili, üst/alt simge, dil, dipnot)
  → belge_disa_aktar (yol, bloklar, hecele) → uzantıya göre:
      .docx (word/document.xml, A4, 2,5 cm; dipnot varsa word/footnotes.xml)
      .icml (src-tauri/src/icml.rs: adlı paragraf ve karakter stilleri, <Footnote>; heceleme yok)
      .txt  (dipnotlar [1] olarak, metinleri sonda)
```

Parçalar kalın, italik, altı ve üstü çizili bilgisini taşır; satır sonu `\n`, Word'de `w:br` olur. **Hecele** açıksa (`disa_aktar.rs`, varsayılan açık, tercih web görünümü deposunda) 6+ harfli kelimelerin hece sınırlarına yumuşak tire (U+00AD; Word'de `w:softHyphen`) konur. Hece sınırları `dil` modülündeki hece kurallarından gelir; kesme işareti kelimeyi böler, rakam içeren kelimeler, tümü büyük harfli kısaltmalar ve web/e-posta adresleri atlanır, tek harf kalacak ilk ve son sınır konmaz.

### 4.12 Yazım tutarlılığı ve üslup uyarıları

`sozluk_metin_istatistigi` sonucundaki `tutarlilik` alanı `src-tauri/src/dil/tutarlilik.rs`'ten gelir: metin tek geçişte sözcüklere ayrılır, biçimbilim motoru yalnızca aday sözcüklerde çalışır. Dört grup türü: `sapka` (şapkalı/şapkasız; aynı şapkasız yazılış ya da aynı kök), `bitisik` (ayrı ya da tek kısa çizgiyle yazılmış iki sözcüğün birleşimi metinde tek sözcük olarak da geçiyorsa; 5 harfe kadar ek farkı hoş görülür), `kesme` (metinde kesmeyle görülen ad + ek birleşiminin kesmesiz yazılışı; bilinen özel ad ya da sıradan kelime okunabilenler atlanır), `buyuk-harf` (cümle ortasında iki biçim de en az ikişer kez). Anlamı farklı olabilen yaygın kelimeler sabit listelerle not alır ya da dışarıda kalır; en çok 60 grup döner. `dil/uslup.rs` ayrıca art arda en az üç aynı kelimeyle başlayan cümleleri ve bağlaç/dolgu kelimelerinin binde sıklığını (sabit eşikler, ≥ 300 kelimelik metin, ≥ 5 geçiş) verir. Konumlar UTF-16 birimiyledir.

### 4.13 Metin tanıma (OCR)

```
Dosya › İçe aktar / sürükle-bırak → kitapFile.importDocument
  ├ docx, icml, txt, md → belge_ice_aktar (icml: src-tauri/src/icml_oku.rs)
  ├ pdf → belge_ice_aktar → taranmisSayfa > 0 ise sorulur → ocr_ice_aktar
  └ png, jpg, jpeg, tif, tiff, bmp, webp → ocr_ice_aktar
ocr_ice_aktar (src-tauri/src/ocr/) → model kurulu değilse hata (ön yüz önceden sorup indirir)
  → PDF: metni olan sayfanın metni korunur; ötekiler hayro ile 300 DPI gri tonlamaya çizilir
  → görüntü: EXIF yönü, saydam zemin → beyaz, kısa kenar < 1000 piksel ise 2×; TIFF'in bütün sayfaları
  → iş parçacıkları (mantıksal çekirdeğin yarısı, 1–4), her birinin kendi Tesseract'ı → "ocr-ilerleme" { sayfa, toplam }
  → satırlar → paragraflar, sayfa sonunda bölünenler birleşir → duzelt.rs → IceAktarilan
```

**Hangi sayfa taranmış sayılır:** boşluk dışı 20 karakterden az metni olan ve görüntü, yoğun çizim ya da metne çevrilemeyen yazı içeren sayfa. Boş sayfalar ve yalnızca bölüm adı taşıyan sayfalar sayılmaz. `pdf-extract` PDF'i okuyamazsa (parola dışında) bütün sayfalar tanımaya gider. PDF'teki kısa metin, tanınan metin ondan kısaysa ya da sayfa okunamadıysa korunur.

**Tesseract:** `tesseract-rs` Tesseract ve Leptonica'yı kaynaktan derleyip ikiliye statik bağlar. Model bellekten verilir; böylece ASCII dışı kullanıcı adlı yollar sorun çıkarmaz. Sayfa düzeni kipi `PSM_AUTO`'dur (iki sütun, açık kitap).

**Türkçe düzeltme** (`duzelt.rs`) yalnızca metin tanımadan gelen parçalara, sayfalar birleştikten sonra uygulanır. Biçimbilim motorunun tanımadığı sözcükte i→ı (*kizini* → *kızını*) ve ü→û (*sükün* → *sükûn*) denenir; tek bir en az değişiklikli biçim tanınıyorsa alınır. Sözcük başındaki I, yalnızca i'li okuma tanınıyorsa İ olur (*Ismail* → *İsmail*). Cümle içinde büyük harfle başlayan ve belgede yinelenen biçimlere ilk adım uygulanmaz; bilinen yabancı adlar listeyle korunur. Düşen â ve î geri konmaz: basılı yazım bilinemez (*silah* / *silâh*).

**İptal ve hatalar:** aynı anda tek iş yürür. `ocr_iptal` sayfa sınırında durdurur ("İptal edildi."). Okunamayan sayfa işi düşürmez, numarasıyla nota yazılır; hiçbiri okunamazsa hata döner.

**Ölçüm** (i7-6700; aynı iki sayfalık metnin bilgisayarda üretilmiş dört hâli: temiz, Times yazı tipi, tarama benzeri bozulma, düşük çözünürlük; toplam 8 görüntü):

| Görüntü | Karakter hatası (ham → düzeltilmiş) | Kelime hatası (ham → düzeltilmiş) | Sn/sayfa |
|---------|-------------------------------------|-----------------------------------|----------|
| Temiz | %0,96 → %0,93 | %2,69 → %2,50 | 0,91 |
| Times | %0,96 → %0,93 | %2,69 → %2,50 | 0,89 |
| Tarama benzeri | %1,01 → %0,98 | %3,08 → %2,88 | 0,97 |
| Düşük çözünürlük | %0,96 → %0,93 | %2,69 → %2,50 | 1,22 |
| **Toplam** | **%0,97 → %0,94** | **%2,79 → %2,60** | – |

Sayfalar sentetiktir; gerçek taramalarla ölçüm yapılmadı, sonuç genel doğruluğun kanıtı sayılmaz. Düzeltme katmanının bu setteki kazancı küçüktür: hepsi aynı sözcükte (*sükûnunu*) dört doğru düzeltme.

## 5. Veri depolama

| Veri | Konum |
|------|-------|
| Ayarlar | `<yapılandırma dizini>/Katip/config.json` |
| llama-server, modeller | `<yapılandırma dizini>/Katip/llama-server/`, `models/` |
| Dil bilgisi modeli | `<yapılandırma dizini>/Katip/dilbilgisi/` |
| Bağlam modeli (BERTurk) | `<yapılandırma dizini>/Katip/baglam/` |
| Anlamsal arama modeli ve paragraf vektörleri | `<yapılandırma dizini>/Katip/anlam/` (`vektorler.bin`, 256 MB'ı aşınca sıfırlanır) |
| Kişi/yer, noktalama ve duygu modelleri | `<yapılandırma dizini>/Katip/varlik/`, `noktalama/`, `duygu/` |
| Metin tanıma modeli (`tur.traineddata`) | `<yapılandırma dizini>/Katip/ocr/` |
| İlk açılış indirme sırası, dışa aktarma heceleme tercihi | Web görünümü yerel deposu |
| Örnek metin | `ornekler/pembe-incili-kaftan.md`, derlemede arayüze gömülür |
| `.tarz` profilleri | `<yapılandırma dizini>/Katip/profiles/` |
| Sözlük veritabanı | Uygulama kaynak dizini (`sozluk.db`); geliştirmede `veri/sozluk.db` |
| Arayüz tercihleri (güncelleme denetimi dâhil), kullanıcı sözlüğü | Web görünümü yerel deposu |

## 6. Sınama

- `src-tauri`: birim testleri + sahte HTTP sunucusuyla akış, iptal, `Range` ile sürdürme; sözleşme testi; gerçek `sozluk.db` üzerinde biçim testi.
- `crates/katip-dilbilgisi`: kelime parçalama, kural ve eşik testleri; gerçek modelle çalışan testler `KATIP_GEC_MODEL`, `KATIP_BERTURK`, `KATIP_VARLIK_MODEL`, `KATIP_NOKTALAMA_MODEL` ve `KATIP_DUYGU_MODEL` ortam değişkenleri verilince koşar (`src-tauri` için `KATIP_GEC_DIZIN`, `KATIP_BERTURK_DIZIN`, `KATIP_VARLIK_DIZINI` ve `KATIP_DIZIN_METNI`; anlamsal arama için `KATIP_ANLAM_MODEL` ve `KATIP_LLAMA_SERVER`; dışa aktarma örnek dosyaları için `KATIP_DISA_AKTAR`; metin tanıma için `KATIP_OCR_MODEL`, ölçüm için ayrıca `KATIP_OCR_DIZINI` ve `KATIP_OCR_METIN`).
- `crates/katip-sozluk`, `tools/sozluk-derle`: normalleştirme, birleştirme ve ayrıştırıcı testleri.
- Ön yüz: `npm run check` (svelte-check).
- Uçtan uca: `testler/` klasörü. Örnek metinler arka uçtan geçirilir (`src-tauri/tests/ornek_metinler.rs`), derlenmiş uygulama Windows'ta gerçek pencere üzerinden denenir (`testler/arayuz`, Playwright). Hepsi `npm run surum-denetimi` ile çalışır; CI'da `denetim.yml` aynı işi yapar ve sürüm paketleri bu denetim geçmeden derlenmez. Ayrıntı: `testler/README.md`.
- Arayüzden Rust'a giden çağrılar ve dosya/onay pencereleri `src/lib/api/kopru.ts` üzerinden geçer (arayüz testlerinin kancası oradadır).

## 7. Bilinen sınırlamalar

- En düşük macOS sürümü 13.3'tür (`tauri.conf.json` › `bundle.macOS.minimumSystemVersion`). Tailwind 4 Safari 16.4 ister ve WebKit sistemden gelir; ayrıca `rfd`/`objc2-app-kit` macOS 11 ile gelen `UniformTypeIdentifiers` framework'üne bağlanır, bu yüzden 10.15'te uygulama açılışta çöker.
- Gerçek `llama-server` ve modelle uçtan uca çalışma bu sürümde denenmedi (testler sahte sunucu kullanır).
- Uygulama yalnızca Windows x64'te çalıştırılıp denenmiştir; Windows arm64, macOS ve Linux paketleri derlenmiş, henüz doğrulanmamıştır.
- Dil bilgisi denetimi bazı yanlışları kaçırır (ör. *farkettim*); "sen de kalmış → sende" kuralı yanlış alarmı artırdığı için varsayılan olarak kapalıdır.
- Kişi/yer, noktalama ve duygu modelleri edebî metinle eğitilmedi (kişi/yer modeli haber metniyle, duygu modeli Türkçe NLI veri kümeleriyle). Noktalama eşikleri kesinlik için yüksek tutuldu, virgüllerin çoğu kaçar; duygu tonu tahminî bir eğilimdir; konuşma atfı yalnızca adıyla anılan konuşmacıyı bulur.
- Metin tanıma yalnızca sentetik sayfalarla ölçüldü. Düzeltme katmanı, motorun tanımadığı ve belgede bir kez geçen doğru bir sözcüğü (ör. *gari*, *mevali*) ya da listede olmayan yabancı bir adı değiştirebilir.
- AI onayında zengin biçimlendirme düz metne döner; `.kitap` geçmişi yapısal değil, metin olarak saklanır.
- Biçimbilim: cümle bağlamına göre belirsizlik giderme yok; birleşik adların iyelikli çekimi ve kısa çizgili/şapkalı kelimelerin üretimi hatalı olabilir.
- Sözlük verisinde eş/zıt anlam gürültüsü ve sezgisel deyim/atasözü ayrımı vardır ([Veri kaynakları](kaynaklar.md)).
- Uygulama çökerse `llama-server` süreci açık kalabilir (olağan kapanışta sonlandırılır).

## 8. Kapsam dışı

IDML/EPUB çıktı (DOCX ve düz metin dışa aktarma vardır), eşzamanlı takım düzenlemesi ve birleştirme çatışması yönetimi.
