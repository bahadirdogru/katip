<script lang="ts">
	// "Metin" sekmesinde anlam benzerliği araçları (Bilge-embedding-1B, llama-server ile):
	// imlecin bulunduğu paragrafa benzeyenler, metnin uzak yerlerinde tekrarlanan sahneler ve
	// her bölüme en çok benzeyen öteki bölüm.
	import type { Editor } from '@tiptap/core';
	import type { Node as PMNode } from '@tiptap/pm/model';
	import {
		anlamBenzerler,
		anlamBolumBenzerligi,
		anlamTekrarlar,
		type AnlamSonucu,
		type BolumBenzerligi,
		type TekrarCifti
	} from '$lib/api';
	import { Button } from '$lib/components/ui/button';
	import { araligiSec } from '$lib/editor/kelime';
	import { bolumler } from '$lib/editor/konum';
	import { aiStore } from '$lib/stores/aiStore.svelte';
	import { anlamStore } from '$lib/stores/anlamStore.svelte';
	import { errorText } from '$lib/stores/toastStore.svelte';
	import Bolum from './Bolum.svelte';
	import {
		anlamParagraflari,
		EN_AZ_KELIME,
		ozet,
		paragrafiBul,
		parcaParcaDizinle,
		type Ilerleme,
		type Paragraf
	} from './anlamParagraflari';

	interface Props {
		editor: Editor;
	}

	let { editor }: Props = $props();

	const BENZER_EN_COK = 8;
	const TEKRAR_EN_COK = 30;
	const KISA = 90;

	type Islem = 'benzer' | 'tekrar' | 'bolum';

	interface BolumSatiri {
		baslik: string;
		from: number;
		benzer: string;
		benzerFrom: number;
		puan: number;
	}

	type Sonuclar =
		| { tur: 'benzer'; hedef: Paragraf; liste: (Paragraf & { puan: number })[] }
		| { tur: 'tekrar'; liste: { a: Paragraf; b: Paragraf; puan: number }[] }
		| { tur: 'bolum'; liste: BolumSatiri[] };

	let acik = $state(true);
	let calisan = $state<Islem | null>(null);
	let ilerleme = $state<Ilerleme | null>(null);
	let sonuclar = $state.raw<Sonuclar | null>(null);
	let hata = $state<string | null>(null);
	let sonucBelgesi: PMNode | null = null;
	let iptal = false;

	$effect(() => {
		if (anlamStore.kurulu === null) void anlamStore.yenile();
	});

	/** Üst düzey başlıkların sayısı (+ başlıksız giriş); bölüm listesini göstermek için ucuz ölçü. */
	const bolumSayisi = $derived.by(() => {
		void aiStore.editorTick;
		let sayi = 0;
		editor.state.doc.forEach((dugum, _pos, i) => {
			if (dugum.type.name === 'heading' || (i === 0 && dugum.textContent.trim() !== '')) sayi++;
		});
		return sayi;
	});

	/** Paragrafları dizinleyip `hesapla`yı çalıştırır; ilerleme, Durdur ve hata ortak. */
	async function calistir(
		islem: Islem,
		hesapla: (belge: PMNode, liste: Paragraf[]) => Promise<Sonuclar | string>
	) {
		if (calisan || anlamStore.mesgul) return;
		const belge = editor.state.doc;
		const liste = anlamParagraflari(belge);
		hata = null;
		sonuclar = null;
		if (liste.length === 0) {
			hata = 'Metinde işlenecek paragraf yok.';
			return;
		}
		calisan = islem;
		anlamStore.mesgul = true;
		iptal = false;
		try {
			const tamam = await parcaParcaDizinle(
				liste.map((p) => p.metin),
				(i) => (ilerleme = i),
				() => iptal
			);
			if (!tamam) return;
			ilerleme = null;
			const sonuc = await hesapla(belge, liste);
			if (iptal) return;
			if (typeof sonuc === 'string') hata = sonuc;
			else {
				sonucBelgesi = belge;
				sonuclar = sonuc;
			}
		} catch (e) {
			hata = errorText(e);
			void anlamStore.yenile();
		} finally {
			calisan = null;
			anlamStore.mesgul = false;
			ilerleme = null;
		}
	}

	function benzeyenler() {
		// İmlecin bulunduğu paragraf (seçim varsa başladığı paragraf).
		const imlec = editor.state.selection.$from;
		const from = imlec.parent.isTextblock ? imlec.start() : -1;
		// Bütün metin dizinlenmeden önce: hedef paragraf işlenebilir mi?
		if (!anlamParagraflari(editor.state.doc).some((p) => p.from === from)) {
			sonuclar = null;
			hata =
				from < 0
					? 'İmleci bir paragrafın içine koyun.'
					: `İmlecin bulunduğu paragraf çok kısa (en az ${EN_AZ_KELIME} kelime gerekir).`;
			return;
		}
		void calistir('benzer', async (_belge, liste) => {
			const hedef = liste.findIndex((p) => p.from === from);
			if (hedef < 0) return 'İmlecin bulunduğu paragraf bulunamadı.';
			const bulunan: AnlamSonucu[] = await anlamBenzerler(
				liste.map((p) => p.metin),
				hedef,
				BENZER_EN_COK
			);
			return {
				tur: 'benzer',
				hedef: liste[hedef],
				liste: bulunan.map((s) => ({ ...liste[s.indeks], puan: s.puan }))
			};
		});
	}

	function tekrarlar() {
		void calistir('tekrar', async (_belge, liste) => {
			const ciftler: TekrarCifti[] = await anlamTekrarlar(
				liste.map((p) => p.metin),
				TEKRAR_EN_COK
			);
			return {
				tur: 'tekrar',
				liste: ciftler.map((c) => ({ a: liste[c.a], b: liste[c.b], puan: c.puan }))
			};
		});
	}

	function bolumBenzerligi() {
		void calistir('bolum', async (belge, liste) => {
			const bolumListesi = bolumler(belge);
			if (bolumListesi.length < 2) return 'Bölüm benzerliği için en az iki bölüm (başlık) gerekir.';
			// Paragraf, içeriği bölümün başlangıcından sonra ve sonraki bölümün başlangıcında ya da
			// öncesinde başlıyorsa o bölümdedir (başlık paragrafı kendi bölümüne düşer).
			const aralik = bolumListesi.map((b, i): [number, number] => {
				const sonraki = bolumListesi[i + 1]?.from ?? Infinity;
				const bas = liste.findIndex((p) => p.from > b.from);
				const son = liste.findIndex((p) => p.from > sonraki);
				return bas < 0 ? [liste.length, liste.length] : [bas, son < 0 ? liste.length : son];
			});
			const bulunan: BolumBenzerligi[] = await anlamBolumBenzerligi(
				liste.map((p) => p.metin),
				aralik
			);
			if (bulunan.length === 0) return 'Bölümlerde karşılaştırılacak kadar uzun paragraf yok.';
			return {
				tur: 'bolum',
				liste: bulunan.map((s) => ({
					baslik: bolumListesi[s.bolum].baslik,
					from: bolumListesi[s.bolum].from,
					benzer: bolumListesi[s.benzer].baslik,
					benzerFrom: bolumListesi[s.benzer].from,
					puan: s.puan
				}))
			};
		});
	}

	function paragrafaGit(p: Paragraf) {
		const hedef = paragrafiBul(editor.state.doc, sonucBelgesi, p);
		if (hedef) araligiSec(editor, hedef);
		else hata = 'Bu paragraf metinde artık yok (değiştirilmiş olabilir).';
	}

	function bolumeGit(baslik: string, from: number) {
		const doc = editor.state.doc;
		if (!sonucBelgesi || !doc.eq(sonucBelgesi)) {
			const b = bolumler(doc).find((b) => b.baslik === baslik);
			if (!b) {
				hata = 'Bu bölüm metinde artık yok (değiştirilmiş olabilir).';
				return;
			}
			from = b.from;
		}
		const pos = Math.min(from + 1, doc.content.size);
		araligiSec(editor, { from: pos, to: pos });
	}

	const puanYazisi = (puan: number) => Math.round(puan * 100);

	const satirSinifi =
		'hover:bg-muted/70 focus-visible:bg-muted -mx-1 flex w-[calc(100%+0.5rem)] items-baseline gap-2 rounded px-1 py-1 text-left outline-none';
