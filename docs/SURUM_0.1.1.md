# Katip 0.1.1

En düşük macOS sürümünü netleştiren bakım sürümü. Uygulama özellikleri 0.1.0 ile aynıdır ([0.1.0 sürüm notları](SURUM_0.1.0.md)).

## Değişiklikler

- **macOS:** en düşük sürüm **macOS 13.3 (Ventura)** olarak belirlendi ve pakete işlendi. 0.1.0 paketi macOS 10.15'te (Catalina) açılışta çöküyordu; bu sürümler desteklenmez.
- **Belgeler ve site:** sistem gereksinimleri eklendi, indirme tabloları bütün platform paketlerini gösterecek biçimde güncellendi.

## Kurulum

| Platform | x64 (amd64) | arm64 |
|----------|-------------|-------|
| Windows 10/11 | `Katip_0.1.1_x64-setup.exe` | `Katip_0.1.1_arm64-setup.exe` |
| Linux | `Katip_0.1.1_amd64.deb`, `Katip-0.1.1-1.x86_64.rpm`, `Katip_0.1.1_amd64.AppImage` | `Katip_0.1.1_arm64.deb`, `Katip-0.1.1-1.aarch64.rpm`, `Katip_0.1.1_aarch64.AppImage` |
| macOS 13.3+ | `Katip_0.1.1_x64.dmg` (Intel) | `Katip_0.1.1_aarch64.dmg` (Apple Silicon) |

- **Windows:** kurulum dosyaları imzalı değildir; SmartScreen uyarı gösterebilir.
- **macOS:** en az macOS 13.3 (Ventura) gerekir; daha eski sürümler desteklenmez. Paketler Apple geliştirici sertifikasıyla imzalanmamıştır (yalnızca geçici imza). İlk açılışta Gatekeeper engellerse uygulamaya sağ tıklayıp **Aç** deyin.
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
