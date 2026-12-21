<script lang="ts">
	import type { Editor } from '@tiptap/core';
	import ArrowLeftIcon from '@lucide/svelte/icons/arrow-left';
	import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
	import CheckCheckIcon from '@lucide/svelte/icons/check-check';
	import { Badge } from '$lib/components/ui/badge';
	import { Button } from '$lib/components/ui/button';
	import { ScrollArea } from '$lib/components/ui/scroll-area';
	import { Separator } from '$lib/components/ui/separator';
	import { acceptAllPending, rejectAllPending, scrollToReview } from '$lib/editor/aiReviewService';
	import { dilBilgisiStore } from '$lib/stores/dilBilgisiStore.svelte';
	import { reviewStore } from '$lib/stores/reviewStore.svelte';
	import DilBilgisiDenetimi from './DilBilgisiDenetimi.svelte';
	import ReviewCard from './ReviewCard.svelte';
	import TooltipButton from './TooltipButton.svelte';

	interface Props {
		editor: Editor | null;
		onAccept: (id: string) => void;
		onReject: (id: string) => void;
		onAcceptDiff?: (reviewId: string, diffIndex: number) => void;
		onRejectDiff?: (reviewId: string, diffIndex: number) => void;
		onOpenSettings: () => void;
	}

	let { editor, onAccept, onReject, onAcceptDiff, onRejectDiff, onOpenSettings }: Props = $props();

	let pendingCount = $derived(reviewStore.pendingReviews.length);
	let hasCompleted = $derived(
		reviewStore.reviews.some((r) => r.status === 'accepted' || r.status === 'rejected')
	);

	function handleNavigateNext() {
		const next = reviewStore.nextPending;
		if (next && editor) scrollToReview(editor, next.id);
	}

	function handleNavigatePrev() {
		const prev = reviewStore.prevPending;
		if (prev && editor) scrollToReview(editor, prev.id);
	}

	function handleCardClick(reviewId: string) {
		if (editor) scrollToReview(editor, reviewId);
	}
</script>

<div class="flex h-full flex-col">
	<div class="flex shrink-0 flex-col gap-2 px-4 pt-3 pb-2">
		<div class="flex items-center justify-between">
			<span class="review-panel-header">Düzeltmeler</span>
			{#if pendingCount > 0}
				<Badge variant="secondary" class="h-4 px-1.5 text-[10px]">{pendingCount}</Badge>
			{/if}
		</div>

		{#if editor}
			<DilBilgisiDenetimi {editor} {onOpenSettings} />
		{/if}

		{#if pendingCount > 0}
			<div class="flex flex-wrap items-center gap-1">
				<Button
					variant="secondary"
					size="xs"
					class="text-success text-[11px]"
					onclick={() => editor && acceptAllPending(editor)}
				>
					<CheckCheckIcon /> Tümünü Onayla
				</Button>
				<Button
					variant="outline"
					size="xs"
					class="text-[11px]"
					onclick={() => editor && rejectAllPending(editor)}
				>
					Tümünü Reddet
				</Button>
				<span class="ml-auto flex items-center">
					<TooltipButton
						label="Önceki öneri"
						shortcut="Ctrl+Shift+["
						size="icon-xs"
						onclick={handleNavigatePrev}
					>
						<ArrowLeftIcon />
					</TooltipButton>
					<TooltipButton
						label="Sonraki öneri"
						shortcut="Ctrl+Shift+]"
						size="icon-xs"
						onclick={handleNavigateNext}
					>
						<ArrowRightIcon />
					</TooltipButton>
				</span>
			</div>
		{/if}

		{#if hasCompleted}
			<Button
				variant="link"
				size="xs"
				class="text-muted-foreground h-auto self-start p-0 text-[11px]"
				onclick={() => {
					dilBilgisiStore.reddedilenleriKaydet();
					reviewStore.clearCompleted();
				}}
			>
				Tamamlananları Temizle
			</Button>
		{/if}
	</div>

	{#if reviewStore.reviews.length === 0}
		<div class="px-6 py-12 text-center">
			<p class="text-muted-foreground text-sm">Henüz düzeltme yok.</p>
			<p class="text-muted-foreground/70 mt-2 text-xs leading-relaxed">
				Metnin tamamını yukarıdaki denetim düğmeleriyle tarayın ya da bir paragrafı seçip "AI İyileştir"
				butonuna tıklayın.
			</p>
		</div>
	{:else}
		<ScrollArea class="min-h-0 flex-1">
			<div class="flex flex-col px-2 pb-4">
				{#each reviewStore.reviews as review, i (review.id)}
					{#if i > 0}
						<Separator class="mx-3 w-auto!" />
					{/if}
					<div
						class="cursor-pointer rounded-md transition-colors {reviewStore.activeReviewId ===
						review.id
							? 'bg-accent/60 ring-ring/40 ring-1'
							: ''}"
						onclick={() => handleCardClick(review.id)}
						role="button"
						tabindex="0"
						onkeydown={(e) => e.key === 'Enter' && e.target === e.currentTarget && handleCardClick(review.id)}
					>
						<ReviewCard {review} {onAccept} {onReject} {onAcceptDiff} {onRejectDiff} />
					</div>
				{/each}
			</div>
		</ScrollArea>
	{/if}
</div>
