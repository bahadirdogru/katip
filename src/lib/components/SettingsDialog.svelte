<script lang="ts">
	import { untrack } from 'svelte';
	import XIcon from '@lucide/svelte/icons/x';
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog';
	import * as Tabs from '$lib/components/ui/tabs';
	import { cn } from '$lib/utils';
	import AdvancedTab from './settings/AdvancedTab.svelte';
	import AppearanceTab from './settings/AppearanceTab.svelte';
	import HardwareTab from './settings/HardwareTab.svelte';
	import ModelsTab from './settings/ModelsTab.svelte';
	import ServerTab from './settings/ServerTab.svelte';
	import { isSettingsTab, SettingsController } from './settings/settingsController.svelte';

	interface Props {
		open: boolean;
		onClose: () => void;
	}

	let { open, onClose }: Props = $props();

	const ctrl = new SettingsController();

	// Açıkken: ayarları yükle, sunucu durumunu izle, indirme olaylarını dinle.
	// Kapanınca / yok edilince tüm zamanlayıcı ve dinleyiciler temizlenir.
	$effect(() => {
		if (!open) return;
		untrack(() => ctrl.open());
		return () => ctrl.close();
	});
</script>

<Dialog.Root
	bind:open={
		() => open,
		(v) => {
			if (!v) onClose();
		}
	}
>
	<Dialog.Content
		class="flex h-[85vh] max-h-[680px] flex-col gap-0 overflow-hidden p-0 sm:max-w-[680px]"
		showCloseButton={false}
	>
		<Dialog.Header class="border-b px-5 py-4">
			<Dialog.Title class="text-base font-semibold">Ayarlar</Dialog.Title>
			<Dialog.Description class="sr-only">
				Model, AI sunucusu, donanım, görünüm ve gelişmiş ayarlar
			</Dialog.Description>
		</Dialog.Header>
		<Button variant="ghost" size="icon-sm" class="absolute top-3 right-3" onclick={onClose}>
			<XIcon />
			<span class="sr-only">Kapat</span>
		</Button>

		<Tabs.Root
			value={ctrl.activeTab}
			onValueChange={(v) => {
				if (isSettingsTab(v)) ctrl.activeTab = v;
			}}
			class="min-h-0 flex-1 gap-0"
		>
			<div class="border-b px-5 pt-2 pb-1.5">
				<Tabs.List variant="line" class="justify-start">
					<Tabs.Trigger value="models" class="flex-none px-2.5">Model Merkezi</Tabs.Trigger>
					<Tabs.Trigger value="server" class="flex-none px-2.5">Motor & Sunucu</Tabs.Trigger>
					<Tabs.Trigger value="hardware" class="flex-none px-2.5">Donanım</Tabs.Trigger>
					<Tabs.Trigger value="appearance" class="flex-none px-2.5">Görünüm</Tabs.Trigger>
					<Tabs.Trigger value="advanced" class="flex-none px-2.5">Gelişmiş</Tabs.Trigger>
				</Tabs.List>
			</div>

			<div class="min-h-0 flex-1 overflow-y-auto px-5 py-4">
				<Tabs.Content value="models"><ModelsTab {ctrl} /></Tabs.Content>
				<Tabs.Content value="server"><ServerTab {ctrl} /></Tabs.Content>
				<Tabs.Content value="hardware"><HardwareTab {ctrl} /></Tabs.Content>
				<Tabs.Content value="appearance"><AppearanceTab /></Tabs.Content>
				<Tabs.Content value="advanced"><AdvancedTab {ctrl} /></Tabs.Content>
			</div>
		</Tabs.Root>

		<Dialog.Footer class="items-center border-t px-5 py-3 sm:justify-between">
			<p
				class={cn(
					'min-w-0 flex-1 text-xs break-words',
					ctrl.statusIsError ? 'text-destructive' : 'text-green-600 dark:text-green-400'
				)}
				role="status"
				aria-live="polite"
			>
				{ctrl.statusMessage}
			</p>
			<div class="flex shrink-0 gap-2">
				<Button variant="ghost" onclick={onClose}>Kapat</Button>
				<Button onclick={() => ctrl.handleSave()} disabled={ctrl.saving}>
					{ctrl.saving ? 'Kaydediliyor...' : 'Kaydet'}
				</Button>
			</div>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
