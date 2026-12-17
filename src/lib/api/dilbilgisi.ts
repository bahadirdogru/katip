// LLM'siz dil bilgisi denetimi — indirilebilir küçük model (GECTurk).
// Rust tarafı: src-tauri/src/dilbilgisi.rs ve crates/katip-dilbilgisi
import { invoke } from '@tauri-apps/api/core';
import type { DownloadProgress } from './types';

export interface DilBilgisiDurumu {
	kurulu: boolean;
	/** Model dosyasının boyutu (bayt) */
	boyut: number;
}

export interface DilBilgisiBulgusu {
	/** Metindeki [bas, son) aralığı (JavaScript dizini) */
	bas: number;
	son: number;
	asil: string;
	oneri: string;
	/** Kuralın kısa açıklaması */
	aciklama: string;
}

export const dilbilgisiDurumu = () => invoke<DilBilgisiDurumu>('dilbilgisi_durumu');

/** Modeli arka planda indirir; ilerleme `download-progress` olayıyla ('dilbilgisi') gelir. */
export const dilbilgisiIndir = () => invoke<void>('dilbilgisi_indir');

export const dilbilgisiIndirmeDurumu = () =>
	invoke<DownloadProgress>('dilbilgisi_indirme_durumu');

export const dilbilgisiSil = () => invoke<void>('dilbilgisi_sil');

/**
 * Metinleri (paragrafları) denetler; bulgular metinlerle aynı sıradadır.
 * `ayriDe`, ayrı yazılmış bulunma ekini de ("sen de kalmış" → "sende") önerir;
 * doğru yazılmış "de/da"yı da işaretleyebildiği için isteğe bağlıdır.
 */
export const dilbilgisiDenetle = (metinler: string[], ayriDe: boolean) =>
	invoke<DilBilgisiBulgusu[][]>('dilbilgisi_denetle', { metinler, ayriDe });
