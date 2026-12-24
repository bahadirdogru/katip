import type { Node as PMNode } from '@tiptap/pm/model';
import type { Editor } from '@tiptap/core';
import { TextSelection } from '@tiptap/pm/state';
import {
	cancelImprovement,
	improveParagraph,
	improveSelection,
	onImproveStream,
	type DiffResult
} from '$lib/api';
import { aiStore, type LLMState } from '$lib/stores/aiStore.svelte';
import { documentStore } from '$lib/stores/documentStore.svelte';
import {
	isOpen,
	reviewStore,
	type DiffItem,
	type ImprovementMode,
	type Review,
	type ReviewKind
} from '$lib/stores/reviewStore.svelte';
import { errorText, toastStore } from '$lib/stores/toastStore.svelte';
import { versionHistoryStore } from '$lib/stores/versionHistoryStore.svelte';
import {
	applyDiffForReview,
	clearReviewDecorations,
	diffPluginKey,
	updateReviewDecorations
} from './diffDecorations';

export type { LLMState };
export type ImproveScope = 'paragraph' | 'selection';

export interface ImproveOptions {
	scope?: ImproveScope;
	mode?: ImprovementMode;
	kind?: ReviewKind;
	llmState?: LLMState;
}

export interface TextblockRef {
	/** Blok düğümünün konumu */
	pos: number;
	/** Blok içeriğinin başlangıcı (pos + 1) */
	from: number;
	text: string;
	/** Blok içeriğinin belge konumu cinsinden boyutu (satır sonu, görsel gibi düğümler dâhil) */
	size: number;
}

export interface ParagraphRef {
	id: string;
	text: string;
	pos: number;
}

// --- Akış (streaming) önizlemesi -------------------------------------------------

let streamListener: Promise<void> | null = null;
let activeTasks = 0;

function ensureStreamListener(): Promise<void> {
	if (!streamListener) {
		streamListener = (async () => {
			try {
				await onImproveStream((p) => {
					if (aiStore.processing) aiStore.streamText = p.text;
				});
			} catch {
				// Tauri dışında (tarayıcı) olay sistemi yok; sonraki istekte yeniden denenir.
				streamListener = null;
			}
		})();
	}
	return streamListener;
}

/** Bir AI işini `aiStore.processing` + akış önizlemesi eşliğinde çalıştırır. */
export async function withAiTask<T>(task: () => Promise<T>): Promise<T> {
	await ensureStreamListener();
	activeTasks++;
	aiStore.processing = true;
	aiStore.streamText = '';
	try {
		return await task();
	} finally {
		activeTasks--;
		if (activeTasks <= 0) {
			activeTasks = 0;
			aiStore.processing = false;
			aiStore.streamText = '';
		}
	}
}

export function cancelActiveImprovement() {
	cancelImprovement().catch(() => {});
}

// --- Belge içinde blok bulma -----------------------------------------------------

export function findTextblockAtPos(editor: Editor, paragraphPos: number): TextblockRef | null {
	const { doc } = editor.view.state;
	if (paragraphPos < 0 || paragraphPos > doc.content.size) return null;
	const node = doc.nodeAt(paragraphPos);
	if (node?.isTextblock) {
		return {
			pos: paragraphPos,
			from: paragraphPos + 1,
			text: node.textContent,
			size: node.content.size
		};
	}
	return null;
}

export function findTextblockByText(
	editor: Editor,
	originalText: string,
	hintPos?: number
): TextblockRef | null {
	let best: TextblockRef | null = null;
	let bestDist = Infinity;
	const wanted = originalText.trim();

	editor.view.state.doc.descendants((node, pos) => {
		if (!node.isTextblock) return;
		const text = node.textContent;
		if (text === originalText || text.trim() === wanted) {
			const dist = hintPos !== undefined ? Math.abs(pos - hintPos) : 0;
			if (dist < bestDist) {
				bestDist = dist;
				best = { from: pos + 1, pos, text, size: node.content.size };
			}
		}
	});

	return best;
}

