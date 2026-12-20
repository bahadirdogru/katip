<script lang="ts">
	// "Metin" sekmesinin istatistik bölümleri: sayılar, okunabilirlik, yakın tekrarlar,
	// yazım tutarlılığı, deyimler, az bilinen kelimeler, üslup, köken ve bölüm karşılaştırması.
	import type { Editor } from '@tiptap/core';
	import type { Node as PMNode } from '@tiptap/pm/model';
	import {
		dilBolumOlcumleri,
		dilUyarla,
		sozlukEsAnlamlilar,
		sozlukMetinIstatistigi,
		type Aralik,
		type BolumOlcumu,
		type BulunanSoz,
		type CumleAlintisi,
		type MetinIstatistigi,
		type TutarlilikTuru,
		type YakinTekrar
	} from '$lib/api';
	import { Button } from '$lib/components/ui/button';
	import { araligiDegistir, araligiSec, buyukHarfiKoru, hedefBaglami, kelimeAnahtari } from '$lib/editor/kelime';
	import { belgeAraligi, bolumler, konumluMetin, type Bolum, type KonumluMetin } from '$lib/editor/konum';
	import { aiStore } from '$lib/stores/aiStore.svelte';
	import { baglamStore } from '$lib/stores/baglamStore.svelte';
	import { dilStore } from '$lib/stores/dilStore.svelte';
	import { errorText, toastStore } from '$lib/stores/toastStore.svelte';
	import BolumKutusu from './Bolum.svelte';
	import { izlemeyiEsitle } from './islemler';
	import SozKarti from './SozKarti.svelte';

	interface Props {
		editor: Editor;
	}

	let { editor }: Props = $props();

	const BUYUK_BELGE = 40_000;
	const GORUNEN = 6;
	const EN_COK_ONERI = 6;
	const TUR_ADLARI = { deyim: 'deyim', 'birlesik-fiil': 'birleşik fiil', atasozu: 'atasözü' } as const;
	const TUTARLILIK_ADLARI: Record<TutarlilikTuru, string> = {
		sapka: 'şapkalı / şapkasız',
		bitisik: 'bitişik / ayrı',
		kesme: 'özel ad kesmesi',
		'buyuk-harf': 'büyük / küçük harf'
	};

	let sonuc = $state.raw<MetinIstatistigi | null>(null);
	let karsilastirma = $state.raw<{ bolum: Bolum; olcum: BolumOlcumu }[]>([]);
	let hata = $state<string | null>(null);
	/** Yalnızca bu aralık inceleniyor; belge değişince tüm metne dönülür */
	let secim = $state.raw<{ from: number; to: number } | null>(null);
	let hepsi = $state<Record<string, boolean>>({});

	let incelenen: { belge: PMNode; metin: KonumluMetin } | null = null;
	let istekNo = 0;

	let secimVar = $derived.by(() => {
		void aiStore.editorTick;
		return !editor.state.selection.empty;
	});

	async function cikar() {
		const no = ++istekNo;
		const belge = editor.state.doc;
		const metin = konumluMetin(belge, secim?.from, secim?.to);
		const parcalar = secim ? [] : bolumler(belge);
		incelenen = { belge, metin };
		try {
			const [s, olcumler] = await Promise.all([
				sozlukMetinIstatistigi(metin.metin),
				parcalar.length > 1 ? dilBolumOlcumleri(parcalar.map((b) => b.metin)) : []
			]);
			if (no !== istekNo) return;
			sonuc = s;
			karsilastirma = olcumler.map((olcum, i) => ({ bolum: parcalar[i], olcum }));
			acik = null;
			hata = null;
		} catch (e) {
			if (no === istekNo) hata = errorText(e);
		}
	}

	$effect(() => {
		void aiStore.editorTick;
		if (!dilStore.masaustu) return;
		const belge = editor.state.doc;
		if (incelenen && belge.eq(incelenen.belge)) return;
		const gecikme = incelenen === null ? 0 : belge.content.size > BUYUK_BELGE ? 2500 : 900;
		const zamanlayici = setTimeout(() => {
			secim = null;
			void cikar();
		}, gecikme);
		return () => clearTimeout(zamanlayici);
	});

	function secimiIncele() {
		const { from, to } = editor.state.selection;
		secim = { from, to };
		void cikar();
	}

	function tumMetneDon() {
		secim = null;
		void cikar();
	}

	/** Aralığın belgedeki yeri; metin bu arada değiştiyse uyarır. */
	function yeriniBul(a: Aralik) {
		if (!incelenen || !editor.state.doc.eq(incelenen.belge)) {
			toastStore.info('Metin değişti; sonuçlar birazdan yenilenecek.');
			return null;
		}
		return belgeAraligi(incelenen.metin, a.bas, a.son);
	}

	function git(a: Aralik) {
		const yer = yeriniBul(a);
		if (yer) araligiSec(editor, yer);
	}

	/** Aynı ögeye tıkladıkça sıradaki geçişe gider. */
	let gezinme: { anahtar: string; sira: number } | null = null;
	function sonraki(anahtar: string, gecisler: Aralik[]) {
		const sira = gezinme?.anahtar === anahtar ? (gezinme.sira + 1) % gecisler.length : 0;
		gezinme = { anahtar, sira };
		git(gecisler[sira]);
	}

	// --- Sayılar ---
	const sayi = (n: number) => n.toLocaleString('tr-TR');
	const yuzde = (n: number | null) => (n === null ? '—' : `%${sayi(Math.round(n))}`);

	function sure(sn: number): string {
		if (sn < 60) return `${sn} sn`;
		const dk = Math.round(sn / 60);
		return dk < 60 ? `${dk} dk` : `${Math.floor(dk / 60)} sa ${dk % 60} dk`;
	}

	let olcumler = $derived.by(() => {
		if (!sonuc) return [];
		const farkli = (tur: BulunanSoz['tur']) => sonuc?.sozler.filter((s) => s.tur === tur).length ?? 0;
		return [
			{ ad: 'kelime', deger: sayi(sonuc.kelime), aciklama: 'Boşlukla ayrılmış kelimeler' },
			{ ad: 'harf', deger: sayi(sonuc.harf), aciklama: 'Rakam, boşluk ve noktalama sayılmaz' },
			{
				ad: 'farklı kavram',
				deger: sayi(sonuc.kavram),
				aciklama:
					'Sözlükte tanımı olan farklı kelimeler; çekimli biçimler tek sayılır, etkisiz kelimeler (ve, bir, bu…) sayılmaz'
			},
			{ ad: 'deyim', deger: sayi(sonuc.deyim), aciklama: `${farkli('deyim')} farklı deyim` },
			{ ad: 'atasözü', deger: sayi(sonuc.atasozu), aciklama: `${farkli('atasozu')} farklı atasözü` },
			{
				ad: 'birleşik fiil',
				deger: sayi(sonuc.birlesikFiil),
				aciklama: 'Yardımcı fiille kurulan sıradan sözler (yardım etmek, izin vermek)'
			},
			{ ad: 'cümle', deger: sayi(sonuc.uslup.olcum.cumle), aciklama: 'Başlıklar sayılmaz' },
			{
				ad: 'kelime/cümle',
				deger: sonuc.uslup.olcum.ortalamaCumle.toLocaleString('tr-TR'),
				aciklama: 'Ortalama cümle uzunluğu'
			},
			{
				ad: 'okuma süresi',
				deger: sure(sonuc.uslup.okumaSuresi),
				aciklama: 'Dakikada 166 kelimeyle sessiz okuma tahmini'
			}
		];
	});

	let koken = $derived.by(() => {
		if (!sonuc || sonuc.kavram === 0) return [];
		const kayitli = sonuc.kokenler.reduce((t, k) => t + k.adet, 0);
		return [
			...sonuc.kokenler.slice(0, 6),
			{ dil: 'kaydı yok (çoğu Türkçe)', adet: Math.max(0, sonuc.kavram - kayitli) }
		].map((k) => ({ ...k, pay: (k.adet / (sonuc?.kavram ?? 1)) * 100 }));
	});

	// --- Yakın tekrarlar: eş anlamlı önerisi ---
	interface Oneri {
		anahtar: string;
		/** Değiştirilecek geçiş */
		gecis: YakinTekrar['gecisler'][number];
		oneriler: { metin: string; uyarlandi: boolean }[] | null;
	}
	let acik = $state.raw<Oneri | null>(null);
	let oneriNo = 0;

	async function tekrarSec(t: YakinTekrar, anahtar: string, gecis: YakinTekrar['gecisler'][number]) {
		git(gecis.aralik);
		const no = ++oneriNo;
		acik = { anahtar, gecis, oneriler: null };
		let oneriler: { metin: string; uyarlandi: boolean }[] = [];
		try {
			const hepsi = (await sozlukEsAnlamlilar(t.kok)).map((e) => e.kelime);
			// Bağlam modeli kuruluysa tüm eş anlamlılar bu cümleye göre sıralanır, en iyileri önerilir.
			const yer = yeriniBul(gecis.aralik);
			const baglam = yer && hedefBaglami(editor.state.doc, { ...yer, metin: gecis.metin, cokSozcuklu: false });
			const sirali = baglam ? await baglamStore.sirala(baglam.once, baglam.sonra, gecis.metin, t.kok, hepsi) : null;
			if (sirali) {
				oneriler = sirali
					.slice(0, EN_COK_ONERI)
					.map((a) => ({ metin: a.bicim ?? a.kelime, uyarlandi: a.bicim != null || kelimeAnahtari(gecis.metin) === kelimeAnahtari(t.kok) }));
			} else {
				const es = hepsi.slice(0, EN_COK_ONERI);
				const uyarlanan = es.length > 0 ? await dilUyarla(gecis.metin, t.kok, es) : [];
				oneriler = es.map((e, i) => ({ metin: uyarlanan[i] ?? e, uyarlandi: uyarlanan[i] != null }));
			}
		} catch (e) {
			toastStore.warning(errorText(e));
		}
		if (no === oneriNo) acik = { anahtar, gecis, oneriler };
	}

	function degistir({ metin, uyarlandi }: { metin: string; uyarlandi: boolean }) {
		if (!acik) return;
		const { gecis } = acik;
		const yer = yeriniBul(gecis.aralik);
		if (!yer) return;
		const yeni = buyukHarfiKoru(gecis.metin, metin);
		if (!araligiDegistir(editor, yer.from, yer.to, yeni)) return;
		izlemeyiEsitle(editor);
		acik = null;
		const ipucu = uyarlandi ? '' : ' Ekleri kendiniz uyarlayın.';
		toastStore.success(`«${gecis.metin}» → «${yeni}» (geri almak için Ctrl+Z).${ipucu}`);
	}

	const gorunen = <T,>(liste: T[], ad: string): T[] => (hepsi[ad] ? liste : liste.slice(0, GORUNEN));

	const satir =
		'hover:bg-muted/70 focus-visible:bg-muted -mx-1 block w-[calc(100%+0.5rem)] rounded px-1 py-1 text-left outline-none';
