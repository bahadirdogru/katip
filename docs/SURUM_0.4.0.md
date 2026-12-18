# Katip 0.4.0

Word ve PDF içe aktarma, anlama göre arama, cümleye göre eş anlamlı önerisi ve otomatik güncelleme.

## Yenilikler

- **İçe aktarma:** Word (.docx), PDF ve düz metin (.txt, .md) dosyaları **Dosya › İçe aktar** ile ya da pencereye sürüklenerek açılır
  - Word'den başlıklar, kalın, italik, altı ve üstü çizili yazı ve ortalama gelir
  - PDF'ten yalnızca metin gelir; paragraflar tahminîdir
- **Anlamsal arama** (Dil paneli › Metin): aradığınız kelimeler geçmese de o konudaki paragrafları bulur
  - Bilge-embedding-1B modeli (793 MB, bir kez) ve `llama-server` ister; sohbet modeli gerekmez
- **Cümleye göre eş anlamlı:** eş anlamlılar imlecin bulunduğu cümleye en iyi oturandan başlayarak sıralanır, kelimenin ekleriyle çekimlenir
  - BERTurk modeli ister (424 MB, bir kez); `llama-server` gerekmez
- **Otomatik güncelleme:** Katip açılışta GitHub'daki son sürüme bakar; yeni sürüm varsa sorar, imzasını doğrulayıp kurar. **Ayarlar › Gelişmiş**'ten kapatılabilir
- **Örnek metin:** Dosya menüsünden Ömer Seyfettin'in *Pembe İncili Kaftan* hikâyesinin ilk iki bölümü açılır

**0.3.0 ve öncesini kullanıyorsanız** bu sürümü elle kurun; o sürümlerde güncelleyici yoktur. Sonraki sürümler uygulama içinden önerilir; deb ve rpm kurulumunda sistem yönetici parolası ister.

## Kurulum

| Platform | x64 (amd64) | arm64 |
|----------|-------------|-------|
| Windows 10/11 | `Katip_0.4.0_x64-setup.exe` | `Katip_0.4.0_arm64-setup.exe` |
| Linux | `Katip_0.4.0_amd64.deb`, `Katip-0.4.0-1.x86_64.rpm`, `Katip_0.4.0_amd64.AppImage` | `Katip_0.4.0_arm64.deb`, `Katip-0.4.0-1.aarch64.rpm`, `Katip_0.4.0_aarch64.AppImage` |
| macOS 13.3+ | `Katip_0.4.0_x64.dmg` (Intel) | `Katip_0.4.0_aarch64.dmg` (Apple Silicon) |

- **Windows:** kurulum dosyaları imzalı değildir; SmartScreen uyarı gösterebilir.
- **macOS:** en az macOS 13.3 (Ventura) gerekir; daha eski sürümler desteklenmez. Paketler Apple geliştirici sertifikasıyla imzalanmamıştır (yalnızca geçici imza). İlk açılışta Gatekeeper engellerse uygulamaya sağ tıklayıp **Aç** deyin.
- **Linux:** `webkit2gtk-4.1` gerekir (deb/rpm paketleri bağımlılık olarak ister).

Dil paneli ve yazım denetimi ek kurulum gerektirmez. Modeller isteğe bağlıdır ve Ayarlar'dan indirilir.

## Bilinen sınırlamalar

- Yeni özellikler yalnızca Windows x64'te, derlenmiş uygulamada denendi. Öteki paketler derlenmiş, ancak çalıştırılmamıştır.
- Güncelleme bildirimi ve bozuk imzanın reddi denendi; gerçek bir güncellemenin kurulumu henüz denenmedi.
- BERTurk ve Bilge modellerinin uygulama içinden indirilmesi denenmedi; modeller elle yerleştirilerek sınandı.
- Taranmış PDF ve eski `.doc` dosyaları açılamaz. Görüntüler, tablo düzeni ve dipnotlar alınmaz.
- Anlamsal aramada uzun bir kitabın ilk taranması zaman alır (denenen 4 çekirdekli bilgisayarda 100 bin kelime için yaklaşık yarım saat, tahminî). Arama kalitesi yalnızca 8 sorguyla ölçüldü.
- Cümleye göre sıralamada ilk öneri 60 cümlenin 46'sında uygundu; önerilerin anlamına yine bakın.
- AI düzeltme akışı gerçek bir modelle uçtan uca denenmedi.
- Sözlük verisinin bir bölümünün lisans incelemesi sürmektedir ([kaynaklar.md](https://github.com/bahadirdogru/katip/blob/main/docs/kaynaklar.md), 10. bölüm).

## Lisans

Kod AGPL-3.0. Gömülü veriler kendi kaynak lisanslarını korur. Modeller uygulamayla dağıtılmaz, siz indirirsiniz: GECTurk Apache-2.0, BERTurk MIT, Bilge-embedding-1B bilge-community-1.0. Bilge ile geliştirilmiştir (<https://bilge.gov.tr/license>); Katip TÜBİTAK tarafından onaylanmış ya da desteklenmiş değildir.
