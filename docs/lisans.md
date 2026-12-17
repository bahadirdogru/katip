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

## Dil bilgisi modeli

Dil bilgisi denetiminin modeli, GECTurk'ün [`gec-tr-seq-tagger`](https://huggingface.co/GGLab/gec-tr-seq-tagger) etiketleyicisidir ve **Apache-2.0** ile lisanslıdır. Uygulamayla dağıtılmaz; Ayarlar'dan siz indirirsiniz. Uygulamaya gömülü kelime dağarcığı [BERTurk](https://huggingface.co/dbmdz/bert-base-turkish-cased)'ündür (MIT).

## Yapay zekâ modelleri

İndirdiğiniz GGUF modelleri kendi lisanslarına tabidir. Koşulları modelin Hugging Face sayfasında bulabilirsiniz.

## Üçüncü taraf bileşenler

Katip ikilisine gömülen kod ve dil verilerinin listesi [THIRD_PARTY_NOTICES.md]({{ site.repo }}/blob/main/src-tauri/THIRD_PARTY_NOTICES.md) dosyasındadır.

## Bu site

Sitede kullanılan Geist yazı tipleri [SIL Open Font License](/assets/fonts/OFL.txt) altındadır. Arayüz simgeleri Lucide'dendir (ISC lisansı).
