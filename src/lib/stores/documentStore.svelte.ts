import { fileStore } from './fileStore.svelte';
import { readStored, writeStored } from './storage';

export class DocumentStore {
	plotSummary = $state(readStored('katip-plotSummary') ?? '');

	setPlotSummary(text: string) {
		if (text === this.plotSummary) return;
		this.plotSummary = text;
		writeStored('katip-plotSummary', text);
		fileStore.markDirty();
	}
}

export const documentStore = new DocumentStore();
