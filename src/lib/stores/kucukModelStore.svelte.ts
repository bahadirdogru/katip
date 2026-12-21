// Kişi/yer tanıma, duygu tonu ve metin tanıma (OCR) modellerinin kurulum durumu (Model
// Merkezi, Metin sekmesi ve içe aktarma ortak kullanır). Noktalama modelinin durumu dilBilgisiStore'dadır.
import { isTauri } from '@tauri-apps/api/core';
import { kucukModelDurumu, type KucukModelTuru } from '$lib/api';

class KucukModelDurumu {
	readonly masaustu = isTauri();
	/** null: henüz sorulmadı */
	kurulu = $state<boolean | null>(null);
	boyut = $state(0);

	constructor(readonly tur: KucukModelTuru) {}

	async yenile(): Promise<void> {
		if (!this.masaustu) return;
		try {
			const d = await kucukModelDurumu(this.tur);
			this.kurulu = d.kurulu;
			this.boyut = d.boyut;
		} catch {
			this.kurulu = false;
		}
	}
}

export const varlikModeli = new KucukModelDurumu('varlik');
export const duyguModeli = new KucukModelDurumu('duygu');
export const ocrModeli = new KucukModelDurumu('ocr');
