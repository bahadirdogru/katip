// Dipnot: metnin içinde tek karakterlik bir düğüm; dipnotun metni düğümün özniteliğidir.
// Dosyada <span data-dipnot role="doc-footnote">metin</span> olarak saklanır; editörde
// numarası (CSS sayacı) görünür, metni sayfanın altındaki listede düzenlenir
// (components/Dipnotlar.svelte). Word ve InDesign'a gerçek dipnot olarak aktarılır.
import { Node, mergeAttributes, type Editor } from '@tiptap/core';
import type { Node as PMNode } from '@tiptap/pm/model';
import { dipnotStore } from '$lib/stores/dipnotStore.svelte';

export interface Dipnot {
	/** Düğümün belgedeki konumu */
	pos: number;
	metin: string;
}

/** Belgedeki dipnotlar, metindeki sırasıyla. */
export function dipnotlar(doc: PMNode): Dipnot[] {
	const bulunan: Dipnot[] = [];
	doc.descendants((dugum, pos) => {
		if (dugum.type.name === 'dipnot') bulunan.push({ pos, metin: String(dugum.attrs.metin ?? '') });
	});
	return bulunan;
}

/** İmlecin olduğu yere boş bir dipnot koyar ve metin kutusuna odaklanır. */
export function dipnotEkle(editor: Editor): boolean {
	const { state } = editor;
	const tur = state.schema.nodes.dipnot;
	const $to = state.selection.$to;
	if (!tur || !$to.parent.isTextblock || $to.parent.type.spec.code) return false;
	const pos = state.selection.to;
	editor.view.dispatch(state.tr.insert(pos, tur.create({ metin: '' })));
	dipnotStore.odakla(dipnotlar(editor.state.doc).findIndex((d) => d.pos === pos));
	return true;
}

export function dipnotuGuncelle(editor: Editor, pos: number, metin: string): void {
	const dugum = editor.state.doc.nodeAt(pos);
	if (dugum?.type.name !== 'dipnot' || dugum.attrs.metin === metin) return;
	editor.view.dispatch(editor.state.tr.setNodeMarkup(pos, undefined, { metin }));
}

export function dipnotuSil(editor: Editor, pos: number): void {
	const dugum = editor.state.doc.nodeAt(pos);
	if (dugum?.type.name !== 'dipnot') return;
	editor.view.dispatch(editor.state.tr.delete(pos, pos + dugum.nodeSize));
}

export const DipnotNode = Node.create({
	name: 'dipnot',
	group: 'inline',
	inline: true,
	atom: true,
	selectable: true,
	draggable: false,

	addAttributes() {
		return {
			metin: {
				default: '',
				parseHTML: (el) => el.textContent ?? '',
				// Metin öğenin içeriği olarak yazılır (renderHTML); öznitelik olarak değil.
				renderHTML: () => ({})
			}
		};
	},

	parseHTML() {
		return [{ tag: 'span[data-dipnot]' }];
	},

	renderHTML({ node, HTMLAttributes }) {
		return [
			'span',
			mergeAttributes(HTMLAttributes, {
				'data-dipnot': '',
				role: 'doc-footnote',
				class: 'dipnot'
			}),
			String(node.attrs.metin ?? '')
		];
	},

	// Düz metne çevrilirken (kopyalama, getText) dipnot metne karışmaz.
	renderText() {
		return '';
	},

	addNodeView() {
		return ({ node, getPos, editor }) => {
			const dom = document.createElement('sup');
			dom.className = 'dipnot';
			dom.title = String(node.attrs.metin ?? '') || 'Dipnot (metni sayfanın altında yazın)';
			dom.addEventListener('click', () => {
				const pos = typeof getPos === 'function' ? getPos() : undefined;
				if (pos === undefined) return;
				dipnotStore.odakla(dipnotlar(editor.state.doc).findIndex((d) => d.pos === pos));
			});
			return {
				dom,
				update(yeni) {
					if (yeni.type.name !== 'dipnot') return false;
					dom.title = String(yeni.attrs.metin ?? '') || 'Dipnot (metni sayfanın altında yazın)';
					return true;
				}
			};
		};
	},

	addKeyboardShortcuts() {
		const ekle = () => dipnotEkle(this.editor);
		// Word'deki dipnot kısayolu.
		return { 'Mod-Alt-f': ekle, 'Mod-Alt-F': ekle };
	}
});
