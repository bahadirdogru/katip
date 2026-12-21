import type { Editor } from '@tiptap/core';
import type { Node as PMNode } from '@tiptap/pm/model';
import { Plugin, PluginKey } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import type { DiffItem } from '$lib/stores/reviewStore.svelte';

export interface DiffRange {
	reviewId: string;
	paragraphId: string;
	diffs: DiffItem[];
	from: number;
	to: number;
}

interface DiffPluginState {
	ranges: Map<string, DiffRange>;
	decorationSet: DecorationSet;
}

type DiffMeta =
	| { clearAll: true }
	| { clearReviewId: string }
	| { addRange: DiffRange }
	| { updateRange: DiffRange }
	| { toplu: DiffMeta[] };

export const diffPluginKey = new PluginKey<DiffPluginState>('diffDecorations');

/**
 * `from` konumundan başlayarak bloktaki her metin karakterinin belge konumunu verir;
 * son öge blok sonudur. Fark parçaları düz metin ofsetiyle sayılır, oysa satır sonu ya da
 * görsel gibi düğümler belgede yer kaplar: bu eşleme olmadan vurgu onlardan sonra kayar.
 */
function charPositions(doc: PMNode, from: number): number[] {
	if (from < 0 || from > doc.content.size) return [];
	const resolved = doc.resolve(from);
	const parent = resolved.parent;
	if (!parent.isTextblock) return [];
	const start = resolved.start();
	const out: number[] = [];
	parent.forEach((child, offset) => {
		if (!child.isText || !child.text) return;
		for (let i = 0; i < child.text.length; i++) {
			const p = start + offset + i;
			if (p >= from) out.push(p);
		}
	});
	out.push(start + parent.content.size);
	return out;
}

function rebuildDecorationSet(doc: PMNode, ranges: Map<string, DiffRange>): DecorationSet {
	const decorations: Decoration[] = [];
	const docSize = doc.content.size;

	for (const range of ranges.values()) {
		const chars = charPositions(doc, range.from);
		const last = chars.length - 1;
		/** i. metin karakterinin belge konumu (blok dışına taşarsa doğrusal sürdürülür). */
		const at = (i: number): number =>
			last < 0 ? range.from + i : i <= last ? chars[i] : chars[last] + (i - last);

		let index = 0;
		for (const diff of range.diffs) {
			if (diff.type === 'equal') {
				index += diff.text.length;
			} else if (diff.type === 'delete') {
				const length = diff.text.length;
				const pos = at(index);
				const end = length > 0 ? at(index + length - 1) + 1 : pos;
				if (!diff.rejected && end <= docSize && end > pos) {
					decorations.push(
						Decoration.inline(pos, end, {
							class: 'diff-delete',
							'data-review-id': range.reviewId
						})
					);
				}
				index += length;
			} else if (diff.type === 'insert' && !diff.rejected && at(index) <= docSize) {
				const text = diff.text;
				const pos = at(index);
				decorations.push(
					Decoration.widget(pos, () => {
						const span = document.createElement('span');
						span.className = 'diff-insert-widget';
						span.textContent = text;
						span.dataset.reviewId = range.reviewId;
						return span;
					})
				);
			}
		}
	}

	return DecorationSet.create(doc, decorations);
}

export function createDiffPlugin() {
	return new Plugin<DiffPluginState>({
		key: diffPluginKey,
		state: {
			init(): DiffPluginState {
				return { ranges: new Map(), decorationSet: DecorationSet.empty };
			},
			apply(tr, pluginState): DiffPluginState {
				const meta = tr.getMeta(diffPluginKey) as DiffMeta | undefined;
				if (!meta) {
					if (!tr.docChanged) return pluginState;
					const mapped = new Map<string, DiffRange>();
					for (const [id, range] of pluginState.ranges) {
						mapped.set(id, { ...range, from: tr.mapping.map(range.from) });
					}
					return { ranges: mapped, decorationSet: rebuildDecorationSet(tr.doc, mapped) };
				}

				if ('clearAll' in meta) {
					return { ranges: new Map(), decorationSet: DecorationSet.empty };
				}

				let ranges = new Map(pluginState.ranges);
				const uygula = (m: DiffMeta) => {
					if ('toplu' in m) m.toplu.forEach(uygula);
					else if ('clearAll' in m) ranges = new Map();
					else if ('clearReviewId' in m) ranges.delete(m.clearReviewId);
					else {
						const range = 'addRange' in m ? m.addRange : m.updateRange;
						ranges.set(range.reviewId, range);
					}
				};
				uygula(meta);
				return { ranges, decorationSet: rebuildDecorationSet(tr.doc, ranges) };
			}
		},
		props: {
			decorations(state) {
				return diffPluginKey.getState(state)?.decorationSet;
			}
		}
	});
}

/** `topluDiff` sürerken biriken değişiklikler; tek işlemde uygulanır. */
let kuyruk: DiffMeta[] | null = null;

function dispatchMeta(editor: Editor, meta: DiffMeta) {
	if (kuyruk) {
		kuyruk.push(meta);
		return;
	}
	editor.view.dispatch(editor.view.state.tr.setMeta(diffPluginKey, meta));
}

/**
 * `is` içindeki dekorasyon değişikliklerini tek işlemde uygular. Yüzlerce öneri tek tek
 * eklenirse her biri bütün dekorasyonları baştan kurar; uzun belgede arayüz donar.
 * `is` içinde dekorasyon durumu okunmamalıdır (değişiklikler sonda uygulanır).
 */
export function topluDiff(editor: Editor, is: () => void): void {
	if (kuyruk) {
		is();
		return;
	}
	kuyruk = [];
	try {
		is();
	} finally {
		const toplu = kuyruk;
		kuyruk = null;
		if (toplu.length > 0 && !editor.isDestroyed) dispatchMeta(editor, { toplu });
	}
}

export function applyDiffForReview(
	editor: Editor,
	reviewId: string,
	paragraphId: string,
	paragraphFrom: number,
	diffs: DiffItem[]
) {
	dispatchMeta(editor, {
		addRange: { reviewId, paragraphId, diffs, from: paragraphFrom, to: paragraphFrom }
	});
}

/** reviewId verilmezse tüm diff dekorasyonlarını temizler. */
export function clearReviewDecorations(editor: Editor, reviewId?: string) {
	dispatchMeta(editor, reviewId ? { clearReviewId: reviewId } : { clearAll: true });
}

export function updateReviewDecorations(editor: Editor, range: DiffRange) {
	dispatchMeta(editor, { updateRange: range });
}
