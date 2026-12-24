# Katip 0.7.0

Dışa aktarılan her biçim geri alınır; yapay zekâ düzeltme kataloğu ölçülerek yenilendi.

## Yenilikler

- **İçe aktarma, dışa aktarmanın karşılığı oldu.** Katip'in yazdığı her dosya türü (.docx, .icml, .txt) **Dosya › İçe aktar** ile ya da pencereye sürükleyerek geri açılır.
  - **InDesign / InCopy (.icml)** dosyaları artık açılır: başlıklar, kalın, italik, altı ve üstü çizili yazı, üst ve alt simge, hizalama, alıntılar, dipnotlar ve yabancı söz işaretleri gelir.
  - **Word (.docx)** dosyalarından artık dipnotlar, alıntılar, hizalama (ortalı, sağa yaslı, iki yana yaslı), üst ve alt simge, yabancı söz işaretleri ve altı düzey başlık da gelir.
  - Dışa aktarırken eklenen heceleme tireleri geri alınırken atılır; izlenen değişikliklerde silinen metin alınmaz.
- **Word'e aktarma:** 3–6. düzey başlıklar kendi başlık stiliyle (Heading 3–6) yazılır.
- **Yapay zekâ sunucusu düşünme kipi kapalı başlar.** Düşünen modeller yanıtın tamamını düşünmeye harcayıp boş dönebiliyordu.

## Düzeltmeler

- **Seçili model kurulu sayılır.** Katip yalnızca belleğinize göre *önerdiği* model diskteyse kurulumu tamam sayıyordu; başka bir modeli kullananlarda sunucu açılışta başlamıyor, başlıkta "model kurulu değil" yazıyordu. Artık ayarlardaki model dosyası yerindeyse kurulum tamamdır.
- **Büyük modeller için süre sınırları:** sunucunun açılması için beklenen süre 1 dakikadan 3 dakikaya, bir düzeltme isteğinin süresi 2 dakikadan 10 dakikaya çıkarıldı. Gemma 4 12B ölçümde 64 saniyede yüklendi; eski sınırla "hazır olmadı" hatası veriyordu.
- Bellek yetmediğinde gösterilen ileti artık katalogda olmayan modelleri önermez.

## Model kataloğu değişti

Yapay zekâ düzeltme için **Ayarlar › Model Merkezi**'nde önerilen modeller ilk kez Katip'in kendi düzeltme isteğiyle ölçüldü: 12 örnek paragraf (9'u hatalı, 3'ü hatasız; toplam 30 hata), uygulamanın gönderdiği istekle ve sunucu seçenekleriyle. Yanıtlar hem sayıldı hem okundu.

| Model | Durum | Ölçümde |
|---|---|---|
| **Gemma 4 12B** (7 GB, 16 GB bellek) | yeni; 14 GB ve üstü bellekte önerilir | 30 hatanın 30'unu düzeltti; 12 örneğin 2'sinde metne gereksiz dokundu |
| **Trendyol-LLM-8B-T1** (5 GB, 8 GB bellek) | yeni; varsayılan | 30 hatanın 18'ini düzeltti; hatasız metinlere dokunmadı, 5 örnekte anlamı etkileyen küçük değişiklik yaptı |
| Turkcell-LLM-7b-v1 | çıkarıldı (eski varsayılan) | 12 örneğin 10'unda içeriği değiştirdi (*Garın önünde durup çevresine baktı* → *Garın beklediği ve çevresine baktığı yerdi*) |
| Qwen2.5-3B-Instruct | çıkarıldı | Hataların çoğunu bıraktı; hatasız metinde *öğleden önce*'yi *öğleden sonra* yaptı |
| OpenR1-Qwen-7B-Turkish | çıkarıldı | Her örnekte düzeltilmiş metin yerine düşünme dökümü yazdı |
| BitNet b1.58-2B-4T | çıkarıldı | `llama-server` bu dosyayı yükleyemiyor |

Gemma 4 E4B, Kumru-2B ve Turkish-Gemma-9b-T1 de denendi ve aynı nedenlerle kataloğa alınmadı.

