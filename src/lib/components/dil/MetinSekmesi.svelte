<script lang="ts">
	// "Metin" sekmesi: belgenin tamamı üzerinde çalışan araçlar —
	// istatistikler, tekrarlanan kökler ve seçimi ASCII'den Türkçe karakterlere çevirme.
	import type { Editor } from '@tiptap/core';
	import type { Node as PMNode } from '@tiptap/pm/model';
	import RefreshCwIcon from '@lucide/svelte/icons/refresh-cw';
	import {
		dilDeasciify,
		dilKokSayimi,
		sozlukMetinIstatistigi,
		type KokSayimi,
		type MetinIstatistigi
	} from '$lib/api';
	import { Button } from '$lib/components/ui/button';
	import { ScrollArea } from '$lib/components/ui/scroll-area';
	import { Switch } from '$lib/components/ui/switch';
	import {
		araligiSec,
		bicimleriBul,
		kelimeAnahtari,
		parcalariDegistir,
		secimParcalari,
		type MetinParcasi
	} from '$lib/editor/kelime';
	import { aiStore } from '$lib/stores/aiStore.svelte';
	import { dilStore } from '$lib/stores/dilStore.svelte';
	import { errorText, toastStore } from '$lib/stores/toastStore.svelte';
	import Bolum from './Bolum.svelte';
	import SozKarti from './SozKarti.svelte';

	interface Props {
		editor: Editor;
	}

	let { editor }: Props = $props();

	const KOK_SINIRI = 400;
	const GORUNEN = 60;
	const EN_AZ_SECENEKLERI = [2, 3, 5, 10];
	const BUYUK_BELGE = 40_000;
	const kimlik = $props.id();

	// --- İstatistikler ---
	let istatistik = $state.raw<MetinIstatistigi | null>(null);
	let istatistikHatasi = $state<string | null>(null);
	let istatistikAcik = $state(true);
	let tumSozler = $state(false);
	const GORUNEN_SOZ = 20;

	let olcumler = $derived.by(() => {
		if (!istatistik) return [];
		const farkli = (tip: string) => istatistik?.sozler.filter((s) => s.soz.tip === tip).length ?? 0;
		const { kelime, harf, kavram, deyim, atasozu } = istatistik;
		return [
			{ ad: 'kelime', deger: kelime, aciklama: 'Boşlukla ayrılmış kelimeler' },
			{ ad: 'harf', deger: harf, aciklama: 'Rakam, boşluk ve noktalama sayılmaz' },
			{
				ad: 'farklı kavram',
				deger: kavram,
				aciklama: 'Sözlükte tanımı olan farklı kelimeler; çekimli biçimler tek sayılır, etkisiz kelimeler (ve, bir, bu…) sayılmaz'
			},
			{ ad: 'deyim', deger: deyim, aciklama: `${farkli('deyim')} farklı deyim` },
			{ ad: 'atasözü', deger: atasozu, aciklama: `${farkli('atasozu')} farklı atasözü` }
		];
	});
	let gorunenSozler = $derived(
		tumSozler ? (istatistik?.sozler ?? []) : (istatistik?.sozler ?? []).slice(0, GORUNEN_SOZ)
	);

	async function istatistikCikar(no: number) {
		try {
			const sonuc = await sozlukMetinIstatistigi(belgeMetni());
			if (no !== istekNo) return;
			istatistik = sonuc;
			istatistikHatasi = null;
		} catch (e) {
			if (no === istekNo) istatistikHatasi = errorText(e);
		}
	}

	// --- Tekrarlanan kökler ---
	let sayimlar = $state.raw<KokSayimi[] | null>(null);
	let etkisiz = $state.raw<Set<string> | null>(null);
	let etkisiziGizle = $state(true);
	let enAz = $state(2);
	let hepsi = $state(false);
	let yukleniyor = $state(false);
	let hata = $state<string | null>(null);
	let koklerAcik = $state(true);
	let asciiAcik = $state(true);

	let sayilanBelge: PMNode | null = null;
	let istekNo = 0;
	/** Kök başına sıradaki geçiş (tıkladıkça ilerler) */
	let gezinme: { kok: string; sira: number } | null = null;
	let konumNotu = $state<{ kok: string; sira: number; toplam: number } | null>(null);

	function belgeMetni(): string {
		return editor.getText({ blockSeparator: '\n' });
	}

	async function say() {
		const belge = editor.state.doc;
		sayilanBelge = belge;
		const no = ++istekNo;
		yukleniyor = true;
		void istatistikCikar(no);
		try {
			const [liste, stop] = await Promise.all([
				dilKokSayimi(belgeMetni(), KOK_SINIRI),
				dilStore.etkisizKelimeler().catch(() => null)
			]);
			if (no !== istekNo) return;
			sayimlar = liste;
			if (stop) etkisiz = stop;
			hata = null;
		} catch (e) {
			if (no !== istekNo) return;
			hata = errorText(e);
		} finally {
			if (no === istekNo) yukleniyor = false;
		}
	}

	// Sekme açıldığında ve belge değiştikçe (yazma durunca) yeniden say.
	$effect(() => {
		void aiStore.editorTick;
		if (!dilStore.masaustu) return;
		const belge = editor.state.doc;
		if (sayilanBelge && belge.eq(sayilanBelge)) return;
		const gecikme = sayilanBelge === null ? 0 : belge.content.size > BUYUK_BELGE ? 2500 : 900;
		const zamanlayici = setTimeout(say, gecikme);
		return () => clearTimeout(zamanlayici);
	});

	function etkisizMi(s: KokSayimi): boolean {
		if (!etkisiz) return false;
		const kok = kelimeAnahtari(s.kok);
		if (etkisiz.has(kok)) return true;
		// Fiil kökleri mastar gelir ("olmak"); listede gövde ("ol") ya da çekimli biçimler bulunur.
		if (s.tur === 'Fiil' && etkisiz.has(kok.replace(/m[ae]k$/, ''))) return true;
		return s.bicimler.length > 0 && s.bicimler.every((b) => etkisiz?.has(kelimeAnahtari(b)));
	}

	let suzulmus = $derived(
		(sayimlar ?? []).filter((s) => s.adet >= enAz && !(etkisiziGizle && etkisizMi(s)))
	);
	let gorunen = $derived(hepsi ? suzulmus : suzulmus.slice(0, GORUNEN));
	let enCok = $derived(suzulmus.reduce((m, s) => Math.max(m, s.adet), 1));

	function sonrakiGecis(s: KokSayimi) {
		const gecisler = bicimleriBul(editor.state.doc, [s.kok, ...s.bicimler]);
		if (gecisler.length === 0) {
			toastStore.info(`«${s.kok}» metinde bulunamadı (metin değişmiş olabilir).`);
			return;
		}
		let sira: number;
		if (gezinme?.kok === s.kok) {
			sira = (gezinme.sira + 1) % gecisler.length;
		} else {
			// İmleçten sonraki ilk geçişten başla.
			const imlec = editor.state.selection.to;
			const ilk = gecisler.findIndex((g) => g.from >= imlec);
			sira = ilk === -1 ? 0 : ilk;
		}
		gezinme = { kok: s.kok, sira };
		konumNotu = { kok: s.kok, sira: sira + 1, toplam: gecisler.length };
		araligiSec(editor, gecisler[sira]);
	}

	// --- ASCII → Türkçe ---
	interface Onizleme {
		belge: PMNode;
		parcalar: MetinParcasi[];
		yeniler: string[];
		once: string;
		sonra: string;
		degisenSayisi: number;
	}

	const ONIZLEME_SINIRI = 400;

	let onizleme = $state.raw<Onizleme | null>(null);
	let asciiNotu = $state<string | null>(null);
	let asciiCalisiyor = $state(false);
	let secimVar = $derived.by(() => {
		void aiStore.editorTick;
		return !editor.state.selection.empty;
	});

	function kisalt(s: string): string {
		return s.length > ONIZLEME_SINIRI ? s.slice(0, ONIZLEME_SINIRI) + '…' : s;
	}

	async function asciiCevir() {
		const parcalar = secimParcalari(editor.state);
		const belge = editor.state.doc;
		onizleme = null;
		asciiNotu = null;
		if (parcalar.length === 0) {
			asciiNotu = 'Önce metinde çevrilecek bölümü seçin.';
			return;
		}
		asciiCalisiyor = true;
		try {
			// Parçalar satır sonuyla ayrılır; çevirici satır yapısını korur.
			const yeniler = (await dilDeasciify(parcalar.map((p) => p.metin).join('\n'))).split('\n');
			if (yeniler.length !== parcalar.length) {
				asciiNotu = 'Seçim çevrilemedi; daha küçük bir bölüm seçip yeniden deneyin.';
				return;
			}
			const degisenSayisi = degisenKelimeSayisi(parcalar, yeniler);
			if (degisenSayisi === 0) {
				asciiNotu = 'Seçimde değiştirilecek bir şey yok; metin zaten Türkçe karakterlerle yazılmış.';
				return;
			}
			onizleme = {
				belge,
				parcalar,
				yeniler,
				once: kisalt(parcalar.map((p) => p.metin).join('')),
				sonra: kisalt(yeniler.join('')),
				degisenSayisi
			};
		} catch (e) {
			asciiNotu = errorText(e);
		} finally {
			asciiCalisiyor = false;
		}
	}

	/** Değişen kelime sayısı (yaklaşık: boşlukla ayrılmış parçalar karşılaştırılır). */
	function degisenKelimeSayisi(parcalar: MetinParcasi[], yeniler: string[]): number {
		const once = parcalar.map((p) => p.metin).join('').split(/\s+/);
		const sonra = yeniler.join('').split(/\s+/);
		let n = 0;
		for (let i = 0; i < Math.max(once.length, sonra.length); i++) if (once[i] !== sonra[i]) n++;
		return n;
	}

	function asciiUygula() {
		if (!onizleme) return;
		if (!editor.state.doc.eq(onizleme.belge)) {
			onizleme = null;
			asciiNotu = 'Metin bu arada değişti; bölümü yeniden seçip tekrar deneyin.';
			return;
		}
		const { parcalar, yeniler, degisenSayisi } = onizleme;
		onizleme = null;
		if (parcalariDegistir(editor, parcalar, yeniler)) {
			toastStore.success(`${degisenSayisi} kelime Türkçe karakterlere çevrildi (geri almak için Ctrl+Z).`);
		}
	}
