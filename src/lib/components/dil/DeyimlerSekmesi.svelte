<script lang="ts">
	// "Deyimler" sekmesi: deyim ve atasözlerinde tam metin araması, rastgele atasözü.
	import type { Editor } from '@tiptap/core';
	import ShuffleIcon from '@lucide/svelte/icons/shuffle';
	import { sozlukDeyimAra, sozlukRastgeleAtasozu, type Soz, type SozTipi } from '$lib/api';
	import { Button } from '$lib/components/ui/button';
	import { ScrollArea } from '$lib/components/ui/scroll-area';
	import { errorText } from '$lib/stores/toastStore.svelte';
	import AramaKutusu from './AramaKutusu.svelte';
	import { metneEkle } from './islemler';
	import SozKarti from './SozKarti.svelte';

	interface Props {
		editor: Editor;
	}

	let { editor }: Props = $props();

	type Suzgec = 'tumu' | SozTipi;
	const SUZGECLER: { deger: Suzgec; ad: string }[] = [
		{ deger: 'tumu', ad: 'Tümü' },
		{ deger: 'deyim', ad: 'Deyim' },
		{ deger: 'atasozu', ad: 'Atasözü' }
	];
	const GECIKME_MS = 250;
	const SINIR = 100;

	let sorgu = $state('');
	let suzgec = $state<Suzgec>('tumu');
	let sonuclar = $state.raw<Soz[] | null>(null);
	/** Sonuçların ait olduğu sorgu (boş durum iletisi için) */
	let aranan = $state('');
	let rastgele = $state.raw<Soz | null>(null);
	let yukleniyor = $state(false);
	let hata = $state<string | null>(null);

	let zamanlayici: ReturnType<typeof setTimeout> | undefined;
	let istekNo = 0;

	async function ara(metin: string, tip: Suzgec) {
		const temiz = metin.trim();
		const no = ++istekNo;
		if (temiz.length < 2) {
			sonuclar = null;
			aranan = '';
			yukleniyor = false;
			return;
		}
		yukleniyor = true;
		try {
			const liste = await sozlukDeyimAra(temiz, tip === 'tumu' ? undefined : tip, SINIR);
			if (no !== istekNo) return;
			sonuclar = liste;
			aranan = temiz;
			hata = null;
		} catch (e) {
			if (no !== istekNo) return;
			hata = errorText(e);
		} finally {
			if (no === istekNo) yukleniyor = false;
		}
	}

	function zamanla(metin: string) {
		clearTimeout(zamanlayici);
		zamanlayici = setTimeout(() => ara(metin, suzgec), GECIKME_MS);
	}

	function hemenAra(metin: string) {
		clearTimeout(zamanlayici);
		void ara(metin, suzgec);
	}

	function suzgecSec(deger: Suzgec) {
		suzgec = deger;
		hemenAra(sorgu);
	}

	async function rastgeleGetir() {
		try {
			rastgele = await sozlukRastgeleAtasozu();
			hata = null;
		} catch (e) {
			hata = errorText(e);
		}
	}

	$effect(() => () => clearTimeout(zamanlayici));
</script>

<div class="flex h-full min-h-0 flex-col">
	<div class="flex shrink-0 flex-col gap-2 border-b px-3 py-2">
		<AramaKutusu
			bind:value={sorgu}
			etiket="Deyim ve atasözlerinde ara"
			placeholder="Deyim ya da atasözü ara…"
			{yukleniyor}
			onDegis={zamanla}
			onAra={hemenAra}
		/>
		<div class="flex items-center gap-1">
			<div class="flex items-center gap-1" role="group" aria-label="Tür süzgeci">
				{#each SUZGECLER as secenek (secenek.deger)}
					<button
						type="button"
						aria-pressed={suzgec === secenek.deger}
						class="focus-visible:ring-ring/50 rounded-full border px-2 py-0.5 text-[11px] outline-none focus-visible:ring-2 {suzgec ===
						secenek.deger
							? 'bg-foreground text-background border-transparent'
							: 'text-muted-foreground hover:bg-muted'}"
						onclick={() => suzgecSec(secenek.deger)}
					>
						{secenek.ad}
					</button>
				{/each}
			</div>
			<Button
				variant="ghost"
				size="xs"
				class="text-muted-foreground ml-auto text-[11px]"
				onclick={rastgeleGetir}
			>
				<ShuffleIcon /> Rastgele atasözü
			</Button>
		</div>
	</div>

	<ScrollArea class="min-h-0 flex-1">
		<div class="w-full min-w-0 px-3 py-2" aria-live="polite" aria-busy={yukleniyor}>
			{#if hata}
				<div class="py-8 text-center">
					<p class="text-sm font-medium">Sözlük kullanılamıyor</p>
					<p class="text-muted-foreground mt-1 text-xs break-words">{hata}</p>
				</div>
			{:else}
				{#if rastgele}
					<div class="bg-muted/40 mb-2 rounded-md border px-2 py-1">
						<p class="text-muted-foreground pt-1 text-[10px] font-medium tracking-wide uppercase">
							Rastgele atasözü
						</p>
						{#key rastgele.id}
							<ul>
								<SozKarti soz={rastgele} acik onEkle={(m) => metneEkle(editor, m)} />
							</ul>
						{/key}
					</div>
				{/if}

				{#if sonuclar === null}
					{#if !rastgele}
						<p class="text-muted-foreground py-8 text-center text-xs">
							Bir sözcük ya da söz parçası yazın: “damlaya”, “göz at”, “sabır”…
						</p>
					{/if}
				{:else if sonuclar.length === 0}
					<p class="text-muted-foreground py-8 text-center text-xs">
						“{aranan}” için sonuç yok.
					</p>
				{:else}
					<p class="text-muted-foreground pb-1 text-[11px]">
						{sonuclar.length === SINIR ? `İlk ${SINIR} sonuç` : `${sonuclar.length} sonuç`}
					</p>
					<ul class="divide-border/60 flex flex-col divide-y">
						{#each sonuclar as soz (soz.id)}
							<SozKarti {soz} acik tipGoster={suzgec === 'tumu'} onEkle={(m) => metneEkle(editor, m)} />
						{/each}
					</ul>
				{/if}
			{/if}
		</div>
	</ScrollArea>
</div>
