// Bul ve değiştir: belgede arama (düz metin, düzenli ifade ya da kelimenin tüm çekimleri),
// eşleşmeleri vurgulama ve tek adımda geri alınabilen değiştirme.
// Arayüz: components/BulDegistir.svelte; durum bu eklentide tutulur.
import type { Editor } from '@tiptap/core';
import type { Node as PMNode } from '@tiptap/pm/model';
import { Plugin, PluginKey, TextSelection, type EditorState } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import { buyukHarfiKoru, kelimeAnahtari } from './kelime';

export type AramaTuru = 'duz' | 'regex' | 'kok';

export interface Arama {
	sorgu: string;
	tur: AramaTuru;
	buyukKucuk: boolean;
	tamKelime: boolean;
	/** Yalnızca bu aralıkta ara (belge değiştikçe eşlenir); yoksa tüm belge */
	kapsam: { from: number; to: number } | null;
	/** `tur: 'kok'` için: aranan kelimenin metindeki yüzey biçimleri (küçük harfli) */
	bicimler?: string[];
}

export interface Eslesme {
	from: number;
	to: number;
	metin: string;
	/** Düzenli ifadenin yakalama grupları ($1, $2…) */
	gruplar?: (string | undefined)[];
	adli?: Record<string, string>;
}

interface Durum {
	arama: Arama | null;
	eslesmeler: Eslesme[];
	/** Geçerli eşleşmenin sırası; eşleşme yoksa -1 */
	sira: number;
	hata: string | null;
	deco: DecorationSet;
}

type Meta = { arama: Arama | null; yakin?: number } | { sira: number } | { sonra: number };

export const aramaAnahtari = new PluginKey<Durum>('katip-arama');

