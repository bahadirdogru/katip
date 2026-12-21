// Kitap çözümlemesi için indirilebilir küçük modeller: kişi/yer adları (ad
// dizini, konuşma atfı), noktalama önerisi, duygu tonu.
// Rust tarafı: src-tauri/src/cozumleme.rs ve crates/katip-dilbilgisi
import { invoke } from '@tauri-apps/api/core';
import type { DilBilgisiBulgusu, DilBilgisiDurumu } from './dilbilgisi';
import type { DownloadProgress } from './types';

/** 'ocr': metin tanıma (Tesseract Türkçe modeli) */
export type KucukModelTuru = 'varlik' | 'noktalama' | 'duygu' | 'ocr';

/** -1 olumsuz … +1 olumlu; kelimesiz paragrafta null */
export type DuyguTonu = number | null;

export interface AdGecisi {
	/** Gönderilen paragraflar dizisindeki sıra */
	paragraf: number;
	/** Paragraf içindeki [bas, son) aralığı (JavaScript dizini), ekiyle */
	bas: number;
	son: number;
}

export interface AdKaydi {
	ad: string;
	tur: 'kisi' | 'yer' | 'kurum';
	gecisler: AdGecisi[];
	/** Modelin ortalama güveni (0–1) */
	guven: number;
	/** Aynı ad olabilecek başka yazımlar */
	benzerYazimlar: string[];
	/** Bu kişiye atfedilen konuşma paragrafları */
	replikler: number[];
	/** Bunlardan konuşma sırasına göre tahmin edilenlerin sayısı */
	tahminiReplikler: number;
}

export interface AdDizini {
	adlar: AdKaydi[];
	/** Konuşma paragraflarının sayısı */
	konusmalar: number;
	/** Konuşmacısı bulunabilenlerin sayısı */
	atanan: number;
}

export const kucukModelDurumu = (tur: KucukModelTuru) =>
	invoke<DilBilgisiDurumu>('kucuk_model_durumu', { tur });

/** Modeli arka planda indirir; ilerleme `download-progress` olayıyla (tür adıyla) gelir. */
export const kucukModelIndir = (tur: KucukModelTuru) => invoke<void>('kucuk_model_indir', { tur });

export const kucukModelIndirmeDurumu = (tur: KucukModelTuru) =>
	invoke<DownloadProgress>('kucuk_model_indirme_durumu', { tur });

export const kucukModelSil = (tur: KucukModelTuru) => invoke<void>('kucuk_model_sil', { tur });

/** Önbellekte olmayan paragraflardaki adları bulur; işlenen paragraf sayısını döner. */
export const adlarTara = (paragraflar: string[]) => invoke<number>('adlar_tara', { paragraflar });

/** Kitap boyunca ad dizini (eksik paragrafları önce tarar). */
export const adlarDizini = (paragraflar: string[]) =>
	invoke<AdDizini>('adlar_dizini', { paragraflar });

/**
 * Kurala dayalı noktalama bulguları; model gerekmez. Paragrafların hepsi birlikte
 * verilir. `virgul`: TDK'nin virgül koymadığı yerleri de arar.
 */
export const noktalamaKurallari = (metinler: string[], virgul: boolean) =>
	invoke<DilBilgisiBulgusu[][]>('noktalama_kurallari', { metinler, virgul });

/** Her metnin modele dayalı noktalama önerileri, verilen sırayla. */
export const noktalamaDenetle = (metinler: string[]) =>
	invoke<DilBilgisiBulgusu[][]>('noktalama_denetle', { metinler });

/** Paragrafların duygu tonu: -1 olumsuz … +1 olumlu; kelimesiz paragrafta null. */
export const duyguTara = (paragraflar: string[]) =>
	invoke<DuyguTonu[]>('duygu_tara', { paragraflar });
