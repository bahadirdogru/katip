---
title: Sürüm notları
description: Katip sürümlerinde neler değişti; 0.1.0'dan bugüne yenilikler.
---

# Sürüm notları

Son sürüm **v{{ site.version }}**. Kurulum dosyaları ve her sürümün tam notları [GitHub sürümler sayfasındadır]({{ site.repo }}/releases); son sürümün dosyaları [buradadır]({{ site.repo }}/releases/latest).

| Platform | x64 (amd64) | arm64 |
|----------|-------------|-------|
| Windows 10/11 | `Katip_{{ site.version }}_x64-setup.exe` | `Katip_{{ site.version }}_arm64-setup.exe` |
| macOS 13.3+ | `Katip_{{ site.version }}_x64.dmg` (Intel) | `Katip_{{ site.version }}_aarch64.dmg` (Apple Silicon) |
| Linux | `Katip_{{ site.version }}_amd64.deb`, `Katip-{{ site.version }}-1.x86_64.rpm`, `Katip_{{ site.version }}_amd64.AppImage` | `Katip_{{ site.version }}_arm64.deb`, `Katip-{{ site.version }}-1.aarch64.rpm`, `Katip_{{ site.version }}_aarch64.AppImage` |

Eski sürümlerin dosya adları aynı kalıptadır; yalnızca sürüm numarası değişir. Windows ve macOS paketleri imzalı değildir; kurulum ayrıntıları [Kurulum ve indirme](baslarken.md) sayfasındadır.

0.4.0 ve sonrasını kullananlara Katip yeni sürümü açılışta önerir. 0.3.0 ve öncesinde güncelleyici yoktur; yeni sürüm elle kurulur.

## 0.7.2

26 Aralık 2026

Yazım denetimini yenileyen sürüm.

- **Yazım denetimi:** karar artık Katip'in Türkçe çözümleyicisinden gelir. Düzeltme işaretli yazımlar (*hikâye*, *hâlâ*), kısaltmalar (*TDK*, *vb.*) ve birleşik kelimeler (*büyükanne*, *çevrimiçi*) işaretlenmez; *buyuk*, *konuşdu*, *hakında* gibi önceden kaçan yanlışlar ile bitişik yazılan *birgün*, *farkettim*, *şuan* işaretlenir.
- **Öneriler:** Türkçe harfsiz yazılan kelimede Türkçe harfli biçim (*cicek* → *çiçek*), bilinen yanlışta doğrusu (*farkettim* → *fark ettim*) önerilir; geçersiz öneriler listeden çıkarıldı.
- **Ölçüm:** her sürüm artık ölçülerek yayımlanır; ölçüler ve sınırlar depoda [karne]({{ site.repo }}/blob/main/testler/olcum/KARNE.md) olarak durur.

## 0.7.1

25 Aralık 2026

0.7.0'daki beş hatayı gideren düzeltme sürümü; yeni özellik yoktur.

