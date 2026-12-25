import type { Editor } from '@tiptap/core';
import type { Node as PMNode } from '@tiptap/pm/model';
import { Plugin, PluginKey } from '@tiptap/pm/state';
import { Decoration, DecorationSet, type EditorView } from '@tiptap/pm/view';
import { dilYazimDenetle, YAZIM_SORGU_SINIRI } from '$lib/api/dil';
import { isReady, kararlariSor, tokenize, yanlisMi } from './spellChecker';

export const spellPluginKey = new PluginKey<DecorationSet>('spellcheck');

const DEBOUNCE_MS = 400;

function buildSpellDecorations(doc: PMNode): DecorationSet {
	if (!isReady()) return DecorationSet.empty;

	const decorations: Decoration[] = [];

	doc.descendants((node, pos) => {
		if (!node.isTextblock) return;

		// Satır içi düğümler (dipnot, satır sonu) bir karakter yer tutar; konumlar kaymaz.
		const text = node.textBetween(0, node.content.size, undefined, '\uFFFC');
		if (!text.trim()) return;

		// Yabancı dil olarak işaretlenmiş sözler denetlenmez.
		const yabanci: [number, number][] = [];
		node.forEach((child, offset) => {
			if (child.marks.some((m) => m.type.name === 'yabanci')) {
				yabanci.push([offset, offset + child.nodeSize]);
			}
		});

		const blockStart = pos + 1;
		for (const token of tokenize(text)) {
			if (yabanci.some(([from, to]) => token.from < to && token.to > from)) continue;
			if (token.ek) continue;
			if (yanlisMi(token.word)) {
				decorations.push(
					Decoration.inline(blockStart + token.from, blockStart + token.to, {
						class: 'spell-error',
						nodeName: 'span'
					})
				);
			}
		}
	});

	return DecorationSet.create(doc, decorations);
}

/** Yazım dekorasyonlarını baştan hesaplatır (sözlük yüklendiğinde / kelime eklendiğinde). */
export function refreshSpellcheck(editor: Editor) {
	if (editor.isDestroyed) return;
	editor.view.dispatch(editor.view.state.tr.setMeta(spellPluginKey, { forceUpdate: true }));
}

export function createSpellcheckPlugin() {
	let debounceTimer: ReturnType<typeof setTimeout> | null = null;
	let soruluyor = false;

	// İşaretler hesaplanırken sıraya alınan kelimelerin kararını sorar; yanıt gelince işaretler
	// yeniden hesaplanır. Uzun metinde sıra birkaç çağrıda boşalır: her yanıtın ardından gelen
	// güncelleme sıradakileri sorar.
	function kararlariDenetle(view: EditorView) {
		if (soruluyor) return;
		soruluyor = true;
		void kararlariSor(dilYazimDenetle, YAZIM_SORGU_SINIRI)
			.then((degisti) => {
				soruluyor = false;
				if (!degisti || view.isDestroyed) return;
				view.dispatch(view.state.tr.setMeta(spellPluginKey, { forceUpdate: true }));
			})
			.catch(() => {
				soruluyor = false;
			});
	}

	return new Plugin<DecorationSet>({
		key: spellPluginKey,
		state: {
			init(_, state) {
				return buildSpellDecorations(state.doc);
			},
			apply(tr, decorationSet, _oldState, newState) {
				if (tr.getMeta(spellPluginKey)?.forceUpdate) {
					return buildSpellDecorations(newState.doc);
				}
				if (!tr.docChanged) {
					return decorationSet;
				}
				return decorationSet.map(tr.mapping, tr.doc);
			}
		},
		view(ilk) {
			kararlariDenetle(ilk);
			return {
				update(view: EditorView, prevState) {
					kararlariDenetle(view);
					if (!view.state.doc.eq(prevState.doc)) {
						if (debounceTimer) clearTimeout(debounceTimer);
						debounceTimer = setTimeout(() => {
							if (view.isDestroyed) return;
							view.dispatch(view.state.tr.setMeta(spellPluginKey, { forceUpdate: true }));
						}, DEBOUNCE_MS);
					}
				},
				destroy() {
					if (debounceTimer) clearTimeout(debounceTimer);
				}
			};
		},
		props: {
			decorations(state) {
				return spellPluginKey.getState(state);
			}
		}
	});
}
