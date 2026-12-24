<script lang="ts">
	// Kelime çipleri: tıklayınca sözlükte bakılır; isteğe bağlı "değiştir" düğmesi
	// metindeki kelimeyi o sözcükle değiştirir.
	import ArrowLeftRightIcon from '@lucide/svelte/icons/arrow-left-right';

	interface Props {
		kelimeler: string[];
		etiket: string;
		onSec: (kelime: string) => void;
		onDegistir?: (kelime: string) => void;
		/** İlk gösterilecek çip sayısı */
		sinir?: number;
	}

	let { kelimeler, etiket, onSec, onDegistir, sinir = 24 }: Props = $props();

	let hepsi = $state(false);
	// Çekimlenen öneriler aynı biçime düşebilir; yinelenen anahtar listeyi kilitler.
	let tekil = $derived([...new Set(kelimeler)]);
	let gorunen = $derived(hepsi ? tekil : tekil.slice(0, sinir));
</script>

<ul class="flex flex-wrap gap-1.5" aria-label={etiket}>
	{#each gorunen as kelime (kelime)}
		<li
			class="group/cip bg-muted/50 hover:bg-muted focus-within:bg-muted inline-flex max-w-full items-stretch overflow-hidden rounded-full border text-xs transition-colors"
		>
			<button
				type="button"
				class="focus-visible:bg-accent min-w-0 truncate py-0.5 pl-2.5 outline-none focus-visible:underline {onDegistir
					? 'pr-1'
					: 'pr-2.5'}"
				title="Sözlükte bak: {kelime}"
				onclick={() => onSec(kelime)}
			>
				{kelime}
			</button>
			{#if onDegistir}
				<button
					type="button"
					class="text-muted-foreground hover:bg-foreground hover:text-background focus-visible:bg-foreground focus-visible:text-background flex shrink-0 items-center pr-1.5 pl-1 opacity-35 transition-opacity outline-none group-focus-within/cip:opacity-100 group-hover/cip:opacity-100"
					title="Metindeki kelimeyi «{kelime}» ile değiştir"
					aria-label="Metindeki kelimeyi {kelime} ile değiştir"
					onclick={() => onDegistir(kelime)}
				>
					<ArrowLeftRightIcon class="size-3" />
				</button>
			{/if}
		</li>
	{/each}
</ul>
{#if tekil.length > sinir}
	<button
		type="button"
		class="text-muted-foreground hover:text-foreground mt-2 text-[11px] underline-offset-2 hover:underline"
		onclick={() => (hepsi = !hepsi)}
	>
		{hepsi ? 'daha az' : `daha fazla (${tekil.length - sinir})`}
	</button>
{/if}
