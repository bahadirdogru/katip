// Rust -> Svelte olayları (polling yerine tercih edilir; polling komutları da mevcuttur).
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { DownloadProgress, StreamProgress } from './types';

export const EVENT_IMPROVE_STREAM = 'improve-stream';
export const EVENT_DOWNLOAD_PROGRESS = 'download-progress';
export const EVENT_OCR_ILERLEME = 'ocr-ilerleme';

export interface DownloadProgressEvent {
	kind:
		| 'llama'
		| 'model'
		| 'dilbilgisi'
		| 'baglam'
		| 'anlam'
		| 'varlik'
		| 'noktalama'
		| 'duygu'
		| 'ocr';
	progress: DownloadProgress;
}

/** Metin tanıma ilerlemesi: `sayfa` tanınması biten, `toplam` tanınacak sayfa sayısı. */
export interface OcrIlerlemeOlayi {
	sayfa: number;
	toplam: number;
}

/** LLM akışı sırasında biriken metin; istek bitince streaming=false ile son bir olay gelir. */
export const onImproveStream = (cb: (p: StreamProgress) => void): Promise<UnlistenFn> =>
	listen<StreamProgress>(EVENT_IMPROVE_STREAM, (e) => cb(e.payload));

/** llama-server ('llama'), model ('model') , dil bilgisi modeli ('dilbilgisi') bağlam modeli ('baglam'), anlamsal arama modeli ('anlam') çözümleme modelleri ('varlik', 'noktalama', 'duygu') ve metin tanıma modeli ('ocr') indirme ilerlemesi. percent=100 bitti, -1 hata. */
export const onDownloadProgress = (cb: (e: DownloadProgressEvent) => void): Promise<UnlistenFn> =>
	listen<DownloadProgressEvent>(EVENT_DOWNLOAD_PROGRESS, (e) => cb(e.payload));

/** Metin tanıma (`ocrIceAktar`) sırasında her tanınan sayfadan sonra. */
export const onOcrIlerleme = (cb: (e: OcrIlerlemeOlayi) => void): Promise<UnlistenFn> =>
	listen<OcrIlerlemeOlayi>(EVENT_OCR_ILERLEME, (e) => cb(e.payload));
