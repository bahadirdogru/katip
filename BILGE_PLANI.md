# Katip'te tek LLM: TÜBİTAK Bilge 9B

Durum: taslak, 18 Aralık 2026. Kod yazılmadı, model bu bilgisayarda çalıştırılmadı. "Tahmin" yazmayan sayılar kaynağındaki ölçümdür.

## Karar önerisi

1. Katalogdaki dört modelin yerini **Bilge 9B tabanlı tek bir model** alsın.
2. Resmî `Bilge-9B-base` doğrudan kullanılamaz, çünkü talimat izlemez. İlk sürümde onun üzerine eğitilmiş bir **topluluk talimat sürümü**, sonra **Katip'in kendi düzeltme ince ayarı** kullanılsın.
3. Geçiş bir sınamaya bağlı olsun (1. aşama). Bilge'nin Türkçe metin düzeltmede iyi olduğunu gösteren yayımlanmış bir ölçüm bulamadım.
4. GECTurk denetimi kalsın. Kural hatalarını o bulur; Bilge akış, kısaltma, üslup, özet ve tutarlılık işlerini yapar.

## Bilge bugün ne sunuyor

| Model | Hugging Face'te | Katip'e uygunluğu |
|---|---|---|
| Bilge-9B-base | Var, lisans onayı ve oturum ister | Temel model: metni sürdürür, komut izlemez |
| Bilge-gemma3-27b-translate | Var | Yalnızca çeviri; 16 GB RAM için çok büyük |
| Bilge-embedding-1B | Var | Anlamsal arama içindir, metin üretmez. Katip 0.4.0'da bu iş için kullanılıyor |
| Bilge-1B-base | Yok; sitede "Takipte kalın" yazıyor | Temel model. İnce ayarla düşük bellekli bilgisayarlar için aday; TÜBİTAK'ın testlerinde ortalama 46,40 (9B: 59,29) |
| Bilge-gemma3-27B-it | Yok; sitede "Takipte kalın" yazıyor | Komut izler. Aynı boydaki çeviri modelinin Q4 dosyası 16,6 GB; 32 GB RAM gerekir. Kalite tavanı olarak ölçülür, varsayılan olamaz |

1B ve 27B-it yayımlandığında 1. aşamadaki metinlerle aynı karşılaştırmaya eklenir.

- **Yapı:** 9,03 milyar parametre, Qwen3 mimarisi, ağırlıklar sıfırdan eğitilmiş, 40.960 token bağlam.
- **Türkçe verimi:** TÜBİTAK'a göre kelime başına 1,4 token; cl100k_base'de 3. Aynı hızda daha çok kelime demektir.
- **Başarım:** TÜBİTAK'ın dört Türkçe testinde ortalama 59,29; gemma-2-9b 58,91, Qwen3-8B-Base 58,45. Fark küçük ve testlerin hiçbiri metin düzeltmeyi ölçmüyor.
- **TÜBİTAK'ın uyarısı:** SSS sayfası, ince ayar yapılmadan base üzerine soru-cevap uygulaması kurulmasını önermiyor.

## Hangi sürüm

Bilge kesme işaretinden sonraki ekleri bölmez (`Ankara'dan` → `Ankara` + `'dan`). GGUF dosyası `llama-bpe` etiketliyse ekler yanlış bölünür. Bir yayımcının ölçümünde kesme işaretli satırların 1.979/6.678'i farklı bölünmüş. Katip için `bilge` etiketli dosya şart. Etiketleri dosya başlıklarından okudum:

| Aday (Q4_K_M) | Etiket | Boyut | Not |
|---|---|---|---|
| SBC-Bilge-9B-Instruct | `bilge` | 5,53 GB | llama.cpp desteğini yazan kişinin modeli; düşünme kapatılabilir |
| Defne-Bilge-9B | `bilge` | 5,53 GB | SFT ve DPO; düşünme varsayılan olarak kapalı |
| KTS-Bilge-9B-Sohbet | `llama-bpe` | 5,97 GB | Bu dosyayla elenir |
| Kıvılcım-Bilge-9B-Instruct-TR | `llama-bpe` | 5,53 GB | Bu dosyayla elenir |

İlk iki aday sınanır, iyi olan seçilir. Depo sürümü ve SHA-256 sabitlenir:

- SBC: sürüm `eaa3012d…`, SHA-256 `d6a1048000e242206059bf663327772ad1866d5f716d9c7b9431f5a5ef713cbf`
- Defne: sürüm `90743fca…`, SHA-256 `bebe4879392c273fec4537270324a2a533e68cf50e6c974842e559fabcab25b7`

## Donanım

