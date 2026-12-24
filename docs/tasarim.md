---
title: "Tasarım rehberi"
description: "Katip arayüzünün felsefesi, tema belirteçleri, bileşen kalıpları, etkileşim ve klavye kısayolları."
---
# Katip — Tasarım ve Stil Rehberi

> Bu sayfa arayüzün felsefesini, tema belirteçlerini, bileşen kullanımını ve etkileşim kalıplarını anlatır. Teknik mimari: [Mimari](mimari.md). Kurulum: [Kurulum ve indirme](baslarken.md). AI asistan özeti: [LLM.md](https://github.com/bahadirdogru/katip/blob/main/LLM.md).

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
- Kullanılanlar: button, dialog, tabs, tooltip, dropdown-menu, select, input, label, textarea, switch, slider, progress, scroll-area, separator, badge, card, alert, popover, toggle, toggle-group, sonner (bildirim)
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

`mode-watcher` kitaplığı `<html>` öğesine `.dark` sınıfını ekler; tercih `katip-theme` anahtarıyla saklanır. Varsayılan açık temadır; sistem teması izlenmez. Başlıktaki ay/güneş düğmesi değiştirir (ipucu açık temada **Gece modu**, koyu temada **Gündüz modu**). Her yeni bileşen iki temada da denenir.

## 5. Tipografi

- Arayüz yazı tipi: **Inter Variable** (`--font-sans`).
- Editör metni: boyut ve yazı tipi kullanıcı ayarıdır (`settingsStore`; araç çubuğundaki **Metni Küçült** / **Metni Büyüt** düğmeleri ve Ayarlar › Görünüm); satır yüksekliği 1,8. Boyut 10–48 px arasındadır, varsayılan 16 px. Yazı tipi seçenekleri: Sistem (Sans), Inter, Serif (Georgia), Times New Roman, Eş aralıklı (Mono). İkisi de `.kitap` paketine yazılır ve paket açılınca uygulanır.
- Başlıklar: h1 1,875rem/700, h2 1,5rem/600, h3 1,25rem/600.
- Arayüz metinleri küçük tutulur: panel içeriği `text-sm`/`text-xs`, alt bilgi ve yardımcı notlar daha küçük.

## 6. Yerleşim

```
┌────────────────────────────────────────────────────────────┐
│ Başlık: logo · Dosya menüsü · belge adı · AI durumu ·      │
│         panel sekmeleri · tema · ayarlar                   │
├────────────────────────────────────────────────────────────┤
│ Araç çubuğu: boyut · biçim · hizalama · başlık · liste ·   │
│              yorum · dipnot · yabancı söz · AI modu ·      │
│              AI İyileştir · Seçimi İyileştir · Tümünü Tara │
│              (dar ekranda alt satıra geçer)                │
├──────────────────────────────────┬─────────────────────────┤
│ Bul ve değiştir çubuğu (açıkken) │                         │
│ Editör: max-w-3xl, px-20 py-8    │ Sağ panel: 18rem        │
│ (kaydırılan tek alan)            │ (Dil sekmesinde 24rem)  │
│ Dipnot listesi (metnin altında)  │                         │
├──────────────────────────────────┴─────────────────────────┤
│ Alt bilgi: kelime · karakter · RAM · AI aktif ·  sürüm     │
└────────────────────────────────────────────────────────────┘
```

**Başlık.** Dosya menüsünün ögeleri sırayla: **Aç...**, **İçe aktar (Word, InDesign, PDF, metin, görüntü)...**, **Örnek metin**, **Kaydet**, **Farklı kaydet...**, **Dışa aktar (Word, InDesign, metin)...** ve **Dışa aktarırken hecele** onay ögesi. Belge adının yanındaki `warning` renkli nokta kaydedilmemiş değişiklik olduğunu gösterir. AI durumu düğmesi **AI Hazır**, **Yükleniyor** ya da **AI Kapalı** yazar ve Ayarlar'ı açar.

**Sağ panel.** Sekmeler: **Düzeltmeler**, **Yorumlar**, **Özet**, **Dil**. Düzeltmeler ve Yorumlar sekmeleri açık öge sayısını parantez içinde gösterir. Açık sekmeye yeniden tıklamak paneli kapatır. Sayfa yatay kaymaz; taşan içerik kendi panelinde kayar.

**Alt bilgi.** Solda kelime ve karakter sayısı, "RAM %.. (.. boş)" ve sunucu çalışırken "AI aktif"; sağda "Katip v…" sürüm yazısı.

## 7. Bileşen kalıpları

**Düzeltme kartı:** özet, tür rozeti (Yazım, Anlatım, Stil, Tutarlılık), kaynak etiketi ("Dil bilgisi" ya da "AI önerisi") ve kelime bazlı fark. Kartın tümünü ya da tek tek değişiklik satırlarını onaylama/reddetme. Sol kenar çizgisi durumu gösterir (bekleyen `info`, onaylanan `success`, reddedilen `border`, tutarlılık uyarısı `destructive`, tarz kuralı `warning`); reddedilen kart soluklaşır. Panelin üstünde **Tümünü Onayla**, **Tümünü Reddet**, **Önceki öneri** / **Sonraki öneri** ve **Tamamlananları Temizle** bulunur.

**Editör içi fark:** silinen metin `.diff-delete` (üstü çizili, pastel zemin), eklenen metin `.diff-insert-widget` (altı çizili, pastel zemin). Kartta ve editörde aynı sınıflar kullanılır.

**Dil bilgisi ve noktalama denetimi:** Düzeltmeler panelinin başındadır. **Noktalamayı denetle** düğmesi ve "TDK'ye göre gereksiz virgülleri de ara" anahtarı her zaman görünür (kurallar model istemez). Dil bilgisi modeli kuruluysa **Dil bilgisini denetle** düğmesi ve "ayrı yazılmış “-de/-da” ekini de ara" anahtarı da görünür. Eksik model için Ayarlar'a götüren kısa bir not çıkar. Denetim sürerken düğmelerin yerini ilerleme çubuğu, yüzde ve **Durdur** alır. Bulgular aynı düzeltme kartlarını kullanır.

**Akış önizlemesi:** AI yanıtı gelirken editör alanının altında, ortada küçük bir kart canlı metni ("AI yazıyor..."; metin gelmeden önce "Analiz ediliyor...") ve **İptal** düğmesini gösterir.

**Yazım denetimi:** `.spell-error` dalgalı alt çizgi. Sağ tık menüsünde öneriler ("sık yapılan yanlış" ve bağlam modeli kuruluysa "cümleye en uygun" notlarıyla), **Sözlükte ara**, **Sözlüğe ekle**, **AI ile düzelt** ve **Yoksay** bulunur; doğru yazılmış kelimede yalnızca **Sözlükte ara** çıkar.

**Bul ve değiştir:** editörün üstünde açılan tek satırlık çubuk; değiştirme satırı istenince açılır. Arama türü (Metin, Çekimleriyle, Düzenli ifade), büyük/küçük harf, tam kelime ve seçimde arama seçenekleri aynı çubuktadır. Düğme ipuçları kısayolu gösterir.

**Dipnotlar:** metinde numara, metnin altında ince bir çizgiyle ayrılmış liste; her satırda "Dipnot metni" kutusu ve **Dipnotu sil** düğmesi.

**Dil paneli:** alt sekmeler Kelime / Deyimler / Metin / Editör / Kaynaklar. Bölümler daraltılabilir ve boşken gizlenir. Eş/zıt anlamlılar tıklanabilir çiplerdir; üzerine gelince "değiştir" görünür. Uzun listeler ilk öğelerle sınırlanır ve "tümünü göster" ya da "daha fazla" ile açılır. Sorgu sürerken önceki içerik yerinde kalır.

**Ayarlar:** tek pencere, beş sekme (Model Merkezi, Motor & Sunucu, Donanım, Görünüm, Gelişmiş). Hata türüne göre renkli uyarı kutuları (`warning` / `destructive`). Durum iletisi alt çubukta, **Kapat** ve **Kaydet** düğmelerinin yanındadır. Görünüm ayarları anında uygulanır; ötekiler **Kaydet** ile yazılır. Model kartlarındaki uygunluk rozetleri: **Sığar**, **Yavaş olabilir**, **Sığmaz**.

**İlk açılış indirmesi:** eski tam ekran kurulum sihirbazı kaldırıldı. Yerinde, ilk açılışta bir kez çıkan **Akıllı özellikleri indir** penceresi vardır: kurulu olmayan ögeler boyutlarıyla ve seçili gelir; düğmeler **Seçilenleri indir (boyut)** ve **Şimdi değil**. İndirme sürerken sol altta küçük bir kart ("Modeller indiriliyor · n/toplam", öge adı, yüzde, ilerleme çubuğu) durur; **Gizle** ile kapatılır, **Bundan sonrakileri indirme** ile sıra durdurulur. Editör bu sırada kullanılabilir.

**Metin tanıma penceresi:** taranmış PDF ya da görüntü okunurken açılan küçük pencere; "Metin tanınıyor · sayfa n/toplam", ilerleme çubuğu ve **Durdur**. İş bitene ya da durdurulana kadar dışına tıklanarak kapatılamaz.

**Bildirimler:** `svelte-sonner`; kısa, tek cümle, Türkçe. Ekranın altında, ortada çıkar.

## 8. Etkileşim

- Geçişler 150 ms ve altı; abartılı hareket yok.
- Devre dışı düğmeler soluk görünür; AI düğmeleri sunucu hazır değilken devre dışıdır.
- Yıkıcı ya da geri alınamaz işler onay ister: model silme; kaydedilmemiş belgeyle dosya açma, örnek metin açma, içe aktarma, pencereyi kapatma ve güncelleme kurma. Onay düğmesi işin adını taşır (**Aç**, **Çık**, **Güncelle**), vazgeçme düğmesi **Vazgeç**'tir.
- Otomatik kayıt yoktur; kaydedilmemiş değişiklik başlıktaki noktayla gösterilir.
- Pencereye bırakılan Word, InDesign, PDF, metin ya da görüntü dosyası içe aktarılır.
- Metni değiştiren her işlem (öneri onayı, eş anlamlıyla değiştirme, ASCII → Türkçe) tek adımda geri alınabilir.

## 9. Klavye kısayolları

| Kısayol | İşlev |
|---------|-------|
| `Ctrl+Shift+I` | AI İyileştir (paragraf) |
| `Ctrl+Enter` / `Esc` | Etkin öneriyi onayla / reddet |
| `Ctrl+Shift+]` / `Ctrl+Shift+[` | Sonraki / önceki öneri |
| `F7` | Dil panelini imleçteki kelimeyle aç |
| `Ctrl+O` / `Ctrl+S` / `Ctrl+Shift+S` | Aç / Kaydet / Farklı kaydet |
| `Ctrl+F` / `Ctrl+H` | Bul / Bul ve değiştir |
| `Ctrl+Alt+C` | Yorum Ekle |
| `Ctrl+Alt+F` | Dipnot Ekle |
| `Ctrl+B` / `Ctrl+I` / `Ctrl+U` | Kalın / İtalik / Altı Çizili |
| `Ctrl+Shift+X` | Üstü Çizili |
| `Ctrl+Shift+H` | Vurgulu |
| `Ctrl+Shift+L` / `Ctrl+Shift+E` / `Ctrl+Shift+R` | Sola Hizala / Ortala / Sağa Hizala |
| `Ctrl+Alt+1` / `Ctrl+Alt+2` | Başlık 1 / Başlık 2 |
| `Ctrl+Shift+8` | Madde Listesi |

Arama çubuğunda: `Enter` sonraki, `Shift+Enter` önceki eşleşme, `Esc` kapatır; değiştirme kutusunda `Enter` geçerli eşleşmeyi, `Ctrl+Enter` hepsini değiştirir. Yorum yanıtında `Ctrl+Enter` yanıtı gönderir.

Onay ve red kısayolları, bir pencere, menü ya da form alanı odaktayken çalışmaz. `F7` Ayarlar ya da bir menü açıkken, `Ctrl+F` ve `Ctrl+H` Ayarlar açıkken çalışmaz. Üstü çizili `Ctrl+Shift+X`'tedir, çünkü `Ctrl+Shift+S` **Farklı kaydet**'tir.

Araç çubuğu ipuçları Markdown yazım kısayollarını da gösterir: `**metin**` kalın, `*metin*` italik, `~~metin~~` üstü çizili, `==metin==` vurgulu; satır başında `# ` Başlık 1, `## ` Başlık 2, `- ` madde listesi.

## 10. Yeni özellik için denetim listesi

1. Renkler belirteçten; sabit renk kodu yok.
2. Açık ve koyu temada denendi.
3. Karşılığı olan shadcn bileşeni kullanıldı; ikonlar lucide.
4. Arayüz metinleri Türkçe.
5. Klavyeyle erişilebilir; odak görünür.
6. Sayfa yatay kaymıyor; uzun listeler sınırlı.
7. Metni değiştiren işlem tek adımda geri alınabiliyor.
8. Masaüstü dışı (tarayıcı) çalışmada hata yerine sakin bir bilgi durumu gösteriliyor.
