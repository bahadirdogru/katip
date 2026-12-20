<script lang="ts">
	// "Metin" sekmesinde duygu akışı: paragrafların tonu (-1 olumsuz … +1 olumlu) küçük bir
	// BERTurk modeliyle tahmin edilir; kitap boyunca kelime ağırlıklı kayan ortalama çizilir.
	// Rust tarafı: src-tauri/src/cozumleme.rs
	import type { Editor } from '@tiptap/core';
	import type { Node as PMNode } from '@tiptap/pm/model';
	import ActivityIcon from '@lucide/svelte/icons/activity';
	import RefreshCwIcon from '@lucide/svelte/icons/refresh-cw';
	import { duyguModeli } from '$lib/stores/kucukModelStore.svelte';
	import { duyguTara, kucukModelDurumu } from '$lib/api';
	import { Button } from '$lib/components/ui/button';
	import { araligiSec } from '$lib/editor/kelime';
	import { bolumler } from '$lib/editor/konum';
	import {
		duyguYariPenceresi,
		enYakin,
		kayanOrtalama,
		paragraflariTopla,
		paragrafiBul,
		type Paragraf
	} from '$lib/editor/paragraf';
	import { aiStore } from '$lib/stores/aiStore.svelte';
	import { errorText, toastStore } from '$lib/stores/toastStore.svelte';
	import Bolum from './Bolum.svelte';

	interface Props {
		editor: Editor;
	}

	let { editor }: Props = $props();

	/** Bundan kısa paragrafların ("— Evet.") tonu anlamsızdır. */
	const EN_AZ_KELIME = 4;
	const PARTI = 8;
	const OZET = 80;
	const GENISLIK = 1000;
	const YUKSEKLIK = 100;

	interface Nokta {
		/** Kelimesi olan bütün paragraflar listesindeki sıra */
		indeks: number;
		paragraf: Paragraf;
		/** Metindeki konum: paragrafın ortasına kadar birikmiş kelime */
		x: number;
		ton: number;
	}

	interface Akis {
		belge: PMNode;
		tumParagraflar: Paragraf[];
		noktalar: Nokta[];
		yumusak: number[];
		toplamKelime: number;
		sinirlar: { x: number; baslik: string }[];
	}

	let acik = $state(false);
	// Model Merkezi ya da ilk açılış indirmesi kurunca bölüm kendiliğinden güncellenir.
	const kurulu = $derived(duyguModeli.kurulu);
	let calisiyor = $state(false);
	let ilerleme = $state<{ yapilan: number; toplam: number } | null>(null);
	let akis = $state.raw<Akis | null>(null);
	let hata = $state<string | null>(null);
	let seciliX = $state<number | null>(null);

	let istekNo = 0;
	let iptal = false;

	$effect(() => {
		if (acik) void duyguModeli.yenile();
	});

	let bayat = $derived.by(() => {
		void aiStore.editorTick;
		return akis !== null && !editor.state.doc.eq(akis.belge);
	});

	async function cikar() {
		const no = ++istekNo;
		const belge = editor.state.doc;
		const tum = paragraflariTopla(belge, 1);
		const adaylar = tum.map((p, indeks) => ({ p, indeks })).filter(({ p }) => p.kelime >= EN_AZ_KELIME);
		hata = null;
		if (adaylar.length === 0) {
			hata = 'Metinde en az dört kelimelik paragraf yok.';
			return;
		}
		calisiyor = true;
		iptal = false;
		try {
			const tonlar: (number | null)[] = [];
			ilerleme = { yapilan: 0, toplam: adaylar.length };
			for (let i = 0; i < adaylar.length; i += PARTI) {
				if (iptal || no !== istekNo) return;
				tonlar.push(...(await duyguTara(adaylar.slice(i, i + PARTI).map((a) => a.p.metin))));
				ilerleme = { yapilan: Math.min(i + PARTI, adaylar.length), toplam: adaylar.length };
			}
			if (iptal || no !== istekNo) return;
			akis = akisiKur(belge, tum, adaylar, tonlar);
			seciliX = null;
		} catch (e) {
			if (no === istekNo) hata = errorText(e);
		} finally {
			if (no === istekNo) {
				calisiyor = false;
				ilerleme = null;
			}
		}
	}

	function akisiKur(
		belge: PMNode,
		tum: Paragraf[],
		adaylar: { p: Paragraf; indeks: number }[],
		tonlar: (number | null)[]
	): Akis {
		// Her paragrafın başına kadar birikmiş kelime.
		const baslar: number[] = [];
		let birikim = 0;
		for (const p of tum) {
			baslar.push(birikim);
			birikim += p.kelime;
		}
		const noktalar: Nokta[] = [];
		adaylar.forEach(({ p, indeks }, i) => {
			const ton = tonlar[i];
			if (ton === null || ton === undefined || !Number.isFinite(ton)) return;
			noktalar.push({ indeks, paragraf: p, x: baslar[indeks] + p.kelime / 2, ton });
		});
		const yumusak = kayanOrtalama(
			noktalar.map((n) => n.ton),
			noktalar.map((n) => n.paragraf.kelime),
			duyguYariPenceresi(noktalar.length)
		);
		// Bölüm sınırı: başlıktan önceki paragrafların kelime toplamı.
		const sinirlar = bolumler(belge)
			.map((b) => {
				const sonraki = tum.findIndex((p) => p.pos > b.from);
				return { x: sonraki === -1 ? birikim : baslar[sonraki], baslik: b.baslik };
			})
			.filter((s) => s.x > 0 && s.x < birikim);
		return { belge, tumParagraflar: tum, noktalar, yumusak, toplamKelime: birikim, sinirlar };
	}

	function durdur() {
		iptal = true;
		istekNo++;
		calisiyor = false;
		ilerleme = null;
	}

	function sec(n: Nokta) {
		if (!akis) return;
		const p = bayat
			? paragrafiBul(n.paragraf, n.indeks, paragraflariTopla(editor.state.doc, 1))
			: n.paragraf;
		seciliX = n.x;
		if (!p) {
			toastStore.info('Bu paragraf metinde artık yok (değiştirilmiş olabilir); akışı yenileyin.');
			return;
		}
		araligiSec(editor, { from: p.pos, to: p.pos + p.metin.length });
	}

	function grafigeTikla(e: MouseEvent) {
		if (!akis || akis.noktalar.length === 0) return;
		const kutu = (e.currentTarget as HTMLElement).getBoundingClientRect();
		const oran = Math.min(1, Math.max(0, (e.clientX - kutu.left) / kutu.width));
		const i = enYakin(
			akis.noktalar.map((n) => n.x),
			oran * akis.toplamKelime
		);
		if (i >= 0) sec(akis.noktalar[i]);
	}

	// --- Çizim ---
	let olcek = $derived(Math.max(0.2, ...(akis?.yumusak ?? []).map(Math.abs)));
	const xe = (x: number) => (akis && akis.toplamKelime > 0 ? (x / akis.toplamKelime) * GENISLIK : 0);
	let ye = $derived((v: number) => YUKSEKLIK / 2 - (v / olcek) * (YUKSEKLIK / 2 - 4));
	let cizgi = $derived(
		akis
			? akis.noktalar.map((n, i) => `${xe(n.x).toFixed(1)},${ye(akis!.yumusak[i]).toFixed(1)}`).join(' ')
			: ''
	);

	let uclar = $derived.by(() => {
		if (!akis) return null;
		const artan = [...akis.noktalar].sort((a, b) => a.ton - b.ton);
		return {
			olumlu: artan.slice(-3).reverse().filter((n) => n.ton > 0),
			olumsuz: artan.slice(0, 3).filter((n) => n.ton < 0)
		};
	});

	function ozet(metin: string): string {
		const m = metin.trim();
		return m.length > OZET ? m.slice(0, OZET) + '…' : m;
	}

	const tonYazisi = (t: number) => (t > 0 ? '+' : '') + t.toFixed(2).replace('.', ',');
	const sayi = (n: number) => n.toLocaleString('tr-TR');
	const satir =
		'hover:bg-muted/70 focus-visible:bg-muted -mx-1 flex w-[calc(100%+0.5rem)] items-baseline gap-2 rounded px-1 py-0.5 text-left outline-none';
