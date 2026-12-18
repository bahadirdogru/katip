---
title: "Mimari"
description: "Katip'in teknik mimarisi, teknoloji kararları, veri akışları ve bilinen sınırlamaları."
---
# Katip — Teknik Mimari

> Bu dosya **Mimari** — sistemin teknik mimarisi, teknoloji kararları ve veri akışları. Kurulum: [README](https://github.com/bahadirdogru/katip/blob/main/README.md). AI asistan özeti: [LLM.md](https://github.com/bahadirdogru/katip/blob/main/LLM.md). Arayüz: [Tasarım rehberi](tasarim.md). Veri kaynakları: [Veri kaynakları](kaynaklar.md).

## 1. Vizyon

Katip, bireysel yazar ve editörün metne odaklanmasını hedefleyen, tamamen çevrimdışı bir Türkçe metin düzenleyicidir. Dil desteği iki katmandır: her zaman hazır olan **LLM'siz dil araçları** (dil bilgisi denetimi isteğe bağlı küçük bir model indirir) ve isteğe bağlı **yerel LLM düzeltme**. İşbirliği, her şeyi tek dosyada taşıyan `.kitap` paketleriyle e-posta üzerinden yürür; takım/yetki yönetimi ve eşzamanlı düzenleme kapsam dışıdır.

## 2. Teknoloji kararları

| Karar | Gerekçe |
|-------|---------|
| **Tauri 2 + Rust** (önceki sürüm Go/Wails v3) | Kararlı masaüstü çatı, tipli komut arayüzü, küçük ikili, tek dilde backend ve veri araçları |
| **SvelteKit statik SPA** (`adapter-static`, SSR kapalı) | Dosya tabanlı yapı ve `$lib` düzeni; sunucu yok |
| **shadcn-svelte + Tailwind 4** | Erişilebilir, kopyalanabilir bileşenler; tema belirteçleri `src/app.css` içinde |
| **TipTap 2 / ProseMirror** | Zengin metin; fark, yazım ve yorum gösterimleri dekorasyon eklentileriyle |
| **llama-server alt süreci** | OpenAI uyumlu HTTP; modelden bağımsız (herhangi bir GGUF); C bağlaması yok |
| **akana-core** (biçimbilim) | Saf Rust, Zemberek kök sözlüğü üzerine çözümleyici + üretici; JVM/Python gerektirmez |
| **candle** (dil bilgisi denetimi, bağlama göre sıralama) | BERT modellerini saf Rust'ta, işlemcide çalıştırır; ONNX Runtime, Python ya da ek DLL gerektirmez. GECTurk etiketleyicisi ile BERTurk dil modeli aynı gövde kodunu paylaşır |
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
│  ├ anlam  Bilge-embedding-1B, ayrı llama-server (gömme kipi)    │
│  └ kitap, tarz, diff, hardware, config  stores/                  │
│        │ HTTP /v1/chat/completions (SSE)                         │
│        ▼                                                         │
│  llama-server alt süreci + GGUF model                            │
└──────────────────────────────────────────────────────────────────┘
        veri hattı (derleme zamanı): tools/sozluk-derle → veri/sozluk.db
```

**Sözleşme:** `src/lib/api/{types,commands,events,dil,dilbilgisi,sozluk}.ts`. Her sarmalayıcı aynı adlı bir `#[tauri::command]` ile eşleşir; `cargo test` komut ve argüman adlarını bu dosyalardan okuyup karşılaştırır. Komutlar `Result<T, String>` döner; hata metinleri kullanıcıya gösterilen Türkçe cümlelerdir.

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

`llama-server`: GitHub sürümlerinden işletim sistemi/mimari/backend'e göre arşiv seçilir (CUDA için çalışma zamanı arşivi de), açılır, yol ayarlara yazılır. Model: HuggingFace'ten `.part` dosyasına, `Range` ile kaldığı yerden. Dil bilgisi ve bağlam modelleri: HuggingFace'teki sabit bir sürümden, aynı `.part` düzeniyle; kurulmadan önce SHA-256 ile doğrulanır. İlerleme `download-progress` olayıyla bildirilir.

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

### 4.7 Anlamsal arama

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

Aynı model saf Rust'ta (candle) da denendi: vektörler llama.cpp ile 0,99995 benzerlikte çıktı, ama candle'ın nicemlenmiş çarpımı ağırlıkları her token için yeniden okuduğundan 3 ile 10 kat yavaştı (i7-6700'de saniyede 10–37 token; llama.cpp ~98). Bu yüzden `llama-server` seçildi.

### 4.8 Sözlük veri hattı

`tools/sozluk-derle` kaynakları `veri/.onbellek/` altına indirir (sha256 kaydıyla), `veri/yerel/` altındaki yerel dosyaları okur, ayrıştırır ve birleştirir:

- Madde başları Türkçeye duyarlı biçimde normalleştirilir (İ→i, I→ı); aksansız anahtar ayrıca tutulur.
- Aynı tanım birden çok kaynakta varsa tek kayıt kalır, tüm kaynakları bit maskesiyle etiketlenir; yakın yinelenenler de birleştirilir.
- Eş/zıt anlam çiftleri sırasız ve tekil saklanır; çelişkiler kaynak önceliğine göre çözülür.
- Çıktı belirlenimlidir: aynı girdiler birebir aynı dosyayı üretir. `--haric <kod>` bir kaynağı dışarıda bırakır.

Şema ve kaynak tablosu: `crates/katip-sozluk/src/sema.rs`. Kaynak dökümü: `veri/KAYNAKLAR.json`.

### 4.9 `.kitap` paketi

ZIP içinde meta veri (başlık, yazar, özet, yazı tipi), içerik (HTML), yorumlar ve geçmiş. Kaydetme geçici dosya + yeniden adlandırma ile yapılır. Go sürümünün dosyalarıyla uyumludur.

## 5. Veri depolama

| Veri | Konum |
|------|-------|
| Ayarlar | `<yapılandırma dizini>/Katip/config.json` |
| llama-server, modeller | `<yapılandırma dizini>/Katip/llama-server/`, `models/` |
| Dil bilgisi modeli | `<yapılandırma dizini>/Katip/dilbilgisi/` |
| Bağlam modeli (BERTurk) | `<yapılandırma dizini>/Katip/baglam/` |
| Anlamsal arama modeli ve paragraf vektörleri | `<yapılandırma dizini>/Katip/anlam/` (`vektorler.bin`, 256 MB'ı aşınca sıfırlanır) |
| Örnek metin | `ornekler/pembe-incili-kaftan.md`, derlemede arayüze gömülür |
| `.tarz` profilleri | `<yapılandırma dizini>/Katip/profiles/` |
| Sözlük veritabanı | Uygulama kaynak dizini (`sozluk.db`); geliştirmede `veri/sozluk.db` |
| Arayüz tercihleri (güncelleme denetimi dâhil), kullanıcı sözlüğü | Web görünümü yerel deposu |

## 6. Sınama

- `src-tauri`: birim testleri + sahte HTTP sunucusuyla akış, iptal, `Range` ile sürdürme; sözleşme testi; gerçek `sozluk.db` üzerinde biçim testi.
- `crates/katip-dilbilgisi`: kelime parçalama, kural ve eşik testleri; gerçek modelle çalışan testler `KATIP_GEC_MODEL` ve `KATIP_BERTURK` ortam değişkenleri verilince koşar (`src-tauri` için `KATIP_GEC_DIZIN`, `KATIP_BERTURK_DIZIN`; anlamsal arama için `KATIP_ANLAM_MODEL` ve `KATIP_LLAMA_SERVER`).
- `crates/katip-sozluk`, `tools/sozluk-derle`: normalleştirme, birleştirme ve ayrıştırıcı testleri.
- Ön yüz: `npm run check` (svelte-check). Arayüz için otomatik test yoktur.

## 7. Bilinen sınırlamalar

- En düşük macOS sürümü 13.3'tür (`tauri.conf.json` › `bundle.macOS.minimumSystemVersion`). Tailwind 4 Safari 16.4 ister ve WebKit sistemden gelir; ayrıca `rfd`/`objc2-app-kit` macOS 11 ile gelen `UniformTypeIdentifiers` framework'üne bağlanır, bu yüzden 10.15'te uygulama açılışta çöker.
- Gerçek `llama-server` ve modelle uçtan uca çalışma bu sürümde denenmedi (testler sahte sunucu kullanır).
- Uygulama yalnızca Windows x64'te çalıştırılıp denenmiştir; Windows arm64, macOS ve Linux paketleri derlenmiş, henüz doğrulanmamıştır.
- Dil bilgisi denetimi bazı yanlışları kaçırır (ör. *farkettim*); "sen de kalmış → sende" kuralı yanlış alarmı artırdığı için varsayılan olarak kapalıdır.
- AI onayında zengin biçimlendirme düz metne döner; `.kitap` geçmişi yapısal değil, metin olarak saklanır.
- Biçimbilim: cümle bağlamına göre belirsizlik giderme yok; birleşik adların iyelikli çekimi ve kısa çizgili/şapkalı kelimelerin üretimi hatalı olabilir.
- Sözlük verisinde eş/zıt anlam gürültüsü ve sezgisel deyim/atasözü ayrımı vardır ([Veri kaynakları](kaynaklar.md)).
- Uygulama çökerse `llama-server` süreci açık kalabilir (olağan kapanışta sonlandırılır).

## 8. Kapsam dışı

DOCX/IDML/EPUB çıktı, eşzamanlı takım düzenlemesi ve birleştirme çatışması yönetimi.
