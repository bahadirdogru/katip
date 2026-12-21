<script lang="ts">
	import { onMount } from 'svelte';
	import { Editor } from '@tiptap/core';
	import { Button } from '$lib/components/ui/button';
	import { requestImprovement, requestImprovementAt } from '$lib/editor/aiReviewService';
	import { createExtensions } from '$lib/editor/extensions';
	import { imlecHedefi, kelimeKonumda } from '$lib/editor/kelime';
	import { ilkAcilisMi, ORNEK_ADI, ornekHtml } from '$lib/editor/ornek';
	import { initSpellChecker, TURKISH_WORD_SOURCE } from '$lib/editor/spellChecker';
	import { refreshSpellcheck } from '$lib/editor/spellcheckPlugin';
	import { aiStore, type LLMState } from '$lib/stores/aiStore.svelte';
	import { fileStore } from '$lib/stores/fileStore.svelte';
	import SpellSuggestion from './SpellSuggestion.svelte';

	interface Props {
		onReady?: (editor: Editor) => void;
		llmState?: LLMState;
		/** Sağ tık menüsündeki "Sözlükte ara": Dil panelini bu kelimeyle açar. */
		onLookup?: (word: string) => void;
	}

	let { onReady, llmState = 'off', onLookup }: Props = $props();

	let wrapper: HTMLDivElement | undefined = $state();
	let element: HTMLDivElement | undefined = $state();
	let editor = $state.raw<Editor>();

	/** Fare altındaki paragraf: "İyileştir" düğmesinin konumu ve hedefi. */
	let hover = $state.raw<{ top: number; paragraphPos: number } | null>(null);
	let spellPopup = $state.raw<{
		word: string;
		x: number;
		y: number;
		from: number;
		to: number;
		/** Yazım denetiminde hatalı mı? Değilse menüde yalnızca "Sözlükte ara" bulunur. */
		misspelled: boolean;
		/** Sözlükte aranacak metin: kelimenin tamamı ("Ankara'nın") ya da 2–4 sözcüklü seçim */
		lookupWord: string;
		/** Tıklanan konum; "Sözlükte ara" imleci buraya taşır (seçimin içindeyse null) */
		caret: number | null;
		/** Kelimenin paragrafındaki önceki ve sonraki metin (önerileri cümleye göre sıralamak için) */
		baglam?: { once: string; sonra: string };
	} | null>(null);

	let aiReady = $derived(llmState === 'ready');

	const HOVER_BLOCKS = '.ProseMirror p, .ProseMirror h1, .ProseMirror h2, .ProseMirror h3';

	function handleMouseMove(event: MouseEvent) {
		if (!editor || !wrapper || !aiReady || aiStore.processing) {
			hover = null;
			return;
		}

		const target = event.target as HTMLElement;
		if (target.closest('[data-hover-improve]')) return;

		const block = target.closest(HOVER_BLOCKS);
		if (!block || (block.textContent?.trim().length ?? 0) < 5) {
			hover = null;
			return;
		}

		try {
			const view = editor.view;
			const resolved = view.state.doc.resolve(view.posAtDOM(block, 0));
			const paragraphPos = resolved.before(resolved.depth);
			if (hover?.paragraphPos === paragraphPos) return;
			const top = block.getBoundingClientRect().top - wrapper.getBoundingClientRect().top;
			hover = { top, paragraphPos };
		} catch {
			hover = null;
		}
	}

	function handleImprove() {
		if (!hover || !editor || !aiReady) return;
		const { paragraphPos } = hover;
		hover = null;
		requestImprovementAt(editor, paragraphPos, { llmState });
	}

	/** Tıklama gerçekten kelimenin üzerinde mi (satır sonundaki boşlukta değil)? */
	function clickedOnWord(view: Editor['view'], from: number, to: number, x: number): boolean {
		try {
			const start = view.coordsAtPos(from);
			const end = view.coordsAtPos(to);
			// Kelime iki satıra bölünmüşse yatay sınama anlamsızdır.
			if (Math.abs(start.top - end.top) > 2) return true;
			return x >= start.left - 3 && x <= end.right + 3;
		} catch {
			return false;
		}
	}

	function handleContextMenu(event: MouseEvent) {
		if (!editor || !wrapper) return;
		spellPopup = null;

		const target = event.target as HTMLElement;
		const view = editor.view;
		const found = view.posAtCoords({ left: event.clientX, top: event.clientY });
		if (!found) return;

		const resolved = view.state.doc.resolve(found.pos);
		if (!resolved.parent.isTextblock) return;

		const rect = wrapper.getBoundingClientRect();
		const position = { x: event.clientX - rect.left, y: event.clientY - rect.top };
		const { selection } = view.state;
		const inSelection = !selection.empty && selection.from <= found.pos && found.pos <= selection.to;

		// Sözlükte aranacak hedef: tıklanan seçim (kısaysa) ya da tıklanan kelimenin tamamı.
		const clicked = kelimeKonumda(view.state.doc, found.pos);
		const lookup = inSelection ? (imlecHedefi(view.state) ?? clicked) : clicked;

		if (target.closest('.spell-error')) {
			const blockStart = resolved.start();
			const offsetInBlock = found.pos - blockStart;
			// Yazım eklentisiyle aynı metin: satır içi düğümler bir karakter yer tutar.
			const blockText = resolved.parent.textBetween(
				0,
				resolved.parent.content.size,
				undefined,
				'\uFFFC'
			);
			for (const match of blockText.matchAll(
				new RegExp(TURKISH_WORD_SOURCE, 'g')
			)) {
				const start = match.index;
				const end = start + match[0].length;
				if (start <= offsetInBlock && offsetInBlock <= end) {
					event.preventDefault();
					spellPopup = {
						word: match[0],
						...position,
						from: blockStart + start,
						to: blockStart + end,
						misspelled: true,
						lookupWord: lookup?.metin ?? match[0],
						caret: inSelection ? null : found.pos,
						baglam: {
							once: blockText.slice(0, start).replaceAll('\uFFFC', ''),
							sonra: blockText.slice(end).replaceAll('\uFFFC', '')
						}
					};
					return;
				}
			}
		}

		// Hatalı olmayan kelime: yalnızca "Sözlükte ara". Seçimin üzerinde ve kelime dışında
		// yerel menü (kes/kopyala/yapıştır) açılır; seçim için kısayol (F7) kullanılır.
		if (!clicked || !lookup || !onLookup || inSelection) return;
		if (!clickedOnWord(view, clicked.from, clicked.to, event.clientX)) return;
		event.preventDefault();
		spellPopup = {
			word: clicked.metin,
			...position,
			from: clicked.from,
			to: clicked.to,
			misspelled: false,
			lookupWord: lookup.metin,
			caret: found.pos
		};
	}

	function handleLookup(word: string) {
		if (!editor || !spellPopup) return;
		const { caret } = spellPopup;
		spellPopup = null;
		// "Değiştir" imleç altındaki kelimeyi hedefler; imleci tıklanan kelimeye taşı.
		if (caret !== null) editor.commands.setTextSelection(caret);
		onLookup?.(word);
	}

	function handleSpellReplace(newWord: string) {
		if (!editor || !spellPopup) return;
		const { from, to } = spellPopup;
		spellPopup = null;
		editor
			.chain()
			.focus()
			.command(({ tr, state }) => {
				tr.replaceWith(from, to, state.schema.text(newWord));
				return true;
			})
			.run();
	}

	function handleSpellClose() {
		spellPopup = null;
		if (editor) refreshSpellcheck(editor);
	}

	function handleSpellAI() {
		if (!editor || !spellPopup) return;
		const { from, to } = spellPopup;
		spellPopup = null;
		editor.chain().focus().setTextSelection({ from, to }).run();
		requestImprovement(editor, { scope: 'selection', llmState });
	}

	function handleWindowClick(event: MouseEvent) {
		if (spellPopup && !(event.target as HTMLElement).closest('.spell-popup')) {
			spellPopup = null;
		}
	}

	function handleWindowKeydown(event: KeyboardEvent) {
		if (spellPopup && event.key === 'Escape') {
			event.preventDefault();
			spellPopup = null;
		}
	}

	onMount(() => {
		if (!element) return;

		// İlk açılışta örnek metin (Pembe İncili Kaftan) gelir.
		const ilkAcilis = ilkAcilisMi();
		if (ilkAcilis) fileStore.yeniTaslak(ORNEK_ADI);

		const instance = new Editor({
			element,
			extensions: createExtensions(),
			content: ilkAcilis ? ornekHtml() : '',
			editorProps: {
				attributes: {
					class: 'focus:outline-none',
					spellcheck: 'false'
				}
			},
			onTransaction: () => {
				aiStore.editorTick++;
			},
			onUpdate: () => {
				fileStore.markDirty();
			}
		});
		editor = instance;

		initSpellChecker()
			.then(() => refreshSpellcheck(instance))
			.catch(() => {});

		onReady?.(instance);

		return () => instance.destroy();
	});
