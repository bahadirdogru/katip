<script lang="ts">
	// Sözlük tanımları: türe göre öbeklenmiş, numaralı anlamlar; etiket, örnek ve kaynak ipucu.
	import InfoIcon from '@lucide/svelte/icons/info';
	import type { TurGrubu } from '$lib/api';
	import * as Tooltip from '$lib/components/ui/tooltip';
	import { dilStore } from '$lib/stores/dilStore.svelte';

	interface Props {
		turler: TurGrubu[];
		onSec: (kelime: string) => void;
	}

	let { turler, onSec }: Props = $props();

	const SINIR = 6;
	/** Tümü gösterilen türler */
	let acik = $state<Record<string, boolean>>({});
</script>

<div class="flex flex-col gap-3">
	{#each turler as grup (grup.tur)}
		{@const hepsi = acik[grup.tur] === true}
		{@const tanimlar = hepsi ? grup.tanimlar : grup.tanimlar.slice(0, SINIR)}
		<div>
			<h4 class="text-muted-foreground mb-1 text-[11px] font-medium italic">{grup.turAdi}</h4>
			<ol class="flex flex-col gap-2">
				{#each tanimlar as tanim, i (i)}
					<li class="grid grid-cols-[1.25rem_minmax(0,1fr)] text-[13px] leading-snug">
						<span class="text-muted-foreground pt-px text-[11px] tabular-nums">{tanim.no}.</span>
						<div class="min-w-0">
							<p class="break-words">
								{#each tanim.etiketler as etiket (etiket)}
									<span
										class="bg-secondary text-secondary-foreground mr-1 inline-block rounded px-1 align-[1px] text-[10px] leading-4 font-medium"
									>
										{etiket}
									</span>
								{/each}{tanim.metin}{#if tanim.kaynaklar.length > 0}{'⁠'}
									<Tooltip.Root>
										<Tooltip.Trigger>
											{#snippet child({ props })}
												<button
													{...props}
													type="button"
													class="text-muted-foreground/50 hover:text-muted-foreground focus-visible:text-foreground inline-flex pl-1 align-[-2px] outline-none"
													aria-label="Kaynak: {tanim.kaynaklar.map((k) => dilStore.kaynakAdi(k)).join(', ')}"
												>
													<InfoIcon class="size-3" />
												</button>
											{/snippet}
										</Tooltip.Trigger>
										<Tooltip.Content side="left" class="max-w-56 flex-col items-start gap-0.5">
											<span class="opacity-70">Kaynak</span>
											{#each tanim.kaynaklar as kod (kod)}
												<span>{dilStore.kaynakAdi(kod)}</span>
											{/each}
										</Tooltip.Content>
									</Tooltip.Root>
								{/if}
							</p>
							{#each tanim.ornekler.slice(0, 2) as ornek (ornek.metin)}
								<p class="text-muted-foreground mt-0.5 text-xs break-words italic">
									“{ornek.metin}”{#if ornek.yazar}<span class="not-italic">{' '}— {ornek.yazar}</span>{/if}
								</p>
							{/each}
							{#if tanim.esAnlamlilar.length > 0}
								<p class="text-muted-foreground mt-0.5 text-xs break-words">
									<span aria-hidden="true">≈</span>
									<span class="sr-only">Bu anlamda eş anlamlılar:</span>
									{#each tanim.esAnlamlilar as es, j (es)}
										{#if j > 0},
										{/if}<button
											type="button"
											class="hover:text-foreground focus-visible:text-foreground underline-offset-2 outline-none hover:underline focus-visible:underline"
											onclick={() => onSec(es)}>{es}</button
										>
									{/each}
								</p>
							{/if}
						</div>
					</li>
				{/each}
			</ol>
			{#if grup.tanimlar.length > SINIR}
				<button
					type="button"
					class="text-muted-foreground hover:text-foreground mt-1.5 ml-5 text-[11px] underline-offset-2 hover:underline"
					onclick={() => (acik[grup.tur] = !hepsi)}
				>
					{hepsi ? 'daha az göster' : `tümünü göster (${grup.tanimlar.length})`}
				</button>
			{/if}
		</div>
	{/each}
</div>
