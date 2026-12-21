// Metin tanıma (OCR) işinin durumu: gerekirse modelin indirilmesi, sayfa ilerlemesi ve
// durdurma. Aynı anda tek iş yürür; pencere OcrIlerleme.svelte'dedir.
import { kucukModelIndir, ocrIceAktar, ocrIptal, onOcrIlerleme, type IceAktarilan } from '$lib/api';
import { indirVeBekle } from '$lib/components/settings/downloadTracker.svelte';
import { ocrModeli } from './kucukModelStore.svelte';
import { errorText } from './toastStore.svelte';

/** Arka uçla ortak hata metni (`ocr_ice_aktar`). */
const IPTAL_EDILDI = 'İptal edildi.';

export function iptalMi(hata: unknown): boolean {
	return errorText(hata) === IPTAL_EDILDI;
}

class OcrStore {
	/** null: iş yok */
	asama = $state<'indirme' | 'tanima' | null>(null);
	/** Model indirme yüzdesi */
	yuzde = $state(0);
	/** Tanınması biten sayfa */
	sayfa = $state(0);
	/** Tanınacak sayfa (0: henüz bilinmiyor) */
	toplam = $state(0);
	durduruluyor = $state(false);
	#indirmedenVazgec: (() => void) | null = null;

	/**
	 * Görüntü dosyasını ya da PDF'i metin tanıma ile okur; model kurulu değilse önce indirir.
	 * Durdurulursa `iptalMi` ile ayırt edilen hatayı verir.
	 */
	async oku(yol: string): Promise<IceAktarilan> {
		if (this.asama) throw new Error('Başka bir metin tanıma işi sürüyor.');
		this.durduruluyor = false;
		this.yuzde = 0;
		this.sayfa = 0;
		this.toplam = 0;
		this.asama = 'indirme';
		let dinlemeyiBirak: (() => void) | undefined;
		try {
			if (!ocrModeli.kurulu) await this.#modeliIndir();
			this.asama = 'tanima';
			dinlemeyiBirak = await onOcrIlerleme((e) => {
				this.toplam = e.toplam;
				// Sayfalar paralel tanınır; olaylar sırasız gelebilir.
				this.sayfa = Math.max(this.sayfa, e.sayfa);
				// İş başlamadan verilen iptal arka uçta sıfırlanır: ilk olayda yinele.
				if (this.durduruluyor) void ocrIptal().catch(() => {});
			});
			if (this.durduruluyor) throw new Error(IPTAL_EDILDI);
			return await ocrIceAktar(yol);
		} finally {
			dinlemeyiBirak?.();
			this.asama = null;
		}
	}

	/** Süren işi durdurur (model indirmesi arka planda tamamlanır). */
	durdur(): void {
		if (!this.asama || this.durduruluyor) return;
		this.durduruluyor = true;
		if (this.#indirmedenVazgec) this.#indirmedenVazgec();
		else void ocrIptal().catch(() => {});
	}

	async #modeliIndir(): Promise<void> {
		try {
			await new Promise<void>((resolve, reject) => {
				this.#indirmedenVazgec = () => reject(new Error(IPTAL_EDILDI));
				indirVeBekle(
					'ocr',
					() => kucukModelIndir('ocr'),
					(yuzde) => (this.yuzde = yuzde)
				)
					.then(() => ocrModeli.yenile())
					.then(resolve, (e) =>
						reject(new Error('Metin tanıma modeli indirilemedi: ' + errorText(e)))
					);
			});
		} finally {
			this.#indirmedenVazgec = null;
		}
	}
}

export const ocrStore = new OcrStore();
