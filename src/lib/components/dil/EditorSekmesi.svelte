<script lang="ts">
	// "Editör" sekmesi: bir editörün metne baktığı beş aşama tek yerde —
	// 1) noktalama ve dil bilgisi, 2) editoryal değerlendirme (devrik cümle, kip, yarım kalanlar),
	// 3) hikâye tutarlılığı (kişi özellikleri, zaman ifadeleri), 4) okur seviyesine uygunluk,
	// 5) bölümler arası üslup birliği. Kural ve ölçümle çalışır; dil modeli gerekmez.
	// Rust tarafı: src-tauri/src/dil/editoryal.rs
	import type { Editor } from '@tiptap/core';
	import type { Node as PMNode } from '@tiptap/pm/model';
	import RefreshCwIcon from '@lucide/svelte/icons/refresh-cw';
	import {
		adlarDizini,
		editorDegerlendir,
		type EditorIsareti,
		type EditorRaporu,
		type EditorYeri,
		type Okur
	} from '$lib/api';
	import { Button } from '$lib/components/ui/button';
	import { ScrollArea } from '$lib/components/ui/scroll-area';
	import { araligiSec } from '$lib/editor/kelime';
	import { belgeAraligi, bolumler, type Bolum } from '$lib/editor/konum';
	import { paragraflariTopla } from '$lib/editor/paragraf';
	import { aiStore } from '$lib/stores/aiStore.svelte';
	import { dilBilgisiStore, NOKTALAMA_ONEKI } from '$lib/stores/dilBilgisiStore.svelte';
	import { dilStore } from '$lib/stores/dilStore.svelte';
	import { varlikModeli } from '$lib/stores/kucukModelStore.svelte';
	import { isOpen, reviewStore } from '$lib/stores/reviewStore.svelte';
	import { readStored, writeStored } from '$lib/stores/storage';
	import { errorText, toastStore } from '$lib/stores/toastStore.svelte';
	import BolumKutusu from './Bolum.svelte';

	interface Props {
		editor: Editor;
	}

	let { editor }: Props = $props();

	const OKUR_ANAHTARI = 'katip-editor-okur';
	const OKURLAR: { deger: Okur; ad: string }[] = [
		{ deger: 'ilk-okuma', ad: '6–8 yaş' },
		{ deger: 'cocuk', ad: '9–11 yaş' },
		{ deger: 'genc', ad: '12–14 yaş' },
		{ deger: 'yetiskin', ad: 'Yetişkin' }
	];
	const GORUNEN = 8;
	const BUYUK_BELGE = 40_000;
	const kimlik = $props.id();

	const kayitli = readStored(OKUR_ANAHTARI);
	let okur = $state<Okur>(OKURLAR.some((o) => o.deger === kayitli) ? (kayitli as Okur) : 'yetiskin');
	let rapor = $state.raw<EditorRaporu | null>(null);
	let hata = $state<string | null>(null);
	let calisiyor = $state(false);
	let hepsi = $state<Record<string, boolean>>({});
	/** Kişi özellikleri arandı mı (ad modeli kuruluysa) */
	let kisilerArandi = $state(false);
	let kisiHatasi = $state<string | null>(null);

	let incelenen: { belge: PMNode; bolumler: Bolum[]; okur: Okur } | null = null;
	/** Ekrandaki raporun çıkarıldığı belge; konumlar yalnızca ona göre geçerlidir. */
	let raporKaynagi: { belge: PMNode; bolumler: Bolum[] } | null = null;
	let istekNo = 0;

	async function degerlendir() {
		const no = ++istekNo;
		const belge = editor.state.doc;
		const parcalar = bolumler(belge);
		const secilen = okur;
		incelenen = { belge, bolumler: parcalar, okur: secilen };
		if (parcalar.length === 0) {
			rapor = null;
			raporKaynagi = null;
			hata = 'Metin boş.';
			calisiyor = false;
			return;
		}
		calisiyor = true;
		const girdi = parcalar.map((b) => ({ baslik: b.baslik, metin: b.metin }));
		try {
			const ilk = await editorDegerlendir(girdi, [], secilen);
			if (no !== istekNo) return;
			rapor = ilk;
			raporKaynagi = { belge, bolumler: parcalar };
			hata = null;
			kisilerArandi = false;
			kisiHatasi = null;
			// Kişi adları ad modelinden gelir; kurulu değilse özellikler aranmaz.
			try {
				await varlikModeli.yenile();
				if (!varlikModeli.kurulu || no !== istekNo) return;
				const dizin = await adlarDizini(paragraflariTopla(belge, 1).map((p) => p.metin));
				const kisiler = dizin.adlar.filter((a) => a.tur === 'kisi').map((a) => a.ad);
				if (no !== istekNo) return;
				if (kisiler.length > 0) {
					const tam = await editorDegerlendir(girdi, kisiler, secilen);
					if (no !== istekNo) return;
					rapor = tam;
				}
				kisilerArandi = true;
			} catch (e) {
				if (no === istekNo) kisiHatasi = errorText(e);
			}
		} catch (e) {
			// İlk aşama hata verdiyse eski belgenin raporu ekranda kalmaz.
			if (no === istekNo) {
				rapor = null;
				raporKaynagi = null;
				hata = errorText(e);
			}
		} finally {
			if (no === istekNo) calisiyor = false;
		}
	}

	$effect(() => {
		void aiStore.editorTick;
		if (!dilStore.masaustu) return;
		const belge = editor.state.doc;
		const secilen = okur;
		if (incelenen && belge.eq(incelenen.belge) && incelenen.okur === secilen) return;
		const gecikme = incelenen === null || incelenen.okur !== secilen ? 0 : belge.content.size > BUYUK_BELGE ? 4000 : 1500;
		const zamanlayici = setTimeout(degerlendir, gecikme);
		return () => clearTimeout(zamanlayici);
	});

	function okurSec(v: string) {
		okur = v as Okur;
		writeStored(OKUR_ANAHTARI, okur);
	}

	function git(bolum: number, aralik: { bas: number; son: number }) {
		if (!raporKaynagi || !editor.state.doc.eq(raporKaynagi.belge)) {
			toastStore.info('Metin değişti; sonuçlar birazdan yenilenecek.');
			return;
		}
		const b = raporKaynagi.bolumler[bolum];
		const yer = b && belgeAraligi(b, aralik.bas, aralik.son);
		if (yer) araligiSec(editor, yer);
	}

	/** Aynı kelimeye tıkladıkça sıradaki geçiş. */
	let gezinme: { anahtar: string; sira: number } | null = null;
	function sonraki(anahtar: string, gecisler: [number, { bas: number; son: number }][]) {
		const sira = gezinme?.anahtar === anahtar ? (gezinme.sira + 1) % gecisler.length : 0;
		gezinme = { anahtar, sira };
		git(...gecisler[sira]);
	}

	type Konumlu<T> = T & { bolum: number };
	const topla = <T,>(al: (b: EditorRaporu['bolumler'][number]) => T[]): Konumlu<T>[] =>
		(rapor?.bolumler ?? []).flatMap((b, i) => al(b).map((x) => ({ ...x, bolum: i })));

	let devrik = $derived(topla<EditorYeri>((b) => b.devrik));
	let kip = $derived(topla<EditorIsareti>((b) => b.kip));
	let yarim = $derived(topla<EditorIsareti>((b) => b.yarim));
	let zamanlar = $derived(topla<EditorYeri>((b) => b.zamanIfadeleri));
	let uzun = $derived(topla<EditorYeri>((b) => b.uzunCumleler));
	let devrikSayisi = $derived((rapor?.bolumler ?? []).reduce((t, b) => t + b.devrikSayisi, 0));
	let uzunSayisi = $derived((rapor?.bolumler ?? []).reduce((t, b) => t + b.uzunCumleSayisi, 0));
	let celiskiler = $derived((rapor?.ozellikler ?? []).filter((o) => o.celiski));
	let cokBolum = $derived((rapor?.bolumler.length ?? 0) > 1);
	let anlatiCumlesi = $derived((rapor?.bolumler ?? []).reduce((t, b) => t + b.anlatiCumlesi, 0));

	// 1. aşama: açık öneri kartları
	let acikOneriler = $derived(reviewStore.reviews.filter((r) => r.kind === 'grammar' && isOpen(r)));
	let noktalamaOnerisi = $derived(acikOneriler.filter((r) => r.summary.startsWith(NOKTALAMA_ONEKI)).length);
	let dilBilgisiOnerisi = $derived(acikOneriler.length - noktalamaOnerisi);

	const gorunen = <T,>(liste: T[], ad: string): T[] => (hepsi[ad] ? liste : liste.slice(0, GORUNEN));
	const yuzde = (n: number | null) => (n === null ? '—' : `%${n.toLocaleString('tr-TR')}`);
	const bolumAdi = (i: number) => rapor?.bolumler[i]?.baslik ?? '';

	const satir =
		'hover:bg-muted/70 focus-visible:bg-muted -mx-1 block w-[calc(100%+0.5rem)] rounded px-1 py-1 text-left outline-none';
	const aciklama = 'text-muted-foreground text-[11px] leading-snug';
	const altBaslik = 'mt-2 text-[11px] font-medium';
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

