# Katip — LLM Bağlam Özeti

> Bu dosya **LLM.md** — AI asistanlar ve otomatik kod araçları için kısa proje özeti. Kurulum: `README.md`. Mimari: `docs/mimari.md`. Arayüz: `docs/tasarim.md`. Veri kaynakları: `docs/kaynaklar.md`. Site: <https://katip.bahadirdogru.com>.

## Kimlik

Katip: çevrimdışı Türkçe masaüstü metin düzenleyici. Tauri 2 (Rust) + SvelteKit SPA (Svelte 5 runes, TypeScript, shadcn-svelte, Tailwind 4, TipTap 2). Lisans AGPL-3.0.

İki katman: (1) LLM gerektirmeyen dil araçları — sözlük, eş/zıt anlam, deyim, atasözü, kök/ek, çekim, yazım, yazım tutarlılığı, metin çözümlemesi ve indirilebilir küçük modellerle dil bilgisi denetimi (GECTurk), noktalama önerisi, cümleye göre eş anlamlı (BERTurk), kişi/yer dizini ve konuşma atfı, duygu akışı, anlamsal arama ve anlam benzerliği (Bilge-embedding-1B), metin tanıma (OCR; Tesseract); (2) isteğe bağlı yerel LLM düzeltme (`llama-server` alt süreci, OpenAI uyumlu HTTP, SSE akışı).

LLM'siz modeller sohbet modelinden bağımsızdır: BERT tabanlı olanlar candle ile işlemcide çalışır, Bilge ayrı bir `llama-server` gömme sürecinde çalışır (sohbet sunucusu gerekmez), metin tanıma ikiliye statik bağlı Tesseract 5 ile yapılır. İlk açılışta `IlkKurulum.svelte` / `ilkKurulumStore.svelte.ts` bunları (ve Bilge için `llama-server`'ı) hepsi seçili bir pencerede önerir, arka planda sırayla indirir; kalan sıra yerel depoda tutulur ve sonraki açılışta sürer, pencere bir kez sorulur. Eski açılış kurulum sihirbazı (`SetupWizard`) kaldırıldı; sohbet modeli yalnızca Ayarlar › Model Merkezi'nden kurulur.

## Dizin (kritik)

```
src/lib/api/{types,commands,events,dil,dilbilgisi,cozumleme,sozluk}.ts   # ön yüz ↔ Rust sözleşmesi
src/routes/+page.svelte                             # uygulama kabuğu
src/lib/components/                                 # Editor, Toolbar, *Panel, dil/, settings/, ui/
src/lib/editor/                                     # aiReviewService, diffDecorations, spellcheck*, kitapFile
src/lib/stores/*.svelte.ts                          # $state store'ları (ilkKurulumStore: ilk açılış model indirmesi)
src-tauri/src/{commands,state,config,diff,hardware,kitap,tarz,sozluk,dilbilgisi,cozumleme,anlam,ice_aktar,disa_aktar}.rs
src-tauri/src/ocr/{mod,sayfa,duzelt}.rs             # metin tanıma: iş parçacıkları, sayfa görüntüsü (hayro, image), Türkçe düzeltme
src-tauri/src/llm/{client,manager,downloader,models,model_manage,fit}.rs
src-tauri/src/dil/{mod,cozumle,cekim,sayim,istatistik,uslup,tutarlilik,etiket}.rs   # akana-core üzerine biçimbilim, üslup, yazım tutarlılığı
crates/katip-sozluk/                                # sozluk.db şeması + okuma API'si
crates/katip-dilbilgisi/                            # GECTurk etiketleyicisi + BERTurk bağlam sıralayıcısı + kişi/yer (varlik), noktalama, duygu (candle, saf Rust) + düzeltme kuralları
ornekler/                                           # örnek metin (Pembe İncili Kaftan, kamu malı); ilk açılışta gelir, sonra Dosya › Örnek metin
tools/sozluk-derle/                                 # veri hattı (indir, ayrıştır, birleştir)
veri/{sozluk.db,KAYNAKLAR.json,yerel/}              # derlenmiş veri ve yerel listeler
```

## Komutlar (Tauri)