/** `fragment` metnini içeren, hintPos'a en yakın bloktaki aralığı bulur (tarz önerileri için). */
function findFragmentRange(
	editor: Editor,
	fragment: string,
	hintPos: number
): { from: number; to: number } | null {
	if (!fragment) return null;
	let best: { from: number; to: number } | null = null;
	let bestDist = Infinity;

	editor.view.state.doc.descendants((node, pos) => {
		if (!node.isTextblock) return;
		// Satır içi düğümler (dipnot, satır sonu) bir karakter yer tutar; konum kaymaz.
		const idx = node.textBetween(0, node.content.size, undefined, '\uFFFC').indexOf(fragment);
		if (idx < 0) return;
		const dist = Math.abs(pos - hintPos);
		if (dist < bestDist) {
			bestDist = dist;
			best = { from: pos + 1 + idx, to: pos + 1 + idx + fragment.length };
		}
	});

	return best;
}

/**
 * Tarz kuralının bulduğu sözün paragraftaki yeri. Arka uçtaki kuralla aynı sınırlar aranır
 * (src-tauri/src/tarz.rs, kalibi_bul): söz harfle başlıyorsa önünde harf olmamalı; birden çok
 * kelimelik sözün ardında da harf olmamalı. Böylece "Neve benzeri … ve benzeri" paragrafında
 * ilk düz geçiş değil, kuralın bulduğu yer değişir.
 */
export function findPhraseRange(
	editor: Editor,
	paragraphPos: number,
	phrase: string
): { from: number; to: number } | null {
	const node = editor.view.state.doc.nodeAt(paragraphPos);
	if (!node?.isTextblock || !phrase) return null;
	const text = node.textBetween(0, node.content.size, undefined, '\uFFFC');
	const harf = (c: string | undefined) => !!c && /\p{L}/u.test(c);
	const cokKelimeli = /\s/.test(phrase);
	const karakterler = [...phrase];
	for (let i = text.indexOf(phrase); i >= 0; i = text.indexOf(phrase, i + 1)) {
		const once = i > 0 ? [...text.slice(0, i)].pop() : undefined;
		const sonra = [...text.slice(i + phrase.length)][0];
		if (harf(karakterler[0]) && harf(once)) continue;
		if (cokKelimeli && harf(karakterler[karakterler.length - 1]) && harf(sonra)) continue;
		return { from: paragraphPos + 1 + i, to: paragraphPos + 1 + i + phrase.length };
	}
	return null;
}

export function collectParagraphs(editor: Editor, minLength = 10): ParagraphRef[] {
	const paragraphs: ParagraphRef[] = [];
	editor.view.state.doc.descendants((node, pos) => {
		if (node.isTextblock) {
			const text = node.textContent.trim();
			if (text.length >= minLength) {
				paragraphs.push({ id: `p-${pos}`, text, pos });
			}
		}
	});
	return paragraphs;
}

// --- İyileştirme istekleri -------------------------------------------------------

function guardLLM(llmState?: LLMState): boolean {
	if (!llmState || llmState === 'ready') return true;
	if (llmState === 'loading') {
		toastStore.warning('AI sunucusu yükleniyor, lütfen bekleyin...');
	} else {
		toastStore.error('AI sunucusu çalışmıyor. Ayarlardan başlatın.');
	}
	return false;
}

/** Dil bilgisi bulgusunu, yalnızca ilgili kelimeleri kapsayan öneri kartına çevirir. */
export function addGrammarReview(
	editor: Editor,
	range: { from: number; to: number },
	finding: { asil: string; oneri: string; aciklama: string }
): string | null {
	const { doc } = editor.view.state;
	// Denetim sürerken metin değiştiyse ya da araya satır sonu girdiyse atla.
	if (range.from < 0 || range.to > doc.content.size || range.from >= range.to) return null;
	if (doc.textBetween(range.from, range.to, ' ') !== finding.asil) return null;
	const $from = doc.resolve(range.from);
	if ($from.depth === 0) return null;
	const paragraphPos = $from.before($from.depth);
	return addReviewFromResult(
		editor,
		{
			paragraphId: `p-${paragraphPos}`,
			original: finding.asil,
			improved: finding.oneri,
			summary: finding.aciklama,
			diffs: [
				{ type: 'delete', text: finding.asil },
				{ type: 'insert', text: finding.oneri }
			]
		},
		{ paragraphPos, kind: 'grammar', selectionFrom: range.from, selectionTo: range.to }
	);
}

