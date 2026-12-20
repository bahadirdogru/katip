<script lang="ts">
	// "Metin" sekmesinde kişiler ve yerler: paragraflardaki adlar küçük bir BERTurk modeliyle
	// bulunur (kişi/yer/kurum), konuşmalar adıyla anılan konuşmacıya atanır.
	// Rust tarafı: src-tauri/src/cozumleme.rs
	import type { Editor } from '@tiptap/core';
	import type { Node as PMNode } from '@tiptap/pm/model';
	import RefreshCwIcon from '@lucide/svelte/icons/refresh-cw';
	import UsersIcon from '@lucide/svelte/icons/users';
	import { varlikModeli } from '$lib/stores/kucukModelStore.svelte';
	import { adlarDizini, adlarTara, type AdDizini, type AdKaydi } from '$lib/api';
	import { Button } from '$lib/components/ui/button';
	import { araligiSec } from '$lib/editor/kelime';
	import {
		paragraflariTopla,
		paragrafiBul,
		siradakiGecis,
		type Gezinme,
		type Paragraf
	} from '$lib/editor/paragraf';
	import { aiStore } from '$lib/stores/aiStore.svelte';
	import { errorText, toastStore } from '$lib/stores/toastStore.svelte';
	import Bolum from './Bolum.svelte';

	interface Props {
		editor: Editor;
	}

	let { editor }: Props = $props();

	const PARTI = 16;
	const GORUNEN = 25;
	const GRUPLAR = [
		{ tur: 'kisi', baslik: 'Kişiler' },
		{ tur: 'yer', baslik: 'Yerler' },
		{ tur: 'kurum', baslik: 'Kurumlar' }
	] as const;

	let acik = $state(false);
	// Model Merkezi ya da ilk açılış indirmesi kurunca bölüm kendiliğinden güncellenir.
	const kurulu = $derived(varlikModeli.kurulu);
	let calisiyor = $state(false);
	let ilerleme = $state<{ yapilan: number; toplam: number } | null>(null);
	let dizin = $state.raw<AdDizini | null>(null);
	let hata = $state<string | null>(null);
	let hepsi = $state<Record<string, boolean>>({});
	/** Dizinin çıkarıldığı belge ve gönderilen paragraflar */
	let incelenen = $state.raw<{ belge: PMNode; paragraflar: Paragraf[] } | null>(null);
	let konumNotu = $state<{ anahtar: string; sira: number; toplam: number } | null>(null);

	let istekNo = 0;
	let iptal = false;
	let gezinme: Gezinme | null = null;

	$effect(() => {
		if (acik) void varlikModeli.yenile();
	});

	let bayat = $derived.by(() => {
		void aiStore.editorTick;
		return incelenen !== null && !editor.state.doc.eq(incelenen.belge);
	});

	async function cikar() {
		const no = ++istekNo;
		const belge = editor.state.doc;
		// Konuşma atfı sıraya baktığından kısa replikler de dahil, kelimesi olan bütün paragraflar.
		const liste = paragraflariTopla(belge, 1);
		hata = null;
		if (liste.length === 0) {
			hata = 'Metinde paragraf yok.';
			return;
		}
		calisiyor = true;
		iptal = false;
		const metinler = liste.map((p) => p.metin);
		try {
			ilerleme = { yapilan: 0, toplam: metinler.length };
			for (let i = 0; i < metinler.length; i += PARTI) {
				if (iptal || no !== istekNo) return;
				await adlarTara(metinler.slice(i, i + PARTI));
				ilerleme = { yapilan: Math.min(i + PARTI, metinler.length), toplam: metinler.length };
			}
			if (iptal || no !== istekNo) return;
			const sonuc = await adlarDizini(metinler);
			if (no !== istekNo) return;
			dizin = sonuc;
			incelenen = { belge, paragraflar: liste };
			gezinme = null;
			konumNotu = null;
		} catch (e) {
			if (no === istekNo) hata = errorText(e);
		} finally {
			if (no === istekNo) {
				calisiyor = false;
				ilerleme = null;
			}
		}
	}

	function durdur() {
		iptal = true;
		istekNo++;
		calisiyor = false;
		ilerleme = null;
	}

	/** Gönderilen sıradaki paragrafın bugünkü yeri (metin değiştiyse metninden bulunur). */
	function paragraf(indeks: number): Paragraf | null {
		if (!incelenen) return null;
		const eski = incelenen.paragraflar[indeks];
		if (!eski) return null;
		if (!bayat) return eski;
		return paragrafiBul(eski, indeks, paragraflariTopla(editor.state.doc, 1));
	}

	function gezin(anahtar: string, toplam: number, sec: (sira: number) => boolean) {
		if (toplam === 0) return;
		gezinme = siradakiGecis(gezinme, anahtar, toplam);
		konumNotu = { anahtar, sira: gezinme.sira + 1, toplam };
		if (!sec(gezinme.sira)) {
			toastStore.info('Bu geçiş metinde artık yok (metin değişmiş olabilir); dizini yenileyin.');
		}
	}

	function adaGit(a: AdKaydi) {
		gezin(`ad:${a.tur}:${a.ad}`, a.gecisler.length, (sira) => {
			const g = a.gecisler[sira];
			const p = paragraf(g.paragraf);
			if (!p) return false;
			araligiSec(editor, { from: p.pos + g.bas, to: p.pos + g.son });
			return true;
		});
	}

	function replikeGit(a: AdKaydi) {
		gezin(`replik:${a.ad}`, a.replikler.length, (sira) => {
			const p = paragraf(a.replikler[sira]);
			if (!p) return false;
			araligiSec(editor, { from: p.pos, to: p.pos + p.metin.length });
			return true;
		});
	}

	let gruplar = $derived(
		GRUPLAR.map((g) => ({
			...g,
			adlar: (dizin?.adlar ?? [])
				.filter((a) => a.tur === g.tur)
				.sort((x, y) => y.gecisler.length - x.gecisler.length || x.ad.localeCompare(y.ad, 'tr'))
		})).filter((g) => g.adlar.length > 0)
	);

	const sayi = (n: number) => n.toLocaleString('tr-TR');
	const satir =
		'hover:bg-muted/70 focus-visible:bg-muted -mx-1 rounded px-1 py-0.5 text-left outline-none';
