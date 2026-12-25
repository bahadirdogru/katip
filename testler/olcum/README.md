# Ölçüm ve hedefler: Katip'in karnesi ve sürüm kapısı

Bu klasör üç soruya sayıyla yanıt verir:

- **Yeni bir sürüm çıkabilir mi?** Her ölçü alt sınırını tutuyor mu, son sürümün gerisine düşen var mı?
- **Yeni bir özellik eksiksiz mi?** Komutu ve belgesi olan her özelliğin testi gösterilmiş mi?
- **Yeni bir model kataloğa girebilir mi?** Model ölçülmüş mü, eşikleri tutuyor mu?

Testler (bkz. [`../README.md`](../README.md)) "bozuldu mu?" sorusunu yanıtlar. Bu klasör "ne kadar iyi?" sorusunu yanıtlar ve yanıtı her sürümde kaydeder. Güncel sayılar: [`KARNE.md`](KARNE.md).

```
npm run surum-denetimi                      testler + karne (son adım)
npm run olcum                               yalnızca karne (testlerin son yazdığı sayılarla)
npm run olcum -- --yaz                      kayıtlı karneyi yeniden yazar
npm run surum-denetimi -- --dondur          tam denetim; geçerse bu sürümün karnesini saklar
npm run olcum:model -- C:\modellerin\kopyasi   indirilen modelleri ölçer
```

## Dosyalar

| Dosya | Ne tutar | Kim yazar |
|---|---|---|
| [`hedefler.json`](hedefler.json) | Ölçülerin tanımı, alt sınırı (`sinir`) ve hedefi (`hedef`); sohbet modeli eşikleri | Elle |
| [`karne.json`](karne.json), [`KARNE.md`](KARNE.md) | Kesin ölçülerin son onaylanan değerleri | `npm run olcum -- --yaz` |
| [`surumler/`](surumler/) | Her yayımlanan sürümün dondurulmuş karnesi | `npm run surum-denetimi -- --dondur` |
| [`model-karnesi.json`](model-karnesi.json) | İndirilen modellerin son ölçümü ve ölçümün kimliği | `npm run olcum:model` |
| [`ozellikler.json`](ozellikler.json) | Özellik haritası: her özelliğin komutları, testleri ve testin kapsamadığı yer | Elle |
| [`veri/`](veri/) | Etiketli ölçüm kümeleri | Elle |
| [`../model-olcumu/`](../model-olcumu/) | Sohbet modellerinin (GGUF) ölçümü | Elle çalıştırılan betikler |

Betikler: [`tools/olcum.mjs`](../../tools/olcum.mjs) (karne ve kapı), [`tools/olcum-model.mjs`](../../tools/olcum-model.mjs) (model ölçümü), [`src-tauri/tests/model_olcumu.rs`](../../src-tauri/tests/model_olcumu.rs) (modelleri çalıştıran test), [`testler/arayuz/09-olcum.spec.ts`](../arayuz/09-olcum.spec.ts) (gerçek pencerede yazım ölçümü).

## Katmanlar

Her ölçü bir katmana aittir; katman, sayının nerede ve ne zaman üretildiğini söyler.

| Katman | Ne zaman ölçülür | Nerede | Neler |
|---|---|---|---|
| `denetim` | Her denetimde | Her bilgisayarda ve GitHub'da (Linux, Windows) | Noktalama kuralları, editör okuması, çekim, sözlük, test sayıları, özellik kapsamı, sohbet modeli kayıtları |
| `arayuz` | Tam denetimde | Windows (derlenmiş uygulama, gerçek pencere) | Gerçek pencerede yazım denetimi, geçen ve atlanan test sayısı, açılış süresi, uygulama boyutu |
| `model` | Kod, model ya da küme değişince | Modellerin kurulu olduğu bilgisayar | Dil bilgisi, noktalama önerisi, kişiler ve yerler, duygu akışı, cümleye göre sıralama, anlamsal arama |
| sohbet modeli | Kataloğa model eklenirken, istem değişince | Modellerin indirildiği bilgisayar | Katalogdaki her GGUF modelinin düzeltme ölçümü |

