<script lang="ts">
	// İlk açılışta LLM'siz modellerin listesi: hepsi seçili gelir, tek düğmeyle arka
	// planda sırayla iner. Ayrıca süren toplu indirmenin küçük ilerleme kartı.
	import DownloadIcon from '@lucide/svelte/icons/download';
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog';
	import { Progress } from '$lib/components/ui/progress';
	import { ilkKurulumStore } from '$lib/stores/ilkKurulumStore.svelte';
	import type { DownloadKind } from './settings/downloadTracker.svelte';
	import { formatBytes } from './settings/format';

	let secili = $state<DownloadKind[]>([]);
	let kartKapali = $state(false);

	$effect(() => {
		if (ilkKurulumStore.pencere) secili = ilkKurulumStore.eksikler.map((o) => o.tur);
	});

	let toplam = $derived(
		ilkKurulumStore.eksikler
			.filter((o) => secili.includes(o.tur))
			.reduce((t, o) => t + o.boyut, 0)
	);

	function degistir(tur: DownloadKind, acik: boolean) {
		secili = acik ? [...secili, tur] : secili.filter((t) => t !== tur);
	}

	// Bilge, llama-server olmadan çalışmaz: birlikte seçilir.
	function bilgeKurali(tur: DownloadKind, acik: boolean) {
		degistir(tur, acik);
		const eksik = (t: DownloadKind) => ilkKurulumStore.eksikler.some((o) => o.tur === t);
		if (tur === 'anlam' && acik && eksik('llama') && !secili.includes('llama'))
			degistir('llama', true);
		if (tur === 'llama' && !acik && secili.includes('anlam')) degistir('anlam', false);
	}
</script>

<Dialog.Root
	open={ilkKurulumStore.pencere}
	onOpenChange={(acik) => {
		if (!acik) ilkKurulumStore.sec([]);
	}}
>
	<Dialog.Content class="sm:max-w-lg">
		<Dialog.Header>
			<Dialog.Title>Akıllı özellikleri indir</Dialog.Title>
			<Dialog.Description>
				Bu özellikler bilgisayarınızda, internetsiz çalışır ve sohbet modeli (LLM) gerektirmez.
				İndirme arka planda sürer; bu sırada yazmaya devam edebilirsiniz.
			</Dialog.Description>
		</Dialog.Header>
		<ul class="divide-y rounded-md border">
			{#each ilkKurulumStore.eksikler as o (o.tur)}
				<li>
					<label class="flex cursor-pointer items-start gap-3 px-3 py-2">
						<input
							type="checkbox"
							class="accent-primary mt-1 size-4 shrink-0"
							checked={secili.includes(o.tur)}
							onchange={(e) => bilgeKurali(o.tur, e.currentTarget.checked)}
						/>
						<span class="min-w-0 flex-1">
							<span class="block text-sm font-medium">{o.ad}</span>
							<span class="text-muted-foreground block text-xs">{o.aciklama}</span>
						</span>
						<span class="text-muted-foreground shrink-0 text-xs tabular-nums">
							{o.tur === 'llama' ? '≈ ' : ''}{formatBytes(o.boyut)}
						</span>
					</label>
				</li>
			{/each}
		</ul>
		<p class="text-muted-foreground text-xs">
			Hepsini sonradan Ayarlar › Model Merkezi’nden indirebilir ya da silebilirsiniz. Sohbet modeli
			de oradan kurulur.
		</p>
		<Dialog.Footer>
			<Button variant="ghost" onclick={() => ilkKurulumStore.sec([])}>Şimdi değil</Button>
			<Button disabled={secili.length === 0} onclick={() => ilkKurulumStore.sec(secili)}>
				<DownloadIcon />
				{secili.length === 0 ? 'İndir' : `Seçilenleri indir (${formatBytes(toplam)})`}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>

{#if ilkKurulumStore.simdiki && !kartKapali}
	<div
		class="bg-popover text-popover-foreground fixed bottom-10 left-3 z-40 w-72 rounded-lg border p-3 shadow-lg"
		role="status"
	>
		<div class="flex items-center justify-between gap-2">
			<span class="text-xs font-medium">
				Modeller indiriliyor · {ilkKurulumStore.bitenler + 1}/{ilkKurulumStore.toplam}
			</span>
			<button
				type="button"
				class="text-muted-foreground hover:text-foreground text-[11px]"
				onclick={() => (kartKapali = true)}
			>
				Gizle
			</button>
		</div>
		<p class="text-muted-foreground mt-1 truncate text-[11px]">
			{ilkKurulumStore.simdiki.ad} · %{ilkKurulumStore.yuzde}
		</p>
		<Progress value={ilkKurulumStore.yuzde} class="mt-1.5" />
		{#if ilkKurulumStore.sira.length > 1}
			<button
				type="button"
				class="text-muted-foreground hover:text-foreground mt-1.5 text-[11px] underline underline-offset-2"
				onclick={() => ilkKurulumStore.durdur()}
			>
				Bundan sonrakileri indirme
			</button>
		{/if}
	</div>
{/if}
