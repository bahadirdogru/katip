<script lang="ts">
	// Açılır-kapanır panel bölümü (başlık + sayı + içerik).
	import type { Snippet } from 'svelte';
	import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';

	interface Props {
		baslik: string;
		sayi?: number;
		acik?: boolean;
		/** Başlığın sağında gösterilecek küçük not */
		not?: string;
		children: Snippet;
	}

	let { baslik, sayi, acik = $bindable(true), not, children }: Props = $props();

	const kimlik = $props.id();
</script>

<section class="border-b last:border-b-0">
	<button
		type="button"
		class="hover:bg-muted/60 focus-visible:ring-ring/50 flex w-full items-center gap-1.5 px-3 py-2 text-left outline-none focus-visible:ring-2 focus-visible:ring-inset"
		aria-expanded={acik}
		aria-controls="{kimlik}-icerik"
		onclick={() => (acik = !acik)}
	>
		<ChevronRightIcon
			class="text-muted-foreground size-3.5 shrink-0 transition-transform {acik ? 'rotate-90' : ''}"
		/>
		<span class="text-foreground/80 text-[11px] font-semibold tracking-wide uppercase">{baslik}</span>
		{#if sayi !== undefined}
			<span class="text-muted-foreground text-[11px] tabular-nums">{sayi}</span>
		{/if}
		{#if not}
			<span class="text-muted-foreground ml-auto truncate text-[11px]">{not}</span>
		{/if}
	</button>
	{#if acik}
		<div id="{kimlik}-icerik" class="px-3 pt-0.5 pb-3">
			{@render children()}
		</div>
	{/if}
</section>
