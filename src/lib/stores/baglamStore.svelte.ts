// Eş anlamlıları cümleye göre sıralama (BERTurk): model kurulu mu, sıralama sonuçları.
import { isTauri } from '@tauri-apps/api/core';
import { baglamDurumu, baglamSirala, type SiraliAday } from '$lib/api';

/** Aynı bağlam için yeniden sorulmasın diye son sonuçlar saklanır. */
const ONBELLEK = 50;

class BaglamStore {
	readonly masaustu = isTauri();
	/** null: henüz sorulmadı */
	kurulu = $state<boolean | null>(null);
	boyut = $state(0);
	#onbellek = new Map<string, SiraliAday[]>();

	async yenile(): Promise<void> {
		if (!this.masaustu) return;
		try {
			const d = await baglamDurumu();
			this.kurulu = d.kurulu;
			this.boyut = d.boyut;
		} catch {
			this.kurulu = false;
		}
		this.#onbellek.clear();
	}

	/**
	 * Adayları cümleye göre sıralar. Model kurulu değilse ya da sıralama
	 * yapılamazsa null döner (çağıran sözlük sırasını korur).
	 */
	async sirala(
		once: string,
		sonra: string,
		kelime: string,
		kok: string | null,
		adaylar: string[]
	): Promise<SiraliAday[] | null> {
		if (!this.kurulu || adaylar.length < 2) return null;
		const anahtar = JSON.stringify([once, sonra, kelime, kok, adaylar]);
		const kayitli = this.#onbellek.get(anahtar);
		if (kayitli) return kayitli;
		try {
			const sonuc = await baglamSirala(once, sonra, kelime, kok, adaylar);
			this.#onbellek.set(anahtar, sonuc);
			if (this.#onbellek.size > ONBELLEK) {
				this.#onbellek.delete(this.#onbellek.keys().next().value!);
			}
			return sonuc;
		} catch {
			// Model silinmiş ya da bozulmuş olabilir; bir dahakine yeniden sorulur.
			void this.yenile();
			return null;
		}
	}
}

export const baglamStore = new BaglamStore();