</script>

<Bolum
	baslik="Anlam benzerliği"
	sayi={sonuclar ? sonuclar.liste.length : undefined}
	bind:acik
>
	<div class="flex flex-col gap-2">
		<p class="text-muted-foreground text-[11px] leading-snug">
			Anlamca birbirine benzeyen paragrafları ve bölümleri bulur: farklı kelimelerle yeniden
			anlatılmış sahneleri, birbirinin tekrarı olan bölümleri yakalamaya yarar.
		</p>
		{#if anlamStore.kurulu === false}
			<p class="text-muted-foreground text-xs">
				Bu araçlar için Bilge-embedding-1B modeli ve llama-server gerekir: Ayarlar › Model Merkezi ›
				Küçük modeller.
			</p>
		{:else}
			<div class="flex flex-wrap gap-1">
				{#if calisan}
					<Button type="button" variant="ghost" size="xs" class="text-[11px]" onclick={() => (iptal = true)}>
						Durdur
					</Button>
				{:else}
					<Button
						type="button"
						variant="outline"
						size="xs"
						class="text-[11px]"
						disabled={anlamStore.mesgul}
						title="İmlecin bulunduğu paragrafa anlamca benzeyen paragraflar"
						onclick={benzeyenler}
					>
						Bu paragrafa benzeyenler
					</Button>
					<Button
						type="button"
						variant="outline"
						size="xs"
						class="text-[11px]"
						disabled={anlamStore.mesgul}
						title="Metnin birbirinden uzak yerlerinde anlamca çok benzeyen paragraf çiftleri"
						onclick={tekrarlar}
					>
						Tekrarlanan sahneleri bul
					</Button>
					{#if bolumSayisi >= 2}
						<Button
							type="button"
							variant="outline"
							size="xs"
							class="text-[11px]"
							disabled={anlamStore.mesgul}
							title="Her bölüm için anlamca en çok benzeyen öteki bölüm"
							onclick={bolumBenzerligi}
						>
							Bölüm benzerliği
						</Button>
					{/if}
				{/if}
			</div>
			{#if ilerleme}
				<p class="text-muted-foreground text-[11px] tabular-nums" role="status">
					{#if ilerleme.yeni > 0 || ilerleme.yapilan < ilerleme.toplam}
						Paragraflar işleniyor: {ilerleme.yapilan}/{ilerleme.toplam}. İlk seferde uzun sürebilir;
						sonra yalnızca değişen paragraflar işlenir.
					{:else}
						Hesaplanıyor…
					{/if}
				</p>
			{:else if calisan}
				<p class="text-muted-foreground text-[11px]" role="status">Hesaplanıyor…</p>
			{/if}
			{#if hata}
				<p class="text-muted-foreground text-xs" role="alert">{hata}</p>
			{/if}
			{#if sonuclar?.tur === 'benzer'}
				<p class="text-muted-foreground text-[11px] leading-snug">
					<span class="font-medium">Paragraf:</span>
					{ozet(sonuclar.hedef.metin, KISA)}
				</p>
				{#if sonuclar.liste.length === 0}
					<p class="text-muted-foreground py-2 text-center text-xs">
						Bu paragrafa belirgin biçimde benzeyen başka paragraf yok.
					</p>
				{:else}
					<ul class="flex flex-col" aria-label="Benzeyen paragraflar">
						{#each sonuclar.liste as s (s.from)}
							<li>
								<button type="button" class={satirSinifi} title="Paragrafa git" onclick={() => paragrafaGit(s)}>
									<span class="min-w-0 flex-1 text-[12px] leading-snug">{ozet(s.metin)}</span>
									<span class="text-muted-foreground shrink-0 text-[10px] tabular-nums" title="Anlam yakınlığı">
										{puanYazisi(s.puan)}
									</span>
								</button>
							</li>
						{/each}
					</ul>
				{/if}
			{:else if sonuclar?.tur === 'tekrar'}
				{#if sonuclar.liste.length === 0}
					<p class="text-muted-foreground py-2 text-center text-xs">Tekrarlanan sahne bulunmadı.</p>
				{:else}
					<ul class="flex flex-col gap-1" aria-label="Tekrarlanan sahneler">
						{#each sonuclar.liste as c (`${c.a.from}-${c.b.from}`)}
							<li class="border-border/60 flex items-start gap-1 border-b pb-1 last:border-b-0">
								<div class="flex min-w-0 flex-1 flex-col">
									<button type="button" class={satirSinifi} title="Paragrafa git" onclick={() => paragrafaGit(c.a)}>
										<span class="min-w-0 flex-1 text-[12px] leading-snug">{ozet(c.a.metin, KISA)}</span>
									</button>
									<button type="button" class={satirSinifi} title="Paragrafa git" onclick={() => paragrafaGit(c.b)}>
										<span class="min-w-0 flex-1 text-[12px] leading-snug">{ozet(c.b.metin, KISA)}</span>
									</button>
								</div>
								<span class="text-muted-foreground shrink-0 py-1 text-[10px] tabular-nums" title="Anlam yakınlığı">
									{puanYazisi(c.puan)}
								</span>
							</li>
						{/each}
					</ul>
				{/if}
			{:else if sonuclar?.tur === 'bolum'}
				<ul class="flex flex-col" aria-label="Bölüm benzerliği">
					{#each sonuclar.liste as b (b.from)}
						<li class="flex items-baseline gap-1 py-0.5 text-[12px] leading-snug">
							<button
								type="button"
								class="hover:bg-muted/70 focus-visible:bg-muted min-w-0 truncate rounded px-1 text-left outline-none"
								title="Bölüme git"
								onclick={() => bolumeGit(b.baslik, b.from)}
							>
								{b.baslik}
							</button>
							<span class="text-muted-foreground shrink-0" aria-hidden="true">≈</span>
							<button
								type="button"
								class="hover:bg-muted/70 focus-visible:bg-muted min-w-0 flex-1 truncate rounded px-1 text-left outline-none"
								title="Benzeyen bölüme git"
								onclick={() => bolumeGit(b.benzer, b.benzerFrom)}
							>
								{b.benzer}
							</button>
							<span class="text-muted-foreground shrink-0 text-[10px] tabular-nums" title="Anlam yakınlığı">
								{puanYazisi(b.puan)}
							</span>
						</li>
					{/each}
				</ul>
			{/if}
		{/if}
	</div>
</Bolum>
