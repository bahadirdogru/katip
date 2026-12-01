import type { KitapCommentReply, KitapCommentThread } from '$lib/api';
import { fileStore } from './fileStore.svelte';

// .kitap dosya biçimiyle aynı şekil; doğrudan kaydedilip yüklenir.
export type CommentReply = KitapCommentReply;
export type CommentThread = KitapCommentThread;

class CommentStore {
	threads = $state<CommentThread[]>([]);
	activeCommentId = $state<string | null>(null);

	get openThreads(): CommentThread[] {
		return this.threads.filter((t) => !t.resolved);
	}

	addThread(id: string, quote: string, initialText: string, author = 'Kullanıcı') {
		this.threads.unshift({
			id,
			quote,
			resolved: false,
			replies: [
				{
					id: crypto.randomUUID(),
					author,
					text: initialText,
					timestamp: new Date().toISOString()
				}
			]
		});
		this.activeCommentId = id;
		fileStore.markDirty();
	}

	addReply(threadId: string, text: string, author = 'Kullanıcı') {
		const thread = this.threads.find((t) => t.id === threadId);
		if (!thread) return;
		thread.replies.push({
			id: crypto.randomUUID(),
			author,
			text,
			timestamp: new Date().toISOString()
		});
		fileStore.markDirty();
	}

	resolveThread(threadId: string) {
		const thread = this.threads.find((t) => t.id === threadId);
		if (thread) {
			thread.resolved = true;
			fileStore.markDirty();
		}
	}

	removeThread(threadId: string) {
		this.threads = this.threads.filter((t) => t.id !== threadId);
		if (this.activeCommentId === threadId) this.activeCommentId = null;
		fileStore.markDirty();
	}

	setActive(threadId: string | null) {
		this.activeCommentId = threadId;
	}

	/** .kitap dosyasından gelen yorumlarla değiştirir. */
	load(threads: CommentThread[]) {
		this.threads = threads.map((t) => ({ ...t, replies: [...(t.replies ?? [])] }));
		this.activeCommentId = null;
	}

	snapshot(): CommentThread[] {
		return $state.snapshot(this.threads);
	}
}

export const commentStore = new CommentStore();
