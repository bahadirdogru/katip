---
title: Kurulum ve indirme
description: Katip'i indirin ya da kaynaktan derleyin, gereksinimler ve ilk kullanım.
---

# Kurulum ve indirme

Katip çevrimdışı çalışan bir Tauri 2 uygulamasıdır. Şu an yalnızca Windows'ta derlenip çalıştırılmıştır; macOS ve Linux yolları derlenmiş ancak çalıştırılmamıştır.

{% if site.released %}
## İndirme

[GitHub sürümler sayfasından]({{ site.repo }}/releases/latest) Windows 10/11 (x64) kurulum dosyasını indirin: `Katip_{{ site.version }}_x64-setup.exe` (önerilen) ya da `Katip_{{ site.version }}_x64_tr-TR.msi`. Son sürüm: **v{{ site.version }}**. Kurulum dosyaları imzalı değildir; Windows SmartScreen bir uyarı gösterebilir. Dosyalar temiz bir makinede henüz denenmemiştir.
{% else %}
## İndirme

Henüz yayımlanmış bir sürüm yok. Aşağıdaki gibi kaynaktan derleyebilirsiniz.
{% endif %}

## Gereksinimler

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