function hasChanges(result: DiffResult | null | undefined): result is DiffResult {
	return !!result?.diffs?.some((d) => d.type !== 'equal');
}

interface ReviewTarget {
	paragraphPos: number;
	mode?: ImprovementMode;
	kind?: ReviewKind;
	selectionFrom?: number;
	selectionTo?: number;
}

/** AI sonucunu öneri kartına + editör içi diff dekorasyonuna çevirir. */
function addReviewFromResult(editor: Editor, result: DiffResult, target: ReviewTarget): string {
	const diffs: DiffItem[] = result.diffs.map((d) => ({ type: d.type, text: d.text }));
	const reviewId = reviewStore.addReview({
		paragraphId: result.paragraphId,
		paragraphPos: target.paragraphPos,
		selectionFrom: target.selectionFrom,
		selectionTo: target.selectionTo,
		summary: result.summary,
		original: result.original,
		improved: result.improved,
		diffs,
		mode: target.mode,
		kind: target.kind,
		changeType: result.changeType,
		ruleName: result.ruleName
	});

	// Seçim önerilerinde diff seçimin başından, paragraf önerilerinde blok başından hizalanır.
	let from: number | null = target.selectionFrom ?? null;
	if (from === null) {
		const block = findTextblockAtPos(editor, target.paragraphPos);
		// Paragraf önerisi kırpılmış metne göre hesaplanır: baştaki boşlukları atla.
		if (block) from = block.from + (block.text.length - block.text.trimStart().length);
	}
	if (from !== null) {
		applyDiffForReview(
			editor,
			reviewId,
			result.paragraphId,
			from,
			reviewStore.get(reviewId)!.diffs
		);
	}

	return reviewId;
}

export async function requestImprovement(
	editor: Editor,
	options: ImproveOptions = {}
): Promise<string | null> {
	const { scope = 'paragraph', mode = 'fix', kind = 'improvement', llmState } = options;
	if (!guardLLM(llmState)) return null;
	if (aiStore.processing) return null;

	const { state } = editor.view;
	const plotSummary = documentStore.plotSummary;
	const $from = state.selection.$from;

	let request: () => Promise<DiffResult>;
	let target: ReviewTarget;

	if (scope === 'selection') {
		const { from, to, empty } = state.selection;
		if (empty || to - from < 3) {
			toastStore.warning('Lütfen iyileştirilecek metni seçin.');
			return null;
		}
		const text = state.doc.textBetween(from, to, ' ');
		target = {
			paragraphPos: $from.depth > 0 ? $from.before($from.depth) : 0,
			mode,
			kind,
			selectionFrom: from,
			selectionTo: to
		};
		request = () => improveSelection(`sel-${from}`, text, plotSummary, mode);
	} else {
		const node = $from.parent;
		if (!node.isTextblock || node.textContent.trim().length < 3) {
			toastStore.warning('İmleci bir paragrafın içine yerleştirin.');
			return null;
		}
		const paragraphPos = $from.before($from.depth);
		const text = node.textContent.trim();
		target = { paragraphPos, mode, kind };
		request = () => improveParagraph(`p-${paragraphPos}`, text, plotSummary, mode);
	}

	try {
		const result = await withAiTask(request);
		if (editor.isDestroyed) return null;
		if (!hasChanges(result)) {
			toastStore.info('Bu metinde düzeltme önerilmedi.');
			return null;
		}
		return addReviewFromResult(editor, result, target);
	} catch (err) {
		const msg = errorText(err);
		if (msg.includes('timeout') || msg.includes('bağlanılamadı')) {
			toastStore.error(
				'AI yanıt vermedi. Paragrafı kısaltmayı veya modeli kontrol etmeyi deneyin.'
			);
		} else if (msg.includes('iptal')) {
			toastStore.info('AI işlemi iptal edildi.');
		} else {
			toastStore.error('AI iyileştirme hatası: ' + msg);
		}
		return null;
	}
}

