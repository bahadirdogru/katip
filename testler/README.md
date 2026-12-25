# Testler: Katip kendini nasıl denetler

Her sürümden önce tek komut çalıştırılır:

```
npm run surum-denetimi
```

Bu komut sırayla şunları yapar ve sonunda bir özet basar:

| Adım | Ne denetlenir |
|------|---------------|
| Sürüm numaraları | `package.json`, `tauri.conf.json`, `Cargo.toml`, alt çubuk ve sürüm notları aynı sürümü gösteriyor mu |
| Tür denetimi | Arayüz kodu (`svelte-check`) |
| Rust biçimi ve uyarıları | `cargo fmt --check`, `cargo clippy -D warnings` |
| Arka uç testleri | Birim testleri ve bu klasördeki örnek metinler |
| Kitaplık testleri | `crates/` altındaki sözlük ve dil bilgisi kitaplıklarının kendi testleri |
| Uygulama derlemesi | Kurulum paketi olmadan gerçek uygulama |
| Arayüz testleri | Derlenen uygulama açılır, gerçek pencere üzerinden denenir |
| Ölçüm ve hedefler (karne) | Testlerin ölçtüğü sayılar alt sınırlarla, kayıtlı karneyle ve son sürümle karşılaştırılır; özellik haritası ve model kayıtları denetlenir |

Testler "bozuldu mu?" sorusunu yanıtlar; karne "ne kadar iyi, geçen sürümden kötü mü?" sorusunu. Ölçüler, sınırlar, kapı kuralları ve yeni özellik, yeni model, yeni sürüm için izlenecek adımlar: [`olcum/README.md`](olcum/README.md). Güncel sayılar: [`olcum/KARNE.md`](olcum/KARNE.md).

Seçenekler: `-- --hizli` (derleme ve arayüz testleri olmadan, birkaç dakika), `-- --derleme-yok` (var olan derlemeyle), `-- --yaz` (anlık görüntüleri yeniden yazar; karneye dokunmaz, ölçülerdeki değişiklik `npm run olcum -- --yaz` ile ayrıca onaylanır), `-- --dondur` (tam denetim geçerse bu sürümün karnesini `olcum/surumler/` altına saklar).

Aynı denetim GitHub'da da çalışır ([`.github/workflows/denetim.yml`](../.github/workflows/denetim.yml)): `main`'e her gönderimde ve çekme isteklerinde; sürüm etiketi itildiğinde sürüm iş akışı aynı denetimi çağırır. Sürüm paketleri bu denetim geçmeden derlenmez.

## Klasörler

```
testler/
  metinler/   Örnek metinler ve elle yazılmış beklentiler
  beklenen/   Anlık görüntüler: çıktının tamamı (kendiliğinden yazılır, git'te tutulur)
  arayuz/     Uygulamayı süren testler (Playwright)
  olcum/      Karne: ölçüler, hedefler, özellik haritası, etiketli ölçüm kümeleri
  model-olcumu/  Katalogdaki sohbet modellerinin ölçümü (elle çalıştırılır; bkz. aşağıda)
src-tauri/tests/ornek_metinler.rs   Örnek metinleri arka uçtan geçiren test
```

## İki katman

**Beklenti (elle yazılır).** Metne bilerek konmuş hatalar yakalanıyor mu, doğru cümlelere dokunuluyor mu?

- [`metinler/noktalama-yanlis.txt`](metinler/noktalama-yanlis.txt): her satır yanlış bir örnek; kurallar en az bir yerini yakalamalı.
- [`metinler/noktalama-dogru.txt`](metinler/noktalama-dogru.txt): her satır doğru bir örnek; hiçbir öneri çıkmamalı.
- `metinler/*.beklenti.json`: editör okuması için `bulunmali`, `bilinenKacak`, `bulunmamali` listeleri.
- [`metinler/cekim.json`](metinler/cekim.json): bir kelimenin metindeki biçimleri ve çekimi koruyarak değiştirme.

**Anlık görüntü (kendiliğinden yazılır).** `beklenen/` altındaki dosyalar çıktının tamamıdır: her noktalama önerisi, editör raporunun bütünü, Word ve InDesign dosyalarının içeriği. Bir sürümde davranış değişirse test hangi satırın değiştiğini gösterir. Değişiklik isteniyorsa:

```
npm run surum-denetimi -- --yaz
git diff testler/beklenen
```

Farkı okuyup onayladıktan sonra dosyalar commit edilir. Böylece her sürümde neyin değiştiği git geçmişinde durur.

## Bilinen kaçaklar

Bugün yakalanamayan örnekler silinmez, işaretlenir:

- Noktalama dosyalarında satır başına `? ` konur (yanlış dosyasında: bilinen kaçak; doğru dosyasında: bilinen yanlış alarm ya da tartışmalı kullanım). `v ` yalnızca isteğe bağlı virgül kuralı açıkken yakalananlar içindir.
- Beklenti dosyalarında `bilinenKacak` listesine yazılır.

