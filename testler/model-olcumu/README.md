# Model ölçümü: yapay zekâ düzeltme kataloğunda hangi model neden var

Bu klasör, Katip'in **Ayarlar › Model Merkezi**'nde önerdiği sohbet modellerinin (GGUF) nasıl seçildiğini kaydeder: neyi ölçtük, neden ölçtük, hangi modellerden neden vazgeçtik. Ölçüm 24 Aralık 2026'da, 0.7.0 sürümünden önce yapıldı.

## Sonuç

Sekiz model denendi; ikisi katalogda kaldı, altısı çıkarıldı.

| Model | Karar | Tek cümleyle neden |
|---|---|---|
| Gemma 4 12B | kaldı; 14 GB ve üstü bellekte önerilir | 30 hatanın 30'unu düzeltti; metne en az dokunan model oldu (üç örnekte istenmeyen değişiklik; ikisi metni bozdu, biri zararsız) |
| Trendyol-LLM-8B-T1 | kaldı; varsayılan, 14 GB altında önerilir | Hatasız metinlere dokunmadı; hataların bir kısmını kaçırdı, birkaç yerde sözcük değiştirdi |
| Turkcell-LLM-7b-v1 | çıkarıldı (eski varsayılan) | Çıktısı temiz görünüyor ama 12 örneğin 10'unda içeriği değiştirdi |
| Qwen2.5-3B-Instruct | çıkarıldı | Hataların çoğunu bıraktı; hatasız metinde anlam değiştirdi, bir örnekte anlamsız tekrar döngüsüne girdi |
| OpenR1-Qwen-7B-Turkish | çıkarıldı | 12 örneğin hepsinde düzeltilmiş metin yerine düşünme dökümü yazdı |
| BitNet b1.58-2B-4T | çıkarıldı | Katip'in kullandığı `llama-server` bu dosyayı yükleyemiyor |
| Gemma 4 E4B | çıkarıldı (0.7.0 için eklenmişti, yayımlanmadı) | 8 örnekte düzeltilmiş metin yerine İngilizce analiz yazdı |
| Kumru-2B | çıkarıldı (0.7.0 için eklenmişti, yayımlanmadı) | Her örnekte metni bozdu: cümle sildi, `**` ve tırnak ekledi |

Ayrıca denenip kataloğa hiç girmeyen: **Turkish-Gemma-9b-T1** (tek paragrafta düşünme metnini çıktıya yazdı ve 147 saniyede bitiremedi).

## Neden ölçtük

Katalog ilk sürümden beri model kartlarındaki tanıtıma göre seçilmişti; hiçbiri Katip'in kendi düzeltme isteğiyle denenmemişti. Yeni modeller eklenirken eskileri de aynı ölçümden geçirildi ve şu görüldü:

- **Düzeltme, sohbetten farklı bir iş.** Katip modelden yalnızca düzeltilmiş metni ister ve onu kullanıcının paragrafının yerine önerir. Genel Türkçe testlerinde iyi görünen bir model burada metni yeniden yazabiliyor, açıklama ekleyebiliyor ya da düşünme metnini çıktıya dökebiliyor.
- **En tehlikeli hata, temiz görünen hatadır.** Çıktıda İngilizce analiz varsa kullanıcı bunu hemen görür ve reddeder. Buna karşılık *öğleden önce*'nin sessizce *öğleden sonra* olması ya da *Garın önünde durup çevresine baktı* cümlesinin *Garın beklediği ve çevresine baktığı yerdi*'ye dönmesi, düzgün bir cümle gibi göründüğü için onaylanabilir. Bir kitap editörü için bu, hatayı kaçırmaktan kötüdür.
- **Katalog bir öneridir.** Listede duran bir model, Katip'in "bunu kullanabilirsiniz" demesidir. Denemeden önermek, kullanıcının metnini bozan bir aracı önermek olabilir.

## Ne ölçüldü