{#snippet yerler(liste: Konumlu<EditorYeri & { neden?: string }>[], ad: string, etiket: string)}
	<ul aria-label={etiket}>
		{#each gorunen(liste, ad) as y (y.bolum + ':' + y.aralik.bas + ':' + y.aralik.son)}
			<li>
				<button type="button" class={satir} title="Metinde göster" onclick={() => git(y.bolum, y.aralik)}>
					<span class="line-clamp-2 text-xs leading-snug">{y.metin}</span>
					{#if y.neden || cokBolum}
						<span class="text-muted-foreground block text-[11px]">
							{y.neden ?? ''}{y.neden && cokBolum ? ' · ' : ''}{cokBolum ? bolumAdi(y.bolum) : ''}
						</span>
					{/if}
				</button>
			</li>
		{/each}
	</ul>
	{@render dahaFazla(ad, liste.length)}
{/snippet}

<ScrollArea class="h-full min-h-0">
	<div class="w-full min-w-0">
		<div class="flex flex-wrap items-center gap-2 border-b px-3 py-2">
			<label for="{kimlik}-okur" class="text-muted-foreground text-[11px]">Hedef okur</label>
			<select
				id="{kimlik}-okur"
				value={okur}
				onchange={(e) => okurSec(e.currentTarget.value)}
				class="border-input bg-background text-foreground focus-visible:ring-ring/50 h-6 rounded border px-1 text-[11px] outline-none focus-visible:ring-2"
			>
				{#each OKURLAR as o (o.deger)}
					<option value={o.deger}>{o.ad}</option>
				{/each}
			</select>
			<Button
				variant="ghost"
				size="xs"
				class="text-muted-foreground ml-auto text-[11px]"
				disabled={calisiyor}
				onclick={degerlendir}
			>
				<RefreshCwIcon class={calisiyor ? 'animate-spin' : ''} /> Yenile
			</Button>
		</div>

		<BolumKutusu
			baslik="1 · Noktalama ve dil bilgisi"
			not={acikOneriler.length > 0 ? `${acikOneriler.length} açık öneri` : undefined}
		>
			<p class={aciklama}>
				Noktalama kuralları model olmadan çalışır; dil bilgisi denetimi için modelin kurulu olması gerekir.
				Öneriler metinde kart olarak açılır, tek tek onaylanır.
			</p>
			<div class="mt-2 flex flex-wrap gap-1">
				<Button
					variant="outline"
					size="xs"
					class="text-[11px]"
					disabled={dilBilgisiStore.denetleniyor}
					onclick={() => dilBilgisiStore.denetle(editor, 'noktalama')}
				>
					Noktalamayı denetle
				</Button>
				<Button
					variant="outline"
					size="xs"
					class="text-[11px]"
					disabled={dilBilgisiStore.denetleniyor || !dilBilgisiStore.kurulu}
					title={dilBilgisiStore.kurulu ? undefined : 'Dil bilgisi modeli kurulu değil (Ayarlar → Modeller)'}
					onclick={() => dilBilgisiStore.denetle(editor, 'dilbilgisi')}
				>
					Dil bilgisini denetle
				</Button>
			</div>
			{#if dilBilgisiStore.denetleniyor}
				<p class="text-muted-foreground mt-1 text-[11px]" role="status">
					Denetleniyor… %{dilBilgisiStore.ilerleme}
				</p>
			{:else if acikOneriler.length > 0}
				<p class="mt-1 text-[11px]">
					{noktalamaOnerisi} noktalama, {dilBilgisiOnerisi} dil bilgisi önerisi karar bekliyor.
				</p>
			{/if}
		</BolumKutusu>

		{#if hata}
			<p class="text-muted-foreground px-3 py-3 text-xs">{hata}</p>
		{:else if !rapor}
			<p class="text-muted-foreground px-3 py-3 text-xs">Değerlendiriliyor…</p>
		{:else}
			<BolumKutusu baslik="2 · Editoryal değerlendirme" sayi={devrikSayisi + kip.length + yarim.length}>
				<p class={aciklama}>
					Yalnızca anlatı cümlelerine bakılır ({anlatiCumlesi.toLocaleString('tr-TR')} cümle); konuşmalar
					sayılmaz. Bulgular hata değil, bakılacak yerlerdir.
				</p>

				<p class={altBaslik}>
					Devrik cümleler
					<span class="text-muted-foreground font-normal">
						{devrikSayisi}{anlatiCumlesi > 0
							? ` · ${yuzde(Math.round((devrikSayisi * 1000) / anlatiCumlesi) / 10)}`
							: ''}{devrikSayisi > devrik.length ? ` · ilk ${devrik.length} tanesi listeleniyor` : ''}
					</span>
				</p>
				{#if devrik.length === 0}
					<p class={aciklama}>Yüklemi sonda olmayan anlatı cümlesi bulunamadı.</p>
				{:else}
					{@render yerler(devrik, 'devrik', 'Devrik cümleler')}
				{/if}

				<p class={altBaslik}>
					Kip ve kişi geçişleri <span class="text-muted-foreground font-normal">{kip.length}</span>
				</p>
				{#if kip.length === 0}
					<p class={aciklama}>Anlatının zamanından ayrılan cümle bulunamadı.</p>
				{:else}
					{@render yerler(kip, 'kip', 'Kip geçişleri')}
				{/if}

				<p class={altBaslik}>
					Yarım kalanlar <span class="text-muted-foreground font-normal">{yarim.length}</span>
				</p>
				{#if yarim.length === 0}
					<p class={aciklama}>Kapanmamış tırnak, ayraç, bitmemiş paragraf ya da yazara not yok.</p>
				{:else}
					{@render yerler(yarim, 'yarim', 'Yarım kalanlar')}
				{/if}
			</BolumKutusu>

			<BolumKutusu baslik="3 · Hikâye tutarlılığı" sayi={celiskiler.length}>
				<p class={aciklama}>
					Kişilerin metinde söylenen göz ve saç rengi, yaşı, boyu karşılaştırılır; zaman ifadeleri sırayla
					listelenir. Olayların mantığı (kim nerede, ne biliyor) kuralla anlaşılmaz; onu okuyarak ya da
					yapay zekâ yardımıyla denetleyin. Ad yazımları ve kişi/yer dizini “Metin” sekmesindedir.
				</p>

				<p class={altBaslik}>Kişi özellikleri</p>
				{#if varlikModeli.kurulu === false}
					<p class={aciklama}>
						Kişileri bulmak için kişi/yer modeli gerekir (Ayarlar → Modeller). Kurulunca burası dolar.
					</p>
				{:else if kisiHatasi}
					<p class={aciklama}>Kişiler aranamadı: {kisiHatasi}</p>
				{:else if !kisilerArandi}
					<p class={aciklama}>Kişiler aranıyor…</p>
				{:else if rapor.ozellikler.length === 0}
					<p class={aciklama}>Bir kişiye bağlanabilen özellik bulunamadı.</p>
				{:else}
					<ul aria-label="Kişi özellikleri">
						{#each rapor.ozellikler as o (o.kisi + o.ozellik)}
							<li class="py-1">
								<span class="text-[13px] font-medium">{o.kisi}</span>
								<span class="text-muted-foreground text-[11px]">{o.ozellik}</span>
								{#if o.celiski}
									<span class="text-destructive text-[11px] font-medium">çelişiyor</span>
								{/if}
								<span class="mt-0.5 flex flex-wrap gap-1">
									{#each o.gecisler as g (g.bolum + ':' + g.aralik.bas)}
										<button
											type="button"
											class="hover:bg-muted focus-visible:ring-ring/50 rounded border px-1.5 text-xs outline-none focus-visible:ring-2"
											title={g.metin}
											onclick={() => git(g.bolum, g.aralik)}
										>
											{g.deger}{cokBolum ? ` · ${bolumAdi(g.bolum)}` : ''}
										</button>
									{/each}
								</span>
							</li>
						{/each}
					</ul>
				{/if}

				<p class={altBaslik}>
					Zaman ifadeleri <span class="text-muted-foreground font-normal">{zamanlar.length}</span>
				</p>
				{#if zamanlar.length === 0}
					<p class={aciklama}>“Ertesi gün”, “üç yıl sonra” gibi bir ifade bulunamadı.</p>
				{:else}
					<p class={aciklama}>Metindeki sırayla; zaman çizgisini bunlarla izleyin.</p>
					<span class="mt-1 flex flex-wrap gap-1">
						{#each gorunen(zamanlar, 'zaman') as z (z.bolum + ':' + z.aralik.bas)}
							<button
								type="button"
								class="hover:bg-muted focus-visible:ring-ring/50 rounded border px-1.5 text-xs outline-none focus-visible:ring-2"
								title={cokBolum ? bolumAdi(z.bolum) : 'Metinde göster'}
								onclick={() => git(z.bolum, z.aralik)}
							>
								{z.metin}
							</button>
						{/each}
					</span>
					{@render dahaFazla('zaman', zamanlar.length)}
				{/if}
			</BolumKutusu>

			<BolumKutusu baslik="4 · Seviye uygunluğu" sayi={rapor.kelimeler.length + uzunSayisi}>
				<p class={aciklama}>
					Seçilen okura göre uzun cümleler ve yabancı kalabilecek kelimeler: eskimiş, argo, yöresel sözler,
					alan terimleri ve günlük dilde az geçenler. Sınırlar yaklaşık ölçülerdir.
				</p>

				<p class={altBaslik}>
					Yabancı kalabilecek kelimeler
					<span class="text-muted-foreground font-normal">{rapor.kelimeler.length}</span>
				</p>
				{#if rapor.kelimeler.length === 0}
					<p class={aciklama}>Bu okur için yabancı kalacak kelime bulunamadı.</p>
				{:else}
					<ul aria-label="Yabancı kalabilecek kelimeler">
						{#each gorunen(rapor.kelimeler, 'kelime') as k (k.kelime)}
							<li>
								<button
									type="button"
									class={satir}
									title="Metinde sıradaki geçişe git"
									onclick={() => sonraki(k.kelime, k.gecisler)}
								>
									<span class="text-[13px] font-medium">{k.kelime}</span>
									<span class="text-muted-foreground text-[11px]">
										{k.neden}{k.gecisler.length > 1 ? ` · ${k.gecisler.length} kez` : ''}
									</span>
									{#if k.yerine.length > 0}
										<span class="block text-[11px]">yerine: {k.yerine.join(', ')}</span>
									{/if}
									{#if k.tanim}
										<span class="text-muted-foreground line-clamp-2 text-[11px] leading-snug">{k.tanim}</span>
									{/if}
								</button>
							</li>
						{/each}
					</ul>
					{@render dahaFazla('kelime', rapor.kelimeler.length)}
				{/if}

				<p class={altBaslik}>
					Uzun cümleler
					<span class="text-muted-foreground font-normal">
						{uzunSayisi}{uzunSayisi > uzun.length ? ` · ilk ${uzun.length} tanesi listeleniyor` : ''}
					</span>
				</p>
				{#if uzun.length === 0}
					<p class={aciklama}>Bu okur için uzun cümle yok.</p>
				{:else}
					{@render yerler(uzun, 'uzun', 'Uzun cümleler')}
				{/if}
			</BolumKutusu>

			<BolumKutusu baslik="5 · Üslup birliği" sayi={rapor.sapmalar.length}>
				{#if !cokBolum}
					<p class={aciklama}>
						Bölümleri karşılaştırmak için metni başlıklarla (Başlık 1) bölümlere ayırın. Şu an tek bölüm var.
					</p>
				{:else}
					<p class={aciklama}>
						Her bölümün ölçüleri ötekilerle karşılaştırılır; belirgin ayrılanlar aşağıdadır. Bilinçli bir
						tercih olabilir (mektup bölümü, geriye dönüş).
					</p>
					{#if rapor.sapmalar.length === 0}
						<p class="mt-1 text-xs">Bölümler arasında belirgin bir üslup farkı görünmüyor.</p>
					{:else}
						<ul class="mt-1" aria-label="Üsluptan ayrılan bölümler">
							{#each rapor.sapmalar as s (s.bolum + s.olcu)}
								<li class="py-0.5 text-xs leading-snug">
									<span class="font-medium">{bolumAdi(s.bolum)}</span>: {s.olcu}
									<span class="font-medium">{s.deger}</span>
									<span class="text-muted-foreground">(ötekilerde {s.olagan})</span>
								</li>
							{/each}
						</ul>
					{/if}
				{/if}
				<div class="mt-2 overflow-x-auto">
					<table class="w-full text-[11px] tabular-nums">
						<thead class="text-muted-foreground text-left">
							<tr>
								<th class="pr-2 font-normal">Bölüm</th>
								<th class="pr-2 font-normal" title="Cümle başına kelime">cümle</th>
								<th class="pr-2 font-normal" title="Kelimelerin konuşmadaki payı">konuşma</th>
								<th class="pr-2 font-normal" title="Anlatı cümlelerinde devrik payı">devrik</th>
								<th class="pr-2 font-normal">zaman</th>
								<th class="font-normal">anlatıcı</th>
							</tr>
						</thead>
						<tbody>
							{#each rapor.bolumler as b, i (i)}
								<tr class="border-t">
									<td class="max-w-24 truncate pr-2" title={b.baslik}>{b.baslik}</td>
									<td class="pr-2">{b.olcum.ortalamaCumle.toLocaleString('tr-TR')}</td>
									<td class="pr-2">{yuzde(Math.round(b.diyalog))}</td>
									<td class="pr-2">{yuzde(b.devrikOrani)}</td>
									<td class="pr-2">{b.zaman ?? 'karışık'}</td>
									<td>{b.anlatici ? `${b.anlatici} kişi` : '—'}</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			</BolumKutusu>
		{/if}
	</div>
</ScrollArea>
