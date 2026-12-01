import { Extension, type Extensions } from '@tiptap/core';
import StarterKit from '@tiptap/starter-kit';
import Placeholder from '@tiptap/extension-placeholder';
import Underline from '@tiptap/extension-underline';
import TextAlign from '@tiptap/extension-text-align';
import Highlight from '@tiptap/extension-highlight';
import TaskList from '@tiptap/extension-task-list';
import TaskItem from '@tiptap/extension-task-item';
import Link from '@tiptap/extension-link';
import Subscript from '@tiptap/extension-subscript';
import Superscript from '@tiptap/extension-superscript';
import Image from '@tiptap/extension-image';
import Table from '@tiptap/extension-table';
import TableRow from '@tiptap/extension-table-row';
import TableHeader from '@tiptap/extension-table-header';
import TableCell from '@tiptap/extension-table-cell';
import Color from '@tiptap/extension-color';
import TextStyle from '@tiptap/extension-text-style';
import CharacterCount from '@tiptap/extension-character-count';
import { CommentMark, addCommentFromSelection } from './commentMark';
import { createDiffPlugin } from './diffDecorations';
import { createSpellcheckPlugin } from './spellcheckPlugin';

/**
 * Katip'e özgü eklentiler ve kısayollar.
 * Ctrl+Shift+S uygulamada "Farklı kaydet" olduğundan üstü çizili Ctrl+Shift+X'e taşınır.
 */
const KatipExtension = Extension.create({
	name: 'katip',
	priority: 1000,

	addProseMirrorPlugins() {
		return [createDiffPlugin(), createSpellcheckPlugin()];
	},

	addKeyboardShortcuts() {
		const toggleStrike = () => this.editor.commands.toggleStrike();
		const addComment = () => addCommentFromSelection(this.editor);
		return {
			'Mod-Shift-x': toggleStrike,
			'Mod-Shift-X': toggleStrike,
			'Mod-Alt-c': addComment,
			'Mod-Alt-C': addComment
		};
	}
});

export function createExtensions(): Extensions {
	return [
		StarterKit,
		Placeholder.configure({ placeholder: 'Yazmaya başlayın...' }),
		Underline,
		TextAlign.configure({ types: ['heading', 'paragraph'] }),
		Highlight,
		TaskList,
		TaskItem.configure({ nested: true }),
		Link.configure({ openOnClick: false, autolink: true }),
		Subscript,
		Superscript,
		CommentMark,
		Image,
		Table.configure({ resizable: true }),
		TableRow,
		TableHeader,
		TableCell,
		TextStyle,
		Color,
		CharacterCount,
		KatipExtension
	];
}

export const WELCOME_CONTENT = `
<h2>Katip'e Hoş Geldiniz</h2>
<p>Bu bir profesyonel Türkçe metin düzenleyicisidir. Paragraflarınızı AI ile iyileştirebilirsiniz.</p>
<p>Herhangi bir paragrafın üzerine gelin ve "İyileştir" butonuna tıklayın. AI, paragrafınızı analiz edecek ve düzeltme önerilerini sağ panelde gösterecektir.</p>
<p>Önerileri onaylayabilir veya reddedebilirsiniz. Verileriniz cihazınızdan çıkmaz.</p>
`;
