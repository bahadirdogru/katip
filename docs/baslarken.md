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
- **macOS:** paketler Apple geliştirici sertifikasıyla imzalanmamıştır; Gatekeeper ilk açılışı engelleyebilir.
- **Linux:** `webkit2gtk-4.1` gerekir.

{% else %}
## İndirme

Henüz yayımlanmış bir sürüm yok. Aşağıdaki gibi kaynaktan derleyebilirsiniz.
{% endif %}

## Sistem gereksinimleri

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
```

## İlk kullanım

Dil paneli ve yazım denetimi kurulum gerektirmez. Yapay zekâ düzeltme için kurulum sihirbazı `llama-server` ve bir GGUF modeli indirir (model yaklaşık 1 ile 4,5 GB). Bu adım atlanabilir, sonradan Ayarlar'dan yapılabilir. Bu indirmeler dışında Katip internete istek göndermez.

Ayarlar, modeller ve `llama-server` kullanıcı yapılandırma dizininde tutulur:

| Platform | Dizin |
|----------|-------|
| Windows | `%AppData%\Katip\` |
| macOS | `~/Library/Application Support/Katip/` |
| Linux | `~/.config/Katip/` |

Sonraki adım: [Kullanım](kullanim.md).