- **Örnekler:** [`ornekler.json`](ornekler.json) içinde 12 kısa paragraf. 9'u hatalıdır ve toplam 30 hata taşır (de/da, ki, mi ayrımı; *herkez*, *yanlız*, *birşey* gibi yaygın yanlışlar; büyük harf, kesme işareti, noktalama boşlukları). 3'ü (10–12) **hatasızdır**: modelin doğru metne dokunup dokunmadığını gösterir. Her örnekte `girdi`, `beklenen` ve `hatalar` (yanlış, doğru çiftleri) vardır.
- **İstek:** uygulamanın gönderdiğinin aynısı. Sistem istemi koddan okunur (`DEFAULT_SYSTEM_PROMPT`), metin `<DÜZELT>` etiketleri arasında gider; sıcaklık 0,15, top_p 0,9.
- **Sunucu:** Katip'in indirdiği `llama-server` (1.2.0-dev, derleme 13368), uygulamanın kullandığı seçeneklerle: 4096 token bağlam, `--reasoning-budget 0` (düşünme kipi kapalı), yalnızca işlemci. İş parçacığı 6 alındı (uygulama çekirdek sayısını 1–8 arasında kullanır).
- **Uygulamadan farkları:** ölçüm yanıtı akışsız ister ve 600 token ile sınırlar; uygulama akışla ister, sınır koymaz ve yanıtı göstermeden önce temizler (`<DÜZELT>` etiketlerini, "Düzeltilmiş metin:" türü önekleri ve yanıtın tamamını saran tırnağı atar; cümle içindeki tırnak ve `**` kalır). Ölçüm sunucunun açılmasını 300, yanıtı 900 saniye bekledi. Uygulama o gün 60 ve 120 saniye bekliyordu; Gemma 4 12B'nin 64 saniyelik yüklemesi ve saniyede 2,4 token'lık hızı bu sınırlara sığmadığı için 0.7.0'da 180 ve 600 saniyeye çıkarıldı.
- **Modeller:** hepsi 4 bit nicemlenmiş GGUF (Q4_K_M; Gemma 4 12B için Google'ın QAT q4_0 dosyası). Adresler [`olc.py`](olc.py) içindedir.

## Sayılar

[`puan.py`](puan.py) çıktısı ve yanıtları okuyan hakemlerin sayımı. Ham yanıtlar: [`olcum.json`](olcum.json).

| Model | Düzeltilen hata (30) | Aynen korunan hatasız metin (3) | Kullanılamaz örnek (12): zarar / doğruluk / biçim | Hız (token/sn) | Örnek başına süre |
|---|---|---|---|---|---|
| Gemma 4 12B | 30 | 2 | 2 / 2 / 0 | 2,4 | 31 sn |
| Trendyol-LLM-8B-T1 | 18 | 3 | 5 / 5 / 0 | 3,7 | 21 sn |
| Turkcell-LLM-7b-v1 | 19 | 1 | 10 / 9 / 0 | 3,9 | 14 sn |
| Qwen2.5-3B-Instruct | 9 | 1 | 8 / 8 / 2 | 8,7 | 14 sn |
| Gemma 4 E4B | 12 | 1 | 9 / 9 / 8 | 5,4 | 60 sn |
| Kumru-2B | 9 | 0 | 12 / 12 / 5 | 12,3 | 5 sn |
| OpenR1-Qwen-7B-Turkish | — | 0 | 12 / 12 / 12 | 3,9 | 158 sn |

Sütunların anlamı:

- **Düzeltilen hata:** betiğin kaba sayımı (doğru yazım çıktıda var, yanlışı yok). Metne verilen zararı ölçmez: Turkcell 19 hatayı düzeltirken on örnekte cümleyi de değiştirdi. Yalnızca bu sütuna bakılsaydı Turkcell, Trendyol'dan iyi görünürdü. OpenR1 için betik 8 sayar, ama o sayı düşünme dökümünün içinde geçen sözcüklerdir; düzeltilmiş metin yoktur.
- **Kullanılamaz örnek:** çıktının, paragrafın yerine konamayacağı örnek sayısı. Üç ayrı bakıştan sayıldı (aşağıda).
- **Hız:** ölçümün yapıldığı bilgisayara özgüdür; modelleri birbiriyle karşılaştırmak için kullanılır.

### Hakem değerlendirmesi

Kaba sayım yetmediği için yanıtlar okunarak da değerlendirildi. Üç bağımsız hakem (dil modeli) yanıtları **model adlarını görmeden**, A–G harfleriyle puanladı; her biri tek bir şeye baktı: **doğruluk** (gerçek hatalar düzeltildi mi, yeni hata eklendi mi), **zarar** (anlam değişikliği, silme, ekleme, yeniden yazma, hatasız metnin bozulması) ve **biçim** (çıktıda düzeltilmiş metinden başka bir şey var mı). Dördüncü bir hakem, varılan sonucu çürütmeye çalıştı. Tamamı: [`hakem.json`](hakem.json).

Bu aşama bir kararı değiştirdi: ilk değerlendirmede Turkcell "kalsın ama varsayılan olmasın" denmişti. Sınama, bunun kanıtla çeliştiğini gösterdi (6. örnekte üç hatanın üçü de duruyor, 12 örneğin 10'unda içerik değişmiş) ve Turkcell de çıkarıldı.

## Vazgeçilen modeller: kanıt

Alıntılar [`olcum.json`](olcum.json) içindeki yanıtlardandır; parantez içi örnek numarasıdır.

**Turkcell-LLM-7b-v1** (eski varsayılan). Yazım hatalarının bir kısmını düzeltiyor, biçimi temiz; sorun içerikte.
- (3) *Garın önünde durup çevresine baktı.* → *Garın beklediği ve çevresine baktığı yerdi.*
- (2) *bir şey anlatmıyor gibi görünse de aslında her şeyin başlangıcı orası* → *bir şeyin başlangıcı gibi görünse de aslında her şeyin başlangıcıdır*
- (8) *arkasından annesi seslendi* → *arkası annesinden gelen seslerle doluydu*; *işine gelmemişti* → *işine yaramadı*
- (12, hatasız metin) *parmağıyla* → *parmağını kullanarak*; *demedi* → *söylemedi*
- (6) Üç hatanın üçü de kaldı: *Bir kaç*, *öğretmende*, *Yinede*.

**Qwen2.5-3B-Instruct.** Çoğu örnekte metne az dokunuyor ama hataları da bırakıyor; dokunduğu yerde yeni hata üretiyor.
- (12, hatasız metin) *öğleden önce* → *öğleden sonra*
- (11, hatasız metin) çıktı `<BÜYÜK KÜBELİ> SERİN DIVANHANEDE> … GAĞAĞAĞAĞ…` diye 600 token boyunca sürdü.
- (1) *Yanlız* → *Yanlışça*; *yağıyodu* → *yağlıyordu*. (3) *Garın önünde* → *Garıncı önünde*.
- (4) Üç hatanın üçü de kaldı; çıktının başına `</DÜZELT>` etiketi eklendi.

**OpenR1-Qwen-7B-Turkish.** Düşünme kipi kapalıyken bile her yanıt `<|begin_of_thought|>` ile başlıyor ve 600 token sınırında yarıda kesiliyor; düzeltilmiş metin hiç gelmiyor. Örnek başına iki buçuk dakikadan uzun sürüyor. Dökümün içindeki yargılar da yanlış (*gelmiyeceğim* için "doğru", *Sivas'dan*).

**BitNet b1.58-2B-4T.** `llama-server` dosyayı açamıyor: ağırlıkların biçimini tanımıyor (`gguf_init_from_reader: failed to read tensor info`, ardından `failed to load model`). Deneme, boyutu doğrulanmış tam dosyayla (1.187.801.280 bayt) yinelendi; sonuç aynıydı. Bu dosyanın 1,58 bitlik ağırlık biçimi Microsoft'un kendi çalıştırıcısı (bitnet.cpp) içindir. Katalogda durduğu sürece, 6 GB'tan az bellekli bilgisayarlara önerilen model buydu ve indirildikten sonra çalışmıyordu. Model kartına göre zaten İngilizce bir modeldir.

**Gemma 4 E4B.** Dört örnekte (1, 2, 5, 10) yalnızca metin döndürdü; bunların üçü doğruydu, 1. örnekte sözcük değiştirdi (*Yanlız* → *Ayrıca*, *unutmuşum* → *unutmuştum*). Öteki sekizinde düşünme kipi kapalı olduğu halde çözümlemesini çıktıya yazdı (`*   **Analyze the Request:** The user wants me to act as a text correction engine…`). Sekizin ikisinde 600 token sınırına takıldı. Aynı ailenin 12B modeli bunu hiç yapmadı.

**Kumru-2B.** En hızlı modeldi, ama 12 örneğin hepsinde metni bozdu.
- (4) İlk soru cümlesini sildi: *Sen, gelmeyeceksin çünkü "işim" var.*
- (8) *erken çıkmasının* → *geç çıkmasının*
- (3, 9) Sözcükleri `**` ile işaretledi: *hava **çok** soğuktu*
- (10, hatasız metin) *kalktı* sözcüğünü sildi; *o gün geldi* → *o günün sabahında eline ulaştı*

## Kalan modellerin kusurları

Kalan iki model de çıktısı gözden geçirilmeden kabul edilecek kadar güvenilir değil. Katip'in her değişikliği kelime kelime gösterip onay istemesi bu yüzden vazgeçilmezdir.

**Gemma 4 12B**
- (11, hatasız metin) *serin divanhanede* → *serin divanda*: eski bir sözcüğü "düzeltti" ve virgül ekledi.
- (1) Bağlaç olan *salon da*'yı bitiştirdi (*salonda çok kalabalıktı*); iki cümleyi nokta yerine noktalı virgülle bağladı.
- (7) *umrunda* → *umurunda* (yazım kılavuzuna uygun, ama beklenen metinde yoktu); virgülü noktalı virgüle çevirdi.
- En yavaş model: 6 iş parçacığında saniyede 2,4 token; kısa bir paragraf yarım dakika sürer. Yüklenmesi bir dakikayı buldu.

**Trendyol-LLM-8B-T1**
- Hatasız üç metni aynen bıraktı; 30 hatanın 18'ini düzeltti.
- (1) *Yanlız* → *Yanlış çıkışta* (anlam değişti); *bende* kaldı.
- (4) *gelecekmisin* kaldı; *gelmiyeceğim* → *gelmiyorum*; *Şuan* → *Şimdilik*.
- (8) *duymuştuda* → *duymuştaysa*; *vardıki*'deki *ki* atıldı.
- (9) İlk cümleyi devirdi: *Kızılırmak, Türkiye'nin en uzun nehridir.*
- Düşünme kipi açıkken boş yanıt verdi (400 token'ın tamamı düşünmeye gitti); Katip bu yüzden sunucuyu `--reasoning-budget 0` ile başlatır.

## Nelerden vazgeçtik

- **Küçük model kalmadı.** Katalogdaki en küçük dosya 5 GB'tır ve 8 GB bellek için önerilir. Bu bir tavsiye etiketidir, engel değildir: uygulama 14 GB'ın altındaki her bellekte Trendyol'u önerir; dosya belleğin %80'ini aşarsa (yaklaşık 6 GB'ın altında) "Sığmaz" diyerek indirmeyi kapatır, yarısını aşarsa (yaklaşık 10 GB'ın altında) "Yavaş olabilir" diye uyarır. Yani 6 GB'tan az bellekli bilgisayarlarda katalogdan kurulabilecek model yoktur; 6–8 GB arasında kurulur ama rahat çalışması beklenmez. Denenen üç küçük modelin (BitNet, Qwen2.5-3B, Kumru-2B) hiçbiri bu işi metni bozmadan yapamadı; "çalışan ama metni bozan" bir seçenek sunmaktansa sunmamayı seçtik. Yazım denetimi, noktalama kuralları, dil bilgisi denetimi ve öteki LLM'siz araçlar bundan etkilenmez; onlar zaten sohbet modeli gerektirmez.
- **Hız.** Kalan modeller, hızı ölçülen iki küçük modelden (Qwen2.5-3B, Kumru-2B) token/sn ölçüsüyle yaklaşık 2,5–5 kat yavaştır.
- **Eski varsayılan.** Turkcell-LLM-7b-v1 ilk sürümden beri varsayılandı ve "en iyi Türkçe kalitesi" diye tanıtılıyordu. Bu ölçümde o tanıtımı doğrulayamadık.
- **Eski modeli kullananlar.** Çıkarılan bir modeli önceden indirmiş kullanıcının dosyası silinmez, ayarı o dosyayı göstermeye devam eder ve sunucu açılışta o modelle başlar (BitNet dışında; o zaten yüklenemiyordu). Bedeli: model artık katalog listesinde görünmez, bu yüzden uygulama içinden silinemez ve başka modele geçildikten sonra listeden yeniden seçilemez; dosya elle silinir. Bu belge yazılırken bir kusur da bulundu ve 0.7.0'da giderildi: uygulama yalnızca *önerilen* katalog modeli diskteyse kurulumu tamam sayıyordu; şimdi ayarlardaki model dosyası yerindeyse tamam sayar.
- **Geri dönüş yolu açık.** Herhangi bir GGUF modeli **Model Merkezi**'ndeki Hugging Face içe aktarmasıyla yine kurulabilir.

## Ölçümün sınırları

- 12 örnek ve model başına tek çalıştırma. Bu, "metni bozuyor mu" sorusuna kaba bir eleme için yeter; birbirine yakın iki modeli sıralamaya yetmez. Hatasız metin yalnızca üç tanedir.
- Örnekler kısa paragraflardır; uzun paragraf, diyalog, şiir ya da eski dil ölçülmedi.
- Yalnızca **Düzelt** kipi ölçüldü; Kısalt, Akıcılaştır ve Resmileştir ölçülmedi.
- Tek bir bilgisayarda, yalnızca işlemciyle ve tek nicemleme düzeyiyle (4 bit) ölçüldü.
- Gemma 4 E4B ve OpenR1'in düşünme metnini çıktıya dökmesi, Katip'in sunucu seçenekleriyle ölçüldü. Başka seçeneklerle farklı davranabilirler; o seçenekler denenmedi.
- Hakemler dil modelidir; kararlar onların alıntıladığı yanıtlar okunarak doğrulandı, ama bir dilbilimci ya da editör tarafından denetlenmedi.
- BitNet 12 örneklik ölçüme girmedi; yüklenemediği için tek denemede elendi.

## Yeniden çalıştırma

```
python testler/model-olcumu/olc.py     # modelleri sırayla indirir, ölçer, siler
python testler/model-olcumu/puan.py    # sayar, puan.json'a yazar
```

Python 3, `curl` ve bir `llama-server` gerekir. Sunucunun yolu `KATIP_LLAMA_SERVER` ile verilir; verilmezse Windows'ta Katip'in indirdiği sunucu, öteki sistemlerde `PATH`'teki `llama-server` kullanılır. `KATIP_OLCUM_DIZINI` indirme klasörünü, `KATIP_OLCUM_IS_PARCACIGI` iş parçacığı sayısını (varsayılan 6) değiştirir. Yedi model için toplam 30 GB indirilir; indirme dışında ölçüm yaklaşık bir saat sürer. Dosyalar sırayla silindiği için aynı anda en çok 7 GB disk gerekir. `olcum.json` içinde kaydı tam olan model atlanır; yeniden ölçmek için kaydını silin.

Kataloğa yeni bir model eklemeden önce: adresini ve boyutunu `olc.py` içindeki `MODELLER` listesine ekleyin, ölçün, **yanıtları okuyun**, hakem sayımını [`hakem.json`](hakem.json) içine işleyin ve sonucu bu dosyaya yazın.

Ölçümün kendisi 30 GB indirme gerektirdiği için elle çalıştırılır; ama sonucu sürüm kapısının parçasıdır. Sürüm denetimi (`npm run surum-denetimi`) şunlara bakar ve biri tutmazsa durur:

- Katalogdaki (`src-tauri/src/llm/models.rs`) her modelin adresi ve boyutu `olc.py` listesinde aynen vardır ve [`puan.json`](puan.json) ile `hakem.json` içinde kaydı bulunur.
- Kayıt şu eşikleri tutar: hataların en az yarısı düzelmiş, üç hatasız metinden en az ikisi aynen korunmuş, boş yanıt ve biçimi bozuk örnek yok, metne zarar veren ve doğruluğu yetersiz örnek beşi geçmiyor. Bu eşikler yukarıdaki tabloda yalnızca Gemma 4 12B ve Trendyol-LLM-8B-T1 için tutar. Eşikler: [`../olcum/hedefler.json`](../olcum/hedefler.json), `sohbetModeli`.
- Düzeltme istemi ve kip ekleri ölçümden beri değişmemiştir (özeti [`kayit.json`](kayit.json) içinde durur). Değiştiyse katalogdaki modeller yeniden ölçülür.

Ayrıntı: [`../olcum/README.md`](../olcum/README.md).
