<script lang="ts">
	// Tek bir deyim/atasözü: metin, (açılır) anlamlar ve örnekler, "metne ekle".
	import { untrack } from 'svelte';
	import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
	import ListPlusIcon from '@lucide/svelte/icons/list-plus';
	import type { Soz } from '$lib/api';

	interface Props {
		soz: Soz;
		/** Anlamlar baştan açık mı? */
		acik?: boolean;
		/** Tür etiketi (deyim / atasözü) gösterilsin mi? */
		tipGoster?: boolean;
		onEkle?: (metin: string) => void;
	}

	let { soz, acik = false, tipGoster = false, onEkle }: Props = $props();

	let acikMi = $state(untrack(() => acik));
	let anlamVar = $derived(soz.anlamlar.length > 0);
	const kimlik = $props.id();
</script>

<li class="group/soz py-1.5">
	<div class="flex items-start gap-1">
		<button
			type="button"
			class="focus-visible:ring-ring/50 -ml-1 flex min-w-0 flex-1 items-start gap-1 rounded px-1 text-left outline-none focus-visible:ring-2 {anlamVar
				? 'hover:bg-muted/60'
				: 'cursor-default'}"
			aria-expanded={anlamVar ? acikMi : undefined}
			aria-controls={anlamVar ? `${kimlik}-anlam` : undefined}
			disabled={!anlamVar}
			onclick={() => (acikMi = !acikMi)}
		>
			<ChevronRightIcon
				class="text-muted-foreground mt-[3px] size-3 shrink-0 transition-transform {acikMi && anlamVar
					? 'rotate-90'
					: ''} {anlamVar ? '' : 'opacity-0'}"
			/>
			<span class="min-w-0 text-[13px] leading-snug break-words">
				{soz.metin}
				{#if tipGoster}
					<span
						class="text-muted-foreground ml-1 rounded border px-1 align-[1px] text-[10px] leading-4 whitespace-nowrap"
					>
						{soz.tip === 'atasozu' ? 'atasözü' : 'deyim'}
					</span>
				{/if}
			</span>
		</button>
		{#if onEkle}
			<button
				type="button"
				class="text-muted-foreground hover:bg-muted hover:text-foreground focus-visible:ring-ring/50 shrink-0 rounded p-1 opacity-40 outline-none group-focus-within/soz:opacity-100 group-hover/soz:opacity-100 focus-visible:ring-2"
				title="Metne ekle"
				aria-label="Metne ekle: {soz.metin}"
				onclick={() => onEkle(soz.metin)}
			>
				<ListPlusIcon class="size-3.5" />
			</button>
		{/if}
	</div>
	{#if acikMi && anlamVar}
		<ol id="{kimlik}-anlam" class="mt-1 ml-4 flex flex-col gap-1 {soz.anlamlar.length > 1 ? 'list-decimal pl-4' : ''}">
			{#each soz.anlamlar as anlam, i (i)}
				<li class="text-muted-foreground marker:text-muted-foreground/70 text-xs leading-snug">
					<span class="text-foreground/80 break-words">{anlam.metin}</span>
					{#if anlam.ornek}
						<span class="mt-0.5 block break-words italic">“{anlam.ornek}”</span>
					{/if}
				</li>
			{/each}
		</ol>
	{/if}
</li>
