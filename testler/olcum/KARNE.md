# Katip karnesi (0.7.1)

Bu dosyayı `npm run olcum -- --yaz` yazar; elle düzenlenmez. Ölçülerin anlamı, sınırların nasıl konduğu ve kapı kuralları: [README.md](README.md).

## Noktalama kuralları

| Ölçü | Değer | Sınır | Hedef |
|---|---|---|---|
| Yakalanan yanlış örnek | %61,2 (93/152) | ≥ %60 | %75 |
| Uyarılmayan doğru örnek | %92,3 (229/248) | ≥ %92 | %97 |
| Örnek kitapta öneri (edebî metinde fazladan uyarı) | 5 | ≤ 5 | 2 |

## Editör okuması

| Ölçü | Değer | Sınır | Hedef |
|---|---|---|---|
| Devrik cümle, kip, yarım kalan yer: bulunan | %95 (19/20) | ≥ %95 | %100 |
| Devrik cümle, kip, yarım kalan yer: yanlış uyarı | 0 | ≤ 0 | 0 |
| Hikâye tutarlılığı: bulunan zaman ifadesi | %100 (3/3) | ≥ %100 | %100 |
| Hikâye tutarlılığı: doğru çıkan kişi özelliği | %100 (6/6) | ≥ %100 | %100 |
| Seviye uygunluğu: bulunan kelime ve uzun cümle | %100 (5/5) | ≥ %100 | %100 |
| Seviye uygunluğu: yanlış uyarı | 0 | ≤ 0 | 0 |

## Çekim (bul ve değiştir)

| Ölçü | Değer | Sınır | Hedef |
|---|---|---|---|
| Metinde bulunan çekimli biçim | %100 (17/17) | ≥ %100 | %100 |
| Çekimi koruyarak değiştirme | %100 (17/17) | ≥ %100 | %100 |
| Yanlışlıkla biçim sayılan kelime | 1 | ≤ 1 | 0 |

## Yazım denetimi

| Ölçü | Değer | Sınır | Hedef |
|---|---|---|---|
| İşaretlenen yanlış kelime (sözlük) | %95,6 (153/160) | ≥ %95 | %99 |
| Kabul edilen doğru kelime (sözlük) | %98,2 (216/220) | ≥ %98 | %100 |
| Doğrusu ilk beş öneride | %88,4 (114/129) | ≥ %88 | %95 |
| Gerçek pencerede işaretlenen yanlış kelime | %95,5 (21/22) | ≥ %95 | %98 |
| Gerçek pencerede yanlış uyarısız cümle | %95 (38/40) | ≥ %95 | %98 |
| Gerçek pencerede işaretlenmeyen özel ad | %100 (22/22) | ≥ %100 | %100 |
| Gerçek pencerede işaretlenmeyen kısaltma | %50 (4/8) | ≥ %50 | %100 |

## İndirilen modeller

| Ölçü | Değer | Sınır | Hedef |
|---|---|---|---|
| Dil bilgisi: düzeltilen hatalı cümle | %59,5 (44/74) | ≥ %59 | %75 |
| Dil bilgisi: yanlış düzeltilen cümle | %0 (0/74) | ≤ %0 | %0 |
| Dil bilgisi: doğru cümlede yanlış uyarı | %0 (0/60) | ≤ %0 | %0 |
| Dil bilgisi: ayrı yazılmış bulunma eki (seçenek açıkken) | %100 (6/6) | ≥ %100 | %100 |
| Dil bilgisi: seçenek açıkken doğru cümlede yanlış uyarı | %0 (0/60) | ≤ %0 | %0 |
| Noktalama önerisi: geri bulunan virgül | %31,5 (29/92) | ≥ %31 | %50 |
| Noktalama önerisi: yerinde virgül önerisi | %100 (29/29) | ≥ %100 | %100 |
| Noktalama önerisi: doğru metinde öneri | 0 | ≤ 0 | 0 |
| Kişiler ve yerler: bulunan kişi (adın bir parçası da sayılır) | %95,5 (42/44) | ≥ %95 | %100 |
| Kişiler ve yerler: unvanıyla tam bulunan kişi | %65,9 (29/44) | ≥ %65 | %90 |
| Kişiler ve yerler: kişi sanılan söz | 2 | ≤ 2 | 0 |
| Kişiler ve yerler: bulunan yer | %96,4 (54/56) | ≥ %96 | %100 |
| Kişiler ve yerler: yer sanılan söz | 0 | ≤ 0 | 0 |
| Kişiler ve yerler: kurum sanılan söz | 0 | ≤ 0 | 0 |
| Duygu akışı: yönü doğru (olumlu/olumsuz) | %100 (60/60) | ≥ %100 | %100 |
| Duygu akışı: nötr kalan düz cümle | %76,7 (23/30) | ≥ %76 | %90 |
| Cümleye göre sıralama: uygun aday ilk sırada | %88 (44/50) | ≥ %88 | %95 |
| Anlamsal arama: doğru paragraf ilk sırada | %97,5 (39/40) | ≥ %97 | %100 |
| Anlamsal arama: doğru paragraf ilk üçte | %100 (40/40) | ≥ %100 | %100 |

## Sohbet modelleri

| Ölçü | Değer | Sınır | Hedef |
|---|---|---|---|
| Ölçülmüş ve eşikleri tutan katalog modeli | %100 (2/2) | ≥ %100 | %100 |

## Testler ve kapsam

| Ölçü | Değer | Sınır | Hedef |
|---|---|---|---|
| Arka uç testi (Rust) | 334 | ≥ 334 |  |
| Arayüz testi (gerçek pencere) | 39 | ≥ 39 |  |
| Noktalama örnek cümlesi | 400 | ≥ 400 |  |
| Geçen arayüz testi | 38 | ≥ 38 |  |
| Başarısız arayüz testi | 0 | ≤ 0 | 0 |
| Atlanan arayüz testi (model ister) | 2 | ≤ 2 | 0 |
| Testi olan özellik | %78,9 (41/52) | ≥ %78 | %100 |
| Gerçek pencerede sınanan özellik | %32,7 (17/52) | ≥ %32 | %60 |
| Hiç testi olmayan özellik | 8 | ≤ 8 | 0 |
| Testli bir özelliğe bağlı komut | %86,7 (78/90) | ≥ %86 | %100 |

## Hız ve boyut

| Ölçü | Değer | Sınır | Hedef |
|---|---|---|---|
| Örnek kitapta editör okuması | bilgisayara göre değişir | ≤ 15.000 ms | 2.000 ms |
| Örnek kitapta noktalama kuralları | bilgisayara göre değişir | ≤ 5.000 ms | 500 ms |
| Açılış (süreç başından yazı alanına) | bilgisayara göre değişir | ≤ 60.000 ms | 5.000 ms |
| Uygulama dosyası | bilgisayara göre değişir | ≤ 50 MB |  |
