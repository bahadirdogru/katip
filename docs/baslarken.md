---
title: Kurulum ve indirme
description: Katip'i indirin ya da kaynaktan derleyin; gereksinimler, ilk açılış, güncelleme ve verilerin yeri.
---

# Kurulum ve indirme

Katip çevrimdışı çalışan bir Tauri 2 uygulamasıdır. Paketler Windows, macOS ve Linux için x64 ve arm64 olarak derlenir. Şu an yalnızca Windows x64'te çalıştırılıp denenmiştir; öteki paketler derlenir, ancak çalıştırılarak denenmez.

{% if site.released %}
## İndirme

Son sürüm: **v{{ site.version }}**. Sisteminize uygun dosyayı [GitHub sürümler sayfasından]({{ site.repo }}/releases/latest) indirin:

| Platform | x64 | arm64 |
|----------|-----|-------|
| Windows 10/11 | `Katip_{{ site.version }}_x64-setup.exe` | `Katip_{{ site.version }}_arm64-setup.exe` |
| macOS 13.3+ | `Katip_{{ site.version }}_x64.dmg` (Intel) | `Katip_{{ site.version }}_aarch64.dmg` (Apple Silicon) |
| Linux | `Katip_{{ site.version }}_amd64.deb`, `Katip-{{ site.version }}-1.x86_64.rpm`, `Katip_{{ site.version }}_amd64.AppImage` | `Katip_{{ site.version }}_arm64.deb`, `Katip-{{ site.version }}-1.aarch64.rpm`, `Katip_{{ site.version }}_aarch64.AppImage` |

- **Windows:** tek kurulum dosyası vardır (`-setup.exe`); MSI paketi yayımlanmaz. Kurulum Türkçedir. Dosyalar imzalı değildir; SmartScreen bir uyarı gösterebilir.
- **macOS:** paketler Apple geliştirici sertifikasıyla imzalanmamıştır; Gatekeeper ilk açılışı engellerse uygulamaya sağ tıklayıp **Aç** deyin.
- **Linux:** `webkit2gtk-4.1` gerekir; deb ve rpm paketleri bunu bağımlılık olarak ister. Paketler Ubuntu 22.04'te derlenir.

Sözlük kurulum dosyasının içindedir; ayrıca indirilmez. Modeller ve `llama-server` kurulumla gelmez, ilk açılışta ya da sonradan Ayarlar'dan indirilir.

### Güncellemeler

Katip açıldıktan birkaç saniye sonra GitHub'daki son sürüme bakar. Yeni sürüm varsa **Katip X yayımlandı.** bildirimi çıkar; bildirimde **Güncelle** ve **Sonra** düğmeleri vardır.

- **Güncelle** derseniz paket indirilir (bildirimde yüzde görünür), imzası doğrulanır, kurulur ve Katip yeniden açılır. Sizin onayınız olmadan bir şey kurulmaz. İmzası doğrulanamayan paket kurulmaz.
- Kaydedilmemiş değişiklik varsa Katip önce sorar: güncelleme sırasında uygulama kapanır ve kaydedilmemiş değişiklikler kaybolur. **Vazgeç** deyip belgeyi kaydedin, sonra yeniden deneyin.
- **Sonra** derseniz bildirim kapanır. Güncellemeyi **Ayarlar › Gelişmiş › Güncellemeler**'deki **… sürümüne güncelle** düğmesiyle sonradan başlatabilirsiniz.
- Aynı yerdeki **Açılışta denetle** anahtarı açılıştaki denetimi kapatır; **Şimdi denetle** düğmesi elle denetler. Yanında kullandığınız sürüm yazar.
- Güncelleme Windows, macOS ve Linux paketlerinin hepsi için yayımlanır; deb ve rpm kurulumunda sistem yönetici parolası ister.
- 0.3.0 ve öncesinde güncelleyici yoktur: güncelleyicili bir sürümü (0.4.0 ve sonrası) bir kez elle kurmanız gerekir.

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
| Yapay zekâ düzeltme | 5 ya da 7 GB sohbet modeli, ayrıca `llama-server` | Aşağıdaki tabloya bakın |

Yapay zekâ düzeltme dışındaki satırlar sohbet modeli (LLM) gerektirmez ve işlemcide çalışır; ilk açılışta hepsi birlikte indirilebilir (toplam yaklaşık 2,9 GB).

**Yapay zekâ düzeltme için sohbet modeli.** Katalogda iki model vardır:

| Model | İndirme | Önerilen bellek | Ne zaman |
|-------|---------|-----------------|----------|
| Trendyol-LLM-8B-T1 (varsayılan) | yaklaşık 5 GB | 8 GB | Belleğiniz 14 GB'ın altındaysa |
| Gemma 4 12B | yaklaşık 7 GB | 16 GB | Belleğiniz 14 GB ya da üstündeyse |

