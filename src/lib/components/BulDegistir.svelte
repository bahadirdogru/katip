<script lang="ts">
	import { untrack } from 'svelte';
	// Bul ve değiştir çubuğu (Ctrl+F / Ctrl+H): düz metin, düzenli ifade ya da kelimenin tüm
	// çekimleriyle arama; büyük/küçük harf, tam kelime, yalnızca seçimde; tek tek ya da toplu
	// değiştirme. Çekimli aramada yeni kelime her eşleşmenin ekleriyle çekimlenir (evlerimiz → konutlarımız).
	import type { Editor } from '@tiptap/core';
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import ChevronUpIcon from '@lucide/svelte/icons/chevron-up';
	import XIcon from '@lucide/svelte/icons/x';
	import { dilKokBicimleri, dilUyarla } from '$lib/api';
	import { Button } from '$lib/components/ui/button';
	import {
		aramaDurumu,
		aramayiAyarla,
		EN_COK_ESLESME,
		eslesmeyeGit,
		gecerliyiDegistir,
		gecerliyiGoster,
		tumunuDegistir,
		yerineIslevi,
		type Arama,
		type AramaTuru
	} from '$lib/editor/arama';
	import { kelimeAnahtari } from '$lib/editor/kelime';
	import { aiStore } from '$lib/stores/aiStore.svelte';
	import { aramaStore } from '$lib/stores/aramaStore.svelte';
	import { dilStore } from '$lib/stores/dilStore.svelte';
	import { toastStore } from '$lib/stores/toastStore.svelte';

	interface Props {
		editor: Editor;
	}

	let { editor }: Props = $props();

	const kimlik = $props.id();
	let bulKutusu = $state<HTMLInputElement>();
	let sorgu = $state('');
	let yeni = $state('');
	let tur = $state<AramaTuru>('duz');
	let buyukKucuk = $state(false);
	let tamKelime = $state(false);
	let kapsam = $state.raw<{ from: number; to: number } | null>(null);
	/** Çekimli aramada: sözlük biçimi ve metindeki biçimleri */
	let kok = $state.raw<{ sorgu: string; kok: string | null; bicimler: string[] } | null>(null);
	/** Çekimli değiştirmede biçim → çekimlenmiş yeni kelime */
	let uyarlanan = $state.raw<{ anahtar: string; harita: Map<string, string> } | null>(null);

	let durum = $derived.by(() => {
		void aiStore.editorTick;
		return aramaDurumu(editor.state);
	});
	let sayi = $derived(durum.eslesmeler.length);
	let gecerli = $derived(durum.eslesmeler[durum.sira]);
	/** Belge; yalnızca metin değişince yenilenir (imleç hareketinde aynı nesnedir). */
	let belge = $derived.by(() => {
		void aiStore.editorTick;
		return editor.state.doc;
	});
	let secimVar = $derived.by(() => {
		void aiStore.editorTick;
		return !editor.state.selection.empty;
	});

	// Açılış: seçili kısa metin arama kutusuna gelir.
	$effect(() => {
		void aramaStore.acilis;
		if (!aramaStore.acik) return;
		const { from, to, empty } = editor.state.selection;
		const secili = empty ? '' : editor.state.doc.textBetween(from, to, '\n');
		if (secili && !secili.includes('\n') && secili.length <= 80) sorgu = secili;
		queueMicrotask(() => {
			bulKutusu?.focus();
			bulKutusu?.select();
		});
	});

	// Çekimli arama: kelimenin metindeki biçimleri Rust tarafından gelir.
	let kokNo = 0;
	$effect(() => {
		const s = sorgu.trim();
		if (!aramaStore.acik || tur !== 'kok' || !s || /\s/.test(s)) {
			kok = null;
			return;
		}
		void belge;
		const no = ++kokNo;
		const zamanlayici = setTimeout(async () => {
			let sonuc: { kok: string | null; bicimler: string[] };
			try {
				sonuc = await dilKokBicimleri(editor.getText({ blockSeparator: '\n' }), s);
			} catch {
				sonuc = { kok: null, bicimler: [] };
			}
			if (no !== kokNo) return;
			// Sonuç aynıysa yeniden atanmaz: arama baştan kurulup görünüm zıplamasın.
			const onceki = untrack(() => kok);
			if (
				onceki &&
				onceki.sorgu === s &&
				onceki.kok === sonuc.kok &&
				onceki.bicimler.join('\n') === sonuc.bicimler.join('\n')
			) {
				return;
			}
			kok = { sorgu: s, ...sonuc };
		}, 200);
		return () => clearTimeout(zamanlayici);
	});

	function arama(): Arama | null {
		if (!sorgu) return null;
		if (tur === 'kok') {
			// Sorgu değiştiyse eski kelimenin biçimleri kullanılmaz.
			const s = sorgu.trim();
			const bicimler = kok?.sorgu === s ? kok.bicimler : [];
			return { sorgu: s, tur, buyukKucuk, tamKelime, kapsam, bicimler };
		}
		return { sorgu, tur, buyukKucuk, tamKelime, kapsam };
	}

	// Sorgu ya da seçenek değişince eşleşmeler yenilenir.
	let ilk = true;
	/** Eklentiye en son gönderilen kapsam nesnesi (tepkisel değil) */
	let gonderilenKapsam: { from: number; to: number } | null = null;
	$effect(() => {
		const a = aramaStore.acik ? arama() : null;
		// Kapsam belge değiştikçe eklentide eşlenir; kullanıcı yeniden seçmediyse o değer geçerlidir.
		if (a?.kapsam && a.kapsam === gonderilenKapsam) {
			const eslenmis = aramaDurumu(editor.state).arama?.kapsam;
			if (eslenmis) a.kapsam = eslenmis;
		} else {
			gonderilenKapsam = a?.kapsam ?? null;
		}
		// İşlem göndermek editörün sayacını artırır; bu etki ona bağlanıp kendini yeniden
		// tetiklemesin diye izlenmeden yapılır.
		untrack(() => {
			const d = aramaDurumu(editor.state);
			const yakin = ilk ? undefined : d.eslesmeler[d.sira]?.from;
			ilk = false;
			aramayiAyarla(editor, a, yakin);
			if (a) gecerliyiGoster(editor);
		});
	});

	// Çekimli değiştirme: yeni kelime her biçimin ekleriyle çekimlenir.
	let uyarNo = 0;
	$effect(() => {
		const k = kok;
		const y = yeni.trim();
		if (tur !== 'kok' || !k?.kok || !y || k.bicimler.length === 0 || k.sorgu !== sorgu.trim()) {
			uyarlanan = null;
			return;
		}
		const anahtar = `${k.kok}|${y}|${k.bicimler.join(',')}`;
		const no = ++uyarNo;
		const kokAdi = k.kok;
		const zamanlayici = setTimeout(async () => {
			const harita = new Map<string, string>();
			await Promise.all(
				k.bicimler.map(async (b) => {
					try {
						const [u] = await dilUyarla(b, kokAdi, [y]);
						if (u) harita.set(kelimeAnahtari(b), u);
					} catch {
						/* çekimlenemeyen biçim yalın kalır */
					}
				})
			);
			if (no === uyarNo) uyarlanan = { anahtar, harita };
		}, 200);
		return () => clearTimeout(zamanlayici);
	});

	/** Çekimli değiştirmede beklenen çekim haritasının anahtarı; çekim gerekmiyorsa null */
	let beklenenAnahtar = $derived.by(() => {
		const y = yeni.trim();
		return tur === 'kok' && kok?.kok && y && kok.bicimler.length > 0
			? `${kok.kok}|${y}|${kok.bicimler.join(',')}`
			: null;
	});
	/** Çekimli değiştirme için biçimler ve çekimler güncel mi (değilse değiştirme yapılmaz) */
	let cekimHazir = $derived(
		tur !== 'kok' ||
			(kok?.sorgu === sorgu.trim() &&
				(beklenenAnahtar === null || uyarlanan?.anahtar === beklenenAnahtar))
	);
	let yerine = $derived.by(() => {
		const a = durum.arama;
		if (!a) return null;
		const harita = uyarlanan?.anahtar === beklenenAnahtar ? uyarlanan?.harita : undefined;
		return yerineIslevi(a, tur === 'kok' ? yeni.trim() : yeni, harita);
	});
	let onizleme = $derived(gecerli && yerine && yeni && cekimHazir ? yerine(gecerli) : null);

	function kapat() {
		kapsam = null;
		aramaStore.kapat();
		editor.commands.focus();
	}

	function degistir() {
		if (!yerine || !gecerli || !cekimHazir) return;
		gecerliyiDegistir(editor, yerine);
	}

	function hepsiniDegistir() {
		if (!yerine || sayi === 0 || !cekimHazir) return;
		const n = tumunuDegistir(editor, yerine);
		toastStore.success(`${n} yer değiştirildi (geri almak için Ctrl+Z).`);
	}

	function seciminIcinde(acik: boolean) {
		if (!acik) {
			kapsam = null;
			return;
		}
		const { from, to } = editor.state.selection;
		kapsam = { from, to };
	}

	function tusa(e: KeyboardEvent, alan: 'bul' | 'yeni') {
		if (e.key === 'Escape') {
			e.preventDefault();
			e.stopPropagation();
			kapat();
		} else if (e.key === 'Enter') {
			e.preventDefault();
			if (alan === 'yeni' && (e.ctrlKey || e.metaKey)) hepsiniDegistir();
			else if (alan === 'yeni') degistir();
			else eslesmeyeGit(editor, e.shiftKey ? -1 : 1);
		}
	}

	const TURLER: { deger: AramaTuru; ad: string; ipucu: string }[] = [
		{ deger: 'duz', ad: 'Metin', ipucu: 'Yazdığınız metni olduğu gibi arar' },
		{
			deger: 'kok',
			ad: 'Çekimleriyle',
			ipucu: 'Kelimenin bütün çekimlerini bulur: “ev” → evler, evimiz, evlerinden'
		},
		{ deger: 'regex', ad: 'Düzenli ifade', ipucu: 'Regex: \\d+, (\\p{L}+)ler; değiştirmede $1, $2' }
	];

	const kutu =
		'border-input bg-background focus-visible:ring-ring/50 h-7 min-w-0 flex-1 rounded-md border px-2 text-xs outline-none focus-visible:ring-2';
	const secenek =
		'text-muted-foreground hover:text-foreground flex cursor-pointer items-center gap-1 text-[11px] select-none';