- **Eş anlamlılar:** çekimlenen iki öneri aynı biçime düşünce liste kilitleniyordu; yinelenen öneriler ve bakılan kelimenin kendisi artık listeye girmez.
- **Yazım denetimi:** bilinen kişi ve yer adları (*Zeynep*, *Bozcaada*) ile kesme işaretinden sonraki ekler (*Foça’nın*) işaretlenmez.
- **Kısayol:** `Ctrl+Shift+I` araç çubuğunda seçili kipi kullanır; önceden her zaman **Düzelt** kipiyle çalışıyordu.
- **Tutarlılık Tara:** yalnızca ilk beş paragrafa bakıyordu; artık bütün paragraflara bakar, ilerlemeyi gösterir ve durdurulabilir.
- **Tarz Denetimi:** varsayılan profildeki "yani → d.h." kuralının yerine "ve saire → vs." geldi. Kart onaylanınca yalnızca kuralın bulduğu söz değişir; söz kelimenin ortasında aranmaz. Ayrıntı: [Tarz denetimi](kullanim.md#tarz-denetimi).
- Sitedeki sayfalar koda karşı baştan denetlendi; ekran görüntüleri güncel uygulamadan alındı.

## 0.7.0

24 Aralık 2026

- **İçe aktarma:** Katip'in dışa aktardığı her biçim (.docx, .icml, .txt) **Dosya › İçe aktar** ile ya da pencereye sürüklenerek geri alınır. Ayrıntı: [Metin ve proje araçları](kullanim.md#metin-ve-proje-araçları).
  - InDesign / InCopy (.icml) dosyaları açılır: başlıklar, kalın, italik, altı ve üstü çizili yazı, üst ve alt simge, hizalama, alıntılar, dipnotlar ve yabancı söz işaretleri gelir.
  - Word'den (.docx) dipnotlar, alıntılar, hizalama (ortalı, sağa yaslı, iki yana yaslı), üst ve alt simge, yabancı söz işaretleri ve altı düzey başlık da gelir.
  - Dışa aktarırken eklenen heceleme tireleri geri alınırken atılır; izlenen değişikliklerde silinen metin alınmaz.
- **Model kataloğu ölçülerek yenilendi:** modeller ilk kez Katip'in kendi düzeltme isteğiyle, 12 örnek paragrafta (toplam 30 hata) denendi. Katalogda iki model kaldı. Ayrıntı: [Hangi model](kullanim.md#hangi-model).
  - **Trendyol-LLM-8B-T1** (5 GB dosya, 8 GB bellek): varsayılan. 30 hatanın 18'ini düzeltti, hatasız metinlere dokunmadı; 5 örnekte anlamı etkileyen küçük değişiklik yaptı.
  - **Gemma 4 12B** (7 GB dosya, 16 GB bellek): 14 GB ve üstü bellekte önerilir. 30 hatanın 30'unu düzeltti; 12 örneğin 2'sinde metne gereksiz dokundu.
  - Turkcell-LLM-7b-v1 (eski varsayılan), Qwen2.5-3B-Instruct, OpenR1-Qwen-7B-Turkish ve BitNet b1.58-2B-4T çıkarıldı: ilk üçü metni değiştirdi ya da düzeltilmiş metin yerine başka şey yazdı, BitNet'i `llama-server` yükleyemedi. Gemma 4 E4B, Kumru-2B ve Turkish-Gemma-9b-T1 de denendi, kataloğa alınmadı.
  - Küçük model kalmadı. Kalan iki model işlemcide yavaştır: kısa bir paragraf 20–30 saniye sürer.
  - Çıkarılan modellerden birini kullanıyorsanız dosyanız silinmez ve Katip onu kullanmayı sürdürür; model yalnızca katalog listesinde görünmez. Ölçümün tamamı: [testler/model-olcumu]({{ site.repo }}/blob/main/testler/model-olcumu/README.md).
- Yapay zekâ sunucusu düşünme kipi kapalı başlar; düşünen modeller artık boş yanıt vermez.
- Word'e aktarmada 3–6. düzey başlıklar kendi başlık stiliyle yazılır.
- **Düzeltmeler:**
  - Ayarlarda seçili modelin dosyası yerindeyse kurulum tamam sayılır. Önceden yalnızca belleğe göre önerilen model aranıyordu; başka model kullananlarda sunucu açılışta başlamıyordu.
  - Sunucunun açılması için beklenen süre 1 dakikadan 3 dakikaya, bir düzeltme isteğinin süresi 2 dakikadan 10 dakikaya çıkarıldı.
  - Bellek yetmediğinde gösterilen ileti katalogda olmayan modelleri önermez.
- **Bilinen sınırlamalar:** iki model de hata yapabilir; önerileri okumadan toplu onaylamayın. Ölçümde yalnızca **Düzelt** kipi denendi. .icml okuyucusu yalnızca Katip'in kendi yazdığı dosyalarla sınandı. Listeler dışa aktarılırken önekli paragrafa çevrildiği için geri alındığında da paragraf olarak gelir; tablo ve resimler aktarılmaz.

[Tam notlar]({{ site.repo }}/releases/tag/v0.7.0)

## 0.6.1

23 Aralık 2026

- Arama çubuğu açılırken arka planda oluşan hata döngüsü giderildi.
- Yabancı dil menüsü dil seçilince kapanır.
- Yeni dipnot eklenince imleç dipnot kutusuna güvenilir biçimde geçer.
- **Sürüm denetimi:** paketler artık otomatik denetimden geçmeden derlenmez. Arka uç örnek metinlerle sınanır (noktalama, editör okuması, çekimli arama, Word ve InDesign'a aktarma, `.kitap` kaydetme ve açma); arayüz denetiminde derlenmiş uygulama açılıp kullanıcı gibi kullanılır. Yukarıdaki üç hatayı bu denetim buldu. Arayüz denetimi yalnızca Windows'ta çalışır. Ayrıntı: [testler/README.md]({{ site.repo }}/blob/main/testler/README.md).

Yeni özellik yoktur.

[Tam notlar]({{ site.repo }}/releases/tag/v0.6.1)

## 0.6.0

21 Aralık 2026

- **Editör okuması** (LLM'siz): Dil panelinin **Editör** sekmesi bir editörün beş aşamasını toplar. Ayrıntı: [Editör okuması](kullanim.md#editör-okuması).
  1. Noktalama ve dil bilgisi denetimleri.
  2. Editoryal değerlendirme: devrik cümleler, kip ve kişi geçişleri, yarım kalanlar (kapanmamış tırnak, bitmemiş paragraf, unutulmuş not).
  3. Hikâye tutarlılığı: kişilerin göz rengi, saç rengi, yaş ve boy bilgisindeki çelişkiler; zaman ifadeleri.
  4. Seviye uygunluğu: seçilen hedef okura (6–8 yaş, 9–11 yaş, 12–14 yaş, Yetişkin) yabancı kalabilecek kelimeler ve uzun cümleler.
  5. Üslup birliği: ötekilerden belirgin biçimde ayrılan bölümler.
- **Noktalama kuralları** (modelsiz): yanlış yerdeki noktalı virgül, `..`, bozuk üç nokta, işaret çevresindeki boşluklar ve üst üste binen işaretler. **Noktalamayı denetle** artık model kurulu olmasa da çalışır. Ayrıntı: [Noktalama kuralları](kullanim.md#noktalama-kuralları).
- **Bul ve değiştir** (`Ctrl+F`, `Ctrl+H`): düz metin, düzenli ifade ya da kelimenin bütün çekimleriyle arama (*ev* → *evler, evimizin, evde*). Çekimli değiştirmede yeni kelime her eşleşmenin ekleriyle çekimlenir. Türkçeye uygun büyük/küçük harf, tam kelime, yalnızca seçimde; hepsini tek adımda değiştirme ve geri alma. Ayrıntı: [Metin ve proje araçları](kullanim.md#metin-ve-proje-araçları).
- **Dipnot** (`Ctrl+Alt+F`): metne numara konur, dipnotun metni sayfanın altında yazılır.
- **Yabancı dildeki söz:** seçili söz diliyle işaretlenir; italik görünür, yazım denetimi ona bakmaz.
- **InDesign'a aktarma:** **Dosya › Dışa aktar** .icml de yazar. Metin InDesign'da **Yerleştir** ile alınır; paragraflar ve biçimler adlı stillerle (Gövde, Başlık 1…6, Alıntı, Dipnot, Kalın, İtalik, Yabancı), dipnotlar gerçek dipnot olarak gelir.
- **Word'e aktarma:** dipnotlar, alıntılar, üst ve alt simge, sağa hizalı ve iki yana yaslı paragraflar da aktarılır.
- **Yazım önerileri** BERTurk kuruluysa cümleye göre sıralanır.
- Öneri onaylanınca yalnızca değişen bölüm yeniden yazılır; çevresindeki biçim, yorum işareti ve dipnot korunur. Denetim sürerken metin düzenlenebilir; reddedilen öneri aynı oturumda yeniden çıkmaz.
- `.kitap` dosyalarında içerik artık `content.html` adıyla durur. Eski dosyalar açılır; 0.6.0 dosyasını eski sürümler de açar, yalnız dipnot ve yabancı söz işaretlerini tanımaz.

[Tam notlar]({{ site.repo }}/releases/tag/v0.6.0)

## 0.5.0

21 Aralık 2026

- **Metin tanıma (OCR):** taranmış PDF'ler ve görüntüler (PNG, JPEG, TIFF, BMP, WebP) **Dosya › İçe aktar** ile ya da pencereye sürüklenerek düzenlenebilir metne çevrilir. Tesseract 5 uygulamanın içindedir; Türkçe model (4,3 MB) bir kez indirilir, sayfalar bilgisayarınızda okunur. Bir bölümü taranmış PDF'te metni olan sayfalar olduğu gibi alınır. Nasıl kullanılır: [Metin tanıma](kullanim.md#metin-tanıma-ocr).
- **Kişiler ve yerler:** metindeki kişi, yer ve kurum adlarını geçtikleri yerlerle listeler; benzer yazılmış adları gösterir, adı geçen konuşmacıları replikleriyle eşler. Ayrıntı: [Kişiler ve yerler](kullanim.md#kişiler-ve-yerler).
- **Noktalama önerisi:** eksik virgül, nokta ve soru işaretlerini düzeltme kartı olarak önerir. Nasıl kullanılır: [Noktalama önerisi](kullanim.md#noktalama-önerisi).
- **Duygu akışı:** metin boyunca olumlu ve olumsuz tonu grafikle gösterir. Ayrıntı: [Duygu akışı](kullanim.md#duygu-akışı).
- **Anlam benzerliği** (Bilge modeliyle): benzeyen paragraflar, tekrarlanan sahneler, bölüm benzerliği. Ayrıntı: [Anlam benzerliği](kullanim.md#anlam-benzerliği).
- **Dışa aktarma:** Word (.docx) ve düz metin (.txt); isteğe bağlı Türkçe heceleme. Ayrıntı: [Metin ve proje araçları](kullanim.md#metin-ve-proje-araçları).
- **Yazım tutarlılığı** ve yeni üslup uyarıları: aynı sözün metinde farklı yazılmış biçimleri bir arada gösterilir.
- **İlk açılış:** LLM gerektirmeyen modeller ve `llama-server` tek pencerede listelenir, seçilenler arka planda iner (hepsi yaklaşık 2,9 GB). Sohbet modeli bu listede yoktur; **Ayarlar › Model Merkezi**'nden kurulur. Önceki sürümlerdeki kurulum sihirbazının yerini bu pencere aldı.
- İlk açılışta örnek metin (*Pembe İncili Kaftan*'dan bir bölüm) açılır.

[Tam notlar]({{ site.repo }}/releases/tag/v0.5.0)

## 0.4.0

18 Aralık 2026

- **İçe aktarma:** Word (.docx), PDF ve düz metin (.txt, .md) dosyaları **Dosya › İçe aktar** ile ya da pencereye sürüklenerek açılır. Word'den başlıklar, kalın, italik, altı ve üstü çizili yazı ve ortalama gelir; PDF'ten yalnızca metin gelir, paragraflar tahminîdir. Ayrıntı: [Metin ve proje araçları](kullanim.md#metin-ve-proje-araçları).
- **Anlamsal arama** (Dil paneli › Metin): aranan kelimeler geçmese de o konudaki paragrafları bulur. Bilge-embedding-1B modeli (793 MB, bir kez) ve `llama-server` ister; sohbet modeli gerekmez. Nasıl kullanılır: [Anlamsal arama](kullanim.md#anlamsal-arama).
- **Cümleye göre eş anlamlı:** eş anlamlılar imlecin bulunduğu cümleye en iyi oturandan başlayarak sıralanır ve kelimenin ekleriyle çekimlenir. BERTurk modeli ister (424 MB, bir kez); `llama-server` gerekmez. Nasıl kullanılır: [Cümleye göre eş anlamlı](kullanim.md#cümleye-göre-eş-anlamlı).
- **Otomatik güncelleme:** Katip açılışta GitHub'daki son sürüme bakar; yeni sürüm varsa sorar, imzasını doğrulayıp kurar. **Ayarlar › Gelişmiş**'ten kapatılabilir. deb ve rpm kurulumunda güncelleme sistem yönetici parolası ister. 0.3.0 ve öncesinden bu sürüme elle geçmek gerekir.
- **Örnek metin:** **Dosya › Örnek metin**, Ömer Seyfettin'in *Pembe İncili Kaftan* hikâyesinin ilk iki bölümünü açar.

[Tam notlar]({{ site.repo }}/releases/tag/v0.4.0)

## 0.3.0

17 Aralık 2026

- **Dil bilgisi denetimi:** LLM gerektirmeyen, isteğe bağlı denetim. Ayrı ya da bitişik yazım, ek ve kesme işareti gibi yazım kuralı hatalarını cümle bağlamına bakarak bulur. Nasıl kullanılır: [Dil bilgisi denetimi](kullanim.md#dil-bilgisi-denetimi).
  - Model **Ayarlar › Model Merkezi**'nden indirilir (GECTurk, 420 MB, bir kez); istenince oradan silinir.
  - **Düzeltmeler** panelindeki **Dil bilgisini denetle** düğmesi belgenin tamamını tarar.
  - Her bulgu, kuralının açıklamasıyla ayrı bir karttır; onaylanmadan metin değişmez. Kalın ve italik yazı korunur.
  - Ayrı yazılmış "-de/-da" ekini birleştirme önerileri (*sen de kalmış* → *sende kalmış*) ayrı bir anahtardadır ve yanlış alarmı artırdığı için varsayılan olarak kapalıdır.
- **Sözlük:** 53 yeni sözcük, 39 bitişik yazım yanlışı, 176 eş anlam ve 149 zıt anlam çifti.

[Tam notlar]({{ site.repo }}/releases/tag/v0.3.0)

## 0.2.0

8 Aralık 2026

**Dil paneli (F7) › Metin** sekmesine metin çözümlemesi eklendi; çevrimdışı çalışır, model gerektirmez. Ayrıntı: [Metin çözümlemesi](kullanim.md#metin-çözümlemesi).

- **İstatistikler:** kelime, harf, cümle, farklı kavram, deyim, atasözü ve birleşik fiil sayısı; tahminî okuma süresi. Deyimler çekimli hâlleriyle de bulunur (*göz attılar* → **göz atmak**).
- **Okunabilirlik:** Ateşman puanı ve en zor cümleler.
- **Yakın tekrarlar:** birkaç cümle içinde yinelenen kelimeler; eş anlamlıları metindeki ekleriyle önerilir (*bahçenin* → *bostanın*) ve tek tıkla değiştirilir.
- **Az bilinen kelimeler:** tanımlarıyla birlikte.
- **Üslup:** kelime çeşitliliği, edilgen cümle oranı, cümle ritmi, art arda aynı zamanla biten cümleler.
- **Köken dağılımı** ve başlıklara göre **bölüm karşılaştırması**.
- Listedeki ögeye tıklayınca metindeki yeri seçilir; yalnızca seçili bölüm de incelenebilir.

[Tam notlar]({{ site.repo }}/releases/tag/v0.2.0)

## 0.1.1

8 Aralık 2026

Bakım sürümü; uygulama özellikleri 0.1.0 ile aynıdır.

- **macOS:** en düşük sürüm macOS 13.3 (Ventura) olarak belirlendi ve pakete işlendi. 0.1.0 paketi macOS 10.15'te (Catalina) açılışta çöküyordu; daha eski sürümler desteklenmez.
- **Belgeler ve site:** sistem gereksinimleri eklendi, indirme tabloları bütün platform paketlerini gösterecek biçimde güncellendi.

[Tam notlar]({{ site.repo }}/releases/tag/v0.1.1)

## 0.1.0

2 Aralık 2026

İlk sürüm. Windows, macOS ve Linux için x64 ve arm64 paketleri.

- **Dil paneli (F7):** sözlük, eş ve zıt anlamlılar (tek tıkla metinde değiştirme), kök ve ek çözümleme, çekim tabloları, kelimeyi içeren deyim ve atasözleri, yazım kılavuzu notu.
- **Deyim ve atasözü araması:** 15 binden fazla deyim, 4 binden fazla atasözü; Türkçe karakter yazmadan da bulur.
- **Metin araçları:** tekrarlanan kökler, ASCII → Türkçe karakter düzeltme.
- **Yazım denetimi:** öneriler ve sık yapılan yanlışlar listesi.
- **Yerel yapay zekâ ile iyileştirme:** paragraf ya da seçim için dört kip, kelime bazlı fark, her değişiklik için ayrı onay ya da ret, toplu tarama.
- **`.kitap` paketleri:** metin, yorumlar, özet ve geçmiş tek dosyada.
- **Birleşik sözlük:** 25 etiketli kaynaktan 131 bin madde başı, 232 bin tanım.

[Tam notlar]({{ site.repo }}/releases/tag/v0.1.0)
