# Katip 0.1.0

Katip'in Tauri (Rust) + SvelteKit ile yeniden yazılmış ilk sürümü. Çevrimdışı çalışan Türkçe metin düzenleyici: LLM gerektirmeyen dil araçları her zaman hazır, yerel AI düzeltme isteğe bağlı.

## Öne çıkanlar

- **Dil paneli (F7):** sözlük, eş ve zıt anlamlılar (tek tıkla metinde değiştirme), kök ve ek çözümleme, çekim tabloları, kelimeyi içeren deyim ve atasözleri, yazım kılavuzu notu
- **Deyim ve atasözü araması:** 15 binden fazla deyim, 4 binden fazla atasözü; Türkçe karakter yazmadan da bulur
- **Metin araçları:** tekrarlanan kökler, ASCII → Türkçe karakter düzeltme
- **Yazım denetimi:** öneriler ve sık yapılan yanlışlar listesi
- **Yerel AI iyileştirme:** paragraf/seçim bazlı, 4 mod, kelime bazlı fark ve değişiklik bazında onay/red, toplu tarama
- **`.kitap` paketleri:** metin, yorumlar, özet ve geçmiş tek dosyada
- **Birleşik sözlük:** 25 etiketli kaynaktan 131 bin madde başı, 232 bin tanım (kaynaklar ve lisanslar: [kaynaklar.md](kaynaklar.md))

Görüntülü özellik anlatımı: [README](../README.md#özellikler).

## Kurulum

| Platform | x64 (amd64) | arm64 |
|----------|-------------|-------|
| Windows 10/11 | `Katip_0.1.0_x64-setup.exe` | `Katip_0.1.0_arm64-setup.exe` |
| Linux | `Katip_0.1.0_amd64.deb`, `Katip-0.1.0-1.x86_64.rpm`, `Katip_0.1.0_amd64.AppImage` | `Katip_0.1.0_arm64.deb`, `Katip-0.1.0-1.aarch64.rpm`, `Katip_0.1.0_aarch64.AppImage` |
| macOS 13.3+ | `Katip_0.1.0_x64.dmg` (Intel) | `Katip_0.1.0_aarch64.dmg` (Apple Silicon) |

- **Windows:** kurulum dosyaları imzalı değildir; SmartScreen uyarı gösterebilir.
- **macOS:** en az macOS 13.3 (Ventura) gerekir; daha eski sürümler desteklenmez (macOS 10.15'te uygulama açılışta çöker). Paketler Apple geliştirici sertifikasıyla imzalanmamıştır (yalnızca geçici imza). İlk açılışta Gatekeeper engellerse uygulamaya sağ tıklayıp **Aç** deyin.
- **Linux:** `webkit2gtk-4.1` gerekir (deb/rpm paketleri bağımlılık olarak ister).

Dil paneli ve yazım denetimi ek kurulum gerektirmez. AI düzeltme için uygulama içindeki sihirbaz `llama-server` ve bir GGUF modeli (1–4,5 GB) indirir.

## Bilinen sınırlamalar

- AI düzeltme akışı bu sürümde gerçek bir modelle uçtan uca denenmedi (otomatik testler sahte sunucu kullanır).
- Uygulama yalnızca Windows x64'te çalıştırılıp denenmiştir. Windows arm64, Linux ve macOS paketleri derlenmiş, ancak çalıştırılmamıştır.
- Hiçbir paket temiz bir makinede kurulup denenmedi.
- Eş/zıt anlam verisinde alakasız sonuçlar bulunabilir; deyim/atasözü ayrımı bazı kayıtlarda sezgiseldir.
- Biçimbilim: birleşik adların iyelikli çekimi ve kısa çizgili/şapkalı kelimelerin üretimi hatalı olabilir.
- Sözlük verisinin bir bölümünün lisans incelemesi sürmektedir ([kaynaklar.md](kaynaklar.md), 10. bölüm).

## Lisans

Kod AGPL-3.0. Gömülü veriler kendi kaynak lisanslarını korur.