</script>

<Bolum baslik="Kişiler ve yerler" sayi={dizin?.adlar.length} bind:acik>
	<div class="flex flex-col gap-2">
		<p class="text-muted-foreground text-[11px] leading-snug">
			Metindeki kişi, yer ve kurum adlarını çıkarır; kimin kaç kez konuştuğunu sayar ve aynı adın
			farklı yazımlarını gösterir. Bir ada tıklayınca sıradaki geçişi seçilir.
		</p>
		{#if kurulu === false}
			<p class="text-muted-foreground text-xs">
				Bu bölüm için kişi/yer tanıma modeli gerekir: Ayarlar › Model Merkezi › Küçük modeller.
			</p>
		{:else if kurulu === null}
			<p class="text-muted-foreground text-xs">Denetleniyor…</p>
		{:else}
			<div class="flex flex-wrap items-center gap-2">
				{#if calisiyor}
					<Button variant="ghost" size="xs" class="text-[11px]" onclick={durdur}>Durdur</Button>
				{:else}
					<Button variant="outline" size="xs" class="text-[11px]" onclick={cikar}>
						{#if dizin}
							<RefreshCwIcon /> Yenile
						{:else}
							<UsersIcon /> Adları çıkar
						{/if}
					</Button>
				{/if}
				{#if ilerleme}
					<span class="text-muted-foreground text-[11px] tabular-nums" role="status">
						%{Math.round((ilerleme.yapilan / ilerleme.toplam) * 100)} · {sayi(ilerleme.yapilan)}/{sayi(
							ilerleme.toplam
						)} paragraf
					</span>
				{:else if calisiyor}
					<span class="text-muted-foreground text-[11px]" role="status">Dizin hazırlanıyor…</span>
				{/if}
			</div>
			{#if ilerleme}
				<p class="text-muted-foreground/80 text-[11px] leading-snug">
					İlk çıkarmada uzun sürebilir; sonrakilerde yalnızca değişen paragraflar işlenir.
				</p>
			{/if}
			{#if bayat && !calisiyor}
				<p class="text-muted-foreground text-[11px]" role="status">
					Metin değişti; sonuçlar eskimiş olabilir.
					<button
						type="button"
						class="text-foreground underline-offset-2 hover:underline"
						onclick={cikar}
					>
						Yenile
					</button>
				</p>
			{/if}
			{#if hata}
				<p class="text-muted-foreground text-xs" role="alert">{hata}</p>
			{/if}

			{#if dizin}
				{#if gruplar.length === 0}
					<p class="text-muted-foreground py-2 text-center text-xs">Ad bulunamadı.</p>
				{/if}
				{#each gruplar as g (g.tur)}
					{@const gorunen = hepsi[g.tur] ? g.adlar : g.adlar.slice(0, GORUNEN)}
					<div class="flex flex-col">
						<p class="text-muted-foreground mt-1 text-[10px] font-medium tracking-wide uppercase">
							{g.baslik}
							<span class="tabular-nums">{g.adlar.length}</span>
						</p>
						<ul class="flex flex-col" aria-label={g.baslik}>
							{#each gorunen as a (a.ad)}
								{@const adAnahtari = `ad:${a.tur}:${a.ad}`}
								{@const replikAnahtari = `replik:${a.ad}`}
								<li class="flex flex-col">
									<div class="flex items-baseline gap-2">
										<button
											type="button"
											class="{satir} flex min-w-0 flex-1 items-baseline gap-1.5"
											title="Metinde sıradaki geçişe git"
											onclick={() => adaGit(a)}
										>
											<span class="truncate text-[13px] font-medium">{a.ad}</span>
											{#if konumNotu?.anahtar === adAnahtari}
												<span class="text-muted-foreground text-[11px] tabular-nums">
													{konumNotu.sira}/{konumNotu.toplam}
												</span>
											{/if}
											<span class="ml-auto text-xs font-medium tabular-nums" title="Geçiş sayısı">
												{sayi(a.gecisler.length)}
											</span>
										</button>
										{#if a.tur === 'kisi' && a.replikler.length > 0}
											<button
												type="button"
												class="{satir} text-muted-foreground shrink-0 text-[11px] tabular-nums"
												title="Bu kişinin konuşmaları arasında gez"
												onclick={() => replikeGit(a)}
											>
												{#if konumNotu?.anahtar === replikAnahtari}
													{konumNotu.sira}/{konumNotu.toplam} ·
												{/if}
												{sayi(a.replikler.length)} replik{#if a.tahminiReplikler > 0}
													({sayi(a.tahminiReplikler)} tahmin){/if}
											</button>
										{/if}
									</div>
									{#if a.benzerYazimlar.length > 0}
										<p class="text-muted-foreground pb-0.5 text-[11px] leading-snug">
											≈ {a.benzerYazimlar.join(', ')} — aynı ad olabilir
										</p>
									{/if}
								</li>
							{/each}
						</ul>
						{#if g.adlar.length > GORUNEN}
							<button
								type="button"
								class="text-muted-foreground hover:text-foreground self-start text-[11px] underline-offset-2 hover:underline"
								onclick={() => (hepsi[g.tur] = !hepsi[g.tur])}
							>
								{hepsi[g.tur] ? 'daha az göster' : `tümünü göster (${g.adlar.length})`}
							</button>
						{/if}
					</div>
				{/each}

				{#if dizin.konusmalar > 0}
					<p class="text-muted-foreground mt-1 text-[11px] leading-snug">
						{sayi(dizin.konusmalar)} konuşmadan {sayi(dizin.atanan)} tanesinde konuşmacı belirlendi.
						Konuşmacı yalnızca adıyla anıldığında bulunur (“— Gel, dedi Ahmet.”, “Ahmet sordu:”);
						“ihtiyar”, “hâkim” gibi rollerle anılanlar sayılmaz.
					</p>
				{/if}
				<p class="text-muted-foreground/80 text-[11px] leading-snug">
					Model haber metniyle eğitildi; küçük harfle yazılan adları kaçırabilir.
				</p>
			{/if}
		{/if}
	</div>
</Bolum>
