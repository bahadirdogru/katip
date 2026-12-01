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
	| { updateRange: DiffRange };

export const diffPluginKey = new PluginKey<DiffPluginState>('diffDecorations');

function rebuildDecorationSet(doc: PMNode, ranges: Map<string, DiffRange>): DecorationSet {
	const decorations: Decoration[] = [];
	const docSize = doc.content.size;

	for (const range of ranges.values()) {
		let pos = range.from;
		for (const diff of range.diffs) {
			if (diff.type === 'equal') {
				pos += diff.text.length;
			} else if (diff.type === 'delete') {
				const end = pos + diff.text.length;
				if (!diff.rejected && end <= docSize) {
					decorations.push(
						Decoration.inline(pos, end, {
							class: 'diff-delete',
							'data-review-id': range.reviewId
						})
					);
				}
				pos = end;
			} else if (diff.type === 'insert' && !diff.rejected && pos <= docSize) {
				const text = diff.text;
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

				const ranges = new Map(pluginState.ranges);
				if ('clearReviewId' in meta) {
					ranges.delete(meta.clearReviewId);
				} else {
					const range = 'addRange' in meta ? meta.addRange : meta.updateRange;
					ranges.set(range.reviewId, range);
				}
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

function dispatchMeta(editor: Editor, meta: DiffMeta) {
	editor.view.dispatch(editor.view.state.tr.setMeta(diffPluginKey, meta));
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
