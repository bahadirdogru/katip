---
title: Lisans
description: Katip'in kodu AGPL-3.0 ile lisanslıdır; gömülü veriler ve üçüncü taraf bileşenler kendi lisanslarını korur.
---

# Lisans

## Kod

Katip'in kodu **GNU Affero General Public License, sürüm 3** (`AGPL-3.0`) ile lisanslıdır. Tam metin depodaki [LICENSE]({{ site.repo }}/blob/main/LICENSE) dosyasındadır.

Katip'i değiştirip bir ağ hizmeti olarak başkalarının kullanımına sunarsanız, AGPL bu kullanıcılara kendi sürümünüzün kaynak kodunu aynı lisansla sunmanızı şart koşar.

## Dil verileri

Sözlük veritabanı bir derlemedir ve tek bir lisansı yoktur. Her kayıt geldiği kaynağın etiketini taşır ve her kaynak kendi lisansını korur. Katip'in kendi elle yazılmış listeleri AGPL-3.0'dır.

- Kaynak bazında lisanslar, kararlar ve notlar: [Veri kaynakları](kaynaklar.md)
- Derlenmiş veritabanının dökümü ve atıflar: [veri/README.md]({{ site.repo }}/blob/main/veri/README.md)

## LLM'siz dil modelleri

Aşağıdaki modellerin hiçbiri uygulamayla dağıtılmaz; ilk açılıştaki **Akıllı özellikleri indir** penceresinden ya da **Ayarlar › Model Merkezi**'nden siz indirirsiniz. Her biri kendi lisansına tabidir.

Dil bilgisi denetiminin modeli, GECTurk'ün [`gec-tr-seq-tagger`](https://huggingface.co/GGLab/gec-tr-seq-tagger) etiketleyicisidir ve **Apache-2.0** ile lisanslıdır. Uygulamayla dağıtılmaz; Ayarlar'dan siz indirirsiniz. Uygulamaya gömülü kelime dağarcığı [BERTurk](https://huggingface.co/dbmdz/bert-base-turkish-cased)'ündür (MIT); aşağıdaki BERTurk tabanlı modeller de aynı dağarcığı kullanır.

Eş anlamlıları cümleye göre sıralayan bağlam modeli BERTurk'ün kendisidir (`dbmdz/bert-base-turkish-cased`, **MIT**). O da uygulamayla dağıtılmaz; Ayarlar'dan siz indirirsiniz.

Kişi ve yer adlarını tanıyan model [`akdeniz27/bert-base-turkish-cased-ner`](https://huggingface.co/akdeniz27/bert-base-turkish-cased-ner)'dır (**MIT**). BERTurk (`dbmdz/bert-base-turkish-cased`, MIT) üzerine haber metniyle eğitilmiştir.

Noktalama önerisinin modeli [`uygarkurt/bert-restore-punctuation-turkish`](https://huggingface.co/uygarkurt/bert-restore-punctuation-turkish)'tir (**MIT**). O da BERTurk tabanlıdır.

Duygu akışının modeli [`emrecan/bert-base-turkish-cased-allnli_tr`](https://huggingface.co/emrecan/bert-base-turkish-cased-allnli_tr)'dir (**MIT**). BERTurk üzerine Türkçe NLI veri kümeleriyle (nli_tr) eğitilmiş bir doğal dil çıkarımı modelidir; Katip onu sıfır atışla duygu tonu için kullanır.

Anlamsal arama modeli TÜBİTAK BİLGEM'in [Bilge-embedding-1B](https://huggingface.co/BILGEM-AI/Bilge-embedding-1B)'sidir; Katip, aynı ağırlıkların [topluluk GGUF dönüşümünü](https://huggingface.co/risorc/risorc-Bilge-embedding-1B-GGUF) indirir. Lisansı **TÜBİTAK Bilge Topluluk Lisansı 1.0**'dır (`bilge-community-1.0`: Apache-2.0 ve ek koşullar). Uygulamayla dağıtılmaz; Ayarlar'dan siz indirirsiniz. Lisansın istediği bildirim: **Bilge ile geliştirilmiştir** — <https://bilge.gov.tr/license>. Katip TÜBİTAK ya da TÜBİTAK BİLGEM tarafından onaylanmış, sınanmış ya da desteklenmiş değildir.

Metin tanımanın (OCR) modeli, Tesseract projesinin [`tessdata_fast`](https://github.com/tesseract-ocr/tessdata_fast) deposundaki Türkçe verisidir (`tur.traineddata`, **Apache-2.0**). Modeli okuyan Tesseract motoru ise uygulamanın içindedir; bkz. [Üçüncü taraf bileşenler](#üçüncü-taraf-bileşenler).

## Örnek metin

**Dosya › Örnek metin** ile açılan metin, Ömer Seyfettin'in (1884–1920) *Pembe İncili Kaftan* hikâyesinden bir bölümdür. Yazar 1920'de öldüğü için eser **kamu malıdır**. Metin [Vikikaynak](https://tr.wikisource.org/wiki/Pembe_%C4%B0ncili_Kaftan)'tan alındı; yapılan değişiklikler [`ornekler/README.md`]({{ site.repo }}/blob/main/ornekler/README.md) dosyasındadır.

## Yapay zekâ modelleri

İndirdiğiniz GGUF modelleri kendi lisanslarına tabidir. Koşulları modelin Hugging Face sayfasında bulabilirsiniz.

## Üçüncü taraf bileşenler

Katip ikilisine gömülen kod ve dil verilerinin listesi [THIRD_PARTY_NOTICES.md]({{ site.repo }}/blob/main/src-tauri/THIRD_PARTY_NOTICES.md) dosyasındadır.

Metin tanıma için gömülen bileşenler:

- [Tesseract](https://github.com/tesseract-ocr/tesseract) (metin tanıma motoru): **Apache-2.0**
- [Leptonica](http://www.leptonica.org/) (görüntü işleme): iki maddeli **BSD** türü lisans
- [tesseract-rs](https://crates.io/crates/tesseract-rs) (Rust bağlaması): **MIT**
- [hayro](https://crates.io/crates/hayro) (PDF sayfalarını görüntüye çevirme): **MIT ya da Apache-2.0**
- [image](https://crates.io/crates/image) (görüntü dosyalarını okuma): **MIT ya da Apache-2.0**

## Bu site

Sitede kullanılan Geist yazı tipleri [SIL Open Font License](/assets/fonts/OFL.txt) altındadır. Arayüz simgeleri Lucide'dendir (ISC lisansı).
