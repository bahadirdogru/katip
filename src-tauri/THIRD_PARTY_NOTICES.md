# Üçüncü taraf bildirimleri (Katip arka ucu)

Bu dosya, Katip ikilisine **gömülen** üçüncü taraf kod ve dil verilerini ve lisanslarını
listeler. Sözlük veritabanının (`veri/`) kaynak dökümü ve atıfları ayrı tutulur:
`veri/README.md` ve `docs/kaynaklar.md`.

## akana-core 0.12.0 — Türkçe biçimbilim motoru

- Kullanım: `src-tauri/src/dil/` (kelime çözümleme, çekim tablosu, heceleme, deasciify, kök sayımı).
- Kaynak: <https://crates.io/crates/akana-core>
- Lisans: **MIT OR Apache-2.0** (seçimli).
- Sürüm `Cargo.toml` içinde `=0.12.0` olarak sabitlenmiştir; `default-features = false`
  ile yalnızca biçimbilim, ses bilgisi ve normalleştirme modülleri derlenir.

akana-core aşağıdaki verileri kütüphaneye derlenmiş olarak içerir; bu veriler Katip
ikilisiyle birlikte dağıtılır. Tam metin ve değişiklik dökümü için crate'in kendi
`THIRD_PARTY_NOTICES` dosyasına bakın.

### Zemberek sözlükleri (zemberek-nlp)

- Kaynak: <https://github.com/ahmetaa/zemberek-nlp> (`morphology/src/main/resources/tr`)
- Telif: Ahmet A. Akın ve zemberek-nlp katkıcıları.
- Lisans: **Apache License 2.0**
- Gömülü biçim: akana-core içindeki `zemberek_lexicon.txt` ve kişi adları listesi
  (akana tarafından birleştirilmiş, ayıklanmış ve ek girdilerle genişletilmiştir).
  Biçim dizimi kuralları da zemberek-nlp tasarımının Rust'a aktarımıdır.

### Universal Dependencies Türkçe ağaç yapılarından türetilmiş olasılık önceliği

- Kaynak: Universal Dependencies r2.18 — UD_Turkish-BOUN, Kenet, Penn, Tourism, Atis ve
  FrameNet ağaç yapılarının eğitim ve geliştirme bölümleri
  (<https://github.com/UniversalDependencies>).
- Lisans: **CC BY-SA 4.0**
- Gömülü biçim: akana-core içindeki `prior.tsv.gz` — çözümlemeleri sıralamak için kullanılan
  sıklık tablosu ("DERIVED FROM CC BY-SA DATA"). Bu dosya CC BY-SA 4.0 koşullarına tabidir;
  Katip onu değiştirmeden kullanır. Ağaç yapılarının yazarları ve atıf metinleri crate'in
  `THIRD_PARTY_NOTICES` dosyasında sayılmıştır.

## candle 0.9 — sinir ağı çıkarımı

- Kullanım: `crates/katip-dilbilgisi` (`candle-core`, `candle-nn`), dil bilgisi denetimi.
- Kaynak: <https://github.com/huggingface/candle>
- Lisans: **MIT OR Apache-2.0** (seçimli).

## BERTurk kelime dağarcığı

- Kaynak: <https://huggingface.co/dbmdz/bert-base-turkish-cased>
- Lisans: **MIT**
- Gömülü biçim: `crates/katip-dilbilgisi/veri/vocab.txt`.

GECTurk modeli (<https://huggingface.co/GGLab/gec-tr-seq-tagger>, Apache-2.0) ve BERTurk modelinin
ağırlıkları (<https://huggingface.co/dbmdz/bert-base-turkish-cased>, MIT) ikiliye gömülmez;
kullanıcı isterse uygulama içinden indirir.

## Bilge-embedding-1B

- Kaynak: <https://huggingface.co/BILGEM-AI/Bilge-embedding-1B> (GGUF: <https://huggingface.co/risorc/risorc-Bilge-embedding-1B-GGUF>)
- Copyright © 2026 TÜBİTAK BİLGEM
- Lisans: TÜBİTAK Bilge Community License Agreement 1.0 (`bilge-community-1.0`)
- Built with Bilge — Bilge ile geliştirilmiştir — <https://bilge.gov.tr/license>

Ağırlıklar ikiliye gömülmez; kullanıcı isterse uygulama içinden indirir ve `llama-server` ile çalıştırılır.

## Tesseract 5 ve Leptonica — metin tanıma (OCR)

- Kullanım: `src-tauri/src/ocr/`; `tesseract-rs` ile kaynaktan derlenip ikiliye statik bağlanır.
- Tesseract: <https://github.com/tesseract-ocr/tesseract>, lisans **Apache License 2.0**.
- Leptonica 1.87: <http://www.leptonica.org/>, lisans iki maddeli BSD türü:

```
Copyright (C) 2001-2020 Leptonica.  All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:
1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above
   copyright notice, this list of conditions and the following
   disclaimer in the documentation and/or other materials
   provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
``AS IS'' AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED.  IN NO EVENT SHALL ANY
CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,
PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY
OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

- tesseract-rs 0.6.1: <https://crates.io/crates/tesseract-rs>, lisans **MIT**:

```
MIT License

Copyright (c) 2024 Cafer Can Gündoğdu

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

Türkçe model (`tur.traineddata`, <https://github.com/tesseract-ocr/tessdata_fast>, Apache-2.0)
ikiliye gömülmez; kullanıcı isterse uygulama içinden indirir.

## hayro 0.10 ve image 0.25 — sayfa ve görüntü okuma

- Kullanım: `src-tauri/src/ocr/sayfa.rs` (taranmış PDF sayfasını çizme, görüntü dosyasını çözme).
- Kaynak: <https://crates.io/crates/hayro>, <https://crates.io/crates/image>
- Lisans: ikisi de **MIT OR Apache-2.0** (seçimli). hayro: Copyright (c) The Hayro Authors.

## Örnek metin

- Ömer Seyfettin, "Pembe İncili Kaftan" (1917), ilk iki bölüm.
- Kaynak: <https://tr.wikisource.org/wiki/Pembe_%C4%B0ncili_Kaftan>
- Durum: **Kamu malı** (yazar 1920'de öldü).
- Gömülü biçim: `ornekler/pembe-incili-kaftan.md`.

## Lisans metinleri

- MIT: <https://opensource.org/license/mit>
- Apache License 2.0: <https://www.apache.org/licenses/LICENSE-2.0>
- CC BY-SA 4.0: <https://creativecommons.org/licenses/by-sa/4.0/legalcode>
