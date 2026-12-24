<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import XIcon from '@lucide/svelte/icons/x';
	import { Badge } from '$lib/components/ui/badge';
	import { Button } from '$lib/components/ui/button';
	import { isOpen, type ChangeType, type Review } from '$lib/stores/reviewStore.svelte';

	interface Props {
		review: Review;
		onAccept: (id: string) => void;
		onReject: (id: string) => void;
		onAcceptDiff?: (reviewId: string, diffIndex: number) => void;
		onRejectDiff?: (reviewId: string, diffIndex: number) => void;
	}

	let { review, onAccept, onReject, onAcceptDiff, onRejectDiff }: Props = $props();

	type Segment =
		| { kind: 'equal'; text: string }
		| {
				kind: 'change';
				deleteText: string;
				insertText: string;
				indices: number[];
				rejected?: boolean;
				accepted?: boolean;
		  };
	type ChangeSegment = Extract<Segment, { kind: 'change' }>;

	const changeTypeLabels: Record<ChangeType, string> = {
		spelling: 'Yazım',
		grammar: 'Anlatım',
		style: 'Stil',
		consistency: 'Tutarlılık'
	};

	let open = $derived(isOpen(review));

	let accentClass = $derived(
		review.status === 'accepted'
			? 'review-card-accent-accepted'
			: review.status === 'rejected'
				? 'review-card-accent-rejected'
				: review.kind === 'consistency'
					? 'review-card-accent-warning'
					: review.kind === 'style'
						? 'review-card-accent-style'
						: 'review-card-accent-pending'
	);

	let timeAgo = $derived(formatTimeAgo(review.id));

	function formatTimeAgo(id: string): string {
		const ts = parseInt(id.split('-')[1] || '0', 10);
		if (!ts) return '';
		const secs = Math.floor((Date.now() - ts) / 1000);
		if (secs < 60) return 'az önce';
		const mins = Math.floor(secs / 60);
		if (mins < 60) return `${mins} dk önce`;
		return `${Math.floor(mins / 60)} sa önce`;
	}

	/** Değişmeyen uzun bağlam metnini kısaltır; değişiklikler olduğu gibi kalır. */
	function truncatedDiffs() {
		let contextBudget = 30;
		return review.diffs.map((d, index) => {
			if (d.type !== 'equal') return { ...d, index };
			if (d.text.length > contextBudget) {
				const start = d.text.slice(0, Math.min(12, contextBudget));
				const end = d.text.slice(-Math.min(12, contextBudget));
				contextBudget = 0;
				return { type: d.type, text: `${start.trim()}...${end.trim()}`, index };
			}
			contextBudget -= d.text.length;
			return { ...d, index };
		});
	}

	function buildDiffSegments(): Segment[] {
		const segments: Segment[] = [];
		const diffs = truncatedDiffs();
		let i = 0;

		while (i < diffs.length) {
			const current = diffs[i];
			if (current.type === 'equal') {
				segments.push({ kind: 'equal', text: current.text });
				i++;
				continue;
			}

			const next = diffs[i + 1];
			if (current.type === 'delete' && next?.type === 'insert') {
				segments.push({
					kind: 'change',
					deleteText: current.text,
					insertText: next.text,
					indices: [current.index, next.index],
					rejected: current.rejected || next.rejected,
					accepted: current.accepted && next.accepted
				});
				i += 2;
				continue;
			}

			segments.push({
				kind: 'change',
				deleteText: current.type === 'delete' ? current.text : '',
				insertText: current.type === 'insert' ? current.text : '',
				indices: [current.index],
				rejected: current.rejected,
				accepted: current.accepted
			});
			i++;
		}

		return segments;
	}

	let diffSegments = $derived(buildDiffSegments());
	let changeRows = $derived(diffSegments.filter((s): s is ChangeSegment => s.kind === 'change'));

	function rowStateClass(segment: ChangeSegment): string {
		if (segment.accepted) return 'review-diff-row-accepted';
		if (segment.rejected) return 'review-diff-row-rejected';
		return '';
	}

	function handleGroupAccept(e: MouseEvent, indices: number[]) {
		e.stopPropagation();
		for (const index of indices) onAcceptDiff?.(review.id, index);
	}

	function handleGroupReject(e: MouseEvent, indices: number[]) {
		e.stopPropagation();
		for (const index of indices) onRejectDiff?.(review.id, index);
	}

	function handleAcceptClick(e: MouseEvent) {
		e.stopPropagation();
		onAccept(review.id);
	}

	function handleRejectClick(e: MouseEvent) {
		e.stopPropagation();
		onReject(review.id);
	}
