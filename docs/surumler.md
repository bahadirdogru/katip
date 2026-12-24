---
title: Sürüm notları
description: Katip sürümlerinde neler değişti; 0.1.0'dan bugüne yenilikler.
---

# Sürüm notları

Kurulum dosyaları ve her sürümün tam notları [GitHub sürümler sayfasındadır]({{ site.repo }}/releases).

## 0.7.0

24 Aralık 2026

- **İçe aktarma:** Katip'in dışa aktardığı her biçim geri alınır. InDesign/InCopy (.icml) dosyaları açılır; Word'den dipnotlar, alıntılar, hizalama, üst ve alt simge, yabancı söz işaretleri ve altı düzey başlık gelir. Ayrıntı: [Metin ve proje araçları](kullanim.md#metin-ve-proje-araçları).
- **Model kataloğu ölçülerek yenilendi:** Trendyol-LLM-8B-T1 ve Gemma 4 12B eklendi; Turkcell-LLM-7b, OpenR1-Qwen-7B-Turkish, Qwen2.5-3B ve BitNet metni bozdukları ya da çalışmadıkları için çıkarıldı. Ayrıntı: [Hangi model](kullanim.md#hangi-model).
- Yapay zekâ sunucusu düşünme kipi kapalı başlar; düşünen modeller artık boş yanıt vermez.
- Word'e aktarmada 3–6. düzey başlıklar kendi başlık stiliyle yazılır.

[Tam notlar]({{ site.repo }}/releases/tag/v0.7.0)

## 0.6.1

23 Aralık 2026

- Arama çubuğu açılırken arka planda oluşan hata döngüsü giderildi.
- Yabancı dil menüsü dil seçilince kapanır.
- Yeni dipnot eklenince imleç dipnot kutusuna güvenilir biçimde geçer.
- Her sürüm artık örnek metinlerle ve gerçek uygulamayla yapılan otomatik denetimden geçmeden paketlenmez.

[Tam notlar]({{ site.repo }}/releases/tag/v0.6.1)

## 0.6.0

21 Aralık 2026

- **Editör okuması:** bir editörün beş aşaması tek sekmede; devrik cümleler, kip tutarsızlığı, yarım kalan yerler, kişi özelliklerinde çelişki, hedef okura yabancı kelimeler, bölümler arası üslup farkı. Ayrıntı: [Editör okuması](kullanim.md#editör-okuması).
- **Noktalama kuralları:** yanlış yerdeki noktalı virgül, `..` ve bozuk üç nokta gibi hatalar modelsiz bulunur. Ayrıntı: [Noktalama kuralları](kullanim.md#noktalama-kuralları).
- **Bul ve değiştir:** düz metin, düzenli ifade ve kelimenin bütün çekimleriyle arama. Ayrıntı: [Metin ve proje araçları](kullanim.md#metin-ve-proje-araçları).
- **Dipnot** ve **yabancı dildeki söz** işareti.
- **InDesign'a aktarma:** adlı stiller ve gerçek dipnotlarla .icml; Word'e dipnotlar da aktarılır.
- **Yazım önerileri** BERTurk kuruluysa cümleye göre sıralanır.
- `.kitap` dosyalarında içerik artık `content.html` adıyla durur; eski dosyalar açılır.

[Tam notlar]({{ site.repo }}/releases/tag/v0.6.0)

## 0.5.0

21 Aralık 2026

- **Metin tanıma (OCR):** taranmış PDF'ler ve görüntüler düzenlenebilir metne çevrilir. Nasıl kullanılır: [Metin tanıma](kullanim.md#metin-tanıma-ocr).
- **Kişiler ve yerler:** ad dizini, benzer yazılmış adlar ve konuşmacılar. Ayrıntı: [Kişiler ve yerler](kullanim.md#kişiler-ve-yerler).
- **Noktalama önerisi:** eksik virgül, nokta ve soru işareti. Nasıl kullanılır: [Noktalama önerisi](kullanim.md#noktalama-önerisi).
- **Duygu akışı:** metin boyunca olumlu ve olumsuz ton. Ayrıntı: [Duygu akışı](kullanim.md#duygu-akışı).
- **Anlam benzerliği:** benzeyen paragraflar, tekrarlanan sahneler, bölüm benzerliği. Ayrıntı: [Anlam benzerliği](kullanim.md#anlam-benzerliği).
- **Dışa aktarma:** Word (.docx) ve düz metin; isteğe bağlı heceleme. Ayrıntı: [Metin ve proje araçları](kullanim.md#metin-ve-proje-araçları).
- **Yazım tutarlılığı** ve yeni üslup uyarıları.
- **İlk açılış:** LLM gerektirmeyen modeller tek pencereden indirilir.

[Tam notlar]({{ site.repo }}/releases/tag/v0.5.0)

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
