---
title: Kullanım
description: Katip'in dil paneli, yazım denetimi, yerel yapay zekâ düzeltme, .kitap paketleri ve klavye kısayolları.
---

# Kullanım

## Dil araçları: 1. nesil, LLM'siz

Sözlükler ve NLP ile çalışan bu araçlar kurulum gerektirmez; internet ve model olmadan her zaman hazırdır.

- **Dil paneli (`F7`):** İmlecin üzerindeki kelime için tanımlar, eş ve zıt anlamlılar (tek tıkla metinde değiştirme), kök ve ekler, çekim tabloları, kelimeyi içeren deyim ve atasözleri, yazım kılavuzu notu.
- **Deyim ve atasözü araması:** Tam metin arama. Türkçe karakter yazmadan da bulur.
- **Metin araçları:** Metin istatistikleri (kelime, harf, farklı kavram, deyim ve atasözü sayısı), okunabilirlik, eş anlamlı önerili yakın tekrarlar, az bilinen kelimeler, üslup göstergeleri, bölüm karşılaştırması, tekrarlanan kökler, ASCII → Türkçe karakter düzeltme.
- **Yazım denetimi:** Hunspell (WASM), sağ tık önerileri, sık yapılan yanlışlar listesi.

## Yapay zekâ düzeltme: 2. nesil, yerel LLM

İsteğe bağlıdır; sözlük ve NLP araçlarının üstüne eklenir. Cihazda çalışan `llama-server` ve bir GGUF modeliyle paragraf ya da seçim bazında çalışır. Dört kip vardır: **Düzelt**, **Kısalt**, **Akıcılaştır**, **Resmileştir**. Sonuç akış olarak önizlenir ve iptal edilebilir.

Değişiklikler kelime bazlı fark olarak gösterilir. Her öneriyi onaylar ya da reddedersiniz. **Toplu tarama** ve **düzeltme paneli** aynı akışı değişiklik bloğu bazında sunar.

## Metin ve proje araçları

- **Hikâye özeti** ve tutarlılık taraması.
- **`.tarz` dosyaları:** Yayınevi kural profilleri.
- **`.kitap` paketleri:** Metin, yorumlar, özet ve geçmiş tek dosyada açılır ve kaydedilir.
- **Yorumlar**, gece ve gündüz modu, kurulum sihirbazı ve model kataloğu.

## Klavye kısayolları

| Kısayol | İşlev |
|---------|-------|
| `Ctrl+Shift+I` | Yapay zekâ ile iyileştir (paragraf) |
| `Ctrl+Enter` / `Esc` | Etkin öneriyi onayla / reddet |
| `Ctrl+Shift+]` / `Ctrl+Shift+[` | Sonraki / önceki öneri |
| `F7` | Dil panelini imleçteki kelimeyle aç |
| `Ctrl+O` / `Ctrl+S` / `Ctrl+Shift+S` | Aç / Kaydet / Farklı kaydet |
| `Ctrl+Alt+C` | Yorum ekle |
| `Ctrl+Shift+X` | Üstü çizili |

Onay ve red kısayolları, bir pencere, menü ya da form alanı odaktayken çalışmaz.

## Bilinen sınırlamalar

- macOS 13.3 (Ventura) öncesi desteklenmez; ayrıntı [Kurulum](baslarken.md#sistem-gereksinimleri) sayfasında.
- Gerçek `llama-server` ve modelle uçtan uca çalışma bu sürümde denenmedi; testler sahte sunucu kullanır.
- Uygulama yalnızca Windows x64'te çalıştırılıp denenmiştir; Windows arm64, macOS ve Linux paketleri derlenmiş, henüz doğrulanmamıştır.
- Onayda zengin biçimlendirme düz metne döner; `.kitap` geçmişi yapısal değil, metin olarak saklanır.
- Biçimbilimde cümle bağlamına göre belirsizlik giderme yoktur. Birleşik adların iyelikli çekimi ile kısa çizgili ve şapkalı kelimelerin üretimi hatalı olabilir.
- Sözlük verisinde eş ve zıt anlam gürültüsü ve sezgisel deyim ile atasözü ayrımı vardır; ayrıntı [Veri kaynakları](kaynaklar.md) sayfasında.
- Uygulama çökerse `llama-server` süreci açık kalabilir; olağan kapanışta sonlandırılır.
