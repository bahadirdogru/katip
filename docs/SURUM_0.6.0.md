# Katip 0.6.0

Editör okuması, noktalama kuralları, bul ve değiştir, dipnot, yabancı söz işareti ve InDesign'a aktarma.

## Yenilikler

- **Editör okuması** (LLM'siz): Dil panelinin yeni **Editör** sekmesi, bir editörün metne baktığı beş aşamayı toplar
  1. Noktalama ve dil bilgisi denetimleri
  2. Editoryal değerlendirme: devrik cümleler ve oranı, kip tutarsızlığı, yarım kalan yerler (kapanmamış tırnak, bitmemiş paragraf, unutulmuş not)
  3. Hikâye tutarlılığı: kişilerin göz rengi, saç rengi, yaş ve boy bilgisindeki çelişkiler; zaman ifadeleri
  4. Seviye uygunluğu: seçtiğiniz hedef okura (ilk okuma, çocuk, genç, yetişkin) yabancı kalabilecek kelimeler ve uzun cümleler
  5. Üslup birliği: ötekilerden belirgin biçimde ayrılan bölümler
- **Noktalama kuralları** (modelsiz): yanlış yerdeki noktalı virgül, iki nokta yan yana (`..`), bozuk üç nokta, işaret çevresindeki boşluklar, üst üste binen işaretler. **Noktalamayı denetle** artık model kurulu olmasa da çalışır
- **Bul ve değiştir** (`Ctrl+F`, `Ctrl+H`): düz metin, düzenli ifade ya da bir kelimenin bütün çekimleriyle arama (*ev* → *evler, evimizin, evde*). Çekimli değiştirmede yeni kelime her eşleşmenin ekleriyle çekimlenir. Türkçeye uygun büyük/küçük harf, tam kelime, yalnızca seçimde; hepsini tek adımda değiştirme ve tek adımda geri alma
- **Dipnot** (`Ctrl+Alt+F`): metne numara konur, dipnotun metni sayfanın altında yazılır
- **Yabancı dildeki söz:** seçtiğiniz sözü diliyle işaretleyin; italik görünür, yazım denetimi ona bakmaz
- **InDesign'a aktarma:** **Dosya › Dışa aktar** artık .icml de yazar. Metin InDesign'da **Yerleştir** ile alınır; paragraflar ve biçimler adlı stillerle (Gövde, Başlık 1…6, Alıntı, Dipnot, Kalın, İtalik, Yabancı), dipnotlar gerçek dipnot olarak gelir
- **Word'e aktarma:** dipnotlar, alıntılar, üst ve alt simge, sağa hizalı ve iki yana yaslı paragraflar da aktarılır
- **Yazım önerileri:** BERTurk modeli kuruluysa öneriler cümleye göre sıralanır (260 yazım hatasıyla ölçüldü: doğru kelime 243 örneğin 161'inde değil 184'ünde ilk sırada)
- Öneri onaylanınca yalnızca değişen bölüm yeniden yazılır; çevresindeki biçim, yorum işareti ve dipnot korunur. Denetim sürerken metin düzenlenebilir; reddedilen öneri aynı oturumda yeniden çıkmaz

**Dosya biçimi:** `.kitap` paketinde metin artık `content.html` adıyla durur (içerik zaten HTML'di). Eski dosyalar açılır. Aynı metin eski adla da yazılır; böylece 0.6.0 dosyasını eski sürümler de açar, yalnız dipnot ve yabancı söz işaretlerini tanımazlar.

**0.4.0 ya da 0.5.0 kullanıyorsanız** Katip bu sürümü açılışta önerir. **0.3.0 ve öncesinde** güncelleyici yoktur; bu sürümü elle kurun.

## Kurulum

| Platform | x64 (amd64) | arm64 |
|----------|-------------|-------|
| Windows 10/11 | `Katip_0.6.0_x64-setup.exe` | `Katip_0.6.0_arm64-setup.exe` |
| Linux | `Katip_0.6.0_amd64.deb`, `Katip-0.6.0-1.x86_64.rpm`, `Katip_0.6.0_amd64.AppImage` | `Katip_0.6.0_arm64.deb`, `Katip-0.6.0-1.aarch64.rpm`, `Katip_0.6.0_aarch64.AppImage` |
| macOS 13.3+ | `Katip_0.6.0_x64.dmg` (Intel) | `Katip_0.6.0_aarch64.dmg` (Apple Silicon) |

- **Windows:** kurulum dosyaları imzalı değildir; SmartScreen uyarı gösterebilir.
- **macOS:** en az macOS 13.3 (Ventura) gerekir. Paketler Apple geliştirici sertifikasıyla imzalanmamıştır; ilk açılışta Gatekeeper engellerse uygulamaya sağ tıklayıp **Aç**'ı seçin.
- **Linux:** `webkit2gtk-4.1` gerekir (deb/rpm paketleri bağımlılık olarak ister).

## Bilinen sınırlamalar

- Editör okuması kurallarla çalışır. Olayların mantık sırasını ve anlam gerektiren tutarsızlıkları göremez; bazı devrik cümleleri kaçırır; kişi özelliklerinden yalnızca göz ve saç rengi, yaş ve boyu izler. Yabancı kelime listesindeki karşılık önerilerinin bir bölümü zayıftır.
- Ölçümler az sayıda metinle yapıldı: içine bilerek hata konmuş iki deneme metni, sekiz Ömer Seyfettin hikâyesi ve Pembe İncili Kaftan. Çağdaş metinlerde ve çocuk kitaplarında oranlar farklı olabilir.
- .icml dosyasının yapısı sınandı, ancak InDesign'da açılarak denenmedi. Dipnotlu .docx dosyaları LibreOffice'te denendi, Microsoft Word'de denenmedi.
- Tablo ve resimler dışa aktarılmaz. Bul ve değiştir paragraf sınırını aşan metni bulmaz.
- Yeni özellikler yalnızca Windows x64'te denendi. Öteki paketler derlenmiş, ancak çalıştırılmamıştır.
- AI düzeltme akışı gerçek bir modelle uçtan uca denenmedi.
- Sözlük verisinin bir bölümünün lisans incelemesi sürmektedir ([kaynaklar.md](https://github.com/bahadirdogru/katip/blob/main/docs/kaynaklar.md), 10. bölüm).

## Lisans

Kod AGPL-3.0. Gömülü veriler kendi kaynak lisanslarını korur; kök sıklığı tablosu FrequencyWords (CC BY-SA 4.0) ve DerlemTR verisinden türetilmiştir. Modeller uygulamayla dağıtılmaz, siz indirirsiniz.
