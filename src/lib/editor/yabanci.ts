// Yabancı dildeki söz: <span lang="en" class="yabanci">. Yazım denetimi bu sözlere
// bakmaz; Word'e dil bilgisiyle, InDesign'a "Yabancı" karakter stiliyle aktarılır.
import { Mark, mergeAttributes, type Editor } from '@tiptap/core';

export const YABANCI_DILLER: { kod: string; ad: string }[] = [
	{ kod: 'en', ad: 'İngilizce' },
	{ kod: 'fr', ad: 'Fransızca' },
	{ kod: 'de', ad: 'Almanca' },
	{ kod: 'ar', ad: 'Arapça' },
	{ kod: 'fa', ad: 'Farsça' },
	{ kod: 'ota', ad: 'Osmanlıca' },
	{ kod: 'la', ad: 'Latince' },
	{ kod: 'el', ad: 'Yunanca' },
	{ kod: 'ru', ad: 'Rusça' },
	{ kod: 'und', ad: 'Başka bir dil' }
];

const KOD = /^[a-z]{2,3}(-[A-Za-z0-9]{2,8})*$/;

export const YabanciMark = Mark.create({
	name: 'yabanci',
	inclusive: false,

	addAttributes() {
		return {
			dil: {
				default: 'und',
				parseHTML: (el) => {
					const [dil, ...kalan] = (el.getAttribute('lang') ?? '').split('-');
					const kod = [dil.toLowerCase(), ...kalan].join('-');
					return KOD.test(kod) ? kod : 'und';
				},
				renderHTML: (attrs) => ({ lang: attrs.dil || 'und' })
			}
		};
	},

	parseHTML() {
		// Yalnızca Katip'in yazdığı biçim: Word'den yapıştırılan metindeki lang="EN-US" gibi
		// çıplak öznitelikler bütün metni yabancı yapmasın.
		return [
			{
				tag: 'span.yabanci[lang]',
				getAttrs: (el) => (/^tr\b/i.test(el.getAttribute('lang') ?? '') ? false : null)
			}
		];
	},

	renderHTML({ HTMLAttributes }) {
		return ['span', mergeAttributes(HTMLAttributes, { class: 'yabanci' }), 0];
	}
});

/** Seçimi (seçim yoksa imlecin altındaki işaretli sözü) verilen dille işaretler. */
export function yabanciIsaretle(editor: Editor, dil: string): boolean {
	if (editor.state.selection.empty && !editor.isActive('yabanci')) return false;
	return editor.chain().focus().extendMarkRange('yabanci').setMark('yabanci', { dil }).run();
}

export function yabanciKaldir(editor: Editor): boolean {
	return editor.chain().focus().extendMarkRange('yabanci').unsetMark('yabanci').run();
}