İşaretli bir örnek yakalanmaya başlarsa test bunu **İYİLEŞME** diye bildirir ve işaretin kaldırılmasını ister. Liste böylece hep günceldir; testin bastığı karne (ör. "Yanlış örnek: 93/152 yakalandı") kuralların bugünkü gücünü gösterir.

## Yeni örnek eklemek

Katip'in kaçırdığı ya da yanlış uyardığı bir yer gördüğünüzde:

1. Noktalama ise cümleyi `noktalama-yanlis.txt` ya da `noktalama-dogru.txt` dosyasına bir satır olarak ekleyin.
2. Devrik cümle, kip, yarım kalan yer ise `metinler/editoryal.md` içine yazıp `editoryal.beklenti.json` dosyasında `bulunmali` (ya da `bulunmamali`) listesine ekleyin.
3. `npm run test:arka` çalıştırın. Test kırmızıysa ya kural düzeltilir ya da örnek `? ` / `bilinenKacak` ile işaretlenir.
4. `npm run surum-denetimi -- --yaz` ile anlık görüntüyü güncelleyin.

## Arayüz testleri

`arayuz/` altındaki testler derlenmiş uygulamayı açar ve bir kullanıcı gibi kullanır: klavyeyle yazar, menülere tıklar, Ctrl+F ile arar, dosya kaydedip açar. Gerçek Rust komutları çalışır. Yalnızca işletim sisteminin dosya seçme penceresi yerine testin verdiği yol döner.

- Dosya seçme ve onay pencereleri ile Rust çağrıları tek bir yerden geçer ([`src/lib/api/kopru.ts`](../src/lib/api/kopru.ts)); test oraya bir kanca (`window.__katipTest`) kurar. Yeni kodda `invoke` ve pencere işlevleri bu dosyadan alınmalıdır, yoksa test sırasında gerçek pencere açılır ve test bekler.
- `npm run test:derle` derlemeyi `katip-e2e.exe` adıyla kopyalar; testler onu açar. (`cargo test`, `katip.exe` dosyasını arayüzü gömülü olmayan bir derlemeyle değiştirdiği için.)
- Pencereye bağlanmak için uygulama `KATIP_E2E_KAPI` değişkeniyle açılır; yalnızca o zaman WebView2'nin hata ayıklama kapısı açılır.
- Uygulama boş bir veri diziniyle açılır (`KATIP_VERI_DIZINI`). Kendi ayarlarınıza ve indirdiğiniz modellere dokunulmaz.
- Her testin sonunda sayfada yakalanmamış hata olup olmadığına bakılır.
- Dışa aktarmada arayüzün ürettiği bloklar `beklenen/bicimli.bloklar.json` ile karşılaştırılır; arka uç testi Word ve InDesign dosyalarını aynı dosyadan üretir. İki taraf böylece aynı sözleşmeye bağlıdır.

```
npm run test:derle      uygulamayı derler (birkaç dakika)
npm run test:arayuz     testleri çalıştırır
```

Başarısız testin ekran görüntüsü ve raporu `src-tauri/target/e2e/` altına yazılır.

Modele bağlı özellikler (dil bilgisi modeli, kişi/yer modeli) varsayılan çalıştırmada atlanır. Modellerin kurulu olduğu bir dizinle denemek için:

```
$env:KATIP_E2E_VERI = "C:\modellerin\oldugu\dizin"; npm run test:arayuz
```

Kendi veri dizininizi değil, bir kopyasını verin.

## Kapsam dışı

- Arayüz testleri yalnızca Windows'ta çalışır (WebView2). Linux ve macOS'te arayüz aynı koddur ama orada pencere sürülemez; o platformlarda arka uç testleri çalışır.
- Dosyaların InDesign ve Microsoft Word'de nasıl göründüğü denetlenmez; yalnızca içerikleri karşılaştırılır.
- Yapay zekâ (sohbet modeli) yanıtları ve model indirme her denetimde çalıştırılmaz. Modeller ayrıca ölçülür ve denetim, katalogdaki her modelin geçerli bir ölçüm kaydı olduğuna bakar ([`olcum/README.md`](olcum/README.md)).

## Model ölçümü

Yapay zekâ düzeltme kataloğundaki modeller sürüm denetiminin dışında, ayrıca ölçülür: her model Katip'in gerçek düzeltme isteğiyle 12 örnek paragraftan geçirilir ve yanıtlar okunur. Hangi modelin neden katalogda olduğu, hangilerinden neden vazgeçildiği ve ham yanıtlar [`model-olcumu/README.md`](model-olcumu/README.md) dosyasındadır. 30 GB indirme gerektirdiği için elle çalıştırılır. Kataloğa model eklemeden önce yapılması zorunludur: sürüm denetimi, katalogdaki her modelin ölçülmüş olduğunu ve eşikleri tuttuğunu denetler ([`olcum/README.md`](olcum/README.md)).
