<script lang="ts">
	// Model Merkezi'nde LLM'siz küçük bir modelin kartı: indirme, ilerleme, silme.
	import { onMount, type Snippet } from 'svelte';
	import DownloadIcon from '@lucide/svelte/icons/download';
	import { Badge } from '$lib/components/ui/badge';
	import { Button } from '$lib/components/ui/button';
	import { Progress } from '$lib/components/ui/progress';
	import { DownloadTracker, type DownloadKind } from './downloadTracker.svelte';
	import { errText, formatBytes } from './format';

	interface Props {
		tur: DownloadKind;
		ad: string;
		aciklama: string;
		kurulu: boolean | null;
		boyut: number;
		masaustu: boolean;
		/** Model kullanılırken silinmesin */
		mesgul?: boolean;
		indir: () => Promise<void>;
		sil: () => Promise<void>;
		yenile: () => Promise<void>;
		/** Açıklamanın altına ek bilgi (lisans notu vb.) */
		ek?: Snippet;
	}

	let { tur, ad, aciklama, kurulu, boyut, masaustu, mesgul = false, indir, sil, yenile, ek }: Props =
		$props();

	// svelte-ignore state_referenced_locally
	const indirme = new DownloadTracker(tur, { onDone: () => void yenile() });
	let silmeOnayi = $state(false);
	let hata = $state('');

	onMount(() => {
		void yenile();
		void indirme.attach();
		return () => indirme.detach();
	});

	async function indirmeyiBaslat() {
		hata = '';
		indirme.begin('Başlatılıyor...');
		try {
			await indir();
			indirme.started();
		} catch (e) {
			indirme.fail(errText(e));
		}
	}

	async function silmeyiOnayla() {
		silmeOnayi = false;
		hata = '';
		try {
			await sil();
		} catch (e) {
			hata = errText(e);
		}
		await yenile();
	}
</script>

<div class="rounded-lg border p-3">
	<div class="flex items-start justify-between gap-3">
		<div class="min-w-0 flex-1">
			<div class="flex flex-wrap items-center gap-1.5">
				<span class="text-sm font-medium">{ad}</span>
				{#if kurulu}
					<Badge>Kurulu</Badge>
				{/if}
				{#if boyut > 0}
					<Badge variant="secondary">{formatBytes(boyut)}</Badge>
				{/if}
			</div>
			<p class="text-muted-foreground mt-1 text-xs">{aciklama}</p>
			{@render ek?.()}
		</div>
		<div class="flex shrink-0 gap-1">
			{#if indirme.active}
				<span class="text-muted-foreground text-xs tabular-nums">%{indirme.percent}</span>
			{:else if kurulu && silmeOnayi}
				<Button size="xs" variant="destructive" onclick={silmeyiOnayla}>Sil</Button>
				<Button size="xs" variant="ghost" onclick={() => (silmeOnayi = false)}>Vazgeç</Button>
			{:else if kurulu}
				<Button
					size="xs"
					variant="ghost"
					class="text-destructive hover:text-destructive hover:bg-destructive/10"
					disabled={mesgul}
					onclick={() => (silmeOnayi = true)}
				>
					Sil
				</Button>
			{:else}
				<Button size="sm" variant="outline" disabled={!masaustu} onclick={indirmeyiBaslat}>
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
