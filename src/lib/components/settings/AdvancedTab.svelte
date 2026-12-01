<script lang="ts">
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import { Textarea } from '$lib/components/ui/textarea';
	import type { SettingsController } from './settingsController.svelte';

	interface Props {
		ctrl: SettingsController;
	}

	let { ctrl }: Props = $props();

	const fieldLabel = 'text-muted-foreground text-xs font-normal';
</script>

<div class="space-y-6">
	<section>
		<h3 class="mb-2 text-sm font-medium">
			<label for="huggingFaceToken">HuggingFace Token</label>
		</h3>
		<Input
			id="huggingFaceToken"
			type="password"
			bind:value={ctrl.huggingFaceToken}
			placeholder="Gated modeller için"
			autocomplete="off"
		/>
	</section>

	<section>
		<h3 class="mb-2 text-sm font-medium">Yollar</h3>
		<div class="space-y-2">
			<Input
				id="serverBinary"
				type="text"
				bind:value={ctrl.serverBinary}
				placeholder="llama-server yolu"
				aria-label="llama-server yolu"
			/>
			<Input
				id="modelPath"
				type="text"
				bind:value={ctrl.modelPath}
				placeholder="GGUF model yolu"
				aria-label="GGUF model yolu"
			/>
		</div>
	</section>

	<section>
		<h3 class="mb-2 text-sm font-medium">Sunucu Parametreleri</h3>
		<div class="grid grid-cols-2 gap-3">
			<div class="space-y-1.5">
				<Label for="serverHost" class={fieldLabel}>Host</Label>
				<Input id="serverHost" type="text" bind:value={ctrl.serverHost} />
			</div>
			<div class="space-y-1.5">
				<Label for="serverPort" class={fieldLabel}>Port</Label>
				<Input id="serverPort" type="number" bind:value={ctrl.serverPort} />
			</div>
			<div class="space-y-1.5">
				<Label for="ctxSize" class={fieldLabel}>Context</Label>
				<Input id="ctxSize" type="number" bind:value={ctrl.ctxSize} />
			</div>
			<div class="space-y-1.5">
				<Label for="threads" class={fieldLabel}>Thread</Label>
				<Input id="threads" type="number" bind:value={ctrl.threads} />
			</div>
		</div>
	</section>

	<section>
		<h3 class="mb-2 text-sm font-medium">
			<label for="systemPrompt">Sistem Prompt'u</label>
		</h3>
		<Textarea
			id="systemPrompt"
			bind:value={ctrl.systemPrompt}
			rows={5}
			class="max-h-64 resize-y"
			placeholder="AI düzeltme davranışı..."
		/>
	</section>
</div>
