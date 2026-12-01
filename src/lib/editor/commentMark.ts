import { Mark, mergeAttributes, type Editor } from '@tiptap/core';
import { commentStore } from '$lib/stores/commentStore.svelte';

export interface CommentOptions {
	HTMLAttributes: Record<string, unknown>;
}

declare module '@tiptap/core' {
	interface Commands<ReturnType> {
		comment: {
			/** Seçime yorum işareti ekler */
			setComment: (commentId: string) => ReturnType;
			/** Verilen yoruma ait işaretleri kaldırır */
			unsetComment: (commentId: string) => ReturnType;
		};
	}
}

export const CommentMark = Mark.create<CommentOptions>({
	name: 'comment',

	addOptions() {
		return {
			HTMLAttributes: {}
		};
	},

	inclusive: false,

	addAttributes() {
		return {
			commentId: {
				default: null,
				parseHTML: (element) => element.getAttribute('data-comment-id'),
				renderHTML: (attributes) => {
					if (!attributes.commentId) {
						return {};
					}
					return {
						'data-comment-id': attributes.commentId,
						class: 'comment-mark'
					};
				}
			}
		};
	},

	parseHTML() {
		return [{ tag: 'span[data-comment-id]' }];
	},

	renderHTML({ HTMLAttributes }) {
		return ['span', mergeAttributes(this.options.HTMLAttributes, HTMLAttributes), 0];
	},

	addCommands() {
		return {
			setComment:
				(commentId) =>
				({ commands }) => {
					return commands.setMark(this.name, { commentId });
				},
			unsetComment:
				(commentId) =>
				({ tr, dispatch }) => {
					if (!dispatch) return false;

					let hasMark = false;
					tr.doc.descendants((node, pos) => {
						if (node.isText) {
							const mark = node.marks.find(
								(m) => m.type.name === this.name && m.attrs.commentId === commentId
							);
							if (mark) {
								hasMark = true;
								tr.removeMark(pos, pos + node.nodeSize, mark);
							}
						}
					});

					return hasMark;
				}
		};
	}
});

/** Seçili metne yeni bir yorum dizisi ekler. Seçim boşsa false döner. */
export function addCommentFromSelection(editor: Editor): boolean {
	const { state } = editor.view;
	const { from, to, empty } = state.selection;
	if (empty) return false;
	const text = state.doc.textBetween(from, to, ' ');
	const id = crypto.randomUUID();
	commentStore.addThread(id, text, 'Yeni yorumunuz...', 'Yazar');
	editor.chain().focus().setComment(id).run();
	return true;
}
