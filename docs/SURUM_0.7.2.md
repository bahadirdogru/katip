# Katip 0.7.2

Yazım denetimini yenileyen sürüm. Ayrıca bu sürümden başlayarak her sürüm, depodaki ölçüm kapısından geçerek yayımlanır.

## Yazım denetimi

Kelimenin doğru yazılıp yazılmadığına artık Katip'in kendi Türkçe çözümleyicisi karar verir. Önceki sürümlerde karar, derlemden üretilmiş bir yazım sözlüğüne (hunspell) dayanıyordu; o sözlük doğru kelimeleri yanlış, bazı yanlışları doğru sayıyordu. Sözlük artık yalnızca öneri üretir.

- **Artık işaretlenmeyenler:**
  - Düzeltme işaretli yazımlar: *hikâye*, *hâlâ*, *rüzgâr*, *kâğıt*.
  - Kısaltmalar: *TDK*, *TBMM*, *TRT*, *vb.*
  - Birleşik ve çekimli kelimeler: *büyükanne*, *çevrimiçi*, *önbelleğini*.
- **Artık işaretlenenler:**
  - Sözlüğün kabul ettiği yanlışlar: *buyuk*, *komsu*, *konuşdu*, *hakında*, *metod*, *müsade*, *ambülans*.
  - Bitişik yazılan yaygın yanlışlar, çekimli biçimleriyle: *birgün*, *heryer*, *farkettim*, *terketti*, *şuan*, *yanısıra*.
- **Öneriler:**
  - Türkçe harfsiz yazılmış kelimede Türkçe harfli biçim önerilir: *cicek* → *çiçek*, *ogrenci* → *öğrenci*.
  - Bilinen yanlışta doğrusu, çekimiyle birlikte önerilir: *farkettim* → *fark ettim*.
  - Sözlüğün geçersiz önerileri (*cic ek*) listeden çıkarılır.
- **Kişisel sözlük:** küçük harfle eklenen kelimenin cümle başındaki büyük harfli yazımı da kabul edilir.

Düzeltme işareti konmamış yazım (*hikaye*) yanlış sayılmaz. Sözlüklerde ayrı madde olarak da geçen eski ya da ikili yazımlar (*makina*, *meyva*, *ızdırap*) işaretlenmez.

### Ölçüm

| Ölçü | 0.7.1 | 0.7.2 |
|---|---|---|
| İşaretlenen yanlış kelime | 153/160 | 159/160 |
| Kabul edilen doğru kelime | 216/220 | 250/250 (özel adlar ve kısaltmalarla) |
| Doğrusu sağ tık önerilerinde | 114/129 | 155/159 |
| Gerçek pencerede işaretlenmeyen kısaltma | 4/8 | 8/8 |
| Gerçek pencerede yanlış uyarısız cümle | 38/40 | 40/40 |

Bu küme, kurallar yazılırken bakılan kümedir. Kurallara bakılmadan yazılmış ayrı bir sınama kümesinde 80 yanlışın 73'ü işaretlendi, 120 doğru kelimenin 120'si kabul edildi. Kaçanlar çözümleyicinin kök sözlüğünde duran yaygın yanlışlardır: *sarmısak*, *müdahele*, *dersane*, *karnıbahar*, *eksersiz*, *çiklet*, *züccaciye*.

## Ölçüm kapısı

Sürüm denetimine "karne" adımı eklendi. Her sürüm, her yeni model ve her yeni özellik bu adımdan geçer:

- Hiçbir ölçü alt sınırının altına ve son sürümün gerisine düşemez; bilerek yapılan gerileme gerekçesiyle yazılır.
- Sayısı değişen her ölçü okunup onaylanır.
- Her komut ve kullanım kılavuzundaki her özellik, testleriyle birlikte özellik haritasında durur; testi olmayan özelliğin eksiği yazılıdır.
- İndirilen altı model etiketli kümelerle ölçülür; model, onu çalıştıran kod ya da küme değişirse yeniden ölçüm istenir. Sohbet modeli ölçülmeden kataloğa giremez.

Ölçüler, sınırlar ve yöntem: [testler/olcum](https://github.com/bahadirdogru/katip/blob/main/testler/olcum/README.md); güncel sayılar: [KARNE.md](https://github.com/bahadirdogru/katip/blob/main/testler/olcum/KARNE.md).

**0.4.0 ve sonrasını kullanıyorsanız** Katip bu sürümü açılışta önerir. **0.3.0 ve öncesinde** güncelleyici yoktur; bu sürümü elle kurun.

## Kurulum

| Platform | x64 (amd64) | arm64 |
|----------|-------------|-------|
| Windows 10/11 | `Katip_0.7.2_x64-setup.exe` | `Katip_0.7.2_arm64-setup.exe` |
| Linux | `Katip_0.7.2_amd64.deb`, `Katip-0.7.2-1.x86_64.rpm`, `Katip_0.7.2_amd64.AppImage` | `Katip_0.7.2_arm64.deb`, `Katip-0.7.2-1.aarch64.rpm`, `Katip_0.7.2_aarch64.AppImage` |
| macOS 13.3+ | `Katip_0.7.2_x64.dmg` (Intel) | `Katip_0.7.2_aarch64.dmg` (Apple Silicon) |

- **Windows:** kurulum dosyaları imzalı değildir; SmartScreen uyarı gösterebilir.
- **macOS:** en az macOS 13.3 (Ventura) gerekir. Paketler Apple geliştirici sertifikasıyla imzalanmamıştır; ilk açılışta Gatekeeper engellerse uygulamaya sağ tıklayıp **Aç**'ı seçin.
- **Linux:** `webkit2gtk-4.1` gerekir (deb/rpm paketleri bağımlılık olarak ister).

## Bilinen sınırlamalar

- Eski imlayla yazılmış metinlerde (*edib*, *genc*) öncekinden çok kelime işaretlenir; çözümleyici bugünkü yazımı esas alır.
- Çözümleyicinin tanımadığı kelime (yabancı söz, yöresel kelime, yeni terim) işaretlenir; **Sözlüğe ekle** ile kalıcı olarak eklenebilir ya da söz yabancı dil olarak işaretlenebilir.
- Sağ tık menüsündeki öneri süzgeci ölçülmez; yukarıdaki öneri ölçüsü süzgeçsiz listeye göredir.
- Ölçüm kümelerini dil modelleri hazırladı; bir editör gözden geçirmedi.
- Karnenin gösterdiği öteki açıklar duruyor: kişi dizini unvanı düşürür ve lakabı ad sanabilir, duygu akışı düz cümleyi olumlu okuyabilir, dil bilgisi modeli kesme işareti ve büyük harf hatalarını kaçırır, noktalama önerisi virgüllerin çoğunu önermez.
- Arayüz denetimi yalnızca Windows'ta çalışır; Linux ve macOS paketleri derlenir, ancak çalıştırılarak denenmez.
- 0.7.1 notlarındaki öteki sınırlamalar geçerlidir.

## Lisans

Kod AGPL-3.0. Gömülü veriler kendi kaynak lisanslarını korur; kök sıklığı tablosu FrequencyWords (CC BY-SA 4.0) ve DerlemTR verisinden türetilmiştir. Modeller uygulamayla dağıtılmaz, siz indirirsiniz.
