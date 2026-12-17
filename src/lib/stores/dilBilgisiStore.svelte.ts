// LLM'siz dil bilgisi denetiminin durumu: model kurulu mu, denetim sürüyor mu.
import { isTauri } from '@tauri-apps/api/core';
import type { Editor } from '@tiptap/core';
import { dilbilgisiDenetle, dilbilgisiDurumu } from '$lib/api';
import { addGrammarReview, rejectReview } from '$lib/editor/aiReviewService';
import { belgeAraligi, konumluMetin } from '$lib/editor/konum';
import { isOpen, reviewStore } from './reviewStore.svelte';
import { readStored, writeStored } from './storage';
import { errorText, toastStore } from './toastStore.svelte';

const AYRI_DE_ANAHTARI = 'katip-dilbilgisi-ayriDe';
/** Tek istekte denetlenecek en çok karakter; ilerleme ve iptal bu aralıkla işler. */
const PARTI = 1500;

class DilBilgisiStore {
	readonly masaustu = isTauri();
	/** null: henüz sorulmadı */
	kurulu = $state<boolean | null>(null);
	boyut = $state(0);
	denetleniyor = $state(false);
	/** 0–100 */
	ilerleme = $state(0);
	ayriDe = $state(readStored(AYRI_DE_ANAHTARI) === '1');
	#iptal = false;

	async yenile(): Promise<void> {
		if (!this.masaustu) return;
		try {
			const d = await dilbilgisiDurumu();
			this.kurulu = d.kurulu;
			this.boyut = d.boyut;
		} catch {
			this.kurulu = false;
		}
	}

	setAyriDe(v: boolean) {
		this.ayriDe = v;
		writeStored(AYRI_DE_ANAHTARI, v ? '1' : '0');
	}

	iptal() {
		this.#iptal = true;
	}

	/** Belgenin tamamını paragraf paragraf denetler; bulguları öneri kartı olarak ekler. */
	async denetle(editor: Editor): Promise<void> {
		if (this.denetleniyor) return;
		const belge = editor.state.doc;
		const konumlu = konumluMetin(belge);
		const paragraflar = konumlu.parcalar.filter((p) => p.uzunluk > 1);
		if (paragraflar.length === 0) {
			toastStore.info('Denetlenecek metin yok.');
			return;
		}

		this.denetleniyor = true;
		this.ilerleme = 0;
		this.#iptal = false;
		// Önceki denetimden karara bağlanmamış öneriler yenileriyle değişir.
		for (const r of reviewStore.reviews.filter((r) => r.kind === 'grammar' && isOpen(r))) {
			rejectReview(editor, r.id);
			reviewStore.removeReview(r.id);
		}

		let bulunan = 0;
		let i = 0;
		try {
			while (i < paragraflar.length && !this.#iptal) {
				const parti = [paragraflar[i++]];
				let boy = parti[0].uzunluk;
				while (i < paragraflar.length && boy + paragraflar[i].uzunluk <= PARTI) {
					boy += paragraflar[i].uzunluk;
					parti.push(paragraflar[i++]);
				}
				const metinler = parti.map((p) => konumlu.metin.slice(p.ofset, p.ofset + p.uzunluk));
				const sonuclar = await dilbilgisiDenetle(metinler, this.ayriDe);
				if (editor.isDestroyed) return;
				// Konumlar denetim başındaki belgeye göredir; metin değiştiyse kaymış olur.
				if (!editor.state.doc.eq(belge)) {
					toastStore.warning('Metin değiştiği için denetim durdu; yeniden başlatın.');
					return;
				}
				sonuclar.forEach((bulgular, k) => {
					for (const b of bulgular) {
						const aralik = belgeAraligi(
							konumlu,
							parti[k].ofset + b.bas,
							parti[k].ofset + b.son
						);
						if (aralik && addGrammarReview(editor, aralik, b)) bulunan++;
					}
				});
				this.ilerleme = Math.round((i / paragraflar.length) * 100);
			}
			if (this.#iptal) toastStore.info(`Denetim durduruldu; ${bulunan} öneri bulundu.`);
			else if (bulunan > 0) toastStore.success(`Dil bilgisi denetimi bitti: ${bulunan} öneri.`);
			else toastStore.success('Dil bilgisi denetimi bitti; öneri yok.');
		} catch (e) {
			toastStore.error('Dil bilgisi denetimi: ' + errorText(e));
			void this.yenile();
		} finally {
			this.denetleniyor = false;
		}
	}
}

export const dilBilgisiStore = new DilBilgisiStore();
