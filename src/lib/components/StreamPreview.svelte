<script lang="ts">
	// Süren AI isteği için yüzen durum kartı: canlı akış önizlemesi + iptal.
	import LoaderCircleIcon from '@lucide/svelte/icons/loader-circle';
	import XIcon from '@lucide/svelte/icons/x';
	import { Button } from '$lib/components/ui/button';
	import { cancelActiveImprovement } from '$lib/editor/aiReviewService';
	import { aiStore } from '$lib/stores/aiStore.svelte';

	const MAX_CHARS = 320;

	let preview = $derived.by(() => {
		const text = aiStore.streamText.trim();
		return text.length > MAX_CHARS ? '…' + text.slice(-MAX_CHARS) : text;
	});
</script>

{#if aiStore.processing}
	<div class="pointer-events-none absolute inset-x-0 bottom-4 z-30 flex justify-center px-4">
		<div
			class="bg-popover text-popover-foreground pointer-events-auto w-full max-w-md rounded-lg border p-3 shadow-lg"
			role="status"
			aria-live="polite"
		>
			<div class="flex items-center gap-2">
				<LoaderCircleIcon class="text-muted-foreground size-4 animate-spin" />
				<span class="flex-1 text-xs font-medium">
					{preview ? 'AI yazıyor...' : 'Analiz ediliyor...'}
				</span>
				<Button
					variant="ghost"
					size="xs"
					class="text-destructive hover:text-destructive text-[11px]"
					onclick={cancelActiveImprovement}
				>
					<XIcon /> İptal
				</Button>
			</div>
			{#if preview}
				<p
					class="text-muted-foreground mt-2 max-h-24 overflow-hidden text-xs leading-relaxed break-words whitespace-pre-wrap"
				>
					{preview}
				</p>
			{/if}
		</div>
	</div>
{/if}
