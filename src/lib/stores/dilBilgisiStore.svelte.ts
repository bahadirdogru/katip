// LLM'siz dil bilgisi ve noktalama denetiminin durumu: modeller kurulu mu,
// denetim sürüyor mu.
import { isTauri } from '@tauri-apps/api/core';
import type { Editor } from '@tiptap/core';
import type { Transaction } from '@tiptap/pm/state';
import { Mapping } from '@tiptap/pm/transform';
import {
	dilbilgisiDenetle,
	dilbilgisiDurumu,
	kucukModelDurumu,
	noktalamaDenetle,
	noktalamaKurallari,
	type DilBilgisiBulgusu
} from '$lib/api';
import { addGrammarReview, rejectReview } from '$lib/editor/aiReviewService';
import { topluDiff } from '$lib/editor/diffDecorations';
import { belgeAraligi, konumluMetin } from '$lib/editor/konum';
import { isOpen, reviewStore } from './reviewStore.svelte';
import { readStored, writeStored } from './storage';
import { errorText, toastStore } from './toastStore.svelte';

const AYRI_DE_ANAHTARI = 'katip-dilbilgisi-ayriDe';
const VIRGUL_ANAHTARI = 'katip-noktalama-virgul';
/** Tek istekte denetlenecek en çok karakter; ilerleme ve iptal bu aralıkla işler. */
const PARTI = 1500;
/** Noktalama önerilerinin açıklama öneki; kartlar bununla ayırt edilir. */
export const NOKTALAMA_ONEKI = 'Noktalama: ';

export type DenetimTuru = 'dilbilgisi' | 'noktalama';

const ETIKET: Record<DenetimTuru, string> = {
	dilbilgisi: 'Dil bilgisi denetimi',
	noktalama: 'Noktalama denetimi'
};

class DilBilgisiStore {
	readonly masaustu = isTauri();
	/** null: henüz sorulmadı */
	kurulu = $state<boolean | null>(null);
	boyut = $state(0);
	/** Noktalama modeli kurulu mu (null: henüz sorulmadı) */
	noktalamaKurulu = $state<boolean | null>(null);
	noktalamaBoyut = $state(0);
	denetleniyor = $state(false);
	/** Süren denetimin türü */
	tur = $state<DenetimTuru>('dilbilgisi');
	/** 0–100 */
	ilerleme = $state(0);
	ayriDe = $state(readStored(AYRI_DE_ANAHTARI) === '1');
	/** Noktalama kuralları TDK'nin virgül koymadığı yerleri de arasın mı */
	virgulKurali = $state(readStored(VIRGUL_ANAHTARI) === '1');
	#iptal = false;
	/** Eklenen öneri kartı → (paragraf metni, yer, asıl, öneri) anahtarı */
	#anahtarlar = new Map<string, string>();
	/** Kullanıcının reddettiği önerilerin anahtarları (oturum boyunca) */
	#reddedilen = new Set<string>();

	async yenile(): Promise<void> {
		if (!this.masaustu) return;
		try {
			const d = await dilbilgisiDurumu();
			this.kurulu = d.kurulu;
			this.boyut = d.boyut;
		} catch {
			this.kurulu = false;
		}
		await this.noktalamaYenile();
	}

	async noktalamaYenile(): Promise<void> {
		if (!this.masaustu) return;
		try {
			const d = await kucukModelDurumu('noktalama');
			this.noktalamaKurulu = d.kurulu;
			this.noktalamaBoyut = d.boyut;
		} catch {
			this.noktalamaKurulu = false;
		}
	}

	setAyriDe(v: boolean) {
		this.ayriDe = v;
		writeStored(AYRI_DE_ANAHTARI, v ? '1' : '0');
	}

	setVirgulKurali(v: boolean) {
		this.virgulKurali = v;
		writeStored(VIRGUL_ANAHTARI, v ? '1' : '0');
	}

	iptal() {
		this.#iptal = true;
	}

	/**
	 * Belgenin tamamını denetler; bulguları öneri kartı olarak ekler. Noktalamada önce
	 * kurallar (her zaman), sonra kuruluysa model çalışır.
	 */
	/**
	 * Kullanıcının reddettiği öneriler aynı yerde yeniden çıkmasın diye hatırlanır.
	 * Kartlar listeden temizlenmeden önce de çağrılır; açık kartların kaydı durur.
	 */
	reddedilenleriKaydet() {
		for (const [kimlik, anahtar] of this.#anahtarlar) {
			const r = reviewStore.get(kimlik);
			if (r?.status === 'rejected') this.#reddedilen.add(anahtar);
			if (!r || !isOpen(r)) this.#anahtarlar.delete(kimlik);
		}
	}