**Neden çıkardık:** düzeltme önerisi paragrafın yerine konur. Düzgün görünen ama anlamı değiştiren bir öneri, kaçırılmış bir yazım hatasından kötüdür, çünkü onaylanabilir.

**Nelerden vazgeçtik:**

- **Küçük model kalmadı.** Denenen üç küçük modelin hiçbiri metni bozmadan düzeltemedi. Kalan en küçük model (Trendyol, 5 GB) 8 GB bellek için önerilir; yaklaşık 6 GB'ın altında Katip "Sığmaz" der ve indirmeyi kapatır. Sohbet modeli gerektirmeyen araçlar (yazım, noktalama, dil bilgisi, editör okuması ve ötekiler) bundan etkilenmez.
- **Hız.** Kalan iki model işlemcide yavaştır: kısa bir paragraf 20–30 saniye sürer.

**Eski modellerden birini kullanıyorsanız** dosyanız silinmez ve Katip onu kullanmaya devam eder. Model artık katalog listesinde görünmez; bu yüzden uygulama içinden silinemez ve başka modele geçtikten sonra listeden yeniden seçilemez. Başka bir GGUF modelini Model Merkezi'ndeki Hugging Face içe aktarmasıyla kurabilirsiniz.

Ölçümün tamamı, örnekler, ham yanıtlar ve yeniden çalıştırma betikleri: [testler/model-olcumu](https://github.com/bahadirdogru/katip/blob/main/testler/model-olcumu/README.md).

**0.4.0 ve sonrasını kullanıyorsanız** Katip bu sürümü açılışta önerir. **0.3.0 ve öncesinde** güncelleyici yoktur; bu sürümü elle kurun.

## Kurulum

| Platform | x64 (amd64) | arm64 |
|----------|-------------|-------|
| Windows 10/11 | `Katip_0.7.0_x64-setup.exe` | `Katip_0.7.0_arm64-setup.exe` |
| Linux | `Katip_0.7.0_amd64.deb`, `Katip-0.7.0-1.x86_64.rpm`, `Katip_0.7.0_amd64.AppImage` | `Katip_0.7.0_arm64.deb`, `Katip-0.7.0-1.aarch64.rpm`, `Katip_0.7.0_aarch64.AppImage` |
| macOS 13.3+ | `Katip_0.7.0_x64.dmg` (Intel) | `Katip_0.7.0_aarch64.dmg` (Apple Silicon) |

- **Windows:** kurulum dosyaları imzalı değildir; SmartScreen uyarı gösterebilir.
- **macOS:** en az macOS 13.3 (Ventura) gerekir. Paketler Apple geliştirici sertifikasıyla imzalanmamıştır; ilk açılışta Gatekeeper engellerse uygulamaya sağ tıklayıp **Aç**'ı seçin.
- **Linux:** `webkit2gtk-4.1` gerekir (deb/rpm paketleri bağımlılık olarak ister).

## Bilinen sınırlamalar

- Katalogdaki iki model de hata yapabilir (Gemma hatasız bir metinde *divanhanede*'yi *divanda* yaptı; Trendyol *yanlız*'ı *yanlış* diye düzeltti). Önerileri okumadan toplu onaylamayın.
- Model ölçümü 12 kısa paragraf ve model başına tek çalıştırmayla yapıldı; yalnızca **Düzelt** kipi ölçüldü. Kaba bir eleme için yeterlidir, ince sıralama için değil.
- .icml okuyucusu Katip'in kendi yazdığı dosyalarla sınandı; InDesign'ın yazdığı bir dosyayla denenmedi. Dipnotlu .docx dosyası Microsoft Word'de açılarak denenmedi.
- Listeler dışa aktarılırken "•" ya da "1." önekli paragraflara çevrildiği için geri alındığında da paragraf olarak gelir. Tablo ve resimler aktarılmaz.
- Arayüz denetimi yalnızca Windows'ta çalışır; Linux ve macOS paketleri derlenir, ancak çalıştırılarak denenmez. Model gerektiren iki arayüz testi varsayılan denetimde atlanır.
- 0.6.0 notlarındaki öteki sınırlamalar geçerlidir.
