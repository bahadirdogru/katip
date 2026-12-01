<script lang="ts">
	// "Kaynaklar" sekmesi: sözlük verisinin kaynakları, lisansları ve kayıt sayıları
	// (docs/kaynaklar.md ve veri/README.md dosyalarının uygulama içi karşılığı).
	import ExternalLinkIcon from '@lucide/svelte/icons/external-link';
	import { openUrl } from '@tauri-apps/plugin-opener';
	import { sozlukIstatistik, type Istatistik, type KaynakKaydi, type Sayim } from '$lib/api';
	import { ScrollArea } from '$lib/components/ui/scroll-area';
	import { dilStore } from '$lib/stores/dilStore.svelte';
	import { errorText, toastStore } from '$lib/stores/toastStore.svelte';

	const sayi = new Intl.NumberFormat('tr-TR');

	const SAYIM_ADLARI: [keyof Sayim, string][] = [
		['madde', 'madde'],
		['tanim', 'tanım'],
		['esAnlam', 'eş anlam'],
		['zitAnlam', 'zıt anlam'],
		['deyim', 'deyim'],
		['atasozu', 'atasözü'],
		['yazim', 'yazım'],
		['yanlis', 'yazım yanlışı'],
		['cekim', 'çekimli biçim'],
		['birlesik', 'birleşik söz'],
		['koken', 'köken'],
		['siklik', 'sıklık'],
		['etkisiz', 'etkisiz kelime'],
		['ozelAd', 'özel ad'],
		['bulmaca', 'bulmaca']
	];

	const OZET: [keyof Sayim, string][] = [
		['madde', 'madde'],
		['tanim', 'tanım'],
		['esAnlam', 'eş anlam çifti'],
		['zitAnlam', 'zıt anlam çifti'],
		['deyim', 'deyim'],
		['atasozu', 'atasözü'],
		['yazim', 'yazım kaydı'],
		['ozelAd', 'özel ad']
	];

	let istatistik = $state.raw<Istatistik | null>(null);
	let hata = $state<string | null>(null);

	let kaynaklar = $derived((dilStore.kaynaklar ?? []).filter((k) => k.dahil));

	$effect(() => {
		let gecerli = true;
		Promise.all([sozlukIstatistik(), dilStore.kaynaklariYukle()])
			.then(([ist]) => {
				if (!gecerli) return;
				istatistik = ist;
				hata = dilStore.kaynaklar ? null : 'Kaynak listesi yüklenemedi.';
			})
			.catch((e: unknown) => {
				if (gecerli) hata = errorText(e);
			});
		return () => {
			gecerli = false;
		};
	});

	function katkilar(k: KaynakKaydi): string {
		return SAYIM_ADLARI.filter(([alan]) => k.sayim[alan] > 0)
			.map(([alan, ad]) => `${sayi.format(k.sayim[alan])} ${ad}`)
			.join(' · ');
	}

	function baglantiMi(url: string): boolean {
		return url.startsWith('https://');
	}

	async function ac(url: string) {
		try {
			await openUrl(url);
		} catch {
			toastStore.warning('Tarayıcı açılamadı.');
		}
	}
</script>

{#snippet baglanti(url: string, metin: string)}
	<button
		type="button"
		class="hover:text-foreground inline-flex max-w-full items-center gap-0.5 underline-offset-2 outline-none hover:underline focus-visible:underline"
		title={url}
		onclick={() => ac(url)}
	>
		<span class="truncate">{metin}</span>
		<ExternalLinkIcon class="size-3 shrink-0" />
	</button>
{/snippet}

<ScrollArea class="h-full min-h-0">
	<div class="flex w-full min-w-0 flex-col gap-3 px-3 py-3 text-xs">
		<div>
			<h3 class="text-sm font-semibold">Dil verisinin kaynakları</h3>
			<p class="text-muted-foreground mt-1 leading-snug">
				Sözlük, açık kaynaklardan derlenmiş çevrimdışı bir veritabanıdır; internet ya da yapay zekâ
				modeli gerekmez. Derleme tek bir lisans taşımaz: her kayıt geldiği kaynağın lisansını korur.
			</p>
		</div>

		{#if hata}
			<div class="py-6 text-center">
				<p class="text-sm font-medium">Sözlük kullanılamıyor</p>
				<p class="text-muted-foreground mt-1 break-words">{hata}</p>
			</div>
		{:else}
			{#if istatistik}
				{@const ist = istatistik}
				<dl class="grid grid-cols-2 gap-x-3 gap-y-1 rounded-md border px-2.5 py-2">
					{#each OZET as [alan, ad] (alan)}
						<div class="flex items-baseline justify-between gap-2">
							<dt class="text-muted-foreground truncate">{ad}</dt>
							<dd class="font-medium tabular-nums">{sayi.format(ist[alan])}</dd>
						</div>
					{/each}
				</dl>
			{/if}

			<ul class="flex flex-col gap-2">
				{#each kaynaklar as k (k.kod)}
					<li class="rounded-md border px-2.5 py-2">
						<div class="flex flex-wrap items-start justify-between gap-x-2 gap-y-1">
							<h4 class="min-w-0 text-[13px] leading-snug font-medium break-words">{k.ad}</h4>
							<span
								class="bg-secondary text-secondary-foreground max-w-full rounded px-1.5 py-0.5 text-[10px] leading-snug font-medium break-words"
							>
								<span class="sr-only">Lisans:</span>
								{k.lisans}
							</span>
						</div>
						{#if k.atif && k.atif !== k.ad}
							<p class="text-muted-foreground mt-1 leading-snug break-words">{k.atif}</p>
						{/if}
						{#if k.notlar}
							<p class="text-muted-foreground mt-1 leading-snug break-words">{k.notlar}</p>
						{/if}
						{#if katkilar(k)}
							<p class="mt-1 leading-snug tabular-nums">{katkilar(k)}</p>
						{/if}
						<p class="text-muted-foreground mt-1 flex flex-wrap items-center gap-x-3 gap-y-0.5 text-[11px]">
							{#if baglantiMi(k.url)}
								{@render baglanti(k.url, k.url.replace(/^https:\/\//, ''))}
							{:else if k.url}
								<span class="truncate font-mono" title={k.url}>{k.url}</span>
							{/if}
							{#if baglantiMi(k.lisansUrl)}
								{@render baglanti(k.lisansUrl, 'lisans metni')}
							{/if}
							{#if k.tarih}
								<span>alındı: {k.tarih.slice(0, 10)}</span>
							{/if}
						</p>
					</li>
				{/each}
			</ul>

			<div class="rounded-md border px-2.5 py-2">
				<h4 class="text-[13px] font-medium">Biçimbilim</h4>
				<p class="text-muted-foreground mt-1 leading-snug">
					Kök ve ek çözümlemesi, çekim tabloları, heceleme ve ASCII → Türkçe dönüşümü
					<span class="text-foreground">akana-core</span> kitaplığıyla, Zemberek'in sözlüğü ve
					biçim dizimi kuralları üzerinde çalışır.
				</p>
			</div>

			<p class="text-muted-foreground/80 text-[11px] leading-snug">
				Ayrıntılı atıf ve lisans metinleri için depodaki docs/kaynaklar.md ve veri/README.md
				dosyalarına bakın.
			</p>
		{/if}
	</div>
</ScrollArea>
