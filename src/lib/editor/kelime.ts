// Editördeki kelimelerle ilgili yardımcılar: imleç altındaki kelime, tek adımda
// (geri alınabilir) değiştirme, belgede geçtiği yerleri bulma. Dil paneli kullanır.
import type { Editor } from '@tiptap/core';
import { closeHistory } from '@tiptap/pm/history';
import type { Node as PMNode } from '@tiptap/pm/model';
import type { EditorState } from '@tiptap/pm/state';

/** Harf dizisi; kelime içindeki kesme işareti kelimeye dâhildir ("Ankara'nın"). */
const KELIME = /\p{L}+(?:['’ʼ]\p{L}+)*/gu;

/** Metin olmayan satır içi düğümlerin (görsel, satır sonu) yer tutucusu: konumlar kaymasın. */
const YAPRAK = '￼';

/** Sözlükte deyim/birleşik söz olarak denenecek seçimin en çok sözcük sayısı. */
const EN_COK_SOZCUK = 4;

export interface KelimeHedefi {
	/** Sözlükte aranacak metin (kelime ya da 2–4 sözcüklü seçim) */
	metin: string;
	from: number;
	to: number;
	/** Seçim birden çok sözcükse true (deyim/birleşik söz olarak aranır) */
	cokSozcuklu: boolean;
}

export function trKucuk(s: string): string {
	return s.toLocaleLowerCase('tr-TR');
}

/** Kesme işaretlerini tekleştirir ve küçük harfe çevirir (karşılaştırma anahtarı). */
export function kelimeAnahtari(s: string): string {
	return trKucuk(s.trim()).replace(/[’ʼ‘]/g, "'");
}

function blokMetni(blok: PMNode): string {
	return blok.textBetween(0, blok.content.size, undefined, YAPRAK);
}

/** Belge konumundaki kelime (konum kelimenin içinde ya da hemen kenarındaysa). */
export function kelimeKonumda(doc: PMNode, pos: number): KelimeHedefi | null {
	const $pos = doc.resolve(Math.max(0, Math.min(pos, doc.content.size)));
	if (!$pos.parent.isTextblock) return null;
	const baslangic = $pos.start();
	const ofset = pos - baslangic;
	for (const m of blokMetni($pos.parent).matchAll(KELIME)) {
		const bas = m.index;
		const son = bas + m[0].length;
		if (bas <= ofset && ofset <= son) {
			return { metin: m[0], from: baslangic + bas, to: baslangic + son, cokSozcuklu: false };
		}
		if (bas > ofset) break;
	}
	return null;
}

/**
 * Sözlükte aranacak hedef: seçim 1–4 sözcükse seçimin kendisi (tek sözcükse o kelime),
 * değilse imlecin (seçimin hareketli ucunun) altındaki kelime.
 */
export function imlecHedefi(state: EditorState): KelimeHedefi | null {
	const { from, to, empty, head } = state.selection;
	if (!empty) {
		const $from = state.doc.resolve(from);
		const $to = state.doc.resolve(to);
		if ($from.sameParent($to) && $from.parent.isTextblock) {
			const ham = state.doc.textBetween(from, to, ' ', ' ');
			const kirpilmis = ham.trim();
			const sozcukler = kirpilmis.match(KELIME) ?? [];
			if (sozcukler.length === 1) {
				// Seçim kelimenin bir parçası olabilir; kelimenin tamamını al.
				return kelimeKonumda(state.doc, from + ham.indexOf(sozcukler[0]) + 1);
			}
			if (sozcukler.length >= 2 && sozcukler.length <= EN_COK_SOZCUK) {
				const bas = from + (ham.length - ham.trimStart().length);
				return {
					metin: kirpilmis.replace(/\s+/g, ' '),
					from: bas,
					to: bas + kirpilmis.length,
					cokSozcuklu: true
				};
			}
		}
	}
	return kelimeKonumda(state.doc, head);
}

/**
 * Hedefin paragrafındaki önceki ve sonraki metin (bağlama göre sıralama için).
 * Metin olmayan satır içi düğümler boşluk sayılır.
 */
export function hedefBaglami(
	doc: PMNode,
	hedef: KelimeHedefi
): { once: string; sonra: string } | null {
	const $from = doc.resolve(hedef.from);
	if (!$from.parent.isTextblock || hedef.to > $from.end()) return null;
	const metin = blokMetni($from.parent).replaceAll(YAPRAK, ' ');
	const bas = hedef.from - $from.start();
	const son = hedef.to - $from.start();
	return { once: metin.slice(0, bas), sonra: metin.slice(son) };
}

/** Özgün kelime büyük harfle başlıyorsa yenisinin ilk harfini de büyütür. */
export function buyukHarfiKoru(ozgun: string, yeni: string): string {
	const ilk = ozgun.charAt(0);
	const buyukMu = ilk !== '' && ilk === ilk.toLocaleUpperCase('tr-TR') && ilk !== trKucuk(ilk);
	if (!buyukMu || yeni === '') return yeni;
	return yeni.charAt(0).toLocaleUpperCase('tr-TR') + yeni.slice(1);
}

/**
 * Aralığı tek bir işlemle (tek geri alma adımı) düz metinle değiştirir; biçimlendirme
 * (kalın, italik...) korunur. İmleç yeni metnin sonuna gider.
 */
export function araligiDegistir(editor: Editor, from: number, to: number, metin: string): boolean {
	return editor
		.chain()
		.focus()
		.command(({ tr, dispatch }) => {
			if (from < 0 || to > tr.doc.content.size || from > to) return false;
			if (dispatch) {
				closeHistory(tr);
				tr.insertText(metin, from, to);
				tr.scrollIntoView();
			}
			return true;
		})
		.run();
}

export interface Gecis {
	from: number;
	to: number;
}

/** Verilen yüzey biçimlerinin (küçük harfli) belgede tam kelime olarak geçtiği yerler. */
export function bicimleriBul(doc: PMNode, bicimler: Iterable<string>): Gecis[] {
	const aranan = new Set<string>();
	for (const b of bicimler) aranan.add(kelimeAnahtari(b));
	const bulunan: Gecis[] = [];
	if (aranan.size === 0) return bulunan;
	doc.descendants((dugum, pos) => {
		if (!dugum.isTextblock) return true;
		const baslangic = pos + 1;
		for (const m of blokMetni(dugum).matchAll(KELIME)) {
			if (aranan.has(kelimeAnahtari(m[0]))) {
				bulunan.push({ from: baslangic + m.index, to: baslangic + m.index + m[0].length });
			}
		}
		return false;
	});
	return bulunan;
}

/** Seçimi ayarlar, görünür kılar ve editöre odaklanır. */
export function araligiSec(editor: Editor, { from, to }: Gecis): void {
	editor.chain().focus().setTextSelection({ from, to }).scrollIntoView().run();
	// scrollIntoView yalnızca imleci görünür kılar; kaydırılan kapsayıcıda ortala.
	try {
		const dom = editor.view.domAtPos(from).node;
		const el = dom instanceof Element ? dom : dom.parentElement;
		el?.scrollIntoView({ block: 'nearest' });
	} catch {
		/* konum DOM'da bulunamadı */
	}
}

export interface MetinParcasi {
	from: number;
	to: number;
	metin: string;
}

/** Seçimin kapsadığı metin düğümü parçaları (biçimlendirme sınırlarında bölünmüş). */
export function secimParcalari(state: EditorState): MetinParcasi[] {
	const { from, to } = state.selection;
	const parcalar: MetinParcasi[] = [];
	state.doc.nodesBetween(from, to, (dugum, pos) => {
		if (!dugum.isText || !dugum.text) return true;
		const bas = Math.max(from, pos);
		const son = Math.min(to, pos + dugum.nodeSize);
		if (son > bas) parcalar.push({ from: bas, to: son, metin: dugum.text.slice(bas - pos, son - pos) });
		return false;
	});
	return parcalar;
}

/** Parçaları yeni metinleriyle tek işlemde değiştirir (sondan başa; konumlar kaymaz). */
export function parcalariDegistir(editor: Editor, parcalar: MetinParcasi[], yeniler: string[]): boolean {
	if (parcalar.length !== yeniler.length) return false;
	return editor
		.chain()
		.focus()
		.command(({ tr, dispatch }) => {
			if (dispatch) {
				closeHistory(tr);
				for (let i = parcalar.length - 1; i >= 0; i--) {
					if (parcalar[i].metin !== yeniler[i] && yeniler[i] !== '') {
						tr.insertText(yeniler[i], parcalar[i].from, parcalar[i].to);
					}
				}
			}
			return true;
		})
		.run();
}
