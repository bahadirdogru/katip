# Katip 0.7.1

0.7.0'daki beş hatayı gideren düzeltme sürümü. Yeni özellik yoktur. Hataların çoğu, sitenin ekran görüntüleri gerçek uygulamadan yeniden alınırken görüldü.

## Düzeltmeler

- **Eş anlamlılar:** cümleye göre sıralanan eş anlamlılar çekimlenince iki öneri aynı biçime düşerse liste kilitleniyor, sonra bakılan kelimelerde de eski liste kalıyordu. Yinelenen öneriler ve bakılan kelimenin kendisi artık listeye girmez.
- **Yazım denetimi:**
  - Bilinen kişi ve yer adları (*Zeynep*, *Mehmet*, *Bozcaada*) artık hatalı işaretlenmez. Yanlış yazılmış kelime büyük harfle başlasa da işaretlenir (*Herkez*, *Guzel*).
  - Kesme işaretinden sonraki ek tek başına denetlenmez: *Foça’nın*, *Cunda'nın*.
- **Kısayol:** `Ctrl+Shift+I`, araç çubuğunda seçili kipi kullanır. Önceden hangi kip seçili olursa olsun **Düzelt** kipiyle çalışıyordu.
- **Tutarlılık Tara:** yalnızca ilk beş paragrafa bakıyordu; artık en az 20 karakterlik bütün paragraflara bakar. Düğme ilerlemeyi gösterir; yeniden tıklanınca ya da panel kapanınca tarama durur.
- **Tarz Denetimi:**
  - Varsayılan profildeki ikinci kural "yani" yerine Almanca bir kısaltma ("d.h.") öneriyordu. Yerine "ve saire → vs." kuralı geldi. Diskteki profil hiç düzenlenmemişse kendiliğinden yenilenir; düzenlediğiniz profile dokunulmaz.
  - Kart onaylanınca yalnızca kuralın bulduğu söz değişir. Önceden söz metinde kuraldakinden farklı yazılmışsa ("Ve Benzeri") paragrafın tamamı öneriyle değişebiliyordu.
  - Söz kelimenin ortasında aranmaz ("Neve benzeri" eşleşmez). Birden çok kelimelik söz ek almışsa sayılmaz ("ve benzerini"); tek kelimelik kural ek almış yazımı da yakalar ("herkez" → "herkezin").
  - Kartların kaynağı "AI önerisi" yerine "Tarz kuralı" diye yazar.

**0.4.0 ve sonrasını kullanıyorsanız** Katip bu sürümü açılışta önerir. **0.3.0 ve öncesinde** güncelleyici yoktur; bu sürümü elle kurun.

## Site ve belgeler

- Sitedeki bütün sayfalar koda karşı baştan denetlendi ve tamamlandı; Kullanım sayfası arayüzdeki bütün panelleri, menüleri ve kısayolları anlatır.
- 20 ekran görüntüsü güncel uygulamadan alındı. Görüntüler `npm run ekran` ile yeniden alınabilir.

## Kurulum

| Platform | x64 (amd64) | arm64 |
|----------|-------------|-------|
| Windows 10/11 | `Katip_0.7.1_x64-setup.exe` | `Katip_0.7.1_arm64-setup.exe` |
| Linux | `Katip_0.7.1_amd64.deb`, `Katip-0.7.1-1.x86_64.rpm`, `Katip_0.7.1_amd64.AppImage` | `Katip_0.7.1_arm64.deb`, `Katip-0.7.1-1.aarch64.rpm`, `Katip_0.7.1_aarch64.AppImage` |
| macOS 13.3+ | `Katip_0.7.1_x64.dmg` (Intel) | `Katip_0.7.1_aarch64.dmg` (Apple Silicon) |

- **Windows:** kurulum dosyaları imzalı değildir; SmartScreen uyarı gösterebilir.
- **macOS:** en az macOS 13.3 (Ventura) gerekir. Paketler Apple geliştirici sertifikasıyla imzalanmamıştır; ilk açılışta Gatekeeper engellerse uygulamaya sağ tıklayıp **Aç**'ı seçin.
- **Linux:** `webkit2gtk-4.1` gerekir (deb/rpm paketleri bağımlılık olarak ister).

## Bilinen sınırlamalar

- Eş anlamlı listesi, kısayol kipi ve tutarlılık taraması düzeltmeleri gerçek modelle uçtan uca denenmedi; yazım denetimi ve tarz kuralı gerçek uygulamada otomatik testle sınanır.
- Yazım denetimi yalnızca çözümleyicinin ve sözlüğün bildiği özel adları tanır; tanımadığı adı işaretler. Sağ tık menüsündeki **Sözlüğe ekle** ile kalıcı olarak eklenebilir.
- Tarz kuralı bir paragrafta sözün yalnızca ilk geçtiği yeri bildirir.
- Arayüz denetimi yalnızca Windows'ta çalışır; Linux ve macOS paketleri derlenir, ancak çalıştırılarak denenmez.
- 0.7.0 notlarındaki öteki sınırlamalar geçerlidir.

## Lisans

Kod AGPL-3.0. Gömülü veriler kendi kaynak lisanslarını korur; kök sıklığı tablosu FrequencyWords (CC BY-SA 4.0) ve DerlemTR verisinden türetilmiştir. Modeller uygulamayla dağıtılmaz, siz indirirsiniz.
