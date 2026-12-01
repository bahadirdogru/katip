// localStorage erişimi için güvenli sarmalayıcılar (SSR / kısıtlı ortamlar için).
export function readStored(key: string): string | null {
	try {
		return typeof localStorage === 'undefined' ? null : localStorage.getItem(key);
	} catch {
		return null;
	}
}

export function writeStored(key: string, value: string): void {
	try {
		if (typeof localStorage !== 'undefined') localStorage.setItem(key, value);
	} catch {
		/* depolama kullanılamıyor */
	}
}
