// Uygulamayla gelen örnek metin: Ömer Seyfettin, "Pembe İncili Kaftan" (kamu malı).
// Kaynak ve yapılan değişiklikler: ornekler/README.md
import ham from '../../../ornekler/pembe-incili-kaftan.md?raw';
import { readStored, writeStored } from '$lib/stores/storage';

export const ORNEK_ADI = 'Pembe İncili Kaftan';

function kacir(s: string): string {
	return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
}

/** Örnek metnin editöre yüklenecek HTML'i (başlık, künye, paragraflar, bölüm ayırıcıları). */
export function ornekHtml(): string {
	return ham
		.split(/\n\s*\n/)
		.map((p) => p.trim())
		.filter(Boolean)
		.map((p) => {
			if (p.startsWith('# ')) return `<h1>${kacir(p.slice(2))}</h1>`;
			if (p === '* * *') return '<p style="text-align: center">* * *</p>';
			if (/^\*[^*].*\*$/.test(p)) return `<p><em>${kacir(p.slice(1, -1))}</em></p>`;
			return `<p>${kacir(p)}</p>`;
		})
		.join('');
}

const GOSTERILDI_ANAHTARI = 'katip-ornek-gosterildi';

/** Uygulama ilk kez açılıyorsa true döner ve bunu kaydeder; sonraki açılışlar boş sayfayla başlar. */
export function ilkAcilisMi(): boolean {
	if (readStored(GOSTERILDI_ANAHTARI)) return false;
	writeStored(GOSTERILDI_ANAHTARI, '1');
	return true;
}
