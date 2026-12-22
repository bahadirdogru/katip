# Katip 0.6.1

0.6.0'daki üç arayüz hatasını gideren düzeltme sürümü. Yeni özellik yoktur.

## Düzeltmeler

- **Arama çubuğu:** çubuk açılırken arka planda bir hata döngüsü oluşuyordu; giderildi.
- **Yabancı dil menüsü:** dil seçildikten sonra menü açık kalıyordu; artık kapanır.
- **Dipnot:** yeni dipnot eklenince imleç dipnot kutusuna güvenilir biçimde geçer.

## Sürüm denetimi

Bu sürümden başlayarak paketler otomatik denetim geçmeden derlenmez. Denetim iki bölümdür:

- **Arka uç:** örnek metinlerle noktalama, editör okuması, hikâye tutarlılığı, seviye uygunluğu, çekimli arama, Word ve InDesign'a aktarma, `.kitap` kaydetme ve açma.
- **Arayüz:** derlenmiş uygulama açılır ve kullanıcı gibi kullanılır (yazma, bul ve değiştir, dipnot, yabancı söz, noktalama denetimi, Editör sekmesi, dosya menüsü, yazım önerisi).

Yukarıdaki üç hatayı bu denetim buldu. Ayrıntı: [testler/README.md](https://github.com/bahadirdogru/katip/blob/main/testler/README.md).

**0.4.0 ve sonrasını kullanıyorsanız** Katip bu sürümü açılışta önerir. **0.3.0 ve öncesinde** güncelleyici yoktur; bu sürümü elle kurun.

## Kurulum

| Platform | x64 (amd64) | arm64 |
|----------|-------------|-------|
| Windows 10/11 | `Katip_0.6.1_x64-setup.exe` | `Katip_0.6.1_arm64-setup.exe` |
| Linux | `Katip_0.6.1_amd64.deb`, `Katip-0.6.1-1.x86_64.rpm`, `Katip_0.6.1_amd64.AppImage` | `Katip_0.6.1_arm64.deb`, `Katip-0.6.1-1.aarch64.rpm`, `Katip_0.6.1_aarch64.AppImage` |
| macOS 13.3+ | `Katip_0.6.1_x64.dmg` (Intel) | `Katip_0.6.1_aarch64.dmg` (Apple Silicon) |

- **Windows:** kurulum dosyaları imzalı değildir; SmartScreen uyarı gösterebilir.
- **macOS:** en az macOS 13.3 (Ventura) gerekir. Paketler Apple geliştirici sertifikasıyla imzalanmamıştır; ilk açılışta Gatekeeper engellerse uygulamaya sağ tıklayıp **Aç**'ı seçin.
- **Linux:** `webkit2gtk-4.1` gerekir (deb/rpm paketleri bağımlılık olarak ister).

## Bilinen sınırlamalar

- Arayüz denetimi yalnızca Windows'ta çalışır; Linux ve macOS paketleri derlenir, ancak çalıştırılarak denenmez.
- Model gerektiren iki arayüz testi varsayılan denetimde atlanır.
- .icml dosyası InDesign'da, dipnotlu .docx dosyası Microsoft Word'de açılarak denenmedi.
- 0.6.0 notlarındaki öteki sınırlamalar geçerlidir.

## Lisans

Kod AGPL-3.0. Gömülü veriler kendi kaynak lisanslarını korur; kök sıklığı tablosu FrequencyWords (CC BY-SA 4.0) ve DerlemTR verisinden türetilmiştir. Modeller uygulamayla dağıtılmaz, siz indirirsiniz.