Modeller depoda olmadığı için (toplam 3 GB; sohbet modelleri 5–7 GB) `model` ve sohbet modeli katmanları GitHub'da ölçülemez. Kapı bunun yerine **kaydın geçerli olduğuna** bakar: ölçüm bugünkü kodla, bugünkü model dosyasıyla ve bugünkü kümeyle yapılmış olmalıdır. Bunlardan biri değişirse kayıt geçersiz sayılır ve denetim yeniden ölçüm ister.

## Kapı kuralları

`npm run olcum` aşağıdakilerden biri bozulursa hata koduyla çıkar; sürüm denetimi ve GitHub'daki denetim kırmızı olur, sürüm paketleri derlenmez.

1. **Alt sınır.** Her ölçü `hedefler.json` içindeki `sinir` değerini tutar.
2. **Onaysız değişiklik olmaz.** Kesin ölçüler `karne.json` ile birebir aynıdır. İyileşme de olsa sayı değiştiyse denetim durur; fark okunur ve `npm run olcum -- --yaz` ile onaylanır. Böylece her değişiklik git geçmişinde bir satırdır. `--yaz` başka bir sorun varken ya da değer kayıtlı olandan kötüyken (gerekçesi yazılmadıysa) karneyi yazmaz. `npm run surum-denetimi -- --yaz` karneye dokunmaz; o yalnızca anlık görüntüleri yeniler.
3. **Geriye gidiş olmaz.** Hiçbir kesin ölçü, kayıtlı karnenin ve son yayımlanan sürümün (`surumler/`) gerisine düşmez. Bilerek yapılan gerileme (ör. kümeye zor örnekler eklendi) `hedefler.json` içinde o ölçüye yazılan gerekçeyle geçer: `"gerilemeIzni": {"surum": "0.8.0", "gerekce": "…"}`. İzin yalnızca yazıldığı sürüm için geçerlidir.
4. **Her özellik haritadadır.** Kayıtlı her Tauri komutu `ozellikler.json` içinde tam bir özelliğe bağlıdır; `docs/kullanim.md` içindeki her `##` ve `###` başlığı ya bir özelliğe karşılık gelir ya da `ozellikOlmayanBasliklar` listesindedir; gösterilen her test gerçekten vardır (Rust'ta o adla bir işlev, arayüzde o başlıkla bir test); testi olmayan özelliğin `bosluk` alanı doludur.
5. **Her model ölçülmüştür.** İndirilen modellerin kaydı geçerlidir (yukarıda); kayıt yazılırken ölçülen dosyanın özeti koddaki `sha256` ile karşılaştırılır, tutmazsa kayıt yazılmaz. Katalogdaki her sohbet modelinin ölçümü vardır, aynı dosyayı gösterir, eşikleri tutar ve bugünkü düzeltme istemiyle yapılmıştır.
6. **Her sürümün karnesi saklanır.** Sürüm numarası değiştiğinde `surumler/<sürüm>.json` yoksa denetim durur.

`sinir` kapıdır, `hedef` yöndür: hedefe ulaşmamak sürümü durdurmaz. Süre ve boyut ölçüleri (`"kesin": false`) bilgisayara göre değiştiği için yalnızca 1. kurala tabidir; sınırları bilerek geniş tutulmuştur ve yalnızca büyük bir bozulmayı yakalar.

## Ölçüler nasıl alınır

**Noktalama kuralları, editör okuması, çekim.** [`src-tauri/tests/ornek_metinler.rs`](../../src-tauri/tests/ornek_metinler.rs), `testler/metinler/` altındaki örnekleri kurallardan geçirir ve saydıklarını yazar: 152 yanlış ve 248 doğru noktalama örneği, üç editör okuması metni, dört çekim örneği, örnek kitap. "Bilinen kaçak" işaretli örnekler paydada kalır; karne bu yüzden kuralların bugünkü gücünü gösterir, testin geçip geçmediğini değil.

**Yazım denetimi.** Karar arka uçtadır (`src-tauri/src/dil/yazim.rs`: çözümleyici, bilinen yanlışlar listesi, özel ad tablosu); arayüzdeki hunspell sözlüğü yalnızca öneri üretir. İki küme vardır. [`veri/yazim.json`](veri/yazim.json): 160 yanlış yazım (doğrusuyla), 250 doğru kelime (çoğu çok ekli; 22'si özel ad, 8'i kısaltma), 40 cümle. Bilinen yanlışlar listesi bu kümenin kaçırılan örneklerine bakılarak yazıldı; bu yüzden buradaki oran görülmemiş metindeki başarıyı göstermez, yalnızca gerilemeyi yakalar. [`veri/yazim-sinama.json`](veri/yazim-sinama.json): kurallara ve ilk kümeye bakılmadan yazılmış 80 yanlış, 120 doğru kelime; genelleme bu kümeyle ölçülür ve **bu kümeye bakılarak kural yazılmaz** (kaçırdıkları düzeltilecekse örnek ilk kümeye de eklenir, sınama kümesi yenilenir). Kelimeler `yazim_olcumu.rs` testinde karardan geçer; cümleler, özel adlar ve kısaltmalar ayrıca gerçek pencerede ölçülür (kesmeden sonraki ek ayrı denetlenmez, kararlar arka uçtan sonradan gelir). Öneri ölçüsü, sağ tık menüsünün gösterdiği listeyi (sözlük tablosundaki doğru, arka ucun önerisi, hunspell adayları) yeniden kurar; menünün geçersiz adayları atan süzgeci ölçümde yoktur, bu yüzden ölçü çoğu örnekte gerçek menüden kötümserdir.

**İndirilen modeller.** Her model, arayüzün çağırdığı sarmalayıcıyla (süzgeçleri dâhil) çalıştırılır:

| Model | Küme | Ne sayılır |
|---|---|---|
| Dil bilgisi | [`veri/dilbilgisi.json`](veri/dilbilgisi.json): 12 türde 80 hatalı cümle (her birinde tek hata), 60 doğru cümle (çoğu tuzak) | Öneriler uygulanınca beklenen cümle çıkıyor mu; doğru cümleye dokunuluyor mu. Ayrı yazılmış bulunma eki türündeki 6 örnek, yalnızca o seçenek açıkken yakalandığı için ayrı ölçülür |
| Noktalama önerisi | Örnek kitap (Ömer Seyfettin, kamu malı) | Metnin kendisinde çıkan öneri (hepsi fazladan); virgüller silinince geri önerilenler |
| Kişiler ve yerler | [`veri/varlik-duygu.json`](veri/varlik-duygu.json): 30 kurgu paragrafı, 44 kişi, 56 yer; altı paragrafta hiç özel ad yok, dördünde *Gül*, *Deniz* gibi adlar cins isim | Bulunan (adın unvan olmayan bir parçası da sayılır), unvanıyla tam bulunan, fazladan çıkan, kurum sanılan |
| Duygu akışı | Aynı dosya: 30 olumlu, 30 olumsuz, 30 nötr cümle | Yön doğru mu; düz cümle nötr kalıyor mu (mutlak ton 0,25'in altında) |
| Cümleye göre sıralama | [`veri/baglam-anlam.json`](veri/baglam-anlam.json): 50 cümle, her birinde yazımca yakın dört aday | Bağlama uyan aday ilk sırada mı |
| Anlamsal arama | Aynı dosya: 40 paragraf, 40 sorgu (paragrafın kelimelerini yinelemeyen) | Doğru paragraf ilk sırada mı, ilk üçte mi |

Tutmayan örnekler her çalıştırmada `src-tauri/target/e2e/olcum/ayrinti/` altına yazılır; bir sayı düştüğünde hangi örneğin bozulduğu oradan okunur.

**Sohbet modelleri.** [`../model-olcumu/README.md`](../model-olcumu/README.md) içinde anlatılan ölçüm: 12 paragraf, 30 hata, 3 hatasız metin ve üç hakem. Eşikler `hedefler.json` içindeki `sohbetModeli` bölümündedir: hataların en az yarısı düzelmeli, üç hatasız metinden en az ikisi aynen kalmalı, boş yanıt ve biçimi bozuk örnek olmamalı, metne zarar veren ve doğruluğu yetersiz örnek beşi geçmemeli. Bu eşikler 0.7.0 için elle verilen kararların aynısını verir: denenen yedi modelden yalnızca katalogda kalan ikisi geçer.

**Testler ve kapsam.** Test sayıları kaynaktan sayılır. Özellik kapsamı `ozellikler.json` üzerinden hesaplanır: her özelliğin `duzey` alanı en güçlü kanıtını söyler (`arayuz`: gerçek pencere testi; `arkauc`: yalnızca Rust testi; `modelli`: yalnızca model verilince çalışan test; `yok`).

## Ne zaman ne yapılır

### Yeni özellik eklerken

1. Özelliği `ozellikler.json` içine ekleyin: komutları, davranışını gerçekten doğrulayan testler, testin kapsamadığı yer (`bosluk`). Yeni bir Tauri komutu ya da `docs/kullanim.md` başlığı haritaya girmeden denetim geçmez.
2. Özellik bir şeyi buluyor ya da öneriyorsa ölçülebilir olmalıdır: `testler/metinler/` ya da `veri/` altına hem yakalanması hem dokunulmaması gereken örnekler ekleyin, sayıyı testten yazdırın (`olcum(...)` Rust'ta, `olcumYaz(...)` arayüz testinde) ve `hedefler.json` içine ölçüyü tanımlayın.
3. `npm run surum-denetimi`, ardından farkı okuyup `npm run olcum -- --yaz`.

"Hiç testi olmayan özellik" ölçüsünün sınırı bugünkü sayıdır: testsiz yeni özellik eklemek kapıyı kapatır.

### İndirilen bir modeli değiştirirken ya da yenisini eklerken

1. Model sabitini (adres, boyut, `sha256`) kodda değiştirin.
2. Kurulu modellerin bir kopyasıyla ölçün: `npm run olcum:model -- C:\kopya`. Kendi veri dizininizi vermeyin; anlam modeli klasörüne önbellek yazar.
3. `npm run olcum`. Yeni model eskisinin gerisindeyse 3. kural durdurur: ya model geri alınır ya da gerekçesi yazılır.
4. Yeni bir model türü ekleniyorsa: kümesini `veri/` altına, testini `model_olcumu.rs` içine, kimliğini `tools/olcum.mjs` içindeki `MODELLER` listesine, ölçülerini `hedefler.json` içine ekleyin.

Modelleri çalıştıran kod (`crates/katip-dilbilgisi` altındaki kaynaklar, kelime dağarcığı ve `Cargo.toml`; `dilbilgisi.rs`, `cozumleme.rs`, `anlam.rs`) ya da ölçüm testinin kendisi (`model_olcumu.rs`) değiştiğinde de kayıt geçersizleşir; aynı komutla yeniden ölçülür (birkaç dakika).

### Kataloğa sohbet modeli eklerken

1. Modeli [`../model-olcumu/olc.py`](../model-olcumu/olc.py) içindeki listeye katalogdakiyle **aynı adres ve boyutla** ekleyin, ölçün ve puanlayın (`olc.py`, `puan.py`).
2. Yanıtları okuyun; hakem sayımını `hakem.json` içine işleyin. Yöntem ve örnek kayıt: [`../model-olcumu/README.md`](../model-olcumu/README.md).
3. Kataloğa (`src-tauri/src/llm/models.rs`) ekleyin. Ölçümü olmayan, başka bir dosyayı gösteren ya da eşiklerin altında kalan model denetimi kırar.

Düzeltme istemi (`DEFAULT_SYSTEM_PROMPT`) ya da kip ekleri değişirse katalogdaki modeller yeniden ölçülür ve [`../model-olcumu/kayit.json`](../model-olcumu/kayit.json) güncellenir.

### Yeni sürüm çıkarırken

1. Sürüm numarasını değiştirin: `package.json`, `package-lock.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src/lib/components/AppFooter.svelte`; sürüm notları `docs/SURUM_<sürüm>.md`.
2. `npm run surum-denetimi -- --dondur` (tam denetim, Windows). Karne adımı sürümü son yayımlanan sürümle karşılaştırır; bütün adımlar geçerse `surumler/<sürüm>.json` yazılır. `--dondur` olmadan çalıştırılırsa son adım "bu sürümün karnesi saklanmamış" diye durur; bu, yeni sürüm numarasında beklenen tek sorundur.
3. `surumler/<sürüm>.json` dosyasını commit edin.
4. Sürüm notlarına karnede değişen ölçüleri yazın (`git diff` ile `KARNE.md`).

GitHub'da aynı kapı iki işte de çalışır: Linux'ta `denetim` katmanı, Windows'ta arayüz katmanıyla birlikte tamamı. Karne tablosu çalıştırmanın özet sayfasına yazılır ve `karne` adıyla 90 gün saklanır.

### Bir ölçü kırmızıysa

- **DEĞİŞTİ:** sayı kayıtlı karneden farklı. `src-tauri/target/e2e/olcum/ayrinti/` altındaki dökümü okuyun; değişiklik isteniyorsa `--yaz`.
- **GERİLEDİ:** son sürümden kötü. Düzeltin ya da gerekçesini yazın.
- **SINIRIN ALTINDA:** sınır elle düşürülmeden geçmez; sınırı düşürmek `hedefler.json` içinde görünür bir değişikliktir.
- **ÖLÇÜLMEDİ:** test o sayıyı yazmadı (test çalışmadı ya da erken kaldı).

### Küme büyütürken

Yeni örnek eklemek oranı düşürebilir; bu bir gerileme değil, ölçümün iyileşmesidir. `gerilemeIzni` gerekçesine "kümeye N örnek eklendi" yazın. Etiketler aracın bugünkü çıktısına göre değil, yazım kılavuzuna göre konur; aracın geçmesi için örnek çıkarılmaz.

## Sınırlar nasıl kondu

- Sayısı sıfır olması gereken ölçüler (yanlış uyarı, başarısız test) sıfırdır.
- Öteki ölçülerde sınır, ilk ölçümdeki (0.7.1) değerdir ya da hemen altıdır: bugünkü düzey tabandır, yalnızca yukarı gidilir.
- Hedefler yön gösterir: ölçümün gösterdiği açıklar kapatıldığında ulaşılması beklenen değerlerdir; bir taahhüt değildir.

## İlk ölçümün gösterdikleri (0.7.1)

İlk karne, testlerin bugüne dek göstermediği açıkları sayıya döktü. Hepsi `ayrinti/` dökümlerinden okunabilir.

- **Sözlük düzeltme işaretli yazımı yanlış sayıyordu:** *rüzgâr*, *kâğıt*, *hikâye*, *hâlâ* ve *büyükanne* işaretleniyor; *ambülans*, *metod*, *müsade*, *hakında*, *konuşdu* ve Türkçe harfsiz *buyuk*, *komsu* kabul ediliyordu. Kısaltmalar (*TDK*, *TBMM*, *vb.*) yanlış diye işaretleniyordu. **Düzeltildi** (aşağıda).
- **Türkçe harfsiz yazımda öneri zayıftı:** *ogrenci*, *gunes*, *cicek* için doğrusu ilk beş öneride yoktu. **Düzeltildi.**
- **Dil bilgisi modeli eğitildiği türlerde tam:** bitişik yazılan *de/da*, *ki*, *mi*, *ya da* ve ünlü daralmasında 35 örneğin 35'i düzeliyor, 60 doğru cümlenin hiçbirine dokunulmuyor; ayrı yazılmış bulunma eki seçeneği açıkken 6 örneğin 6'sı düzeliyor ve doğru cümlelerde yanlış uyarı çıkmıyor. Kesme işareti, özel ad büyük harfi ve düzeltme işareti türlerinde ise 20 örneğin 1'i yakalanıyor; bunlar modelin kapsamında değil.
- **Kişi dizini unvanı atıyor, lakabı ad sanabiliyor:** 44 kişinin 29'u unvanıyla tam bulunuyor; 13'ünde unvan düşüyor (*Hasan Efendi* → *Hasan*), ikisi kaçıyor (*Topal Hüsnü* → *Topal*). Cins isim olarak geçen *Gül* kişi sayıldı.
- **Duygu modeli düz cümleyi olumlu okuyor:** yön 60 cümlenin 60'ında doğru, ama 30 nötr cümlenin 7'si olumlu çıkıyor (*Türkçede sekiz ünlü harf vardır.* → +0,75).
- **Noktalama önerisi az ama yerinde:** silinen 92 virgülün 29'unu geri öneriyor; önerdiklerinin hepsi doğru yerde, özgün metinde hiç fazladan öneri yok.

Yazım dışındakiler düzeltilmedi; karne onları her sürümde gösterir.

### Yazım denetiminin düzeltilmesi

Yazım kararı arayüzdeki hunspell sözlüğünden alınıp uygulamanın Türkçe çözümleyicisine (akana-core) bağlandı. Gerekçe ölçümdür: çözümleyici 250 doğru kelimenin 250'sini kabul etti; depodaki metinlerin 7.064 ayrı kelimesinde hunspell'in işaretleyip çözümleyicinin kabul ettiği 199 kelimenin neredeyse hepsi doğruydu (*hikâye*, *hâlâ*, *TDK*, *çevrimiçi*, *önbelleğini*), hunspell'in kabul edip çözümleyicinin reddettiği 87 kelimenin çoğu ise derlemden gelen gürültüydü (*buyuk*, *genc*, *haric*).

| Ölçü | Önce | Sonra |
|---|---|---|
| İlk küme: işaretlenen yanlış | 153/160 | 159/160 |
| İlk küme: kabul edilen doğru | 216/220 (özel ad ve kısaltma hariç) | 250/250 |
| Sınama kümesi: işaretlenen yanlış | ölçülmedi | 73/80 |
| Sınama kümesi: kabul edilen doğru | ölçülmedi | 120/120 |

Sınama kümesinde kaçanlar çözümleyicinin kök sözlüğünde madde olarak duran yaygın yanlışlardır: *sarmısak*, *eksersiz*, *müdahele*, *çiklet*, *karnıbahar*, *züccaciye*, *dersane*. İlk kümede kaçan *tesbih* bilerek bırakıldı: *makina*, *meyva*, *ızdırap*, *mütevazi* ve *tesbih* sözlüklerde ayrı madde olarak da geçtiği için yanlış sayılmaz.

İnceleme sırasında vazgeçilenler: sözlük veritabanındaki yanlış yazım tablosu karara sokulmadı (içinde *dışişleri*, *kamelya*, *avut* gibi doğru kelimeler var; tablo yalnızca menüde öneri verir). Düzeltme işareti konmamış yazım (*hikaye*) yanlış sayılmaz.

## Kapsamadıkları

- **Metin tanıma (OCR)** ölçülmüyor: depoda etiketli sayfa görüntüsü yok. Var olan ölçüm testi (`ocr/tests.rs`) dışarıdan görüntü klasörü ister.
- **Kısalt, Akıcılaştır, Resmileştir kipleri** ölçülmüyor. Kümesi hazır ([`veri/llm-kipler.json`](veri/llm-kipler.json): 24 paragraf, her birinde korunması gereken bilgiler), ama ölçüm betiği henüz yalnızca Düzelt kipini çalıştırıyor.
- **Kümeler bir dil modeli tarafından yazıldı** ve ikinci bir modelce tek tek denetlendi (25 Aralık 2026); bir editör ya da dilbilimci görmedi. Boyutları küçük: birbirine yakın iki modeli sıralamaya değil, gerilemeyi ve kaba farkı görmeye yeter.
- **Model katmanı tek bilgisayarda** ölçülür; GitHub yalnızca kaydın geçerliliğini denetler. Kayıt geçerliyken ölçümü yeniden çalıştırmaya zorlayan bir kural yoktur.
- **Arayüz testleri model dizinle** (`KATIP_E2E_VERI`) çalıştırılırsa arayüz ölçüleri karneye alınmaz: atlanan test sayısı GitHub'daki modelsiz çalıştırmayı tutmaz.
- **Arayüz katmanı yalnızca Windows'ta** ölçülür.
- **Süre ölçüleri** kaba bir emniyet sınırıdır; küçük yavaşlamaları göstermez.
- Kurulum paketlerinin kurulup çalıştığı, dosyaların Word ve InDesign'da nasıl göründüğü ölçülmez (bkz. [`../README.md`](../README.md)).
