# Katip sözlük verisi

`sozluk.db`, Katip'in çevrimdışı dil özelliklerini (sözlük tanımları, eş/zıt anlamlılar, deyimler,
atasözleri, yazım listesi, yazım yanlışları, sıklık, özel adlar, bulmaca) besleyen tek dosyalık,
salt okunur bir SQLite veritabanıdır. `tools/sozluk-derle` aracıyla üretilir ve
`crates/katip-sozluk` kitaplığıyla okunur. Elle düzenlenmez.

| Dosya | İçerik |
|---|---|
| `sozluk.db` | Derlenmiş veritabanı (şema sürümü 2) |
| `KAYNAKLAR.json` | Makinece okunur kaynak bildirimi: ad, URL/yol, lisans, atıf, indirilme tarihi, SHA-256, ham ve son kayıt sayıları |
| `yerel/*.tsv` | Katip'in elle yazılmış listeleri (en yüksek öncelik, AGPL-3.0) |
| `yerel/mythes-tr/`, `yerel/conceptnet/` | Üçüncü taraf kaynaklardan süzülmüş eş/zıt anlam listeleri; kendi lisanslarıyla etiketlenir, düşük öncelik |
| `yerel/ham/` | Proje sahibinin verdiği ham dosyalar (kökeni/lisansı belgelenmemiş; aşağıya bakın) |
| `.onbellek/` | `sozluk-derle`'nin indirdiği kaynakların önbelleği (git'e girmez; yalnızca bu araç yazar) |
| `islenmis/` | Ham kaynaklardan betikle üretilmiş, derlemeye girmeye aday listeler (git'te) |
| `kaynak/` | İndirilmiş ham sözlük/dil kaynakları, olduğu gibi (git'e girmez) |
| `derlem/` | Büyük metin/konuşma derlemleri (git'e girmez) |
| `arac/` | Veri değeri az, kod ağırlıklı depolar: başvuru için (git'e girmez) |

## Klasör düzeni (ham → işlenmiş → derleme)

```
veri/
├── sozluk.db, KAYNAKLAR.json         derlenmiş çıktı
├── yerel/                            Katip listeleri + yerel/ham (derlemeye doğrudan girer)
├── .onbellek/                        sozluk-derle indirme önbelleği (derlemeye doğrudan girer)
├── islenmis/                         betikle üretilmiş ara ürünler
│   └── tur/                          sözcük türü listeleri (tools/veri-isle/tur_listeleri.py)
├── kaynak/                           ham kaynaklar (dokunulmaz)
│   ├── sozluk/                       WordNet'ler, eş anlam sözlükleri, ConceptNet, küfür listeleri…
│   │   └── tdk-kokenli/              TDK'dan türemiş setler: lisans sorunlu, derlemeye girmez
│   ├── morfoloji/                    Zemberek, TRmorph, Nuve, UniMorph, TrMor…
│   ├── agac/                         UD ağaç bankaları (biçim→kök)
│   ├── siklik/                       FrequencyWords, DerlemTR, trstop
│   ├── yazim/                        hunspell-tr, TurkishSpellChecker
│   └── _yonetim/                     indirme betikleri, kayıtlar, kalite raporu, yol_esleme.tsv
├── derlem/
│   ├── metin/                        Özenli/Akademik Derlem, BellaTurca, mahkeme kararları, web…
│   ├── konusma/                      konuşma derlemleri (ses)
│   ├── talimat/                      LLM talimat setleri
│   └── degerlendirme/                TrGLUE
└── arac/                             fixy, vnlp, mukayese, akana… (kod depoları)
```

Kural: `kaynak/` ve `derlem/` altındakiler olduğu gibi kalır; onlardan üretilen her şey bir betikle
`islenmis/` altına yazılır; derlemeye yalnızca `yerel/`, `.onbellek/` ve (eklenirse) `islenmis/` girer.
Eski `.onbellek/katalog/` yollarının yeni karşılıkları `kaynak/_yonetim/yol_esleme.tsv` içindedir;
`_yonetim/` altındaki indirme ve kalite betikleri hâlâ eski yolları kullanır.

### Tür listeleri (`islenmis/tur/`)

`python3 -I tools/veri-isle/tur_listeleri.py` ile üretilir. Zemberek (Apache-2.0), Starlang
Dictionary (GPL-3.0), TRmorph (MIT) ve Nuve (MIT) kök sözlüklerinin türleri sozluk.db tür adlarına
eşlenir (ek olarak `ikileme`, `yansıma`); eylem gövdelerine -mak/-mek eklenir. `tur_listesi.tsv`
her (sözcük, tür) için onaylayan kaynakları ve sozluk.db ile karşılaştırmayı (`evet`/`farkli`/`yok`)
verir; `<tür>.txt` dosyaları düz listelerdir; sayımlar `OZET.md`'de. Birleşik liste GPL-3.0'dır.

## Lisans

**Veritabanı bir derlemedir; tek bir lisansı yoktur.** Her kayıt, geldiği kaynak(lar)ın bit
maskesini (`kaynak` sütunu, bit = `1 << kaynak.id`) taşır ve her kaynak kendi lisansını korur.
Katip'in kodu ve kendi listeleri (`yerel/*.tsv`) AGPL-3.0'dır. Lisans ve atıf metinleri
`kaynak` tablosunda, `KAYNAKLAR.json` içinde ve kitaplığın `kaynaklar()` çağrısında bulunur;
uygulamanın "Hakkında" ekranında gösterilmelidir.

> **Uyarı — lisansı belirtilmemiş kaynaklar.** `yerel/ham/` altındaki dosyaların kökeni ve
> lisansı belgelenmemiştir; `word_data_all.csv`, `sozluk.xml`, `imla_kilavuzu.txt`,
> `kelimelistesi.txt` ve `Kelime_Listesi.txt` içerik ve biçim olarak TDK Güncel Türkçe Sözlük /
> Yazım Kılavuzu verisidir. Bu kaynakların yeniden dağıtım hakkı **doğrulanmamıştır**; lisans
> alanları "belirtilmemiş — proje sahibi inceleyecek" olarak işaretlidir. Veritabanı ya da bu
> dosyalar yayımlanmadan önce incelenmeli; gerekirse ilgili kaynak `--haric <kod>` ile
> derlemeden çıkarılmalıdır (kayıt düzeyinde etiketleme bunu kayıpsız yapar).

| Öncelik | Kod | Kaynak | Lisans | Katkı |
|---|---|---|---|---|
| 0 | `katip` | `yerel/*.tsv` | AGPL-3.0 | her tür kayıt |
| 1 | `word-data-csv` | `yerel/ham/word_data_all.csv.gz` | belirtilmemiş | tanım, tür, yazarlı örnek, köken, söyleyiş, birleşikler, deyim/atasözü |
| 2 | `sozluk-xml` | `yerel/ham/sozluk.xml.gz` | belirtilmemiş | tanım, örnek, birleşikler, deyim/atasözü |
| 3 | `kenet` | [KeNet Türkçe WordNet](https://github.com/StarlangSoftware/TurkishWordNet) | CC BY-SA 4.0¹ | tanım, örnek, eş/zıt anlam |
| 4 | `vikisozluk` | [Vikisözlük](https://tr.wiktionary.org) ([kaikki.org](https://kaikki.org/trwiktionary/) dökümü + `yerel/ham/atasozleri_ham.csv`) | CC BY-SA 4.0 | tanım, örnek, eş/zıt anlam, deyim, atasözü, çekimli biçim→kök, yazım yanlışı |
| 5 | `deyimler-sql` | `yerel/ham/deyimler.sql` | belirtilmemiş | deyim + anlam + örnek |
| 6 | `atasozu-deyim` | [Kreb1907/turkish-proverbs-idioms](https://huggingface.co/datasets/Kreb1907/turkish-proverbs-idioms) | CC BY 4.0 | deyim, atasözü |
| 7 | `es-anlam` | [agmmnn/turkish-thesaurus-synonyms-antonyms](https://huggingface.co/datasets/agmmnn/turkish-thesaurus-synonyms-antonyms) | CC BY-SA 4.0 | eş/zıt anlam (tamamlayıcı) |
| 8 | `bulmaca-sql` | `yerel/ham/bulmaca.sql` | belirtilmemiş | bulmaca, tek sözcüklü sorulardan eş anlam |
| 9 | `turkce-sozluk-sql` | `yerel/ham/turkce_sozluk.sql` | belirtilmemiş | türsüz tanım (en düşük öncelik) |
| 10–11 | `atasozleri-txt`, `atasozleri-json` | `yerel/ham/atasozleri.txt`, `DATA.json` | belirtilmemiş | atasözü metni |
| 12 | `derlemtr` | [DerlemTR 2016](https://github.com/ahmetax/derlemtr) (trstop deposundan) | MIT | sıklık (ilk 10.000) |
| 13 | `frequency-words` | [hermitdave/FrequencyWords](https://github.com/hermitdave/FrequencyWords) 2018 tr 50k | CC BY-SA 4.0 | sıklık (alt yazı) |
| 14 | `trstop` | [ahmetax/trstop](https://github.com/ahmetax/trstop) | MIT | etkisiz sözcükler |
| 15 | `starlang-yanlis` | [StarlangSoftware/Dictionary](https://github.com/StarlangSoftware/Dictionary) `turkish_misspellings.txt` | GPL-3.0 | yazım yanlışları (süzülmüş) |
| 16–18 | `imla-kilavuzu`, `kelimelistesi`, `kelime-listesi` | `yerel/ham/imla_kilavuzu.txt`, `kelimelistesi.txt`, `Kelime_Listesi.txt` | belirtilmemiş | yazım listesi, ek ipucu |
| 19–22 | `erkek-isimler`, `kadin-isimler`, `tum-isimler`, `isimler-sozlugu` | `yerel/ham/*_isimler.txt`, `Türkçe İsimler Sözlüğü.xlsx` | belirtilmemiş | kişi adları (cinsiyet, köken, anlam) |
| 23 | `yer-isimleri` | `yerel/ham/yer_isimleri.txt` | belirtilmemiş | yer adları |
| 24 | `yoresel-kelimeler` | `yerel/ham/yoresel_kelimeler_seed.ts` ([erhanmeydan/yoresel-kelimeler](https://github.com/erhanmeydan/yoresel-kelimeler)) | MIT (depo); veri kökeni incelenmeli | il etiketli yöresel kelime, deyim, atasözü |
| 25 | `mythes-tr` | `yerel/mythes-tr/*.tsv` ([maidis/mythes-tr](https://github.com/maidis/mythes-tr)) | LGPL-2.1 | süzülmüş eş/zıt anlam |
| 26 | `conceptnet` | `yerel/conceptnet/*.tsv` ([ConceptNet 5.7](https://conceptnet.io)) | CC BY-SA 4.0 | süzülmüş eş/zıt anlam |

¹ KeNet deposunun README'si veri dosyalarının CC BY-SA 4.0 olduğunu söyler; `kenet.xml` başlığı
(`license="GPL-3"`) ve depodaki LICENSE dosyası GPL-3.0 der. Burada README esas alınmıştır.

Atıf: CC BY-SA ve CC BY kaynakları değiştirilerek (süzme, birleştirme, biçimleme) kullanılmıştır;
bu kaynaklardan gelen kayıtlar aynı lisansla paylaşılır. Tam atıf metinleri `KAYNAKLAR.json`
içindeki `atif` alanlarındadır. Kullanılmayan kaynaklar: sozluk.gov.tr'den doğrudan indirme,
kelimelen.com, TS Corpus (araç bunlara hiç bağlanmaz).

## Yeniden derleme

```sh
cd tools/sozluk-derle
cargo run --release -- derle              # eksik kaynakları indirir, veri/sozluk.db ve KAYNAKLAR.json yazar
cargo run --release -- derle --offline    # yalnızca veri/.onbellek/ ve veri/yerel/
cargo run --release -- derle --yenile     # kaynakları yeniden indirir
cargo run --release -- derle --offline --haric word-data-csv --haric sozluk-xml   # kaynak çıkararak
cargo run --release -- sorgula ara göz    # sorgu (ayrıca: onerile, es, zit, deyim, ozelad, yazim, bulmaca, kaynaklar, istatistik...)
cargo run --release -- ornekler           # standart doğrulama sorguları
```

İndirmeler `katip-sozluk-derle/0.1` kullanıcı ajanıyla düz HTTPS GET'tir. Aynı girdilerle
çıktı bayt düzeyinde aynıdır. Bir kaynak indirilemez ya da ayrıştırılamazsa derleme durur;
yerine başka kaynak konmaz.

## Yerel listeler (`yerel/*.tsv`)

Kendi listelerinizi bu dosyalara yazıp yeniden derleyin. Biçim: UTF-8; sütunlar **sekme** ile
ayrılır; `#` ile başlayan ve boş satırlar yok sayılır; ilk veri satırı sütun adlarıdır;
sondaki boş sütunlar yazılmayabilir. Geçersiz satır derlemeyi satır numarasıyla durdurur.

| Dosya | Sütunlar | Not |
|---|---|---|
| `sozluk.tsv` | `kelime`, `tur`, `tanim`, `ornek` | `tur`: ad, eylem, sıfat, zarf, zamir, edat, bağlaç, ünlem, özel ad, kısaltma, sayı, ifade, diğer (isim/fiil/ön ad/belirteç de olur) |
| `es_anlam.tsv` | `kelime`, `es_anlamli` | hücrede `;` ile birden çok sözcük; ilişki iki yönlüdür |
| `zit_anlam.tsv` | `kelime`, `zit_anlamli` | aynı |
| `deyimler.tsv` | `deyim`, `anlam`, `ornek` | aynı deyim farklı anlamlarla yinelenebilir |
| `atasozleri.tsv` | `atasozu`, `anlam` | sondaki nokta ve baş harf önemsizdir |
| `yanlis_dogru.tsv` | `yanlis`, `dogru`, `aciklama` | diğer kaynaklardaki aynı yanlışın önüne geçer |

Depodaki satırlar örnektir. Ham dosyalar (`yerel/ham/`) olduğu gibi okunur; 10 MB'tan büyükler
`.gz` olarak saklanır ve saydam açılır.

## Birleştirme kuralları

- Sözcük kimliği Türkçe normalleştirilmiş biçimdir (NFC, İ→i / I→ı küçültme, boşluk daraltma,
  çevredeki noktalama atılır); ayrıca ASCII'ye katlanmış `duz` anahtarı (ç→c, ğ→g, ı→i, ö→o,
  ş→s, ü→u, â→a, î→i, û→u) aksansız aramayı sağlar.
- Madde = (sözcük, tür). Tanımlar madde içinde normalleştirilmiş metne göre (ve Jaccard ≥ 0,8
  benzerlikle) tekilleştirilir; metin en öncelikli kaynaktan alınır, tüm kaynaklar maskeye yazılır.
  Türü bilinmeyen tanım, aynı tanımı taşıyan türe; yoksa sözcüğün tek türüne; o da yoksa "diğer"e gider.
- Eş/zıt anlam ilişkileri sırasız çift olarak bir kez saklanır (`a < b`), kaynak maskesiyle.
  Aynı çift hem eş hem zıt görünürse düşük öncelikli olan atılır.
- Deyim/atasözleri noktalama, harf büyüklüğü ve ayraçlı seçenekler ("(veya …)") yok sayılarak
  birleşir; anlamları birleştirilir. Tipi bildirmeyen kaynaklarda (sözlük dökümleri) tip, bildiren
  en öncelikli kaynaktan alınır; yoksa tahmin edilir (mastarla bitenler ve kısa olanlar deyim,
  dört ve daha çok sözcüklü tümceler atasözü).
- Süzgeçler: boş/yer tutucu tanımlar, yalnızca çekimli biçim olan Vikisözlük sayfaları (bunlar
  `cekim` tablosuna biçim→kök olarak gider), köy/belde saplamaları, viki biçimleme kalıntıları,
  beşten çok sözcüklü madde başları, rakam/ayraç içeren ilişki sözcükleri atılır. Starlang yazım
  yanlışı listesinden yalnızca aksan farkından ibaret olmayan sözcük→sözcük çiftleri alınır.
- Sıklık: iki derlem `siklik` tablosunda ayrı tutulur; `kelime.sira` ikisinin küçüğüdür ve
  `onerile` sıralamasında kullanılır.

## Şema (özet)

`meta`, `kaynak` (lisans, atıf, tarih, sha256, `dahil`, sayımlar), `kelime` (anahtar, duz, yazim,
sira, bayrak: 1 tanımlı / 2 yazım listesinde), `kelime_ek` (köken, söyleyiş), `anlam` (paylaşılan
tanım metinleri), `tanim` (kelime_id, tur, sira → anlam_id, kaynak, etiket, ornek, ornek_kaynak),
`iliski` (a, tip, b, kaynak), `birlesik`, `yazim` (ek ipucu), `soz` + `soz_anlam` + `soz_kelime`
+ `soz_fts` (FTS5, katlanmış belirteçler), `cekim`, `siklik`, `etkisiz`, `yanlis`, `ozel_ad`,
`bulmaca`. Tam tanım ve açıklamalar: `crates/katip-sozluk/src/sema.rs`.