</script>

{#snippet uclarListesi(baslik: string, liste: Nokta[])}
	{#if liste.length > 0}
		<div class="flex flex-col">
			<p class="text-muted-foreground text-[10px] font-medium tracking-wide uppercase">{baslik}</p>
			<ul class="flex flex-col" aria-label={baslik}>
				{#each liste as n (n.indeks)}
					<li>
						<button type="button" class={satir} title="Paragrafa git" onclick={() => sec(n)}>
							<span class="min-w-0 flex-1 text-[12px] leading-snug">{ozet(n.paragraf.metin)}</span>
							<span class="text-muted-foreground shrink-0 text-[10px] tabular-nums">{tonYazisi(n.ton)}</span>
						</button>
					</li>
				{/each}
			</ul>
		</div>
	{/if}
{/snippet}

<Bolum baslik="Duygu akışı" bind:acik>
	<div class="flex flex-col gap-2">
		<p class="text-muted-foreground text-[11px] leading-snug">
			Paragrafların olumlu/olumsuz tonunu tahmin eder ve kitap boyunca nasıl değiştiğini çizer.
			Grafiğe tıklayınca o noktadaki paragraf seçilir.
		</p>
		{#if kurulu === false}
			<p class="text-muted-foreground text-xs">
				Bu bölüm için duygu tonu modeli gerekir: Ayarlar › Model Merkezi › Küçük modeller.
			</p>
		{:else if kurulu === null}
			<p class="text-muted-foreground text-xs">Denetleniyor…</p>
		{:else}
			<div class="flex flex-wrap items-center gap-2">
				{#if calisiyor}
					<Button variant="ghost" size="xs" class="text-[11px]" onclick={durdur}>Durdur</Button>
				{:else}
					<Button variant="outline" size="xs" class="text-[11px]" onclick={cikar}>
						{#if akis}
							<RefreshCwIcon /> Yenile
						{:else}
							<ActivityIcon /> Duygu akışını çıkar
						{/if}
					</Button>
				{/if}
				{#if ilerleme}
					<span class="text-muted-foreground text-[11px] tabular-nums" role="status">
						%{Math.round((ilerleme.yapilan / ilerleme.toplam) * 100)} · {sayi(ilerleme.yapilan)}/{sayi(
							ilerleme.toplam
						)} paragraf
					</span>
				{/if}
			</div>
			{#if bayat && !calisiyor}
				<p class="text-muted-foreground text-[11px]" role="status">
					Metin değişti; akış eskimiş olabilir.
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

			{#if akis}
				{#if akis.noktalar.length < 2}
					<p class="text-muted-foreground py-2 text-center text-xs">Akış çizmek için yeterli paragraf yok.</p>
				{:else}
					<div class="flex flex-col gap-0.5">
						<span class="text-muted-foreground text-[10px]">olumlu</span>
						<button
							type="button"
							class="bg-muted/30 focus-visible:ring-ring/50 block h-28 w-full cursor-pointer rounded outline-none focus-visible:ring-2"
							aria-label="Kitap boyunca duygu tonu; tıklanan noktadaki paragraf seçilir"
							onclick={grafigeTikla}
						>
						<svg
							viewBox="0 0 {GENISLIK} {YUKSEKLIK}"
							preserveAspectRatio="none"
							class="h-full w-full"
							aria-hidden="true"
						>
							<line
								x1="0"
								x2={GENISLIK}
								y1={YUKSEKLIK / 2}
								y2={YUKSEKLIK / 2}
								class="text-muted-foreground stroke-current"
								stroke-width="1"
								vector-effect="non-scaling-stroke"
								opacity="0.6"
							/>
							{#each akis.sinirlar as s (s.x)}
								<g class="text-muted-foreground">
									<line
										x1={xe(s.x)}
										x2={xe(s.x)}
										y1="0"
										y2={YUKSEKLIK}
										class="stroke-current"
										stroke-width="1"
										stroke-dasharray="3 3"
										vector-effect="non-scaling-stroke"
										opacity="0.7"
									/>
									<line
										x1={xe(s.x)}
										x2={xe(s.x)}
										y1="0"
										y2={YUKSEKLIK}
										stroke="transparent"
										stroke-width="8"
										vector-effect="non-scaling-stroke"
									>
										<title>{s.baslik}</title>
									</line>
								</g>
							{/each}
							<polyline
								points={cizgi}
								fill="none"
								class="text-foreground stroke-current"
								stroke-width="1.5"
								stroke-linejoin="round"
								vector-effect="non-scaling-stroke"
							/>
							{#if seciliX !== null}
								<line
									x1={xe(seciliX)}
									x2={xe(seciliX)}
									y1="0"
									y2={YUKSEKLIK}
									class="text-primary stroke-current"
									stroke-width="1.5"
									vector-effect="non-scaling-stroke"
								/>
							{/if}
						</svg>
						</button>
						<span class="text-muted-foreground flex justify-between text-[10px]">
							<span>olumsuz</span>
							<span>{akis.sinirlar.length > 0 ? 'kesikli çizgiler: bölüm başları' : ''}</span>
						</span>
					</div>
				{/if}

				{#if uclar}
					{@render uclarListesi('En olumlu', uclar.olumlu)}
					{@render uclarListesi('En olumsuz', uclar.olumsuz)}
				{/if}

				<p class="text-muted-foreground/80 text-[11px] leading-snug">
					Tahminî eğilim; model edebî metin için eğitilmedi. Tek tek paragraflara değil genel akışa
					bakın.
				</p>
			{/if}
		{/if}
	</div>
</Bolum>
