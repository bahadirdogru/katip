import {
	anlamIndirmeDurumu,
	baglamIndirmeDurumu,
	dilbilgisiIndirmeDurumu,
	getDownloadProgress,
	getModelDownloadProgress,
	kucukModelIndirmeDurumu,
	onDownloadProgress,
	type DownloadProgress,
	type DownloadProgressEvent
} from '$lib/api';
import { clampPercent, errText } from './format';

type Unlisten = () => void;
export type DownloadKind = DownloadProgressEvent['kind'];

const READERS: Record<DownloadKind, () => Promise<DownloadProgress>> = {
	llama: getDownloadProgress,
	model: getModelDownloadProgress,
	dilbilgisi: dilbilgisiIndirmeDurumu,
	baglam: baglamIndirmeDurumu,
	anlam: anlamIndirmeDurumu,
	varlik: () => kucukModelIndirmeDurumu('varlik'),
	noktalama: () => kucukModelIndirmeDurumu('noktalama'),
	duygu: () => kucukModelIndirmeDurumu('duygu'),
	ocr: () => kucukModelIndirmeDurumu('ocr')
};

export interface DownloadTrackerOptions {
	onDone?: () => void;
	onError?: (message: string) => void;
}

const FALLBACK_POLL_MS = 1500;

/**
 * llama-server, sohbet modeli ya da küçük modellerden birinin indirmesinin
 * ilerlemesini izler (türler: `DownloadKind`).
 * Birincil kaynak `download-progress` olayıdır; olay kaçarsa diye indirme sürerken
 * seyrek bir yedek okuma da yapılır. `attach()` açılışta tek seferlik okuma ile
 * hâlihazırda süren bir indirmeyi de devralır.
 */
export class DownloadTracker {
	active = $state(false);
	percent = $state(0);
	status = $state('');
	error = $state('');

	readonly #kind: DownloadKind;
	readonly #options: DownloadTrackerOptions;
	#unlisten: Unlisten | null = null;
	#timer: ReturnType<typeof setInterval> | null = null;
	#generation = 0;
	#attached = false;

	constructor(kind: DownloadKind, options: DownloadTrackerOptions = {}) {
		this.#kind = kind;
		this.#options = options;
	}

	#read(): Promise<DownloadProgress> {
		return READERS[this.#kind]();
	}

	/** Olayları dinlemeye başlar ve süren bir indirme varsa devralır. */
	attach(): Promise<void> {
		if (this.#attached) return Promise.resolve();
		this.#attached = true;
		const generation = ++this.#generation;
		onDownloadProgress((e) => {
			if (e.kind === this.#kind) this.apply(e.progress);
		})
			.then((unlisten) => {
				if (generation === this.#generation) this.#unlisten = unlisten;
				else unlisten();
			})
			.catch(() => {
				/* Tauri dışı ortam: yedek okuma yeterli */
			});
		return this.#adoptInFlight(generation);
	}

	/** Dinleyiciyi ve zamanlayıcıyı kapatır (indirme arka planda sürer). */
	detach(): void {
		this.#attached = false;
		this.#generation++;
		this.#unlisten?.();
		this.#unlisten = null;
		this.#stopPoll();
		this.active = false;
	}

	/** Kullanıcı indirmeyi başlattığında, komut çağrılmadan önce. */
	begin(initialStatus: string): void {
		this.active = true;
		this.percent = 0;
		this.error = '';
		this.status = initialStatus;
	}

	/** İndirme komutu başarıyla döndükten sonra: yedek okumayı başlatır. */
	started(): void {
		if (!this.active || !this.#attached) return;
		this.#startPoll();
	}

	fail(message: string): void {
		this.#stopPoll();
		this.active = false;
		this.error = message;
		this.status = '';
		this.#options.onError?.(message);
	}

	apply(p: DownloadProgress): void {
		if (!this.active) return;
		if (p.error || p.percent < 0) {
			this.fail(p.error || p.status || 'Bilinmeyen hata');
			return;
		}
		this.status = p.status || '';
		this.percent = clampPercent(p.percent ?? 0);
		if (p.percent >= 100) {
			this.#stopPoll();
			this.active = false;
			this.#options.onDone?.();
		}
	}

	async #adoptInFlight(generation: number): Promise<void> {
		try {
			const p = await this.#read();
			if (generation !== this.#generation || this.active) return;
			const inFlight = !p.error && !!p.status && p.percent >= 0 && p.percent < 100;
			if (inFlight) {
				this.active = true;
				this.error = '';
				this.status = p.status;
				this.percent = clampPercent(p.percent);
				this.#startPoll();
			}
		} catch {
			/* ignore */
		}
	}

	#startPoll(): void {
		this.#stopPoll();
		this.#timer = setInterval(async () => {
			try {
				this.apply(await this.#read());
			} catch {
				this.#stopPoll();
				this.active = false;
			}
		}, FALLBACK_POLL_MS);
	}

	#stopPoll(): void {
		if (this.#timer) {
			clearInterval(this.#timer);
			this.#timer = null;
		}
	}
}

const MESGUL = 'zaten devam ediyor';

/** Tek bir indirmeyi başlatır (sürüyorsa devralır) ve bitmesini ya da hata vermesini bekler. */
export function indirVeBekle(
	tur: DownloadKind,
	indir: () => Promise<void>,
	yuzdeBildir: (yuzde: number) => void
): Promise<void> {
	return new Promise<void>((resolve, reject) => {
		let zamanlayici: ReturnType<typeof setInterval> | undefined;
		const bitir = (hata?: string) => {
			clearInterval(zamanlayici);
			izleyici.detach();
			if (hata === undefined) resolve();
			else reject(new Error(hata));
		};
		const izleyici = new DownloadTracker(tur, {
			onDone: () => bitir(),
			onError: (m) => bitir(m)
		});
		zamanlayici = setInterval(() => yuzdeBildir(izleyici.percent), 500);
		void (async () => {
			await izleyici.attach();
			// Başka bir yerden aynı model zaten iniyorsa onu bekle.
			if (izleyici.active) return;
			izleyici.begin('Başlatılıyor...');
			try {
				await indir();
				izleyici.started();
			} catch (e) {
				const m = errText(e);
				if (m.includes(MESGUL)) izleyici.started();
				else izleyici.fail(m); // onError → bitir(m)
			}
		})();
	});
}
