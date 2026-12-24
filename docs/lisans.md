---
title: Lisans
description: Katip'in kodu AGPL-3.0 ile lisanslıdır; gömülü veriler, indirilen modeller ve üçüncü taraf bileşenler kendi lisanslarını korur.
---

# Lisans

## Kod

Katip'in kodu **GNU Affero General Public License, sürüm 3** (`AGPL-3.0`) ile lisanslıdır. Tam metin depodaki [LICENSE]({{ site.repo }}/blob/main/LICENSE) dosyasındadır.

Katip'i değiştirip bir ağ hizmeti olarak başkalarının kullanımına sunarsanız, AGPL bu kullanıcılara kendi sürümünüzün kaynak kodunu aynı lisansla sunmanızı şart koşar.

## Dil verileri

Sözlük veritabanı (`sozluk.db`) uygulamayla birlikte dağıtılır. 27 kaynaktan derlenmiştir ve tek bir lisansı yoktur. Her kayıt geldiği kaynağın etiketini taşır ve her kaynak kendi lisansını korur. Katip'in kendi elle yazılmış listeleri AGPL-3.0'dır.

Açık lisanslı kaynaklar şunlardır: KeNet, Vikisözlük, agmmnn eş anlam kümesi, FrequencyWords ve ConceptNet (**CC BY-SA 4.0**); Kreb1907 deyim ve atasözü kümesi (**CC BY 4.0**); DerlemTR ve trstop (**MIT**); Starlang yazım yanlışları listesi (**GPL-3.0**); mythes-tr (**LGPL-2.1**).

Veritabanında lisansı **belirtilmemiş** kaynaklar da vardır: proje sahibinin sağladığı yerel derleme dosyaları (sözlük dökümleri, yazım listeleri, deyim ve atasözü listeleri, kişi ve yer adları). Bunların bir kısmı biçim olarak TDK Güncel Türkçe Sözlük ve Yazım Kılavuzu verisine benzer; yeniden dağıtım hakkı doğrulanmamıştır ve inceleme proje sahibince sürdürülmektedir. Yöresel kelime örneklerinin deposu MIT'tir, ancak verinin kökeni ayrıca incelenmelidir. Her kayıt kaynağıyla etiketli olduğu için bu kaynaklardan herhangi biri derlemeden tek adımda çıkarılabilir.

Veritabanının dışında uygulamaya gömülen dil verileri:

