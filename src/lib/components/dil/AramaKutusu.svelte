<script lang="ts">
	// Arama kutusu; isteğe bağlı gecikmeli otomatik tamamlama (combobox) ile.
	import LoaderCircleIcon from '@lucide/svelte/icons/loader-circle';
	import SearchIcon from '@lucide/svelte/icons/search';
	import XIcon from '@lucide/svelte/icons/x';

	interface Props {
		value: string;
		placeholder: string;
		etiket: string;
		/** Enter'a basıldığında ya da öneri seçildiğinde */
		onAra: (metin: string) => void;
		/** Her yazışta (gecikmesiz); canlı arama yapan sekmeler kullanır */
		onDegis?: (metin: string) => void;
		/** Öneri kaynağı; verilmezse otomatik tamamlama olmaz */
		onerileriGetir?: (onek: string) => Promise<string[]>;
		yukleniyor?: boolean;
		/** Değiştikçe kutuya odaklanır */
		odak?: number;
	}

	let {
		value = $bindable(),
		placeholder,
		etiket,
		onAra,
		onDegis,
		onerileriGetir,
		yukleniyor = false,
		odak = 0
	}: Props = $props();

	const kimlik = $props.id();
	const GECIKME_MS = 140;

	let girdi: HTMLInputElement | undefined = $state();
	let oneriler = $state.raw<string[]>([]);
	let acik = $state(false);
	let etkin = $state(-1);
	let zamanlayici: ReturnType<typeof setTimeout> | undefined;
	let istekNo = 0;

	$effect(() => {
		if (odak > 0) {
			girdi?.focus();
			girdi?.select();
		}
	});

	$effect(() => () => clearTimeout(zamanlayici));

	function kapat() {
		istekNo++;
		clearTimeout(zamanlayici);
		acik = false;
		etkin = -1;
	}

	function yazildi() {
		onDegis?.(value);
		if (!onerileriGetir) return;
		clearTimeout(zamanlayici);
		const onek = value.trim();
		if (onek.length < 2) {
			kapat();
			oneriler = [];
			return;
		}
		const no = ++istekNo;
		const getir = onerileriGetir;
		zamanlayici = setTimeout(async () => {
			try {
				const liste = await getir(onek);
				if (no !== istekNo) return;
				oneriler = liste;
				acik = liste.length > 0;
				etkin = -1;
			} catch {
				if (no === istekNo) kapat();
			}
		}, GECIKME_MS);
	}

	function gonder(metin: string) {
		const temiz = metin.trim();
		kapat();
		if (!temiz) return;
		value = temiz;
		onAra(temiz);
	}

	function tusBasildi(e: KeyboardEvent) {
		if (e.key === 'Enter') {
			e.preventDefault();
			gonder(acik && etkin >= 0 ? oneriler[etkin] : value);
			return;
		}
		if (!acik) {
			if (e.key === 'ArrowDown' && oneriler.length > 0) {
				e.preventDefault();
				acik = true;
				etkin = 0;
			}
			return;
		}
		if (e.key === 'ArrowDown') {
			e.preventDefault();
			etkin = (etkin + 1) % oneriler.length;
		} else if (e.key === 'ArrowUp') {
			e.preventDefault();
			etkin = etkin <= 0 ? oneriler.length - 1 : etkin - 1;
		} else if (e.key === 'Escape') {
			e.preventDefault();
			e.stopPropagation();
			kapat();
		}
	}

	function temizle() {
		value = '';
		kapat();
		oneriler = [];
		onDegis?.('');
		girdi?.focus();
	}
</script>

<div class="relative min-w-0 flex-1">
	<SearchIcon
		class="text-muted-foreground pointer-events-none absolute top-1/2 left-2 size-3.5 -translate-y-1/2"
	/>
	<input
		bind:this={girdi}
		bind:value
		type="text"
		role={onerileriGetir ? 'combobox' : undefined}
		aria-label={etiket}
		aria-autocomplete={onerileriGetir ? 'list' : undefined}
		aria-expanded={onerileriGetir ? acik : undefined}
		aria-controls={onerileriGetir ? `${kimlik}-liste` : undefined}
		aria-activedescendant={acik && etkin >= 0 ? `${kimlik}-o${etkin}` : undefined}
		autocomplete="off"
		autocapitalize="off"
		spellcheck="false"
		{placeholder}
		class="border-input dark:bg-input/30 placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-ring/50 h-8 w-full min-w-0 rounded-md border bg-transparent pr-7 pl-7 text-sm outline-none focus-visible:ring-3"
		oninput={yazildi}
		onkeydown={tusBasildi}
		onblur={kapat}
	/>
	<div class="absolute top-1/2 right-1.5 flex -translate-y-1/2 items-center">
		{#if yukleniyor}
			<LoaderCircleIcon class="text-muted-foreground size-3.5 animate-spin" aria-label="Aranıyor" />
		{:else if value}
			<button
				type="button"
				class="text-muted-foreground hover:text-foreground focus-visible:ring-ring/50 rounded p-0.5 outline-none focus-visible:ring-2"
				aria-label="Aramayı temizle"
				onclick={temizle}
			>
				<XIcon class="size-3.5" />
			</button>
		{/if}
	</div>

	{#if acik}
		<!-- mousedown engellenir ki kutu odağını yitirip listeyi kapatmasın -->
		<ul
			id="{kimlik}-liste"
			role="listbox"
			aria-label="Öneriler"
			class="bg-popover text-popover-foreground absolute inset-x-0 top-full z-40 mt-1 max-h-64 overflow-y-auto rounded-md border py-1 shadow-md"
			onmousedown={(e) => e.preventDefault()}
		>
			{#each oneriler as oneri, i (oneri)}
				<!-- svelte-ignore a11y_click_events_have_key_events -->
				<li
					id="{kimlik}-o{i}"
					role="option"
					aria-selected={i === etkin}
					class="cursor-pointer truncate px-2.5 py-1 text-sm {i === etkin ? 'bg-accent text-accent-foreground' : 'hover:bg-accent/60'}"
					onclick={() => gonder(oneri)}
				>
					{oneri}
				</li>
			{/each}
		</ul>
	{/if}
</div>