</script>

<div class="review-card group" class:opacity-50={review.status === 'rejected'}>
	<div class="review-card-accent {accentClass}"></div>

	<div class="pl-3">
		<div class="mb-1.5 flex items-start justify-between gap-2">
			<div class="flex min-w-0 flex-wrap items-center gap-1.5">
				<span class="text-muted-foreground text-xs font-medium">{review.summary}</span>
				{#if review.changeType}
					<Badge variant="secondary" class="h-4 px-1.5 text-[9px]">
						{changeTypeLabels[review.changeType] ?? review.changeType}
					</Badge>
				{/if}
				<span class="text-muted-foreground/60 text-[9px]">
					{review.kind === 'grammar'
						? 'Dil bilgisi'
						: review.kind === 'style'
							? 'Tarz kuralı'
							: 'AI önerisi'}
				</span>
			</div>
			<span class="text-muted-foreground/70 shrink-0 text-[10px]">{timeAgo}</span>
		</div>

		{#if review.kind === 'consistency'}
			<!-- Tutarlılık uyarısı: diff değil, açıklama metni -->
			<p class="text-[13px] leading-relaxed">{review.diffs.map((d) => d.text).join('')}</p>
		{:else if changeRows.length > 0 && open}
			<div class="review-diff-list">
				{#each changeRows as segment, rowIdx (segment.indices[0])}
					<div class="review-diff-row {rowStateClass(segment)}">
						<span class="review-diff-row-num">{rowIdx + 1}</span>
						<div class="review-diff-row-body min-w-0 flex-1 text-xs">
							{#if segment.deleteText}
								<span class="diff-delete">{segment.deleteText}</span>
							{/if}
							{#if segment.deleteText && segment.insertText}
								<span class="text-muted-foreground/50 mx-1 text-[10px]">→</span>
							{/if}
							{#if segment.insertText}
								<span class="diff-insert">{segment.insertText}</span>
							{/if}
						</div>
						<div class="review-diff-row-actions">
							<Button
								variant="outline"
								size="icon-xs"
								class="review-btn-accept"
								title="Onayla"
								aria-label="Bu değişikliği onayla"
								onclick={(e) => handleGroupAccept(e, segment.indices)}
							>
								<CheckIcon />
							</Button>
							<Button
								variant="outline"
								size="icon-xs"
								class="review-btn-reject"
								title="Reddet"
								aria-label="Bu değişikliği reddet"
								onclick={(e) => handleGroupReject(e, segment.indices)}
							>
								<XIcon />
							</Button>
						</div>
					</div>
				{/each}
			</div>
		{:else}
			<div class="text-[13px] leading-relaxed">
				{#each diffSegments as segment, i (i)}
					{#if segment.kind === 'equal'}
						<span class="text-muted-foreground">{segment.text}</span>
					{:else}
						<span class={segment.rejected ? 'opacity-50' : ''}>
							{#if segment.deleteText}
								<span class="diff-delete">{segment.deleteText}</span>
							{/if}
							{#if segment.insertText}
								<span class="diff-insert">{segment.insertText}</span>
							{/if}
						</span>
					{/if}
				{/each}
			</div>
		{/if}

		{#if open}
			<div class="review-card-actions mt-2 flex items-center justify-end gap-1">
				<Button
					variant="ghost"
					size="icon-xs"
					class="review-btn-accept"
					title="Onayla (Ctrl+Enter)"
					aria-label="Öneriyi onayla"
					onclick={handleAcceptClick}
				>
					<CheckIcon />
				</Button>
				<Button
					variant="ghost"
					size="icon-xs"
					class="review-btn-reject"
					title="Reddet (Esc)"
					aria-label="Öneriyi reddet"
					onclick={handleRejectClick}
				>
					<XIcon />
				</Button>
			</div>
		{:else}
			<div class="mt-1.5">
				<Badge
					variant={review.status === 'accepted' ? 'secondary' : 'outline'}
					class="h-4 px-1.5 text-[10px] {review.status === 'accepted'
						? 'text-success'
						: 'text-muted-foreground'}"
				>
					{review.status === 'accepted' ? 'Onaylandı' : 'Reddedildi'}
				</Badge>
			</div>
		{/if}
	</div>
</div>
