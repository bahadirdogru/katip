<script lang="ts">
	// Kelimeyi içeren deyimler ya da atasözleri: ilk birkaçı, isteğe bağlı tümü.
	import type { Editor } from '@tiptap/core';
	import { sozlukDeyimAra, type Soz, type SozTipi } from '$lib/api';
	import { metneEkle } from './islemler';
	import SozKarti from './SozKarti.svelte';

	interface Props {
		editor: Editor;
		kelime: string;
		tip: SozTipi;
		/** Maddeyle gelen ilk sözler (en çok 60) */
		sozler: Soz[];
		toplam: number;
	}

	let { editor, kelime, tip, sozler, toplam }: Props = $props();

	const SINIR = 5;
	const EN_COK = 200;

	let hepsi = $state(false);
	let tumu = $state.raw<Soz[] | null>(null);
	let yukleniyor = $state(false);

	let liste = $derived(tumu ?? sozler);
	let gorunen = $derived(hepsi ? liste : liste.slice(0, SINIR));

	async function tumunuGoster() {
		hepsi = true;
		if (toplam <= sozler.length || tumu) return;
		yukleniyor = true;
		try {
			const sonuc = await sozlukDeyimAra(kelime, tip, EN_COK);
			// Tam metin araması anlamında geçenleri de getirir; maddenin kendi listesi başta kalsın.
			const var_ = new Set(sozler.map((s) => s.id));
			tumu = [...sozler, ...sonuc.filter((s) => !var_.has(s.id))];
		} catch {
			tumu = null;
		} finally {
			yukleniyor = false;
		}
	}
</script>

<ul class="divide-border/60 -my-1 flex flex-col divide-y">
	{#each gorunen as soz (soz.id)}
		<SozKarti {soz} onEkle={(metin) => metneEkle(editor, metin)} />
	{/each}
</ul>
{#if liste.length > SINIR || toplam > liste.length}
	<button
		type="button"
		class="text-muted-foreground hover:text-foreground mt-2 text-[11px] underline-offset-2 hover:underline disabled:opacity-60"
		disabled={yukleniyor}
		onclick={() => (hepsi ? (hepsi = false) : tumunuGoster())}
	>
		{#if yukleniyor}
			yükleniyor…
		{:else if hepsi}
			daha az göster
		{:else}
			tümünü göster ({toplam})
		{/if}
	</button>
	{#if hepsi && !yukleniyor && liste.length < toplam}
		<p class="text-muted-foreground/80 mt-1 text-[11px]">
			{toplam} sözden ilk {liste.length} tanesi gösteriliyor; daha fazlası için Deyimler sekmesinde arayın.
		</p>
	{/if}
{/if}
