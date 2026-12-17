# katip-dilbilgisi

Katip'in LLM'siz Türkçe dil bilgisi denetimi. Saf Rust; ek çalıştırıcı (ONNX, DLL) gerekmez.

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

## Sınama

```bash
cargo test --release
KATIP_GEC_MODEL=<pytorch_model.bin> cargo test --release            # gerçek modelle
cargo run --release --example denetle -- <model> [ayri-de] < metin.txt
```

## Kaynaklar

- Model: [GGLab/gec-tr-seq-tagger](https://huggingface.co/GGLab/gec-tr-seq-tagger) (GECTurk), Apache-2.0.
- `veri/vocab.txt`: [dbmdz/bert-base-turkish-cased](https://huggingface.co/dbmdz/bert-base-turkish-cased) (BERTurk) kelime dağarcığı, MIT.
- GECTurk'ün GitHub deposundaki Python düzeltme kodunun lisansı belirtilmemiştir; kullanılmadı. `src/kurallar.rs` yazım kurallarından yola çıkılarak yeniden yazıldı.
