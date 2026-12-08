# Sözlük veri kaynakları araştırması

**Tarih:** 2026-12-04
**Kapsam:** Önbelleğe indirilen tüm Türkçe dil kaynakları (eski `veri/.onbellek/katalog/`, yaklaşık 196 GB) incelendi. Soru, bunların `veri/sozluk.db`'nin içeriğini ve kalitesini artırmak için kullanılıp kullanılamayacağıydı.
**İlgili dosyalar:**
- [veri/README.md](veri/README.md): derleme kuralları ve klasör düzeni
- [veri/KAYNAKLAR.json](veri/KAYNAKLAR.json): derlemede kullanılan kaynaklar
- `veri/kaynak/_yonetim/`: indirme betikleri, kayıtlar, kalite raporu ve `yol_esleme.tsv` (git'e girmez)

## 1. Özet

- **Önbellekteki verinin büyük kısmı sözlük içeriği değil.** 196 GB'ın yaklaşık 187 GB'ı web metni, konuşma ve LLM derlemi. Bunlar sözlüğe tanım ya da ilişki katmaz; yalnızca sıklık saymakta işe yararlar.
- **Derlemede zaten kullanılan 8 dosya değişmedi.** Bunlar kenet, vikisozluk, esanlam, atasozu-deyim, derlemtr-10000, frequencywords-50k, etkisiz-kelimeler ve yanlis-yazim. `.onbellek/` artık yalnızca bunları içeriyor.
- **Eklenmeye değer kaynaklar:**
  - FrequencyWords tam liste: +22,5 bin sözcüğe sıklık sırası
  - UD ağaç bankaları: +43 bin çekimli biçim → kök
  - TurkishWordNet alan sözlükleri: 40 bin tanım, 3,5 bin yeni terim
  - mythes-tr ve ConceptNet: eş/zıt anlam; ikisi de gürültülü. Süzülüp elle gözden geçirildi; 176 eş ve 149 zıt çift eklendi (bölüm 7.2 ve 7.3).
- **TDK kökenli Hugging Face setlerinin hiçbiri kullanılamaz.** TDK'nın kopyası, kopyanın kopyası ya da yapay zekâ üretimi oldukları için silindiler. Yalnızca erogluegemen kaldı; bu set `yerel/ham/word_data_all.csv` ile aynı.
- **Tatoeba silindi.** Örnek cümle verimi çok düşük çıktı.
- **Kök sözlüklerinden tür listeleri üretildi:** `veri/islenmis/tur/`.

## 2. Yöntem

1. sozluk.db'nin boşlukları SQL ile sayıldı (bölüm 3).
2. Her kaynağın lisansı, depodaki `LICENSE`/`COPYING` dosyasından ya da Hugging Face veri kartındaki `license:` alanından okundu. Dosyada lisans bulunamayan kaynaklar **"doğrulanmadı"** diye işaretlendi; tahmin yürütülmedi.
3. Sözlük katkısı ölçülürken kaynak sözcükleri, sozluk.db'deki `kelime.anahtar` değerleriyle karşılaştırıldı. Karşılaştırmadan önce iki taraf da aynı biçime getirildi: Türkçe küçük harf ve NFC.
4. TDK kökenli setlerin tanımları sozluk.db'deki tanımlarla iki ölçüyle karşılaştırıldı: birebir eşitlik ve sözcük kümesi benzerliği (Jaccard). Ayrıca rastgele örnekler elle okundu.
5. Sayılar 2026-12-04 tarihli sozluk.db'ye göredir (şema sürümü 2, 25 kaynak).

## 3. sozluk.db'nin mevcut boşlukları

| Ölçü | Değer |
|---|---:|
| Sözcük (`kelime`) | 129.516 |
| Sıklık sırası olmayan sözcük | **116.217** (41.811'i çok sözcüklü) |
| Tanım (`tanim`) | 232.224 |
| Örnek cümlesi olmayan tanım | **168.513** |
| Tanımı olmayan sözcük | 9.202 |
| Eş anlam / zıt anlam ilişkisi | 99.750 / 7.070 |
| Çekimli biçim → kök (`cekim`) | 106.314 |

## 4. Kaynak envanteri

**Durum sütununun anlamı:**
- **kullanılıyor:** sozluk.db derlemesine giriyor.
- **aday:** eklenmesi önerilir.
- **işlendi:** `veri/islenmis/` altında ara ürün olarak var.
- **başvuru:** saklanıyor ama derlemeye girmeyecek.
- **hariç:** kullanılmayacak.
- **eksik:** indirme yarım kaldı.
- **silindi:** diskten kaldırıldı.

Yollar `veri/` dizinine göredir.

### 4.1 Sözlük kaynakları (`kaynak/sozluk/`)

| Kaynak | Lisans | Boyut | İçerik ve nitelik | Durum |
|---|---|---:|---|---|
| [StarlangSoftware/TurkishWordNet](https://github.com/StarlangSoftware/TurkishWordNet) | LICENSE: GPL-3.0; README: CC BY-SA 4.0 (çelişkili) | 278 MB | `kenet.xml`, `.onbellek/kenet.xml` ile birebir aynı. Ek olarak 38 alan sözlüğü (sağlık, ekonomi, spor…) var: **40.451 tanım** ve sözlükte olmayan **3.512 sözcük** (ablasyon, adenovirüs…). Bazı girdiler çekimli biçim (`açılan`, `açıdan`). | kenet kullanılıyor; alan sözlükleri **aday** (süzerek) |
| [maidis/mythes-tr](https://github.com/maidis/mythes-tr) | LGPL-2.1 | 15 MB | 62.663 eş anlam çifti; mevcut ilişkilerde olmayan **18.116** çift. `relations.txt` ayrıca 29.672 yeni çift veriyor. **Gürültülü:** düğüm–iplik, baba–usul, bakıcı–ege. Tek sözcüklük TDK tanımlarından türetilmiş görünüyor. | **kullanıldı** (süzülerek; bölüm 7.2 ve 7.3) |
| [ConceptNet 5.7](https://github.com/commonsense/conceptnet5/wiki/Downloads) | CC BY-SA 4.0 | 475 MB | Türkçe Synonym/Antonym ilişkileri: 2.341 eş, 828 zıt; yeni olanlar **+677 eş, +210 zıt**. Hatalı çiftler var (istemek–sormak, emniyet–zabıta). | **kullanıldı** (süzülerek; bölüm 7.2 ve 7.3) |
| [StarlangSoftware/Dictionary](https://github.com/StarlangSoftware/Dictionary) | GPL-3.0 | 11 MB | `turkish_misspellings.txt` derlemede kullanılıyor. `turkish_dictionary.txt`: 62.120 kök ve tür etiketleri; sözlükte olmayan 16.282 kök çoğunlukla ad ve fiil gövdesi. | yazım yanlışı listesi kullanılıyor; kök listesi **işlendi** (tür listeleri) |
| [erhanmeydan/yoresel-kelimeler](https://github.com/erhanmeydan/yoresel-kelimeler) | MIT (depo); veri kökeni incelenmeli | 2,7 MB | Örnek (seed) kayıtlar: 59 madde. README, kayıtların TDK Yöresel Ağız Sözlüğü'nden derlendiğini söylüyor. | kullanılıyor (kaynak 24) |
| [ooguz/turkce-kufur-karaliste](https://github.com/ooguz/turkce-kufur-karaliste) | CC BY-SA 4.0 | 176 KB | Küfür ve hakaret listesi. Fazla geniş: "allah", "ahmak", "abaza" gibi sözcükleri de içeriyor. | başvuru; kaba söz etiketi eklenecekse elle ayıklanarak |
| [imserhatdemir/turkish-toxic-language-lexicon](https://github.com/imserhatdemir/turkish-toxic-language-lexicon) | CC BY 4.0 (README) | 248 KB | Zararlı dil sözlüğü. | başvuru |
| [SentiTurkNet](http://myweb.sabanciuniv.edu/rdehkharghani/sentiturknet-3/) | doğrulanmadı | 3,1 MB | Türkçe WordNet synset'lerine duygu (polarite) puanları. | başvuru |
| [Vikisöz atasözleri](https://tr.wikiquote.org) | CC BY-SA (Wikimedia) | 8 KB | Tek sayfalık XML dökümü. | başvuru; atasözleri zaten Vikisözlük'ten geliyor |
| [OmerKuru/old_turkish_words](https://huggingface.co/datasets/OmerKuru/old_turkish_words) | veri kartında yok | 10 MB | Osmanlıca sözcük anlamları, sohbet (soru-cevap) biçiminde ince ayar verisi. Kökeni belirsiz. | başvuru |

### 4.2 TDK kökenli setler (`kaynak/sozluk/tdk-kokenli/`)

| Kaynak | Lisans iddiası | Bulgu | Durum |
|---|---|---|---|
| [Ba2han/TDK_Sozluk-Turkish-v2](https://huggingface.co/datasets/Ba2han/TDK_Sozluk-Turkish-v2) | MIT | 133.340 satır. Tanımların **%66,6'sı sozluk.db'dekiyle birebir aynı**, ortalama benzerlik 0,88. Yani TDK'nın kopyası ve MIT iddiası geçersiz. Örneklerin yalnızca %34'ü dolu. `ai_ornek` sütunu Gemma-3-4B ile üretilmiş ve uydurma bilgi içeriyor ("enterograf … özel bir ilaçtır"). | **silindi** |
| [Ba2han/TDK_Olmayan_Sozluk-Turkish](https://huggingface.co/datasets/Ba2han/TDK_Olmayan_Sozluk-Turkish) | MIT ("Qwen ile üretildi, TDK değildir") | 133.341 satır; madde listesi v2 ile aynı, yani TDK'nınki. Tanımlar LLM ile yeniden yazılmış: %54'ünün TDK ile benzerliği < 0,2. Yer yer yanlış: "ukraynaca: Ukraynaca ile yazılmış olan", "uygur türkçesi: Uygur Türkçesiyle kaleme alınmış olan". Örneklerin tamamı yapay. Sözlükte olmayan 10.906 madde v2'de de aynen var. | **silindi** |
| [esrakoc/tdk-vector-store](https://huggingface.co/datasets/esrakoc/tdk-vector-store) | MIT | `processed_tdk.json` içeriğinin **%84'ü Ba2han v2 ile aynı** (TDK + Gemma örnekleri). Geri kalan 1,3 GB, gömme (embedding) dosyası ve FAISS indeksi. | **silindi** |
| [Napier437/TdkTurkish-EnglishDataset_GoogleTranslate_](https://huggingface.co/datasets/Napier437/TdkTurkish-EnglishDataset_GoogleTranslate_) | veri kartında yok | TDK madde başlarının Google Translate ile İngilizce karşılıkları (83 bin satır). Tek dilli sözlük için değersiz. | **silindi** |
| [erogluegemen/TDK_Turkish_Words](https://huggingface.co/datasets/erogluegemen/TDK_Turkish_Words) | CC0-1.0 iddiası; içerik TDK | `yerel/ham/word_data_all.csv` ile **aynı dosya** (92.410 satır). Tek fark 37.286. satırda: yereldeki kopyada bir örnekte "TDK" yerine "BHDR" yazıyor. | başvuru (yinelenen kopya) |
| [elifozgeyilmaz/tdk-turkdili-2026-heldout](https://huggingface.co/datasets/elifozgeyilmaz/tdk-turkdili-2026-heldout) | other | Erişim izinli (gated) set; yazar onayı beklendiği için yalnızca meta dosyaları indi (20 KB). | hariç |

### 4.3 Morfoloji (`kaynak/morfoloji/`)

| Kaynak | Lisans | Boyut | İçerik ve nitelik | Durum |
|---|---|---:|---|---|
| [ahmetaa/zemberek-nlp](https://github.com/ahmetaa/zemberek-nlp) | Apache-2.0 | 135 MB | `master-dictionary.dict` 29.284 kök ve tür etiketleri. Ayrıca özel ad, yer adı, kısaltma ve gayriresmî sözcük sözlükleri. Sözlükte olmayan kök yalnızca 877. | **işlendi** (tür listeleri) |
| [coltekin/TRmorph](https://github.com/coltekin/TRmorph) | MIT | 4,7 MB | Türlere ayrılmış lexc sözlükleri (ad, eylem, sıfat, özel ad, kısaltma…). İşaretleme içeriyor (`@DEL@`, `^s…`, `üst:alt`); bunlar temizlendi. | **işlendi** |
| [hrzafer/nuve](https://github.com/hrzafer/nuve) | MIT | 3 MB | `root.txt`: 27.380 kök, tür ve köken dili bilgisiyle. | **işlendi**; köken bilgisi `kelime_ek` için ayrıca aday |
| [unimorph/tur](https://github.com/unimorph/tur) | CC BY-SA 3.0 | 33 MB | UniMorph çekim tabloları (kök, biçim, özellikler). | **aday** (`cekim` tablosu) |
| [ai-ku/TrMor2018](https://github.com/ai-ku/TrMor2018) | MIT | 89 MB | Biçimbirim çözümlemeli derlem. | başvuru |
| [google-research/turkish-morphology](https://github.com/google-research/turkish-morphology) | Apache-2.0 | 3,5 MB | Biçimbilim çözümleyicisi ve sözlüğü. | başvuru |
| [StarlangSoftware/TurkishMorphologicalAnalysis](https://github.com/StarlangSoftware/TurkishMorphologicalAnalysis) | GPL-3.0 | 14 MB | Biçimbilim çözümleyicisi. | başvuru |
| [turkish-nlp-suite/turkish-morph-analysis](https://huggingface.co/datasets/turkish-nlp-suite/turkish-morph-analysis) | doğrulanmadı | 17 MB | Çözümlemeli cümleler. | başvuru |

### 4.4 Ağaç bankaları (`kaynak/agac/`)

| Kaynak | Lisans | Boyut | İçerik ve nitelik | Durum |
|---|---|---:|---|---|
| [UD_Turkish-*](https://github.com/UniversalDependencies): Atis, BOUN, FrameNet, GB, IMST, Kenet, Penn, PUD, Tourism, German-SAGT | Her ağaç bankası kendi lisansıyla; BOUN ve Kenet CC BY-SA 4.0 | ~80 MB | Biçim ve kök (lemma) çiftleri: 57.810 eşleme; bunların **43.428'i `cekim` tablosunda yok**. Fiil kökleri gövde olarak geliyor (`bitir`); `bitirmek` biçimine çevrilmesi gerekiyor. | **aday** |
| [google-research-datasets/turkish-treebanks](https://github.com/google-research-datasets/turkish-treebanks) | Apache-2.0 | 8,4 MB | Ağaç bankası. | başvuru |
| [universal-dependencies (HF)](https://huggingface.co/datasets/universal-dependencies/universal_dependencies) | ağaç bankasına göre değişir | 13 MB | UD'nin Hugging Face kopyası. | başvuru (yinelenen) |
| [enesyila/UD_Ottoman_Turkish-DUDU](https://huggingface.co/datasets/enesyila/UD_Ottoman_Turkish-DUDU) | doğrulanmadı | 2,1 MB | Osmanlı Türkçesi ağaç bankası. | başvuru |

### 4.5 Sıklık (`kaynak/siklik/`)

| Kaynak | Lisans | Boyut | İçerik ve nitelik | Durum |
|---|---|---:|---|---|
| [hermitdave/FrequencyWords](https://github.com/hermitdave/FrequencyWords) | Kod MIT; veri CC BY-SA 4.0 | 2,0 GB | Derlemde ilk 50 bin sözcük kullanılıyor. `tr_full.txt` 2.035.629 satır; sıklığı 5 ve üstü olan 571 bin sözcük, sırası olmayan **22.536 sözcüğü kapsıyor**. Klasörün çoğu başka dillere ait; atılabilir. | 50k kullanılıyor; tam liste **aday** (en ucuz kazanç) |
| [ahmetax/derlemtr](https://github.com/ahmetax/derlemtr) | MIT | 53 MB | Derlemde ilk 10 bin kullanılıyor; depoda trigram modeli ve betikler de var. | kullanılıyor |
| [ahmetax/trstop](https://github.com/ahmetax/trstop) | MIT | 388 KB | Etkisiz sözcükler. | kullanılıyor |

### 4.6 Yazım (`kaynak/yazim/`)

| Kaynak | Lisans | Boyut | İçerik ve nitelik | Durum |
|---|---|---:|---|---|
| [tdd-ai/hunspell-tr](https://github.com/tdd-ai/hunspell-tr) | MPL-2.0 | 51 MB | Hunspell `.dic` ve `.aff` dosyaları. Tür bilgisi yok. | başvuru (yazım listesi doğrulaması) |
| [StarlangSoftware/TurkishSpellChecker](https://github.com/StarlangSoftware/TurkishSpellChecker) | GPL-3.0 | 206 MB | N-gram ve bağlam listeleri. | başvuru |

### 4.7 Derlemler (`derlem/`)

Bu kaynakların hiçbiri sözlüğe doğrudan içerik vermez. Tek olası kullanımları, sırası olmayan sözcükler ve deyimler için sıklık saymak.

| Kaynak | Lisans | Boyut | Not | Durum |
|---|---|---:|---|---|
| [turkish-nlp-suite/OzenliDerlem](https://huggingface.co/datasets/turkish-nlp-suite/OzenliDerlem) | doğrulanmadı | 4,6 GB | Temiz metin; kalite denetiminde elle "iyi" kabul edildi. | sıklık için aday |
| [turkish-nlp-suite/AkademikDerlem](https://huggingface.co/datasets/turkish-nlp-suite/AkademikDerlem) | doğrulanmadı | 3,8 GB | Akademik metin; elle "iyi" kabul edildi. | sıklık için aday |
| [turkish-nlp-suite/BellaTurca](https://huggingface.co/datasets/turkish-nlp-suite/BellaTurca) | CC BY-SA 4.0 | 87 MB | İndirme **"disk dolu" hatasıyla yarım kaldı** (5 dosya). | eksik |
| [turkish-nlp-suite/MusteriYorumlari](https://huggingface.co/datasets/turkish-nlp-suite/MusteriYorumlari) | doğrulanmadı | 13 MB | Müşteri yorumları. | başvuru |
| [mrfg/turkish-court-decisions](https://huggingface.co/datasets/mrfg/turkish-court-decisions) | doğrulanmadı | 5,2 GB | Mahkeme kararları; elle "iyi" kabul edildi. | sıklık için aday (hukuk alanı) |
| [yakdas/turklink-corpus](https://huggingface.co/datasets/yakdas/turklink-corpus) | doğrulanmadı | 48 GB | Vikipedi makaleleri ve Wikidata grafı. | başvuru (Wikidata etiketleri özel ad için aday olabilir) |
| [Ethosoft/Turkish_corpus](https://huggingface.co/datasets/Ethosoft/Turkish_corpus) | MIT | 8,7 GB | Genel metin. | başvuru |
| [hasankursun/turkish-corpus-100b](https://huggingface.co/datasets/hasankursun/turkish-corpus-100b) | Apache-2.0 | 2,1 GB | Genel metin (kısmi). | başvuru |
| [moganai/mogan-turkish-web](https://huggingface.co/datasets/moganai/mogan-turkish-web) | ODC-BY | 26 GB | Web metni. | başvuru |
| [fthbrmnby/turkish_product_reviews](https://huggingface.co/datasets/fthbrmnby/turkish_product_reviews) | doğrulanmadı | 24 MB | Ürün yorumları. | başvuru |
| [gaydmi/old-turkic-corpus](https://huggingface.co/datasets/gaydmi/old-turkic-corpus) | doğrulanmadı | 11 MB | Eski Türkçe metinler. | başvuru |
| [Leipzig tur_news_2020_1M](https://corpora.uni-leipzig.de/) | Leipzig Corpora Collection koşulları; doğrulanmadı | 202 MB | 1 milyon haber cümlesi ve sözcük sıklıkları. | sıklık için aday |
| [issai/Turkish_Speech_Corpus](https://huggingface.co/datasets/issai/Turkish_Speech_Corpus) | MIT | 20 GB | Konuşma (ses). | başvuru; sözlüğe katkısı yok |
| [ulaspolat/tsc-tr-filtered-94h](https://huggingface.co/datasets/ulaspolat/tsc-tr-filtered-94h) | MIT | 15 GB | Konuşma (ses). | başvuru; sözlüğe katkısı yok |
| [tascib/turkish-llm-dataset](https://huggingface.co/datasets/tascib/turkish-llm-dataset) | CC BY-SA 4.0 | 54 GB | LLM talimat verisi. İndirme **"disk dolu" hatası verdi**. | eksik / başvuru |
| [turkish-nlp-suite/TrGLUE](https://huggingface.co/datasets/turkish-nlp-suite/TrGLUE) | doğrulanmadı | 173 MB | Değerlendirme kıyaslaması. | başvuru |

### 4.8 Araç depoları (`arac/`)

Bunlar kod ağırlıklı depolar ve yalnızca başvuru için tutuluyor:

| Depo | Lisans | Not |
|---|---|---|
| [akana](https://github.com/altaidevorg/akana) | MIT / Apache-2.0 | Zemberek sözlüğünün bir kopyasını içeriyor. |
| [fixy](https://github.com/Fixy-TR/fixy) | MIT | 4 GB; büyük kısmı model ağırlıkları. |
| [mukayese](https://github.com/alisafaya/mukayese) | MIT | |
| [vnlp](https://github.com/vngrs-ai/vnlp) | AGPL-3.0 | `turkish_known_words_lexicon.txt` 111 bin sözcük içeriyor; yazım listesi doğrulaması için kullanılabilir. |
| [tonga](https://github.com/ulughann/tonga) | MIT | |
| [StarlangSoftware/TurkishDeasciifier](https://github.com/StarlangSoftware/TurkishDeasciifier) | GPL-3.0 | |
| [emres/turkish-deasciifier](https://github.com/emres/turkish-deasciifier) | doğrulanmadı | |
| [Turkish-Word2Vec](https://github.com/akoksal/Turkish-Word2Vec) | MIT | |
| [TurkishNLPGuide](https://github.com/nanelimon-organization/TurkishNLPGuide) | MIT | Kaynak listesi. |
| [awesome-turkish-datasets](https://github.com/bilalabic/awesome-turkish-datasets) | doğrulanmadı | Kaynak listesi. |
| [turkish-nlp-resources](https://github.com/agmmnn/turkish-nlp-resources) | doğrulanmadı | Kaynak listesi. |
| [Turkish-NLP](https://github.com/ozturkoktay/Turkish-NLP) | doğrulanmadı | Kaynak listesi. |

## 5. Silinen kaynaklar

| Kaynak | Silinme tarihi | Neden |
|---|---|---|
| [beratcmn/tatoeba-tr-en](https://huggingface.co/datasets/beratcmn/tatoeba-tr-en) (65 MB) | 2026-12-04 | Örnek cümle verimi çok düşük. Örneği olmayan tek anlamlı 34.813 sözcüğün yalnızca 2.051'i Tatoeba'da geçiyor; eşleşenlerin çoğu da "benim", "geldi" gibi çekimli girdiler. Örnek cümleler anlama göre değil sözcüğe göre eşleşir. |
| Tatoeba Türkçe dökümü `tur_sentences.tsv.bz2` (8,2 MB) | 2026-12-04 | Aynı Tatoeba verisi: 750 bin cümle. Leipzig dosyalarıyla birlikte durduğu için yanlış sınıflanmıştı. |
| Ba2han/TDK_Sozluk-Turkish-v2 (43 MB) | 2026-12-04 | TDK'nın kopyası; yapay zekâ örnekleri uydurma bilgi içeriyor (bkz. 4.2). |
| Ba2han/TDK_Olmayan_Sozluk-Turkish (14 MB) | 2026-12-04 | TDK madde listesinin LLM ile yeniden yazılmış hâli; tanımlarda hatalar var (bkz. 4.2). |
| esrakoc/tdk-vector-store (1,3 GB) | 2026-12-04 | Ba2han v2'nin yinelenmesi ve gömme dosyaları. |
| Napier437/TdkTurkish-EnglishDataset_GoogleTranslate_ (2,5 MB) | 2026-12-04 | Makine çevirisi, iki dilli; kapsam dışı. |

Önceki oturumlarda indirilmiş, ama 2026-12-04'te diskte bulunmayan setler:
- [MercanAI/turkce-sft-qa-3.7m](https://huggingface.co/datasets/MercanAI/turkce-sft-qa-3.7m)
- [altaidevorg/fineweb-2-turkish-categorized](https://huggingface.co/datasets/altaidevorg/fineweb-2-turkish-categorized)
- [hazal/Turkish-Biomedical-corpus-trM](https://huggingface.co/datasets/hazal/Turkish-Biomedical-corpus-trM)

İndirme kaydında üçü de "OK" görünüyor. Kalite raporu altaidevorg setini hâlâ "tam" diye listeliyor.

## 6. Hariç tutulanlar (indirilmeyen ya da derlemeye alınmayan)

`kaynak/_yonetim/haric_kaynaklar.json`'dan:

| Kaynak | Neden |
|---|---|
| [csariyildiz/turkish-wordlist](https://huggingface.co/datasets/csariyildiz/turkish-wordlist) | Vikipedi'den ham yüzey biçimleri; URL ve viki kalıntıları var, sıklık bilgisi yok. |
| [hazal/Turkish-Biomedical-corpus-trM](https://huggingface.co/datasets/hazal/Turkish-Biomedical-corpus-trM) | PDF'ten çıkarılmış ve bozuk (fazla boşluk, kırık tablolar). |
| [ytu-ce-cosmos/Cosmos-Turkish-Corpus-v1.0](https://huggingface.co/datasets/ytu-ce-cosmos/Cosmos-Turkish-Corpus-v1.0) | Gürültülü web derlemi (forum ve haber karışık). |
| [dcx514ai/corpus_dataset_en_tr](https://huggingface.co/datasets/dcx514ai/corpus_dataset_en_tr) | İngilizce-Türkçe karışık, kökeni belirsiz. |
| bysismo (talimat seti) | Şablondan üretilmiş yapay cümleler. |
| [elifozgeyilmaz/tdk-turkdili-2026-heldout](https://huggingface.co/datasets/elifozgeyilmaz/tdk-turkdili-2026-heldout) | Erişim izinli (gated); yazar onayı gelmedi. |
| [altaidevorg/fineweb2-hq-turkish](https://huggingface.co/datasets/altaidevorg/fineweb2-hq-turkish), [serdarcaglar/kiraat](https://huggingface.co/datasets/serdarcaglar/kiraat), [cloud0day3/alania-synthetic-speech-tr](https://huggingface.co/datasets/cloud0day3/alania-synthetic-speech-tr) | İndirme kuyruğundaydı; kayıtta bir sonuç yok ve diskte bulunmuyor. |

Kullanılmayan kaynaklar ([veri/README.md](veri/README.md)'ye göre): sozluk.gov.tr'den doğrudan indirme, kelimelen.com ve TS Corpus.

## 7. Bulgular

1. **Sıklık en büyük boşluk ve en ucuz kazanç.** Sözcüklerin %90'ının sıklık sırası yok. FrequencyWords tam listesi zaten kullanılan bir kaynağın büyük sürümü, yani yeni bir lisans getirmiyor; 22.536 sözcüğe sıra verir. Geri kalanın 41.811'i çok sözcüklü madde. Bunlar ancak büyük derlemlerde (OzenliDerlem, AkademikDerlem, Leipzig haber) ifade sayımıyla sıralanabilir.
2. **Örnek cümle açığı dış kaynaklardan güvenle kapatılamaz.** Tatoeba'nın verimi düşük. LLM üretimi örnekler (Ba2han, esrakoc) uydurma bilgi içeriyor. Derlemden seçilen cümle ise sözcüğün hangi anlamında kullanıldığını garanti etmez. Bu açık ancak anlam eşleştirme yapılırsa ya da elle kapatılabilir.
3. **Çekim tablosu büyütülebilir.** UD ağaç bankaları 43 bin yeni biçim→kök eşlemesi verir (CC BY-SA 4.0). UniMorph `tur` de bir başka aday.
4. **Eş anlam kaynakları gürültülü.** mythes-tr ve ConceptNet'te belirgin yanlış çiftler var. Tek başına alınırlarsa ilişki kalitesi düşer. Öneri: yalnızca iki kaynağın onayladığı çiftler, ya da KeNet/Vikisözlük ile çelişmeyenler alınsın.
5. **TurkishWordNet alan sözlükleri gerçek yeni içerik.** 40 bin tanım içeriyor; terim kapsamını artırır. Lisansı kenet ile aynı belirsizliği taşıyor: LICENSE GPL-3.0, README CC BY-SA 4.0.
6. **TDK kökenli Hugging Face setlerinin "MIT" ve "CC0" lisans iddiaları güvenilir değil.** İçerik ölçülebilir biçimde TDK'dan geliyor. `yerel/ham/` dosyalarının lisans sorunu ([veri/README.md](veri/README.md) uyarısı) bu setlerle çözülmüyor.
7. **`yerel/ham/word_data_all.csv` elle değiştirilmiş görünüyor.** Hugging Face'teki erogluegemen kopyasından tek farkı, bir örnek cümlede "TDK"nın "BHDR" olması (37.286. satır). Kökeni belgelenmeli.
8. **Kök sözlükleri sözlüğe az içerik katıyor ama tür tutarlılığı için değerli.** Dört kaynaktan üretilen tür listeleri (`veri/islenmis/tur/`) sozluk.db ile karşılaştırıldı:
   - En az iki kaynağın onayladığı adların %99'u (19.828 / 20.005) sözlükte aynı türle var.
   - Sözlükte hiç olmayanlar: 3.581 ad, 659 sıfat, 388 eylem. Ama bunların yalnızca 144 ad, 42 sıfat ve 29 eylemi en az iki kaynakça onaylanıyor; gerisi tek kaynağa dayanıyor. Yani yeni sözcük katkısı küçük.
   - Edat, bağlaç ve sayı türlerinde "sözcük var, tür farklı" oranı yüksek. sozluk.db'deki tür atamaları gözden geçirilmeli.
   - Ayrıntılı sayımlar: `veri/islenmis/tur/OZET.md`.
9. **İndirmenin bir kısmı disk dolunca yarım kaldı.** BellaTurca ve tascib'de "No space left on device" hatası alındı; bu klasörler eksik olabilir.

### 7.1 Tür listesi adaylarının ayıklanması (2026-12-04)

En az iki kök sözlüğünde geçen ama sozluk.db'de bulunmayan 215 aday (144 ad, 42 sıfat, 29 eylem) tek tek incelendi:

| Sonuç | Adet | Örnek | Ne yapıldı |
|---|---:|---|---|
| Kesik bileşik kökü (iyelik eki atılmış) | 39 | atasöz→atasözü, gözyaş→gözyaşı | atıldı |
| Bitişik yazılmış ayrı biçim | 40 | başetmek→baş etmek, yokolmak→yok olmak | 39'u `yerel/yanlis_dogru.tsv`'ye eklendi. `kargaburun` TDK'da bitişik de geçebildiği için eklenmedi. |
| Zaten yanlış yazım listesinde | 15 | buzdolap, hapisane, çukulata | atıldı |
| Şapkalı biçim (şapkasızı sözlükte var) | 10 | medenî, nihaî | atıldı |
| Yazım varyantı | 10 | döküman, traş, simulasyon | atıldı |
| Geriye kalan | 101 | | 53'ü tanım yazılarak `yerel/sozluk.tsv`'ye eklendi (botoks, endorfin, gigabayt, modellemek…). 48'i atıldı (`pazu` sonradan çıkarıldı; aynı anlam `pazı` maddesinde var): TDK'da ayrı yazılanlar (gök bilimi, iş birliği), kesik bileşikler (gökkuşak, insanoğul), öz-/ön- önekli belirsizler, yabancı yazımlar (piranha, twit) ve emin olunamayanlar. |

Eklenen tanımlar Katip'e aittir (AGPL-3.0). sozluk.db yeniden derlendi; tanımlar ve yanlış→doğru çiftleri veritabanında.

### 7.2 Eş/zıt anlam adaylarının süzülmesi (2026-12-04)

mythes-tr (`th_tr_TR_v2.dat`, `relations.txt` ve `viki_rels.txt`) ile ConceptNet 5.7'nin Türkçe `Synonym` ve `Antonym` kenarları birleştirildi. Ardından sozluk.db ile karşılaştırıldı.

- **Ham adaylar:** 65.213 eş ve 1.129 zıt çift.
- **Sözlükte bulunmayan sözcük içerenler:** 14.067 eş ve 425 zıt çift. Bunlar atıldı.
- **Zaten kayıtlı olanlar:** 32.440 eş ve 348 zıt çift.
- **Yeni adaylar:** 18.706 eş ve 356 zıt çift.

**Otomatik süzgeç.** Bir çift ancak aşağıdaki koşulların hepsini sağlarsa ilerledi:

- İki sözcüğün en az bir ortak türü olmalı (ad–ad, sıfat–sıfat…).
- Çift, sözlükte karşıt ilişkiyle kayıtlı olmamalı.
- Biri ötekinin yazım varyantı olmamalı. Varyant ölçütü: şapka ve boşluk atılınca aynı olmak, biri ötekini içermek ya da arada tek harf fark olması (ahiret~ahret, cam göbeği~camgöbeği).
- Eş anlamlar için ikinci bir onay gerekti. İki yol vardı:
  - **mythes ve tanım onayı:** b sözcüğü, sozluk.db'de a'nın bir tanımının tamamı ya da son virgül öğesi olmalı. TDK eş anlamlıyı tanımın sonuna yazar; ilk denemede tanımın herhangi bir yerinde geçmeyi saymak birinci~yer, niyobyum~oksijen gibi çiftleri geçirdi.
  - **ConceptNet ve bir başka onay:** mythes, tanım ya da sözlükteki en az iki ortak eş anlamlı.
- Zıt anlamlar için ikinci onay aranmadı; bu iki kaynaktan gelen bütün zıt adaylar elle incelendi. ConceptNet ile mythes'in birlikte onayladığı yalnızca 2 zıt çift vardı.

**Elle gözden geçirme.** Süzgeçten 5.236 çift geçti ve hepsi tek tek okundu. Şunlar elendi:

- yanlış ya da yalnızca ilgili çiftler (abajur~lamba, ait~baltık, hala~teyze),
- tür ve anlam kayması (güvence~mutemet),
- ağız ya da çok seyrek biçimler (abla~bılla, gapız~karpuz),
- tanımdan yanlış çıkarılmış öğeler (geçmek~kalkmak),
- emin olunamayan çiftler.

| Grup | Aday | Kabul |
|---|---:|---:|
| Eş: mythes ve tanım (tek yönlü) | 4.632 | 1.595 |
| Eş: mythes ve tanım (iki yönlü) | 164 | 105 |
| Eş: ConceptNet ve başka bir onay | 159 | 109 |
| Zıt: -lı/-sız, gayri-/na- biçim çiftleri | 61 | 60 |
| Zıt: ConceptNet | 95 | 72 |
| Zıt: ConceptNet ve mythes | 2 | 2 |
| Zıt: yalnız mythes | 123 | 42 |
| **Toplam** | **5.236** | **1.809 eş, 176 zıt** |

Derleyici, ilişki sözcüklerinde en çok 3 sözcük ve 40 karakter kabul ediyor. Bu yüzden 12 deyim çifti (ah u zar etmek~ağlamak, eli ermez gücü yetmez~çaresiz…) çıkarıldı; dosyalara **1.797 eş, 176 zıt** çift girdi. Bu ilk derlemeden sonra sozluk.db'deki eş anlam ilişkileri 99.750'den 101.547'ye, zıt anlam ilişkileri 7.070'ten 7.246'ya çıktı.

Sonuç: mythes'in tek başına verdiği eş anlamlıların yaklaşık üçte ikisi kullanılamaz. Tanım onaylı grupta bile adayların yalnızca %34'ü kabul edildi. ConceptNet'in zıt anlamları daha temiz (%76 kabul); hataları çoğunlukla Vikisözlük ayrıştırma kalıntıları (uyu~uyuma, kıl~kılma).

### 7.3 Kaynak ayrımı ve ikinci eleme (2026-12-08)

7.2'de kabul edilen 1.973 çift ilk hâlinde "Katip" (AGPL-3.0) kaynağıyla etiketlenmişti. Bu hem lisansı yanlış gösteriyor hem de çiftlere en yüksek önceliği veriyordu.

- **Kaynak ayrımı.** Her çift mythes-tr deposunda (`491563f`) ve ConceptNet 5.7 dökümünde yeniden arandı; kaynağı bulunamayan çift kalmadı. Çiftler artık `yerel/mythes-tr/` ve `yerel/conceptnet/` altında, en düşük öncelikli iki ayrı kaynaktır. İki kaynakta da geçenler iki etiketi de taşır.
- **Yazım ikizleri: 157 çift çıkarıldı.** Sözcüğün yalnızca şapka, boşluk, kesme ya da ı/i farkıyla ayrılan biçimi zaten eş anlamlıysa (bilâkis~bilakis, başgöz olmak~baş göz olmak) ya da sözcük yanlış yazım listesindeyse (dükkan) yeni çift alınmadı.
- **Elle eleme: 43 çift çıkarıldı.** Bozuk yazılmış sözcükler (tercih elmek, tebesüm etmek) ve yanlış ya da yanıltıcı çiftler (nesne~özne, aile~avrat, borç etmek~borçlandırmak).
- **Köken elemesi: mythes-tr'den yalnızca 101 çift bırakıldı.** mythes-tr'nin ilişkilerinin bir bölümü TDK sözlüğünün tanımlarından otomatik çıkarılmıştır. Bu yüzden yalnızca Vikisözlük kökenli `veriler/viki_rels.txt` dosyasında geçen çiftler tutuldu; öteki 1.482 mythes-tr çifti (1.464 eş, 18 zıt) çıkarıldı. ConceptNet'te de geçenler ConceptNet etiketiyle kaldı.

| Kaynak | Eş | Zıt |
|---|---:|---:|
| mythes-tr (`viki_rels.txt`) | 81 | 20 |
| ConceptNet | 103 | 130 |
| **Tekil toplam** | **176** | **149** |

Son durumda eş anlam ilişkileri 99.750'den 99.926'ya, zıt anlam ilişkileri 7.070'ten 7.219'a çıktı.

## 8. Öneriler (öncelik sırasıyla)

1. **FrequencyWords tam listesini kullan.** `tools/sozluk-derle`'de 50k yerine `tr_full` listesini oku; sıklık için bir alt eşik koy (örneğin ≥ 5).
2. **UD ağaç bankalarını yeni kaynak olarak ekle.** Hedef `cekim` tablosu; fiil gövdelerine -mak/-mek eklenmeli; noktalama, özel ad ve sayı satırları dışarıda bırakılmalı.
3. **TurkishWordNet alan sözlüklerini ekle.** Çekimli madde başları süzülmeli ve kenet ile aynı lisans notu taşımalı.
4. ~~**Eş/zıt anlam ilişkilerini çift onayla al.**~~ Yapıldı: 176 eş ve 149 zıt çift eklendi (bölüm 7.2 ve 7.3).
5. **Tür listelerini kullan.** En az iki kaynağın onayladığı ve sözlükte olmayan sözcükleri yazım listesine ekle; tür çelişkilerini rapor olarak çıkar.
6. **İfade sıklığını hesapla.** Deyim ve çok sözcüklü maddeler için OzenliDerlem, AkademikDerlem ve Leipzig'den sayım yapılabilir; bu ayrı ve daha büyük bir iş.
7. **Diskte yer aç.** Ses derlemleri (35 GB), tascib (54 GB) ve FrequencyWords'ün diğer dilleri sözlüğe katkı vermiyor; silinmeleri değerlendirilebilir.

## 9. Açık sorunlar

- **`_yonetim/` betikleri eski yolları kullanıyor.** İndirme ve kalite betikleri hâlâ `.onbellek/katalog/hf-mega` gibi yollara bakıyor. Eski ve yeni yolların karşılığı `veri/kaynak/_yonetim/yol_esleme.tsv` içinde.
- **mythes-tr'nin geri kalanı kullanılmamalı.** Projenin lisansı LGPL-2.1'dir, ama `viki_rels.txt` dışındaki ilişkilerinin bir bölümü TDK sözlüğünün tanımlarından otomatik çıkarılmıştır. Sözlükte yalnızca `viki_rels.txt` çiftleri vardır (bölüm 7.3).
- **Lisansı doğrulanmayan kaynaklar var.** turkish-nlp-suite setleri, mrfg, yakdas, Leipzig ve SentiTurkNet bunlardan; derlemeye girmeden önce veri kartları okunmalı.
