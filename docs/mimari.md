---
title: "Mimari"
description: "Katip'in teknik mimarisi, teknoloji kararları, veri akışları ve bilinen sınırlamaları."
---
# Katip — Teknik Mimari

> Bu sayfa sistemin teknik mimarisini, teknoloji kararlarını ve veri akışlarını anlatır. Kurulum: [Kurulum ve indirme](baslarken.md). AI asistan özeti: [LLM.md](https://github.com/bahadirdogru/katip/blob/main/LLM.md). Arayüz: [Tasarım rehberi](tasarim.md). Veri kaynakları: [Veri kaynakları](kaynaklar.md).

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
| **akana-core + hunspell-wasm** (yazım denetimi) | Kelimenin doğru yazılıp yazılmadığına arka uç karar verir (`dil_yazim_denetle`: çözümleyici, bilinen yanlışlar listesi, sözlükteki özel ad tablosu); böylece düzeltme işaretli yazımlar, kısaltmalar ve özel adlar işaretlenmez. Web görünümündeki hunspell sözlüğü önerileri üretir; arka uç geçersiz önerileri süzer ve kendi önerisini ekler (`dil_yazim_onerisi`) |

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
│  ├ ice_aktar, icml_oku   docx/icml/pdf/txt → HTML               │
│  ├ disa_aktar, icml      bloklar → docx/icml/txt                │
│  ├ ocr/  metin tanıma (Tesseract), sayfa çizimi (hayro)         │
│  └ kitap, tarz, diff, hardware, config, paths, state  stores/   │
│        │ HTTP /v1/chat/completions (SSE)                         │
│        ▼                                                         │
│  llama-server alt süreci + GGUF model                            │
└──────────────────────────────────────────────────────────────────┘
        veri hattı (derleme zamanı): tools/sozluk-derle → veri/sozluk.db
```

### 3.1 Arka uç modülleri (`src-tauri/src`)

| Modül | İş |
|-------|----|
| `lib.rs` | Uygulamayı kurar: eklentiler (dialog, opener, updater, process), `AppState`, komut işleyicisi; kapanışta `llama-server` süreçlerini sonlandırır |
| `commands.rs` | Arayüze açılan bütün komutlar (90 komut, `katip_commands!` listesi) ve olay adları |
| `state.rs` | Paylaşılan durum: ayarlar, LLM istemcisi, süreç yöneticisi, indirme yuvaları, model yaşam döngüleri |
| `config.rs` | `config.json`: model ve `llama-server` yolu, host, port, bağlam, iş parçacığı, GPU katmanı, backend, sistem istemi, açılışta başlatma, HuggingFace belirteci |
| `paths.rs` | Veri dizini ve alt dizinler; `KATIP_VERI_DIZINI` ortam değişkeni dizini başka yere çevirir (arayüz testleri için) |
| `hardware.rs` | RAM, çekirdek, GPU algılama (`nvidia-smi`); `compute_fit_status`, `recommended_model_id`, iş parçacığı sayısı |
| `llm/client.rs` | Sistem istemi, sohbet isteği (akışlı), iptal, çıktı temizliği |
| `llm/manager.rs` | `llama-server` süreci: başlatma, sağlık yoklaması, günlük, hata sınıflama, durdurma |
| `llm/downloader.rs` | `llama-server` arşivini seçme, indirme, açma; `Range` ile sürdürülebilir dosya indirme |
| `llm/models.rs`, `fit.rs`, `model_manage.rs` | Model kataloğu, donanıma uygunluk bilgisi, kurulu modeller, silme, disk kullanımı, HuggingFace içe aktarması |
| `dil/` | Biçimbilim (`cozumle`, `cekim`, `etiket`), kök sayımı (`sayim`), istatistik ve üslup (`istatistik`, `uslup`), yazım tutarlılığı (`tutarlilik`), noktalama kuralları (`noktalama`), editör okuması (`editoryal`) |
| `sozluk.rs` | `sozluk.db` okuyucusu (`katip-sozluk` kitaplığı) |
| `dilbilgisi.rs`, `cozumleme.rs`, `anlam.rs` | İndirilen modeller: GECTurk ve BERTurk; kişi/yer, noktalama, duygu; Bilge-embedding-1B |
| `ice_aktar.rs`, `icml_oku.rs`, `disa_aktar.rs`, `icml.rs`, `ocr/` | İçe ve dışa aktarma, metin tanıma |
| `kitap.rs`, `tarz.rs`, `diff.rs` | `.kitap` paketi, `.tarz` profilleri, kelime bazlı fark |

### 3.2 Komut aileleri

| Aile | Komutlar |
|------|----------|
| Yapay zekâ düzeltme | `improve_paragraph`, `improve_selection`, `cancel_improvement`, `get_improve_stream_progress`, `generate_plot_summary`, `check_consistency` |
| Tarz | `get_tarz_profiles`, `check_tarz_style` |
| Ayarlar ve sunucu | `get_config`, `update_config`, `get_llm_status`, `get_server_log`, `start_llm_server`, `stop_llm_server`, `check_setup_status` |
| `llama-server` kurulumu | `check_llama_server`, `download_llama_server`, `download_llama_server_for_backend`, `reextract_llama_server`, `get_download_progress` |
| Sohbet modelleri | `get_model_catalog`, `get_installed_models`, `download_model`, `get_model_download_progress`, `select_model`, `delete_model`, `get_disk_usage`, `list_hugging_face_gguf`, `download_hugging_face_model` |
| Donanım | `get_hardware_profile`, `refresh_hardware_profile`, `get_system_monitor` |
| Dosya | `save_kitap`, `load_kitap`, `belge_ice_aktar`, `belge_disa_aktar`, `ocr_ice_aktar`, `ocr_iptal` |
| Biçimbilim ve metin | `dil_cozumle`, `dil_cekimle`, `dil_hecele`, `dil_yazim_denetle`, `dil_yazim_onerisi`, `dil_deasciify`, `dil_kok_sayimi`, `dil_bolum_olcumleri`, `dil_kok_bicimleri`, `dil_uyarla`, `dil_editor_degerlendir`, `noktalama_kurallari` |
| Sözlük | `sozluk_ara`, `sozluk_onerile`, `sozluk_es_anlamlilar`, `sozluk_zit_anlamlilar`, `sozluk_deyim_ara`, `sozluk_rastgele_atasozu`, `sozluk_kaynaklar`, `sozluk_istatistik`, `sozluk_yanlis_yazim`, `sozluk_yazim`, `sozluk_ozel_ad`, `sozluk_bulmaca_ara`, `sozluk_etkisiz_kelimeler`, `sozluk_metin_istatistigi` |
| Dil bilgisi ve bağlam modelleri | `dilbilgisi_durumu`, `dilbilgisi_indir`, `dilbilgisi_indirme_durumu`, `dilbilgisi_sil`, `dilbilgisi_denetle`; `baglam_durumu`, `baglam_indir`, `baglam_indirme_durumu`, `baglam_sil`, `baglam_sirala` |
| Küçük modeller | `kucuk_model_durumu`, `kucuk_model_indir`, `kucuk_model_indirme_durumu`, `kucuk_model_sil`; `adlar_tara`, `adlar_dizini`, `noktalama_denetle`, `duygu_tara` |
| Anlam | `anlam_durumu`, `anlam_indir`, `anlam_indirme_durumu`, `anlam_sil`, `anlam_dizinle`, `anlam_ara`, `anlam_benzerler`, `anlam_tekrarlar`, `anlam_bolum_benzerligi` |

Arka uçtan arayüze üç olay gider: `improve-stream` (akan düzeltme metni), `download-progress` (indirme ilerlemesi), `ocr-ilerleme` (metin tanımada sayfa/toplam).

**Sözleşme:** `src/lib/api/` altında komut sarmalayıcıları (`commands.ts`, `dil.ts`, `dilbilgisi.ts`, `cozumleme.ts`, `sozluk.ts`), türler (`types.ts`) ve olaylar (`events.ts`) durur. Her sarmalayıcı aynı adlı bir `#[tauri::command]` ile eşleşir; `cargo test` komut ve argüman adlarını bu beş sarmalayıcı dosyasından okuyup kayıtlı komutlarla karşılaştırır. Komutlar `Result<T, String>` döner; hata metinleri kullanıcıya gösterilen Türkçe cümlelerdir. `invoke` ile dosya seçme ve onay pencereleri tek bir yerden, `src/lib/api/kopru.ts` üzerinden çağrılır.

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

Modlar: `fix`, `shorten`, `flow`, `formal` (arayüzde Düzelt, Kısalt, Akıcılaştır, Resmileştir). Hikâye özeti doluysa sistem isteminin sonuna bağlam olarak eklenir. İstek `temperature` 0,15 ve `top_p` 0,9 ile, akışlı (`stream`) gider; yanıt uzunluğuna sınır konmaz. Bir istek en çok 600 saniye bekler. İptal, süren HTTP isteğini keser.

Çıktı temizliği (`clean_llm_output`) `<DÜZELT>` etiketlerini, "Düzeltilmiş metin:" türü önekleri ve yanıtın tamamını saran tırnağı atar; cümle içindeki tırnak kalır.

Toplu tarama (**Tümünü Tara**) en az 10 karakterlik paragrafları seçili modla sırayla işler (llama-server tek istek işler); duraklatılıp sürdürülebilir, iptal edilebilir.

Aynı istemci iki iş daha yapar; ikisi de akışsızdır:

- `generate_plot_summary` (Özet paneli › **Otomatik Bağlam Çıkar**): metinden hikâye özeti üretir (`temperature` 0,3). Arayüz en az 50 karakterlik metin ister.
- `check_consistency` (Özet paneli › **Tutarlılık Tara**): bir paragrafı özetle karşılaştırır (`temperature` 0,2). Arayüz en az 20 karakterlik paragrafları sırayla gönderir; tarama düğmeden durdurulabilir.

**Tarz Denetimi** (`check_tarz_style`, `tarz.rs`) LLM kullanmaz: seçili `.tarz` profilindeki "şunu yazma, bunu yaz" kurallarını paragraflara uygular ve aynı düzeltme kartlarını üretir.

### 4.2 llama-server yaşam döngüsü

```
start_llm_server → server_config_from (ayarlar + donanım profili) → Manager::start
  → llama-server -m <model> --host <host> --port <port> -c <bağlam> -t <iş parçacığı>
                 --reasoning-budget 0 [-ngl <katman>]
  → stdout/stderr → halka tampon (8192 bayt) → get_server_log
  → /health 2 sn arayla yoklanır, en çok 180 sn
  → get_llm_status { running, healthy, ... } (arayüz 5 sn'de bir sorar)
```

- **Varsayılanlar** (`config.rs`): host `127.0.0.1`, port `8089`, bağlam `4096`. İş parçacığı sayısı ayarlanmamışsa çekirdek sayısıdır, 1 ile 8 arasına sıkıştırılır.
- **`--reasoning-budget 0`**: düşünen modeller (Qwen3 tabanlılar, ör. Trendyol-LLM-8B-T1) düşünmeye ayrılan belirteçleri tüketip boş yanıt döndürebildiği için düşünme kapatılır.
- **GPU katmanı** (`-ngl`): backend `cpu` ise ya da GPU hızlandırma yoksa hiç verilmez. GPU varsa ve ayar 0 ise bütün katmanlar (`-ngl 999`), ayar pozitifse o kadar katman gider. Backend ayarı boş ya da `auto` ise donanımın önerdiği backend kullanılır.
- **Açılış süresi:** sunucu 180 saniye içinde `/health` yanıtı vermezse "Sunucu 3 dakika içinde hazır olmadı" hatası kaydedilir. Süre, Gemma 4 12B'nin işlemcide bir dakikayı aşan yüklemesine göre 0.7.0'da 60 saniyeden 180'e, istek süresi 120 saniyeden 600'e çıkarıldı ([model ölçümü](https://github.com/bahadirdogru/katip/blob/main/testler/model-olcumu/README.md)).
- **Açılışta başlatma:** arayüz açılışta `check_setup_status` sorar; durum `ready` ise ve `autoStartLLM` kapatılmadıysa sunucuyu kendisi başlatır.
- **Çökme:** süreç kendiliğinden kapanırsa günlük kalıplarından hata türü çıkarılır ve kod önekli bir ileti üretilir: `BELLEK_YETERSIZ`, `MODEL_BOZUK`, `MODEL_YÜKLENEMEDI`, `PORT_KULLANILIYOR`, `MODEL_BULUNAMADI`; hiçbiri değilse çıkış kodu yazılır. Ayarlar › Motor & Sunucu bu koda göre uyarı kutusu gösterir.
- **Durdurma:** Unix'te önce SIGTERM, 5 saniye içinde kapanmazsa zorla; Windows'ta doğrudan sonlandırılır. Uygulama kapanırken hem sohbet sunucusu hem gömme sunucusu (bkz. 4.8) sonlandırılır.

#### Model kataloğu ve donanıma uygunluk

Katalog (`llm/models.rs`, `MODEL_CATALOG`) iki modeldir:

| Kimlik | Model | Dosya | Boyut | Etiketteki en az RAM | Not |
|--------|-------|-------|-------|----------------------|-----|
| `trendyol-8b-t1-q4km` | Trendyol-LLM-8B-T1 | `Trendyol.Trendyol-LLM-8B-T1.Q4_K_M.gguf` | 5.027.783.584 bayt (~5.0 GB) | 8 GB | Varsayılan |
| `gemma4-12b-qat-q4` | Gemma 4 12B | `gemma-4-12b-it-qat-q4_0.gguf` | 6.975.879.296 bayt (~7.0 GB) | 16 GB | Çok dilli |

0.6.1 ve öncesindeki katalogda duran dört model (Turkcell-LLM-7b-v1, OpenR1-Qwen-7B-Turkish, Qwen2.5-3B-Instruct, BitNet b1.58-2B-4T) 0.7.0'da çıkarıldı: Katip'in kendi düzeltme isteğiyle 12 örnek paragrafta ölçüldüklerinde metni yeniden yazdılar, düşünme metnini çıktıya döktüler ya da hiç yüklenemediler. 0.7.0 için eklenen Gemma 4 E4B ile Kumru-2B aynı ölçümde elendi ve hiç yayımlanmadı. Önceden indirilmiş dosyalara dokunulmaz. Kataloğa model eklemeden önce aynı ölçüm yapılır (bkz. 6.4).

`get_model_catalog` her modele bir uygunluk durumu ekler (`llm/fit.rs` → `hardware::compute_fit_status`):

| Koşul | Durum | Arayüzdeki rozet |
|-------|-------|------------------|
| Dosya, toplam RAM'in %80'inden büyük | `wont_fit` | Sığmaz |
| GPU hızlandırma var ve dosya en büyük VRAM'in %80'inden büyük | `may_be_slow` | Yavaş olabilir |
| GPU hızlandırma yok ve dosya toplam RAM'in %50'sinden büyük | `may_be_slow` | Yavaş olabilir |
| Öteki durumlar | `fits` | Sığar |

Örnek: GPU'suz 8 GB'lık bilgisayarda Trendyol "Yavaş olabilir", 4 GB'lık bilgisayarda iki model de "Sığmaz" çıkar (`fit.rs` testleri).

`hardware::recommended_model_id` toplam RAM 14 GB'ın altındaysa `trendyol-8b-t1-q4km`, 14 GB ve üstündeyse `gemma4-12b-qat-q4` döner (eşik 14'tür, çünkü 16 GB'lık bilgisayarlar 15 GB dolayında bellek bildirir). `check_setup_status` bu modeli `recommendedModelID` alanında verir. Arayüz bu alanı şu an göstermez; Model Merkezi'nde görünen, katalogdaki "Varsayılan" rozeti ile uygunluk rozetidir.

`check_setup_status` kurulum durumunu şu sırayla belirler: `zip_found` (arşiv var, açılmamış), `llama_missing`, `model_partial` (yarım indirme var), `model_missing`, `ready`. Önerilen model kurulu değilse ama ayarlardaki seçili model dosyası yerindeyse (katalogdan çıkarılmış eski bir model, öteki katalog modeli ya da HuggingFace'ten alınmış bir dosya) kurulum yine tamam sayılır. Aynı komut kurulu `llama-server` ve model yolunu, boşsa, ayarlara kendisi yazar.

### 4.3 İndirme

`llama-server`: GitHub'daki `ggml-org/llama.cpp` sürümlerinden işletim sistemi/mimari/backend'e göre arşiv seçilir (CUDA için çalışma zamanı arşivi de), açılır, yol ayarlara yazılır. Son kararlı sürümde uygun arşiv yoksa gecelik sürüme bakılır. Sohbet modeli: HuggingFace'ten `.part` dosyasına, `Range` ile kaldığı yerden; katalog dışı bir depodaki GGUF dosyaları `list_hugging_face_gguf` ile listelenir, `download_hugging_face_model` ile indirilir (kapalı depolar için ayarlardaki HuggingFace belirteci kullanılır). Dil bilgisi, bağlam, noktalama, kişi/yer, duygu ve anlamsal arama modelleri: HuggingFace'teki sabit bir sürümden (`ModelDosyasi`: ad, URL, bayt boyutu, SHA-256), aynı `.part` düzeniyle; kurulmadan önce SHA-256 ile doğrulanır. Metin tanıma modeli de aynı düzenle, GitHub'daki `tessdata_fast` deposunun sabit bir işlemesinden (commit) iner. Model, dosyası beklenen boyuttaysa kurulu sayılır. İlerleme `download-progress` olayıyla bildirilir.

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
  dil_deasciify    → Türkçe karaktersiz yazılmış seçimi düzeltir (Metin › ASCII → Türkçe)
  dil_kok_bicimleri → bir kelimenin kökünü paylaşan, metindeki bütün biçimler (Bul ve değiştir › Çekimleriyle)
  noktalama_kurallari → kurala dayalı noktalama denetimi (paragrafların hepsi birlikte; `virgul` anahtarı
                        TDK'nin virgül koymadığı yerleri de arar), model gerekmez
  dil_editor_degerlendir → Editör sekmesi: bölümler, kişi adları ve hedef okur (`ilk-okuma` | `cocuk` |
                        `genc` | `yetiskin`; arayüzde 6–8 yaş, 9–11 yaş, 12–14 yaş, Yetişkin) verilir;
                        devrik cümleler, kip geçişleri, yarım kalan yerler, kişi özellikleri,
                        hedef okura yabancı kelimeler, bölümler arası üslup döner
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

İndirme, durum ve silme tek komut ailesiyle yapılır: `kucuk_model_durumu`, `kucuk_model_indir`, `kucuk_model_indirme_durumu`, `kucuk_model_sil` (argüman `tur`: `varlik` | `noktalama` | `duygu` | `ocr`; sonuncusu [metin tanıma](#414-metin-tanıma-ocr) modelidir); her türün kendi indirme yuvası vardır.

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

ZIP içinde meta veri (`metadata.json`: başlık, yazar, oluşturma ve güncelleme zamanı, hikâye özeti, yazı boyutu, yazı tipi), içerik (`content.html`), yorumlar (`comments.json`) ve geçmiş (`history.json`). İçerik TipTap'in ürettiği HTML'dir; dipnot `<span data-dipnot role="doc-footnote">metin</span>`, yabancı söz `<span lang="en" class="yabanci">` olarak saklanır (`src/lib/editor/dipnot.ts`, `yabanci.ts`). 0.5.0 ve öncesi aynı HTML'i `content.md` adıyla yazardı; okuyucu iki adı da kabul eder (ikisi de varsa yenisi geçerlidir), yazıcı eski sürümler boş belge açmasın diye ikisini de yazar. Kaydetme geçici dosya + yeniden adlandırma ile yapılır. Go sürümünün dosyalarıyla uyumludur.

Arayüz tarafı `src/lib/editor/kitapFile.ts`'tedir. Açılan pakette yazı boyutu ve yazı tipi varsa editör ayarına uygulanır; öneriler, fark vurguları ve geri alma geçmişi sıfırlanır. Otomatik kayıt yoktur: belge **Kaydet** (`Ctrl+S`) ile yazılır. Kaydedilmemiş değişiklik `fileStore.dirty` ile izlenir (başlıkta dosya adının yanında nokta); pencere kapatılırken, başka dosya açılırken, örnek metin ya da içe aktarma öncesinde ve güncelleme kurulurken onay sorulur.

### 4.11 Dışa aktarma

```
Dosya › Dışa aktar (Word, InDesign, metin)... → kitapFile.exportDocument → TipTap JSON
  → bloklar (h1 | h2 | p; düzey, ortalı, hiza, alıntı; parçalar: kalın, italik, altı/üstü çizili, üst/alt simge, dil, dipnot)
  → belge_disa_aktar (yol, bloklar, hecele) → uzantıya göre:
      .docx (word/document.xml, A4, 2,5 cm; dipnot varsa word/footnotes.xml)
      .icml (src-tauri/src/icml.rs: adlı paragraf ve karakter stilleri, <Footnote>; heceleme yok)
      .txt  (dipnotlar [1] olarak, metinleri sonda)
```

Bloklara çevirme arayüzdedir (`disaAktarmaBloklari`): 1. düzey başlık `h1`, 2. ve sonraki düzeyler `h2` olur (asıl düzey `duzey` alanında taşınır). Liste öğeleri önekli paragraflara döner: madde listesi "• ", numaralı liste "1. ", görev listesi "☑ " / "☐ "; iç içe listeler girintilenir. Yatay çizgi ortalı bir "* * *" paragrafı, kod bloğu düz paragraf olur; alıntı ve tablo içindeki paragraflar düzleştirilir, görüntüler atlanır. Yorumlar dışa aktarılmaz. Dosya adına uzantı yazılmazsa `.docx` eklenir; arka uç yalnızca `.docx`, `.icml` ve `.txt` uzantılarını kabul eder. Açık belgeye dokunulmaz.

Parçalar kalın, italik, altı ve üstü çizili bilgisini taşır; satır sonu `\n`, Word'de `w:br` olur. **Hecele** açıksa (`disa_aktar.rs`, varsayılan açık, tercih web görünümü deposunda) 6+ harfli kelimelerin hece sınırlarına yumuşak tire (U+00AD; Word'de `w:softHyphen`) konur. Hece sınırları `dil` modülündeki hece kurallarından gelir; kesme işareti kelimeyi böler, rakam içeren kelimeler, tümü büyük harfli kısaltmalar ve web/e-posta adresleri atlanır, tek harf kalacak ilk ve son sınır konmaz.

### 4.12 Yazım tutarlılığı ve üslup uyarıları

`sozluk_metin_istatistigi` sonucundaki `tutarlilik` alanı `src-tauri/src/dil/tutarlilik.rs`'ten gelir: metin tek geçişte sözcüklere ayrılır, biçimbilim motoru yalnızca aday sözcüklerde çalışır. Dört grup türü: `sapka` (şapkalı/şapkasız; aynı şapkasız yazılış ya da aynı kök), `bitisik` (ayrı ya da tek kısa çizgiyle yazılmış iki sözcüğün birleşimi metinde tek sözcük olarak da geçiyorsa; 5 harfe kadar ek farkı hoş görülür), `kesme` (metinde kesmeyle görülen ad + ek birleşiminin kesmesiz yazılışı; bilinen özel ad ya da sıradan kelime okunabilenler atlanır), `buyuk-harf` (cümle ortasında iki biçim de en az ikişer kez). Anlamı farklı olabilen yaygın kelimeler sabit listelerle not alır ya da dışarıda kalır; en çok 60 grup döner. `dil/uslup.rs` ayrıca art arda en az üç aynı kelimeyle başlayan cümleleri ve bağlaç/dolgu kelimelerinin binde sıklığını (sabit eşikler, ≥ 300 kelimelik metin, ≥ 5 geçiş) verir. Konumlar UTF-16 birimiyledir.

### 4.13 İçe aktarma

`belge_ice_aktar` (`src-tauri/src/ice_aktar.rs`) dosyayı uzantısına göre okur ve düzenleyicinin anladığı sade HTML'e çevirir: başlık düzeyleri, paragraf, alıntı, hiza, kalın, italik, altı ve üstü çizili, üst ve alt simge, yabancı söz, dipnot, satır sonu. Görüntü, tablo düzeni ve sayfa yapısı alınmaz. Katip'in dışa aktardığı her biçim geri okunabilir.

| Uzantı | Okuma |
|--------|-------|
| `.docx` | `word/document.xml` ve dipnotlar; paragraf biçemlerinden başlık düzeyi |
| `.icml` | `icml_oku.rs`: Katip'in yazdığı dosyalar eksiksiz okunur; InDesign'ın yazdığı dosyada "Başlık N" / "Heading N" ve "Alıntı" / "Quote" stil adları tanınır, ötekiler gövde paragrafı olur. Yabancı sözün dili taşınmaz (`und`) |
| `.pdf` | `pdf-extract` ile sayfa metni; paragraf ve satır bölmeleri tahminîdir, biçimlendirme alınmaz. Metinsiz sayfalar sayılır (`taranmisSayfa`) |
| `.txt`, `.md` | UTF-8 değilse Windows-1254 varsayılır; boş satırla ayrılmış bloklar paragraftır, hiç boş satır yoksa her satır bir paragraftır |
| Görüntüler | Bu komutla okunmaz; `ocr_ice_aktar` ile metin tanımadan geçer (bkz. 4.14) |

200 MB'tan büyük dosyalar reddedilir. Eski Word biçimi (`.doc`) desteklenmez; ileti dosyanın `.docx` olarak kaydedilmesini ister. Heceleme için yazılmış yumuşak tireler içe aktarırken atılır. Sonuç (`IceAktarilan`: HTML, ad, paragraf sayısı, not, taranmış sayfa sayısı, düzeltme sayısı) kaydedilmemiş yeni bir belge olarak açılır; özgün dosyaya dokunulmaz. İçe aktarma sürerken başka belge açılmaz.

### 4.14 Metin tanıma (OCR)

```
Dosya › İçe aktar / sürükle-bırak → kitapFile.importDocument
  ├ docx, icml, txt, md → belge_ice_aktar (icml: src-tauri/src/icml_oku.rs)
  ├ pdf → belge_ice_aktar → taranmisSayfa > 0 ise sorulur → ocr_ice_aktar
  │        (hiç metin yoksa: Oku / Vazgeç; bir kısmı metinsizse: Metin tanımayla oku / Yalnız metni al / Vazgeç)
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
| Arayüz tercihleri (tema, editör yazı tipi ve boyutu, güncelleme denetimi), kullanıcı sözlüğü | Web görünümü yerel deposu |

Yapılandırma dizini Windows'ta `%AppData%\Katip`, macOS'te `~/Library/Application Support/Katip`, Linux'ta `~/.config/Katip`'tir (`paths.rs`). `KATIP_VERI_DIZINI` ortam değişkeni verilirse bütün veri o dizinde tutulur; arayüz testleri uygulamayı böyle boş bir dizinle açar.

## 6. Sınama ve sürüm çıkarma

### 6.1 Sürüm denetimi

Yayımlamadan önce tek komut çalıştırılır: `npm run surum-denetimi` (`tools/surum-denetimi.mjs`). Adımlar sırayla çalışır; biri başarısız olsa da ötekiler denenir, sonunda özet basılır ve başarısız adım varsa komut hata koduyla çıkar.

| Adım | Ne yapar |
|------|----------|
| Sürüm numaraları | `package.json` sürümü ile `package-lock.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock` ve alt çubuktaki "Katip v…" yazısı (`AppFooter.svelte`) aynı mı; `docs/SURUM_<sürüm>.md` var mı. Sitedeki sürüm (`docs/_config.yml`) ve `docs/surumler.md` farklıysa yalnızca not düşülür: site, paketler yayımlandıktan sonra güncellenir |
| Arayüz tür denetimi | `npm run check` (svelte-check) |
| Rust biçimi | `cargo fmt --check` |
| Rust uyarıları | `cargo clippy --release --all-targets -- -D warnings` |
| Arka uç testleri | `cargo test --release` (birim testleri ve örnek metinler) |
| Uygulama derlemesi | `npm run test:derle`: `tauri build --no-bundle`, çıktı `katip-e2e.exe` adıyla kopyalanır |
| Arayüz testleri | `npm run test:arayuz` (Playwright; yalnızca Windows'ta, derleme başarısızsa atlanır) |

Seçenekler: `-- --hizli` (derleme ve arayüz testleri olmadan), `-- --derleme-yok` (var olan derlemeyle arayüz testleri), `-- --yaz` (anlık görüntüleri yeniden yazar; arayüz testinden sonra arka uç görüntüleri bir kez daha yazılır).

Öteki betikler (`package.json`): `dev`, `build`, `preview`, `check`, `test:arka` (`cargo test --release`), `test:derle`, `test:arayuz`, `tauri`.

### 6.2 `testler/` klasörü

```
testler/
  metinler/      Örnek metinler ve elle yazılmış beklentiler
  beklenen/      Anlık görüntüler: çıktının tamamı (kendiliğinden yazılır, git'te tutulur)
  arayuz/        Derlenmiş uygulamayı süren testler (Playwright)
  model-olcumu/  Katalogdaki sohbet modellerinin ölçümü (elle çalıştırılır)
src-tauri/tests/ornek_metinler.rs   Örnek metinleri arka uçtan geçiren test
```

- **Beklenti (elle yazılır):** `noktalama-yanlis.txt` (her satır yanlış bir örnek; kurallar yakalamalı), `noktalama-dogru.txt` (her satır doğru bir örnek; öneri çıkmamalı), `*.beklenti.json` (editör okuması için `bulunmali`, `bilinenKacak`, `bulunmamali`), `cekim.json` (bir kelimenin metindeki biçimleri ve çekimi koruyarak değiştirme).
- **Anlık görüntü (kendiliğinden yazılır):** `beklenen/` altında her noktalama önerisi, editör raporunun bütünü, Word ve InDesign dosyalarının içeriği durur. Davranış değişirse test değişen satırı gösterir; değişiklik isteniyorsa `-- --yaz` ile yeniden yazılır ve `git diff testler/beklenen` okunup onaylanır.
- **Bilinen kaçaklar** silinmez, işaretlenir (noktalama dosyalarında satır başına `? `, beklenti dosyalarında `bilinenKacak`). İşaretli örnek yakalanmaya başlarsa test bunu bildirir ve işaretin kaldırılmasını ister.
- **Arayüz testleri** (`arayuz/01-acilis` … `07-modeller`): uygulama `KATIP_E2E_KAPI` ile açılır (yalnızca o zaman WebView2'nin hata ayıklama kapısı açılır) ve boş bir veri diziniyle çalışır (`KATIP_VERI_DIZINI`). Gerçek Rust komutları çalışır; yalnızca dosya seçme ve onay pencereleri yerine `kopru.ts`'teki kanca (`window.__katipTest`) yanıt verir. Yeni kodda `invoke` ve pencere işlevleri bu dosyadan alınmalıdır. Dışa aktarmada arayüzün ürettiği bloklar `beklenen/bicimli.bloklar.json` ile karşılaştırılır; arka uç testi Word ve InDesign dosyalarını aynı dosyadan üretir. Başarısız testin raporu `src-tauri/target/e2e/` altına yazılır. Modele bağlı testler varsayılan çalıştırmada atlanır; `KATIP_E2E_VERI` ile modellerin kurulu olduğu bir dizin verilebilir.

Ayrıntı: [`testler/README.md`](https://github.com/bahadirdogru/katip/blob/main/testler/README.md).

### 6.3 Öteki testler

- `src-tauri`: birim testleri + sahte HTTP sunucusuyla akış, iptal, `Range` ile sürdürme; sözleşme testi; gerçek `sozluk.db` üzerinde biçim testi.
- `crates/katip-dilbilgisi`: kelime parçalama, kural ve eşik testleri; gerçek modelle çalışan testler `KATIP_GEC_MODEL`, `KATIP_BERTURK`, `KATIP_VARLIK_MODEL`, `KATIP_NOKTALAMA_MODEL` ve `KATIP_DUYGU_MODEL` ortam değişkenleri verilince koşar (`src-tauri` için `KATIP_GEC_DIZIN`, `KATIP_BERTURK_DIZIN`, `KATIP_VARLIK_DIZINI` ve `KATIP_DIZIN_METNI`; anlamsal arama için `KATIP_ANLAM_MODEL` ve `KATIP_LLAMA_SERVER`; dışa aktarma örnek dosyaları için `KATIP_DISA_AKTAR`; metin tanıma için `KATIP_OCR_MODEL`, ölçüm için ayrıca `KATIP_OCR_DIZINI` ve `KATIP_OCR_METIN`).
- `crates/katip-sozluk`, `tools/sozluk-derle`: normalleştirme, birleştirme ve ayrıştırıcı testleri.
- Ön yüz: `npm run check` (svelte-check).

### 6.4 Model ölçümü

Sohbet modeli kataloğu sürüm denetiminin dışında, elle ölçülür (`testler/model-olcumu/`: `olc.py`, `puan.py`, `ornekler.json`, `olcum.json`, `hakem.json`). Her model Katip'in gerçek düzeltme isteğiyle (koddan okunan sistem istemi, `<DÜZELT>` etiketleri, sıcaklık 0,15, top_p 0,9) ve Katip'in indirdiği `llama-server` ile 12 örnek paragraftan geçirilir: 9'u toplam 30 hata taşır, 3'ü hatasızdır. Ölçüm yanıtı akışsız ister ve 600 token ile sınırlar; uygulama akışla ister ve sınır koymaz. 0.7.0 öncesindeki ölçümde sekiz model denendi, ikisi katalogda kaldı. Ölçüm yaklaşık 30 GB indirme gerektirir; kataloğa model eklemeden önce yapılır. Sonuçlar ve ham yanıtlar: [`testler/model-olcumu/README.md`](https://github.com/bahadirdogru/katip/blob/main/testler/model-olcumu/README.md).

### 6.5 CI ve sürüm çıkarma

**Denetim** (`.github/workflows/denetim.yml`): `main`'e her gönderimde (yalnızca `docs/`, kökteki `.md` dosyaları ya da `ornekler/README.md` değiştiyse çalışmaz), çekme isteklerinde, elle ve sürüm iş akışından çağrıldığında çalışır. İki iş vardır:

- *Arka uç (Linux, ubuntu-22.04):* `npm ci`, `npm run build`, ardından `node tools/surum-denetimi.mjs --hizli`.
- *Arayüz (Windows):* `cargo test --release`, `npm run test:derle`, `npm run test:arayuz`; başarısız olursa rapor 14 gün saklanır.

**Sürüm paketleri** (`.github/workflows/release.yml`): `v*` etiketi gönderildiğinde ya da elle çalışır. Önce denetimi çağırır; denetim geçmeden paket derlenmez. Altı hedef derlenir: Windows x64 ve arm64, Linux x64 ve arm64, macOS arm64 ve x64. `tauri-action` paketleri (NSIS, deb, rpm, AppImage, dmg) etiketin GitHub sürümüne yükler, güncelleme paketlerini imzalar ve `latest.json` dosyasını üretir (4.3). Elle çalıştırmada etiket verilmezse paketler yalnızca derlenir ve iş akışı çıktısı olarak 14 gün saklanır.

Bir sürüm şu sırayla çıkar: sürüm numarası her yerde güncellenir ve `docs/SURUM_<sürüm>.md` yazılır → `npm run surum-denetimi` geçer → `v<sürüm>` etiketi gönderilir → paketler yayımlanınca sitedeki sürüm (`docs/_config.yml`) ve `docs/surumler.md` güncellenir.

## 7. Bilinen sınırlamalar

- En düşük macOS sürümü 13.3'tür (`tauri.conf.json` › `bundle.macOS.minimumSystemVersion`). Tailwind 4 Safari 16.4 ister ve WebKit sistemden gelir; ayrıca `rfd`/`objc2-app-kit` macOS 11 ile gelen `UniformTypeIdentifiers` framework'üne bağlanır, bu yüzden 10.15'te uygulama açılışta çöker.
- Yapay zekâ düzeltme gerçek modellerle yalnızca betikle ölçüldü: katalogdaki modeller Katip'in düzeltme isteği ve indirdiği `llama-server` ile, Düzelt modunda, 12 örnek paragrafta (6.4). Öteki modlar (Kısalt, Akıcılaştır, Resmileştir), özet çıkarma ve tutarlılık taraması gerçek modelle ölçülmedi. Otomatik testler sahte HTTP sunucusu kullanır; arayüz testleri sohbet modeli yanıtlarını ve model indirmeyi denetlemez.
- Arayüz testleri yalnızca Windows'ta çalışır (WebView2); Linux'ta yalnızca arka uç testleri koşar. Dışa aktarılan dosyaların Word ve InDesign'da nasıl göründüğü denetlenmez, yalnızca içerikleri karşılaştırılır.
- Uygulama yalnızca Windows x64'te çalıştırılıp denenmiştir; Windows arm64, macOS ve Linux paketleri derlenmiş, henüz doğrulanmamıştır.
- Dil bilgisi denetimi bazı yanlışları kaçırır (ör. *farkettim*); "sen de kalmış → sende" kuralı yanlış alarmı artırdığı için varsayılan olarak kapalıdır.
- Kişi/yer, noktalama ve duygu modelleri edebî metinle eğitilmedi (kişi/yer modeli haber metniyle, duygu modeli Türkçe NLI veri kümeleriyle). Noktalama eşikleri kesinlik için yüksek tutuldu, virgüllerin çoğu kaçar; duygu tonu tahminî bir eğilimdir; konuşma atfı yalnızca adıyla anılan konuşmacıyı bulur.
- Metin tanıma yalnızca sentetik sayfalarla ölçüldü. Düzeltme katmanı, motorun tanımadığı ve belgede bir kez geçen doğru bir sözcüğü (ör. *gari*, *mevali*) ya da listede olmayan yabancı bir adı değiştirebilir.
- Öneri onaylanınca yalnızca değişen bölüm yeniden yazılır; o bölümün içindeki biçim, yorum işareti ve dipnot kaybolabilir, dışındakiler kalır. Paragrafında satır sonu ya da görsel olan yapay zekâ önerilerinde bütün paragraf düz metne döner. `.kitap` geçmişi yapısal değil, metin olarak saklanır.
- Biçimbilim: cümle bağlamına göre belirsizlik giderme yok; birleşik adların iyelikli çekimi ve kısa çizgili/şapkalı kelimelerin üretimi hatalı olabilir.
- Sözlük verisinde eş/zıt anlam gürültüsü ve sezgisel deyim/atasözü ayrımı vardır ([Veri kaynakları](kaynaklar.md)).
- Uygulama çökerse `llama-server` süreci açık kalabilir (olağan kapanışta sonlandırılır).

## 8. Kapsam dışı

IDML/EPUB çıktı (Word, InDesign ICML ve düz metin dışa aktarma vardır), eşzamanlı takım düzenlemesi ve birleştirme çatışması yönetimi.