</script>

{#if aramaStore.acik}
	<div class="bg-background shrink-0 border-b px-4 py-2" role="search" aria-label="Bul ve değiştir">
		<div class="mx-auto flex max-w-2xl flex-col gap-1.5">
		<div class="flex items-center gap-1">
			<input
				bind:this={bulKutusu}
				bind:value={sorgu}
				class={kutu}
				type="text"
				placeholder={tur === 'kok' ? 'Kelime (ör. ev, gelmek)' : 'Bul'}
				aria-label="Aranacak metin"
				spellcheck="false"
				autocomplete="off"
				onkeydown={(e) => tusa(e, 'bul')}
			/>
			<span class="text-muted-foreground w-16 shrink-0 text-center text-[11px] tabular-nums" role="status">
				{#if durum.hata}
					—
				{:else if !sorgu}
					&nbsp;
				{:else if sayi === 0}
					yok
				{:else}
					{durum.sira + 1} / {sayi >= EN_COK_ESLESME ? `${EN_COK_ESLESME}+` : sayi}
				{/if}
			</span>
			<Button
				variant="ghost"
				size="icon-xs"
				disabled={sayi === 0}
				title="Önceki (Shift+Enter)"
				aria-label="Önceki eşleşme"
				onclick={() => eslesmeyeGit(editor, -1)}
			>
				<ChevronUpIcon />
			</Button>
			<Button
				variant="ghost"
				size="icon-xs"
				disabled={sayi === 0}
				title="Sonraki (Enter)"
				aria-label="Sonraki eşleşme"
				onclick={() => eslesmeyeGit(editor, 1)}
			>
				<ChevronDownIcon />
			</Button>
			<Button variant="ghost" size="icon-xs" title="Kapat (Esc)" aria-label="Kapat" onclick={kapat}>
				<XIcon />
			</Button>
		</div>

		{#if aramaStore.degistir}
			<div class="flex items-center gap-1">
				<input
					bind:value={yeni}
					class={kutu}
					type="text"
					placeholder={tur === 'kok' ? 'Yeni kelime (ör. konut)' : 'Yerine'}
					aria-label="Yerine konacak metin"
					spellcheck="false"
					autocomplete="off"
					onkeydown={(e) => tusa(e, 'yeni')}
				/>
				<Button
					variant="outline"
					size="xs"
					class="text-[11px]"
					disabled={!gecerli || !cekimHazir}
					title="Geçerli eşleşmeyi değiştir (Enter)"
					onclick={degistir}
				>
					Değiştir
				</Button>
				<Button
					variant="outline"
					size="xs"
					class="text-[11px]"
					disabled={sayi === 0 || !cekimHazir}
					title="Hepsini tek adımda değiştir (Ctrl+Enter)"
					onclick={hepsiniDegistir}
				>
					Tümünü
				</Button>
			</div>
			{#if gecerli && onizleme !== null && onizleme !== gecerli.metin}
				<p class="truncate px-0.5 text-[11px]" aria-live="polite">
					<span class="bg-diff-delete-bg rounded px-1">{gecerli.metin}</span>
					→
					<span class="bg-diff-insert-bg rounded px-1">{onizleme}</span>
				</p>
			{/if}
		{/if}

		<div class="flex flex-wrap items-center gap-x-3 gap-y-1 px-0.5">
			<select
				value={tur}
				onchange={(e) => (tur = e.currentTarget.value as AramaTuru)}
				class="border-input bg-background text-foreground focus-visible:ring-ring/50 h-6 rounded border px-1 text-[11px] outline-none focus-visible:ring-2"
				aria-label="Arama türü"
				title={TURLER.find((t) => t.deger === tur)?.ipucu}
			>
				{#each TURLER as t (t.deger)}
					{#if t.deger !== 'kok' || dilStore.masaustu}
						<option value={t.deger}>{t.ad}</option>
					{/if}
				{/each}
			</select>
			{#if tur !== 'kok'}
				<label class={secenek} for="{kimlik}-harf" title="Büyük/küçük harf ayrımı yap">
					<input id="{kimlik}-harf" type="checkbox" bind:checked={buyukKucuk} /> Aa
				</label>
				<label class={secenek} for="{kimlik}-kelime" title="Yalnızca tam kelime olarak geçenler">
					<input id="{kimlik}-kelime" type="checkbox" bind:checked={tamKelime} /> tam kelime
				</label>
			{/if}
			<label
				class={secenek}
				for="{kimlik}-secim"
				title={kapsam || secimVar ? 'Yalnızca şu an seçili bölümde ara' : 'Önce metinde bir bölüm seçin'}
			>
				<input
					id="{kimlik}-secim"
					type="checkbox"
					checked={kapsam !== null}
					disabled={!kapsam && !secimVar}
					onchange={(e) => seciminIcinde(e.currentTarget.checked)}
				/>
				seçimde
			</label>
			{#if !aramaStore.degistir}
				<button
					type="button"
					class="text-muted-foreground hover:text-foreground ml-auto text-[11px] underline-offset-2 hover:underline"
					onclick={() => (aramaStore.degistir = true)}
				>
					değiştir…
				</button>
			{/if}
		</div>

		{#if durum.hata}
			<p class="text-destructive px-0.5 text-[11px]" role="alert">{durum.hata}</p>
		{:else if tur === 'kok' && sorgu.trim()}
			<p class="text-muted-foreground px-0.5 text-[11px] leading-snug">
				{#if /\s/.test(sorgu.trim())}
					Çekimli aramada tek kelime yazın.
				{:else if !kok || kok.sorgu !== sorgu.trim()}
					Aranıyor…
				{:else if kok.bicimler.length === 0}
					Metinde bu kelimenin hiçbir çekimi yok.
				{:else}
					{kok.kok ?? sorgu.trim()}: {kok.bicimler.slice(0, 8).join(', ')}{kok.bicimler.length > 8
						? ` … (${kok.bicimler.length} biçim)`
						: ''}
				{/if}
			</p>
		{/if}
		</div>
	</div>
{/if}
