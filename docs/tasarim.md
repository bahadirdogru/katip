---
title: "Tasarım rehberi"
description: "Katip arayüzünün felsefesi, tema belirteçleri, bileşen kalıpları, etkileşim ve klavye kısayolları."
---
# Katip — Tasarım ve Stil Rehberi

> Bu dosya **Tasarım rehberi** — arayüz felsefesi, tema belirteçleri, bileşen kullanımı ve etkileşim kalıpları. Teknik mimari: [Mimari](mimari.md). Kurulum: [README](https://github.com/bahadirdogru/katip/blob/main/README.md). AI özeti: [LLM.md](https://github.com/bahadirdogru/katip/blob/main/LLM.md).

## 1. Tasarım felsefesi

Katip **melez arayüz** hedefler: Word'ün işlevselliği (her zaman erişilebilir araç çubuğu, biçimlendirme, değişiklik izleme) ile Notion'un sadeliği (temiz tipografi, ince çizgiler, düşük görsel gürültü).

| İlke | Uygulama |
|------|----------|
| Okuma odaklı editör | `max-w-3xl`, satır yüksekliği 1,8, geniş yan boşluk (`px-20`) |
| Sade görünüm | Nötr palet; renk yalnızca anlam taşıdığında (durum, fark, hata) |
| İşlev her zaman erişilebilir | Araç çubuğu sabit; yardımcı işler sağ panelde |
| Öğretici arayüz | Araç çubuğu ipuçları klavye kısayolunu gösterir |
| Yumuşak fark renkleri | Eklenen/silinen metin pastel zeminle, yüksek kontrastsız |
| Sakin durumlar | Yükleme ve hata durumları panel içinde, dikkat dağıtmadan gösterilir |

## 2. Bileşen sistemi

Arayüz **shadcn-svelte** (stil: *vega*, Tailwind 4) üzerine kuruludur. Bileşenler `src/lib/components/ui/` altındadır ve projeye kopyalanmış kaynak koddur.

- Yeni bileşen: `npx shadcn-svelte@latest add <ad>`
- Kullanılanlar: button, dialog, tabs, tooltip, dropdown-menu, select, input, textarea, switch, slider, progress, scroll-area, separator, badge, card, alert, popover, toggle, sonner (bildirim)
- İkonlar: `@lucide/svelte`. Emoji ya da satır içi SVG kullanılmaz.
- Elle yazılmış modal, açılır menü ya da bildirim eklenmez; karşılığı olan shadcn bileşeni kullanılır.

## 3. Renk sistemi

Bütün renkler `src/app.css` içinde CSS değişkeni olarak tanımlıdır (açık tema `:root`, koyu tema `.dark`) ve Tailwind sınıflarıyla kullanılır.

**shadcn belirteçleri (nötr palet):** `background`, `foreground`, `card`, `popover`, `primary`, `secondary`, `muted`, `accent`, `destructive`, `border`, `input`, `ring`. Örnek sınıflar: `bg-background`, `text-muted-foreground`, `border-border`, `bg-primary text-primary-foreground`.

**Katip'e özgü anlam belirteçleri:**

| Belirteç | Kullanım |
|----------|----------|
| `--success` | AI hazır, onaylanan öneri, başarı |
| `--warning` | AI yükleniyor, tarz kuralı uyarısı, bellek/port uyarıları |
| `--info` | Bekleyen öneri vurgusu |
| `--diff-insert`, `--diff-insert-bg` | Eklenen metin |
| `--diff-delete`, `--diff-delete-bg` | Silinen metin |
| `--spell-error` | Yazım hatası dalgalı çizgisi |
| `--comment-mark` | Yorumlanmış metin zemini |

Kurallar:

- Bileşenlerde sabit renk kodu (`#fff`, `oklch(...)`) yazılmaz; belirteç kullanılır.
- Yeni anlam rengi gerekiyorsa `:root` ve `.dark` bloklarına birlikte eklenir.
- Birincil renk nötrdür (mavi değil); vurgu gerektiğinde anlam belirteçleri kullanılır.

## 4. Koyu tema

`mode-watcher` kitaplığı `<html>` öğesine `.dark` sınıfını ekler; tercih `katip-theme` anahtarıyla saklanır. Başlıktaki ay/güneş düğmesi değiştirir. Her yeni bileşen iki temada da denenir.

## 5. Tipografi

- Arayüz yazı tipi: **Inter Variable** (`--font-sans`).
- Editör metni: boyut ve yazı tipi kullanıcı ayarıdır (`settingsStore`; araç çubuğundaki A−/A+ ve Ayarlar → Görünüm); satır yüksekliği 1,8.
- Başlıklar: h1 1,875rem/700, h2 1,5rem/600, h3 1,25rem/600.
- Arayüz metinleri küçük tutulur: panel içeriği `text-sm`/`text-xs`, alt bilgi ve yardımcı notlar daha küçük.

## 6. Yerleşim

```
┌────────────────────────────────────────────────────────────┐
│ Başlık: logo · Dosya menüsü · belge adı · AI durumu ·      │
│         panel sekmeleri · tema · ayarlar                   │
├────────────────────────────────────────────────────────────┤
│ Araç çubuğu: boyut · biçim · hizalama · başlık · liste ·   │
│              yorum · mod · AI İyileştir · Seçimi İyileştir │
│              · Tümünü Tara  (dar ekranda alt satıra geçer) │
├──────────────────────────────────┬─────────────────────────┤
│ Editör: max-w-3xl, px-20 py-8    │ Sağ panel: 18rem        │
│ (kaydırılan tek alan)            │ (Dil sekmesinde 24rem)  │
├──────────────────────────────────┴─────────────────────────┤
│ Alt bilgi: kelime · karakter · RAM                         │
└────────────────────────────────────────────────────────────┘
```

Sağ panel sekmeleri: **Düzeltmeler**, **Yorumlar**, **Özet**, **Dil**. Açık sekmeye yeniden tıklamak paneli kapatır. Sayfa yatay kaymaz; taşan içerik kendi panelinde kayar.

## 7. Bileşen kalıpları

**Düzeltme kartı:** özet, kelime bazlı fark, mod ve tür rozeti. Kartın tümünü ya da tek tek değişiklik bloklarını onaylama/reddetme. Sol kenar çizgisi durumu gösterir (bekleyen `info`, onaylanan `success`, reddedilen `muted`, tutarlılık uyarısı `destructive`, tarz kuralı `warning`).

**Editör içi fark:** silinen metin `.diff-delete` (üstü çizili, pastel zemin), eklenen metin `.diff-insert-widget` (altı çizili, pastel zemin). Kartta ve editörde aynı sınıflar kullanılır.

**Dil bilgisi denetimi:** Düzeltmeler panelinin başındadır. Model kurulu değilse Ayarlar'a götüren kısa bir not, kuruluysa denetleme düğmesi ve "-de/-da" anahtarı görünür; denetim sürerken yerini ilerleme çubuğu ve **Durdur** alır. Bulgular aynı düzeltme kartlarını kullanır.

**Akış önizlemesi:** AI yanıtı gelirken editörün üzerinde küçük bir kart canlı metni ve **İptal** düğmesini gösterir.

**Yazım denetimi:** `.spell-error` dalgalı alt çizgi; sağ tık menüsünde öneriler, "sık yapılan yanlış" düzeltmesi ve "Sözlükte ara".

**Dil paneli:** alt sekmeler Kelime / Deyimler / Metin / Kaynaklar. Bölümler daraltılabilir ve boşken gizlenir. Eş/zıt anlamlılar tıklanabilir çiplerdir; üzerine gelince "değiştir" görünür. Uzun listeler ilk öğelerle sınırlanır ve "tümünü göster" ile açılır. Sorgu sürerken önceki içerik yerinde kalır.

**Ayarlar:** tek pencere, beş sekme (Model Merkezi, Motor & Sunucu, Donanım, Görünüm, Gelişmiş). Hata türüne göre renkli uyarı kutuları (`warning` / `destructive`). Durum iletisi alt çubukta.

**Kurulum sihirbazı:** tam ekran, ortalanmış, adım göstergeli; her zaman atlanabilir.

**Bildirimler:** `svelte-sonner`; kısa, tek cümle, Türkçe.

## 8. Etkileşim

- Geçişler 150 ms ve altı; abartılı hareket yok.
- Devre dışı düğmeler soluk görünür; AI düğmeleri sunucu hazır değilken devre dışıdır.
- Yıkıcı ya da geri alınamaz işler onay ister (model silme, kaydedilmemiş belgeyle dosya açma ya da pencereyi kapatma).
- Metni değiştiren her işlem (öneri onayı, eş anlamlıyla değiştirme, ASCII → Türkçe) tek adımda geri alınabilir.

## 9. Klavye kısayolları

| Kısayol | İşlev |
|---------|-------|
| `Ctrl+Shift+I` | AI İyileştir (paragraf) |
| `Ctrl+Enter` / `Esc` | Etkin öneriyi onayla / reddet |
| `Ctrl+Shift+]` / `Ctrl+Shift+[` | Sonraki / önceki öneri |
| `F7` | Dil panelini imleçteki kelimeyle aç |
| `Ctrl+O` / `Ctrl+S` / `Ctrl+Shift+S` | Aç / Kaydet / Farklı kaydet |
| `Ctrl+Alt+C` | Yorum ekle |
| `Ctrl+Shift+X` | Üstü çizili |

Onay ve red kısayolları, bir pencere, menü ya da form alanı odaktayken çalışmaz.

## 10. Yeni özellik için denetim listesi

1. Renkler belirteçten; sabit renk kodu yok.
2. Açık ve koyu temada denendi.
3. Karşılığı olan shadcn bileşeni kullanıldı; ikonlar lucide.
4. Arayüz metinleri Türkçe.
5. Klavyeyle erişilebilir; odak görünür.
6. Sayfa yatay kaymıyor; uzun listeler sınırlı.
7. Metni değiştiren işlem tek adımda geri alınabiliyor.
8. Masaüstü dışı (tarayıcı) çalışmada hata yerine sakin bir bilgi durumu gösteriliyor.