</script>

<svelte:window onclick={handleWindowClick} onkeydown={handleWindowKeydown} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
	class="relative h-full"
	bind:this={wrapper}
	onmousemove={handleMouseMove}
	onmouseleave={() => (hover = null)}
>
	<div class="editor-container h-full" bind:this={element} oncontextmenu={handleContextMenu}></div>

	{#if hover && aiReady && !aiStore.processing}
		<div
			data-hover-improve
			class="absolute left-0.5 z-20 -translate-x-full pr-1"
			style="top: {hover.top + 2}px;"
		>
			<Button
				variant="ghost"
				size="xs"
				class="text-muted-foreground hover:text-foreground text-[11px]"
				title="AI ile iyileştir"
				onclick={handleImprove}
			>
				İyileştir
			</Button>
		</div>
	{/if}

	{#if spellPopup}
		<SpellSuggestion
			word={spellPopup.word}
			x={spellPopup.x}
			y={spellPopup.y}
			misspelled={spellPopup.misspelled}
			lookupWord={spellPopup.lookupWord}
			baglam={spellPopup.baglam}
			onReplace={handleSpellReplace}
			onClose={handleSpellClose}
			onAIImprove={aiReady ? handleSpellAI : undefined}
			onLookup={onLookup ? handleLookup : undefined}
		/>
	{/if}
</div>