	async denetle(editor: Editor, tur: DenetimTuru = 'dilbilgisi'): Promise<void> {
		if (this.denetleniyor) return;
		const belge = editor.state.doc;
		const konumlu = konumluMetin(belge);
		// Kod blokları denetlenmez.
		const paragraflar = konumlu.parcalar.filter(
			(p) => p.uzunluk > 1 && !belge.resolve(p.pos).parent.type.spec.code
		);
		if (paragraflar.length === 0) {
			toastStore.info('Denetlenecek metin yok.');
			return;
		}

		this.denetleniyor = true;
		this.tur = tur;
		this.ilerleme = 0;
		this.#iptal = false;
		const etiket = ETIKET[tur];
		// Aynı türden önceki denetimin karara bağlanmamış önerileri yenileriyle değişir.
		const ayniTur = (ozet: string) => ozet.startsWith(NOKTALAMA_ONEKI) === (tur === 'noktalama');
		this.reddedilenleriKaydet();
		topluDiff(editor, () => {
			for (const r of reviewStore.reviews.filter(
				(r) => r.kind === 'grammar' && isOpen(r) && ayniTur(r.summary)
			)) {
				// Denetimin kendi kaldırdığı kart kullanıcı reddi sayılmaz.
				this.#anahtarlar.delete(r.id);
				rejectReview(editor, r.id);
				reviewStore.removeReview(r.id);
			}
		});

		let bulunan = 0;
		let i = 0;
		// Konumlar denetim başındaki belgeye göredir. Denetim sürerken yapılan değişiklikler
		// (ör. bir öneriyi onaylamak) izlenir, bulguların yeri ona göre eşlenir; değişen
		// yerdeki bulgu, metni tutmadığı için eklenmez.
		const esleme = new Mapping();
		const izle = ({ transaction }: { transaction: Transaction }) => {
			if (transaction.docChanged) esleme.appendMapping(transaction.mapping);
		};
		editor.on('transaction', izle);
		const ekle = (ofset: number, b: DilBilgisiBulgusu) => {
			const p = konumlu.parcalar.find((p) => p.ofset === ofset);
			const anahtar = p
				? [konumlu.metin.slice(p.ofset, p.ofset + p.uzunluk), b.bas, b.asil, b.oneri].join('\u0000')
				: null;
			if (anahtar && this.#reddedilen.has(anahtar)) return;
			const ilk = belgeAraligi(konumlu, ofset + b.bas, ofset + b.son);
			if (!ilk) return;
			const aralik = { from: esleme.map(ilk.from, 1), to: esleme.map(ilk.to, -1) };
			const kimlik = addGrammarReview(editor, aralik, b);
			if (!kimlik) return;
			bulunan++;
			if (anahtar) this.#anahtarlar.set(kimlik, anahtar);
		};
		const metinleri = (ps: typeof paragraflar) =>
			ps.map((p) => konumlu.metin.slice(p.ofset, p.ofset + p.uzunluk));
		const onekli = (b: DilBilgisiBulgusu) => ({ ...b, aciklama: NOKTALAMA_ONEKI + b.aciklama });
		/** Kuralların düzelttiği yerler (düz metin konumu); model oralara öneri eklemez. */
		const kuralli: { bas: number; son: number }[] = [];
		try {
			if (tur === 'noktalama') {
				const sonuclar = await noktalamaKurallari(metinleri(paragraflar), this.virgulKurali);
				if (editor.isDestroyed) return;
				topluDiff(editor, () =>
					sonuclar.forEach((bulgular, k) => {
						const { ofset } = paragraflar[k];
						for (const b of bulgular) {
							kuralli.push({ bas: ofset + b.bas, son: ofset + b.son });
							ekle(ofset, onekli(b));
						}
					})
				);
				if (this.noktalamaKurulu === null) await this.noktalamaYenile();
				if (!this.noktalamaKurulu) i = paragraflar.length;
			}
			while (i < paragraflar.length && !this.#iptal) {
				const parti = [paragraflar[i++]];
				let boy = parti[0].uzunluk;
				while (i < paragraflar.length && boy + paragraflar[i].uzunluk <= PARTI) {
					boy += paragraflar[i].uzunluk;
					parti.push(paragraflar[i++]);
				}
				const metinler = metinleri(parti);
				const sonuclar: DilBilgisiBulgusu[][] =
					tur === 'noktalama'
						? (await noktalamaDenetle(metinler)).map((bs) => bs.map(onekli))
						: await dilbilgisiDenetle(metinler, this.ayriDe);
				if (editor.isDestroyed) return;
				topluDiff(editor, () =>
					sonuclar.forEach((bulgular, k) => {
						const { ofset } = parti[k];
						for (const b of bulgular) {
							const cakisir = kuralli.some((r) => ofset + b.bas < r.son && ofset + b.son > r.bas);
							if (!cakisir) ekle(ofset, b);
						}
					})
				);
				this.ilerleme = Math.round((i / paragraflar.length) * 100);
			}
			if (this.#iptal && i < paragraflar.length)
				toastStore.info(`Denetim durduruldu; ${bulunan} öneri bulundu.`);
			else if (bulunan > 0) toastStore.success(`${etiket} bitti: ${bulunan} öneri.`);
			else toastStore.success(`${etiket} bitti; öneri yok.`);
		} catch (e) {
			// Model çalışmasa da kuralların bulduğu öneriler yerinde durur.
			const kalan = bulunan > 0 ? ` (${bulunan} öneri eklendi)` : '';
			toastStore.error(`${etiket}: ` + errorText(e) + kalan);
			void this.yenile();
		} finally {
			editor.off('transaction', izle);
			this.denetleniyor = false;
		}
	}
}

export const dilBilgisiStore = new DilBilgisiStore();
