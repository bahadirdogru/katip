# Katip 0.5.0

Taranmış sayfalardan metin tanıma, kişi ve yer dizini, noktalama önerisi, duygu akışı ve Word'e dışa aktarma.

## Yenilikler

- **Metin tanıma (OCR):** taranmış PDF'ler ve görüntüler (PNG, JPEG, TIFF, BMP, WebP) **Dosya › İçe aktar** ile ya da pencereye sürüklenerek düzenlenebilir metne çevrilir
  - Tesseract 5 uygulamanın içindedir; Türkçe model (4,3 MB) bir kez indirilir. Sayfalar bilgisayarınızda okunur
  - Bir bölümü taranmış PDF'te metni olan sayfalar olduğu gibi alınır, yalnızca ötekiler okunur
- **Kişiler ve yerler:** metindeki kişi, yer ve kurum adlarını geçtikleri yerlerle listeler; benzer yazılmış adları gösterir, adı geçen konuşmacıları replikleriyle eşler
- **Noktalama önerisi:** eksik virgül, nokta ve soru işaretlerini düzeltme kartı olarak önerir
- **Duygu akışı:** metin boyunca olumlu ve olumsuz tonu grafikle gösterir
- **Anlam benzerliği** (Bilge modeliyle): birbirine benzeyen paragraflar, tekrarlanan sahneler ve bölüm benzerliği
- **Yazım tutarlılığı** ve yeni üslup uyarıları: aynı sözün metinde farklı yazılmış biçimlerini bir arada gösterir
- **Dışa aktarma:** Word (.docx) ve düz metin (.txt); isteğe bağlı Türkçe heceleme
- **İlk açılış:** LLM gerektirmeyen modeller ve `llama-server` listelenir, seçtikleriniz arka planda iner (hepsi yaklaşık 2,9 GB). Sohbet modeli bu listede yoktur; **Ayarlar › Model Merkezi**'nden kurulur
- İlk açılışta Ömer Seyfettin'in *Pembe İncili Kaftan* hikâyesinden bir bölüm açılır

**0.4.0 kullanıyorsanız** Katip bu sürümü açılışta önerir. **0.3.0 ve öncesinde** güncelleyici yoktur; bu sürümü elle kurun. deb ve rpm kurulumunda güncelleme sistem yönetici parolası ister.

## Kurulum

| Platform | x64 (amd64) | arm64 |
|----------|-------------|-------|
| Windows 10/11 | `Katip_0.5.0_x64-setup.exe` | `Katip_0.5.0_arm64-setup.exe` |
| Linux | `Katip_0.5.0_amd64.deb`, `Katip-0.5.0-1.x86_64.rpm`, `Katip_0.5.0_amd64.AppImage` | `Katip_0.5.0_arm64.deb`, `Katip-0.5.0-1.aarch64.rpm`, `Katip_0.5.0_aarch64.AppImage` |
| macOS 13.3+ | `Katip_0.5.0_x64.dmg` (Intel) | `Katip_0.5.0_aarch64.dmg` (Apple Silicon) |

- **Windows:** kurulum dosyaları imzalı değildir; SmartScreen uyarı gösterebilir.
- **macOS:** en az macOS 13.3 (Ventura) gerekir; daha eski sürümler desteklenmez. Paketler Apple geliştirici sertifikasıyla imzalanmamıştır (yalnızca geçici imza). İlk açılışta Gatekeeper engellerse uygulamaya sağ tıklayıp **Aç** deyin.
- **Linux:** `webkit2gtk-4.1` gerekir (deb/rpm paketleri bağımlılık olarak ister).

Dil paneli ve yazım denetimi ek kurulum gerektirmez. Modeller isteğe bağlıdır; ilk açılışta ya da Ayarlar'dan indirilir.

## Bilinen sınırlamalar

- Yeni özellikler yalnızca Windows x64'te, derlenmiş uygulamada denendi; Bilge ile anlam benzerliği orada da denenmedi. Öteki paketler derlenmiş, ancak çalıştırılmamıştır.
- İlk açılıştaki indirmelerin tamamı (2,9 GB) bir arada denenmedi. Uygulama içinden yalnızca `llama-server` ve metin tanıma modeli indirildi; öteki modeller elle yerleştirilerek sınandı ya da denenmedi.
- Uygulama içinden gerçek bir güncellemenin kurulumu henüz denenmedi.
- Metin tanımanın doğruluğu yalnızca bilgisayarda üretilmiş sayfalarla ölçüldü (iki sayfanın dört hâli: karakter hatası %0,9, kelime hatası %2,6). Gerçek taramalarda hata daha yüksek olabilir. Düzeltme işaretleri (â, î, û) sık düşer; el yazısı desteklenmez. Metni gözden geçirin.
- Noktalama önerisi yalnızca emin olduğunda konuşur, eksiklerin bir bölümünü göstermez. Duygu akışı edebî metinle eğitilmemiştir; tek paragraf için yargı değil, genel eğilim olarak okuyun.
- Konuşmacı yalnızca metinde adıyla geçiyorsa bulunur.
- Dışa aktarılan .docx dosyaları LibreOffice'te denendi, Microsoft Word'de denenmedi.
- Eski `.doc` dosyaları açılamaz. Belgedeki resimler, tablo düzeni ve dipnotlar alınmaz.
- AI düzeltme akışı gerçek bir modelle uçtan uca denenmedi.
- Sözlük verisinin bir bölümünün lisans incelemesi sürmektedir ([kaynaklar.md](https://github.com/bahadirdogru/katip/blob/main/docs/kaynaklar.md), 10. bölüm).

## Lisans

Kod AGPL-3.0. Gömülü veriler kendi kaynak lisanslarını korur. Uygulamanın içindeki Tesseract Apache-2.0, Leptonica BSD türü lisanslıdır. Modeller uygulamayla dağıtılmaz, siz indirirsiniz: GECTurk ve Tesseract Türkçe modeli Apache-2.0; BERTurk, kişi ve yer, noktalama ve duygu modelleri MIT; Bilge-embedding-1B bilge-community-1.0. Bilge ile geliştirilmiştir (<https://bilge.gov.tr/license>); Katip TÜBİTAK tarafından onaylanmış ya da desteklenmiş değildir.
