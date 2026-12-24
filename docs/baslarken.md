---
title: Kurulum ve indirme
description: Katip'i indirin ya da kaynaktan derleyin, gereksinimler ve ilk kullanım.
---

# Kurulum ve indirme

Katip çevrimdışı çalışan bir Tauri 2 uygulamasıdır. Şu an yalnızca Windows x64'te çalıştırılıp denenmiştir; diğer paketler derlenmiş, henüz doğrulanmamıştır.

{% if site.released %}
## İndirme

Son sürüm: **v{{ site.version }}**. Sisteminize uygun dosyayı [GitHub sürümler sayfasından]({{ site.repo }}/releases/latest) indirin:

| Platform | x64 | arm64 |
|----------|-----|-------|
| Windows 10/11 | `Katip_{{ site.version }}_x64-setup.exe` | `Katip_{{ site.version }}_arm64-setup.exe` |
| macOS 13.3+ | `Katip_{{ site.version }}_x64.dmg` (Intel) | `Katip_{{ site.version }}_aarch64.dmg` (Apple Silicon) |
| Linux | `Katip_{{ site.version }}_amd64.deb`, `Katip-{{ site.version }}-1.x86_64.rpm`, `Katip_{{ site.version }}_amd64.AppImage` | `Katip_{{ site.version }}_arm64.deb`, `Katip-{{ site.version }}-1.aarch64.rpm`, `Katip_{{ site.version }}_aarch64.AppImage` |

- **Windows:** kurulum dosyaları imzalı değildir; SmartScreen bir uyarı gösterebilir.
- **macOS:** paketler Apple geliştirici sertifikasıyla imzalanmamıştır; Gatekeeper ilk açılışı engellerse uygulamaya sağ tıklayıp **Aç** deyin.
- **Linux:** `webkit2gtk-4.1` gerekir; deb ve rpm paketleri bunu bağımlılık olarak ister.

**Güncellemeler:** Katip açılırken GitHub'daki son sürüme bakar. Yeni sürüm varsa bir bildirimle sorar; **Güncelle** derseniz paketi indirir, imzasını doğrular, kurar ve yeniden açılır. Sizin onayınız olmadan bir şey kurulmaz. Denetim **Ayarlar › Gelişmiş › Güncellemeler**'den kapatılabilir; aynı yerden elle de denetlenebilir. Güncelleme Windows, macOS ve Linux paketlerinin hepsi için yayımlanır; deb ve rpm kurulumunda sistem yönetici parolası ister. 0.3.0 ve öncesinde güncelleyici yoktur: güncelleyicili ilk sürümü bir kez elle kurmanız gerekir.

Sürümler arasındaki farklar [Sürüm notları](surumler.md) sayfasındadır.

{% else %}
## İndirme

Henüz yayımlanmış bir sürüm yok. Aşağıdaki gibi kaynaktan derleyebilirsiniz.
{% endif %}

## Sistem gereksinimleri

Sözlük, yazım denetimi ve metin çözümlemesi ek gereksinim istemez. İsteğe bağlı özellikler disk ve bellek kullanır:

| Özellik | İndirme | Çalışırken bellek |
|---------|---------|-------------------|
| Dil bilgisi denetimi (GECTurk) | 420 MB | Yaklaşık 450 MB ek; iki dakika kullanılmayınca bırakılır |
| Noktalama önerisi | 420 MB | Yaklaşık 450 MB ek; beş dakika kullanılmayınca bırakılır |
| Metin tanıma (OCR, Tesseract Türkçe) | 4,3 MB | Yalnızca okuma sürerken kullanılır, iş bitince bırakılır; miktarı ölçülmedi |
| Cümleye göre eş anlamlı (BERTurk) | 424 MB | Yaklaşık 450 MB ek; beş dakika kullanılmayınca bırakılır |
| Kişi ve yer adları | 420 MB | Yaklaşık 450 MB ek; beş dakika kullanılmayınca bırakılır |
| Duygu akışı | 422 MB | Yaklaşık 450 MB ek; beş dakika kullanılmayınca bırakılır |
| Anlamsal arama ve anlam benzerliği (Bilge-embedding-1B) | 793 MB, ayrıca `llama-server` (yaklaşık 40 MB) | Yaklaşık 1 GB ek; on dakika kullanılmayınca bırakılır |
| Yapay zekâ düzeltme | 5 ya da 7 GB model, ayrıca `llama-server` | Katalogdaki iki model için 8 ve 16 GB RAM önerilir; yaklaşık 6 GB'ın altında katalogdan kurulabilecek model yoktur |

