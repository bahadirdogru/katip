---
title: Kurulum ve indirme
description: Katip'i indirin ya da kaynaktan derleyin, gereksinimler ve ilk kullanım.
---

# Kurulum ve indirme

Katip çevrimdışı çalışan bir Tauri 2 uygulamasıdır. Şu an yalnızca Windows x64'te çalıştırılıp denenmiştir; diğer paketler derlenmiş, henüz doğrulanmamıştır.

{% if site.released %}
## İndirme

Son sürüm: **v{{ site.version }}**. Sisteminize uygun dosyayı [GitHub sürümler sayfasından]({{ site.repo }}/releases/latest) indirin:

| Platform | x64 | arm64 |
|----------|-----|-------|
| Windows 10/11 | `Katip_{{ site.version }}_x64-setup.exe` | `Katip_{{ site.version }}_arm64-setup.exe` |
| macOS 13.3+ | `Katip_{{ site.version }}_x64.dmg` (Intel) | `Katip_{{ site.version }}_aarch64.dmg` (Apple Silicon) |
| Linux | `Katip_{{ site.version }}_amd64.deb`, `Katip-{{ site.version }}-1.x86_64.rpm`, `Katip_{{ site.version }}_amd64.AppImage` | `Katip_{{ site.version }}_arm64.deb`, `Katip-{{ site.version }}-1.aarch64.rpm`, `Katip_{{ site.version }}_aarch64.AppImage` |

- **Windows:** kurulum dosyaları imzalı değildir; SmartScreen bir uyarı gösterebilir.
- **macOS:** paketler Apple geliştirici sertifikasıyla imzalanmamıştır; Gatekeeper ilk açılışı engellerse uygulamaya sağ tıklayıp **Aç** deyin.
- **Linux:** `webkit2gtk-4.1` gerekir; deb ve rpm paketleri bunu bağımlılık olarak ister.

**Güncellemeler:** Katip açılırken GitHub'daki son sürüme bakar. Yeni sürüm varsa bir bildirimle sorar; **Güncelle** derseniz paketi indirir, imzasını doğrular, kurar ve yeniden açılır. Sizin onayınız olmadan bir şey kurulmaz. Denetim **Ayarlar › Gelişmiş › Güncellemeler**'den kapatılabilir; aynı yerden elle de denetlenebilir. Güncelleme Windows, macOS ve Linux paketlerinin hepsi için yayımlanır; deb ve rpm kurulumunda sistem yönetici parolası ister. 0.3.0 ve öncesinde güncelleyici yoktur: güncelleyicili ilk sürümü bir kez elle kurmanız gerekir.

Sürümler arasındaki farklar [Sürüm notları](surumler.md) sayfasındadır.

{% else %}
## İndirme

Henüz yayımlanmış bir sürüm yok. Aşağıdaki gibi kaynaktan derleyebilirsiniz.
{% endif %}

## Sistem gereksinimleri

Sözlük, yazım denetimi ve metin çözümlemesi ek gereksinim istemez. İsteğe bağlı özellikler disk ve bellek kullanır:

| Özellik | İndirme | Çalışırken bellek |
|---------|---------|-------------------|
| Dil bilgisi denetimi | 420 MB | Yaklaşık 450 MB ek; iki dakika kullanılmayınca bırakılır |
| Cümleye göre eş anlamlı | 424 MB | Yaklaşık 450 MB ek; beş dakika kullanılmayınca bırakılır |
| Anlamsal arama | 793 MB, ayrıca `llama-server` | Yaklaşık 1 GB ek; on dakika kullanılmayınca bırakılır |
| Yapay zekâ düzeltme | Yaklaşık 1 ile 4,5 GB model, ayrıca `llama-server` | Modele göre değişir; katalogdaki modeller için en az 2 ile 8 GB RAM belirtilir |

**macOS:** en az **macOS 13.3 (Ventura)**; Intel ve Apple Silicon. Daha eski sürümler (macOS 10.15 Catalina, 11 Big Sur, 12 Monterey) desteklenmez: arayüz, sistemle gelen WebKit'in Safari 16.4 düzeyinde olmasını gerektirir.

Mac'inizin sürümünü Apple menüsü › **Bu Mac Hakkında** bölümünde görebilirsiniz.

## Geliştirme gereksinimleri

- [Rust](https://rustup.rs/) (stable)
- [Node.js 20+](https://nodejs.org/)
- Platform bağımlılıkları: [Tauri önkoşulları](https://tauri.app/start/prerequisites/). Windows için MSVC derleme araçları ve WebView2, Linux için `webkit2gtk-4.1`, macOS için Xcode komut satırı araçları.

## Kaynaktan derleme

```bash
git clone https://github.com/bahadirdogru/katip.git
cd katip
npm install
npm run tauri dev
```

Üretim derlemesi:

```bash
npm run tauri build
```

Denetimler:

```bash
npm run check                 # Svelte + TypeScript
cd src-tauri && cargo test    # Rust backend testleri
cd crates/katip-dilbilgisi && cargo test --release    # dil bilgisi denetimi
```

## İlk kullanım

Dil paneli ve yazım denetimi kurulum gerektirmez. Yapay zekâ düzeltme için kurulum sihirbazı `llama-server` ve bir GGUF modeli indirir (model yaklaşık 1 ile 4,5 GB). Bu adım atlanabilir, sonradan Ayarlar'dan yapılabilir.

Dil bilgisi denetimi için **Ayarlar › Model Merkezi**'nden ayrı bir model indirilir (420 MB). Bu modelin `llama-server` ile ilgisi yoktur; yapay zekâ kurulumu yapmadan da kullanılır. Ayrıntı: [Dil bilgisi denetimi](kullanim.md#dil-bilgisi-denetimi). Eş anlamlıları cümleye göre sıralayan BERTurk modeli de aynı yerden indirilir (424 MB). Anlamsal arama modeli Bilge-embedding-1B de oradadır (793 MB); o `llama-server` ile çalışır. Ayrıntı: [Anlamsal arama](kullanim.md#anlamsal-arama).

Katip ilk açılışta Ömer Seyfettin'in *Pembe İncili Kaftan* hikâyesinden bir bölümle gelir *(sonraki sürümden itibaren)*; sonraki açılışlar boş sayfayla başlar. Aynı metni **Dosya › Örnek metin** ile istediğiniz zaman açabilirsiniz.

## İnternet ve gizlilik

Yazdığınız metin cihazdan çıkmaz. Katip internete yalnızca şu durumlarda bağlanır:

- açılışta güncelleme denetlerken GitHub'a (Ayarlar › Gelişmiş'ten kapatılabilir). Bu istekte yalnızca uygulamanın sürüm listesi indirilir; metin, ayar ya da kimlik bilgisi gönderilmez
- siz istediğinizde: `llama-server` indirirken GitHub'a
- siz istediğinizde: yapay zekâ, dil bilgisi, bağlam ya da anlamsal arama modeli indirirken ve Ayarlar'da model ararken Hugging Face'e, güncellemeyi onayladığınızda GitHub'a

Dil panelindeki TDK bağlantısı, `sozluk.gov.tr` sayfasını kendi tarayıcınızda açar.

## Verilerin yeri

Ayarlar, modeller ve `llama-server` kullanıcı yapılandırma dizininde tutulur:

| Platform | Dizin |
|----------|-------|
| Windows | `%AppData%\Katip\` |
| macOS | `~/Library/Application Support/Katip/` |
| Linux | `~/.config/Katip/` |

Sonraki adım: [Kullanım](kullanim.md).