/** İmleci verilen paragrafa taşıyıp o paragraf için iyileştirme ister. */
export function requestImprovementAt(
	editor: Editor,
	paragraphPos: number,
	options: Omit<ImproveOptions, 'scope'> = {}
): Promise<string | null> {
	const { state } = editor.view;
	const inside = Math.min(paragraphPos + 1, state.doc.content.size);
	editor.view.dispatch(state.tr.setSelection(TextSelection.near(state.doc.resolve(inside))));
	return requestImprovement(editor, { ...options, scope: 'paragraph' });
}

/**
 * Toplu taramada tek paragrafı işler. Öneri eklendiyse true döner.
 * Hatalar çağırana fırlatılır.
 */
export async function scanParagraph(
	editor: Editor,
	para: ParagraphRef,
	mode: ImprovementMode
): Promise<boolean> {
	aiStore.streamText = '';
	const result = await improveParagraph(para.id, para.text, documentStore.plotSummary, mode);
	if (editor.isDestroyed || !hasChanges(result)) return false;
	if (reviewStore.reviews.some((r) => r.original === para.text && r.status === 'pending')) {
		return false;
	}
	// Tarama sürerken belge değişmiş olabilir: paragrafı metninden yeniden bul.
	const block = findTextblockByText(editor, para.text, para.pos);
	if (!block) return false;
	addReviewFromResult(editor, result, { paragraphPos: block.pos, mode });
	return true;
}

// --- Öneri kararları -------------------------------------------------------------

/** Öneri eklendikten sonraki belge değişikliklerine göre eşlenmiş diff başlangıcı. */
function mappedDiffFrom(editor: Editor, reviewId: string): number | null {
	return diffPluginKey.getState(editor.view.state)?.ranges.get(reviewId)?.from ?? null;
}

/** Önerinin belgedeki güncel hedef aralığını bulur. */
function locateReview(editor: Editor, review: Review): { from: number; to: number } | null {
	const { doc } = editor.view.state;

	if (review.kind === 'style') {
		// Tarz kuralı: söz, kelime sınırlarına bakılarak en yakın paragrafta aranır. Aynı
		// paragraftaki başka bir kart onaylanıp konumlar kaydıysa da doğru yer bulunur.
		let best: { from: number; to: number } | null = null;
		let bestDist = Infinity;
		doc.descendants((node, pos) => {
			if (!node.isTextblock) return;
			const dist = Math.abs(pos - review.paragraphPos);
			if (dist >= bestDist) return;
			const yer = findPhraseRange(editor, pos, review.original);
			if (yer) {
				best = yer;
				bestDist = dist;
			}
		});
		return best;
	}

	if (review.selectionFrom !== undefined && review.selectionTo !== undefined) {
		const from = mappedDiffFrom(editor, review.id) ?? review.selectionFrom;
		const to = from + (review.selectionTo - review.selectionFrom);
		if (to > doc.content.size) return null;
		// Öneri geldikten sonra seçili metin değiştiyse yanlış yerin üzerine yazma.
		if (doc.textBetween(from, to, ' ') !== review.original) return null;
		return { from, to };
	}

	const block = findTextblockByText(editor, review.original, review.paragraphPos);
	// Bloğun tüm içeriği değişir: metin uzunluğu değil düğüm boyutu kullanılır, yoksa
	// satır sonu ya da görsel içeren paragrafta eski metnin kuyruğu yerinde kalır.
	if (block) return { from: block.from, to: block.from + block.size };
	return findFragmentRange(editor, review.original, review.paragraphPos);
}

/**
 * Eski ve yeni metnin ortak başı ile sonu dışında kalan, gerçekten değişen bölüm.
 * Yalnızca bu bölüm değiştirilince çevredeki biçim, yorum işareti ve dipnot korunur.
 */
function degisenBolum(eski: string, yeni: string): { bas: number; son: number; metin: string } {
	const enCok = Math.min(eski.length, yeni.length);
	let bas = 0;
	while (bas < enCok && eski[bas] === yeni[bas]) bas++;
	let son = 0;
	while (son < enCok - bas && eski[eski.length - 1 - son] === yeni[yeni.length - 1 - son]) son++;
	// Vekil çiftleri (emoji) ortadan bölme.
	const vekil = (c: string | undefined) => !!c && c >= '\uD800' && c <= '\uDFFF';
	if (bas > 0 && vekil(eski[bas - 1]) && vekil(eski[bas])) bas--;
	if (son > 0 && vekil(eski[eski.length - son]) && vekil(eski[eski.length - son - 1])) son--;
	return { bas, son: eski.length - son, metin: yeni.slice(bas, yeni.length - son) };
}

