---
title: Kullanım
description: Katip'in dil paneli, metin çözümlemesi, yazım, dil bilgisi ve noktalama denetimi, kişiler ve yerler, duygu akışı, anlam benzerliği, yerel yapay zekâ düzeltme, .kitap paketleri, içe aktarma, taranmış sayfalar için metin tanıma (OCR), dışa aktarma ve klavye kısayolları.
---

# Kullanım

## Dil araçları: 1. nesil, LLM'siz

Sözlükler ve NLP ile çalışan bu araçlar internet ve model olmadan her zaman hazırdır. İstisnalar, küçük bir model indirmeyi gerektiren [dil bilgisi denetimi](#dil-bilgisi-denetimi), [noktalama önerisi](#noktalama-önerisi), [eş anlamlıların cümleye göre sıralanması](#cümleye-göre-eş-anlamlı), [kişiler ve yerler](#kişiler-ve-yerler), [duygu akışı](#duygu-akışı), [anlamsal arama](#anlamsal-arama), [anlam benzerliği](#anlam-benzerliği) ve [metin tanımadır](#metin-tanıma-ocr). Bu modellerin hiçbiri sohbet modeli (LLM) gerektirmez; hepsi ilk açılıştaki **Akıllı özellikleri indir** penceresinden birlikte ya da **Ayarlar › Model Merkezi › Küçük modeller**'den tek tek indirilir ([Kurulum](baslarken.md#sistem-gereksinimleri)).

- **Dil paneli (`F7`):** İmlecin üzerindeki kelime için tanımlar, eş ve zıt anlamlılar (tek tıkla metinde değiştirme), kök ve ekler, çekim tabloları, kelimeyi içeren deyim ve atasözleri, yazım kılavuzu notu.
- **Deyim ve atasözü araması:** Tam metin arama. Türkçe karakter yazmadan da bulur.
- **Yazım denetimi:** Hatalı kelimeler dalgalı çizgiyle işaretlenir. Sağ tık menüsü öneri verir; sık yapılan yanlışlar (*herkez* → *herkes*) listenin başında gelir. [Cümleye göre eş anlamlı](#cümleye-göre-eş-anlamlı) için kullanılan BERTurk modeli kuruluysa öneriler kelimenin geçtiği cümleye göre sıralanır ve en uygunu işaretlenir (260 yazım hatasıyla ölçüldü: doğru kelime 243 örneğin 161'inde değil 184'ünde ilk sırada geldi). Yabancı dil olarak işaretlenen sözler denetlenmez. Kelime aynı menüden sözlükte aranabilir ya da kişisel sözlüğe eklenebilir.
- **Kaynaklar:** Dil panelinin **Kaynaklar** sekmesi, sözlük verisinin kaynaklarını ve lisanslarını listeler.

### Metin çözümlemesi

**Dil paneli › Metin** sekmesindedir. Belgenin tamamını ya da yalnızca seçili bölümü inceler; listedeki bir ögeye tıklayınca metindeki yeri seçilir.

- **İstatistikler:** kelime, harf, cümle, farklı kavram, deyim, atasözü ve birleşik fiil sayısı; tahminî okuma süresi. Deyimler çekimli hâlleriyle de bulunur (*göz attılar* → **göz atmak**).
- **Okunabilirlik:** Ateşman puanı ve en zor cümleler.
- **Yakın tekrarlar:** birkaç cümle içinde yinelenen kelimeler. Eş anlamlıları metindeki ekleriyle önerilir (*bahçenin* → *bostanın*) ve tek tıkla değiştirilir.
- **Az bilinen kelimeler:** okurun bilmeyebileceği kelimeler, tanımlarıyla.
- **Yazım tutarlılığı:** aynı kelimenin metinde farklı yazılışları. Dört tür aranır: şapkalı ve şapkasız yazılış (*hâlâ* / *hala*), bitişik, ayrı ya da kısa çizgili yazılış (*birşey* / *bir şey*, *Kubbealtı* / *Kubbe altı*), özel adın kesmeli ve kesmesiz ekli yazılışı (*Ali'nin* varken *Alinin*) ve cümle ortasında hem büyük hem küçük harfle yazılış (*Paşa* / *paşa*; her iki biçim de en az iki kez geçmelidir). En sık biçim kalın gösterilir; bir biçime tıkladıkça geçişleri arasında gezinilir. Şapkasız yazılışı ayrı bir kelime olan (*hala*, *kar*, *adet*…) ya da ayrı yazılışı da doğru olan (*bugün* / *bu gün*) gruplarda "anlam farkı olabilir" notu çıkar; *de/da*, *ki*, *mi* gibi ayrı yazılınca başka kelime olanlar hiç karşılaştırılmaz. Bunlar yazım hatası değil tutarlılık uyarısıdır; hangisinin doğru olduğuna siz karar verirsiniz.
- **Üslup:** kelime çeşitliliği, edilgen cümle oranı, cümle ritmi, art arda aynı zamanla biten cümleler, art arda (en az üç) aynı kelimeyle başlayan cümleler, sık kullanılan bağlaç ve dolgu kelimeleri, köken dağılımı ve başlıklara göre bölüm karşılaştırması. Dolgu kelimeleri (*ve, ki, bir, gibi, çok, artık, sonra, şey, sanki, hemen*) binde sıklıkları genel kullanımın iki üç katını aştığında listelenir; 300 kelimeden kısa metinde ve beşten az geçişte uyarı verilmez.
- **Tekrarlanan kökler:** *ev, evden, evin* tek kök olarak sayılır.
- **ASCII → Türkçe:** Türkçe karakter olmadan yazılmış seçimi düzeltir (*cok guzel* → *çok güzel*); uygulamadan önce önizleme gösterir.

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
3. Metin sekmesinde ne aradığınızı bir cümleyle yazıp **Ara**'ya basın.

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

Yazım denetimi tek tek kelimelere bakar. Dil bilgisi denetimi ise cümlenin bütününe bakarak kural hatalarını bulur: *Bende geliyorum* → *Ben de*, *geliyormusun* → *geliyor musun*, *red etti* → *reddetti*.

1. **Ayarlar › Model Merkezi**'nden modeli indirin (GECTurk, 420 MB, bir kez). LLM ve `llama-server` gerekmez.
2. **Düzeltmeler** panelinde **Dil bilgisini denetle** düğmesine basın. Belgenin tamamı taranır; **Durdur** ile kesebilirsiniz.
3. Her bulguyu, kuralının açıklamasıyla birlikte tek tek onaylayın ya da reddedin. Siz onaylamadan metin değişmez; kalın ve italik yazı korunur.

**Ayrı yazılmış "-de/-da" ekini de ara** anahtarı, *Kitabım sen de kalmış* → *sende* türü hataları da arar. Doğru yazılmış *de/da*'yı da işaretleyebildiği için varsayılan olarak kapalıdır.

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

**Noktalamayı denetle** her zaman önce kuralları çalıştırır; bunun için model gerekmez. Kurallar yanlış yerde duran işaretleri arar:

- Türkçede olmayan iki nokta yan yana (`..`), üç noktanın bozuk yazılışları (`. . .`, `....`), `vb...` gibi üst üste binen işaretler.
- Yanlış yerdeki noktalı virgül: *dedi;* (iki nokta beklenen yer), *Bu yüzden;*, *geldiğinde;*, *geldiği için;* gibi bağlayıcı sözlerden sonra.
- İşaretten önce boşluk, işaretten sonra eksik boşluk (*geldi.O*), tırnak ve ayraç çevresindeki boşluklar.
- Yan yana gelmemesi gereken işaretler (`.!`, `,…`, `”.`) ve sıra hataları (`..!` yerine `!..`).

**Virgül kuralları** seçeneği açılırsa *ve, veya, yahut, ya da* bağlaçlarından önceki virgül gibi, yazım kılavuzunun virgül koymadığı yerler de gösterilir. Varsayılan olarak kapalıdır: bu yerlerin bir bölümü yazarın tercihidir. Aktarma cümlelerindeki ve ara sözlerdeki virgüllere dokunulmaz.

Kuralların bulduğu yere model ayrıca öneri eklemez. Denetim sürerken metni düzenleyebilir, önerileri onaylayabilirsiniz; reddettiğiniz öneri aynı oturumda yeniden çıkmaz. Kod blokları denetlenmez.

### Editör okuması

Dil panelinin **Editör** sekmesi, bir editörün metne baktığı beş aşamayı bir araya getirir. LLM gerektirmez; metin değiştikçe kendiliğinden yenilenir. Üstteki **Hedef okur** seçimi (ilk okuma, çocuk, genç, yetişkin) 4. aşamanın ölçütünü belirler. Her bulguya tıklayınca metindeki yerine gidilir.

1. **Noktalama ve dil bilgisi:** iki denetimi buradan başlatır, açık öneri sayısını gösterir.
2. **Editoryal değerlendirme:**
   - *Devrik cümleler:* yüklemi sonda olmayan anlatı cümleleri ve oranı. Konuşmalar sayılmaz.
   - *Kip tutarsızlığı:* anlatının baskın zamanı bulunur (ör. geçmiş, *-di*); ondan sapan cümleler, aynı cümlede *-di* ile *-iyor* karışması ve üçüncü kişi anlatıda birinci kişiye geçiş gösterilir.
   - *Yarım kalanlar:* kapanmamış tırnak ya da ayraç, sonu işaretsiz biten paragraf, bağlaçla biten cümle, metinde unutulmuş notlar (*TODO*, *???*, köşeli ayraç içi not).
3. **Hikâye tutarlılığı:** kişi/yer modeli kuruluysa her kişinin metinde söylenen göz rengi, saç rengi, yaşı ve boyu toplanır; birbirini tutmayanlar (bir bölümde mavi, ötekinde yeşil göz; geriye giden yaş) işaretlenir. Zaman ifadeleri (*ertesi gün*, *üç yıl sonra*) sırasıyla listelenir. Ad yazımındaki tutarsızlıklar için [Kişiler ve yerler](#kişiler-ve-yerler) sekmesine bakın.
4. **Seviye uygunluğu:** hedef okura yabancı kalabilecek kelimeler (eskimiş, argo, halk ağzı, alan terimi ya da seyrek kullanılan) sözlük tanımı ve varsa daha tanıdık bir karşılığıyla; okur için uzun cümleler.
5. **Üslup birliği:** bölümler ortalama cümle uzunluğu, konuşma oranı, devrik cümle oranı, kelime çeşitliliği, okunabilirlik, edilgen oranı, anlatıcı ve zaman bakımından karşılaştırılır; ötekilerden belirgin biçimde ayrılan bölüm gösterilir.

Ölçüm: içine bilerek hata konmuş iki metinde 14 devrik cümlenin 12'si, kip karışmalarının ve beş tür yarım kalmış yerin tamamı, üç kişi özelliği çelişkisi bulundu; hatasız yazılmış denetim metninde yanlış uyarı çıkmadı. Sekiz Ömer Seyfettin hikâyesi ve Pembe İncili Kaftan'da (8.000 kelimeyi aşkın) bir devrik cümle ve dört kip sapması işaretlendi; dördü de yazarın bilerek şimdiki zamana geçtiği cümlelerdi.

Olayların mantık sırası, bir kişinin bilmemesi gereken bir şeyi bilmesi gibi anlam gerektiren tutarsızlıklar kurallarla bulunamaz; 3. aşama yalnızca metinde açıkça yazılmış özellikleri ve zaman ifadelerini toplar.

### Kişiler ve yerler

**Dil paneli › Metin** sekmesindeki **Kişiler ve yerler** bölümü, metindeki kişi, yer ve kurum adlarını çıkarır. Model: [akdeniz27/bert-base-turkish-cased-ner](https://huggingface.co/akdeniz27/bert-base-turkish-cased-ner) (420 MB, BERTurk tabanlı, haber metniyle eğitilmiş); Model Merkezi'nden ya da ilk açılış penceresinden indirilir.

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

**Dil paneli › Metin** sekmesindeki **Duygu akışı**, paragrafların olumlu/olumsuz tonunu tahmin eder ve kitap boyunca nasıl değiştiğini çizer. Model: [emrecan/bert-base-turkish-cased-allnli_tr](https://huggingface.co/emrecan/bert-base-turkish-cased-allnli_tr) (422 MB, BERTurk tabanlı bir doğal dil çıkarımı modeli); Model Merkezi'nden ya da ilk açılış penceresinden indirilir.

1. **Duygu akışını çıkar** düğmesine basın.
2. Grafik, paragraf tonlarının (-1 olumsuz … +1 olumlu) kelime sayısına göre ağırlıklı kayan ortalamasını gösterir; pencere paragrafların yaklaşık %5'idir (en az 5 paragraf). Kesikli çizgiler bölüm başlarıdır. Grafiğe tıklayınca o noktadaki paragraf seçilir.
3. Altında en olumlu ve en olumsuz üç paragraf listelenir.

Ton, sıfır atışla hesaplanır: model her paragrafın *Bu metin olumlu bir duygu içerir.* ve *Bu metin olumsuz bir duygu içerir.* önermelerini ne ölçüde doğruladığını söyler; ton ikisinin farkıdır. Ürün yorumuyla eğitilmiş duygu modelleri anlatı cümlelerinin hemen hepsini "nötr" saydığı için bu yol seçildi. Dört kelimeden kısa paragraflar (*— Evet.*) atlanır; uzun paragrafların yalnızca başı değerlendirilir. Sevinç, üzüntü, korku, öfke ayrımı yapılmaz.

Sonuç tahminî bir eğilimdir; model edebî metin için eğitilmedi. Tek tek paragraflara güvenmeyin, genel akışa bakın.

Kişiler ve yerler ile duygu akışında ilk çalıştırma kitabın uzunluğuna göre uzun sürebilir. Paragraf sonuçları önbelleğe alınır; sonraki çalıştırmalarda yalnızca değişen paragraflar işlenir. Metin değişince bölüm, sonuçların eskimiş olabileceğini söyler ve **Yenile** önerir.

## Yapay zekâ düzeltme: 2. nesil, yerel LLM

İsteğe bağlıdır; sözlük ve NLP araçlarının üstüne eklenir. Cihazda çalışan `llama-server` ve bir GGUF modeliyle paragraf ya da seçim bazında çalışır. Dört kip vardır: **Düzelt**, **Kısalt**, **Akıcılaştır**, **Resmileştir**. Sonuç akış olarak önizlenir ve iptal edilebilir.

Değişiklikler kelime bazlı fark olarak gösterilir. Her öneriyi onaylar ya da reddedersiniz. **Toplu tarama** ve **düzeltme paneli** aynı akışı değişiklik bloğu bazında sunar.

### Hangi model

**Ayarlar › Model Merkezi**'ndeki katalogda iki model vardır; ikisi de Katip'in kendi düzeltme isteğiyle, 12 örnek paragrafta denenmiştir:

| Model | Dosya | Bellek | Ölçümde |
|---|---|---|---|
| **Gemma 4 12B** | 7 GB | 16 GB | 30 hatanın 30'unu düzeltti; 12 örneğin 2'sinde metne gereksiz dokundu. Yavaştır: kısa bir paragraf işlemcide yaklaşık yarım dakika sürer |
| **Trendyol-LLM-8B-T1** | 5 GB | 8 GB | 30 hatanın 18'ini düzeltti; hatasız metinlere dokunmadı, 5 örnekte anlamı etkileyen küçük değişiklik yaptı |

Katip belleğinize göre birini önerir (14 GB'ın altında Trendyol, üstünde Gemma). İkisi de hata yapabilir: Gemma hatasız bir metinde *divanhanede*'yi *divanda* yaptı, Trendyol *yanlız*'ı *yanlış* diye düzeltti. Önerileri okumadan toplu onaylamayın.

0.6.1 ve öncesindeki katalogda duran Turkcell-LLM-7b, OpenR1-Qwen-7B-Turkish, Qwen2.5-3B ve BitNet aynı ölçümde metni yeniden yazdığı, düşünme metnini çıktıya döktüğü ya da hiç yüklenemediği için **0.7.0'da katalogdan çıkarıldı**. Bu modellerden birini önceden indirdiyseniz dosyanız silinmez ve Katip onu kullanmaya devam eder; yalnızca katalog listesinde görünmez, bu yüzden uygulama içinden silinemez (dosyayı elle silersiniz). Küçük model kalmadı: denenen küçük modellerin hiçbiri metni bozmadan düzeltemedi. Trendyol 8 GB bellek için önerilir; yaklaşık 6 GB'ın altında Katip "Sığmaz" der ve indirmeyi kapatır. Başka bir GGUF modelini Model Merkezi'ndeki Hugging Face içe aktarmasıyla kurabilirsiniz. Ölçümün tamamı, örnekler ve ham yanıtlar: [Model ölçümü]({{ site.repo }}/blob/main/testler/model-olcumu/README.md).

## Metin ve proje araçları

- **Hikâye özeti** ve tutarlılık taraması.
- **İçe aktarma:** **Dosya › İçe aktar** ya da dosyayı pencereye sürükleyip bırakmak, Word (.docx), InDesign/InCopy (.icml), PDF, düz metin (.txt, .md) ya da görüntü dosyasını yeni bir belge olarak açar; özgün dosyaya dokunulmaz, kaydederken .kitap olur. Katip'in dışa aktardığı her biçim (.docx, .icml, .txt) geri alınabilir. Word ve InDesign dosyalarından başlıklar (1–6. düzey), kalın, italik, altı ve üstü çizili yazı, üst ve alt simge, hizalama (ortalı, sağa yaslı, iki yana yaslı), alıntılar, dipnotlar, yabancı söz işaretleri ve satır sonları gelir; izlenen değişikliklerde silinenler alınmaz. Dışa aktarırken eklenen heceleme tireleri geri alınırken atılır. Listeler dışa aktarılırken “•” ya da “1.” önekli paragraflara çevrildiği için geri alındığında da paragraf olarak gelir. InDesign dosyası yabancı sözün dilini taşımaz; söz işaretli gelir, dili “başka bir dil” olur. Word'de yabancı söz yalnızca Katip'in yazdığı biçimde (italik ve yazım denetimi kapalı) tanınır. PDF'ten yalnızca metin gelir: paragraf ve satır bölmeleri tahminîdir (satır sonunda bölünen kelimeler birleştirilir, sayfa numaraları atılır); taranmış sayfalar ve görüntü dosyaları [metin tanıma](#metin-tanıma-ocr) ile okunur. Eski .doc biçimi desteklenmez; Word'de .docx olarak kaydedin. Belgedeki resimler, tablolar ve sayfa düzeni alınmaz.
- **`.tarz` dosyaları:** Yayınevi kural profilleri.
- **`.kitap` paketleri:** Metin, yorumlar, özet ve geçmiş tek dosyada açılır ve kaydedilir. Metin paketin içinde HTML olarak durur (`content.html`); eski sürümlerle kaydedilmiş dosyalar da açılır. Aynı metin eski adla da yazıldığı için 0.6.0 dosyasını eski sürümler de açar; yalnız dipnot ve yabancı söz işaretlerini tanımazlar.
- **Bul ve değiştir** (`Ctrl+F`, `Ctrl+H`): eşleşmeler metinde vurgulanır, sayısı gösterilir; `Enter` sonrakine, `Shift+Enter` öncekine gider. Üç arama türü vardır:
  - *Metin:* yazdığınızı arar. Büyük/küçük harf ayrımı Türkçeye göredir (*ISSIZ* ile *ıssız*, *İSTANBUL* ile *istanbul* eşleşir); **Aa** ayrımı açar, **tam kelime** yalnızca ayrı kelime olarak geçenleri bulur.
  - *Çekimleriyle:* kelimenin bütün çekimlerini bulur (*ev* → *evler, evimizin, evde*; *gelmek* → *geldi, gelecekti*). Değiştirirken yeni kelime her eşleşmenin ekleriyle çekimlenir (*evlerimizde* → *konutlarımızda*).
  - *Düzenli ifade:* `\d+`, `(\p{L}+)ler` gibi kalıplar; değiştirmede `$1`, `$2`, `$&`.
  - **seçimde** yalnızca o an seçili bölümde arar. **Değiştir** geçerli eşleşmeyi, **Tümünü** hepsini tek adımda değiştirir; `Ctrl+Z` ile tek seferde geri alınır. Arama paragraf sınırını aşmaz.
- **Dipnot** (`Ctrl+Alt+F` ya da araç çubuğundaki düğme): imlecin olduğu yere numara konur, metni sayfanın altındaki listede yazılır. Numaralar kendiliğinden sıralanır; listedeki numaraya tıklamak metindeki yerine, metindeki numaraya tıklamak listeye götürür. Dipnot metni sayıma ve dil denetimlerine girmez.
- **Yabancı dildeki söz:** sözü seçip araç çubuğundaki dil düğmesinden dilini seçin. Söz italik görünür, yazım denetimi ona bakmaz; Word'e dil bilgisiyle, InDesign'a **Yabancı** karakter stiliyle gider.
- **Dışa aktarma:** **Dosya › Dışa aktar (Word, InDesign, metin)...** belgeyi Word (.docx), InDesign/InCopy (.icml) ya da düz metin (.txt) olarak kaydeder; tür, seçtiğiniz dosya uzantısından anlaşılır. Dipnotlar Word'de ve InDesign'da gerçek dipnot olur; düz metinde `[1]` olarak gösterilip sona eklenir. Alıntılar, sağa hizalı ve iki yana yaslı paragraflar, üst ve alt simge de aktarılır. Başlıklar, paragraflar, ortalanmış paragraflar, kalın, italik, altı ve üstü çizili yazı ve satır sonları aktarılır; Word dosyası A4, 2,5 cm kenar boşluklu sayfayla açılır. Düz metinde paragraflar boş satırla ayrılır. Yorumlar ve geçmiş aktarılmaz; .kitap dosyanız değişmez.
- **Dışa aktarırken hecele:** aynı menüdeki bu seçenek (varsayılan olarak açık, tercih hatırlanır), Türkçe hece kurallarına göre kelimelerin hece sınırlarına yumuşak tire koyar. Yumuşak tire yalnızca kelime satır sonunda bölünürse görünür; böylece baskıda kelimeler hece sınırından bölünebilir. Altı harften kısa kelimeler, rakam içeren kelimeler, tamamı büyük harfli kısaltmalar, web ve e-posta adresleri hecelenmez; kesme işareti kelimeyi böler (*Ali'nin* → *Ali* ve *nin* ayrı ayrı), satır başında ya da sonunda tek harf kalacak sınır atlanır.
- **InDesign'a aktarma:** .icml dosyası InDesign'da **Dosya › Yerleştir** (`Ctrl+D`) ile bir metin çerçevesine alınır. Her paragraf adlı bir paragraf stiliyle gelir: **Gövde**, **Başlık 1**–**Başlık 6**, **Alıntı**, **Dipnot**; kalın, italik ve yabancı sözler **Kalın**, **İtalik**, **Kalın İtalik**, **Yabancı** karakter stilleriyle. Belgenizde aynı adda stiller varsa metin onların görünümünü alır; yoksa stiller belgeye eklenir, görünümü bir kez düzenlemeniz yeter. Heceleme eklenmez (InDesign kendi heceler); yazı tipi ve sayfa düzeni InDesign'da belirlenir.
- **Örnek metin:** **Dosya › Örnek metin**, Ömer Seyfettin'in *Pembe İncili Kaftan* hikâyesinin ilk iki bölümünü (kamu malı) yeni bir belge olarak açar. Araçları denemek için hazır bir metindir.
- **Yorumlar**, gece ve gündüz modu, ilk açılışta akıllı özellikleri indirme penceresi ve model kataloğu.

### Metin tanıma (OCR)

Taranmış PDF'leri ve görüntü dosyalarını (.png, .jpg, .jpeg, .tif, .tiff, .bmp, .webp) düzenlenebilir metne çevirir. Her şey cihazda, işlemcide çalışır; sayfalar hiçbir yere gönderilmez. LLM ve `llama-server` gerekmez.

1. **Dosya › İçe aktar** ile dosyayı seçin ya da pencereye sürükleyin.
2. PDF'te taranmış sayfa varsa Katip sorar. Bütün sayfalar taranmışsa **Oku** deyin. Yalnızca bir bölümü taranmışsa **Metin tanımayla oku** o sayfaları da okur, **Yalnız metni al** yalnızca PDF'teki hazır metni açar. Metni olan sayfaların metni iki durumda da olduğu gibi alınır.
3. Türkçe modeli (4,3 MB) kurulu değilse indirme onayı istenir; bir kez iner. İlk açılış penceresinde seçtiyseniz kuruludur; **Ayarlar › Model Merkezi › Küçük modeller**'den de indirilir ya da silinir.
4. Okuma sürerken sayfa ilerlemesi görünür ve düzenleme kapalıdır. **Durdur** derseniz okunmakta olan sayfalar bitince durur, açık belgeniz değişmez.
5. Sonuç yeni bir belge olarak açılır; bildirim kaç sayfa okunduğunu, kaç otomatik düzeltme yapıldığını ve varsa okunamayan sayfaların numaralarını söyler. **Metni gözden geçirin.**

Çok sayfalı TIFF'in bütün sayfaları, açık kitap taramasında (iki sayfa yan yana) önce sol, sonra sağ sayfa okunur. Kalın, italik, başlık ve sayfa düzeni gelmez; paragraflar tahminîdir.

**Otomatik düzeltme:** okuma sırasında karışan Türkçe harfler, sözlükte olmayan kelimelerde ve tek bir karşılık varsa düzeltilir (*kizini* → *kızını*, *Ismail* → *İsmail*, *sükün* → *sükûn*). PDF'in kendi metnine dokunulmaz. Şapkalı *â* ve *î* şapkasız okunabilir (*Dîvan* → *Divan*); bunlar geri konmaz.

**Ne kadar doğru:** bilgisayarda üretilmiş iki sayfalık bir metnin dört hâlinde (temiz, farklı yazı tipi, tarama benzeri bozulma, düşük çözünürlük) karakterlerin %0,94'ü, kelimelerin %2,60'ı yanlış okundu; sayfa başına yaklaşık bir saniye sürdü (i7-6700). Bu sayfalar gerçek tarama değildir ve küçük bir denemedir: eğik, lekeli, soluk ya da eski baskılı sayfalarda sonuç daha kötü olabilir. El yazısı denenmedi.

## Klavye kısayolları

| Kısayol | İşlev |
|---------|-------|
| `Ctrl+Shift+I` | Yapay zekâ ile iyileştir (paragraf) |
| `Ctrl+Enter` / `Esc` | Etkin öneriyi onayla / reddet |
| `Ctrl+Shift+]` / `Ctrl+Shift+[` | Sonraki / önceki öneri |
| `F7` | Dil panelini imleçteki kelimeyle aç |
| `Ctrl+O` / `Ctrl+S` / `Ctrl+Shift+S` | Aç / Kaydet / Farklı kaydet |
| `Ctrl+F` / `Ctrl+H` | Bul / Bul ve değiştir |
| `Ctrl+Alt+F` | Dipnot ekle |
| `Ctrl+Alt+C` | Yorum ekle |
| `Ctrl+Shift+X` | Üstü çizili |

Onay ve red kısayolları, bir pencere, menü ya da form alanı odaktayken çalışmaz.

## Bilinen sınırlamalar

- macOS 13.3 (Ventura) öncesi desteklenmez; ayrıntı [Kurulum](baslarken.md#sistem-gereksinimleri) sayfasında.
- Gerçek `llama-server` ve modelle uçtan uca çalışma bu sürümde denenmedi; testler sahte sunucu kullanır.
- Uygulama yalnızca Windows x64'te çalıştırılıp denenmiştir; Windows arm64, macOS ve Linux paketleri derlenmiş, henüz doğrulanmamıştır.
- Öneri onaylanınca yalnızca değişen bölüm yeniden yazılır; o bölümün içindeki biçim, yorum işareti ve dipnot kaybolabilir, dışındakiler kalır. Paragrafında satır sonu ya da görsel olan yapay zekâ önerilerinde bütün paragraf düz metne döner. `.kitap` geçmişi yapısal değil, metin olarak saklanır.
- Editör okuması kurallarla çalışır: bazı devrik cümleleri kaçırır (*Koşarak indi merdivenlerden aşağı.*, soru ekiyle biten cümleler), olay sırasındaki mantık hatalarını göremez, kişi özelliklerinden yalnızca göz ve saç rengi, yaş ve boyu izler. Yabancı kelime listesindeki karşılık önerilerinin bir bölümü zayıftır; karar sizindir.
- InDesign'a aktarılan .icml dosyasının yapısı sınandı, ancak InDesign'da açılarak denenmedi. Dipnotlu .docx dosyaları LibreOffice'te denendi, Microsoft Word'de denenmedi.
- Bul ve değiştir paragraf sınırını aşan metni bulmaz; düzenli ifadede büyük/küçük harf eşlemesi Türkçe *I/ı*, *İ/i* çiftlerini gözetmez. Tablo ve resimler dışa aktarılmaz.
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
