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

## Kurulum (Windows 10/11, x64)

- `Katip_0.1.0_x64-setup.exe` — kurulum sihirbazı (önerilen)
- `Katip_0.1.0_x64_tr-TR.msi` — MSI paketi

Kurulum dosyaları imzalı değildir; Windows SmartScreen uyarı gösterebilir. Dil paneli ve yazım denetimi ek kurulum gerektirmez. AI düzeltme için uygulama içindeki sihirbaz `llama-server` ve bir GGUF modeli (1–4,5 GB) indirir.

## Bilinen sınırlamalar

- AI düzeltme akışı bu sürümde gerçek bir modelle uçtan uca denenmedi (otomatik testler sahte sunucu kullanır).
- Yalnızca Windows paketi vardır; macOS ve Linux derlenmiş ama çalıştırılmamıştır.
- Kurulum dosyaları üretildi, ancak temiz bir makinede kurulum denemesi yapılmadı.
- Eş/zıt anlam verisinde alakasız sonuçlar bulunabilir; deyim/atasözü ayrımı bazı kayıtlarda sezgiseldir.
- Biçimbilim: birleşik adların iyelikli çekimi ve kısa çizgili/şapkalı kelimelerin üretimi hatalı olabilir.
- Sözlük verisinin bir bölümünün lisans incelemesi sürmektedir ([kaynaklar.md](kaynaklar.md), 10. bölüm).

## Lisans

Kod AGPL-3.0. Gömülü veriler kendi kaynak lisanslarını korur.