/** Aralıktaki metin karakterleri ve her birinin belge konumu; metin olmayan düğümler atlanır. */
function metinKonumlari(
	doc: PMNode,
	from: number,
	to: number
): { duz: string; konumlar: number[] } {
	let duz = '';
	const konumlar: number[] = [];
	doc.nodesBetween(from, to, (node, pos) => {
		if (!node.isText || !node.text) return;
		const bas = Math.max(from, pos);
		const son = Math.min(to, pos + node.text.length);
		for (let p = bas; p < son; p++) konumlar.push(p);
		if (son > bas) duz += node.text.slice(bas - pos, son - pos);
	});
	return { duz, konumlar };
}

/** Metni belgeye uygular, öneriyi onaylı işaretler ve geçmişe ekler. */
function applyReview(editor: Editor, review: Review, improvedText: string): boolean {
	// Tutarlılık uyarıları yalnızca bilgilendirir; metni değiştirmez.
	if (review.kind !== 'consistency') {
		const range = locateReview(editor, review);
		if (!range) {
			toastStore.warning('Paragraf bulunamadı; metin değiştirilmiş olabilir.');
			return false;
		}
		const { state } = editor.view;
		// Aralıktaki metin (dipnot, satır sonu gibi düğümler atlanarak) önerinin aslını
		// içeriyorsa yalnızca değişen karakterler yazılır: geri kalanın biçimi (kalın, italik),
		// yorum işareti ve aradaki dipnotlar yerinde kalır.
		const { duz, konumlar } = metinKonumlari(state.doc, range.from, range.to);
		const kayma = review.original ? duz.indexOf(review.original) : -1;
		if (kayma < 0 && review.kind === 'style') {
			// Tarz kuralı paragrafın içindeki bir sözü hedefler; söz artık yoksa paragrafın
			// tamamı öneriyle değiştirilmez.
			toastStore.warning('Söz metinde bulunamadı; metin değiştirilmiş olabilir.');
			return false;
		}
		clearReviewDecorations(editor, review.id);
		let tr = state.tr;
		if (kayma >= 0) {
			const d = degisenBolum(review.original, improvedText);
			const sil = konumlar.slice(kayma + d.bas, kayma + d.son);
			if (sil.length === 0) {
				// Yalnızca ekleme: önceki karakterin hemen ardına (dipnot işaretinden önce).
				const sira = kayma + d.bas;
				const yer =
					sira > 0 ? konumlar[sira - 1] + 1 : konumlar.length > 0 ? konumlar[0] : range.from;
				if (d.metin) tr = tr.insertText(d.metin, yer);
			}
			// Silinecek karakterler ardışık koşular hâlinde, sondan başa işlenir; ilk koşu yeni
			// metinle değişir, ötekiler silinir. Koşuların arasındaki düğümlere dokunulmaz.
			for (let son = sil.length; son > 0;) {
				let bas = son - 1;
				while (bas > 0 && sil[bas - 1] === sil[bas] - 1) bas--;
				tr =
					bas === 0 && d.metin
						? tr.insertText(d.metin, sil[0], sil[son - 1] + 1)
						: tr.delete(sil[bas], sil[son - 1] + 1);
				son = bas;
			}
		} else if (improvedText) {
			tr =
				review.kind === 'grammar'
					? tr.insertText(improvedText, range.from, range.to)
					: tr.replaceWith(range.from, range.to, state.schema.text(improvedText));
		} else {
			tr = tr.delete(range.from, range.to);
		}
		editor.view.dispatch(tr);
		versionHistoryStore.addEntry({
			paragraphId: review.paragraphId,
			original: review.original,
			improved: improvedText,
			summary: review.summary,
			mode: review.mode
		});
	}

	reviewStore.acceptReview(review.id);
	return true;
}