Yapay zekâ düzeltme dışındaki satırlar sohbet modeli (LLM) gerektirmez ve işlemcide çalışır; ilk açılışta hepsi birlikte indirilebilir (toplam yaklaşık 2,9 GB).

**macOS:** en az **macOS 13.3 (Ventura)**; Intel ve Apple Silicon. Daha eski sürümler (macOS 10.15 Catalina, 11 Big Sur, 12 Monterey) desteklenmez: arayüz, sistemle gelen WebKit'in Safari 16.4 düzeyinde olmasını gerektirir.

Mac'inizin sürümünü Apple menüsü › **Bu Mac Hakkında** bölümünde görebilirsiniz.

## Geliştirme gereksinimleri

- [Rust](https://rustup.rs/) (stable, en az 1.92)
- [Node.js 20+](https://nodejs.org/)
- Platform bağımlılıkları: [Tauri önkoşulları](https://tauri.app/start/prerequisites/). Windows için MSVC derleme araçları ve WebView2, Linux için `webkit2gtk-4.1`, macOS için Xcode komut satırı araçları.
- [CMake](https://cmake.org/) ve C++17 derleyicisi. Metin tanıma için Tesseract ve Leptonica kaynaktan derlenir; ilk derleme bu kaynakları GitHub'dan indirir ve birkaç dakika uzun sürer (i7-6700'de yaklaşık 5,5 dakika). Sonuç kullanıcı dizininde önbelleğe alınır.

## Kaynaktan derleme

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

## İlk açılış

Dil paneli, yazım denetimi ve metin çözümlemesi kurulum gerektirmez. Katip ilk açılışta **Akıllı özellikleri indir** penceresini gösterir *(sonraki sürümden itibaren)*. Pencerede sohbet modeli (LLM) gerektirmeyen ve henüz kurulu olmayan özellikler boyutlarıyla listelenir; hepsi seçili gelir:

| Öge | Ne işe yarar | İndirme |
|-----|--------------|---------|
| Dil bilgisi denetimi (GECTurk) | *de/da*, *ki*, *mi* ve birleşik kelimelerin yazımı | 420 MB |
| Noktalama önerisi | Eksik virgül, nokta ve soru işareti | 420 MB |
| Metin tanıma (OCR, Tesseract Türkçe) | Taranmış PDF ve görüntülerdeki metni okur | 4,3 MB |
| Cümleye göre eş anlamlı (BERTurk) | Eş anlamlıları cümleye en iyi oturandan başlayarak sıralar | 424 MB |
| Kişi ve yer adları | Ad dizini, benzer yazılan adlar, konuşmacılar | 420 MB |
| Duygu akışı | Kitap boyunca olumlu/olumsuz ton | 422 MB |
| `llama-server` | Bilge'yi çalıştıran yardımcı program (sohbet modeli değildir) | yaklaşık 40 MB |
| Anlamsal arama (Bilge-embedding-1B) | Anlama göre arama, benzeyen paragraflar ve sahneler | 793 MB |

- **Seçilenleri indir** düğmesi seçilenlerin toplam boyutunu gösterir. Modeller arka planda, sırayla iner; bu sırada yazmaya devam edebilirsiniz.
- Sol altta küçük bir kart hangi modelin indiğini ve yüzdesini gösterir. **Gizle** kartı kapatır; **Bundan sonrakileri indirme** sıradaki modelleri bırakır (inmekte olan tamamlanır).
- Uygulama indirmeler bitmeden kapanırsa kalan modeller sonraki açılışta inmeye devam eder.
- Bilge `llama-server` olmadan çalışmaz: Bilge seçilince `llama-server` da seçilir, `llama-server`'ın seçimi kaldırılınca Bilge de kalkar.
- Bir model inemezse bir bildirim çıkar; o modeli **Ayarlar › Model Merkezi**'nden yeniden deneyebilirsiniz.
- **Şimdi değil** derseniz ya da pencereyi kapatırsanız pencere bir daha çıkmaz. Modelleri istediğiniz zaman **Ayarlar › Model Merkezi › Küçük modeller**'den tek tek indirebilir ya da silebilirsiniz. Hepsi zaten kuruluysa pencere hiç görünmez.

Bu modellerin hiçbiri sohbet modeli gerektirmez; dil bilgisi, noktalama, eş anlamlı, kişi/yer, duygu ve metin tanıma modelleri `llama-server` ile de ilgili değildir. Yalnızca Bilge, sohbet sunucusundan ayrı çalışan bir `llama-server` süreci kullanır. Ayrıntı: [Kullanım](kullanim.md).

**Yapay zekâ düzeltme isteğe bağlıdır** ve ilk açılışta indirilmez. Kullanmak isterseniz **Ayarlar › Model Merkezi**'nden bir GGUF sohbet modeli (5 ya da 7 GB) kurun; `llama-server` yukarıda inmediyse **Ayarlar › Motor & Sunucu**'dan indirilir. Sohbet modeli kurulu değilken başlıktaki **AI Kapalı** göstergesinin ipucu, modelin Model Merkezi'nden kurulabileceğini söyler. 0.4.0 ve öncesinde bu pencere yerine açılışta yapay zekâ kurulum sihirbazı çıkar; artık kaldırılmıştır.

Katip ilk açılışta Ömer Seyfettin'in *Pembe İncili Kaftan* hikâyesinden bir bölümle gelir *(sonraki sürümden itibaren)*; sonraki açılışlar boş sayfayla başlar. Aynı metni **Dosya › Örnek metin** ile istediğiniz zaman açabilirsiniz.

## İnternet ve gizlilik

Yazdığınız metin cihazdan çıkmaz. Katip internete yalnızca şu durumlarda bağlanır:

- açılışta güncelleme denetlerken GitHub'a (Ayarlar › Gelişmiş'ten kapatılabilir). Bu istekte yalnızca uygulamanın sürüm listesi indirilir; metin, ayar ya da kimlik bilgisi gönderilmez
- siz istediğinizde: `llama-server` ya da metin tanıma modelini indirirken GitHub'a. Taranmış sayfalar ve görüntüler cihazda okunur, hiçbir yere gönderilmez
- siz istediğinizde: yapay zekâ modeli ya da LLM'siz modellerden birini (dil bilgisi, noktalama, bağlam, kişi/yer, duygu, anlamsal arama) indirirken ve Ayarlar'da model ararken Hugging Face'e, güncellemeyi onayladığınızda GitHub'a. İlk açılış penceresinde **Seçilenleri indir** dediğinizde de yalnızca seçtiğiniz modeller indirilir

Dil panelindeki TDK bağlantısı, `sozluk.gov.tr` sayfasını kendi tarayıcınızda açar.

## Verilerin yeri

Ayarlar, modeller ve `llama-server` kullanıcı yapılandırma dizininde tutulur:

| Platform | Dizin |
|----------|-------|
| Windows | `%AppData%\Katip\` |
| macOS | `~/Library/Application Support/Katip/` |
| Linux | `~/.config/Katip/` |

Sonraki adım: [Kullanım](kullanim.md).
