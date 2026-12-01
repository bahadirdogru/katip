<script lang="ts">
	// Yazım bilgisi: yazım kılavuzu ipucu, özel ad, köken/söyleyiş, sıklık.
	// (Bilinen yanlış yazım uyarısı sonucun en üstünde gösterilir: KelimeSekmesi.)
	import type { KelimeSonucu } from '$lib/stores/dilStore.svelte';

	interface Props {
		sonuc: KelimeSonucu;
		onSec: (kelime: string) => void;
	}

	let { sonuc, onSec }: Props = $props();

	let madde = $derived(sonuc.madde);
	const sayi = new Intl.NumberFormat('tr-TR');

	function cinsiyetAdi(c: string | null): string {
		return c === 'erkek' ? 'erkek adı' : c === 'kadin' ? 'kadın adı' : c === 'uniseks' ? 'erkek ve kadın adı' : 'kişi adı';
	}
</script>

<dl class="flex flex-col gap-2 text-xs">
	{#if madde?.yazim}
		<div>
			<dt class="text-muted-foreground text-[11px]">Yazım kılavuzu</dt>
			<dd class="text-[13px]">
				{madde.yazim.kelime}{#if madde.yazim.ek}<span class="text-muted-foreground">, {madde.yazim.ek}</span>{/if}
			</dd>
		</div>
	{/if}

	{#if madde?.telaffuz}
		<div>
			<dt class="text-muted-foreground text-[11px]">Söyleyiş</dt>
			<dd class="font-mono">{madde.telaffuz}</dd>
		</div>
	{/if}

	{#if madde?.koken}
		<div>
			<dt class="text-muted-foreground text-[11px]">Köken</dt>
			<dd class="break-words">{madde.koken}</dd>
		</div>
	{/if}

	{#if madde && madde.benzerYazilanlar.length > 0}
		<div>
			<dt class="text-muted-foreground text-[11px]">Karıştırmayın</dt>
			<dd class="flex flex-wrap gap-x-2">
				{#each madde.benzerYazilanlar as benzer (benzer)}
					<button
						type="button"
						class="text-[13px] underline-offset-2 outline-none hover:underline focus-visible:underline"
						onclick={() => onSec(benzer)}>{benzer}</button
					>
				{/each}
			</dd>
		</div>
	{/if}

	{#each sonuc.ozelAdlar.slice(0, 4) as ad (ad.ad + ad.tur)}
		<div>
			<dt class="text-muted-foreground text-[11px]">
				Özel ad · {ad.tur === 'yer' ? 'yer adı' : cinsiyetAdi(ad.cinsiyet)}
			</dt>
			<dd class="break-words">
				<span class="text-[13px] font-medium">{ad.ad}</span>
				{#if ad.soyleyis}<span class="text-muted-foreground font-mono"> ({ad.soyleyis})</span>{/if}
				{#if ad.koken}<span class="text-muted-foreground"> · {ad.koken}</span>{/if}
				{#if ad.anlam}<span class="block">{ad.anlam}</span>{/if}
			</dd>
		</div>
	{/each}

	{#if madde?.siklikSirasi}
		<div class="text-muted-foreground text-[11px]">
			<dt class="inline">Sıklık sırası:</dt>
			<dd class="inline tabular-nums">{sayi.format(madde.siklikSirasi)}.</dd>
		</div>
	{/if}
</dl>