</script>

{#snippet dahaFazla(ad: string, toplam: number)}
	{#if toplam > GORUNEN}
		<button
			type="button"
			class="text-muted-foreground hover:text-foreground mt-1 text-[11px] underline-offset-2 hover:underline"
			onclick={() => (hepsi[ad] = !hepsi[ad])}
		>
			{hepsi[ad] ? 'daha az göster' : `tümünü göster (${toplam})`}
		</button>
	{/if}
{/snippet}

{#snippet cumleler(liste: CumleAlintisi[], etiket: string)}
	<ul aria-label={etiket}>
		{#each liste as c (c.aralik.bas)}
			<li>
				<button type="button" class={satir} title="Metinde göster" onclick={() => git(c.aralik)}>
					<span class="line-clamp-2 text-xs leading-snug">{c.metin}</span>
					<span class="text-muted-foreground text-[11px]">{c.kelime} kelime</span>
				</button>
			</li>
		{/each}
	</ul>
{/snippet}

<BolumKutusu baslik="İstatistikler" not={secim ? 'yalnızca seçim' : undefined}>
	{#if hata}
		<p class="text-muted-foreground text-xs">{hata}</p>
	{:else if !sonuc}
		<p class="text-muted-foreground text-xs">Sayılıyor…</p>
	{:else}
		<dl class="grid grid-cols-3 gap-2">
			{#each olcumler as o (o.ad)}
				<div class="flex flex-col-reverse" title={o.aciklama}>
					<dt class="text-muted-foreground text-[11px]">{o.ad}</dt>
					<dd class="text-base leading-tight font-semibold tabular-nums">{o.deger}</dd>
				</div>
			{/each}
		</dl>
		<div class="mt-2 flex gap-1">
			<Button
				variant="outline"
				size="xs"
				class="text-[11px]"
				disabled={!secimVar}
				title={secimVar ? undefined : 'Önce metinde bir bölüm seçin'}
				onclick={secimiIncele}
			>
				Seçimi incele
			</Button>
			{#if secim}
				<Button variant="ghost" size="xs" class="text-[11px]" onclick={tumMetneDon}>Tüm metne dön</Button>
			{/if}
		</div>
	{/if}
</BolumKutusu>

{#if sonuc && !hata && sonuc.uslup.olcum.cumle > 0}
	{@const u = sonuc.uslup}
	{#if u.olcum.okunabilirlik}
		{@const o = u.olcum.okunabilirlik}
		<BolumKutusu baslik="Okunabilirlik" not="{o.duzey} · {o.puan}/100">
			<p class="text-muted-foreground text-[11px] leading-snug">
				Ateşman puanı: cümleler ve kelimeler kısaldıkça yükselir. 70 ve üstü kolay, 50–69 orta, altı zordur.
			</p>
			{#if u.zorCumleler.length > 0}
				<p class="mt-2 text-[11px] font-medium">En zor cümleler</p>
				{@render cumleler(u.zorCumleler, 'En zor cümleler')}
			{/if}
		</BolumKutusu>
	{/if}

	{#if u.tekrarlar.length > 0}
		<BolumKutusu baslik="Yakın tekrarlar" sayi={u.tekrarlar.length}>
			<p class="text-muted-foreground mb-1 text-[11px] leading-snug">
				Birkaç cümle içinde yinelenen kelimeler. Bir geçişe tıklayınca metinde seçilir ve eş anlamlıları önerilir.
			</p>
			<ul aria-label="Yakın tekrarlar">
				{#each gorunen(u.tekrarlar, 'tekrar') as t (t.gecisler[0].aralik.bas)}
					{@const anahtar = `${t.gecisler[0].aralik.bas}`}
					<li class="py-1">
						<span class="text-[13px] font-medium">{t.kok}</span>
						<span class="text-muted-foreground text-[11px]">{t.gecisler.length} kez</span>
						<span class="mt-0.5 flex flex-wrap gap-1">
							{#each t.gecisler as g (g.aralik.bas)}
								<button
									type="button"
									class="hover:bg-muted focus-visible:ring-ring/50 rounded border px-1.5 text-xs outline-none focus-visible:ring-2 {acik?.gecis ===
									g
										? 'bg-muted'
										: ''}"
									aria-expanded={acik?.gecis === g}
									onclick={() => tekrarSec(t, anahtar, g)}
								>
									{g.metin}
								</button>
							{/each}
						</span>
						{#if acik?.anahtar === anahtar}
							<div class="mt-1.5 flex flex-wrap items-center gap-1 text-xs" role="group" aria-label="Eş anlamlılar">
								{#if acik.oneriler === null}
									<span class="text-muted-foreground text-[11px]">Aranıyor…</span>
								{:else if acik.oneriler.length === 0}
									<span class="text-muted-foreground text-[11px]">Eş anlamlısı bulunamadı.</span>
								{:else}
									<span class="text-muted-foreground text-[11px]">«{acik.gecis.metin}» yerine:</span>
									{#each acik.oneriler as oneri, i (i)}
										<button
											type="button"
											class="bg-muted/50 hover:bg-foreground hover:text-background focus-visible:ring-ring/50 rounded-full border px-2 outline-none focus-visible:ring-2"
											title={oneri.uyarlandi ? 'Metinde değiştir' : 'Metinde değiştir (ekleri kendiniz uyarlayın)'}
											onclick={() => degistir(oneri)}
										>
											{oneri.metin}{oneri.uyarlandi ? '' : '*'}
										</button>
									{/each}
								{/if}
							</div>
						{/if}
					</li>
				{/each}
			</ul>
			{@render dahaFazla('tekrar', u.tekrarlar.length)}
		</BolumKutusu>
	{/if}

	{#if sonuc.tutarlilik.length > 0}
		<BolumKutusu baslik="Yazım tutarlılığı" sayi={sonuc.tutarlilik.length}>
			<p class="text-muted-foreground mb-1 text-[11px] leading-snug">
				Aynı kelimenin metinde farklı yazılışları. Bir biçime tıkladıkça geçişleri arasında gezinilir; en sık biçim
				kalın gösterilir.
			</p>
			<ul aria-label="Yazım tutarlılığı">
				{#each gorunen(sonuc.tutarlilik, 'tutarlilik') as g (`${g.tur}-${g.bicimler[0].gecisler[0].bas}`)}
					{@const anahtar = `yazim-${g.tur}-${g.bicimler[0].gecisler[0].bas}`}
					<li class="py-1">
						<span class="text-muted-foreground text-[11px]">{TUTARLILIK_ADLARI[g.tur]}</span>
						<span class="mt-0.5 flex flex-wrap gap-1">
							{#each g.bicimler as b, i (i)}
								<button
									type="button"
									class="hover:bg-muted focus-visible:ring-ring/50 rounded border px-1.5 text-xs outline-none focus-visible:ring-2 {b.baskin
										? 'font-semibold'
										: ''}"
									title={b.baskin ? 'En sık biçim · metinde sıradaki geçişe git' : 'Metinde sıradaki geçişe git'}
									onclick={() => sonraki(`${anahtar}-${i}`, b.gecisler)}
								>
									{b.yazilis} <span class="text-muted-foreground font-normal tabular-nums">{b.adet}</span>
								</button>
							{/each}
						</span>
						{#if g.not}
							<span class="text-muted-foreground block text-[11px] leading-snug">{g.not}</span>
						{/if}
					</li>
				{/each}
			</ul>
			{@render dahaFazla('tutarlilik', sonuc.tutarlilik.length)}
		</BolumKutusu>
	{/if}

	{#if sonuc.sozler.length > 0}
		<BolumKutusu baslik="Deyim ve atasözleri" sayi={sonuc.sozler.length}>
			<ul aria-label="Metinde geçen deyim ve atasözleri">
				{#each gorunen(sonuc.sozler, 'soz') as s (s.soz.id)}
					<SozKarti soz={s.soz} />
					<li class="-mt-1 pb-1.5 pl-4">
						<button
							type="button"
							class="text-muted-foreground hover:text-foreground text-left text-[11px] break-words underline-offset-2 hover:underline"
							title="Metinde sıradaki geçişe git"
							onclick={() => sonraki(`soz-${s.soz.id}`, s.gecisler)}
						>
							{TUR_ADLARI[s.tur]} · {s.adet} kez: {s.bicimler.map((b) => `“${b}”`).join(', ')}
						</button>
					</li>
				{/each}
			</ul>
			{@render dahaFazla('soz', sonuc.sozler.length)}
		</BolumKutusu>
	{/if}

	{#if sonuc.nadir.length > 0}
		<BolumKutusu baslik="Az bilinen kelimeler" sayi={sonuc.nadir.length}>
			<ul aria-label="Az bilinen kelimeler">
				{#each gorunen(sonuc.nadir, 'nadir') as n (n.kelime)}
					<li>
						<button
							type="button"
							class={satir}
							title="Metinde sıradaki geçişe git"
							onclick={() => sonraki(`nadir-${n.kelime}`, n.gecisler)}
						>
							<span class="text-[13px] font-medium">{n.kelime}</span>
							{#if n.tanim}
								<span class="text-muted-foreground line-clamp-2 text-[11px] leading-snug">{n.tanim}</span>
							{/if}
						</button>
					</li>
				{/each}
			</ul>
			{@render dahaFazla('nadir', sonuc.nadir.length)}
		</BolumKutusu>
	{/if}

	<BolumKutusu baslik="Üslup">
		<dl class="grid grid-cols-3 gap-2">
			<div
				class="flex flex-col-reverse"
				title="100 kelimelik pencerelerde farklı kök yüzdesi; metnin uzunluğundan etkilenmez. 100 kelimeden kısa metinde ölçülmez."
			>
				<dt class="text-muted-foreground text-[11px]">kelime çeşitliliği</dt>
				<dd class="text-base leading-tight font-semibold tabular-nums">{yuzde(u.olcum.cesitlilik)}</dd>
			</div>
			<div class="flex flex-col-reverse" title="Yüklemi edilgen olan cümleler (yapıldı, açıldı)">
				<dt class="text-muted-foreground text-[11px]">edilgen cümle</dt>
				<dd class="text-base leading-tight font-semibold tabular-nums">{yuzde(u.olcum.edilgen)}</dd>
			</div>
			<div class="flex flex-col-reverse" title="Cümle uzunluklarının ne kadar değiştiği">
				<dt class="text-muted-foreground text-[11px]">cümle ritmi</dt>
				<dd class="text-base leading-tight font-semibold">{u.ritim ?? '—'}</dd>
			</div>
		</dl>
		{#if u.uzunluklar.length >= 5}
			{@const enUzun = Math.max(...u.uzunluklar)}
			<div
				class="mt-2 flex h-8 items-end gap-px"
				role="img"
				aria-label="Cümle uzunlukları: en uzun {enUzun} kelime"
				title="Her çubuk bir cümle; en uzunu {enUzun} kelime"
			>
				{#each u.uzunluklar as n, i (i)}
					<span class="bg-foreground/30 min-w-0 flex-1" style="height: {(n / enUzun) * 100}%"></span>
				{/each}
			</div>
		{/if}
		{#if u.ayniEkler.length > 0}
			<p class="mt-2 text-[11px] font-medium">Art arda aynı zamanla biten cümleler</p>
			<ul>
				{#each u.ayniEkler as a (a.aralik.bas)}
					<li>
						<button type="button" class="{satir} text-xs" title="Metinde göster" onclick={() => git(a.aralik)}>
							{a.adet} cümle <span class="text-muted-foreground text-[11px]">{a.zaman}</span>
						</button>
					</li>
				{/each}
			</ul>
		{/if}
		{#if u.ayniBaslangiclar.length > 0}
			<p class="mt-2 text-[11px] font-medium">Art arda aynı kelimeyle başlayan cümleler</p>
			<ul>
				{#each u.ayniBaslangiclar as a (a.aralik.bas)}
					<li>
						<button type="button" class="{satir} text-xs" title="Metinde göster" onclick={() => git(a.aralik)}>
							{a.adet} cümle <span class="text-muted-foreground text-[11px]">«{a.kelime}» ile</span>
						</button>
					</li>
				{/each}
			</ul>
		{/if}
		{#if u.dolguKelimeler.length > 0}
			<p class="mt-2 text-[11px] font-medium">Sık kullanılan bağlaç ve dolgu kelimeleri</p>
			<ul>
				{#each u.dolguKelimeler as d (d.kelime)}
					<li>
						<button
							type="button"
							class="{satir} text-xs"
							title="1000 kelimede {d.binde.toLocaleString('tr-TR')} kez (uyarı eşiği {d.esik.toLocaleString(
								'tr-TR'
							)}) · metinde sıradaki geçişe git"
							onclick={() => sonraki(`dolgu-${d.kelime}`, d.gecisler)}
						>
							«{d.kelime}» {d.adet} kez
							<span class="text-muted-foreground text-[11px]">binde {d.binde.toLocaleString('tr-TR')}</span>
						</button>
					</li>
				{/each}
			</ul>
		{/if}
		{#if u.edilgenCumleler.length > 0}
			<p class="mt-2 text-[11px] font-medium">Edilgen cümleler</p>
			{@render cumleler(u.edilgenCumleler, 'Edilgen cümleler')}
		{/if}
	</BolumKutusu>

	{#if sonuc.kokenler.length > 0}
		<BolumKutusu baslik="Köken dağılımı" acik={false}>
			<p class="text-muted-foreground mb-1 text-[11px] leading-snug">
				Farklı kavramların sözlükteki köken kaydına göre. Kayıtlar eksik olduğundan yaklaşıktır.
			</p>
			<ul class="text-xs">
				{#each koken as k (k.dil)}
					<li class="relative flex justify-between py-1">
						<span>{k.dil}</span>
						<span class="tabular-nums">{k.adet} · {yuzde(k.pay)}</span>
						<span class="bg-foreground/20 absolute bottom-0 left-0 h-px" style="width: {k.pay}%" aria-hidden="true"></span>
					</li>
				{/each}
			</ul>
		</BolumKutusu>
	{/if}

	{#if karsilastirma.length > 1}
		<BolumKutusu baslik="Bölümler" sayi={karsilastirma.length}>
			<table class="w-full text-xs tabular-nums">
				<thead>
					<tr class="text-muted-foreground text-[11px]">
						<th class="text-left font-normal">bölüm</th>
						<th class="pl-2 text-right font-normal">kelime</th>
						<th class="pl-2 text-right font-normal" title="Ateşman okunabilirlik puanı">okun.</th>
						<th class="pl-2 text-right font-normal" title="Kelime çeşitliliği">çeşit.</th>
						<th class="pl-2 text-right font-normal" title="Edilgen cümle oranı">edil.</th>
					</tr>
				</thead>
				<tbody>
					{#each karsilastirma as { bolum, olcum } (bolum.from)}
						<tr class="border-t">
							<td class="w-full max-w-0 py-1">
								<button
									type="button"
									class="block w-full truncate text-left underline-offset-2 hover:underline"
									title={bolum.baslik}
									onclick={() => araligiSec(editor, { from: bolum.parcalar[0].pos, to: bolum.parcalar[0].pos })}
								>
									{bolum.baslik}
								</button>
							</td>
							<td class="pl-2 text-right">{sayi(olcum.kelime)}</td>
							<td class="pl-2 text-right">{olcum.okunabilirlik?.puan ?? '—'}</td>
							<td class="pl-2 text-right">{yuzde(olcum.cesitlilik)}</td>
							<td class="pl-2 text-right">{yuzde(olcum.edilgen)}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</BolumKutusu>
	{/if}
{/if}
