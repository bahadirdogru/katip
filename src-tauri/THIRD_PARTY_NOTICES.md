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

## Örnek metin

- Ömer Seyfettin, "Pembe İncili Kaftan" (1917), ilk iki bölüm.
- Kaynak: <https://tr.wikisource.org/wiki/Pembe_%C4%B0ncili_Kaftan>
- Durum: **Kamu malı** (yazar 1920'de öldü).
- Gömülü biçim: `ornekler/pembe-incili-kaftan.md`.

## Lisans metinleri

- MIT: <https://opensource.org/license/mit>
- Apache License 2.0: <https://www.apache.org/licenses/LICENSE-2.0>
- CC BY-SA 4.0: <https://creativecommons.org/licenses/by-sa/4.0/legalcode>