</script>

<ScrollArea class="h-full min-h-0">
	<div class="w-full min-w-0">
		<Bolum baslik="İstatistikler" bind:acik={istatistikAcik}>
			{#if istatistikHatasi}
				<p class="text-muted-foreground text-xs">{istatistikHatasi}</p>
			{:else if istatistik === null}
				<p class="text-muted-foreground text-xs">Sayılıyor…</p>
			{:else}
				<dl class="grid grid-cols-3 gap-x-2 gap-y-2">
					{#each olcumler as o (o.ad)}
						<div class="flex flex-col-reverse" title={o.aciklama}>
							<dt class="text-muted-foreground text-[11px]">{o.ad}</dt>
							<dd class="text-base leading-tight font-semibold tabular-nums">
								{o.deger.toLocaleString('tr-TR')}
							</dd>
						</div>
					{/each}
				</dl>
				{#if istatistik.sozler.length > 0}
					<ul class="mt-2 border-t pt-1" aria-label="Metinde geçen deyim ve atasözleri">
						{#each gorunenSozler as s (s.soz.id)}
							<SozKarti soz={s.soz} tipGoster />
							<li class="text-muted-foreground -mt-1 pb-1.5 pl-4 text-[11px] break-words">
								{s.adet} kez: {s.bicimler.map((b) => `“${b}”`).join(', ')}
							</li>
						{/each}
					</ul>
					{#if istatistik.sozler.length > GORUNEN_SOZ}
						<button
							type="button"
							class="text-muted-foreground hover:text-foreground text-[11px] underline-offset-2 hover:underline"
							onclick={() => (tumSozler = !tumSozler)}
						>
							{tumSozler ? 'daha az göster' : `tümünü göster (${istatistik.sozler.length})`}
						</button>
					{/if}
				{/if}
			{/if}
		</Bolum>

		<Bolum baslik="Tekrarlanan kökler" sayi={sayimlar ? suzulmus.length : undefined} bind:acik={koklerAcik}>
			<div class="flex flex-col gap-2">
				<p class="text-muted-foreground text-[11px] leading-snug">
					Kelimeler köklerine indirgenip sayılır (“gözler”, “gözümüz” → göz). Bir köke tıklayınca
					metindeki sıradaki geçişi seçilir.
				</p>
				<div class="flex flex-wrap items-center gap-x-3 gap-y-1.5">
					<div class="flex items-center gap-1.5">
						<Switch id="{kimlik}-etkisiz" size="sm" bind:checked={etkisiziGizle} />
						<label
							for="{kimlik}-etkisiz"
							class="text-muted-foreground cursor-pointer text-[11px] select-none"
							title="ve, bir, bu, için gibi her metinde sık geçen sözcükler"
						>
							etkisiz kelimeleri gizle
						</label>
					</div>
					<label class="text-muted-foreground flex items-center gap-1 text-[11px]">
						en az
						<select
							bind:value={enAz}
							class="border-input bg-background text-foreground focus-visible:ring-ring/50 h-6 rounded border px-1 text-[11px] outline-none focus-visible:ring-2"
						>
							{#each EN_AZ_SECENEKLERI as n (n)}
								<option value={n}>{n}</option>
							{/each}
						</select>
						kez
					</label>
					<Button
						variant="ghost"
						size="xs"
						class="text-muted-foreground ml-auto text-[11px]"
						disabled={yukleniyor}
						onclick={say}
					>
						<RefreshCwIcon class={yukleniyor ? 'animate-spin' : ''} /> Yenile
					</Button>
				</div>

				{#if hata}
					<p class="text-muted-foreground text-xs">{hata}</p>
				{:else if sayimlar === null}
					<p class="text-muted-foreground text-xs">Sayılıyor…</p>
				{:else if suzulmus.length === 0}
					<p class="text-muted-foreground py-3 text-center text-xs">
						{sayimlar.length === 0 ? 'Metin boş.' : `En az ${enAz} kez geçen kök yok.`}
					</p>
				{:else}
					<ul class="flex flex-col" aria-label="Tekrarlanan kökler">
						{#each gorunen as s (s.kok + '|' + s.tur)}
							<li>
								<button
									type="button"
									class="hover:bg-muted/70 focus-visible:bg-muted group/kok relative -mx-1 grid w-[calc(100%+0.5rem)] grid-cols-[minmax(0,1fr)_auto] items-baseline gap-x-2 rounded px-1 py-1 text-left outline-none"
									title="Metinde sıradaki geçişe git"
									onclick={() => sonrakiGecis(s)}
								>
									<span class="min-w-0">
										<span class="text-[13px] font-medium">{s.kok}</span>
										<span class="text-muted-foreground text-[11px]">{s.tur.toLocaleLowerCase('tr-TR')}</span>
										{#if konumNotu?.kok === s.kok}
											<span class="text-muted-foreground text-[11px] tabular-nums">
												· {konumNotu.sira}/{konumNotu.toplam}
											</span>
										{/if}
									</span>
									<span class="text-xs font-medium tabular-nums">{s.adet}</span>
									<span class="text-muted-foreground col-span-2 truncate text-[11px]">
										{s.bicimler.join(', ')}
									</span>
									<span
										class="bg-foreground/15 group-hover/kok:bg-foreground/30 absolute bottom-0 left-1 h-px"
										style="width: calc({(s.adet / enCok) * 100}% - 0.5rem);"
										aria-hidden="true"
									></span>
								</button>
							</li>
						{/each}
					</ul>
					{#if suzulmus.length > GORUNEN}
						<button
							type="button"
							class="text-muted-foreground hover:text-foreground self-start text-[11px] underline-offset-2 hover:underline"
							onclick={() => (hepsi = !hepsi)}
						>
							{hepsi ? 'daha az göster' : `tümünü göster (${suzulmus.length})`}
						</button>
					{/if}
				{/if}
			</div>
		</Bolum>

		<Bolum baslik="ASCII → Türkçe" bind:acik={asciiAcik}>
			<div class="flex flex-col gap-2">
				<p class="text-muted-foreground text-[11px] leading-snug">
					Türkçe karakter olmadan yazılmış seçimi düzeltir (“cok guzel” → “çok güzel”). Öneridir;
					uygulamadan önce önizleme gösterilir.
				</p>
				<Button
					variant="outline"
					size="xs"
					class="self-start text-[11px]"
					disabled={!secimVar || asciiCalisiyor}
					title={secimVar ? undefined : 'Önce metinde bir bölüm seçin'}
					onclick={asciiCevir}
				>
					Seçimi çevir
				</Button>
				{#if !secimVar && !onizleme && !asciiNotu}
					<p class="text-muted-foreground/80 text-[11px]">Önce metinde çevrilecek bölümü seçin.</p>
				{/if}
				{#if asciiNotu}
					<p class="text-muted-foreground text-xs" role="status">{asciiNotu}</p>
				{/if}
				{#if onizleme}
					<div class="rounded-md border text-xs" role="group" aria-label="Çeviri önizlemesi">
						<div class="border-b px-2 py-1.5">
							<p class="text-muted-foreground text-[10px] font-medium tracking-wide uppercase">Önce</p>
							<p class="bg-diff-delete-bg mt-0.5 rounded px-1 py-0.5 break-words whitespace-pre-wrap">
								{onizleme.once}
							</p>
						</div>
						<div class="px-2 py-1.5">
							<p class="text-muted-foreground text-[10px] font-medium tracking-wide uppercase">Sonra</p>
							<p class="bg-diff-insert-bg mt-0.5 rounded px-1 py-0.5 break-words whitespace-pre-wrap">
								{onizleme.sonra}
							</p>
						</div>
						<div class="bg-muted/40 flex items-center justify-between gap-2 border-t px-2 py-1.5">
							<span class="text-muted-foreground text-[11px]">{onizleme.degisenSayisi} kelime değişecek</span>
							<span class="flex gap-1">
								<Button variant="ghost" size="xs" class="text-[11px]" onclick={() => (onizleme = null)}>
									Vazgeç
								</Button>
								<Button size="xs" class="text-[11px]" onclick={asciiUygula}>Uygula</Button>
							</span>
						</div>
					</div>
				{/if}
			</div>
		</Bolum>
	</div>
</ScrollArea>
