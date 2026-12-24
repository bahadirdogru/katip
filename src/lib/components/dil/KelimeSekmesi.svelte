<script lang="ts">
	// "Kelime" sekmesi: arama, imleci izleme ve bir kelimenin tüm bilgisi
	// (anlamlar, eş/zıt anlamlılar, kök ve ekler, çekim, deyimler, yazım).
	import { untrack } from 'svelte';
	import type { Editor } from '@tiptap/core';
	import ArrowLeftIcon from '@lucide/svelte/icons/arrow-left';
	import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
	import ExternalLinkIcon from '@lucide/svelte/icons/external-link';
	import { openUrl } from '@tauri-apps/plugin-opener';
	import { sozlukOnerile, type SiraliAday } from '$lib/api';
	import { ScrollArea } from '$lib/components/ui/scroll-area';
	import { Switch } from '$lib/components/ui/switch';
	import TooltipButton from '$lib/components/TooltipButton.svelte';
	import { Button } from '$lib/components/ui/button';
	import { hedefBaglami, imlecHedefi, kelimeAnahtari } from '$lib/editor/kelime';
	import { aiStore } from '$lib/stores/aiStore.svelte';
	import { baglamStore } from '$lib/stores/baglamStore.svelte';
	import { dilStore } from '$lib/stores/dilStore.svelte';
	import { toastStore } from '$lib/stores/toastStore.svelte';
	import Anlamlar from './Anlamlar.svelte';
	import AramaKutusu from './AramaKutusu.svelte';
	import Bolum from './Bolum.svelte';
	import Cekim from './Cekim.svelte';
	import { hedefiDegistir, izlemeAnahtari, metneEkle } from './islemler';
	import KelimeCipleri from './KelimeCipleri.svelte';
	import KokEkler from './KokEkler.svelte';
	import SozBolumu from './SozBolumu.svelte';
	import SozKarti from './SozKarti.svelte';
	import YazimBolumu from './YazimBolumu.svelte';

	interface Props {
		editor: Editor;
	}

	let { editor }: Props = $props();

	const IZLEME_GECIKMESI_MS = 350;
	const izleKimligi = $props.id();

	/** Arttıkça arama kutusuna odaklanılır (F7 ile kelimesiz açılış). */
	let odak = $state(0);
	$effect(() => {
		if (!dilStore.odakIstegi) return;
		dilStore.odakIstegi = false;
		untrack(() => odak++);
	});

	// Bölümlerin açık/kapalı durumu aramalar arasında korunur.
	let acik = $state({
		anlamlar: true,
		es: true,
		zit: true,
		kok: true,
		cekim: false,
		deyimler: true,
		atasozleri: false,
		yazim: true,
		birlesik: false,
		sozler: true
	});

	let sonuc = $derived(dilStore.sonuc);
	let madde = $derived(sonuc?.madde ?? null);
	let analiz = $derived(sonuc?.analiz ?? null);

	/** Gösterilen madde, bakılan biçimden farklı mı (kök ya da aksanlı yazım)? */
	let yonlendi = $derived(
		!!sonuc && !!madde && kelimeAnahtari(sonuc.sorgu) !== kelimeAnahtari(madde.kelime)
	);
	/** Bakılan biçim çekimliyse eş anlamlılar olduğu gibi oturmaz (ekler uyarlanmalı). */
	let cekimli = $derived(yonlendi && !!sonuc?.kok);

	/** Başlık: özel adlar sözlükte küçük harfle saklanır; çözümleyicinin yazımı yeğlenir. */
	let baslik = $derived.by(() => {
		if (!sonuc) return '';
		if (!madde) return sonuc.sorgu;
		const ilk = analiz?.cozumler[0];
		if (ilk?.tur === 'Özel ad' && kelimeAnahtari(ilk.kok) === kelimeAnahtari(madde.kelime)) return ilk.kok;
		return madde.kelime;
	});

	let cekimTurleri = $derived.by((): ('Ad' | 'Fiil')[] => {
		const cozumler = analiz?.cozumler ?? [];
		if (cozumler.length === 0) return [];
		const fiil = cozumler.some((c) => c.tur === 'Fiil');
		const ad = cozumler.some((c) => c.tur !== 'Fiil');
		if (fiil && ad) return cozumler[0].tur === 'Fiil' ? ['Fiil', 'Ad'] : ['Ad', 'Fiil'];
		return [];
	});

	let yazimVar = $derived(
		!!sonuc &&
			(sonuc.ozelAdlar.length > 0 ||
				!!madde?.yazim ||
				!!madde?.koken ||
				!!madde?.telaffuz ||
				!!madde?.siklikSirasi ||
				(madde?.benzerYazilanlar.length ?? 0) > 0)
	);

	let bos = $derived(
		!!sonuc &&
			!madde &&
			!(analiz?.bilinen ?? false) &&
			!sonuc.duzeltme &&
			sonuc.ozelAdlar.length === 0 &&
			sonuc.sozler.length === 0
	);

	// Bağlam modeli kuruluysa eş anlamlılar, imlecin bulunduğu cümleye göre sıralanır.
	let sirali = $state<SiraliAday[] | null>(null);
	let siralaniyor = $state(false);
	/** Gösterilen biçimden sözlük biçimine (çekimlenmiş öneriler için). */
	let uyarlananlar = $derived(new Map((sirali ?? []).filter((a) => a.bicim).map((a) => [a.bicim!, a.kelime])));
	// Çekimlenince bakılan kelimenin kendisine dönüşen öneri ("vezirler" için "vezirler") ve
	// aynı biçime düşen yinelemeler gösterilmez.
	let esAnlamlilar = $derived.by(() => {
		const hepsi = sirali
			? sirali.map((a) => a.bicim ?? a.kelime)
			: (madde?.esAnlamlilar.map((x) => x.kelime) ?? []);
		const kendisi = sirali && sonuc ? kelimeAnahtari(sonuc.sorgu) : null;
		return [...new Set(hepsi)].filter((k) => kelimeAnahtari(k) !== kendisi);
	});

	$effect(() => {
		const s = sonuc;
		const m = madde;
		sirali = null;
		siralaniyor = false;
		if (!s || !m || s.cokSozcuklu || m.esAnlamlilar.length < 2 || !baglamStore.kurulu) return;
		// Yalnızca bakılan kelime metinde imlecin altındaysa: bağlam o cümledir.
		const hedef = untrack(() => (editor.isDestroyed ? null : imlecHedefi(editor.state)));
		if (!hedef || hedef.cokSozcuklu || kelimeAnahtari(hedef.metin) !== kelimeAnahtari(s.sorgu)) return;
		const baglam = untrack(() => hedefBaglami(editor.state.doc, hedef));
		if (!baglam) return;
		let iptal = false;
		siralaniyor = true;
		const kok = s.kok ?? (yonlendi ? null : m.kelime);
		void baglamStore
			.sirala(baglam.once, baglam.sonra, hedef.metin, kok, m.esAnlamlilar.map((x) => x.kelime))
			.then((r) => {
				if (!iptal) sirali = r;
			})
			.finally(() => {
				if (!iptal) siralaniyor = false;
			});
		return () => {
			iptal = true;
		};
	});

	$effect(() => {
		if (baglamStore.kurulu === null) void baglamStore.yenile();
	});

	function esAnlamliyaBak(kelime: string) {
		bak(uyarlananlar.get(kelime) ?? kelime);
	}

	function esAnlamliyiKoy(kelime: string) {
		hedefiDegistir(editor, kelime, { cekimli: cekimli && !uyarlananlar.has(kelime) });
	}

	function bak(kelime: string) {
		void dilStore.ara(kelime);
	}

	function degistir(kelime: string) {
		hedefiDegistir(editor, kelime, { cekimli });
	}

	function duzelt(dogru: string) {
		if (sonuc) hedefiDegistir(editor, dogru, { beklenen: sonuc.sorgu });
	}

	async function tdkdaAc(kelime: string) {
		try {
			await openUrl(`https://sozluk.gov.tr/?kelime=${encodeURIComponent(kelime)}`);
		} catch {
			toastStore.warning('Tarayıcı açılamadı.');
		}
	}

	// İmleci izle: imleç bir kelimede durunca (kısa gecikmeyle) o kelimeye bakılır.
	// Bu bileşen yalnızca Dil paneli açıkken bağlıdır.
	$effect(() => {
		void aiStore.editorTick;
		if (!dilStore.imleciIzle || !dilStore.masaustu) return;
		const zamanlayici = setTimeout(() => {
			if (editor.isDestroyed) return;
			const hedef = imlecHedefi(editor.state);
			if (!hedef) return;
			const anahtar = izlemeAnahtari(hedef);
			if (anahtar === dilStore.sonIzlenen) return;
			dilStore.sonIzlenen = anahtar;
			if (kelimeAnahtari(hedef.metin) === kelimeAnahtari(dilStore.sonuc?.sorgu ?? '')) return;
			void dilStore.ara(hedef.metin, { gecmiseEkle: false, cokSozcuklu: hedef.cokSozcuklu });
		}, IZLEME_GECIKMESI_MS);
		return () => clearTimeout(zamanlayici);
	});

	$effect(() => {
		void dilStore.kaynaklariYukle();
	});
