---
title: "Veri kaynakları"
description: "Katip'in dil özellikleri için incelenen Türkçe veri kaynaklarının lisans ve karar tasnifi."
---
# Katip — Türkçe Dil Kaynakları Tasnifi

> Bu dosya **Veri kaynakları** — Katip'in LLM gerektirmeyen dil özellikleri (sözlük, eş/zıt anlam, deyim, atasözü, kök bulma, çekim, yazım) için incelenen Türkçe dil kaynaklarının açık tasnifidir. Hangi kaynağın ne içerdiğini, hangi lisansla yayımlandığını ve Katip'te nasıl kullanıldığını (ya da neden kullanılmadığını) gösterir.
>
> Tarama tarihi: **1 Aralık 2026**. Lisanslar, kaynağın kendi LICENSE dosyası, veri kartı veya site koşullarından okunmuştur; okunamayanlar "doğrulanmadı" olarak işaretlidir. Bu belge hukuki görüş değildir.

Katip **AGPL-3.0** ile yayımlanır. Gömülen her veri kaydı kaynağıyla etiketlenir; her kaynak kendi lisansını korur. Derlenmiş veritabanının kaynak dökümü ve atıf metinleri [`veri/README.md`](https://github.com/bahadirdogru/katip/blob/main/veri/README.md) ve `veri/KAYNAKLAR.json` içindedir.

## Karar anahtarı

| Karar | Anlamı |
|-------|--------|
| **GÖMÜLÜ** | Lisansı yeniden dağıtıma açıkça izin veriyor; veri derleme hattıyla (`tools/sozluk-derle`) işlenip uygulamayla dağıtılır. |
| **DERLEME** | Çalışma zamanında değil, derleme/sınama aşamasında kullanılır (sözlük dosyası, sınama verisi, sıklık önceliği). |
| **BAĞLANTI** | Yararlı ama yeniden dağıtılamaz; yalnızca dış bağlantı olarak anılır, repoya ve uygulamaya alınmaz. |
| **ALINMADI** | Lisansı yok/uygunsuz, kaynağı telifli bir sözlükten kazınmış ya da çalışma zamanı gereksinimi (JVM, Python, ağır sinir ağı çatısı) Katip'e uymuyor. |
| **İNDİRİLİR** | Uygulamayla dağıtılmaz; kullanıcı isterse Ayarlar'dan indirir. |
| **ADAY** | Lisansı uygun; ihtiyaç olursa eklenebilir, şimdilik kullanılmıyor. |

Genel ilkeler:

1. **TDK kaynaklı kazıma veriler internetten indirilip gömülmez.** sozluk.gov.tr içeriği "Tüm hakları saklıdır"; ondan kazınan listeler depo lisansı ne derse desin türev risk taşır. **İstisna:** proje sahibinin sağladığı yerel derleme dosyaları (bkz. [10. bölüm](#10-yerel-derleme-dosyaları-veriyerelham)) proje sahibinin kararıyla depoya alınmıştır; bunların kökeni TDK biçimli görünmektedir ve lisans incelemesi proje sahibince sürdürülmektedir.
2. **Ticari olmayan (NC) lisanslı veriler gömülmez** (ör. UD Turkish-IMST).
3. **"Aynı lisansla paylaş" (CC BY-SA) veriler** kaynak ve lisans etiketiyle, atıf verilerek gömülür.
4. **Çalışma zamanında yalnızca Rust (ve web görünümünde WASM/JS) çalışır**; tek istisna, metin tanıma için ikiliye statik bağlanan Tesseract ve Leptonica'dır (C++/C). JVM veya Python gerektiren araçlar doğrudan kullanılmaz, yalnızca verilerinden veya tasarımlarından yararlanılır. Sinir ağları yalnızca isteğe bağlı indirilen modellerdir: saf Rust'ta (candle) çalışan GECTurk ve BERTurk tabanlı modeller ile ayrı bir `llama-server` sürecinde çalışan Bilge-embedding-1B ve Tesseract'ın Türkçe modeli ([5. bölüm](#5-yazım-denetimi-ve-düzeltme)). Hiçbiri uygulamayla dağıtılmaz.

---

## 1. Sözlükler (tanımlar)

| Kaynak | İçerik | Boyut | Lisans | Karar |
|--------|--------|-------|--------|-------|
| [KeNet — Türkçe WordNet](https://github.com/StarlangSoftware/TurkishWordNet) ([makale](https://aclanthology.org/2021.gwc-1.19/)) | Eş anlam kümeleri, her küme için tanım, örnek cümle, zıt/üst-alt anlam ilişkileri, sözcük türü | 77.330 küme, ~81 bin ayrı sözcük; `kenet.xml` 53,8 MB | Veri **CC BY-SA 4.0** (README), kod GPL-3.0 | **GÖMÜLÜ** (birincil kaynak) |
| [Vikisözlük](https://tr.wiktionary.org) — [kaikki.org dökümü](https://kaikki.org/trwiktionary/) | Tanım, tür, eş/zıt anlam, örnek; deyim ve atasözü kategorileri | 318.755 Türkçe sayfa (çekimli biçim sayfaları dâhil); ham döküm 44 MB (gz) | **CC BY-SA 4.0** | **GÖMÜLÜ** (çekimli biçim sayfaları ve çekim tabloları ayıklanarak) |
| [TDK Güncel Türkçe Sözlük](https://sozluk.gov.tr) | Tanım, deyim, atasözü, köken | ~76 bin madde başı | "© Türk Dil Kurumu — Tüm hakları saklıdır"; açık veri yok | **BAĞLANTI** ("TDK'da aç") |
| [ncarkaci/TDKDictionaryCrawler](https://github.com/ncarkaci/TDKDictionaryCrawler) | Yalnızca kelime listesi (TDK + Zemberek) | 76.187 kelime | Lisans belirtilmemiş; TDK'dan kazınmış | **ALINMADI** |
| [CanNuhlar/Turkce-Kelime-Listesi](https://github.com/CanNuhlar/Turkce-Kelime-Listesi) | Yalnızca kelime listesi (TDK yazım kılavuzu) | 76.186 kelime | Lisans belirtilmemiş; TDK'dan kazınmış | **ALINMADI** |
| Kemik "Kelime Anlamları" ([Kaggle](https://www.kaggle.com/oktayozturk010/dictionary-meanings-of-10535-turkish-words)) | Kelime + ilk anlam | 10.535 satır | "Unknown"; çevrimiçi bir sözlükten kazınmış | **ALINMADI** |
| [mertemin/turkish-word-list](https://github.com/mertemin/turkish-word-list) | Vikisözlük'ten madde başı listesi | 63.839 satır | Depoda lisans yok | **ALINMADI** (Vikisözlük dökümü zaten kapsıyor) |
| [Starlang Dictionary](https://github.com/StarlangSoftware/Dictionary) | Tür/biçimbilim bayraklı kelime listesi | 62.120 satır | GPL-3.0 | **ADAY** |
| [erhanmeydan/yoresel-kelimeler](https://github.com/erhanmeydan/yoresel-kelimeler) ([site](https://yoresel-kelimeler.web.app)) | İllere göre yöresel kelime, deyim ve atasözü haritası (topluluk katkılı web uygulaması). Depoda yalnızca örnek kayıtlar var (`scripts/seed-entries.ts`); asıl içerik sitenin veritabanında, depoda değil | 99 örnek kayıt: 59 kelime, 40 deyim/atasözü | Kod MIT; README'ye göre örnek veriler "TDK Yöresel Ağız Sözlüğü ve kültürel kaynaklardan" derlenmiş; topluluk içeriğinin lisansı belirtilmemiş | **GÖMÜLÜ** (yalnızca örnek kayıtlar; proje sahibinin kararıyla, kaynak kodu `yoresel-kelimeler`, "yöresel" ve il etiketiyle, en düşük öncelikle). Kayıtların doğruluğu denetlenmedi |
| ELRA sözlükleri (MULTIGLOSS, Collins MLD…), BabelNet | Ticari / başvurulu sözlükler | — | Ücretli veya ticari olmayan | **ALINMADI** |

**Not (KeNet):** README veri dosyalarını açıkça CC BY-SA 4.0 olarak lisanslıyor; ancak `kenet.xml` başlığında ve depo LICENSE dosyasında GPL-3 yazıyor. Her iki lisans da AGPL-3.0 bir projede kullanılabildiği için karar değişmiyor; atıfta ikisi de belirtilir. KeNet tanımları, yazarların beyanına göre TDK Güncel Türkçe Sözlük (2011 baskı) temel alınarak derlenip elle işaretlenmiştir.

## 2. Eş anlam, zıt anlam, kavram ilişkileri

| Kaynak | İçerik | Boyut | Lisans | Karar |
|--------|--------|-------|--------|-------|
| KeNet (yukarıda) | Eş anlam kümeleri; zıt anlam, üst/alt kavram ilişkileri | 23 bin+ eş anlam, ~1.900 zıt anlam ilişkisi | CC BY-SA 4.0 | **GÖMÜLÜ** |
| Vikisözlük (yukarıda) | Madde içi eş/zıt anlam listeleri | — | CC BY-SA 4.0 | **GÖMÜLÜ** |
| [agmmnn/turkish-thesaurus-synonyms-antonyms](https://huggingface.co/datasets/agmmnn/turkish-thesaurus-synonyms-antonyms) | Kelime → eş anlamlılar; 1.302 kelimede zıt anlam | 33.587 kelime, 3,1 MB | CC BY-SA 4.0; verinin kökeni belirtilmemiş | **GÖMÜLÜ** (ek kaynak, düşük öncelik, kaynak etiketiyle) |
| [maidis/mythes-tr](https://github.com/maidis/mythes-tr) | LibreOffice/MyThes eş anlam sözlüğü; ham ilişki dosyaları | 50.950 girdi, 2,2 MB | LGPL-2.1; ilişkiler kısmen TDK sözlüğünden otomatik çıkarılmış, hatalı olduğu belirtiliyor | **GÖMÜLÜ** (yalnızca Vikisözlük kökenli `viki_rels.txt` dosyasından süzülüp elle gözden geçirilen 101 çift; düşük öncelik, kaynak etiketiyle) |
| [ConceptNet 5.7](https://conceptnet.io/) | Çok dilli anlam ağı; Türkçe eş/zıt anlam kenarları | 475 MB (bütün diller) | CC BY-SA 4.0 | **GÖMÜLÜ** (yalnızca süzülüp elle gözden geçirilen 233 çift; düşük öncelik, kaynak etiketiyle) |
| SentiTurkNet, NRC sözlükleri | Duygu puanları | — | Lisans yok / ticari olmayan | **ALINMADI** |

## 3. Deyimler ve atasözleri

| Kaynak | İçerik | Boyut | Lisans | Karar |
|--------|--------|-------|--------|-------|
| Vikisözlük kategorileri: *Türkçe deyimler*, *Türkçe atasözleri* | Deyim/atasözü + anlam | ~3.070 deyim, ~2.608 atasözü sayfası | CC BY-SA 4.0 | **GÖMÜLÜ** (ana kaynak) |
| [Kreb1907/turkish-proverbs-idioms](https://huggingface.co/datasets/Kreb1907/turkish-proverbs-idioms) | 150 atasözü + 100 deyim; Türkçe/İngilizce anlam | 250 satır | CC BY 4.0 | **GÖMÜLÜ** |
| **Katip'in kendi listeleri** (`veri/yerel/`) | Yayınevinin hazırladığı deyim, atasözü, eş/zıt anlam ve yanlış-doğru listeleri | — | AGPL-3.0 | **GÖMÜLÜ** (en yüksek öncelik) |
| [Vikisöz — Türkçe atasözleri](https://tr.wikiquote.org/wiki/Türkçe_atasözleri) | Harf harf atasözü listeleri | — | CC BY-SA 4.0 | **ADAY** |
| [kelimelen.com/deyimler](https://kelimelen.com/deyimler) | 16.350 deyim/atasözü, TDK anlamlarıyla | yalnızca web | Anlam metinlerinin hakları TDK'ya ait | **BAĞLANTI** |
| [Kaggle: Turkish Idioms and Proverbs](https://www.kaggle.com/datasets/emreokcular/turkish-idioms-and-proverbs) | Deyim/atasözü + anlam | 2,4 MB | Lisans belirtilmemiş; TDK uç noktasından kazınmış | **ALINMADI** |
| TS Corpus "Idioms & Proverbs" | 9 bin+ öge, sorgu arayüzü | indirilemez | Lisans yok | **BAĞLANTI** |

Açık lisanslı, kapsamlı bir deyim/atasözü sözlüğü **bulunmuyor**; en büyük açık kaynak Vikisözlük'tür. Bu boşluğu Katip'in kendi listeleri kapatır.

## 4. Biçimbilim: kökler, ekler, çekimler

| Kaynak | Ne sunuyor | Lisans | Karar |
|--------|-----------|--------|-------|
| [Zemberek-NLP](https://github.com/ahmetaa/zemberek-nlp) | Java çözümleyici/üretici; düz metin kök sözlükleri (`master-dictionary.dict` 29.245 kök, ünlü düşmesi/yumuşama/ikizleşme bayraklarıyla) | Apache-2.0 | **DERLEME** (kök sözlüğü ve ek dizimi tasarımı); Java kodu çalışma zamanında kullanılmaz |
| [google-research/turkish-morphology](https://github.com/google-research/turkish-morphology) | 47.202 girdilik TSV sözlük; fiiller geniş zaman/ettirgen sınıfına göre ayrılmış | Apache-2.0 | **DERLEME** (fiil sınıfları); Bazel/OpenFst araç zinciri kullanılmaz |
| [TRmorph](https://github.com/coltekin/TRmorph) | foma/lexc sonlu durumlu çözümleyici, kök bulucu, heceleyici, tahminci | MIT | **ADAY** (yedek plan: FST derlenip Rust'tan okunabilir) |
| [Nuve](https://github.com/hrzafer/nuve) | C# çözümleyici/üretici; `root.txt` 27.380 kök, ek ve yazım kuralları | MIT | **ADAY** |
| [UniMorph Türkçe](https://github.com/unimorph/tur) ([site](https://unimorph.github.io/)) | Kök–biçim–özellik çekim tabloları | ~570 bin biçim, 3.577 kök; CC BY-SA 3.0 | **DERLEME** (üretici için sınama verisi; gömülmez) |
| [Universal Dependencies](https://universaldependencies.org/) [Türkçe ağaç yapıları](https://universaldependencies.org/treebanks/tr_index.html): BOUN, [Kenet](https://github.com/UniversalDependencies/UD_Turkish-Kenet), Penn, Tourism, Atis, FrameNet, GB | Biçim → kök + tür + özellik, elle işaretli | CC BY-SA 4.0 | **DERLEME** (doğruluk ölçümü, sıklık önceliği) |
| UD Turkish-IMST, Turkish_German-SAGT | aynı | **CC BY-NC-SA 4.0** | **ALINMADI** (ticari olmayan) |
| UD Turkish-PUD | aynı | CC BY-SA 3.0 | **ADAY** |
| [turkish-nlp-suite/turkish-morph-analysis](https://huggingface.co/datasets/turkish-nlp-suite/turkish-morph-analysis) | 210.972 kelime/kök/ek üçlüsü | CC BY-SA 4.0 | **ADAY** |
| [TrMor2018](https://github.com/ai-ku/TrMor2018) | 460 bin belirsizliği giderilmiş çözümleme | MIT | **ADAY** (sınama) |
| [VNLP](https://github.com/vngrs-ai/vnlp) | Python/TensorFlow sinir ağı araçları | AGPL-3.0 | **ALINMADI** (lisans uyumlu, ancak çalışma zamanı TensorFlow gerektiriyor) |
| [Starlang biçimbilim araçları](https://github.com/StarlangSoftware/TurkishMorphologicalAnalysis) ve türetme sözlüğü | Çözümleyici; 48.155 türetme ayrıştırması | GPL-3.0 | **ADAY** |
| Snowball Türkçe kök bulucu (`rust-stemmers`), `turkish-stemmer-python` | Yalnızca ad eklerini budar; kök yerine kırpılmış gövde döndürür | MIT/BSD, Apache-2.0 | **ALINMADI** (kök göstermek için yetersiz) |
| [`akana-core`](https://github.com/altaidevorg/akana) (Rust) | Zemberek kök sözlüğü ve ek dizimi üzerine çözümleyici, üretici, heceleyici, deasciifier; saf Rust | MIT veya Apache-2.0; gömülü veri: Zemberek sözlüğü (Apache-2.0), UD'den türetilmiş sıklık önceliği (CC BY-SA 4.0) | **GÖMÜLÜ** (çalışma zamanı motoru; denemede 360 fiil çekiminin tamamı doğru) |
| hunspell `tr_TR` gövdeleri | Yazım sözlüğündeki "gövdeler" dilbilimsel kök değil (ör. `gidiyor → gid`) | — | **ALINMADI** (kök bulmak için) |

## 5. Yazım denetimi ve düzeltme

| Kaynak | İçerik | Lisans | Karar |
|--------|--------|--------|-------|
| [tdd-ai/hunspell-tr](https://github.com/tdd-ai/hunspell-tr) | Hunspell yazım sözlüğü (75.909 girdi) | MPL-2.0 | **GÖMÜLÜ** (`static/dictionaries/`, hunspell-wasm ile) |
| [Starlang `turkish_misspellings.txt`](https://github.com/StarlangSoftware/Dictionary) | Yanlış → doğru çiftleri | ~149 bin satır; GPL-3.0 | **GÖMÜLÜ** (nitelik süzgecinden geçirilerek) |
| [emres/turkish-deasciifier](https://github.com/emres/turkish-deasciifier) | Yüret örüntü tablosu (ASCII → Türkçe karakter) | "Public Domain" beyanı; LICENSE dosyası yok | **ADAY** |
| [GECTurk `gec-tr-seq-tagger`](https://huggingface.co/GGLab/gec-tr-seq-tagger) ([depo](https://github.com/GGLAB-KU/gecturk)) | 25 yazım kuralını kelime kelime etiketleyen BERT modeli; 440 MB | Model **Apache-2.0**; GitHub deposundaki Python düzeltme kodunun lisansı belirtilmemiş | **İNDİRİLİR** (dil bilgisi denetimi; düzeltme kuralları Katip'te yeniden yazıldı, Python kodu kullanılmadı) |
| [BERTurk](https://huggingface.co/dbmdz/bert-base-turkish-cased) kelime dağarcığı | GECTurk modelinin girdi sözlüğü (`vocab.txt`) | MIT | **GÖMÜLÜ** (`crates/katip-dilbilgisi/veri/`) |
| [BERTurk](https://huggingface.co/dbmdz/bert-base-turkish-cased) modeli | Maskeli dil modeli; eş anlamlıları cümleye göre sıralar; 424 MB | MIT | **İNDİRİLİR** (Ayarlar › Model Merkezi; sabit sürüm, SHA-256 ile doğrulanır) |
| [akdeniz27/bert-base-turkish-cased-ner](https://huggingface.co/akdeniz27/bert-base-turkish-cased-ner) | Kişi, yer ve kurum adlarını kelime kelime etiketleyen BERT modeli; BERTurk tabanlı, haber metniyle eğitilmiş; ad dizini ve konuşma atfı; 420 MB | MIT | **İNDİRİLİR** (Ayarlar › Model Merkezi ya da ilk açılış penceresi; sabit sürüm, SHA-256 ile doğrulanır; konuşma atfı Katip'te kural tabanlı yazıldı) |
| [uygarkurt/bert-restore-punctuation-turkish](https://huggingface.co/uygarkurt/bert-restore-punctuation-turkish) | Kelimeden sonra nokta, virgül ya da soru işareti gerekip gerekmediğini etiketleyen BERT modeli; BERTurk tabanlı; noktalama önerisi; 420 MB | MIT | **İNDİRİLİR** (Ayarlar › Model Merkezi ya da ilk açılış penceresi; sabit sürüm, SHA-256 ile doğrulanır) |
| [emrecan/bert-base-turkish-cased-allnli_tr](https://huggingface.co/emrecan/bert-base-turkish-cased-allnli_tr) | Doğal dil çıkarımı (NLI) modeli; BERTurk tabanlı, Türkçe NLI veri kümeleriyle (nli_tr) eğitilmiş; sıfır atışla duygu tonu (duygu akışı); 422 MB | MIT | **İNDİRİLİR** (Ayarlar › Model Merkezi ya da ilk açılış penceresi; sabit sürüm, SHA-256 ile doğrulanır) |
| [Bilge-embedding-1B](https://huggingface.co/BILGEM-AI/Bilge-embedding-1B) ([GGUF](https://huggingface.co/risorc/risorc-Bilge-embedding-1B-GGUF)) | TÜBİTAK BİLGEM'in Türkçe gömme modeli; anlamsal arama; Q4_K_M, 793 MB | bilge-community-1.0 ("Bilge ile geliştirilmiştir") | **İNDİRİLİR** (Ayarlar › Model Merkezi; sabit sürüm, SHA-256 ile doğrulanır; `llama-server` ile çalışır) |
| [Tesseract `tessdata_fast`](https://github.com/tesseract-ocr/tessdata_fast) `tur` | Tesseract 5'in Türkçe metin tanıma (OCR) modeli; taranmış PDF ve görüntüler; 4,3 MB | Apache-2.0 | **İNDİRİLİR** (Ayarlar › Model Merkezi, ilk açılış penceresi ya da ilk kullanım; sabit sürüm, SHA-256 ile doğrulanır; motor [Tesseract](https://github.com/tesseract-ocr/tesseract) ikiliye gömülüdür) |
| [Vikikaynak: *Pembe İncili Kaftan*](https://tr.wikisource.org/wiki/Pembe_%C4%B0ncili_Kaftan) | Ömer Seyfettin'in hikâyesi; örnek metin olarak ilk iki bölümü | Kamu malı | **GÖMÜLÜ** (`ornekler/`) |
| [Fixy](https://github.com/Fixy-TR/fixy) | de/da, ki, mi düzeltici sinir ağı modelleri | MIT | **ALINMADI** (Python/Keras; bu iş için GECTurk kullanılıyor) |
| trspell-10 ([mukayese](https://github.com/alisafaya/mukayese)) | 9.488 yapay yazım hatası çifti | Veri lisansı belirtilmemiş | **ALINMADI** |
| Starlang TurkishSpellChecker / TurkishDeasciifier | N-gram tabanlı denetleyici | GPL-3.0; veri 65–82 MB | **ALINMADI** (boyut) |

## 6. Kelime listeleri ve sıklık

| Kaynak | İçerik | Lisans | Karar |
|--------|--------|--------|-------|
| [DerlemTR 2016 — ilk 10.000](https://github.com/ahmetax/trstop) | Yazı dili sıklık listesi | MIT | **GÖMÜLÜ** |
| [hermitdave/FrequencyWords (tr)](https://github.com/hermitdave/FrequencyWords) | OpenSubtitles 2018 sıklık listesi, 50.000 kelime (sözlükte). Tam listeden (`tr_full.txt`) sözlük maddelerine indirgenmiş kök sıklığı tablosu da uygulamaya gömülüdür (`src-tauri/veri/kok_sikligi.tsv`; DerlemTR yazılı derlem sayılarıyla birleştirilmiştir, aynı lisansla paylaşılır) | İçerik CC BY-SA 4.0 | **GÖMÜLÜ** |
| [trstop](https://github.com/ahmetax/trstop) | Etkisiz kelimeler (284) | MIT | **GÖMÜLÜ** |
| [ooguz/turkce-kufur-karaliste](https://github.com/ooguz/turkce-kufur-karaliste) | Kaba söz listesi (697) | CC BY-SA 4.0 | **ADAY** |
| [turkish-toxic-language-lexicon](https://github.com/imserhatdemir/turkish-toxic-language-lexicon) | Sınıflandırılmış 628 terim | CC BY 4.0 | **ADAY** |
| Vikisözlük sıklık listeleri | Wiki sayfaları | CC BY-SA 4.0 | **ADAY** |
| Leipzig Corpora (tur) | Cümle derlemi + sıklık | doğrulanmadı | **ADAY** |

## 7. Derlemler

| Kaynak | Not | Lisans | Karar |
|--------|-----|--------|-------|
| [TS Corpus](https://tscorpus.com/) ([derlemler](https://tscorpus.com/corpora), [LexiTR](https://lexitr.tscorpus.com/)) | ~27 derlem, eşdizim/sıklık/ters sözlük araçları; yalnızca sorgu arayüzü, indirme yok. `github.com/tscorpus` adresi açılmıyor. | Lisans yok; "akademik çalışma için açık" | **BAĞLANTI** |
| [Tatoeba](https://tatoeba.org/en/downloads) Türkçe cümleler | ~749 bin cümle | CC BY 2.0 FR (bir kısmı CC0) | **ADAY** (örnek cümle) |
| [Turkish Web Treebank](https://github.com/google-research-datasets/turkish-treebanks) | 4.851 cümle | Apache-2.0 | **ADAY** |
| TNC, METU derlemleri, OSCAR, OPUS, Vikipedi dökümleri | Büyük, sözlüksel değil | çeşitli / doğrulanmadı | **ALINMADI** (kapsam dışı) |

## 8. Derleme listeleri ve başvuru kaynakları

| Kaynak | Ne olduğu | Lisans | Güncellik |
|--------|-----------|--------|-----------|
| [bilalabic/awesome-turkish-datasets](https://github.com/bilalabic/awesome-turkish-datasets) | 326 veri kümesinin lisansı doğrulanmış kataloğu; en titiz liste | Katalog CC BY 4.0 | Kasım 2026 |
| [agmmnn/turkish-nlp-resources](https://github.com/agmmnn/turkish-nlp-resources) | LLM odaklı araç/veri listesi | Lisans yok | Kasım 2026 |
| [nanelimon-organization/TurkishNLPGuide](https://github.com/nanelimon-organization/TurkishNLPGuide) | Yarışma çözümleri, kütüphaneler, açık veri portalları | MIT | 2023 (eski) |
| [ozturkoktay/Turkish-NLP](https://github.com/ozturkoktay/Turkish-NLP) | Kısa liste; "kelime listeleri" bölümü olan tek liste | Lisans yok | 2021 (eski) |
| [GitHub `turkish-dataset` konusu](https://github.com/topics/turkish-dataset) | 15 depo; sözlüksel veri yok denecek kadar az | — | — |
| [Çöltekin, Doğruöz, Çetinoğlu (2022)](https://doi.org/10.1007/s10579-022-09605-4) — *Resources for Turkish NLP: A critical survey* | Kaynakların eleştirel taraması (makale); güncel eşlik listesi [turkishnlp.github.io](https://turkishnlp.github.io/) | Makale CC BY 4.0 | — |
| [Çağrı Çöltekin'in depoları](https://github.com/coltekin) | TRmorph ve ilgili araçlar | depo bazında | — |

## 9. Hugging Face veri kümeleri ve ek kaynaklar

Bu bölümdeki kümeler Hugging Face meta verisi ve veri kartlarından okunmuştur. Büyük derlemlerin **ham metni gömülmez**; lisansı uygun olanlardan yalnızca sayım (sıklık, kısa n-gram) türetilebilir.

### 9.1 Metin derlemleri

| Kaynak | İçerik | Boyut | Lisans | Karar |
|--------|--------|-------|--------|-------|
| [turkish-nlp-suite/OzenliDerlem](https://huggingface.co/datasets/turkish-nlp-suite/OzenliDerlem) | Elle seçilmiş sitelerden editörlü yazılar (haber, gezi, kültür, popüler bilim…) | 1,39 M belge, 557 M sözcük, 4,6 GB | CC BY-SA 4.0 | **DERLEME** — yazılı Türkçe sıklık listesi için en iyi aday |
| [turkish-nlp-suite/AkademikDerlem](https://huggingface.co/datasets/turkish-nlp-suite/AkademikDerlem) | Tez özetleri, makaleler, öğrenci yazıları (BellaTurca'nın da alt kümesi) | 668 bin belge, 430 M sözcük, 3,8 GB | CC BY-SA 4.0 | **DERLEME** — akademik/terim sıklığı |
| [yakdas/turklink-corpus](https://huggingface.co/datasets/yakdas/turklink-corpus) | Türkçe Vikipedi; her sözcük için otomatik kök, biçimbilim ve tür etiketi | 96,6 M sözcük; ~30 GB | CC BY-SA 4.0 | **DERLEME** — kök sıklığı ve kök bulucu karşılaştırması (etiketler otomatik) |
| [mrfg/turkish-court-decisions](https://huggingface.co/datasets/mrfg/turkish-court-decisions) | Yargıtay, Danıştay, AYM kararları | 11 M karar, 5,5 GB | CC0-1.0 | **ADAY** — hukuk terimleri sıklığı |
| [beratcmn/tatoeba-tr-en](https://huggingface.co/datasets/beratcmn/tatoeba-tr-en) | Tatoeba Türkçe–İngilizce cümle çiftleri | 708.844 çift | CC BY 2.0 | **ADAY** — örnek cümle (atıf için Tatoeba'nın kendi dökümü kullanılmalı) |
| [turkish-nlp-suite/BellaTurca](https://huggingface.co/datasets/turkish-nlp-suite/BellaTurca) | Derlem koleksiyonu (Akademik, Özenli, temiz-OSCAR, temiz-mC4) | 246,5 GB, 30,9 milyar sözcük | CC BY-SA 4.0 | **BAĞLANTI** — bütünü çok büyük; iki özenli alt derlemi yukarıda |
| [moganai/mogan-turkish-web](https://huggingface.co/datasets/moganai/mogan-turkish-web) | Common Crawl'dan güncel Türkçe web | 32,5 M belge, 27,7 GB | ODC-By | **BAĞLANTI** |
| [ytu-ce-cosmos/Cosmos-Turkish-Corpus-v1.0](https://huggingface.co/datasets/ytu-ce-cosmos/Cosmos-Turkish-Corpus-v1.0) | Forum, haber, Vikipedi derlemi | 9,1 M satır, 22,8 GB | CC BY 4.0 | **BAĞLANTI** — gürültülü |
| [hasankursun/turkish-corpus-100b](https://huggingface.co/datasets/hasankursun/turkish-corpus-100b) | 60+ kaynaktan ön eğitim derlemi, sentetik metin içerir | 139,5 GB | Apache-2.0 | **BAĞLANTI** |
| [tascib/turkish-llm-dataset](https://huggingface.co/datasets/tascib/turkish-llm-dataset) | BellaTurca + Cosmos + FineWeb-2 birleşimi | ~153 M satır | CC BY-SA 4.0 (derleme) | **BAĞLANTI** |
| [Ethosoft/Turkish_corpus](https://huggingface.co/datasets/Ethosoft/Turkish_corpus) | Açık kümelerden ikincil derleme | 9,3 GB | MIT | **BAĞLANTI** |
| [altaidevorg/fineweb-2-turkish-categorized](https://huggingface.co/datasets/altaidevorg/fineweb-2-turkish-categorized) | FineWeb-2 Türkçe, kategori etiketli | 88 M satır, ~177 GB | Lisans belirtilmemiş | **BAĞLANTI** |
| [altaidevorg/fineweb2-hq-turkish](https://huggingface.co/datasets/altaidevorg/fineweb2-hq-turkish) | FineWeb-2 Türkçe, süzülmüş | 8,5 M satır | Lisans ve belge yok | **ALINMADI** |
| [oscar-corpus/OSCAR-2301](https://huggingface.co/datasets/oscar-corpus/OSCAR-2301) | Çok dilli web derlemi | — | Erişim kapalı; içerik lisanssız | **ALINMADI** |
| [dcx514ai/corpus_dataset_en_tr](https://huggingface.co/datasets/dcx514ai/corpus_dataset_en_tr) | İngilizce + Türkçe karışık düz metin | ~16 GB | MIT; köken belirsiz | **ALINMADI** |
| [diffutron/DiffutronLM-Pretraining-Corpus](https://huggingface.co/datasets/diffutron/DiffutronLM-Pretraining-Corpus) | Vikipedi + haber örneklemi | 2 M dizi | Lisans belirtilmemiş | **ALINMADI** |
| [hazal/Turkish-Biomedical-corpus-trM](https://huggingface.co/datasets/hazal/Turkish-Biomedical-corpus-trM) | Biyomedikal cümleler (PDF çıkarımı bozuk) | 2,9 M satır | Lisans belirtilmemiş | **ALINMADI** |
| [gaydmi/old-turkic-corpus](https://huggingface.co/datasets/gaydmi/old-turkic-corpus) | Arap harfli Osmanlıca dergi yazıları | 5.165 satır | CC0-1.0 | **ALINMADI** (kapsam dışı) |

### 9.2 Sözlüksel ve biçimbilimsel kümeler

| Kaynak | İçerik | Boyut | Lisans | Karar |
|--------|--------|-------|--------|-------|
| [csariyildiz/turkish-wordlist](https://huggingface.co/datasets/csariyildiz/turkish-wordlist) | Vikipedi'den çıkarılmış yüzey biçim listesi; sıklık yok, yabancı sözcük ve bozuk biçimler var | 2,5 M sözcük | MIT | **ALINMADI** (nitelik) |
| [erogluegemen/TDK_Turkish_Words](https://huggingface.co/datasets/erogluegemen/TDK_Turkish_Words) | TDK sitesinden çekilmiş sözlük tanımları | 82 MB | Kartta "CC0"; ancak TDK'dan kazınmış | **ALINMADI** — yükleyenin CC0 beyanı TDK'nın haklarını devredemez |
| [bysismo/Turkish_675k_Morfolojik_Kelime](https://huggingface.co/datasets/bysismo/Turkish_675k_Morfolojik_Kelime) | Erişilemiyor (silinmiş ya da özel) | — | Görülemedi | **ALINMADI** |
| [bysismo/2k3n1d-Temel-cumle-analizi-284k](https://huggingface.co/datasets/bysismo/2k3n1d-Temel-cumle-analizi-284k), [2.7M-instruction](https://huggingface.co/datasets/bysismo/Temel-cumle-analizi-2.7M-instruction) | Şablondan üretilmiş yapay cümleler; biçimbilim içermiyor | 284 bin / 2,7 M satır | CC BY-NC 4.0 | **ALINMADI** (ticari olmayan lisans) |
| [ulughann/tonga](https://github.com/ulughann/tonga) | Türk dilleri köken sözlüğü sitesi (StarlingDB verisi) ve az sayıda "öz Türkçe karşılık" | ~2.000 köken maddesi | Depo MIT; asıl verinin lisansı belirsiz | **BAĞLANTI** |
| [akoksal/Turkish-Word2Vec](https://github.com/akoksal/Turkish-Word2Vec) | Vikipedi ile eğitilmiş sözcük vektörleri ve betikler | hazır model indirilemiyor | Kod MIT | **ALINMADI** — "ilgili sözcükler" tablosu için betikle yeniden eğitim mümkün (**ADAY**) |
| tdd-ai/hunspell-tr içindeki `trspell10.csv` | 9.488 yazım hatası sınama çifti | 238 KB | Ayrı lisans belirtilmemiş | **DERLEME** (öneri doğruluğu ölçümü) |

### 9.3 Görev veri kümeleri

| Kaynak | İçerik | Lisans | Karar |
|--------|--------|--------|-------|
| [turkish-nlp-suite/TrGLUE](https://huggingface.co/datasets/turkish-nlp-suite/TrGLUE) | Türkçe GLUE görevleri | CC BY-SA 4.0 | **ADAY** — yalnızca `cola` (dilbilgisel kabul edilebilirlik) kural sınaması için |
| [turkish-nlp-suite/MusteriYorumlari](https://huggingface.co/datasets/turkish-nlp-suite/MusteriYorumlari) | 103.920 müşteri yorumu | CC BY-SA 4.0 | **ADAY** — gerçek yazım hatalarından yanlış-doğru adayı türetmek için |
| [MercanAI/turkce-sft-qa-3.7m](https://huggingface.co/datasets/MercanAI/turkce-sft-qa-3.7m) | LLM ince ayar soru-cevapları | CC BY-SA 4.0 (derleme) | **ALINMADI** (LLM eğitim verisi) |
| [winvoker/turkish-sentiment-analysis-dataset](https://huggingface.co/datasets/winvoker/turkish-sentiment-analysis-dataset) | Duygu sınıflandırma | CC BY-SA 4.0 | **ALINMADI** |
| [fthbrmnby/turkish_product_reviews](https://huggingface.co/datasets/fthbrmnby/turkish_product_reviews) | Ürün yorumları | Çelişkili (unknown / CC BY-SA 4.0) | **ALINMADI** |

### 9.4 Ağaç yapıları (Hugging Face aktarımı)

[universal-dependencies/universal_dependencies](https://huggingface.co/datasets/universal-dependencies/universal_dependencies) deposu UD 2.19'un tümünü treebank başına bir yapılandırma olarak sunar (`tr_boun`, `tr_kenet`, `tr_penn`, `tr_tourism`, `tr_framenet`, `tr_atis`, `tr_gb`, `tr_pud`, `tr_imst`, `tr_tuecl`). Lisanslar 4. bölümdeki gibidir: `tr_imst` ticari olmayan lisanslı olduğu için kullanılmaz. [enesyila/UD_Ottoman_Turkish-DUDU](https://huggingface.co/datasets/enesyila/UD_Ottoman_Turkish-DUDU) (CC BY-SA 4.0) Osmanlı Türkçesi içindir; kapsam dışı.

### 9.5 Konuşma verileri (kapsam dışı)

Katip bir metin editörüdür; konuşma verileri kullanılmaz. Başvuru için: [issai/Turkish_Speech_Corpus](https://huggingface.co/datasets/issai/Turkish_Speech_Corpus) (MIT, 218 saat), [ulaspolat/tsc-tr-filtered-94h](https://huggingface.co/datasets/ulaspolat/tsc-tr-filtered-94h) (MIT), [cloud0day3/alania-synthetic-speech-tr](https://huggingface.co/datasets/cloud0day3/alania-synthetic-speech-tr) (CC BY 4.0 / CC BY-SA 4.0, yapay), [serdarcaglar/kiraat](https://huggingface.co/datasets/serdarcaglar/kiraat) (lisans belirtilmemiş), [SpeechDataAI/turkish-conversational-speech](https://huggingface.co/datasets/SpeechDataAI/turkish-conversational-speech) (ticari), [mozilla-foundation/common_voice_17_0](https://huggingface.co/datasets/mozilla-foundation/common_voice_17_0) (Hugging Face deposu boşaltılmış).

## 10. Yerel derleme dosyaları (`veri/yerel/ham/`)

Proje sahibinin elindeki derleme klasöründen alınan dosyalar. **Bu dosyaların lisansı belirtilmemiştir; köken ve lisans incelemesi proje sahibince yapılacaktır.** Aşağıdaki köken notları dosya içeriğine bakılarak yazılmış gözlemlerdir, doğrulanmış bilgi değildir. Her dosya veritabanında ayrı bir kaynak olarak etiketlidir; herhangi biri `sozluk-derle derle --haric <kod>` ile tek adımda çıkarılabilir. Bu kaynakların tümü çıkarıldığında veritabanı yaklaşık 49 MB'tan 37 MB'a iner.

| Dosya (kaynak kodu) | İçerik | Köken gözlemi | Lisans durumu |
|---------------------|--------|---------------|---------------|
| `word_data_all.csv` (`word-data-csv`) | 92.409 madde: tanım, tür, yazarlı örnek cümle, köken, söyleyiş, birleşik sözler, deyim/atasözü bağlantıları | sozluk.gov.tr veri biçimi (alan adları ve yazar atıfları TDK Güncel Türkçe Sözlük ile aynı); [erogluegemen/TDK_Turkish_Words](https://huggingface.co/datasets/erogluegemen/TDK_Turkish_Words) ile aynı sütunlar | Belirtilmemiş — incelenecek |
| `sozluk.xml` (`sozluk-xml`) | 63.586 madde: tanım, tür, birleşik sözler, deyimler | TDK Güncel Türkçe Sözlük biçiminde eski bir dışa aktarım | Belirtilmemiş — incelenecek |
| `imla_kilavuzu.txt`, `kelimelistesi.txt`, `Kelime_Listesi.txt` | 63–76 bin kelimelik yazım listeleri (ek ipuçlarıyla) | TDK Yazım Kılavuzu biçimi; `kelimelistesi.txt` boyut ve satır sayısıyla [CanNuhlar/Turkce-Kelime-Listesi](https://github.com/CanNuhlar/Turkce-Kelime-Listesi) ile aynı | Belirtilmemiş — incelenecek |
| `deyimler.sql` (`deyimler-sql`) | 2.802 deyim, anlam ve örnek cümle | Köken belirtilmemiş; basılı bir deyimler sözlüğünden alınmış görünüyor | Belirtilmemiş — incelenecek |
| `turkce_sozluk.sql` (`turkce-sozluk-sql`) | 10.535 kelime + ilk anlam (1.379'u boş) | Kemik "Kelime Anlamları" kümesiyle aynı sayı ve aynı boş girdiler | Belirtilmemiş — incelenecek |
| `bulmaca.sql` (`bulmaca-sql`) | 497 bulmaca sorusu ve cevabı | Köken belirtilmemiş | Belirtilmemiş — incelenecek |
| `erkek_isimler.txt`, `kadin_isimler.txt`, `tum_isimler.txt`, `Türkçe İsimler Sözlüğü.xlsx` | Kişi adları, cinsiyet, köken ve anlam | Köken belirtilmemiş | Belirtilmemiş — incelenecek |
| `yer_isimleri.txt` (`yer-isimleri`) | İl, ilçe, mahalle ve köy adları (23.228 ayrı ad) | Olgusal idari veri | Belirtilmemiş — incelenecek |
| `atasozleri.txt`, `DATA.json` | Atasözü metinleri (anlamsız) | Anonim halk sözleri; derleme kökeni belirtilmemiş | Belirtilmemiş — incelenecek |
| `atasozleri_ham.csv` | 2.501 atasözü sayfası (wikitext) | Vikisözlük | **CC BY-SA 4.0** (Vikisözlük kaynağı altında etiketli) |

Klasörden **alınmayanlar:** `Sözlük_Kelime_Listesi.txt` (1,14 milyon çekimli biçim; çekimleri biçimbilim motoru üretiyor), `tercihrobotu.sql` (konu dışı), `il_ilce_*` dosyaları (`yer_isimleri.txt` yeterli), birebir kopyalar ve harf harf bölünmüş `a.txt`…`z.txt` dilimleri.

Projenin kendi elle hazırlanan listeleri için ayrı, belgelenmiş TSV biçimleri vardır (`veri/yerel/*.tsv`: sözlük, eş/zıt anlam, deyim, atasözü, yanlış-doğru). Bunlar `katip` kaynağı altında, AGPL-3.0 ile ve en yüksek öncelikle birleştirilir. Üçüncü taraf kaynaklardan süzülen çiftler aynı biçimde ama ayrı klasörlerdedir (`veri/yerel/mythes-tr/`, `veri/yerel/conceptnet/`); kendi kaynakları ve lisanslarıyla etiketlenir.

---

## Derlenmiş veritabanı (`veri/sozluk.db`)

27 etiketli kaynaktan derlenir; yeniden derleme birebir aynı dosyayı üretir.

| Ölçü | Sayı |
|------|------|
| Madde başı | 131.197 |
| Tanım | 232.277 (182.759 ayrı metin) |
| Eş anlam çifti | 99.926 |
| Zıt anlam çifti | 7.219 |
| Deyim | 15.750 |
| Atasözü | 4.349 |
| Yazım listesi kelimesi | 82.009 |
| Özel ad | 36.056 (23.228'i yer adı) |
| Yanlış → doğru çifti | 42.440 |
| Boyut | 49,2 MB |

Birleştirmede 178.496 birebir ve 19.285 yakın yinelenen tanım, 60.484 yinelenen ilişki çifti ve 32.987 yinelenen deyim/atasözü kaydı tekilleştirilmiştir. Bilinen nitelik sorunları: KeNet ve agmmnn ilişkilerinde gürültü (alakasız eş/zıt anlamlılar), sözlük dökümlerinde deyim/atasözü ayrımının sezgisel yapılması, yazımı az farklı deyim çeşitlemelerinin ayrı kayıt kalması.

---

## Özellik → kaynak eşlemesi

| Katip özelliği (LLM'siz) | Kaynaklar |
|--------------------------|-----------|
| Sözlük (tanım, örnek) | Katip listeleri → yerel derleme (`word_data_all.csv`, `sozluk.xml`) → KeNet → Vikisözlük → `turkce_sozluk.sql` |
| Eş anlamlılar / zıt anlamlılar | Katip listeleri → KeNet → Vikisözlük → agmmnn → `bulmaca.sql` → mythes-tr → ConceptNet; cümleye göre sıralama: BERTurk modeli (indirilir) |
| Deyimler, atasözleri | Katip listeleri → yerel derleme → Vikisözlük → `deyimler.sql` → Kreb1907 → atasözü metin listeleri |
| Yazım kılavuzu, özel adlar | Yerel derleme (yazım listeleri, ad ve yer adı listeleri) |
| Kök bulma, ek çözümleme, çekim tabloları, heceleme | `akana-core` (Zemberek kök sözlüğü üzerine Rust çözümleyici/üretici) |
| Yazım denetimi | tdd-ai hunspell-tr |
| Dil bilgisi denetimi | GECTurk modeli (indirilir), BERTurk kelime dağarcığı, `akana-core` doğrulaması |
| Noktalama önerisi | `uygarkurt/bert-restore-punctuation-turkish` (indirilir), BERTurk kelime dağarcığı |
| Kişiler ve yerler, konuşma atfı | `akdeniz27/bert-base-turkish-cased-ner` (indirilir), BERTurk kelime dağarcığı; konuşma atfı kural tabanlı |
| Duygu akışı | `emrecan/bert-base-turkish-cased-allnli_tr` (indirilir), BERTurk kelime dağarcığı |
| Anlamsal arama, anlam benzerliği | Bilge-embedding-1B (indirilir, `llama-server` ile) |
| Metin tanıma (OCR) | Tesseract `tessdata_fast` Türkçe modeli (indirilir); düzeltmede `akana-core` |
| Sık yapılan yanlışlar | Katip listeleri → Starlang |
| Sıklık, etkisiz kelimeler | DerlemTR, FrequencyWords, trstop |

Birleştirme sırasında öncelik soldan sağadır: aynı tanım veya ilişki birden çok kaynakta varsa tek kayıt tutulur, tüm kaynakları etiketlenir.

## Atıf ve lisans yükümlülükleri (özet)

- **CC BY-SA 4.0** (KeNet, Vikisözlük, agmmnn, FrequencyWords, ConceptNet): kaynak gösterilir; bu kayıtlardan türetilen veri aynı lisansla paylaşılır.
- **CC BY 4.0** (Kreb1907): kaynak gösterilir.
- **MIT / Apache-2.0** (DerlemTR, trstop, Zemberek, Google, BERTurk, GECTurk modeli; kişi/yer, noktalama ve duygu modelleri; Tesseract ve Türkçe modeli): telif ve lisans bildirimi korunur.
- **LGPL-2.1** (mythes-tr): lisans metni ve kaynak belirtilir; değişiklikler `veri/yerel/mythes-tr/` altında açıktır.
- **bilge-community-1.0** (Bilge-embedding-1B): Apache-2.0 koşullarına ek olarak "Bilge ile geliştirilmiştir" bildirimi ve <https://bilge.gov.tr/license> bağlantısı gösterilir; TÜBİTAK onayı ima edilmez.
- **GPL-3.0** (Starlang): AGPL-3.0 proje içinde kullanılabilir; lisans metni ve kaynak belirtilir.
- **MPL-2.0** (hunspell-tr): sözlük dosyaları MPL ile, değişiklikleriyle birlikte erişilebilir tutulur.
- **AGPL-3.0** (Katip'in kendi listeleri ve kodu).

Bir kaynağın lisansında ya da kökeninde hata görürseniz lütfen bildirin; ilgili kayıtlar kaynak etiketi sayesinde tek adımda çıkarılabilir.
