<script lang="ts">
	import MinusIcon from '@lucide/svelte/icons/minus';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import { Button } from '$lib/components/ui/button';
	import { Label } from '$lib/components/ui/label';
	import * as Select from '$lib/components/ui/select';
	import { Slider } from '$lib/components/ui/slider';
	import { settingsStore } from '$lib/stores/settingsStore.svelte';

	const MIN_FONT_SIZE = 10;
	const MAX_FONT_SIZE = 48;
	const DEFAULT_FONT_SIZE = 16;
	const DEFAULT_FONT_FAMILY = 'ui-sans-serif, system-ui, sans-serif';

	const fontFamilies = [
		{ value: DEFAULT_FONT_FAMILY, label: 'Sistem (Sans)' },
		{ value: "'Inter Variable', Inter, sans-serif", label: 'Inter' },
		{ value: "Georgia, 'Times New Roman', serif", label: 'Serif (Georgia)' },
		{ value: "'Times New Roman', Times, serif", label: 'Times New Roman' },
		{ value: 'ui-monospace, Consolas, monospace', label: 'Eş aralıklı (Mono)' }
	];

	let fontFamilyLabel = $derived(
		fontFamilies.find((f) => f.value === settingsStore.fontFamily)?.label ?? 'Özel'
	);

	function reset() {
		settingsStore.setFontSize(DEFAULT_FONT_SIZE);
		settingsStore.setFontFamily(DEFAULT_FONT_FAMILY);
	}
</script>

<div class="space-y-6">
	<section>
		<h3 class="mb-1 text-sm font-medium">Editör Yazı Tipi</h3>
		<p class="text-muted-foreground mb-3 text-xs">
			Bu ayarlar anında uygulanır ve bu cihazda saklanır.
		</p>

		<div class="space-y-4">
			<div class="space-y-1.5">
				<Label for="fontFamily" class="text-muted-foreground text-xs font-normal">Yazı tipi</Label>
				<Select.Root
					type="single"
					value={settingsStore.fontFamily}
					onValueChange={(v) => settingsStore.setFontFamily(v)}
				>
					<Select.Trigger id="fontFamily" class="w-full">{fontFamilyLabel}</Select.Trigger>
					<Select.Content>
						{#each fontFamilies as f (f.value)}
							<Select.Item value={f.value} label={f.label}>
								<span style="font-family: {f.value}">{f.label}</span>
							</Select.Item>
						{/each}
					</Select.Content>
				</Select.Root>
			</div>

			<div class="space-y-1.5">
				<div class="flex items-center justify-between">
					<Label for="fontSize" class="text-muted-foreground text-xs font-normal">
						Yazı boyutu
					</Label>
					<span class="font-mono text-xs tabular-nums">{settingsStore.fontSize}px</span>
				</div>
				<div class="flex items-center gap-2">
					<Button
						size="icon-sm"
						variant="outline"
						title="Metni Küçült"
						aria-label="Metni Küçült"
						onclick={() => settingsStore.setFontSize(settingsStore.fontSize - 1)}
						disabled={settingsStore.fontSize <= MIN_FONT_SIZE}
					>
						<MinusIcon />
					</Button>
					<Slider
						id="fontSize"
						type="single"
						min={MIN_FONT_SIZE}
						max={MAX_FONT_SIZE}
						step={1}
						value={settingsStore.fontSize}
						onValueChange={(v) => settingsStore.setFontSize(v)}
						class="flex-1"
					/>
					<Button
						size="icon-sm"
						variant="outline"
						title="Metni Büyüt"
						aria-label="Metni Büyüt"
						onclick={() => settingsStore.setFontSize(settingsStore.fontSize + 1)}
						disabled={settingsStore.fontSize >= MAX_FONT_SIZE}
					>
						<PlusIcon />
					</Button>
				</div>
			</div>

			<div class="rounded-lg border p-4">
				<p
					class="leading-[1.8]"
					style="font-size: {settingsStore.fontSize}px; font-family: {settingsStore.fontFamily};"
				>
					Pijamalı hasta yağız şoföre çabucak güvendi.
				</p>
			</div>

			<Button size="sm" variant="ghost" onclick={reset}>Varsayılana dön</Button>
		</div>
	</section>
</div>
