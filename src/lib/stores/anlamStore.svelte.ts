// Anlamsal arama (Bilge-embedding-1B, llama-server ile): model kurulu mu.
import { isTauri } from '@tauri-apps/api/core';
import { anlamDurumu } from '$lib/api';

class AnlamStore {
	readonly masaustu = isTauri();
	/** null: henüz sorulmadı */
	kurulu = $state<boolean | null>(null);
	boyut = $state(0);
	/** Dizinleme ya da arama sürüyor (model silinmesin) */
	mesgul = $state(false);

	async yenile(): Promise<void> {
		if (!this.masaustu) return;
		try {
			const d = await anlamDurumu();
			this.kurulu = d.kurulu;
			this.boyut = d.boyut;
		} catch {
			this.kurulu = false;
		}
	}
}

export const anlamStore = new AnlamStore();
