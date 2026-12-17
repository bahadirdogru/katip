<script lang="ts">
	// Model Merkezi'ndeki dil bilgisi modeli: indirme, ilerleme, silme.
	import { onMount } from 'svelte';
	import DownloadIcon from '@lucide/svelte/icons/download';
	import { dilbilgisiIndir, dilbilgisiSil } from '$lib/api';
	import { Badge } from '$lib/components/ui/badge';
	import { Button } from '$lib/components/ui/button';
	import { Progress } from '$lib/components/ui/progress';
	import { dilBilgisiStore } from '$lib/stores/dilBilgisiStore.svelte';
	import { DownloadTracker } from './downloadTracker.svelte';
	import { errText, formatBytes } from './format';

	const indirme = new DownloadTracker('dilbilgisi', { onDone: () => void dilBilgisiStore.yenile() });
	let silmeOnayi = $state(false);
	let hata = $state('');

	onMount(() => {
		void dilBilgisiStore.yenile();
		void indirme.attach();
		return () => indirme.detach();
	});

	async function indir() {
		hata = '';
		indirme.begin('Başlatılıyor...');
		try {
			await dilbilgisiIndir();
			indirme.started();
		} catch (e) {
			indirme.fail(errText(e));
		}
	}

	async function sil() {
		silmeOnayi = false;
		hata = '';
		try {
			await dilbilgisiSil();
		} catch (e) {
			hata = errText(e);
		}
		await dilBilgisiStore.yenile();
	}
</script>

<section>
	<h3 class="mb-2 text-sm font-medium">Dil bilgisi denetimi</h3>
	<div class="rounded-lg border p-3">
		<div class="flex items-start justify-between gap-3">
			<div class="min-w-0 flex-1">
				<div class="flex flex-wrap items-center gap-1.5">
					<span class="text-sm font-medium">GECTurk</span>
					{#if dilBilgisiStore.kurulu}
						<Badge>Kurulu</Badge>
					{/if}
					{#if dilBilgisiStore.boyut > 0}
						<Badge variant="secondary">{formatBytes(dilBilgisiStore.boyut)}</Badge>
					{/if}
				</div>
				<p class="text-muted-foreground mt-1 text-xs">
					Ayrı/bitişik yazılan “de”, “ki”, “mi” ve birleşik kelimeler gibi yazım kurallarını denetler.
					AI sunucusu gerekmez. Düzeltmeler panelinden çalıştırılır.
				</p>
			</div>
			<div class="flex shrink-0 gap-1">
				{#if indirme.active}
					<span class="text-muted-foreground text-xs tabular-nums">%{indirme.percent}</span>
				{:else if dilBilgisiStore.kurulu && silmeOnayi}
					<Button size="xs" variant="destructive" onclick={sil}>Sil</Button>
					<Button size="xs" variant="ghost" onclick={() => (silmeOnayi = false)}>Vazgeç</Button>
				{:else if dilBilgisiStore.kurulu}
					<Button
						size="xs"
						variant="ghost"
						class="text-destructive hover:text-destructive hover:bg-destructive/10"
						disabled={dilBilgisiStore.denetleniyor}
						onclick={() => (silmeOnayi = true)}
					>
						Sil
					</Button>
				{:else}
					<Button size="sm" variant="outline" disabled={!dilBilgisiStore.masaustu} onclick={indir}>
						<DownloadIcon /> İndir
					</Button>
				{/if}
			</div>
		</div>
		{#if indirme.active}
			<div class="mt-2 space-y-1">
				<Progress value={indirme.percent} />
				<p class="text-muted-foreground text-[11px]">{indirme.status}</p>
			</div>
		{/if}
		{#if hata || indirme.error}
			<p class="text-destructive mt-2 text-xs" role="alert">{hata || indirme.error}</p>
		{/if}
	</div>
</section>