- AI: `improve_paragraph`, `improve_selection`, `cancel_improvement`, `generate_plot_summary`, `check_consistency`
- Sunucu/kurulum: `get_llm_status`, `start_llm_server`, `stop_llm_server`, `check_setup_status`, `download_llama_server*`, `download_model`, `select_model`, `delete_model`, …
- Dosya/kural: `save_kitap`, `load_kitap`, `belge_ice_aktar` (docx/icml/pdf/txt → HTML; dışa aktarılan her biçim geri okunur: dipnot, yabancı söz, alıntı, hiza, başlık 1–6; `src-tauri/src/ice_aktar.rs`, ICML `src-tauri/src/icml_oku.rs`), `belge_disa_aktar` (bloklar → docx/icml/txt; dipnot, yabancı söz, alıntı, hiza; docx ve txt'te isteğe bağlı yumuşak tireli heceleme; `src-tauri/src/disa_aktar.rs`, ICML `src-tauri/src/icml.rs`), `get_tarz_profiles`, `check_tarz_style`
- Metin tanıma (indirilebilir `tur.traineddata`, LLM'siz; `src-tauri/src/ocr/`): `ocr_ice_aktar` (PDF ya da görüntü → `IceAktarilan`), `ocr_iptal`; model `kucuk_model_*` ile, `tur`: `ocr`. `belge_ice_aktar` görüntü dosyasında hata verir, PDF'te OCR gerektiren sayfaları `taranmisSayfa` ile bildirir; tümü taranmış PDF hata değil, boş sonuçtur. Akış `kitapFile.ts` / `ocrStore.svelte.ts`. İptal hatası metni tam "İptal edildi." kalmalı (ön yüz bununla ayırt eder).
- Biçimbilim: `dil_cozumle`, `dil_cekimle`, `dil_hecele`, `dil_yazim_denetle` (yazım kararı: çözümleyici, bilinen yanlışlar listesi, özel ad tablosu; `src-tauri/src/dil/yazim.rs`), `dil_yazim_onerisi` (bilinen yanlışın doğrusu ya da Türkçe harfli biçim), `dil_deasciify`, `dil_kok_sayimi`, `dil_bolum_olcumleri`, `dil_uyarla`, `dil_kok_bicimleri` (bir kelimenin metindeki bütün çekimleri; bul-değiştirin çekimli araması), `dil_editor_degerlendir` (bölümler, kişiler, hedef okur → devrik/kip/yarım, kişi özellikleri, yabancı kelimeler, üslup sapmaları; `src-tauri/src/dil/editoryal.rs`)
- Noktalama kuralları (modelsiz): `noktalama_kurallari` (paragraflar, virgül kuralı → bulgular; `src-tauri/src/dil/noktalama.rs`). Ön yüzde önce kurallar, sonra kuruluysa model çalışır (`dilBilgisiStore.denetle`).
- Belge biçimi: `.kitap` içinde `content.html` (eski `content.md` de okunur). Dipnot düğümü `src/lib/editor/dipnot.ts`, yabancı söz işareti `yabanci.ts`, bul-değiştir eklentisi `arama.ts` + `components/BulDegistir.svelte`.
- Kök sıklığı tablosu `src-tauri/veri/kok_sikligi.tsv` derlemeye gömülüdür; `cargo test kok_sikligi_uret -- --ignored` ile (`KATIP_SIKLIK` = FrequencyWords `tr_full.txt` yolu) yeniden üretilir.
- Sözlük: `sozluk_ara`, `sozluk_onerile`, `sozluk_es_anlamlilar`, `sozluk_zit_anlamlilar`, `sozluk_deyim_ara`, `sozluk_rastgele_atasozu`, `sozluk_yazim`, `sozluk_yanlis_yazim`, `sozluk_ozel_ad`, `sozluk_bulmaca_ara`, `sozluk_kaynaklar`, `sozluk_istatistik`, `sozluk_etkisiz_kelimeler`, `sozluk_metin_istatistigi`
- Dil bilgisi (indirilebilir model, LLM'siz): `dilbilgisi_durumu`, `dilbilgisi_indir`, `dilbilgisi_indirme_durumu`, `dilbilgisi_sil`, `dilbilgisi_denetle`
- Bağlama göre sıralama (indirilebilir BERTurk, LLM'siz): `baglam_durumu`, `baglam_indir`, `baglam_indirme_durumu`, `baglam_sil`, `baglam_sirala`
- Kitap çözümlemesi (indirilebilir BERTurk tabanlı modeller, LLM'siz; `src-tauri/src/cozumleme.rs`, sözleşme `cozumleme.ts`): `kucuk_model_durumu`, `kucuk_model_indir`, `kucuk_model_indirme_durumu`, `kucuk_model_sil` (`tur`: `varlik` | `noktalama` | `duygu` | `ocr`), `adlar_tara`, `adlar_dizini`, `noktalama_denetle`, `duygu_tara`. Ad ve duygu sonuçları paragraf özetiyle bellekte önbelleklenir; modeller 5 dk boşta kalınca bırakılır.
- Anlamsal arama ve anlam benzerliği (indirilebilir Bilge-embedding-1B, ayrı `llama-server` gömme süreci; `src-tauri/src/anlam.rs`): `anlam_durumu`, `anlam_indir`, `anlam_indirme_durumu`, `anlam_sil`, `anlam_dizinle`, `anlam_ara`, `anlam_benzerler`, `anlam_tekrarlar`, `anlam_bolum_benzerligi`. Lisans bildirimi "Bilge ile geliştirilmiştir" ayar kartında ve belgelerde kalmalı.
- Olaylar: `improve-stream`, `download-progress`, `ocr-ilerleme` (`{ sayfa, toplam }`)

Yeni komut eklerken: Rust'ta `#[tauri::command]` + `katip_commands![]` listesi, ön yüzde `src/lib/api/*.ts` sarmalayıcısı. `cargo test` ikisini karşılaştırır.

## Kurallar

- Svelte 5 runes; `$state` içeren store'lar `.svelte.ts`. `any` yok.
- Komutlar `Result<T, String>` döner; hata metinleri kullanıcıya gösterilen Türkçe cümlelerdir.
- Sözlük kayıtları kaynak bit maskesiyle etiketlidir; yeni veri kaynağı eklerken lisansı `docs/kaynaklar.md` ve `crates/katip-sozluk/src/sema.rs` kaynak tablosuna işle.
- Güncelleme: `tauri-plugin-updater` (açılışta, `src/lib/stores/guncellemeStore.svelte.ts`); `tauri.conf.json` › `plugins.updater.pubkey` açık anahtar, gizli anahtar GitHub sırrı `TAURI_SIGNING_PRIVATE_KEY(_PASSWORD)`. Anahtar değişirse eski kurulumlar güncellenemez.
- Veri dizini Go sürümüyle aynıdır (`<config>/Katip/`): eski kurulumların ayar ve modelleri çalışmaya devam eder.

- Derleme: Rust 1.92+, CMake ve C++17 (tesseract-rs Tesseract ve Leptonica'yı kaynaktan derler, kaynakları GitHub'dan indirir). `src-tauri/.cargo/config.toml`'daki `TESSERACT_RS_SKIP_TESSDATA` kalmalı: model derlemede değil, uygulamadan indirilir.

## Bilinen sınırlamalar

En düşük macOS sürümü 13.3 (Tailwind 4 → Safari 16.4 WebKit). AI onayında zengin biçimlendirme düz metne döner (dil bilgisi önerilerinde korunur). Dil bilgisi denetimi bazı yanlışları kaçırır; ölçümler `crates/katip-dilbilgisi/README.md`. Kişi/yer, noktalama ve duygu modelleri edebî metinle eğitilmedi; eşikler ve ölçümler modül belgelerinde (`varlik.rs`, `noktalama.rs`, `duygu.rs`). Metin tanıma yalnızca sentetik sayfalarla ölçüldü; â/î işaretini düşürebilir ve bu geri konmaz, düzeltme katmanı seyrek sözcükleri bozabilir. Biçimbilim motoru kökü sözlük köküne indirir (türetme eklerini ayrı gösterir), cümle bağlamına göre belirsizlik gidermez; birleşik adların iyelikli çekimi ve kısa çizgili/şapkalı kelimelerin üretimi hatalı olabilir. Eş/zıt anlam verisinde gürültü vardır. macOS/Linux yolları derlenmiş ama çalıştırılmamıştır.

## Komut satırı

```bash
npm run tauri dev
npm run check
npm run surum-denetimi            # sürümden önce hepsi: örnek metinler + gerçek uygulamayla arayüz testleri (testler/README.md)
cd src-tauri && cargo test && cargo clippy --all-targets
cd tools/sozluk-derle && cargo run --release -- derle --offline
```