export function acceptReview(editor: Editor, reviewId: string): boolean {
	const review = reviewStore.get(reviewId);
	if (!review || !isOpen(review)) return false;

	const improvedText =
		review.status === 'partial' ? reviewStore.buildPartialImproved(review) : review.improved;
	return applyReview(editor, review, improvedText);
}

/** Tek bir diff parçasını onaylar/reddeder; hepsi karara bağlanınca öneriyi sonuçlandırır. */
export function decideDiffItem(
	editor: Editor,
	reviewId: string,
	diffIndex: number,
	accept: boolean
) {
	const review = reviewStore.get(reviewId);
	if (!review || !isOpen(review)) return;

	if (accept) reviewStore.acceptDiffItem(reviewId, diffIndex);
	else reviewStore.rejectDiffItem(reviewId, diffIndex);

	if (review.status === 'accepted') {
		// Tüm parçalar tek tek onaylandı: metni uygula.
		if (!applyReview(editor, review, review.improved)) review.status = 'partial';
	} else if (review.status === 'rejected') {
		clearReviewDecorations(editor, reviewId);
	} else {
		updateGranularDecorations(editor, reviewId);
	}
}

export function rejectReview(editor: Editor, reviewId: string) {
	clearReviewDecorations(editor, reviewId);
	reviewStore.rejectReview(reviewId);
}

export function acceptAllPending(editor: Editor) {
	const pending = [...reviewStore.pendingReviews];
	let applied = 0;
	for (const r of pending) {
		if (acceptReview(editor, r.id)) applied++;
	}
	if (applied === pending.length) {
		toastStore.success(`${applied} öneri onaylandı.`);
	} else {
		toastStore.warning(
			`${applied} öneri onaylandı, ${pending.length - applied} öneri uygulanamadı.`
		);
	}
}

export function rejectAllPending(editor: Editor) {
	const pending = [...reviewStore.pendingReviews];
	for (const r of pending) {
		rejectReview(editor, r.id);
	}
	toastStore.info(`${pending.length} öneri reddedildi.`);
}

function reviewAnchor(editor: Editor, reviewId: string): TextblockRef | null {
	const review = reviewStore.get(reviewId);
	if (!review) return null;
	// Önce belge değişikliklerine göre eşlenmiş yer: önceki önerileri onaylamak
	// sonrakilerin kayıtlı konumunu kaydırır.
	const eslenmis = mappedDiffFrom(editor, reviewId);
	if (eslenmis !== null) {
		const { doc } = editor.view.state;
		const $pos = doc.resolve(Math.max(0, Math.min(eslenmis, doc.content.size)));
		if ($pos.depth > 0 && $pos.parent.isTextblock) {
			const blok = findTextblockAtPos(editor, $pos.before($pos.depth));
			if (blok) return blok;
		}
	}
	return (
		findTextblockByText(editor, review.original, review.paragraphPos) ??
		findTextblockAtPos(editor, review.paragraphPos)
	);
}

export function scrollToReview(editor: Editor, reviewId: string) {
	if (!reviewStore.get(reviewId)) return;

	reviewStore.setActiveReview(reviewId);
	const block = reviewAnchor(editor, reviewId);
	if (!block) return;

	const dom = editor.view.nodeDOM(block.pos);
	const el = dom instanceof HTMLElement ? dom : (dom?.parentElement ?? null);

	el?.scrollIntoView({ behavior: 'smooth', block: 'center' });
	el?.classList.add('review-highlight-pulse');
	setTimeout(() => el?.classList.remove('review-highlight-pulse'), 1500);
}

/** Tekil diff kararı sonrası editördeki dekorasyonları öneriyle eşitler. */
export function updateGranularDecorations(editor: Editor, reviewId: string) {
	const review = reviewStore.get(reviewId);
	if (!review) return;

	const from =
		mappedDiffFrom(editor, reviewId) ??
		review.selectionFrom ??
		findTextblockByText(editor, review.original, review.paragraphPos)?.from ??
		null;
	if (from === null) return;

	updateReviewDecorations(editor, {
		reviewId,
		paragraphId: review.paragraphId,
		diffs: review.diffs,
		from,
		to: from
	});
}