| RAM | Davranış |
|---|---|
| 16 GB ve üstü | Önerilir |
| 12 GB | Uyarıyla açılır |
| 8 GB ve altı | LLM sunulmaz; GECTurk, sözlük, yazım ve metin çözümlemesi çalışmayı sürdürür |

- Bellek hesabı: 5,5 GB model, 4.096 bağlam için yaklaşık 0,6 GB önbellek ve çalışma payı; toplam 6,5-7 GB.
- Bugünkü `compute_fit_status` yalnızca dosya boyutuna bakıyor ve 8 GB'lık bilgisayara "yavaş olabilir" der. Bağlam ve işletim sistemi payı eklenmeli.
- Hız: M4 Mac'te yalnızca işlemciyle 19 token/s ölçülmüş. Çift kanal DDR4-2133 bellekli i7-6700'de tavan yaklaşık 6 token/s (bellek hızından **tahmin**). 100 kelimelik paragraf yarım dakikayı bulabilir.
- **Bedeli:** bugün 2 ve 4 GB RAM için önerilen BitNet ve Qwen 3B kalkar; bu kullanıcılar yapay zekâ düzeltmesini kaybeder.
- **macOS Intel:** incelenen llama.cpp sürümünde (b13368) bu platform için hazır paket yok. Orada LLM sunulmamalı ya da sunucu ayrıca derlenmeli.

## Katip'teki iş bölümü

| İş | Yapan |
|---|---|
| Yazım, "de/da", "ki", kesme işareti | Sözlük ve GECTurk |
| Anlatım bozukluğu, akış, kısaltma, resmî üslup | Bilge |
| Olay örgüsü özeti | Bilge, bölüm bölüm |
| Tutarlılık denetimi | Bilge, yapılandırılmış yanıtla |
| Son karar | Yazar; her öneri ayrı onaylanır |

**Düzeltme akışı:** paragraf → Bilge → güvenlik süzgeci → fark kartı → yazar onayı.

Güvenlik süzgeci modelden bağımsızdır ve şu durumlarda öneriyi göstermez ya da işaretler:

- sayı, tarih ya da özel ad değişmiş veya kaybolmuşsa
- uzunluk moda göre beklenen aralığın dışındaysa
- biçimbilim motorunun tanımadığı yeni bir kelime eklenmişse
- yanıtta `<think>`, etiket ya da açıklama kalmışsa

## Kod değişiklikleri

