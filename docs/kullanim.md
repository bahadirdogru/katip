---
title: Kullanım
description: Katip'in penceresi, dosya işlemleri, biçimlendirme, yorumlar, dipnot, bul ve değiştir, dil paneli, metin çözümlemesi, yazım, dil bilgisi ve noktalama denetimi, editör okuması, kişiler ve yerler, duygu akışı, anlam benzerliği, yerel yapay zekâ düzeltme, .kitap paketleri, içe aktarma, taranmış sayfalar için metin tanıma (OCR), dışa aktarma, ayarlar ve klavye kısayolları.
---

# Kullanım

Bu sayfa Katip'in bütün özelliklerini arayüzdeki adlarıyla anlatır. Kurulum ve ilk açılış için [Kurulum](baslarken.md) sayfasına bakın ([ilk açılış penceresi]({{ '/ekran/09-ilk-acilis.png' | relative_url }})).

## Pencere düzeni

Pencere yukarıdan aşağıya dört bölümdür: başlık, araç çubuğu, metin alanı (sağında isteğe bağlı panel) ve alt durum çubuğu.

**Başlık**, soldan sağa:

- **Dosya** menüsü: **Aç...**, **İçe aktar (Word, InDesign, PDF, metin, görüntü)...**, **Örnek metin**, **Kaydet**, **Farklı kaydet...**, **Dışa aktar (Word, InDesign, metin)...** ve **Dışa aktarırken hecele** ([Metin ve proje araçları](#metin-ve-proje-araçları)).
- Dosya adı. Kaydedilmemiş değişiklik varsa yanında turuncu bir nokta durur; fareyle üzerine gelince dosyanın yolu (ya da "Henüz kaydedilmedi") görünür.
- Yapay zekâ durumu: **AI Hazır** (yeşil), **Yükleniyor** (turuncu) ya da **AI Kapalı** (kırmızı). Tıklayınca Ayarlar açılır. Sohbet modeli kurulu değilse ipucu bunu söyler; kuruluysa ama sunucu kapalıysa "Ayarlardan başlatın" der. Yapay zekâ isteğe bağlıdır: **AI Kapalı** yazarken dil araçlarının hepsi çalışır.
- Sağ panel sekmeleri: **Düzeltmeler**, **Yorumlar**, **Özet**, **Dil**. Bekleyen öneri ve açık yorum sayısı sekme adının yanında ayraç içinde yazar. Açık olan sekmeye yeniden tıklamak paneli kapatır.
- Ay ya da güneş düğmesi: **Gece modu** ve **Gündüz modu** arasında geçer ([koyu görünüm]({{ '/ekran/11-koyu-tema.png' | relative_url }})). Katip açık görünümle başlar; seçiminiz hatırlanır.
- Dişli düğmesi: [Ayarlar](#ayarlar).

**Araç çubuğu**, yazı boyutu, biçimlendirme, yorum, dipnot ve yabancı söz düğmelerini, sağında da yapay zekâ düğmelerini taşır ([Yazma ve biçimlendirme](#yazma-ve-biçimlendirme), [Yapay zekâ düzeltme](#yapay-zekâ-düzeltme-2-nesil-yerel-llm)).

**Alt durum çubuğu** belgenin kelime ve karakter sayısını, bilgisayarın bellek kullanımını (yüzde ve boş miktar), yapay zekâ sunucusu çalışıyorsa **AI aktif** yazısını ve Katip'in sürümünü gösterir.

## Yazma ve biçimlendirme

Boş belgede "Yazmaya başlayın..." yazar. Biçimlendirme araç çubuğundaki düğmelerle, klavye kısayollarıyla ya da yazarken Markdown işaretleriyle yapılır. Düğmenin üzerine gelince adı, kısayolu ve varsa Markdown karşılığı görünür.

| Düğme | Kısayol | Yazarken |
|---|---|---|
| **Kalın** | `Ctrl+B` | `**metin**` |
| **İtalik** | `Ctrl+I` | `*metin*` |
| **Altı Çizili** | `Ctrl+U` | |
| **Üstü Çizili** | `Ctrl+Shift+X` | `~~metin~~` |
| **Vurgulu** | `Ctrl+Shift+H` | `==metin==` |
| **Sola Hizala** / **Ortala** / **Sağa Hizala** | `Ctrl+Shift+L` / `E` / `R` | |
| **Başlık 1** | `Ctrl+Alt+1` | satır başında `#` ve boşluk |
| **Başlık 2** | `Ctrl+Alt+2` | satır başında `##` ve boşluk |
| **Madde Listesi** | `Ctrl+Shift+8` | satır başında `-` ve boşluk |
| **Yorum Ekle** | `Ctrl+Alt+C` | |
| **Dipnot Ekle** | `Ctrl+Alt+F` | |

Araç çubuğunda iki yana yaslama ve 3–6. düzey başlık düğmesi yoktur; içe aktarılan belgedeki bu biçimler korunur ve dışa aktarılır.

**Yazı boyutu:** araç çubuğunun başındaki **Metni Küçült** ve **Metni Büyüt** düğmeleri metin alanındaki yazıyı 10–48 piksel arasında değiştirir (başlangıçta 16); aradaki sayı geçerli boyuttur. Yazı tipi **Ayarlar › Görünüm**'den seçilir. İkisi de belgeyle birlikte `.kitap` dosyasına yazılır ve dosya açılınca geri gelir.

### Yorumlar

1. Yorum yazacağınız metni seçin ve **Yorum Ekle** düğmesine (`Ctrl+Alt+C`) basın. Metin işaretlenir. Seçim yoksa Katip önce metin seçmenizi ister.
2. Başlıktaki **Yorumlar** sekmesini açın. Her yorum, işaretlenen metnin alıntısıyla bir kart olarak durur; yeni kart “Yeni yorumunuz...” satırıyla açılır.
3. Karta tıklayın: metindeki yeri görünür ve kartın altında **Yanıt yaz...** kutusu açılır. Notunuzu yazıp **Yanıtla**'ya (`Ctrl+Enter`) basın. Bir yoruma istediğiniz kadar yanıt eklenir; her yanıtın saati ve tarihi yazar.
4. İşi biten yorumda **Çözüldü yap** deyin: metindeki işaret kalkar, kart listeden çıkar.

Yorumlar `.kitap` dosyasında saklanır; dışa aktarılan Word, InDesign ve metin dosyalarına girmez.

### Dipnot

**Dipnot Ekle** (`Ctrl+Alt+F`) imlecin olduğu yere numara koyar ve metin alanının altındaki listede o dipnotun **Dipnot metni** kutusunu açar; metni oraya yazarsınız ([görüntü]({{ '/ekran/17-dipnot.png' | relative_url }})). Numaralar kendiliğinden sıralanır. Listedeki numaraya tıklamak metindeki yerine, metindeki numaraya tıklamak listeye götürür. Satırın sağındaki **Dipnotu sil** düğmesi (fareyle üzerine gelince görünür) dipnotu numarasıyla birlikte kaldırır. Dipnot metni sayıma ve dil denetimlerine girmez.

### Yabancı dildeki söz

Sözü seçin, araç çubuğundaki **Yabancı dildeki söz** düğmesine basın ve "Seçili söz hangi dilde?" listesinden dilini seçin: İngilizce, Fransızca, Almanca, Arapça, Farsça, Osmanlıca, Latince, Yunanca, Rusça ya da **Başka bir dil**. Söz italik görünür, yazım denetimi ona bakmaz; Word'e dil bilgisiyle, InDesign'a **Yabancı** karakter stiliyle gider. İşaretli bir sözün üzerindeyken aynı menüde beliren **İşareti kaldır** bunu geri alır; başka bir dil seçmek dili değiştirir.

### Bul ve değiştir

`Ctrl+F` arama çubuğunu, `Ctrl+H` aynı çubuğu değiştirme satırıyla açar; yalnızca arama açıkken seçeneklerin yanındaki **değiştir…** bağlantısı da değiştirme satırını getirir. Çubuk açılırken metinde tek satırlık kısa bir seçim varsa arama kutusuna o yazılır. `Esc` ya da **Kapat** çubuğu kapatır.

Eşleşmeler metinde vurgulanır ([görüntü]({{ '/ekran/16-bul-degistir.png' | relative_url }})); kutunun yanında kaçıncı eşleşmede olduğunuz ve toplam sayı yazar ("3 / 12"), eşleşme yoksa "yok". `Enter` sonrakine, `Shift+Enter` öncekine gider; yanlarındaki ok düğmeleri de aynı işi görür.

Üç arama türü vardır:

- **Metin:** yazdığınızı arar. Büyük/küçük harf ayrımı Türkçeye göredir (*ISSIZ* ile *ıssız*, *İSTANBUL* ile *istanbul* eşleşir); **Aa** ayrımı açar, **tam kelime** yalnızca ayrı kelime olarak geçenleri bulur.
- **Çekimleriyle:** kelimenin bütün çekimlerini bulur (*ev* → *evler, evimizin, evde*; *gelmek* → *geldi, gelecekti*). Tek kelime yazılır; çubuğun altında kelimenin metinde bulunan biçimleri listelenir. Değiştirirken yeni kelime her eşleşmenin ekleriyle çekimlenir (*evlerimizde* → *konutlarımızda*). Bu türde **Aa** ve **tam kelime** seçenekleri yoktur.
- **Düzenli ifade:** `\d+`, `(\p{L}+)ler` gibi kalıplar; değiştirmede `$1`, `$2`, `$&`. Kalıp hatalıysa hata çubuğun altında yazar.

**seçimde** yalnızca o an seçili bölümde arar; önce metinde bölümü seçmeniz gerekir.

Değiştirme satırında **Değiştir** (`Enter`) geçerli eşleşmeyi, **Tümünü** (`Ctrl+Enter`) hepsini tek adımda değiştirir; toplu değişiklik `Ctrl+Z` ile tek seferde geri alınır. Değiştirmeden önce satırın altında geçerli eşleşmenin eski ve yeni hâli yan yana gösterilir. Arama paragraf sınırını aşmaz.

## Düzeltmeler paneli

Dil bilgisi denetimi, noktalama denetimi, tarz denetimi ve yapay zekâ önerilerinin hepsi başlıktaki **Düzeltmeler** sekmesinde, kart olarak toplanır; metinde de ilgili yer işaretlenir. Hiçbir öneri siz onaylamadan metne uygulanmaz.

- Panelin başında **Noktalamayı denetle** düğmesi ve gereksiz virgül anahtarı durur; dil bilgisi modeli kuruluysa **Dil bilgisini denetle** düğmesi ve "-de/-da" anahtarı da görünür ([Dil bilgisi denetimi](#dil-bilgisi-denetimi), [Noktalama kuralları](#noktalama-kuralları)).
- Her kartta önerinin özeti, türü (**Yazım**, **Anlatım**, **Stil** ya da **Tutarlılık**), kaynağı (**Dil bilgisi**, **Tarz kuralı** ya da **AI önerisi**) ve değişiklikler bulunur. Silinen ve eklenen metin kelime bazlı fark olarak gösterilir ([örnek]({{ '/ekran/01-duzeltme.png' | relative_url }}); görüntüdeki öneri elle yazılmış bir örnektir, model yanıtı değildir).
- Birden çok değişiklik içeren kartta her satırın kendi **Onayla** ve **Reddet** düğmesi vardır; kartın altındaki düğmeler önerinin tamamını onaylar (`Ctrl+Enter`) ya da reddeder (`Esc`).
- Karta tıklayınca metindeki yerine gidilir. **Önceki öneri** ve **Sonraki öneri** okları (`Ctrl+Shift+[` ve `Ctrl+Shift+]`) bekleyen öneriler arasında gezdirir.
- **Tümünü Onayla** ve **Tümünü Reddet** bekleyen bütün önerilere birden karar verir. Önerileri okumadan toplu onaylamayın.
- Karar verilen kartlar **Onaylandı** ya da **Reddedildi** etiketiyle listede kalır; **Tamamlananları Temizle** onları kaldırır.

## Dil araçları: 1. nesil, LLM'siz

Sözlükler ve NLP ile çalışan bu araçlar internet ve model olmadan her zaman hazırdır. İstisnalar, küçük bir model indirmeyi gerektiren [dil bilgisi denetimi](#dil-bilgisi-denetimi), [noktalama önerisi](#noktalama-önerisi), [eş anlamlıların cümleye göre sıralanması](#cümleye-göre-eş-anlamlı), [kişiler ve yerler](#kişiler-ve-yerler), [duygu akışı](#duygu-akışı), [anlamsal arama](#anlamsal-arama), [anlam benzerliği](#anlam-benzerliği) ve [metin tanımadır](#metin-tanıma-ocr). Bu modellerin hiçbiri sohbet modeli (LLM) gerektirmez; hepsi ilk açılıştaki **Akıllı özellikleri indir** penceresinden birlikte ya da **Ayarlar › Model Merkezi › Küçük modeller**'den tek tek indirilir ([Kurulum](baslarken.md#sistem-gereksinimleri)).

Dil araçları başlıktaki **Dil** sekmesinde toplanır. Panelin beş sekmesi vardır: **Kelime**, **Deyimler**, **Metin**, **Editör** ve **Kaynaklar**.

- **Dil paneli (`F7`):** `F7`, paneli **Kelime** sekmesinde açar ve imlecin üzerindeki kelimeye bakar; imleç bir kelimede değilse arama kutusuna geçer. Ayrıntı: [Kelime sekmesi](#kelime-sekmesi).
- **Deyim ve atasözü araması:** **Deyimler** sekmesindeki **Deyim ya da atasözü ara…** kutusu tam metin arar; Türkçe karakter yazmadan da bulur ([görüntü]({{ '/ekran/05-deyimler.png' | relative_url }})). **Tümü**, **Deyim** ve **Atasözü** düğmeleri sonucu türe göre süzer; **Rastgele atasözü** her basışta bir atasözü getirir. Sonuçlar anlamları ve örnekleriyle gelir, en çok ilk 100 sonuç gösterilir. Her sözün yanındaki **Metne ekle** onu imlecin olduğu yere yazar.
- **Yazım denetimi:** Hatalı kelimeler dalgalı çizgiyle işaretlenir. Karar Katip'in Türkçe çözümleyicisine dayanır: çekimli biçimler, düzeltme işaretli yazımlar (*hikâye*, *hâlâ*), kısaltmalar (*TDK*, *vb.*), bilinen kişi ve yer adları (*Zeynep*, *Bozcaada*) ile kesme işaretinden sonraki ekler işaretlenmez; bitişik yazılan *birgün*, *farkettim*, *şuan* gibi yaygın yanlışlar işaretlenir. Düzeltme işareti konmamış yazım (*hikaye*) yanlış sayılmaz. Sağ tık menüsü en çok beş öneri verir ([görüntü]({{ '/ekran/08-yazim.png' | relative_url }})); sık yapılan yanlışlar (*herkez* → *herkes*) "sık yapılan yanlış" etiketiyle listenin başında gelir, Türkçe harfsiz yazılmış kelimede (*cicek*) Türkçe harfli biçim önerilir. [Cümleye göre eş anlamlı](#cümleye-göre-eş-anlamlı) için kullanılan BERTurk modeli kuruluysa öneriler kelimenin geçtiği cümleye göre sıralanır ve en uygunu "cümleye en uygun" diye işaretlenir (260 yazım hatasıyla ölçüldü: doğru kelime 243 örneğin 161'inde değil 184'ünde ilk sırada geldi). Yabancı dil olarak işaretlenen sözler denetlenmez. Menünün alt bölümünde dört öge vardır: **Sözlükte ara** (kelimeyi Dil panelinde açar), **Sözlüğe ekle** (kelimeyi kişisel sözlüğe ekler; artık işaretlenmez), **AI ile düzelt** (yalnızca yapay zekâ sunucusu hazırken görünür; kelimeyi seçip Düzelt kipiyle öneri ister) ve **Yoksay** (menüyü kapatır, kelimeye dokunmaz). Doğru yazılmış bir kelimeye sağ tıklayınca yalnızca **Sözlükte ara** çıkar.
- **Kaynaklar:** Dil panelinin **Kaynaklar** sekmesi, sözlükteki kayıt sayılarını, sözlük verisinin kaynaklarını, lisanslarını ve biçimbilim notunu gösterir ([görüntü]({{ '/ekran/07-kaynaklar.png' | relative_url }})).

### Kelime sekmesi

Üstte **Kelime ara…** kutusu durur; yazdıkça sözlükten öneri listesi açılır. Yanındaki **Geri** ve **İleri** okları daha önce baktığınız kelimeler arasında gezdirir. **İmleci izle** anahtarı açıkken (başlangıçta açıktır) metinde üzerinde durduğunuz kelimeye kendiliğinden bakılır; kapatırsanız panel yalnızca siz arayınca ya da `F7`'ye basınca değişir.

Çekimli bir kelimede Katip kökünü ya da sözlük maddesini bulur ve bunu başlığın altında gösterir (*«gözlerimizden» → kök: göz*). Kelime birden çok köke çözülebiliyorsa **Şu da olabilir:** satırında ötekiler durur. Aranan kelime bilinen bir yanlış yazımsa **Sık yapılan yazım yanlışı** kutusu doğrusunu ve açıklamasını gösterir; kutudaki **düzelt** düğmesi metindeki kelimeyi düzeltir.

Sonuç şu bölümlerden oluşur; her bölüm başlığına tıklanarak açılıp kapanır ve yalnızca o kelime için veri varsa görünür ([görüntü]({{ '/ekran/02-dil-kelime.png' | relative_url }})):

- **Anlamlar:** tanımlar kelime türü başlıkları altında numaralıdır. Tanımın başında alan etiketi, altında örnek cümle (varsa yazarıyla) ve o anlamdaki eş anlamlılar bulunur; bilgi simgesi tanımın hangi kaynaktan geldiğini söyler. Her türde ilk altı tanım görünür, **tümünü göster** kalanını açar.
- **Eş anlamlılar** ve **Zıt anlamlılar:** kelimeye tıklamak sözlükte ona bakar; yanındaki değiştir simgesi metindeki kelimeyi onunla değiştirir. Kelime çekimliyse ekleri kendiniz uyarlamanız gerektiği yazar; bağlam modeli kuruluysa eş anlamlılar eklerle birlikte gelir ([Cümleye göre eş anlamlı](#cümleye-göre-eş-anlamlı)).
- **Kök ve ekler:** kelime köküne ve eklerine ayrılır, her ekin görevi yazar; altında heceleri ve hece sayısı durur ([görüntü]({{ '/ekran/03-dil-kok-ekler.png' | relative_url }})). Birden çok çözümleme varsa **diğer çözümlemeler** ötekileri açar. Çözümlenemeyen kelimede tahminî kök gösterilir.
- **Çekim:** kelimenin çekim tabloları ([görüntü]({{ '/ekran/04-dil-cekim.png' | relative_url }})). Hem ad hem fiil olabilen kelimede **Ad çekimi** ve **Fiil çekimi** arasında seçim yapılır. Tablodaki bir biçime tıklamak onu panoya kopyalar; **tüm tabloları göster** kalan tabloları açar.
- **Deyimler** ve **Atasözleri:** kelimeyi içeren sözler. Söze tıklayınca anlamı ve örneği açılır; **Metne ekle** sözü imlecin olduğu yere yazar. Uzun listelerde **tümünü göster** kalanını getirir.
- **Yazım:** **Yazım kılavuzu** (kelimenin kılavuzdaki yazılışı ve aldığı ek), **Söyleyiş**, **Köken**, **Karıştırmayın** (benzer yazılan kelimeler), kelime bir özel adsa **Özel ad** (yer adı ya da kişi adı; kökeni ve anlamıyla) ve **Sıklık sırası**.
- **Birleşik sözler:** kelimeyle kurulan birleşik sözler; tıklayınca sözlükte açılır.

En altta **TDK'da aç** bağlantısı kelimenin sozluk.gov.tr sayfasını tarayıcıda açar; yalnızca bu bağlantı internet gerektirir.

### Metin çözümlemesi

**Dil paneli › Metin** sekmesindedir. Belgenin tamamını ya da yalnızca seçili bölümü inceler; listedeki bir ögeye tıklayınca metindeki yeri seçilir. Sekmede sırasıyla [Anlamsal arama](#anlamsal-arama), [Anlam benzerliği](#anlam-benzerliği), [Kişiler ve yerler](#kişiler-ve-yerler), [Duygu akışı](#duygu-akışı) ve aşağıdaki bölümler bulunur ([istatistikler]({{ '/ekran/13-istatistik.png' | relative_url }}), [deyimler ve üslup]({{ '/ekran/14-uslup.png' | relative_url }}), [tekrarlanan kökler]({{ '/ekran/06-metin.png' | relative_url }})). İstatistikler ve tekrarlanan kökler metin değiştikçe kendiliğinden yenilenir.

- **İstatistikler:** kelime, harf, farklı kavram, deyim, atasözü, birleşik fiil ve cümle sayısı; cümle başına ortalama kelime; tahminî okuma süresi (dakikada 166 kelimeyle sessiz okuma). Deyimler çekimli hâlleriyle de bulunur (*göz attılar* → **göz atmak**). Metinde bir bölüm seçip **Seçimi incele**'ye basarsanız istatistikler, okunabilirlik, tekrarlar, tutarlılık ve üslup yalnızca o seçim için hesaplanır (başlıkta "yalnızca seçim" yazar); **Tüm metne dön** geri alır.
- **Okunabilirlik:** Ateşman puanı (100 üzerinden; 70 ve üstü kolay, 50–69 orta, altı zor) ve **En zor cümleler**.
- **Yakın tekrarlar:** birkaç cümle içinde yinelenen kelimeler. Bir geçişe tıklayınca metinde seçilir; eş anlamlıları metindeki ekleriyle önerilir (*bahçenin* → *bostanın*) ve tek tıkla değiştirilir. Yanında `*` olan öneri çekimlenememiştir; eklerini kendiniz uyarlarsınız.
- **Yazım tutarlılığı:** aynı kelimenin metinde farklı yazılışları. Dört tür aranır: şapkalı ve şapkasız yazılış (*hâlâ* / *hala*), bitişik, ayrı ya da kısa çizgili yazılış (*birşey* / *bir şey*, *Kubbealtı* / *Kubbe altı*), özel adın kesmeli ve kesmesiz ekli yazılışı (*Ali'nin* varken *Alinin*) ve cümle ortasında hem büyük hem küçük harfle yazılış (*Paşa* / *paşa*; her iki biçim de en az iki kez geçmelidir). En sık biçim kalın gösterilir; bir biçime tıkladıkça geçişleri arasında gezinilir. Şapkasız yazılışı ayrı bir kelime olan (*hala*, *kar*, *adet*…) ya da ayrı yazılışı da doğru olan (*bugün* / *bu gün*) gruplarda "anlam farkı olabilir" notu çıkar; *de/da*, *ki*, *mi* gibi ayrı yazılınca başka kelime olanlar hiç karşılaştırılmaz. Bunlar yazım hatası değil tutarlılık uyarısıdır; hangisinin doğru olduğuna siz karar verirsiniz.
- **Deyim ve atasözleri:** metinde geçen deyimler, atasözleri ve birleşik fiiller, kaç kez ve hangi biçimde geçtikleriyle. Satıra tıkladıkça sıradaki geçişe gidilir.
- **Az bilinen kelimeler:** okurun bilmeyebileceği kelimeler, tanımlarıyla.
- **Üslup:** kelime çeşitliliği, edilgen cümle oranı, cümle ritmi (her cümlenin uzunluğunu gösteren çubuklarla), art arda aynı zamanla biten cümleler, art arda (en az üç) aynı kelimeyle başlayan cümleler, sık kullanılan bağlaç ve dolgu kelimeleri ve **Edilgen cümleler** listesi. Dolgu kelimeleri (*ve, ki, bir, gibi, çok, artık, sonra, şey, sanki, hemen*) binde sıklıkları genel kullanımın iki üç katını aştığında listelenir; 300 kelimeden kısa metinde ve beşten az geçişte uyarı verilmez.
- **Köken dağılımı:** metindeki farklı kavramların sözlükteki köken kaydına göre dillere dağılımı. Kayıtlar eksik olduğundan yaklaşıktır; bölüm kapalı gelir.
- **Bölümler:** belgede birden çok bölüm (başlık) varsa her bölümün kelime sayısı, okunabilirlik puanı, kelime çeşitliliği ve edilgen oranı yan yana gösterilir; bölüm adına tıklayınca o bölüme gidilir.
- **Tekrarlanan kökler:** kelimeler köklerine indirgenip sayılır (*ev, evden, evin* tek kök); her kökün altında metinde geçen biçimleri yazar. **etkisiz kelimeleri gizle** anahtarı (başlangıçta açık) *ve, bir, bu, için* gibi her metinde sık geçen kelimeleri listeden çıkarır; **en az … kez** seçimi (2, 3, 5 ya da 10) eşiği belirler; **Yenile** sayımı yeniden yapar. Bir köke tıkladıkça metindeki sıradaki geçişi seçilir.
- **ASCII → Türkçe:** Türkçe karakter olmadan yazılmış metni düzeltir (*cok guzel* → *çok güzel*). Bölümü seçip **Seçimi çevir**'e basın; **Önce** ve **Sonra** önizlemesi ile kaç kelimenin değişeceği gösterilir, **Uygula** değişikliği yapar, **Vazgeç** bırakır.

### Cümleye göre eş anlamlı

Sözlükteki eş anlamlılar kelimenin bütün anlamlarını kapsar: *ağır* için *ciddi*, *kilolu* ve *yavaş* aynı listededir. Bağlam modeli kuruluysa Dil paneli bu listeyi imlecin bulunduğu cümleye göre sıralar: *Yaşlı adam ağır adımlarla yürüyordu* cümlesinde *yavaş* başa gelir, *Hastanın durumu çok ağır* cümlesinde *ciddi*.

1. **Ayarlar › Model Merkezi**'nden **BERTurk** modelini indirin (424 MB, bir kez; ilk açılış penceresinde seçtiyseniz kuruludur). LLM ve `llama-server` gerekmez.
2. Metinde bir kelimenin üzerine gelin. Dil panelindeki **Eş anlamlılar** cümleye en iyi oturandan başlayarak sıralanır.
3. Kelime çekimliyse öneriler de aynı eklerle gelir (*fakirler* → *yoksullar*); değiştir simgesi bu biçimi koyar.

**Yakın tekrarlar** bölümündeki öneriler de aynı yolla, o cümleye en iyi oturan eş anlamlılardan seçilir.

Model sözlüğe yeni kelime eklemez, yalnızca sözlüğün önerilerini sıralar; ilgisiz öneriler listeden çıkmaz, sona iner. 60 cümlelik denemede ilk öneri 46 cümlede cümleye uygundu; sözlük sırasında bu sayı 18'di. Sıralama cümle başına yaklaşık üç saniyenin onda biri sürer. Ölçüm ayrıntısı: [katip-dilbilgisi]({{ site.repo }}/blob/main/crates/katip-dilbilgisi/README.md).

### Anlamsal arama

**Dil paneli › Metin** sekmesinin başındaki **Anlamsal arama**, metni kelimeye göre değil anlama göre arar. *Kitap okuyarak vakit geçiren varlıklı biri* diye aradığınızda, bu kelimeler hiç geçmese de *Biraz zengindir. Vaktini okumakla geçirir.* paragrafı bulunur. Sonuca tıklayınca paragraf metinde seçilir.

1. **Ayarlar › Motor & Sunucu**'dan `llama-server`'ı indirin (yapay zekâ düzeltme kurulduysa zaten vardır). Sohbet modeli gerekmez.
2. **Ayarlar › Model Merkezi**'nden **Bilge-embedding-1B** modelini indirin (793 MB, bir kez).
3. Metin sekmesinde ne aradığınızı bir cümleyle yazıp **Ara**'ya basın. Süren aramayı **Durdur** keser.

Model ilk açılış penceresinde seçildiyse 1. ve 2. adımlar tamamdır.

İlk aramada her paragraf bir kez işlenir; bu, kitabın uzunluğuna ve bilgisayara göre uzun sürebilir (4 çekirdekli bir işlemcide saniyede ~100 token, 100 bin kelimelik bir kitap için yarım saat kadar). İşlenen paragraflar diske kaydedilir; sonraki aramalarda yalnızca değişen paragraflar işlenir ve arama bir saniyenin altında sonuç verir. Dört kelimeden kısa paragraflar (*— Evet.*) aranmaz.

Model, `llama-server`'la ayrı bir süreçte çalışır ve on dakika kullanılmayınca kapatılır (~1 GB bellek). Pembe İncili Kaftan üzerinde, metindeki kelimeleri kullanmadan yazılmış 8 sorgunun 6'sında aranan paragraf ilk sırada, 8'inde ilk üçteydi; kelime eşleşmesiyle bu sayılar 4 ve 6'ydı. Küçük bir deneme olduğu için yön gösterir, kesin bir ölçüm değildir.

Bilge ile geliştirilmiştir: model TÜBİTAK BİLGEM'in [Bilge-embedding-1B](https://huggingface.co/BILGEM-AI/Bilge-embedding-1B)'sidir ([lisans](https://bilge.gov.tr/license)).

### Anlam benzerliği

**Dil paneli › Metin** sekmesindeki **Anlam benzerliği** bölümü, anlamsal aramayla aynı modeli (Bilge-embedding-1B) ve aynı paragraf önbelleğini kullanır; ayrıca bir şey indirmek gerekmez. Üç düğmesi vardır:

- **Bu paragrafa benzeyenler:** imlecin bulunduğu paragrafa anlamca en yakın 8 paragraf. Paragrafın kendisi ve hemen komşuları sayılmaz; belirgin biçimde benzemeyenler listeye girmez.
- **Tekrarlanan sahneleri bul:** metnin birbirinden uzak yerlerinde anlamca çok benzeyen paragraf çiftleri (en çok 30). Farklı kelimelerle yeniden anlatılmış bir sahneyi ya da unutulmuş bir tekrarı yakalamaya yarar. Sekiz kelimeden kısa paragraflar (*— Evet, efendim.*) ve birbirine üç paragraftan yakın olanlar sayılmaz.
- **Bölüm benzerliği:** her bölüm için anlamca en çok benzeyen öteki bölüm. En az iki başlık gerekir; bölüm, paragraflarının uzunluğa göre ağırlıklı ortalamasıyla temsil edilir.

Sonuca tıklayınca paragraf ya da bölüm metinde seçilir; yanındaki sayı 100 üzerinden anlam yakınlığıdır. İlk çalıştırmada henüz işlenmemiş paragraflar işlenir (bkz. anlamsal arama); sonra sonuç hemen gelir. Anlamsal arama ile bu araçlar aynı anda çalışmaz.

Eşikler 8 Ömer Seyfettin hikâyesi ve Pembe İncili Kaftan (382 paragraf) üzerinde seçildi: aynı hikâyenin birbirine en çok benzeyen uzak paragrafları 0,71'e, başka kelimelerle yeniden anlatılmış sahneler 0,79–0,84'e çıktı; tekrar sayılmak için 0,75 aranır. Aynı konuyu işleyen ama ayrı sahneler de birbirine benzeyebilir; listeyi bir tekrar adayı listesi olarak okuyun.

### Dil bilgisi denetimi

Yazım denetimi tek tek kelimelere bakar. Dil bilgisi denetimi ise cümlenin bütününe bakarak kural hatalarını bulur: *Bende geliyorum* → *Ben de*, *geliyormusun* → *geliyor musun*, *red etti* → *reddetti* ([görüntü]({{ '/ekran/12-dilbilgisi.png' | relative_url }})).

1. **Ayarlar › Model Merkezi**'nden modeli indirin (GECTurk, 420 MB, bir kez). LLM ve `llama-server` gerekmez. Model kurulu değilken düğme görünmez; yerinde modelin gerektiğini söyleyen bir not ve **Ayarlardan indirin** bağlantısı durur.
2. **Düzeltmeler** panelinde **Dil bilgisini denetle** düğmesine basın. Belgenin tamamı taranır; ilerleme yüzde olarak gösterilir, **Durdur** ile kesebilirsiniz.
3. Her bulguyu, kuralının açıklamasıyla birlikte tek tek onaylayın ya da reddedin ([Düzeltmeler paneli](#düzeltmeler-paneli)). Siz onaylamadan metin değişmez; kalın ve italik yazı korunur.

**ayrı yazılmış “-de/-da” ekini de ara** anahtarı, *Kitabım sen de kalmış* → *sende* türü hataları da arar. Doğru yazılmış *de/da*'yı da işaretleyebildiği için varsayılan olarak kapalıdır.

Model ilk açılış penceresinde seçildiyse 1. adım tamamdır.

Denetim her hatayı bulmaz. Elle yazılmış 36 hatalı cümlenin 27'sini düzeltti, 24 doğru cümlede yanlış alarm vermedi; 1.000 edebî cümlenin 2'sini yersiz işaretledi (anahtar kapalıyken). Denendiği bilgisayarda 150 paragraf yaklaşık 25 saniye sürdü. Bütün ölçümler: [katip-dilbilgisi]({{ site.repo }}/blob/main/crates/katip-dilbilgisi/README.md).

### Noktalama önerisi

**Düzeltmeler** panelindeki **Noktalamayı denetle** düğmesi, eksik olabilecek noktalama işaretlerini öneri kartı olarak gösterir. Model: [uygarkurt/bert-restore-punctuation-turkish](https://huggingface.co/uygarkurt/bert-restore-punctuation-turkish) (420 MB, BERTurk tabanlı); **Ayarlar › Model Merkezi › Küçük modeller**'den ya da ilk açılış penceresinden indirilir. LLM ve `llama-server` gerekmez.

Üç tür öneri yapar:

- **Eksik virgül:** model virgül gerektiğinden çok eminse (0,85 eşiği).
- **Eksik nokta:** cümle orada bitiyor gibiyse ve sonraki kelime büyük harfle başlıyorsa (0,95 eşiği). Küçük harfle süren bir kelimeden önce nokta önerilmez.
- **Nokta yerine soru işareti:** cümle soru gibi görünüyorsa (0,95 eşiği).

Yazarın koyduğu virgülü silmeyi önermez: bu bir üslup tercihidir. Paragrafın son kelimesinde de öneri yapılmaz. Dil bilgisi bulguları gibi her öneri tek tek onaylanır ya da reddedilir; siz onaylamadan metin değişmez.

Eşikler bilerek yüksek tutuldu: model çok sayıda virgülü kaçırır, buna karşılık önerdikleri çoğunlukla yerindedir. 8 Ömer Seyfettin hikâyesi ve Pembe İncili Kaftan'da (8.175 kelime) yazarın noktalaması doğru sayıldığında model virgüllerin %62'sini %75 kesinlikle buldu. Seçilen eşikte yazarın virgül koymadığı yere 6 kez virgül önerdi (çoğu yerindeydi: *anam, babam, efendim, …*); virgülleri silinmiş üç hikâyedeki 279 virgülün 86'sını geri buldu. Model edebî metinle eğitilmediği için yazarın bilinçli tercihlerini de işaretleyebilir; her öneriyi kendiniz değerlendirin.

### Noktalama kuralları

**Noktalamayı denetle** her zaman önce kuralları çalıştırır; bunun için model gerekmez, düğme model kurulu olmasa da görünür. Kurallar yanlış yerde duran işaretleri arar ([görüntü]({{ '/ekran/18-noktalama.png' | relative_url }})):

- Türkçede olmayan iki nokta yan yana (`..`), üç noktanın bozuk yazılışları (`. . .`, `....`), `vb...` gibi üst üste binen işaretler.
- Yanlış yerdeki noktalı virgül: *dedi;* (iki nokta beklenen yer), *Bu yüzden;*, *geldiğinde;*, *geldiği için;* gibi bağlayıcı sözlerden sonra.
- İşaretten önce boşluk, işaretten sonra eksik boşluk (*geldi.O*), tırnak ve ayraç çevresindeki boşluklar.
- Yan yana gelmemesi gereken işaretler (`.!`, `,…`, `”.`) ve sıra hataları (`..!` yerine `!..`).

**TDK'ye göre gereksiz virgülleri de ara** anahtarı açılırsa yazım kılavuzunun virgül koymadığı yerler de gösterilir: *ve, veya, yahut, ya da* bağlaçlarının yanındaki, *da/de*'den, *-se/-sa* ekinden ve *-ince, -ip, -erek* eklerinden sonraki virgüller. Varsayılan olarak kapalıdır: yazarların çoğu bu kurala uymaz, bu yerlerin bir bölümü yazarın tercihidir ve çok sayıda öneri çıkabilir. Aktarma cümlelerindeki ve ara sözlerdeki virgüllere dokunulmaz.

Kuralların bulduğu yere model ayrıca öneri eklemez. Denetim sürerken metni düzenleyebilir, önerileri onaylayabilirsiniz; reddettiğiniz öneri aynı oturumda yeniden çıkmaz. Kod blokları denetlenmez.

### Editör okuması

Dil panelinin **Editör** sekmesi, bir editörün metne baktığı beş aşamayı bir araya getirir ([görüntü]({{ '/ekran/15-editor-okumasi.png' | relative_url }})). LLM gerektirmez; metin değiştikçe kendiliğinden yenilenir, **Yenile** düğmesi değerlendirmeyi hemen yineler. Üstteki **Hedef okur** seçimi (**6–8 yaş**, **9–11 yaş**, **12–14 yaş**, **Yetişkin**; başlangıçta Yetişkin, seçiminiz hatırlanır) 4. aşamanın ölçütünü belirler. Her bulguya tıklayınca metindeki yerine gidilir; uzun listelerde **tümünü göster** kalanını açar. Bulgular hata değil, bakılacak yerlerdir.

1. **Noktalama ve dil bilgisi:** **Noktalamayı denetle** ve **Dil bilgisini denetle** düğmeleriyle iki denetimi buradan başlatır; karar bekleyen noktalama ve dil bilgisi önerilerinin sayısını gösterir. Öneriler [Düzeltmeler paneli](#düzeltmeler-paneli)'nde açılır.
2. **Editoryal değerlendirme:** yalnızca anlatı cümlelerine bakar; konuşmalar sayılmaz.
   - *Devrik cümleler:* yüklemi sonda olmayan anlatı cümleleri ve oranı.
   - *Kip ve kişi geçişleri:* anlatının baskın zamanı bulunur (ör. geçmiş, *-di*); ondan sapan cümleler, aynı cümlede *-di* ile *-iyor* karışması ve üçüncü kişi anlatıda birinci kişiye geçiş gösterilir.
   - *Yarım kalanlar:* kapanmamış tırnak ya da ayraç, sonu işaretsiz biten paragraf, bağlaçla biten cümle, metinde unutulmuş notlar (*TODO*, *???*, köşeli ayraç içi not).
3. **Hikâye tutarlılığı:**
   - *Kişi özellikleri:* kişi/yer modeli kuruluysa her kişinin metinde söylenen göz rengi, saç rengi, yaşı ve boyu toplanır; birbirini tutmayanlar (bir bölümde mavi, ötekinde yeşil göz; geriye giden yaş) "çelişiyor" diye işaretlenir. Model kurulu değilse bu bölüm bunu söyler ve boş kalır.
   - *Zaman ifadeleri:* *ertesi gün*, *üç yıl sonra* gibi ifadeler metindeki sırasıyla listelenir.

   Ad yazımındaki tutarsızlıklar için [Kişiler ve yerler](#kişiler-ve-yerler) bölümüne bakın.
4. **Seviye uygunluğu:**
   - *Yabancı kalabilecek kelimeler:* hedef okura yabancı kalabilecek kelimeler (eskimiş, argo, halk ağzı, alan terimi ya da seyrek kullanılan), nedeni, sözlük tanımı ve varsa "yerine:" diye önerilen daha tanıdık bir karşılığıyla.
   - *Uzun cümleler:* seçilen okur için uzun cümleler.
5. **Üslup birliği:** bölümler ortalama cümle uzunluğu, konuşma oranı, devrik cümle oranı, kelime çeşitliliği, okunabilirlik, edilgen oranı, anlatıcı ve zaman bakımından karşılaştırılır; ötekilerden belirgin biçimde ayrılan bölüm gösterilir. Altındaki tabloda her bölümün cümle uzunluğu, konuşma ve devrik oranı, zamanı ve anlatıcısı yazar. Karşılaştırma için metnin başlıklarla (Başlık 1) bölümlere ayrılmış olması gerekir.

Ölçüm: içine bilerek hata konmuş iki metinde 14 devrik cümlenin 12'si, kip karışmalarının ve beş tür yarım kalmış yerin tamamı, üç kişi özelliği çelişkisi bulundu; hatasız yazılmış denetim metninde yanlış uyarı çıkmadı. Sekiz Ömer Seyfettin hikâyesi ve Pembe İncili Kaftan'da (8.000 kelimeyi aşkın) bir devrik cümle ve dört kip sapması işaretlendi; dördü de yazarın bilerek şimdiki zamana geçtiği cümlelerdi.

Olayların mantık sırası, bir kişinin bilmemesi gereken bir şeyi bilmesi gibi anlam gerektiren tutarsızlıklar kurallarla bulunamaz; 3. aşama yalnızca metinde açıkça yazılmış özellikleri ve zaman ifadelerini toplar.

### Kişiler ve yerler

**Dil paneli › Metin** sekmesindeki **Kişiler ve yerler** bölümü, metindeki kişi, yer ve kurum adlarını çıkarır ([görüntü]({{ '/ekran/20-kisiler-duygu.png' | relative_url }})). Model: [akdeniz27/bert-base-turkish-cased-ner](https://huggingface.co/akdeniz27/bert-base-turkish-cased-ner) (420 MB, BERTurk tabanlı, haber metniyle eğitilmiş); Model Merkezi'nden ya da ilk açılış penceresinden indirilir.

1. **Adları çıkar** düğmesine basın. Belge paragraf paragraf taranır; **Durdur** ile kesebilirsiniz.
2. Adlar **Kişiler**, **Yerler** ve **Kurumlar** olarak gruplanır, en sık geçen başta. Yanındaki sayı geçiş sayısıdır; bir ada tıkladıkça metindeki geçişleri arasında gezinilir.
3. Kişilerin yanında kaç replikleri olduğu yazar; tıkladıkça o kişinin konuşmaları arasında gezinilir.
4. Birbirine çok benzeyen adlar **≈ … — aynı ad olabilir** notuyla gösterilir: tek harf farkla ya da bitişik/ayrı yazılmış adlar (*Boz dağı* ≈ *Bozdağı*) ve birinin parçası olan adlar (*İsmail* ≈ *Şah İsmail*). Hangisinin doğru olduğuna siz karar verirsiniz.

Model tek tek kelimelerde şaşabildiği için dizin kitabın geneline bakılarak derlenir: aynı adın türü bütün geçişlerinden oylanır, modelin kaçırdığı geçişler (aynı adın başka yerde büyük harfle geçmesi) eklenir, bir kez geçen ve modelin emin olmadığı adlar dizine girmez.

**Konuşma atfı:** tireyle ya da tırnakla başlayan paragraflar konuşma sayılır ve konuşmacısı kurallarla bulunur:

- konuşmada bir söyleme fiilinin hemen ardından gelen kişi adı (*— Gel, dedi Ahmet.*); fiilden önceki adlar çoğu zaman seslenme olduğu için sayılmaz (*— Ahmet, gel! dedi.*);
- önceki paragraf iki noktayla biten bir anlatıysa orada son geçen kişi (*Ahmet sordu:*);
- art arda konuşmalarda, önceki iki konuşmanın konuşmacıları farklıysa sıranın değiştiği varsayılır: konuşmacı iki konuşma öncekidir. Bu bir tahmindir ve replik sayısında "tahmin" olarak ayrıca gösterilir.

Konuşmacı yalnızca adıyla anıldığında bulunur; *ihtiyar*, *hâkim* gibi rollerle anılanlar atanmaz. Bölümün altında kaç konuşmadan kaçında konuşmacı belirlenebildiği yazar. Model haber metniyle eğitildiği için küçük harfle yazılan adları kaçırabilir.

### Duygu akışı

**Dil paneli › Metin** sekmesindeki **Duygu akışı**, paragrafların olumlu/olumsuz tonunu tahmin eder ve kitap boyunca nasıl değiştiğini çizer ([görüntü]({{ '/ekran/20-kisiler-duygu.png' | relative_url }})). Model: [emrecan/bert-base-turkish-cased-allnli_tr](https://huggingface.co/emrecan/bert-base-turkish-cased-allnli_tr) (422 MB, BERTurk tabanlı bir doğal dil çıkarımı modeli); Model Merkezi'nden ya da ilk açılış penceresinden indirilir.

1. **Duygu akışını çıkar** düğmesine basın.
2. Grafik, paragraf tonlarının (-1 olumsuz … +1 olumlu) kelime sayısına göre ağırlıklı kayan ortalamasını gösterir; pencere paragrafların yaklaşık %5'idir (en az 5 paragraf). Kesikli çizgiler bölüm başlarıdır. Grafiğe tıklayınca o noktadaki paragraf seçilir.
3. Altında en olumlu ve en olumsuz üç paragraf listelenir.

Ton, sıfır atışla hesaplanır: model her paragrafın *Bu metin olumlu bir duygu içerir.* ve *Bu metin olumsuz bir duygu içerir.* önermelerini ne ölçüde doğruladığını söyler; ton ikisinin farkıdır. Ürün yorumuyla eğitilmiş duygu modelleri anlatı cümlelerinin hemen hepsini "nötr" saydığı için bu yol seçildi. Dört kelimeden kısa paragraflar (*— Evet.*) atlanır; uzun paragrafların yalnızca başı değerlendirilir. Sevinç, üzüntü, korku, öfke ayrımı yapılmaz.

Sonuç tahminî bir eğilimdir; model edebî metin için eğitilmedi. Tek tek paragraflara güvenmeyin, genel akışa bakın.

Kişiler ve yerler ile duygu akışında ilk çalıştırma kitabın uzunluğuna göre uzun sürebilir. Paragraf sonuçları önbelleğe alınır; sonraki çalıştırmalarda yalnızca değişen paragraflar işlenir. Metin değişince bölüm, sonuçların eskimiş olabileceğini söyler ve **Yenile** önerir.

### Tarz denetimi

Yayınevinin ya da sizin "şunu yazma, bunu yaz" kurallarınızı metne uygular. Sohbet modeli gerektirmez; yapay zekâ sunucusu kapalıyken de çalışır.

1. Başlıktaki **Özet** sekmesini açın.
2. Profil listesinden bir profil seçin. Katip `varsayilan` adlı örnek bir profille gelir.
3. **Tarz Denetimi** düğmesine basın. En az 10 karakterlik bütün paragraflar taranır; kuralın aradığı söz bir paragrafta geçiyorsa (büyük/küçük harfe bakılmaz; söz kelimenin ortasında aranmaz, birden çok kelimelik söz ek almışsa da sayılmaz) [Düzeltmeler paneli](#düzeltmeler-paneli)'nde kuralın adıyla bir kart açılır: yazılan söz ve yerine önerilen. Sonunda kaç uyarı bulunduğu bildirilir.

Profiller, veri klasöründeki `profiles` klasöründe duran `.tarz` uzantılı dosyalardır (Windows'ta `%AppData%\Katip\profiles`; öteki sistemler için [Verilerin yeri](baslarken.md#verilerin-yeri)). Dosya adı profilin adıdır. Arayüzde profil düzenleyici yoktur; dosya bir metin düzenleyiciyle yazılır. Biçimi JSON'dur:

```json
{
  "name": "yayinevi",
  "description": "Yayınevinin yazım tercihleri",
  "rules": [
    {
      "id": "r1",
      "name": "vb. kısaltması",
      "pattern": "ve benzeri",
      "replacement": "vb.",
      "description": "'ve benzeri' yerine 'vb.' yazılır"
    }
  ]
}
```

`pattern` metinde aranacak söz, `replacement` yerine önerilecek sözdür. Kural düz metin olarak aranır: çekimli biçimleri bulmaz, düzenli ifade kullanılmaz. Yeni eklediğiniz profil, Katip yeniden açıldığında listede görünür.

## Yapay zekâ düzeltme: 2. nesil, yerel LLM

İsteğe bağlıdır; sözlük ve NLP araçlarının üstüne eklenir. Cihazda çalışan `llama-server` ve bir GGUF modeliyle paragraf ya da seçim bazında çalışır; metniniz cihazdan çıkmaz. Kullanmak için [bir model](#hangi-model) ve `llama-server` kurulu, sunucu da çalışıyor olmalıdır: başlıktaki gösterge **AI Hazır** yazmıyorsa aşağıdaki düğmeler kapalıdır ([Ayarlar](#ayarlar)).

Araç çubuğundaki **AI modu** menüsünden dört kipten biri seçilir:

| Kip | Ne yapar |
|---|---|
| **Düzelt** | Yazım ve anlatım hatalarını giderir |
| **Kısalt** | Anlamı koruyarak kısaltır |
| **Akıcılaştır** | Cümle akışını iyileştirir |
| **Resmileştir** | Resmî bir üsluba çevirir |

Menünün yanındaki üç düğme seçili kiple çalışır:

- **AI İyileştir:** imlecin bulunduğu paragrafı işler. `Ctrl+Shift+I` kısayolu aynı işi, menüde seçili kiple yapar.
- **Seçimi İyileştir:** yalnızca seçili metni işler. Önce metni seçmeniz gerekir.
- **Tümünü Tara** (toplu tarama): belgedeki en az 10 karakterlik bütün paragrafları sırayla işler. Düğmede ilerleme ("12 / 240") görünür. **Durdur** taramayı duraklatır (süren paragraf bitince durur), **Devam** kaldığı yerden sürdürür, **İptal** bitirir. Sonunda kaç paragraftan kaçında öneri bulunduğu bildirilir.

İstek sürerken metin alanının altında bir kart belirir: model yanıt vermeye başlayınca "AI yazıyor..." başlığıyla gelen metin canlı gösterilir; karttaki ya da araç çubuğundaki **İptal** isteği keser.

Sonuç metne doğrudan yazılmaz. Değişiklikler kelime bazlı fark olarak metinde ve [Düzeltmeler paneli](#düzeltmeler-paneli)'nde gösterilir; her öneriyi, isterseniz içindeki her değişikliği ayrı ayrı onaylar ya da reddedersiniz.

### Hikâye özeti

Başlıktaki **Özet** sekmesinde **Hikaye Özeti (Bağlam)** kutusu durur. Buraya olay örgüsünü ve karakter notlarını yazarsınız; her düzeltme isteğine bağlam olarak eklenir, böylece model kişileri ve olayları bilerek düzeltir. Özet `.kitap` dosyasında saklanır.

- **Otomatik Bağlam Çıkar:** özeti belgenin metninden modele yazdırır ve kutuya koyar. Yapay zekâ sunucusu çalışıyor ve metin en az 50 karakter olmalıdır. Kutudaki eski özetin yerine geçer.
- **Tutarlılık Tara:** paragrafları özetle karşılaştırır; modelin özetle çeliştiğini söylediği paragraf için Düzeltmeler paneline **Tutarlılık uyarısı** kartı eklenir (kartta bir değişiklik değil, modelin açıklaması yazar). Yapay zekâ sunucusu ve dolu bir özet gerekir. En az 20 karakterlik bütün paragraflara sırayla bakılır; düğme ilerlemeyi gösterir ve yeniden tıklanınca tarama durur.
- **Tarz Denetimi** de bu paneldedir; yapay zekâ gerektirmez ([Tarz denetimi](#tarz-denetimi)).
- **Geçmiş:** panelin başlığındaki bu düğme **Değişiklik Geçmişi**'ni açar: onayladığınız önerilerin özeti, eski ve yeni metniyle listesi. **Özet** düğmesi geri döndürür. Geçmiş `.kitap` dosyasında saklanır.

### Hangi model

**Ayarlar › Model Merkezi**'ndeki **GGUF Model Kataloğu**'nda iki model vardır; ikisi de Katip'in kendi düzeltme isteğiyle, 12 örnek paragrafta denenmiştir:

| Model | Dosya | Bellek | Ölçümde |
|---|---|---|---|
| **Gemma 4 12B** | 7 GB | 16 GB | 30 hatanın 30'unu düzeltti; 12 örneğin 2'sinde metne gereksiz dokundu. Yavaştır: kısa bir paragraf işlemcide yaklaşık yarım dakika sürer |
| **Trendyol-LLM-8B-T1** | 5 GB | 8 GB | 30 hatanın 18'ini düzeltti; hatasız metinlere dokunmadı, 5 örnekte anlamı etkileyen küçük değişiklik yaptı |

Belleği 14 GB'ın altında olan bilgisayarda Trendyol, 14 GB ve üstünde Gemma önerilir. Katalogda bu öneri ayrıca işaretlenmez: **Varsayılan** rozeti Trendyol'da durur, bilgisayarınıza uygunluğu her modelin kendi rozetinden okursunuz. İkisi de hata yapabilir: Gemma hatasız bir metinde *divanhanede*'yi *divanda* yaptı, Trendyol *yanlız*'ı *yanlış* diye düzeltti. Önerileri okumadan **Tümünü Onayla**'ya basmayın.

Her modelin satırında adı, **Varsayılan** (yalnızca Trendyol), uygunluk, **Dengeli**, dosya boyutu ve dil rozetleri ile kısa bir açıklama bulunur. Uygunluk rozeti donanımınıza göre hesaplanır:

- **Sığmaz:** model dosyası toplam belleğin %80'inden büyüktür. **İndir** düğmesi kapanır. Trendyol için bu sınır yaklaşık 6 GB, Gemma için yaklaşık 8 GB bellektir.
- **Yavaş olabilir:** ekran kartı varsa dosya kart belleğinin (VRAM) %80'ini, yoksa toplam belleğin yarısını aşıyordur. Ekran kartı olmayan 8 GB'lık bir bilgisayarda Trendyol bu rozetle görünür: çalışır, ama yavaştır.
- **Sığar:** ötekiler.

Kurmak için **İndir**'e basın; ilerleme satırın altında görünür, yarım kalan indirme sonraki denemede kaldığı yerden sürer. İnen model **Kullan** ile etkin yapılır ve **Aktif** rozetini alır; **Sil** onay sorarak dosyayı kaldırır. Sunucunun başlatılması için [Ayarlar › Motor & Sunucu](#ayarlar) bölümüne bakın.

0.6.1 ve öncesindeki katalogda duran Turkcell-LLM-7b, OpenR1-Qwen-7B-Turkish, Qwen2.5-3B ve BitNet aynı ölçümde metni yeniden yazdığı, düşünme metnini çıktıya döktüğü ya da hiç yüklenemediği için **0.7.0'da katalogdan çıkarıldı**. Bu modellerden birini önceden indirdiyseniz dosyanız silinmez ve Katip onu kullanmaya devam eder; yalnızca katalog listesinde görünmez, bu yüzden uygulama içinden silinemez (dosyayı elle silersiniz). Küçük model kalmadı: denenen küçük modellerin hiçbiri metni bozmadan düzeltemedi. Ölçümün tamamı, örnekler ve ham yanıtlar: [Model ölçümü]({{ site.repo }}/blob/main/testler/model-olcumu/README.md).

**Başka bir model:** Model Merkezi'nin altındaki **HuggingFace'den İçe Aktar** bölümüne deponun kimliğini yazın (örnekteki biçimde: `TheBloke/Mistral-7B-GGUF`) ve **Ara**'ya basın. Depodaki GGUF dosyaları boyutlarıyla listelenir; istediğinizin yanındaki **İndir** onu kurar. Erişimi kısıtlı depolar için **Ayarlar › Gelişmiş**'teki **HuggingFace Token** alanına kendi erişim anahtarınızı yazıp kaydedin. Bu yolla kurduğunuz modelin metni nasıl düzelttiğini kendiniz denemelisiniz.

## Metin ve proje araçları

### Belgeyi açma ve kaydetme

Katip'in kendi belge biçimi `.kitap` paketidir. Paket metni, yorumları, hikâye özetini ve değişiklik geçmişini, ayrıca belgenin yazı tipini ve yazı boyutunu tek dosyada taşır.

- **Dosya › Aç...** (`Ctrl+O`) bir `.kitap` dosyası açar ([Dosya menüsü]({{ '/ekran/19-dosya-menusu.png' | relative_url }})).
- **Dosya › Kaydet** (`Ctrl+S`) belgeyi dosyasına yazar; belge henüz kaydedilmemişse yer ve ad sorar.
- **Dosya › Farklı kaydet...** (`Ctrl+Shift+S`) her zaman yer ve ad sorar.

Katip kendiliğinden kaydetmez. Kaydedilmemiş değişiklik olduğunu başlıktaki dosya adının yanındaki turuncu nokta gösterir. Değişiklikleri kaybettirecek her işten önce onay sorulur: pencereyi kapatırken ("Kaydetmeden çıkılsın mı?"), başka bir dosya açarken, örnek metni açarken, dosya içe aktarırken ve güncelleme kurulurken. **Vazgeç** derseniz belgeniz olduğu gibi kalır.

Metin paketin içinde HTML olarak durur (`content.html`); eski sürümlerle kaydedilmiş dosyalar da açılır. Aynı metin eski adla da yazıldığı için yeni sürümle kaydedilen dosyayı eski sürümler de açar; yalnız dipnot ve yabancı söz işaretlerini tanımazlar.

### İçe aktarma

**Dosya › İçe aktar (Word, InDesign, PDF, metin, görüntü)...** ya da dosyayı pencereye sürükleyip bırakmak, Word (.docx), InDesign/InCopy (.icml), PDF, düz metin (.txt, .md) ya da görüntü dosyasını yeni bir belge olarak açar; özgün dosyaya dokunulmaz, kaydederken .kitap olur. Bildirim kaç paragraf alındığını söyler. Katip'in dışa aktardığı her biçim (.docx, .icml, .txt) geri alınabilir.

- **Word ve InDesign:** başlıklar (1–6. düzey), kalın, italik, altı ve üstü çizili yazı, üst ve alt simge, hizalama (ortalı, sağa yaslı, iki yana yaslı), alıntılar, dipnotlar, yabancı söz işaretleri ve satır sonları gelir; izlenen değişikliklerde silinenler alınmaz. Dışa aktarırken eklenen heceleme tireleri geri alınırken atılır. Listeler dışa aktarılırken “•” ya da “1.” önekli paragraflara çevrildiği için geri alındığında da paragraf olarak gelir.
- **Yabancı söz:** InDesign dosyası yabancı sözün dilini taşımaz; söz işaretli gelir, dili “başka bir dil” olur. Word'de yabancı söz yalnızca Katip'in yazdığı biçimde (italik ve yazım denetimi kapalı) tanınır.
- **PDF:** yalnızca metin gelir: paragraf ve satır bölmeleri tahminîdir (satır sonunda bölünen kelimeler birleştirilir, sayfa numaraları atılır). Taranmış sayfalar ve görüntü dosyaları [metin tanıma](#metin-tanıma-ocr) ile okunur.
- Eski .doc biçimi desteklenmez; Word'de .docx olarak kaydedin. Belgedeki resimler, tablolar ve sayfa düzeni alınmaz.

### Dışa aktarma

**Dosya › Dışa aktar (Word, InDesign, metin)...** belgeyi Word (.docx), InDesign/InCopy (.icml) ya da düz metin (.txt) olarak kaydeder; tür, seçtiğiniz dosya uzantısından anlaşılır, uzantı yazmazsanız .docx olur. Yorumlar ve geçmiş aktarılmaz; .kitap dosyanız değişmez.

- Başlıklar, paragraflar, ortalanmış, sağa hizalı ve iki yana yaslı paragraflar, alıntılar, kalın, italik, altı ve üstü çizili yazı, üst ve alt simge ve satır sonları aktarılır.
- Dipnotlar Word'de ve InDesign'da gerçek dipnot olur; düz metinde `[1]` olarak gösterilip sona eklenir.
- Listeler paragraflara çevrilir: madde listesi “•”, numaralı liste “1.”, görev listesi “☑” ya da “☐” önekiyle; iç içe listeler girintilenir.
- Yatay çizgi ortalanmış `* * *` paragrafı, kod bloğu düz paragraf olur. Tablonun yapısı aktarılmaz, hücrelerindeki metin ayrı paragraflar olarak gider; resimler aktarılmaz.
- Word dosyası A4, 2,5 cm kenar boşluklu sayfayla açılır. Düz metinde paragraflar boş satırla ayrılır.

**Dışa aktarırken hecele:** aynı menüdeki bu seçenek (varsayılan olarak açık, tercih hatırlanır), Türkçe hece kurallarına göre kelimelerin hece sınırlarına yumuşak tire koyar. Yumuşak tire yalnızca kelime satır sonunda bölünürse görünür; böylece baskıda kelimeler hece sınırından bölünebilir. Altı harften kısa kelimeler, rakam içeren kelimeler, tamamı büyük harfli kısaltmalar, web ve e-posta adresleri hecelenmez; kesme işareti kelimeyi böler (*Ali'nin* → *Ali* ve *nin* ayrı ayrı), satır başında ya da sonunda tek harf kalacak sınır atlanır.

**InDesign'a aktarma:** .icml dosyası InDesign'da **Dosya › Yerleştir** (`Ctrl+D`) ile bir metin çerçevesine alınır. Her paragraf adlı bir paragraf stiliyle gelir: **Gövde**, **Başlık 1**–**Başlık 6**, **Alıntı**, **Dipnot**; kalın, italik ve yabancı sözler **Kalın**, **İtalik**, **Kalın İtalik**, **Yabancı** karakter stilleriyle. Belgenizde aynı adda stiller varsa metin onların görünümünü alır; yoksa stiller belgeye eklenir, görünümü bir kez düzenlemeniz yeter. Heceleme eklenmez (InDesign kendi heceler); yazı tipi ve sayfa düzeni InDesign'da belirlenir.

### Örnek metin

**Dosya › Örnek metin**, Ömer Seyfettin'in *Pembe İncili Kaftan* hikâyesinin ilk iki bölümünü (kamu malı) kaydedilmemiş yeni bir belge olarak açar. Araçları denemek için hazır bir metindir. Katip ilk kez açıldığında da bu metinle gelir; sonraki açılışlar boş sayfayla başlar.

### Metin tanıma (OCR)

Taranmış PDF'leri ve görüntü dosyalarını (.png, .jpg, .jpeg, .tif, .tiff, .bmp, .webp) düzenlenebilir metne çevirir. Her şey cihazda, işlemcide çalışır; sayfalar hiçbir yere gönderilmez. LLM ve `llama-server` gerekmez.

1. **Dosya › İçe aktar** ile dosyayı seçin ya da pencereye sürükleyin.
2. PDF'te taranmış sayfa varsa Katip sorar. Bütün sayfalar taranmışsa **Oku** deyin. Yalnızca bir bölümü taranmışsa **Metin tanımayla oku** o sayfaları da okur, **Yalnız metni al** yalnızca PDF'teki hazır metni açar. Metni olan sayfaların metni iki durumda da olduğu gibi alınır.
3. Türkçe modeli (4,3 MB) kurulu değilse indirme onayı istenir; bir kez iner. İlk açılış penceresinde seçtiyseniz kuruludur; **Ayarlar › Model Merkezi › Küçük modeller**'den de indirilir ya da silinir.
4. Okuma sürerken **Metin tanıma** penceresinde sayfa ilerlemesi görünür ve düzenleme kapalıdır. **Durdur** derseniz okunmakta olan sayfalar bitince durur, açık belgeniz değişmez.
5. Sonuç yeni bir belge olarak açılır; bildirim kaç sayfa okunduğunu, kaç otomatik düzeltme yapıldığını ve varsa okunamayan sayfaların numaralarını söyler. **Metni gözden geçirin.**

Çok sayfalı TIFF'in bütün sayfaları, açık kitap taramasında (iki sayfa yan yana) önce sol, sonra sağ sayfa okunur. Kalın, italik, başlık ve sayfa düzeni gelmez; paragraflar tahminîdir.

**Otomatik düzeltme:** okuma sırasında karışan Türkçe harfler, sözlükte olmayan kelimelerde ve tek bir karşılık varsa düzeltilir (*kizini* → *kızını*, *Ismail* → *İsmail*, *sükün* → *sükûn*). PDF'in kendi metnine dokunulmaz. Şapkalı *â* ve *î* şapkasız okunabilir (*Dîvan* → *Divan*); bunlar geri konmaz.

**Ne kadar doğru:** bilgisayarda üretilmiş iki sayfalık bir metnin dört hâlinde (temiz, farklı yazı tipi, tarama benzeri bozulma, düşük çözünürlük) karakterlerin %0,94'ü, kelimelerin %2,60'ı yanlış okundu; sayfa başına yaklaşık bir saniye sürdü (i7-6700). Bu sayfalar gerçek tarama değildir ve küçük bir denemedir: eğik, lekeli, soluk ya da eski baskılı sayfalarda sonuç daha kötü olabilir. El yazısı denenmedi.

## Ayarlar

Başlıktaki dişli düğmesi ya da yapay zekâ durum göstergesi **Ayarlar** penceresini açar. Beş sekmesi vardır. Model indirme, silme ve sunucuyu başlatma gibi işler hemen yapılır; **Motor & Sunucu**'daki **Motor Ayarları** ile **Gelişmiş** sekmesindeki token, yollar, sunucu parametreleri ve sistem prompt'u ise alttaki **Kaydet** düğmesine basınca yazılır. **Görünüm** ayarları anında uygulanır.

**Model Merkezi**

- **Küçük modeller:** dil araçlarının isteğe bağlı yedi modeli, her biri **İndir** ve **Sil** düğmesi, kuruluysa **Kurulu** rozeti ve boyutuyla: **GECTurk · Dil bilgisi denetimi**, **BERTurk · Cümleye göre eş anlamlı**, **Bilge-embedding-1B · Anlamsal arama**, **Kişi ve yer adları**, **Noktalama önerisi**, **Duygu akışı**, **Metin tanıma (OCR)**. Hepsi işlemcide çalışır, hiçbiri sohbet modeli gerektirmez; yalnızca Bilge `llama-server` kullanır. Silme onay ister; o sırada kullanılan model silinemez.
- **GGUF Model Kataloğu** ve **HuggingFace'den İçe Aktar:** yapay zekâ düzeltmenin sohbet modelleri ([Hangi model](#hangi-model)). Başlığın yanında indirilmiş model sayısı ve diskte kapladığı yer yazar.

**Motor & Sunucu**

- **LLM Sunucu Durumu:** **Çalışıyor**, **Model yükleniyor...** ya da **Durdurulmuş**, yanında sunucunun adresi. **Başlat** ve **Durdur** sunucuyu açıp kapatır; **Sunucu Logu** `llama-server`'ın çıktısını gösterir. Büyük modelin yüklenmesi bir dakikayı bulabilir; Katip sunucunun açılmasını üç dakika, bir düzeltme yanıtını on dakika bekler.
- Sunucu açılamazsa nedeni bir kutuda yazar: **Bellek yetersiz** (daha küçük bir model seçin), **Model yüklenemedi** (dosya bozuk ya da eksik olabilir; silip yeniden indirin), **Port kullanımda** (Gelişmiş sekmesinden başka bir port seçin ya da portu kullanan uygulamayı kapatın) ya da **Sunucu hatası**.
- **llama-server Kurulumu:** **Kurulu** ya da **Bulunamadı**. **llama-server İndir** sunucuyu indirip kurar; inmiş arşiv duruyorsa **Arşivi Aç** onu yeniden açar.
- **Motor Ayarları:** **Backend** (**Otomatik**, **CUDA**, **Vulkan**, **Metal**, **CPU**; başlangıçta Otomatik) ve **GPU Katmanları** (başlangıçta -1: bütün katmanlar ekran kartına verilir; 0 da aynı anlama gelir, pozitif bir sayı yalnızca o kadar katmanı verir). Ekran kartını kullanmamak için **Backend**'i **CPU** seçin. **Açılışta AI sunucusunu otomatik başlat** anahtarı başlangıçta açıktır: model ve sunucu kuruluysa Katip açılırken sunucuyu kendisi başlatır.

**Donanım:** **Donanım Profili** bilgisayarın belleğini (boş miktarıyla), işlemci çekirdek sayısını, önerilen backend'i, ekran kartını ve belleğini (yoksa "Yok (CPU modu)") ve platformu gösterir; **Yenile** bilgiyi tazeler. **Disk Kullanımı** indirilmiş modellerin sayısını ve toplam boyutunu yazar.

**Görünüm:** **Editör Yazı Tipi** altında **Yazı tipi** (**Sistem (Sans)**, **Inter**, **Serif (Georgia)**, **Times New Roman**, **Eş aralıklı (Mono)**) ve **Yazı boyutu** (10–48 piksel) seçilir; altındaki örnek cümle seçimi gösterir. **Varsayılana dön** ikisini de başlangıç değerine (Sistem, 16 piksel) getirir.

**Gelişmiş**

- **Güncellemeler:** **Açılışta denetle** anahtarı ve **Şimdi denetle** düğmesi; yeni sürüm bulunduğunda düğme o sürüme güncelleme düğmesine dönüşür. Yanında kullanılan sürüm yazar. Ayrıntı: [Kurulum](baslarken.md) sayfasının Güncellemeler bölümünde.
- **HuggingFace Token:** erişimi kısıtlı depolardan model indirmek için.
- **Yollar:** `llama-server` dosyasının ve kullanılan GGUF modelinin yolu. Elle indirdiğiniz bir sunucuyu ya da modeli buradan gösterebilirsiniz.
- **Sunucu Parametreleri:** **Host** (127.0.0.1), **Port** (8089), **Context** (4096) ve **Thread** (işlemci çekirdek sayınıza göre 1–8). Ayraç içindekiler başlangıç değerleridir.
- **Sistem Prompt'u:** düzeltme isteklerinde modele verilen yönerge; seçili kip ve hikâye özeti buna eklenir. Başlangıçtaki metin modele yalnızca düzeltilmiş metni döndürmesini, anlamı, uzunluğu ve yapıyı korumasını söyler. [Hangi model](#hangi-model) bölümündeki ölçümler bu metinle yapılmıştır.

## Klavye kısayolları

macOS'te `Ctrl` yerine `Cmd` kullanılır.

| Kısayol | İşlev |
|---------|-------|
| `Ctrl+O` / `Ctrl+S` / `Ctrl+Shift+S` | Aç / Kaydet / Farklı kaydet |
| `Ctrl+F` / `Ctrl+H` | Bul / Bul ve değiştir |
| `F7` | Dil panelini imleçteki kelimeyle aç |
| `Ctrl+B` / `Ctrl+I` / `Ctrl+U` | Kalın / İtalik / Altı çizili |
| `Ctrl+Shift+X` | Üstü çizili |
| `Ctrl+Shift+H` | Vurgulu |
| `Ctrl+Shift+L` / `Ctrl+Shift+E` / `Ctrl+Shift+R` | Sola hizala / Ortala / Sağa hizala |
| `Ctrl+Alt+1` / `Ctrl+Alt+2` | Başlık 1 / Başlık 2 |
| `Ctrl+Shift+8` | Madde listesi |
| `Ctrl+Alt+C` | Yorum ekle |
| `Ctrl+Alt+F` | Dipnot ekle |
| `Ctrl+Shift+I` | Yapay zekâ ile iyileştir (paragraf, seçili kip) |
| `Ctrl+Enter` / `Esc` | Etkin öneriyi onayla / reddet |
| `Ctrl+Shift+]` / `Ctrl+Shift+[` | Sonraki / önceki öneri |

Arama çubuğunda:

| Kısayol | İşlev |
|---------|-------|
| `Enter` / `Shift+Enter` | Sonraki / önceki eşleşme (arama kutusunda) |
| `Enter` | Geçerli eşleşmeyi değiştir (değiştirme kutusunda) |
| `Ctrl+Enter` | Tümünü değiştir (değiştirme kutusunda) |
| `Esc` | Çubuğu kapat |

Yorum yanıtı kutusunda `Ctrl+Enter` yanıtı gönderir.

Onay ve red kısayolları, bir pencere, menü ya da form alanı odaktayken çalışmaz. `F7`, Ayarlar ya da bir menü açıkken; `Ctrl+F` ve `Ctrl+H`, Ayarlar açıkken çalışmaz.

## Bilinen sınırlamalar

- macOS 13.3 (Ventura) öncesi desteklenmez; ayrıntı [Kurulum](baslarken.md#sistem-gereksinimleri) sayfasında.
- Yapay zekâ düzeltme, gerçek `llama-server` ve katalogdaki modellerle yalnızca **Düzelt** kipinde, 12 örnek paragrafta ve betikle ölçüldü ([Hangi model](#hangi-model)). **Kısalt**, **Akıcılaştır** ve **Resmileştir** kipleri, özet çıkarma ve tutarlılık taraması gerçek modelle ölçülmedi; otomatik testler sohbet modelinin yanıtlarını denetlemez.
- Tarz kuralları düz metin olarak aranır; çekimli biçimleri bulmaz. Profil dosyaları elle yazılır.
- Katip kendiliğinden kaydetmez; çökme ya da elektrik kesintisinde son kayıttan sonraki değişiklikler kaybolur.
- Uygulama yalnızca Windows x64'te çalıştırılıp denenmiştir; Windows arm64, macOS ve Linux paketleri derlenmiş, henüz doğrulanmamıştır.
- Öneri onaylanınca yalnızca değişen bölüm yeniden yazılır; o bölümün içindeki biçim, yorum işareti ve dipnot kaybolabilir, dışındakiler kalır. Paragrafında satır sonu ya da görsel olan yapay zekâ önerilerinde bütün paragraf düz metne döner. `.kitap` geçmişi yapısal değil, metin olarak saklanır.
- Editör okuması kurallarla çalışır: bazı devrik cümleleri kaçırır (*Koşarak indi merdivenlerden aşağı.*, soru ekiyle biten cümleler), olay sırasındaki mantık hatalarını göremez, kişi özelliklerinden yalnızca göz ve saç rengi, yaş ve boyu izler. Yabancı kelime listesindeki karşılık önerilerinin bir bölümü zayıftır; karar sizindir.
- InDesign'a aktarılan .icml dosyasının yapısı sınandı, ancak InDesign'da açılarak denenmedi. Dipnotlu .docx dosyaları LibreOffice'te denendi, Microsoft Word'de denenmedi.
- Bul ve değiştir paragraf sınırını aşan metni bulmaz; düzenli ifadede büyük/küçük harf eşlemesi Türkçe *I/ı*, *İ/i* çiftlerini gözetmez.
- Dışa aktarmada tablonun yapısı ve resimler gitmez; tablo hücrelerindeki metin paragraf olarak aktarılır. Araç çubuğunda tablo, resim, bağlantı ve görev listesi eklemek için düğme yoktur.
- Dil bilgisi denetimi bazı yanlışları kaçırır (ör. *farkettim*, *herşey*); bunların bir bölümünü yazım denetimi yakalar.
- Noktalama önerisi virgüllerin çoğunu kaçırır ve yazarın bilinçli tercihlerini de işaretleyebilir; virgül silmeyi hiç önermez.
- Kişi ve yer tanıma haber metniyle eğitilmiş bir modeldir: küçük harfle yazılan adları kaçırabilir, edebî metinde türü şaşırabilir. Konuşmacı yalnızca adıyla anıldığında bulunur; rollerle anılanlar (*ihtiyar*, *hâkim*) atanmaz, sıra değişimine göre atananlar tahmindir.
- Duygu akışı tahminî bir eğilimdir; tek paragrafın tonuna güvenilmemelidir. Sevinç, korku, öfke gibi duygular ayrılmaz.
- Anlam benzerliği, aynı konuyu işleyen ama ayrı sahneleri de benzer bulabilir; tekrar listesi aday listesidir.
- Yazım tutarlılığı yalnızca dört türü arar ve en çok 60 grup gösterir; hangi biçimin doğru olduğunu söylemez.
- Metin tanıma yalnızca bilgisayarda üretilmiş sayfalarla ölçüldü, gerçek taramalarla değil. Otomatik düzeltme, metinde bir kez geçen seyrek bir kelimeyi ya da yabancı bir adı yanlışlıkla değiştirebilir.
- Eş anlamlılar, bağlam modeli kurulu değilse sözlük sırasıyla gelir ve her zaman cümleye uymaz; model kuruluyken de ilk öneri her cümlede doğru değildir. Az bilinen kelimeler film alt yazısı sıklığına dayandığından bildik kelimeler de listeye girebilir.
- Biçimbilimde cümle bağlamına göre belirsizlik giderme yoktur. Birleşik adların iyelikli çekimi ile kısa çizgili ve şapkalı kelimelerin üretimi hatalı olabilir.
- Sözlük verisinde eş ve zıt anlam gürültüsü ve sezgisel deyim ile atasözü ayrımı vardır; ayrıntı [Veri kaynakları](kaynaklar.md) sayfasında.
- Uygulama çökerse `llama-server` süreci açık kalabilir; olağan kapanışta sonlandırılır.
