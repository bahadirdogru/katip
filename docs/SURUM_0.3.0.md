# Katip 0.3.0

Büyük dil modeli gerektirmeyen, çevrimdışı **dil bilgisi denetimi**. İsteğe bağlıdır: modeli bir kez indirirsiniz, sonrasında metniniz bilgisayarınızdan çıkmadan denetlenir.

## Yenilikler

- **Dil bilgisi denetimi:** ayrı ya da bitişik yazım, ek ve kesme işareti gibi yazım kuralı hatalarını cümle bağlamına bakarak bulur
  - **Ayarlar › Model Merkezi**'nden model indirilir (420 MB, bir kez)
  - **Düzeltmeler** panelindeki **Dil bilgisini denetle** düğmesi belgenin tamamını tarar
  - Her bulgu, kuralının açıklamasıyla ayrı bir karttır; siz onaylamadan metin değişmez. Kalın ve italik yazı korunur
  - Ayrı yazılmış "-de/-da" ekini birleştirme önerileri (*sen de kalmış* → *sende kalmış*) ayrı bir anahtardadır ve yanlış alarmı artırdığı için varsayılan olarak kapalıdır
  - Model iki dakika kullanılmayınca bellekten çıkar; istenince Model Merkezi'nden silinir
- **Sözlük:** 53 yeni sözcük, 39 bitişik yazım yanlışı, 176 eş anlam ve 149 zıt anlam çifti

## Kurulum

| Platform | x64 (amd64) | arm64 |
|----------|-------------|-------|
| Windows 10/11 | `Katip_0.3.0_x64-setup.exe` | `Katip_0.3.0_arm64-setup.exe` |
| Linux | `Katip_0.3.0_amd64.deb`, `Katip-0.3.0-1.x86_64.rpm`, `Katip_0.3.0_amd64.AppImage` | `Katip_0.3.0_arm64.deb`, `Katip-0.3.0-1.aarch64.rpm`, `Katip_0.3.0_aarch64.AppImage` |
| macOS 13.3+ | `Katip_0.3.0_x64.dmg` (Intel) | `Katip_0.3.0_aarch64.dmg` (Apple Silicon) |

- **Windows:** kurulum dosyaları imzalı değildir; SmartScreen uyarı gösterebilir.
- **macOS:** en az macOS 13.3 (Ventura) gerekir; daha eski sürümler desteklenmez. Paketler Apple geliştirici sertifikasıyla imzalanmamıştır (yalnızca geçici imza). İlk açılışta Gatekeeper engellerse uygulamaya sağ tıklayıp **Aç** deyin.
- **Linux:** `webkit2gtk-4.1` gerekir (deb/rpm paketleri bağımlılık olarak ister).

Dil paneli ve yazım denetimi ek kurulum gerektirmez. AI düzeltme için uygulama içindeki sihirbaz `llama-server` ve bir GGUF modeli (1–4,5 GB) indirir.

## Bilinen sınırlamalar

- Dil bilgisi denetimi her hatayı bulmaz: elle yazılmış 36 hatalı cümlenin 27'sini düzeltti (*farkettim* gibi bazı yanlışları kaçırır). 1.000 edebî cümlenin 2'sinde yanlış alarm verdi.
- Denetim çalışırken yaklaşık 450 MB ek bellek kullanır; denenen bilgisayarda 150 paragraf 25 saniye sürdü.
- Dil bilgisi denetimi yalnızca Windows x64'te, derlenmiş uygulamada denendi. Windows arm64, Linux ve macOS paketleri derlenmiş, ancak çalıştırılmamıştır.
- Hiçbir paket temiz bir makinede kurulup denenmedi.
- AI düzeltme akışı bu sürümde gerçek bir modelle uçtan uca denenmedi (otomatik testler sahte sunucu kullanır).
- Yakın tekrarlarda önerilen eş anlamlılar her zaman bağlama uymaz; seçerken anlamına bakın.
- Az bilinen kelimeler film alt yazısı sıklığına dayanır; bildik kelimeler de listeye girebilir.
- Eş/zıt anlam verisinde alakasız sonuçlar bulunabilir; deyim/atasözü ayrımı bazı kayıtlarda sezgiseldir.
- Biçimbilim: birleşik adların iyelikli çekimi ve kısa çizgili/şapkalı kelimelerin üretimi hatalı olabilir.
- Sözlük verisinin bir bölümünün lisans incelemesi sürmektedir ([kaynaklar.md](https://github.com/bahadirdogru/katip/blob/main/docs/kaynaklar.md), 10. bölüm).

## Lisans

Kod AGPL-3.0. Gömülü veriler kendi kaynak lisanslarını korur. Dil bilgisi modeli (GECTurk `gec-tr-seq-tagger`) Apache-2.0 lisanslıdır ve uygulamayla dağıtılmaz; siz indirirsiniz ([ayrıntılar](https://github.com/bahadirdogru/katip/blob/main/crates/katip-dilbilgisi/README.md)).