| Yer | Değişiklik |
|---|---|
| `llm/models.rs` | Katalog tek kayda iner; `sha256` ve depo sürümü eklenir |
| `llm/downloader.rs` | İndirilen model SHA-256 ile doğrulanır (GECTurk'teki gibi) |
| `llm/manager.rs` | llama-server sürümü denetlenir. `bilge` desteği 11 Aralık'ta birleşti, v1.2.0'ın gösterdiği b13368'de var; eski kurulumlar güncellenmeli |
| `llm/client.rs` | Düşünme kapatılır, üretim sınırı eklenir (bugün yok), `<think>` temizlenir, tutarlılık yanıtı JSON şemasıyla istenir |
| `llm/client.rs` özet | Metnin tamamı 4.096 bağlama gönderiliyor; uzun eserde sığmaz. Bölümle, özetle, birleştir |
| `hardware.rs`, `llm/fit.rs` | Yeni bellek hesabı; düşük bellekte "LLM yok" sonucu |
| Kurulum sihirbazı, Model Merkezi | Tek model, lisans onayı, "Bilge ile geliştirilmiştir" bildirimi |
| Gelişmiş sekmesi | Kendi GGUF dosyasını seçme yolu burada kalır; mevcut modeller silinmez |

**Bugünkü hata:** `SummaryPanel.svelte`, yanıtta "tutarlı" geçiyorsa sorunu yok sayıyor. "Tutarlı değil" ve "tutarlılık sorunu var" yanıtları da bu yüzden kayboluyor. JSON yanıtı bunu çözer; Bilge'ye geçilmese de düzeltilmeli.

**Hız denemesi:** düzeltmede çıktı büyük ölçüde girdinin kopyasıdır. llama-server'ın `--spec-type ngram-simple` seçeneği tekrar eden parçaları tahmin ederek üretimi hızlandırabilir. Kazancı ölçülmedi.

## Lisans

Model `bilge-community-1.0` ile dağıtılıyor: Apache 2.0 ve ek koşullar. Bu bölüm benim okumamdır, hukuki görüş değildir.

- **Bildirim zorunlu:** uygulamanın belgelerinde ya da "hakkında" sayfasında "Built with Bilge" veya "Bilge ile geliştirilmiştir" ve `https://bilge.gov.tr/license` bağlantısı görünmeli. Katip'te "Hakkında" sayfası yok; eklenmeli.
- **Ad:** "Bilge" ürün markası olarak kullanılamaz. Kendi modelimizin adı Katip ile başlamalı, örneğin `Katip-Bilge-9B-Duzelti`. TÜBİTAK onayı ya da ortaklığı ima edilemez.
- **Kullanım yasakları:** yasa dışı, nefret içeren, iftira niteliğinde veya müstehcen içerik üretmeye yönelik kasıtlı kullanım yasak. Kurmaca yazarları için önemli; indirmeden önce gösterilmeli.
- **Sorumluluk:** §9 TÜBİTAK'a karşı tazmin yükümlülüğü getiriyor. Yayımlamadan önce bir hukukçunun okuması iyi olur.
- **AGPL:** model uygulamaya gömülmez, kullanıcı indirir. Katip'in kodu AGPL-3.0 kalır; model kendi lisansını korur.
- **Süreklilik:** topluluk dosyası silinebilir. Seçilen dosya Katip'in kendi Hugging Face hesabında da tutulmalı; lisans, gerekli bildirimlerle yeniden dağıtıma izin veriyor.

## Aşamalar

### 1. Sınama (karar noktası)

İki aday, bugünkü varsayılan Turkcell 7B ile aynı metinlerde karşılaştırılır:

- GECTurk çalışmasından eldeki 36 hatalı ve 24 doğru cümle
- 1.000 edebî cümleden bir örneklem (gereksiz değişiklik ölçümü)
- 30 paragraf: akış, kısaltma ve resmî üslup; çıktıyı siz kör puanlarsınız
- token/s, ilk yanıt süresi, en yüksek bellek

Geçiş koşulu önerisi:

- 24 doğru cümlenin en az 22'si değişmeden kalmalı
- hatalı cümlelerde Turkcell'den kötü olmamalı
- kör puanlamada Turkcell'i geçmeli
- anlam, ad veya sayı bozan öneri, süzgeçten sonra %2'nin altında olmalı

Koşul sağlanmazsa katalog değişmez ve doğrudan 3. aşama değerlendirilir.

### 2. Katip'e ekleme

Yukarıdaki kod değişiklikleri, testler ve 0.4.0 sürümü.

### 3. Katip'in kendi ince ayarı

- **Veri:** temiz Türkçe metne Katip'in yanlış-doğru listesi ve kurallarıyla hata eklenir; MIT etiketli `Turkish-OSCAR-GEC` incelenir; sizin lisansı açık listeleriniz eklenir. Doğru cümleler de bulunur ki model dokunmamayı öğrensin.
- **Eğitim:** QLoRA. SBC'nin 20.067 konuşmalık eğitimi tek bir Kaggle T4'te yaklaşık 7 saat sürmüş; ölçek olarak erişilebilir.
- **Ölçüm:** 1. aşamadaki metinler eğitimde kullanılmaz.

## Riskler

- **Yenilik:** model bir haftalık, topluluk sürümleri daha da yeni ve bağımsız sınanmamış.
- **Tek modele bağlılık:** Bilge yetersiz kalırsa seçenek yok. Gelişmiş sekmesindeki GGUF seçimi bu yüzden kalmalı.
- **Uydurma:** 9B model anlamı değiştirebilir; süzgeç ve onay bunun içindir.

## Kaynaklar

- [Bilge-9B-base model kartı ve lisansı](https://huggingface.co/BILGEM-AI/Bilge-9B-base)
- [Bilge SSS](https://www.bilge.gov.tr/faq/) · [bilge.gov.tr](https://www.bilge.gov.tr/)
- [llama.cpp Bilge desteği, PR 34408](https://github.com/ggml-org/llama.cpp/pull/34408)
- [SBC-Bilge-9B-Instruct](https://huggingface.co/semihbceylan/SBC-Bilge-9B-Instruct) · [SBC temel GGUF ve M4 ölçümleri](https://huggingface.co/semihbceylan/SBC-Bilge-9B-GGUF)
- [Defne-Bilge-9B](https://huggingface.co/Eurdem/Defne-Bilge-9B)
- [KTS-Bilge-9B-Sohbet](https://huggingface.co/AlperKTS/KTS-Bilge-9B-Sohbet-GGUF) · [Kıvılcım-Bilge-9B](https://huggingface.co/merterbak/Kivilcim-Bilge-9B-Instruct-TR-GGUF)
- [risorc: token bölme farkı ve nicemleme ölçümleri](https://huggingface.co/risorc/risorc-Bilge-9B-GGUF-stock)
- [Turkish-OSCAR-GEC](https://huggingface.co/datasets/asimokby/Turkish-OSCAR-GEC)
