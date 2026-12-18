# katip-dilbilgisi

Katip'in LLM'siz Türkçe dil bilgisi denetimi ve eş anlamlıların cümleye göre sıralanması. Saf Rust; ek çalıştırıcı (ONNX, DLL) gerekmez.

```
metin → cümleler → BERT etiketleyici (kelime başına 25 kural + güven)
      → kural kodu yeni yazımı üretir → biçimbilim (akana-core) doğrular → öneri
```

- Model uygulamayla gelmez; Ayarlar › Model Merkezi'nden sabit sürümü indirilir (440 MB) ve SHA-256 ile doğrulanır. İlk denetimde yüklenir (~0,6 sn), iki dakika kullanılmayınca bellekten bırakılır (`src-tauri/src/dilbilgisi.rs`).
- Güveni düşük ya da sonucu çözümleyicinin tanımadığı bulgular gösterilmez.
- 6. kural (ayrı yazılmış bulunma eki: "sen de kalmış" → "sende") doğru yazılmış "de/da"yı da işaretlediği için isteğe bağlıdır.

## Ölçüm

| Küme | 6. kural kapalı | açık |
|------|-----------------|------|
| Elle yazılmış 36 hatalı cümle, tam düzelen | 27 | 29 |
| Elle yazılmış 24 doğru cümle, yanlış alarm | 0 | 0 |
| Sözlükteki 1.000 edebî örnek cümle, işaretlenen | 2 | 9 |
| Başka 955 edebî örnek cümle, işaretlenen | 2 | 6 |
| GECTurk sınaması, 507 hatalı cümleden geçerli bir hedefe düzelen | 69 | 301 |
| GECTurk sınaması, 510 doğru cümlede işaretlenen | 12 | 24 |

Eşikler ve kurallar ilk üç kümeye bakılarak ayarlandı. 955'lik küme ayarda kullanılmadı; ancak oradaki iki yanlış alarm (ilk ölçüm 4 ve 8) sonradan bir kuralla giderildi. GECTurk kümesindeki hataların çoğu 6. kuraldandır.

## Bağlama göre sıralama

`Siralayici` (`src/baglam.rs`), aynı BERT gövdesini BERTurk'ün maskeli dil modeli başlığıyla kullanır ve eş anlamlıları cümleye uygunluğuna göre puanlar. Hedefin yeri adayın parça sayısı kadar `[MASK]` ile doldurulur; adayın parçalarının o konumlardaki log olasılıklarının ortalaması puandır. Maskeli cümle adaydan bağımsız olduğundan 25 aday için 3–4 geçiş yeter. Model (424 MB, MIT) ayrıca indirilir; beş dakika kullanılmayınca bırakılır.

Ölçüm: sıfat olarak kullanılan çok anlamlı kelimelerle 60 cümle. Her cümlenin adayları `sozluk.db`'deki eş anlamlılardır (ilk 30); hangilerinin cümleye uyduğuna sonuçlardan önce elle karar verildi. İkinci 30 cümle, yöntem seçildikten sonra yazıldı.

| Sıralama | İlk öneri uygun (1. küme) | (2. küme) | İlk 3'te uygun var (1.) | (2.) |
|----------|----|----|----|----|
| Sözlük sırası | 7/30 | 11/30 | 17/30 | 22/30 |
| Parçaları tek tek maskeleme (sözde olabilirlik) | 7/30 | – | 16/30 | – |
| Bütün kelime maskesi (seçilen) | 23/30 | 23/30 | 28/30 | 29/30 |

Cümle başına süre ortanca ~0,33 sn (işlemci, 25 aday). Uygunluk kararları tek kişinindir; kümeler yalnızca sıfatlardan oluşur.

## Sınama

```bash
cargo test --release
KATIP_GEC_MODEL=<pytorch_model.bin> KATIP_BERTURK=<model.safetensors> cargo test --release   # gerçek modellerle
cargo run --release --example denetle -- <model> [ayri-de] < metin.txt
cargo run --release --example sirala -- <model.safetensors> < cumleler.tsv   # "cümle {hedef} …<TAB>aday1|aday2"
```

## Kaynaklar

- Model: [GGLab/gec-tr-seq-tagger](https://huggingface.co/GGLab/gec-tr-seq-tagger) (GECTurk), Apache-2.0.
- Bağlam modeli: [dbmdz/bert-base-turkish-cased](https://huggingface.co/dbmdz/bert-base-turkish-cased) (BERTurk), `model.safetensors`, MIT.
- `veri/vocab.txt`: [dbmdz/bert-base-turkish-cased](https://huggingface.co/dbmdz/bert-base-turkish-cased) (BERTurk) kelime dağarcığı, MIT.
- GECTurk'ün GitHub deposundaki Python düzeltme kodunun lisansı belirtilmemiştir; kullanılmadı. `src/kurallar.rs` yazım kurallarından yola çıkılarak yeniden yazıldı.
