---
title: Kullanım
description: Katip'in dil paneli, metin çözümlemesi, yazım ve dil bilgisi denetimi, yerel yapay zekâ düzeltme, .kitap paketleri ve klavye kısayolları.
---

# Kullanım

## Dil araçları: 1. nesil, LLM'siz

Sözlükler ve NLP ile çalışan bu araçlar internet ve model olmadan her zaman hazırdır. İstisnalar, küçük bir model indirmeyi gerektiren [dil bilgisi denetimi](#dil-bilgisi-denetimi) ve [eş anlamlıların cümleye göre sıralanmasıdır](#cümleye-göre-eş-anlamlı).

- **Dil paneli (`F7`):** İmlecin üzerindeki kelime için tanımlar, eş ve zıt anlamlılar (tek tıkla metinde değiştirme), kök ve ekler, çekim tabloları, kelimeyi içeren deyim ve atasözleri, yazım kılavuzu notu.
- **Deyim ve atasözü araması:** Tam metin arama. Türkçe karakter yazmadan da bulur.
- **Yazım denetimi:** Hatalı kelimeler dalgalı çizgiyle işaretlenir. Sağ tık menüsü öneri verir; sık yapılan yanlışlar (*herkez* → *herkes*) listenin başında gelir. Kelime aynı menüden sözlükte aranabilir ya da kişisel sözlüğe eklenebilir.
- **Kaynaklar:** Dil panelinin **Kaynaklar** sekmesi, sözlük verisinin kaynaklarını ve lisanslarını listeler.

### Metin çözümlemesi

**Dil paneli › Metin** sekmesindedir. Belgenin tamamını ya da yalnızca seçili bölümü inceler; listedeki bir ögeye tıklayınca metindeki yeri seçilir.

- **İstatistikler:** kelime, harf, cümle, farklı kavram, deyim, atasözü ve birleşik fiil sayısı; tahminî okuma süresi. Deyimler çekimli hâlleriyle de bulunur (*göz attılar* → **göz atmak**).
- **Okunabilirlik:** Ateşman puanı ve en zor cümleler.
- **Yakın tekrarlar:** birkaç cümle içinde yinelenen kelimeler. Eş anlamlıları metindeki ekleriyle önerilir (*bahçenin* → *bostanın*) ve tek tıkla değiştirilir.
- **Az bilinen kelimeler:** okurun bilmeyebileceği kelimeler, tanımlarıyla.
- **Üslup:** kelime çeşitliliği, edilgen cümle oranı, cümle ritmi, art arda aynı zamanla biten cümleler, köken dağılımı ve başlıklara göre bölüm karşılaştırması.
- **Tekrarlanan kökler:** *ev, evden, evin* tek kök olarak sayılır.
- **ASCII → Türkçe:** Türkçe karakter olmadan yazılmış seçimi düzeltir (*cok guzel* → *çok güzel*); uygulamadan önce önizleme gösterir.

### Cümleye göre eş anlamlı

*(Sonraki sürümde; 0.3.0'da yok.)* Sözlükteki eş anlamlılar kelimenin bütün anlamlarını kapsar: *ağır* için *ciddi*, *kilolu* ve *yavaş* aynı listededir. Bağlam modeli kuruluysa Dil paneli bu listeyi imlecin bulunduğu cümleye göre sıralar: *Yaşlı adam ağır adımlarla yürüyordu* cümlesinde *yavaş* başa gelir, *Hastanın durumu çok ağır* cümlesinde *ciddi*.

1. **Ayarlar › Model Merkezi**'nden **BERTurk** modelini indirin (424 MB, bir kez). LLM ve `llama-server` gerekmez.
2. Metinde bir kelimenin üzerine gelin. Dil panelindeki **Eş anlamlılar** cümleye en iyi oturandan başlayarak sıralanır.
3. Kelime çekimliyse öneriler de aynı eklerle gelir (*fakirler* → *yoksullar*); değiştir simgesi bu biçimi koyar.

**Yakın tekrarlar** bölümündeki öneriler de aynı yolla, o cümleye en iyi oturan eş anlamlılardan seçilir.

Model sözlüğe yeni kelime eklemez, yalnızca sözlüğün önerilerini sıralar; ilgisiz öneriler listeden çıkmaz, sona iner. 60 cümlelik denemede ilk öneri 46 cümlede cümleye uygundu; sözlük sırasında bu sayı 18'di. Sıralama cümle başına yaklaşık üç saniyenin onda biri sürer. Ölçüm ayrıntısı: [katip-dilbilgisi]({{ site.repo }}/blob/main/crates/katip-dilbilgisi/README.md).

### Anlamsal arama

*(Sonraki sürümde; 0.3.0'da yok.)* **Dil paneli › Metin** sekmesinin başındaki **Anlamsal arama**, metni kelimeye göre değil anlama göre arar. *Kitap okuyarak vakit geçiren varlıklı biri* diye aradığınızda, bu kelimeler hiç geçmese de *Biraz zengindir. Vaktini okumakla geçirir.* paragrafı bulunur. Sonuca tıklayınca paragraf metinde seçilir.

1. **Ayarlar › Motor & Sunucu**'dan `llama-server`'ı indirin (yapay zekâ düzeltme kurulduysa zaten vardır). Sohbet modeli gerekmez.
2. **Ayarlar › Model Merkezi**'nden **Bilge-embedding-1B** modelini indirin (793 MB, bir kez).
3. Metin sekmesinde ne aradığınızı bir cümleyle yazıp **Ara**'ya basın.

İlk aramada her paragraf bir kez işlenir; bu, kitabın uzunluğuna ve bilgisayara göre uzun sürebilir (4 çekirdekli bir işlemcide saniyede ~100 token, 100 bin kelimelik bir kitap için yarım saat kadar). İşlenen paragraflar diske kaydedilir; sonraki aramalarda yalnızca değişen paragraflar işlenir ve arama bir saniyenin altında sonuç verir. Dört kelimeden kısa paragraflar (*— Evet.*) aranmaz.

Model, `llama-server`'la ayrı bir süreçte çalışır ve on dakika kullanılmayınca kapatılır (~1 GB bellek). Pembe İncili Kaftan üzerinde, metindeki kelimeleri kullanmadan yazılmış 8 sorgunun 6'sında aranan paragraf ilk sırada, 8'inde ilk üçteydi; kelime eşleşmesiyle bu sayılar 4 ve 6'ydı. Küçük bir deneme olduğu için yön gösterir, kesin bir ölçüm değildir.

Bilge ile geliştirilmiştir: model TÜBİTAK BİLGEM'in [Bilge-embedding-1B](https://huggingface.co/BILGEM-AI/Bilge-embedding-1B)'sidir ([lisans](https://bilge.gov.tr/license)).

### Dil bilgisi denetimi

Yazım denetimi tek tek kelimelere bakar. Dil bilgisi denetimi ise cümlenin bütününe bakarak kural hatalarını bulur: *Bende geliyorum* → *Ben de*, *geliyormusun* → *geliyor musun*, *red etti* → *reddetti*.

1. **Ayarlar › Model Merkezi**'nden modeli indirin (GECTurk, 420 MB, bir kez). LLM ve `llama-server` gerekmez.
2. **Düzeltmeler** panelinde **Dil bilgisini denetle** düğmesine basın. Belgenin tamamı taranır; **Durdur** ile kesebilirsiniz.
3. Her bulguyu, kuralının açıklamasıyla birlikte tek tek onaylayın ya da reddedin. Siz onaylamadan metin değişmez; kalın ve italik yazı korunur.

**Ayrı yazılmış "-de/-da" ekini de ara** anahtarı, *Kitabım sen de kalmış* → *sende* türü hataları da arar. Doğru yazılmış *de/da*'yı da işaretleyebildiği için varsayılan olarak kapalıdır.

Denetim her hatayı bulmaz. Elle yazılmış 36 hatalı cümlenin 27'sini düzeltti, 24 doğru cümlede yanlış alarm vermedi; 1.000 edebî cümlenin 2'sini yersiz işaretledi (anahtar kapalıyken). Denendiği bilgisayarda 150 paragraf yaklaşık 25 saniye sürdü. Bütün ölçümler: [katip-dilbilgisi]({{ site.repo }}/blob/main/crates/katip-dilbilgisi/README.md).

## Yapay zekâ düzeltme: 2. nesil, yerel LLM

İsteğe bağlıdır; sözlük ve NLP araçlarının üstüne eklenir. Cihazda çalışan `llama-server` ve bir GGUF modeliyle paragraf ya da seçim bazında çalışır. Dört kip vardır: **Düzelt**, **Kısalt**, **Akıcılaştır**, **Resmileştir**. Sonuç akış olarak önizlenir ve iptal edilebilir.

Değişiklikler kelime bazlı fark olarak gösterilir. Her öneriyi onaylar ya da reddedersiniz. **Toplu tarama** ve **düzeltme paneli** aynı akışı değişiklik bloğu bazında sunar.

## Metin ve proje araçları

- **Hikâye özeti** ve tutarlılık taraması.
- **İçe aktarma:** **Dosya › İçe aktar** ya da dosyayı pencereye sürükleyip bırakmak, Word (.docx), PDF ve düz metin (.txt, .md) dosyasını yeni bir belge olarak açar; özgün dosyaya dokunulmaz, kaydederken .kitap olur. Word'den başlıklar, kalın, italik, altı ve üstü çizili yazı, ortalanmış paragraflar ve satır sonları gelir; izlenen değişikliklerde silinenler alınmaz. PDF'ten yalnızca metin gelir: paragraf ve satır bölmeleri tahminîdir (satır sonunda bölünen kelimeler birleştirilir, sayfa numaraları atılır), taranmış PDF'ler okunamaz. Eski .doc biçimi desteklenmez; Word'de .docx olarak kaydedin. Görüntüler, tablolar, dipnotlar ve sayfa düzeni alınmaz. *(Sonraki sürümde; 0.3.0'da yok.)*
- **`.tarz` dosyaları:** Yayınevi kural profilleri.
- **`.kitap` paketleri:** Metin, yorumlar, özet ve geçmiş tek dosyada açılır ve kaydedilir.
- **Örnek metin:** **Dosya › Örnek metin**, Ömer Seyfettin'in *Pembe İncili Kaftan* hikâyesinin ilk iki bölümünü (kamu malı) yeni bir belge olarak açar. Araçları denemek için hazır bir metindir. *(Sonraki sürümde; 0.3.0'da yok.)*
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
- Yapay zekâ önerisi onaylanınca zengin biçimlendirme düz metne döner (dil bilgisi önerilerinde korunur); `.kitap` geçmişi yapısal değil, metin olarak saklanır.
- Dil bilgisi denetimi bazı yanlışları kaçırır (ör. *farkettim*, *herşey*); bunların bir bölümünü yazım denetimi yakalar.
- Eş anlamlılar, bağlam modeli kurulu değilse sözlük sırasıyla gelir ve her zaman cümleye uymaz; model kuruluyken de ilk öneri her cümlede doğru değildir. Az bilinen kelimeler film alt yazısı sıklığına dayandığından bildik kelimeler de listeye girebilir.
- Biçimbilimde cümle bağlamına göre belirsizlik giderme yoktur. Birleşik adların iyelikli çekimi ile kısa çizgili ve şapkalı kelimelerin üretimi hatalı olabilir.
- Sözlük verisinde eş ve zıt anlam gürültüsü ve sezgisel deyim ile atasözü ayrımı vardır; ayrıntı [Veri kaynakları](kaynaklar.md) sayfasında.
- Uygulama çökerse `llama-server` süreci açık kalabilir; olağan kapanışta sonlandırılır.
