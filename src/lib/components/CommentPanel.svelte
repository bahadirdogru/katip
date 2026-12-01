<script lang="ts">
	import type { Editor } from '@tiptap/core';
	import CheckIcon from '@lucide/svelte/icons/check';
	import MessageSquareIcon from '@lucide/svelte/icons/message-square';
	import { Badge } from '$lib/components/ui/badge';
	import { Button } from '$lib/components/ui/button';
	import * as Card from '$lib/components/ui/card';
	import { ScrollArea } from '$lib/components/ui/scroll-area';
	import { Textarea } from '$lib/components/ui/textarea';
	import { commentStore } from '$lib/stores/commentStore.svelte';

	interface Props {
		editor: Editor;
	}
	let { editor }: Props = $props();

	let replyDrafts = $state<Record<string, string>>({});

	function handleReply(threadId: string) {
		const text = replyDrafts[threadId]?.trim();
		if (!text) return;
		commentStore.addReply(threadId, text);
		replyDrafts[threadId] = '';
	}

	function handleResolve(threadId: string) {
		commentStore.resolveThread(threadId);
		editor.chain().focus().unsetComment(threadId).run();
	}

	function formatDate(isoString: string) {
		const d = new Date(isoString);
		return (
			d.toLocaleTimeString('tr-TR', { hour: '2-digit', minute: '2-digit' }) +
			' - ' +
			d.toLocaleDateString('tr-TR', { day: '2-digit', month: 'short' })
		);
	}

	function scrollToComment(threadId: string) {
		commentStore.setActive(threadId);
		const el = editor.view.dom.querySelector(
			`.comment-mark[data-comment-id="${CSS.escape(threadId)}"]`
		);
		el?.scrollIntoView({ behavior: 'smooth', block: 'center' });
	}

	function quoteText(str: string) {
		return str.length > 60 ? str.substring(0, 60) + '...' : str;
	}

	let visibleThreads = $derived(commentStore.openThreads);
</script>

<div class="flex h-full flex-col">
	<div class="flex shrink-0 items-center justify-between border-b px-4 py-3">
		<h2 class="review-panel-header">Yorumlar</h2>
		<Badge variant="secondary" class="h-4 px-1.5 text-[10px]">{visibleThreads.length}</Badge>
	</div>

	<ScrollArea class="min-h-0 flex-1">
		<div class="flex flex-col gap-3 p-3">
			{#if visibleThreads.length === 0}
				<div class="py-8 text-center">
					<MessageSquareIcon class="text-muted-foreground/50 mx-auto size-6" />
					<p class="text-muted-foreground mt-2 text-xs">Henüz yorum yok.</p>
					<p class="text-muted-foreground/70 mt-1 text-[11px]">
						Metni seçip "Yorum Ekle" butonuna tıklayarak ekleyebilirsiniz.
					</p>
				</div>
			{/if}

			{#each visibleThreads as thread (thread.id)}
				{@const isActive = commentStore.activeCommentId === thread.id}
				<Card.Root
					size="sm"
					class="cursor-pointer gap-0 rounded-lg py-0 transition-shadow {isActive
						? 'ring-ring shadow-md'
						: 'hover:ring-foreground/20'}"
					role="button"
					tabindex={0}
					onclick={() => scrollToComment(thread.id)}
					onkeydown={(e) =>
						e.key === 'Enter' && e.target === e.currentTarget && scrollToComment(thread.id)}
				>
					<Card.Content class="gap-3 px-3 py-3">
						<div
							class="border-warning/60 text-muted-foreground line-clamp-3 border-l-2 pl-2 text-[11px] italic"
						>
							"{quoteText(thread.quote)}"
						</div>

						{#each thread.replies as reply (reply.id)}
							<div class="flex gap-2">
								<div
									class="bg-primary text-primary-foreground flex size-5 shrink-0 items-center justify-center rounded text-[10px] font-bold"
								>
									{reply.author.charAt(0).toUpperCase()}
								</div>
								<div class="min-w-0 flex-1">
									<div class="flex items-center justify-between gap-1.5">
										<span class="truncate text-[11px] font-semibold">{reply.author}</span>
										<span class="text-muted-foreground shrink-0 text-[10px]">
											{formatDate(reply.timestamp)}
										</span>
									</div>
									<p class="mt-0.5 text-xs leading-relaxed">{reply.text}</p>
								</div>
							</div>
						{/each}
					</Card.Content>

					{#if isActive}
						<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
						<div class="bg-muted/40 flex flex-col gap-2 border-t p-2" onclick={(e) => e.stopPropagation()}>
							<Textarea
								bind:value={replyDrafts[thread.id]}
								placeholder="Yanıt yaz..."
								rows={2}
								class="bg-background min-h-0 resize-none text-xs md:text-xs"
								onkeydown={(e) => {
									if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) {
										e.preventDefault();
										e.stopPropagation();
										handleReply(thread.id);
									}
								}}
							/>
							<div class="flex items-center justify-between">
								<Button
									variant="ghost"
									size="xs"
									class="text-muted-foreground hover:text-success text-[11px]"
									onclick={() => handleResolve(thread.id)}
								>
									<CheckIcon /> Çözüldü yap
								</Button>
								<Button
									size="xs"
									class="text-[11px]"
									disabled={!replyDrafts[thread.id]?.trim()}
									onclick={() => handleReply(thread.id)}
								>
									Yanıtla
								</Button>
							</div>
						</div>
					{/if}
				</Card.Root>
			{/each}
		</div>
	</ScrollArea>
</div>
