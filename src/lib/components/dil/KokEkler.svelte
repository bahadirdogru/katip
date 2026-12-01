<script lang="ts">
	// Biçimbilim çözümlemesi: kök (türü) + ekler ve açıklamaları, heceler.
	import type { KelimeAnalizi } from '$lib/api';

	interface Props {
		analiz: KelimeAnalizi;
		onSec: (kelime: string) => void;
	}

	let { analiz, onSec }: Props = $props();

	const SINIR = 4;
	let hepsi = $state(false);
	let cozumler = $derived(hepsi ? analiz.cozumler : analiz.cozumler.slice(0, SINIR));
</script>

<div class="flex flex-col gap-2.5 text-xs">
	{#if analiz.bilinen}
		<ul class="flex flex-col gap-2">
			{#each cozumler as cozum, i (i)}
				<li class="border-l-2 pl-2 {i === 0 ? 'border-foreground/40' : 'border-border'}">
					<div class="flex flex-wrap items-baseline gap-x-1.5">
						<button
							type="button"
							class="text-[13px] font-medium underline-offset-2 outline-none hover:underline focus-visible:underline"
							title="Sözlükte bak: {cozum.kok}"
							onclick={() => onSec(cozum.kok)}
						>
							{cozum.kok}
						</button>
						<span class="text-muted-foreground">({cozum.tur.toLocaleLowerCase('tr-TR')})</span>
						{#if cozum.ekler.length > 0}
							<span class="text-muted-foreground ml-auto font-mono text-[11px] break-all">
								{cozum.gosterim}
							</span>
						{/if}
					</div>
					{#if cozum.ekler.length > 0}
						<ul class="mt-1 flex flex-wrap gap-x-2 gap-y-0.5">
							{#each cozum.ekler as ek, j (j)}
								<li title={ek.etiket}>
									{#if ek.bicim}<span class="font-mono">-{ek.bicim}</span>{/if}
									<span class="text-muted-foreground">{ek.aciklama}</span>
								</li>
							{/each}
						</ul>
					{:else}
						<p class="text-muted-foreground mt-0.5">yalın (ek almamış)</p>
					{/if}
				</li>
			{/each}
		</ul>
		{#if analiz.cozumler.length > SINIR}
			<button
				type="button"
				class="text-muted-foreground hover:text-foreground self-start text-[11px] underline-offset-2 hover:underline"
				onclick={() => (hepsi = !hepsi)}
			>
				{hepsi ? 'daha az göster' : `diğer çözümlemeler (${analiz.cozumler.length - SINIR})`}
			</button>
		{/if}
	{:else}
		<p class="text-muted-foreground">Bu kelime çözümlenemedi.</p>
		{#if analiz.tahminiKok}
			<p class="flex flex-wrap items-center gap-1.5">
				<span
					class="border-warning/50 text-warning rounded border px-1 text-[10px] leading-4 font-medium"
				>
					tahmini
				</span>
				<span class="text-muted-foreground">kök:</span>
				<button
					type="button"
					class="text-[13px] font-medium underline-offset-2 outline-none hover:underline focus-visible:underline"
					onclick={() => analiz.tahminiKok && onSec(analiz.tahminiKok)}
				>
					{analiz.tahminiKok}
				</button>
			</p>
		{/if}
	{/if}

	{#if analiz.heceler.length > 0}
		<p>
			<span class="text-muted-foreground">Heceler:</span>
			<span class="font-mono">{analiz.heceler.join('·')}</span>
			<span class="text-muted-foreground">({analiz.heceler.length})</span>
		</p>
	{/if}
</div>
