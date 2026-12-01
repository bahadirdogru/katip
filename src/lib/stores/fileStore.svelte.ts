// Açık .kitap dosyasının durumu (yol, kaydedilmemiş değişiklik, kalıcı metadata).
export function fileNameOf(path: string): string {
	return path.split(/[\\/]/).pop() ?? path;
}

export function titleOf(path: string): string {
	return fileNameOf(path).replace(/\.kitap$/i, '');
}

class FileStore {
	path = $state<string | null>(null);
	dirty = $state(false);
	/** İlk kayıttaki oluşturulma zamanı (RFC 3339); yeniden kayıtta korunur. */
	createdAt = $state<string | null>(null);
	author = $state('');

	get fileName(): string {
		return this.path ? fileNameOf(this.path) : 'Adsız belge';
	}

	/** Her değişiklikte artar; kaydetme sürerken yapılan düzenlemeleri ayırt etmek için. */
	changeCount = 0;

	markDirty() {
		this.changeCount++;
		this.dirty = true;
	}

	setFile(path: string, meta: { createdAt: string; author?: string }) {
		this.path = path;
		this.createdAt = meta.createdAt;
		this.author = meta.author ?? '';
		this.dirty = false;
	}
}

export const fileStore = new FileStore();
