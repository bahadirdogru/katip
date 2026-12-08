# Katip 0.2.0

Metninizi sayan ve neyi iyileştirebileceğinizi gösteren metin çözümlemesi. Hepsi çevrimdışı çalışır, yapay zekâ modeli gerektirmez. **Dil paneli (F7) › Metin** sekmesindedir.

## Yenilikler

- **İstatistikler:** kelime, harf, cümle, farklı kavram, deyim, atasözü ve birleşik fiil sayısı; tahminî okuma süresi. Deyimler çekimli hâlleriyle de bulunur (*göz attılar* → **göz atmak**)
- **Okunabilirlik:** Ateşman puanı ve en zor cümleler
- **Yakın tekrarlar:** birkaç cümle içinde yinelenen kelimeler; eş anlamlıları metindeki ekleriyle önerilir (*bahçenin* → *bostanın*) ve tek tıkla değiştirilir
- **Az bilinen kelimeler:** tanımlarıyla birlikte
- **Üslup:** kelime çeşitliliği, edilgen cümle oranı, cümle ritmi, art arda aynı zamanla biten cümleler
- **Köken dağılımı** ve başlıklara göre **bölüm karşılaştırması**
- Listedeki ögeye tıklayınca metindeki yeri seçilir; yalnızca seçili bölüm de incelenebilir

## Kurulum

| Platform | x64 (amd64) | arm64 |
|----------|-------------|-------|
| Windows 10/11 | `Katip_0.2.0_x64-setup.exe` | `Katip_0.2.0_arm64-setup.exe` |
| Linux | `Katip_0.2.0_amd64.deb`, `Katip-0.2.0-1.x86_64.rpm`, `Katip_0.2.0_amd64.AppImage` | `Katip_0.2.0_arm64.deb`, `Katip-0.2.0-1.aarch64.rpm`, `Katip_0.2.0_aarch64.AppImage` |
| macOS 13.3+ | `Katip_0.2.0_x64.dmg` (Intel) | `Katip_0.2.0_aarch64.dmg` (Apple Silicon) |

- **Windows:** kurulum dosyaları imzalı değildir; SmartScreen uyarı gösterebilir.
- **macOS:** en az macOS 13.3 (Ventura) gerekir; daha eski sürümler desteklenmez. Paketler Apple geliştirici sertifikasıyla imzalanmamıştır (yalnızca geçici imza). İlk açılışta Gatekeeper engellerse uygulamaya sağ tıklayıp **Aç** deyin.
- **Linux:** `webkit2gtk-4.1` gerekir (deb/rpm paketleri bağımlılık olarak ister).

Dil paneli ve yazım denetimi ek kurulum gerektirmez. AI düzeltme için uygulama içindeki sihirbaz `llama-server` ve bir GGUF modeli (1–4,5 GB) indirir.

## Bilinen sınırlamalar

- AI düzeltme akışı bu sürümde gerçek bir modelle uçtan uca denenmedi (otomatik testler sahte sunucu kullanır).
- Bu sürümün yeni özellikleri otomatik testlerle ve tarayıcıda denendi; paketlenmiş uygulamada henüz denenmedi.
- Yakın tekrarlarda önerilen eş anlamlılar her zaman bağlama uymaz; seçerken anlamına bakın.
- Az bilinen kelimeler film alt yazısı sıklığına dayanır; bildik kelimeler de listeye girebilir.
- Önceki sürümler yalnızca Windows x64'te çalıştırılıp denenmiştir. Windows arm64, Linux ve macOS paketleri derlenmiş, ancak çalıştırılmamıştır.
- Hiçbir paket temiz bir makinede kurulup denenmedi.
- Eş/zıt anlam verisinde alakasız sonuçlar bulunabilir; deyim/atasözü ayrımı bazı kayıtlarda sezgiseldir.
- Biçimbilim: birleşik adların iyelikli çekimi ve kısa çizgili/şapkalı kelimelerin üretimi hatalı olabilir.
- Sözlük verisinin bir bölümünün lisans incelemesi sürmektedir ([kaynaklar.md](kaynaklar.md), 10. bölüm).

## Lisans

Kod AGPL-3.0. Gömülü veriler kendi kaynak lisanslarını korur.