- Model Merkezi her modelin yanında donanımınıza göre bir rozet gösterir: **Sığar**, **Yavaş olabilir** ya da **Sığmaz**. Model dosyası toplam belleğin yüzde 80'inden büyükse **Sığmaz** yazar ve **İndir** düğmesi kapanır; yaklaşık 6 GB'ın altındaki bilgisayarlarda katalogdan kurulabilecek model yoktur.
- Ekran kartı olmayan 8 GB'lık bir bilgisayarda Trendyol **Yavaş olabilir** rozetiyle görünür: kurulur ve çalışır, ama yavaştır.
- İki model de işlemcide yavaştır: ölçümde kısa bir paragrafın düzeltilmesi 20–30 saniye sürdü.

Modellerin nasıl seçildiği [Kullanım](kullanim.md) sayfasında anlatılır.

**macOS:** en az **macOS 13.3 (Ventura)**; Intel ve Apple Silicon. Daha eski sürümler (macOS 10.15 Catalina, 11 Big Sur, 12 Monterey) desteklenmez: arayüz, sistemle gelen WebKit'in Safari 16.4 düzeyinde olmasını gerektirir.

Mac'inizin sürümünü Apple menüsü › **Bu Mac Hakkında** bölümünde görebilirsiniz.

## İlk açılış

Dil paneli, yazım denetimi ve metin çözümlemesi kurulum gerektirmez. Katip ilk açılışta **Akıllı özellikleri indir** penceresini gösterir. Pencerede sohbet modeli (LLM) gerektirmeyen ve henüz kurulu olmayan özellikler boyutlarıyla listelenir; hepsi seçili gelir:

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

- **Seçilenleri indir** düğmesi seçilenlerin toplam boyutunu gösterir. Modeller arka planda, yukarıdaki sırayla iner; bu sırada yazmaya devam edebilirsiniz.
- Sol altta **Modeller indiriliyor** kartı kaçıncı modelin indiğini, adını ve yüzdesini gösterir. **Gizle** kartı kapatır (indirme sürer); **Bundan sonrakileri indirme** sıradaki modelleri bırakır (inmekte olan tamamlanır).
- Uygulama indirmeler bitmeden kapanırsa kalan modeller sonraki açılışta inmeye devam eder.
- Bilge `llama-server` olmadan çalışmaz: Bilge seçilince `llama-server` da seçilir, `llama-server`'ın seçimi kaldırılınca Bilge de kalkar.
- Bir model inemezse bir bildirim çıkar; o modeli **Ayarlar › Model Merkezi**'nden yeniden deneyebilirsiniz.
- **Şimdi değil** derseniz ya da pencereyi kapatırsanız pencere bir daha çıkmaz. Modelleri istediğiniz zaman **Ayarlar › Model Merkezi › Küçük modeller**'den tek tek indirebilir ya da silebilirsiniz. Hepsi zaten kuruluysa pencere hiç görünmez.

Bu modellerin hiçbiri sohbet modeli gerektirmez; dil bilgisi, noktalama, eş anlamlı, kişi/yer, duygu ve metin tanıma modelleri `llama-server` ile de ilgili değildir. Yalnızca Bilge, sohbet sunucusundan ayrı çalışan bir `llama-server` süreci kullanır. Ayrıntı: [Kullanım](kullanim.md).

0.4.0 ve öncesinde bu pencere yerine açılışta yapay zekâ kurulum sihirbazı çıkardı; sihirbaz 0.5.0'da kaldırıldı.

### Örnek metin

Katip ilk açılışta Ömer Seyfettin'in *Pembe İncili Kaftan* hikâyesinden bir bölümle gelir; sonraki açılışlar boş sayfayla başlar. Aynı metni **Dosya › Örnek metin** ile istediğiniz zaman açabilirsiniz.

### Yapay zekâ düzeltmeyi kurmak

Yapay zekâ düzeltme isteğe bağlıdır ve ilk açılışta indirilmez. Kullanmak isterseniz:

1. **Ayarlar › Model Merkezi › GGUF Model Kataloğu**'nda bir modelin yanındaki **İndir**'e basın (5 ya da 7 GB). Yarım kalan indirme kaldığı yerden sürer.
2. İndirme bitince **Kullan** ile o modeli seçin.
3. `llama-server` ilk açılışta inmediyse **Ayarlar › Motor & Sunucu › llama-server Kurulumu**'ndaki **llama-server İndir** düğmesiyle indirin.
4. Sunucuyu **Motor & Sunucu**'daki **Başlat** ile açın. **Açılışta AI sunucusunu otomatik başlat** seçeneği açık gelir; model ve `llama-server` kuruluysa sunucu sonraki açılışlarda kendiliğinden başlar.

Başlıktaki gösterge sunucunun durumunu yazar: **AI Hazır**, **Yükleniyor** ya da **AI Kapalı**. Göstergeye tıklamak Ayarlar'ı açar. Sohbet modeli kurulu değilken göstergenin ipucu, modelin Model Merkezi'nden kurulabileceğini söyler. Büyük bir modelin yüklenmesi bir dakikayı geçebilir; Katip sunucunun açılmasını üç dakika bekler.