/** Bundan çok eşleşme vurgulanmaz ve sayılmaz (tek harf aramaları belgeyi dondurmasın). */
export const EN_COK_ESLESME = 5000;
const YAPRAK = '\uFFFC';
const KELIME = /\p{L}+(?:['’ʼ]\p{L}+)*/gu;
const HARF = /[\p{L}\p{N}]/u;

/** Türkçe kurallarıyla, uzunluğu koruyarak küçük harfe çevirir (İ→i, I→ı). */
export function katla(s: string): string {
	let cikti = '';
	for (const c of s) {
		if (c === 'İ') cikti += 'i';
		else if (c === 'I') cikti += 'ı';
		else {
			const k = c.toLowerCase();
			cikti += k.length === c.length ? k : c;
		}
	}
	return cikti;
}

function tamKelimeMi(metin: string, bas: number, son: number): boolean {
	const once = bas > 0 ? metin[bas - 1] : '';
	const sonra = son < metin.length ? metin[son] : '';
	return !(once && HARF.test(once)) && !(sonra && HARF.test(sonra));
}

/** Bir metin bloğundaki eşleşmeler (blok içi konumlarla). Geçersiz düzenli ifade hata fırlatır. */
export function bloktaAra(
	metin: string,
	a: Arama
): { bas: number; son: number; m?: RegExpMatchArray }[] {
	const bulunan: { bas: number; son: number; m?: RegExpMatchArray }[] = [];
	if (a.tur === 'kok') {
		const aranan = new Set((a.bicimler ?? []).map(kelimeAnahtari));
		for (const m of metin.matchAll(KELIME)) {
			if (aranan.has(kelimeAnahtari(m[0])))
				bulunan.push({ bas: m.index, son: m.index + m[0].length });
		}
		return bulunan;
	}
	if (a.tur === 'regex') {
		const re = new RegExp(a.sorgu, a.buyukKucuk ? 'gu' : 'giu');
		for (const m of metin.matchAll(re)) {
			if (m[0].length === 0) continue;
			const son = m.index + m[0].length;
			if (!a.tamKelime || tamKelimeMi(metin, m.index, son)) bulunan.push({ bas: m.index, son, m });
		}
		return bulunan;
	}
	const samanlik = a.buyukKucuk ? metin : katla(metin);
	const igne = a.buyukKucuk ? a.sorgu : katla(a.sorgu);
	for (let i = samanlik.indexOf(igne); i !== -1; i = samanlik.indexOf(igne, i + igne.length)) {
		const son = i + igne.length;
		if (!a.tamKelime || tamKelimeMi(metin, i, son)) bulunan.push({ bas: i, son });
	}
	return bulunan;
}

/** Belgedeki eşleşmeler; arama metin bloklarının içinde yapılır (paragraf sınırını aşmaz). */
export function ara(doc: PMNode, a: Arama): Eslesme[] {
	const bulunan: Eslesme[] = [];
	if (!a.sorgu) return bulunan;
	const { from, to } = a.kapsam ?? { from: 0, to: doc.content.size };
	doc.nodesBetween(from, to, (dugum, pos) => {
		if (!dugum.isTextblock) return bulunan.length < EN_COK_ESLESME;
		const metin = dugum.textBetween(0, dugum.content.size, undefined, YAPRAK);
		const bas = pos + 1;
		for (const e of bloktaAra(metin, a)) {
			if (bas + e.bas < from || bas + e.son > to) continue;
			// Dipnot, satır sonu ya da görsel içeren eşleşme alınmaz: değiştirme onları silerdi.
			if (metin.slice(e.bas, e.son).includes(YAPRAK)) continue;
			if (bulunan.length >= EN_COK_ESLESME) break;
			bulunan.push({
				from: bas + e.bas,
				to: bas + e.son,
				metin: metin.slice(e.bas, e.son),
				gruplar: e.m ? [...e.m] : undefined,
				adli: e.m?.groups
			});
		}
		return false;
	});
	return bulunan;
}

/** Düzenli ifade değiştirme metnini açar: $1…$99, $&, $<ad>, $$ ve \n, \t. */
export function yerineAc(sablon: string, e: Eslesme): string {
	return sablon
		.replace(/\\([nt\\])/g, (_, c: string) => (c === 'n' ? '\n' : c === 't' ? '\t' : '\\'))
		.replace(/\$(\$|&|\d{1,2}|<([^>]+)>)/g, (tam, anahtar: string, ad?: string) => {
			if (anahtar === '$') return '$';
			if (anahtar === '&') return e.metin;
			if (ad !== undefined) return e.adli?.[ad] ?? '';
			const n = Number(anahtar);
			return n > 0 && e.gruplar && n < e.gruplar.length ? (e.gruplar[n] ?? '') : tam;
		});
}

function vurgular(doc: PMNode, eslesmeler: Eslesme[], sira: number): DecorationSet {
	return DecorationSet.create(
		doc,
		eslesmeler.map((e, i) =>
			Decoration.inline(e.from, e.to, {
				class: i === sira ? 'arama-eslesme arama-gecerli' : 'arama-eslesme'
			})
		)
	);
}

const BOS: Durum = {
	arama: null,
	eslesmeler: [],
	sira: -1,
	hata: null,
	deco: DecorationSet.empty
};

function hesapla(doc: PMNode, arama: Arama | null, yakin: number, eskiSira = -1): Durum {
	if (!arama || !arama.sorgu) return { ...BOS, arama };
	try {
		const eslesmeler = ara(doc, arama);
		let sira = eslesmeler.findIndex((e) => e.from >= yakin);
		if (sira === -1) sira = eslesmeler.length > 0 ? 0 : -1;
		if (eskiSira >= 0 && eskiSira < eslesmeler.length && eslesmeler[eskiSira].from <= yakin)
			sira = eskiSira;
		return {
			arama,
			eslesmeler,
			sira,
			hata: null,
			deco: vurgular(doc, eslesmeler, sira)
		};
	} catch {
		return { ...BOS, arama, hata: 'Geçersiz düzenli ifade.' };
	}
}

export function createAramaPlugin() {
	return new Plugin<Durum>({
		key: aramaAnahtari,
		state: {
			init: () => BOS,
			apply(tr, durum, _eski, yeni) {
				const meta = tr.getMeta(aramaAnahtari) as Meta | undefined;
				if (meta && 'sira' in meta) {
					return {
						...durum,
						sira: meta.sira,
						deco: vurgular(yeni.doc, durum.eslesmeler, meta.sira)
					};
				}
				if (meta && 'arama' in meta) {
					return hesapla(yeni.doc, meta.arama, meta.yakin ?? yeni.selection.from);
				}
				if (!tr.docChanged || !durum.arama) return durum;
				// Belge değişti: kapsamı eşle, eşleşmeleri baştan bul; geçerli eşleşme yerinde kalsın.
				const k = durum.arama.kapsam;
				const arama = k
					? {
							...durum.arama,
							kapsam: {
								from: tr.mapping.map(k.from, 1),
								to: tr.mapping.map(k.to, -1)
							}
						}
					: durum.arama;
				const gecerli = durum.eslesmeler[durum.sira];
				// Değiştirmeden sonra yerleştirilen metnin ardındaki eşleşmeye geçilir: yeni metin
				// de sorguyla eşleşiyorsa (ev → evler) aynı yer yeniden değiştirilmesin.
				const yakin =
					meta && 'sonra' in meta
						? meta.sonra
						: gecerli
							? tr.mapping.map(gecerli.from, -1)
							: yeni.selection.from;
				return hesapla(yeni.doc, arama, yakin);
			}
		},
		props: {
			decorations(state) {
				return aramaAnahtari.getState(state)?.deco;
			}
		}
	});
}

export function aramaDurumu(state: EditorState): Durum {
	return aramaAnahtari.getState(state) ?? BOS;
}

/** Aramayı kurar ya da (null ile) kapatır. İlk eşleşme imleçten sonraki olur. */
export function aramayiAyarla(editor: Editor, arama: Arama | null, yakin?: number): void {
	if (editor.isDestroyed) return;
	editor.view.dispatch(editor.state.tr.setMeta(aramaAnahtari, { arama, yakin } satisfies Meta));
}

/** Eşleşmeyi görünür kılar; odak arama kutusunda kalır. */
function goster(editor: Editor, e: Eslesme): void {
	const { view } = editor;
	try {
		const dom = view.domAtPos(e.from).node;
		const el = dom instanceof Element ? dom : dom.parentElement;
		el?.scrollIntoView({ block: 'center', behavior: 'auto' });
	} catch {
		/* konum DOM'da bulunamadı */
	}
}

/** Sonraki (yon = 1) ya da önceki (yon = -1) eşleşmeye geçer. */
export function eslesmeyeGit(editor: Editor, yon: 1 | -1): void {
	const d = aramaDurumu(editor.state);
	const n = d.eslesmeler.length;
	if (n === 0) return;
	const sira = (d.sira + yon + n) % n;
	const e = d.eslesmeler[sira];
	editor.view.dispatch(
		editor.state.tr
			.setSelection(TextSelection.create(editor.state.doc, e.from, e.to))
			.setMeta(aramaAnahtari, { sira } satisfies Meta)
	);
	goster(editor, e);
}

/** Geçerli eşleşmeyi gösterir (arama kurulduktan sonra). */
export function gecerliyiGoster(editor: Editor): void {
	const d = aramaDurumu(editor.state);
	const e = d.eslesmeler[d.sira];
	if (e) goster(editor, e);
}

export type Yerine = (e: Eslesme) => string;

/** Değiştirme metnini üreten işlev. `uyarlanan`: kök aramasında biçim → çekimlenmiş karşılık. */
export function yerineIslevi(arama: Arama, yeni: string, uyarlanan?: Map<string, string>): Yerine {
	if (arama.tur === 'regex') return (e) => yerineAc(yeni, e);
	if (arama.tur === 'kok') {
		return (e) => buyukHarfiKoru(e.metin, uyarlanan?.get(kelimeAnahtari(e.metin)) ?? yeni);
	}
	return () => yeni;
}

/** Geçerli eşleşmeyi değiştirir ve sonrakine geçer. */
export function gecerliyiDegistir(editor: Editor, yerine: Yerine): boolean {
	const d = aramaDurumu(editor.state);
	const e = d.eslesmeler[d.sira];
	if (!e) return false;
	const metin = yerine(e);
	const tr = editor.state.tr;
	if (metin) tr.insertText(metin, e.from, e.to);
	else tr.delete(e.from, e.to);
	tr.setMeta(aramaAnahtari, { sonra: e.from + metin.length } satisfies Meta);
	editor.view.dispatch(tr);
	const sonra = aramaDurumu(editor.state);
	const siradaki = sonra.eslesmeler[sonra.sira];
	if (siradaki) goster(editor, siradaki);
	return true;
}

/** Bütün eşleşmeleri tek adımda (tek geri alma) değiştirir; değiştirilen sayıyı döner. */
export function tumunuDegistir(editor: Editor, yerine: Yerine): number {
	const { eslesmeler } = aramaDurumu(editor.state);
	if (eslesmeler.length === 0) return 0;
	const tr = editor.state.tr;
	for (let i = eslesmeler.length - 1; i >= 0; i--) {
		const e = eslesmeler[i];
		const metin = yerine(e);
		if (metin) tr.insertText(metin, e.from, e.to);
		else tr.delete(e.from, e.to);
	}
	editor.view.dispatch(tr);
	return eslesmeler.length;
}