</script>

<div class="flex h-full min-h-0 flex-col">
	<div class="flex shrink-0 flex-col gap-2 border-b px-3 py-2">
		<div class="flex items-center gap-1">
			<TooltipButton
				label="Geri"
				size="icon-xs"
				class="text-muted-foreground size-7"
				disabled={!dilStore.geriVar}
				onclick={() => dilStore.geri()}
			>
				<ArrowLeftIcon />
			</TooltipButton>
			<TooltipButton
				label="İleri"
				size="icon-xs"
				class="text-muted-foreground size-7"
				disabled={!dilStore.ileriVar}
				onclick={() => dilStore.ileri()}
			>
				<ArrowRightIcon />
			</TooltipButton>
			<AramaKutusu
				bind:value={dilStore.girilen}
				etiket="Sözlükte ara"
				placeholder="Kelime ara…"
				yukleniyor={dilStore.yukleniyor}
				{odak}
				onerileriGetir={(onek) => sozlukOnerile(onek, 8)}
				onAra={bak}
			/>
		</div>
		<div class="flex items-center gap-2">
			<Switch
				id={izleKimligi}
				size="sm"
				checked={dilStore.imleciIzle}
				onCheckedChange={(v) => dilStore.imleciIzleAyarla(v)}
			/>
			<label for={izleKimligi} class="text-muted-foreground cursor-pointer text-[11px] select-none">
				İmleci izle
				<span class="text-muted-foreground/70">— metinde üzerinde durduğunuz kelimeye bakar</span>
			</label>
		</div>
	</div>

	<ScrollArea class="min-h-0 flex-1">
		<div class="w-full min-w-0" aria-live="polite" aria-busy={dilStore.yukleniyor}>
			{#if dilStore.hata}
				<div class="px-4 py-8 text-center">
					<p class="text-sm font-medium">Sözlük kullanılamıyor</p>
					<p class="text-muted-foreground mt-1 text-xs break-words">{dilStore.hata}</p>
				</div>
			{:else if !sonuc}
				<div class="px-4 py-10 text-center">
					<p class="text-muted-foreground text-xs">
						Bir kelime arayın ya da metinde bir kelimenin üzerine gelin.
					</p>
					<p class="text-muted-foreground/70 mt-1 text-[11px]">
						Tanımlar, eş anlamlılar, ekler, çekim ve deyimler — hepsi çevrimdışı.
					</p>
				</div>
			{:else}
				{#key sonuc}
					<header class="px-3 pt-3 pb-2">
						<div class="flex flex-wrap items-baseline gap-x-2">
							<h3 class="text-lg leading-tight font-semibold break-words">
								{baslik}
							</h3>
							{#if madde?.telaffuz}
								<span class="text-muted-foreground font-mono text-xs">/{madde.telaffuz}/</span>
							{/if}
						</div>
						{#if yonlendi && madde}
							<p class="text-muted-foreground mt-0.5 text-xs">
								«{sonuc.sorgu}» → {sonuc.kok ? 'kök' : 'madde'}:
								<span class="text-foreground font-medium">{baslik}</span>
								{#if madde.eslesme === 'duz' && !sonuc.kok}
									<span>(aksanlı yazım)</span>
								{/if}
							</p>
						{/if}
						{#if sonuc.digerKokler.length > 0}
							<p class="text-muted-foreground mt-1 flex flex-wrap items-center gap-x-1.5 text-xs">
								<span>Şu da olabilir:</span>
								{#each sonuc.digerKokler as kok (kok)}
									<button
										type="button"
										class="text-foreground underline-offset-2 outline-none hover:underline focus-visible:underline"
										onclick={() => bak(kok)}>{kok}</button
									>
								{/each}
							</p>
						{/if}
						{#if bos}
							<p class="text-muted-foreground mt-1 text-xs">Sözlükte bulunamadı.</p>
						{:else if !sonuc.cokSozcuklu && (!madde || madde.turler.length === 0)}
							<p class="text-muted-foreground mt-1 text-xs">Sözlükte bu kelimenin tanımı yok.</p>
						{/if}

						{#if sonuc.duzeltme}
							{@const d = sonuc.duzeltme}
							<div class="border-warning/40 bg-warning/5 mt-2 rounded-md border px-2 py-1.5 text-xs" role="note">
								<p class="text-muted-foreground text-[11px]">Sık yapılan yazım yanlışı</p>
								<p class="mt-0.5 flex flex-wrap items-center gap-x-2 gap-y-1">
									<span class="text-[13px]">
										<span class="decoration-destructive/70 line-through">{d.yanlis}</span>
										<span class="text-muted-foreground" aria-label="doğrusu">→</span>
										<button
											type="button"
											class="font-semibold underline-offset-2 outline-none hover:underline focus-visible:underline"
											title="Sözlükte bak: {d.dogru}"
											onclick={() => bak(d.dogru)}>{d.dogru}</button
										>
									</span>
									<Button
										size="xs"
										variant="outline"
										class="ml-auto h-5 text-[11px]"
										title="Metindeki «{sonuc.sorgu}» kelimesini düzeltir"
										onclick={() => duzelt(d.dogru)}
									>
										düzelt
									</Button>
								</p>
								{#if d.aciklama}
									<p class="text-muted-foreground mt-1">{d.aciklama}</p>
								{/if}
							</div>
						{/if}
					</header>

					<div class="border-t">
						{#if madde && madde.turler.length > 0}
							<Bolum baslik="Anlamlar" bind:acik={acik.anlamlar}>
								<Anlamlar turler={madde.turler} onSec={bak} />
							</Bolum>
						{/if}

						{#if madde && esAnlamlilar.length > 0}
							<Bolum baslik="Eş anlamlılar" sayi={esAnlamlilar.length} bind:acik={acik.es}>
								<KelimeCipleri
									etiket="Eş anlamlılar"
									kelimeler={esAnlamlilar}
									onSec={esAnlamliyaBak}
									onDegistir={esAnlamliyiKoy}
								/>
								{#if sirali}
									<p class="text-muted-foreground mt-2 text-[11px]">
										Cümleye en iyi oturandan başlayarak sıralandı (BERTurk).{#if uyarlananlar.size > 0}
											Öneriler «{sonuc.sorgu}» kelimesinin ekleriyle çekimlendi.{/if}
									</p>
								{:else if siralaniyor}
									<p class="text-muted-foreground mt-2 text-[11px]">Cümleye göre sıralanıyor…</p>
								{/if}
								{#if cekimli && (!sirali || uyarlananlar.size < esAnlamlilar.length)}
									<p class="text-muted-foreground mt-2 text-[11px]">
										«{sonuc.sorgu}» çekimli: {sirali && uyarlananlar.size > 0
											? 'çekimlenemeyenleri'
											: ''} değiştirirseniz ekleri kendiniz uyarlayın.
									</p>
								{/if}
							</Bolum>
						{/if}

						{#if madde && madde.zitAnlamlilar.length > 0}
							<Bolum baslik="Zıt anlamlılar" sayi={madde.zitAnlamlilar.length} bind:acik={acik.zit}>
								<KelimeCipleri
									etiket="Zıt anlamlılar"
									kelimeler={madde.zitAnlamlilar.map((x) => x.kelime)}
									onSec={bak}
									onDegistir={degistir}
								/>
								{#if cekimli}
									<p class="text-muted-foreground mt-2 text-[11px]">
										«{sonuc.sorgu}» çekimli: değiştirirseniz ekleri kendiniz uyarlayın.
									</p>
								{/if}
							</Bolum>
						{/if}

						{#if sonuc.sozler.length > 0}
							<Bolum baslik="Deyimler ve atasözleri" sayi={sonuc.sozler.length} bind:acik={acik.sozler}>
								<ul class="divide-border/60 -my-1 flex flex-col divide-y">
									{#each sonuc.sozler as soz (soz.id)}
										<SozKarti {soz} tipGoster acik={sonuc.sozler.length <= 3} onEkle={(m) => metneEkle(editor, m)} />
									{/each}
								</ul>
							</Bolum>
						{/if}

						{#if analiz && !sonuc.cokSozcuklu && (analiz.bilinen || analiz.tahminiKok || analiz.heceler.length > 0)}
							<Bolum baslik="Kök ve ekler" bind:acik={acik.kok}>
								<KokEkler {analiz} onSec={bak} />
							</Bolum>
						{/if}

						{#if analiz?.bilinen && !sonuc.cokSozcuklu}
							<Bolum baslik="Çekim" bind:acik={acik.cekim} not={acik.cekim ? undefined : 'tabloları göster'}>
								<Cekim kelime={sonuc.sorgu} turler={cekimTurleri} />
							</Bolum>
						{/if}

						{#if madde && madde.deyimSayisi > 0}
							<Bolum baslik="Deyimler" sayi={madde.deyimSayisi} bind:acik={acik.deyimler}>
								<SozBolumu
									{editor}
									kelime={madde.kelime}
									tip="deyim"
									sozler={madde.deyimler}
									toplam={madde.deyimSayisi}
								/>
							</Bolum>
						{/if}

						{#if madde && madde.atasozuSayisi > 0}
							<Bolum baslik="Atasözleri" sayi={madde.atasozuSayisi} bind:acik={acik.atasozleri}>
								<SozBolumu
									{editor}
									kelime={madde.kelime}
									tip="atasozu"
									sozler={madde.atasozleri}
									toplam={madde.atasozuSayisi}
								/>
							</Bolum>
						{/if}

						{#if yazimVar}
							<Bolum baslik="Yazım" bind:acik={acik.yazim}>
								<YazimBolumu {sonuc} onSec={bak} />
							</Bolum>
						{/if}

						{#if madde && madde.birlesikler.length > 0}
							<Bolum baslik="Birleşik sözler" sayi={madde.birlesikler.length} bind:acik={acik.birlesik}>
								<KelimeCipleri etiket="Birleşik sözler" kelimeler={madde.birlesikler} onSec={bak} />
							</Bolum>
						{/if}
					</div>

					<footer class="border-t px-3 py-2">
						<button
							type="button"
							class="text-muted-foreground hover:text-foreground inline-flex items-center gap-1 text-[11px] underline-offset-2 outline-none hover:underline focus-visible:underline"
							title="sozluk.gov.tr sayfasını tarayıcıda açar (internet gerekir)"
							onclick={() => tdkdaAc(madde?.kelime ?? sonuc.sorgu)}
						>
							TDK'da aç <ExternalLinkIcon class="size-3" />
						</button>
					</footer>
				{/key}
			{/if}
		</div>
	</ScrollArea>
</div>
