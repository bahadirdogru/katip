import { readStored, writeStored } from './storage';

export const DEFAULT_FONT_FAMILY = 'ui-sans-serif, system-ui, sans-serif';
export const MIN_FONT_SIZE = 10;
export const MAX_FONT_SIZE = 48;

function clampSize(size: number): number {
	if (!Number.isFinite(size)) return 16;
	return Math.min(MAX_FONT_SIZE, Math.max(MIN_FONT_SIZE, Math.round(size)));
}

export class SettingsStore {
	fontSize = $state(clampSize(parseInt(readStored('katip-fontSize') ?? '16', 10)));
	fontFamily = $state(readStored('katip-fontFamily') || DEFAULT_FONT_FAMILY);

	setFontSize(size: number) {
		this.fontSize = clampSize(size);
		writeStored('katip-fontSize', this.fontSize.toString());
	}

	setFontFamily(font: string) {
		this.fontFamily = font || DEFAULT_FONT_FAMILY;
		writeStored('katip-fontFamily', this.fontFamily);
	}
}

export const settingsStore = new SettingsStore();
