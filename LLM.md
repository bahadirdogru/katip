# Katip — LLM Bağlam Özeti

> Bu dosya **LLM.md** — AI asistanlar ve otomatik kod araçları için kısa proje özeti. Kurulum: `README.md`. Mimari: `docs/mimari.md`. Arayüz: `docs/tasarim.md`. Veri kaynakları: `docs/kaynaklar.md`. Site: <https://katip.bahadirdogru.com>.

## Kimlik

Katip: çevrimdışı Türkçe masaüstü metin düzenleyici. Tauri 2 (Rust) + SvelteKit SPA (Svelte 5 runes, TypeScript, shadcn-svelte, Tailwind 4, TipTap 2). Lisans AGPL-3.0.

İki katman: (1) LLM gerektirmeyen dil araçları — sözlük, eş/zıt anlam, deyim, atasözü, kök/ek, çekim, yazım, metin çözümlemesi ve indirilebilir modelle dil bilgisi denetimi; (2) isteğe bağlı yerel LLM düzeltme (`llama-server` alt süreci, OpenAI uyumlu HTTP, SSE akışı).

## Dizin (kritik)

```
src/lib/api/{types,commands,events,dil,dilbilgisi,sozluk}.ts   # ön yüz ↔ Rust sözleşmesi
src/routes/+page.svelte                             # uygulama kabuğu
src/lib/components/                                 # Editor, Toolbar, *Panel, dil/, settings/, ui/
src/lib/editor/                                     # aiReviewService, diffDecorations, spellcheck*, kitapFile
src/lib/stores/*.svelte.ts                          # $state store'ları
src-tauri/src/{commands,state,config,diff,hardware,kitap,tarz,sozluk,dilbilgisi}.rs
src-tauri/src/llm/{client,manager,downloader,models,model_manage,fit}.rs
src-tauri/src/dil/{mod,cozumle,cekim,sayim,istatistik,uslup,etiket}.rs   # akana-core üzerine biçimbilim
crates/katip-sozluk/                                # sozluk.db şeması + okuma API'si
crates/katip-dilbilgisi/                            # GECTurk etiketleyicisi + BERTurk bağlam sıralayıcısı (candle, saf Rust) + düzeltme kuralları
ornekler/                                           # örnek metin (Pembe İncili Kaftan, kamu malı); ilk açılışta gelir, sonra Dosya › Örnek metin
tools/sozluk-derle/                                 # veri hattı (indir, ayrıştır, birleştir)
veri/{sozluk.db,KAYNAKLAR.json,yerel/}              # derlenmiş veri ve yerel listeler
```

## Komutlar (Tauri)

- AI: `improve_paragraph`, `improve_selection`, `cancel_improvement`, `generate_plot_summary`, `check_consistency`
- Sunucu/kurulum: `get_llm_status`, `start_llm_server`, `stop_llm_server`, `check_setup_status`, `download_llama_server*`, `download_model`, `select_model`, `delete_model`, …
- Dosya/kural: `save_kitap`, `load_kitap`, `belge_ice_aktar` (docx/pdf/txt → HTML, `src-tauri/src/ice_aktar.rs`), `get_tarz_profiles`, `check_tarz_style`
- Biçimbilim: `dil_cozumle`, `dil_cekimle`, `dil_hecele`, `dil_deasciify`, `dil_kok_sayimi`, `dil_bolum_olcumleri`, `dil_uyarla`
- Sözlük: `sozluk_ara`, `sozluk_onerile`, `sozluk_es_anlamlilar`, `sozluk_zit_anlamlilar`, `sozluk_deyim_ara`, `sozluk_rastgele_atasozu`, `sozluk_yazim`, `sozluk_yanlis_yazim`, `sozluk_ozel_ad`, `sozluk_bulmaca_ara`, `sozluk_kaynaklar`, `sozluk_istatistik`, `sozluk_etkisiz_kelimeler`, `sozluk_metin_istatistigi`
- Dil bilgisi (indirilebilir model, LLM'siz): `dilbilgisi_durumu`, `dilbilgisi_indir`, `dilbilgisi_indirme_durumu`, `dilbilgisi_sil`, `dilbilgisi_denetle`
- Bağlama göre sıralama (indirilebilir BERTurk, LLM'siz): `baglam_durumu`, `baglam_indir`, `baglam_indirme_durumu`, `baglam_sil`, `baglam_sirala`
- Anlamsal arama (indirilebilir Bilge-embedding-1B, ayrı `llama-server` gömme süreci; `src-tauri/src/anlam.rs`): `anlam_durumu`, `anlam_indir`, `anlam_indirme_durumu`, `anlam_sil`, `anlam_dizinle`, `anlam_ara`. Lisans bildirimi "Bilge ile geliştirilmiştir" ayar kartında ve belgelerde kalmalı.
- Olaylar: `improve-stream`, `download-progress`

Yeni komut eklerken: Rust'ta `#[tauri::command]` + `katip_commands![]` listesi, ön yüzde `src/lib/api/*.ts` sarmalayıcısı. `cargo test` ikisini karşılaştırır.

## Kurallar

- Svelte 5 runes; `$state` içeren store'lar `.svelte.ts`. `any` yok.
- Komutlar `Result<T, String>` döner; hata metinleri kullanıcıya gösterilen Türkçe cümlelerdir.
- Sözlük kayıtları kaynak bit maskesiyle etiketlidir; yeni veri kaynağı eklerken lisansı `docs/kaynaklar.md` ve `crates/katip-sozluk/src/sema.rs` kaynak tablosuna işle.
- Güncelleme: `tauri-plugin-updater` (açılışta, `src/lib/stores/guncellemeStore.svelte.ts`); `tauri.conf.json` › `plugins.updater.pubkey` açık anahtar, gizli anahtar GitHub sırrı `TAURI_SIGNING_PRIVATE_KEY(_PASSWORD)`. Anahtar değişirse eski kurulumlar güncellenemez.
- Veri dizini Go sürümüyle aynıdır (`<config>/Katip/`): eski kurulumların ayar ve modelleri çalışmaya devam eder.

## Bilinen sınırlamalar

En düşük macOS sürümü 13.3 (Tailwind 4 → Safari 16.4 WebKit). AI onayında zengin biçimlendirme düz metne döner (dil bilgisi önerilerinde korunur). Dil bilgisi denetimi bazı yanlışları kaçırır; ölçümler `crates/katip-dilbilgisi/README.md`. Biçimbilim motoru kökü sözlük köküne indirir (türetme eklerini ayrı gösterir), cümle bağlamına göre belirsizlik gidermez; birleşik adların iyelikli çekimi ve kısa çizgili/şapkalı kelimelerin üretimi hatalı olabilir. Eş/zıt anlam verisinde gürültü vardır. macOS/Linux yolları derlenmiş ama çalıştırılmamıştır.

## Komut satırı

```bash
npm run tauri dev
npm run check
cd src-tauri && cargo test && cargo clippy --all-targets
cd tools/sozluk-derle && cargo run --release -- derle --offline
```
