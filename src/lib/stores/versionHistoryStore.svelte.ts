import type { KitapRevision } from '$lib/api';

export interface VersionEntry {
	id: string;
	timestamp: number;
	paragraphId: string;
	original: string;
	improved: string;
	summary: string;
	mode?: string;
	author?: string;
}

const MAX_ENTRIES = 100;

class VersionHistoryStore {
	/** En yeni kayıt başta. */
	entries: VersionEntry[] = $state([]);

	addEntry(entry: Omit<VersionEntry, 'id' | 'timestamp'>) {
		const now = Date.now();
		const id = `ver-${now}-${Math.random().toString(36).slice(2, 7)}`;
		this.entries.unshift({ ...entry, id, timestamp: now });
		if (this.entries.length > MAX_ENTRIES) {
			this.entries = this.entries.slice(0, MAX_ENTRIES);
		}
	}

	clear() {
		this.entries = [];
	}

	/** .kitap `history` alanına dönüştürür (kronolojik sıra). */
	toRevisions(): KitapRevision[] {
		return [...this.entries].reverse().map((e) => ({
			id: e.id,
			timestamp: new Date(e.timestamp).toISOString(),
			author: e.author ?? 'AI',
			change_log:
				e.original || e.improved ? `${e.summary}: «${e.original}» → «${e.improved}»` : e.summary
		}));
	}

	/**
	 * .kitap `history` alanından yükler. Dosya biçimi yalnızca serbest metin (change_log)
	 * taşıdığı için özgün/iyileştirilmiş metin ayrı alanlar olarak geri gelmez.
	 */
	loadRevisions(revisions: KitapRevision[]) {
		this.entries = [...revisions]
			.reverse()
			.slice(0, MAX_ENTRIES)
			.map((r, i) => ({
				id: r.id || `ver-file-${i}`,
				timestamp: Date.parse(r.timestamp) || 0,
				paragraphId: '',
				original: '',
				improved: '',
				summary: r.change_log,
				author: r.author
			}));
	}
}

export const versionHistoryStore = new VersionHistoryStore();
