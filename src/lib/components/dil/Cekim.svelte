<script lang="ts">
	// Çekim tabloları: bölüm açıldığında (istek üzerine) yüklenir; hücreye tıklamak kopyalar.
	import { dilCekimle, type CekimTablosu } from '$lib/api';
	import { errorText } from '$lib/stores/toastStore.svelte';
	import { kopyala } from './islemler';

	type CekimTuru = 'Ad' | 'Fiil';

	interface Props {
		kelime: string;
		/** Kelime hem ad hem fiil olarak çekilebiliyorsa iki seçenek; yoksa boş */
		turler: CekimTuru[];
	}

	let { kelime, turler }: Props = $props();

	const SINIR = 4;

	let secilen = $state<CekimTuru | undefined>(undefined);
	let tablo = $state.raw<CekimTablosu | null>(null);
	let hata = $state<string | null>(null);
	let yukleniyor = $state(false);
	let hepsi = $state(false);

	let tur = $derived(turler.length > 1 ? (secilen ?? turler[0]) : undefined);
	let bolumler = $derived(tablo ? (hepsi ? tablo.bolumler : tablo.bolumler.slice(0, SINIR)) : []);

	$effect(() => {
		const k = kelime;
		const t = tur;
		let gecerli = true;
		yukleniyor = true;
		dilCekimle(k, t)
			.then((sonuc) => {
				if (!gecerli) return;
				tablo = sonuc;
				hata = null;
			})
			.catch((e: unknown) => {
				if (!gecerli) return;
				tablo = null;
				hata = errorText(e);
			})
			.finally(() => {
				if (gecerli) yukleniyor = false;
			});
		return () => {
			gecerli = false;
		};
	});
</script>

<div class="flex flex-col gap-3" aria-busy={yukleniyor}>
	{#if turler.length > 1}
		<div class="flex items-center gap-1" role="group" aria-label="Çekim türü">
			{#each turler as secenek (secenek)}
				<button
					type="button"
					aria-pressed={tur === secenek}
					class="focus-visible:ring-ring/50 rounded-md border px-2 py-0.5 text-xs outline-none focus-visible:ring-2 {tur ===
					secenek
						? 'bg-foreground text-background border-transparent'
						: 'text-muted-foreground hover:bg-muted'}"
					onclick={() => (secilen = secenek)}
				>
					{secenek === 'Ad' ? 'Ad çekimi' : 'Fiil çekimi'}
				</button>
			{/each}
		</div>
	{/if}

	{#if hata}
		<p class="text-muted-foreground text-xs">{hata}</p>
	{:else if tablo}
		<p class="text-muted-foreground text-xs">
			<span class="text-foreground font-medium">{tablo.kok}</span>
			({tablo.tur.toLocaleLowerCase('tr-TR')}) · kopyalamak için bir biçime tıklayın
		</p>
		{#each bolumler as bolum (bolum.baslik)}
			<table class="w-full table-fixed border-collapse text-xs">
				<caption class="text-foreground/80 pb-1 text-left text-[11px] font-semibold">
					{bolum.baslik}
				</caption>
				<thead>
					<tr class="text-muted-foreground border-b">
						<th class="w-[27%] py-1 pr-1 text-left font-normal"><span class="sr-only">Biçim</span></th>
						{#each bolum.sutunlar as sutun (sutun)}
							<th scope="col" class="px-1 py-1 text-left font-normal">{sutun}</th>
						{/each}
					</tr>
				</thead>
				<tbody>
					{#each bolum.satirlar as satir (satir.etiket)}
						<tr class="border-border/60 border-b last:border-b-0">
							<th scope="row" class="text-muted-foreground py-0.5 pr-1 text-left align-top font-normal">
								{satir.etiket}
							</th>
							{#each satir.hucreler as hucre, i (i)}
								<td class="p-0 align-top">
									{#if hucre}
										<button
											type="button"
											class="hover:bg-muted focus-visible:bg-muted w-full rounded px-1 py-0.5 text-left break-words outline-none"
											title="Kopyala: {hucre}"
											onclick={() => kopyala(hucre)}
										>
											{hucre}
										</button>
									{:else}
										<span class="text-muted-foreground/50 px-1" aria-label="yok">—</span>
									{/if}
								</td>
							{/each}
						</tr>
					{/each}
				</tbody>
			</table>
		{/each}
		{#if tablo.bolumler.length > SINIR}
			<button
				type="button"
				class="text-muted-foreground hover:text-foreground self-start text-[11px] underline-offset-2 hover:underline"
				onclick={() => (hepsi = !hepsi)}
			>
				{hepsi ? 'daha az göster' : `tüm tabloları göster (${tablo.bolumler.length})`}
			</button>
		{/if}
	{:else}
		<p class="text-muted-foreground text-xs">Yükleniyor…</p>
	{/if}
</div>