## İnternet ve gizlilik

Yazdığınız metin cihazdan çıkmaz. Katip internete yalnızca şu durumlarda bağlanır:

- açılışta güncelleme denetlerken GitHub'a (Ayarlar › Gelişmiş'ten kapatılabilir). Bu istekte yalnızca uygulamanın sürüm bilgisi indirilir; metin, ayar ya da kimlik bilgisi gönderilmez
- siz istediğinizde: `llama-server` (llama.cpp'nin GitHub'daki son sürümü) ya da metin tanıma modelini indirirken GitHub'a. Taranmış sayfalar ve görüntüler cihazda okunur, hiçbir yere gönderilmez
- siz istediğinizde: yapay zekâ modeli ya da LLM'siz modellerden birini (dil bilgisi, noktalama, bağlam, kişi/yer, duygu, anlamsal arama) indirirken ve Ayarlar'da model ararken Hugging Face'e, güncellemeyi onayladığınızda GitHub'a. İlk açılış penceresinde **Seçilenleri indir** dediğinizde de yalnızca seçtiğiniz modeller indirilir

Dil panelindeki **TDK'da aç** bağlantısı, `sozluk.gov.tr` sayfasını kendi tarayıcınızda açar.

## Verilerin yeri

Ayarlar, modeller ve `llama-server` kullanıcı yapılandırma dizininde tutulur:

| Platform | Dizin |
|----------|-------|
| Windows | `%AppData%\Katip\` |
| macOS | `~/Library/Application Support/Katip/` |
| Linux | `~/.config/Katip/` |

Dizinin içinde:

| Ad | İçerik |
|----|--------|
| `config.json` | Ayarlar |
| `models/` | Sohbet modelleri (GGUF) |
| `llama-server/` | `llama-server` programı |
| `dilbilgisi/` | Dil bilgisi denetimi modeli (GECTurk) |
| `noktalama/` | Noktalama modeli |
| `baglam/` | Cümleye göre eş anlamlı modeli (BERTurk) |
| `varlik/` | Kişi ve yer adları modeli |
| `duygu/` | Duygu akışı modeli |
| `anlam/` | Anlamsal arama modeli (Bilge-embedding-1B) ve vektör önbelleği |
| `ocr/` | Metin tanıma modeli (Tesseract Türkçe) |
| `profiles/` | Tarz profilleri (`.tarz`) |

Kişisel sözlüğünüz (**Sözlüğe ekle** ile eklediğiniz kelimeler) ve arayüz tercihleri (gece ya da gündüz modu, yazı tipi ve boyutu, açılışta güncelleme denetimi, **Hedef okur** seçimi, ilk açılış penceresinin gösterildiği bilgisi) bu dizinde değil, uygulamanın web görünümü deposunda tutulur. Katip klasörünü kopyalamak bunları taşımaz, silmek de sıfırlamaz.

Belgeleriniz bu dizinde durmaz; `.kitap` dosyaları kaydettiğiniz yerdedir. Katip belgeyi kendiliğinden kaydetmez: kaydedilmemiş değişiklik varken başlıkta dosya adının yanında küçük bir nokta görünür ve pencereyi kapatırken onay sorulur.

## Geliştirme gereksinimleri

- [Rust](https://rustup.rs/) (stable, en az 1.92)
- [Node.js 20+](https://nodejs.org/) (sürüm paketleri Node.js 22 ile derlenir)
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
npm run tauri build                  # uygulama ve kurulum paketleri
npm run tauri build -- --no-bundle   # yalnızca uygulama, kurulum paketi olmadan
```

Kurulum paketleri `src-tauri/target/release/bundle/` altına yazılır: Windows'ta `nsis`, Linux'ta `deb`, `rpm` ve `appimage`, macOS'te `dmg`. Her sistem yalnızca kendi paketlerini derler. Yayımlanan paketler GitHub'da derlenir ve güncelleme için imzalanır; imza anahtarı depoda yoktur.

Denetimler (depo kökünden):

```bash
npm run surum-denetimi              # sürümden önce: hepsi birden (bkz. testler/README.md)
npm run surum-denetimi -- --hizli   # derleme ve arayüz testleri olmadan
npm run check                       # Svelte + TypeScript
npm run test:arka                   # Rust arka uç testleri (birim testleri ve örnek metinler)
npm run test:derle                  # arayüz testleri için uygulamayı derler
npm run test:arayuz                 # arayüz testleri (yalnızca Windows)
cd crates/katip-dilbilgisi && cargo test --release    # dil bilgisi denetimi
```

Arayüz testleri uygulamayı boş bir veri diziniyle açar (`KATIP_VERI_DIZINI` ortam değişkeni); kendi ayarlarınıza ve indirdiğiniz modellere dokunulmaz.

Sonraki adım: [Kullanım](kullanim.md).
