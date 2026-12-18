---
title: Sürüm notları
description: Katip sürümlerinde neler değişti; 0.1.0'dan bugüne yenilikler.
---

# Sürüm notları

Kurulum dosyaları ve her sürümün tam notları [GitHub sürümler sayfasındadır]({{ site.repo }}/releases).

## 0.4.0

18 Aralık 2026

- **İçe aktarma:** Word (.docx), PDF ve düz metin dosyaları Dosya menüsünden ya da pencereye sürüklenerek açılır. Ayrıntı: [Metin ve proje araçları](kullanim.md#metin-ve-proje-araçları).
- **Anlamsal arama:** metni kelimeye göre değil anlama göre arar; isteğe bağlı Bilge-embedding-1B modeliyle. Nasıl kullanılır: [Anlamsal arama](kullanim.md#anlamsal-arama).
- **Cümleye göre eş anlamlı:** öneriler imlecin bulunduğu cümleye uygunluğuna göre sıralanır; isteğe bağlı BERTurk modeliyle. Nasıl kullanılır: [Cümleye göre eş anlamlı](kullanim.md#cümleye-göre-eş-anlamlı).
- **Otomatik güncelleme:** açılışta yeni sürüm denetlenir, onayınızla kurulur. 0.3.0 ve öncesinden bu sürüme elle geçmek gerekir.
- **Örnek metin:** Ömer Seyfettin'in *Pembe İncili Kaftan* hikâyesinden bir bölüm.

[Tam notlar]({{ site.repo }}/releases/tag/v0.4.0)

## 0.3.0

17 Aralık 2026

- **Dil bilgisi denetimi:** LLM gerektirmeyen, isteğe bağlı denetim. Ayrı ve bitişik yazım, *de*, *ki*, *mi* ve birleşik kelime hatalarını cümle içinde bulur. Nasıl kullanılır: [Dil bilgisi denetimi](kullanim.md#dil-bilgisi-denetimi).
- **Sözlük:** 53 yeni sözcük, 39 bitişik yazım yanlışı, 176 eş anlam ve 149 zıt anlam çifti.

[Tam notlar]({{ site.repo }}/releases/tag/v0.3.0)

## 0.2.0

8 Aralık 2026

- **Metin çözümlemesi:** istatistikler, okunabilirlik, yakın tekrarlar, az bilinen kelimeler, üslup göstergeleri, köken dağılımı ve bölüm karşılaştırması. Ayrıntı: [Metin çözümlemesi](kullanim.md#metin-çözümlemesi).

[Tam notlar]({{ site.repo }}/releases/tag/v0.2.0)

## 0.1.1

8 Aralık 2026

- **macOS:** en düşük sürüm macOS 13.3 (Ventura) olarak belirlendi. 0.1.0 paketi macOS 10.15'te açılışta çöküyordu.

[Tam notlar]({{ site.repo }}/releases/tag/v0.1.1)

## 0.1.0

2 Aralık 2026

- İlk sürüm: dil paneli, kök ve ek çözümleme, çekim tabloları, deyim ve atasözü araması, yazım denetimi, yerel yapay zekâ düzeltme ve `.kitap` paketleri. Windows, macOS ve Linux için x64 ve arm64 paketleri.

[Tam notlar]({{ site.repo }}/releases/tag/v0.1.0)