- Yazım denetimi sözlüğü: [tdd-ai/hunspell-tr](https://github.com/tdd-ai/hunspell-tr), **MPL-2.0**
- Biçimbilim motoru [`akana-core`](https://crates.io/crates/akana-core) ile gelen Zemberek kök sözlüğü (**Apache-2.0**) ve Universal Dependencies Türkçe ağaç yapılarından türetilmiş sıklık önceliği (**CC BY-SA 4.0**)
- Kök sıklığı tablosu: FrequencyWords ve DerlemTR'den türetilmiştir, **CC BY-SA 4.0**
- BERTurk kelime dağarcığı: **MIT**

Ayrıntılar:

- Kaynak bazında lisanslar, kararlar ve notlar: [Veri kaynakları](kaynaklar.md)
- Derlenmiş veritabanının dökümü ve atıflar: [veri/README.md]({{ site.repo }}/blob/main/veri/README.md)
- Uygulamada: **Dil** panelindeki **Kaynaklar** sekmesi her kaynağın adını, lisansını, atfını ve katkı sayılarını gösterir.

## LLM'siz dil modelleri

Aşağıdaki modellerin hiçbiri uygulamayla dağıtılmaz; ilk açılıştaki **Akıllı özellikleri indir** penceresinden ya da **Ayarlar › Model Merkezi**'nden siz indirirsiniz. Her biri kendi lisansına tabidir. Hepsi sabit bir sürümden indirilir ve dosya SHA-256 özetiyle doğrulanır.

Dil bilgisi denetiminin modeli, GECTurk'ün [`gec-tr-seq-tagger`](https://huggingface.co/GGLab/gec-tr-seq-tagger) etiketleyicisidir ve **Apache-2.0** ile lisanslıdır. Uygulamaya gömülü kelime dağarcığı [BERTurk](https://huggingface.co/dbmdz/bert-base-turkish-cased)'ündür (MIT); aşağıdaki BERTurk tabanlı modeller de aynı dağarcığı kullanır.

Eş anlamlıları cümleye göre sıralayan bağlam modeli BERTurk'ün kendisidir (`dbmdz/bert-base-turkish-cased`, **MIT**).

Kişi ve yer adlarını tanıyan model [`akdeniz27/bert-base-turkish-cased-ner`](https://huggingface.co/akdeniz27/bert-base-turkish-cased-ner)'dır (**MIT**). BERTurk (`dbmdz/bert-base-turkish-cased`, MIT) üzerine haber metniyle eğitilmiştir.

Noktalama önerisinin modeli [`uygarkurt/bert-restore-punctuation-turkish`](https://huggingface.co/uygarkurt/bert-restore-punctuation-turkish)'tir (**MIT**). O da BERTurk tabanlıdır.

Duygu akışının modeli [`emrecan/bert-base-turkish-cased-allnli_tr`](https://huggingface.co/emrecan/bert-base-turkish-cased-allnli_tr)'dir (**MIT**). BERTurk üzerine Türkçe NLI veri kümeleriyle (nli_tr) eğitilmiş bir doğal dil çıkarımı modelidir; Katip onu sıfır atışla duygu tonu için kullanır.

Anlamsal arama modeli TÜBİTAK BİLGEM'in [Bilge-embedding-1B](https://huggingface.co/BILGEM-AI/Bilge-embedding-1B)'sidir; Katip, aynı ağırlıkların [topluluk GGUF dönüşümünü](https://huggingface.co/risorc/risorc-Bilge-embedding-1B-GGUF) indirir. Lisansı **TÜBİTAK Bilge Topluluk Lisansı 1.0**'dır (`bilge-community-1.0`: Apache-2.0 ve ek koşullar). Model `llama-server` ile çalışır. Lisansın istediği bildirim: **Bilge ile geliştirilmiştir** — <https://bilge.gov.tr/license>. Katip TÜBİTAK ya da TÜBİTAK BİLGEM tarafından onaylanmış, sınanmış ya da desteklenmiş değildir.

Metin tanımanın (OCR) modeli, Tesseract projesinin [`tessdata_fast`](https://github.com/tesseract-ocr/tessdata_fast) deposundaki Türkçe verisidir (`tur.traineddata`, **Apache-2.0**). Modeli okuyan Tesseract motoru ise uygulamanın içindedir; bkz. [Üçüncü taraf bileşenler](#üçüncü-taraf-bileşenler).

## Örnek metin

İlk açılışta gelen ve sonra **Dosya › Örnek metin** ile açılan metin, Ömer Seyfettin'in (1884–1920) *Pembe İncili Kaftan* hikâyesinin ilk iki bölümüdür. Yazar 1920'de öldüğü için eser **kamu malıdır**. Metin [Vikikaynak](https://tr.wikisource.org/wiki/Pembe_%C4%B0ncili_Kaftan)'tan alındı; yapılan değişiklikler [`ornekler/README.md`]({{ site.repo }}/blob/main/ornekler/README.md) dosyasındadır.

## Yapay zekâ modelleri

Yapay zekâ düzeltmesi isteğe bağlıdır. Sohbet modelleri uygulamayla dağıtılmaz; **Ayarlar › Model Merkezi**'nden siz indirirsiniz. Katalogda iki model vardır:

| Model | İndirilen dosya | Lisans |
|-------|-----------------|--------|
| Trendyol-LLM-8B-T1 (varsayılan) | [DevQuasar'ın GGUF dönüşümü](https://huggingface.co/DevQuasar/Trendyol.Trendyol-LLM-8B-T1-GGUF), Q4_K_M, ~5,0 GB | **Apache-2.0** |
| Gemma 4 12B | [Google'ın GGUF dosyası](https://huggingface.co/google/gemma-4-12B-it-qat-q4_0-gguf), QAT q4_0, ~7,0 GB | **Apache-2.0** |

Lisans bilgisi uygulamadaki katalog açıklamasından alınmıştır. Bir modeli kullanmadan önce güncel koşulları modelin Hugging Face sayfasından okuyun.

Model Merkezi'ndeki **HuggingFace'den İçe Aktar** bölümüyle kurduğunuz başka GGUF modelleri de kendi lisanslarına tabidir; Katip bu modellerin lisansını denetlemez. 0.7.0'da katalogdan çıkarılan modelleri (Turkcell-LLM-7b-v1, OpenR1-Qwen-7B-Turkish, Qwen2.5-3B-Instruct, BitNet b1.58-2B-4T) önceden indirdiyseniz dosyanız silinmez; o dosyalar da kendi lisanslarına tabidir.

Modelleri çalıştıran `llama-server`, [llama.cpp](https://github.com/ggml-org/llama.cpp) projesinin GitHub'daki sürümlerinden indirilir (**MIT**). O da uygulamayla dağıtılmaz.

## Üçüncü taraf bileşenler

Katip ikilisine gömülen kod ve dil verilerinin listesi [THIRD_PARTY_NOTICES.md]({{ site.repo }}/blob/main/src-tauri/THIRD_PARTY_NOTICES.md) dosyasındadır.

Dil araçları için gömülen bileşenler:

- [akana-core](https://crates.io/crates/akana-core) (Türkçe biçimbilim motoru): **MIT ya da Apache-2.0**
- [candle](https://github.com/huggingface/candle) (LLM'siz modelleri çalıştıran sinir ağı kitaplığı): **MIT ya da Apache-2.0**
- [SQLite](https://www.sqlite.org/) (sözlük veritabanını okur): kamu malı
- [hunspell-wasm](https://www.npmjs.com/package/hunspell-wasm) (yazım denetimi): **LGPL-2.0, GPL-2.0 ya da MPL-1.1**

Metin tanıma için gömülen bileşenler:

- [Tesseract](https://github.com/tesseract-ocr/tesseract) (metin tanıma motoru): **Apache-2.0**
- [Leptonica](http://www.leptonica.org/) (görüntü işleme): iki maddeli **BSD** türü lisans
- [tesseract-rs](https://crates.io/crates/tesseract-rs) (Rust bağlaması): **MIT**
- [hayro](https://crates.io/crates/hayro) (PDF sayfalarını görüntüye çevirme): **MIT ya da Apache-2.0**
- [image](https://crates.io/crates/image) (görüntü dosyalarını okuma): **MIT ya da Apache-2.0**

Arayüzde kullanılan Inter yazı tipi **SIL Open Font License 1.1** altındadır; simgeler Lucide'dendir (**ISC**).

## Bu site

Sitede kullanılan Geist yazı tipleri [SIL Open Font License](/assets/fonts/OFL.txt) altındadır. Arayüz simgeleri Lucide'dendir (ISC lisansı).
