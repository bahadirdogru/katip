// svelte-sonner üzerine ince sarmalayıcı (eski toastStore API'si korunur).
import { toast } from 'svelte-sonner';

export type ToastType = 'info' | 'success' | 'warning' | 'error';

export const toastStore = {
	show(message: string, type: ToastType = 'info', duration = 4000) {
		return toast[type](message, { duration });
	},
	success(message: string) {
		return toast.success(message, { duration: 4000 });
	},
	warning(message: string) {
		return toast.warning(message, { duration: 5000 });
	},
	error(message: string) {
		return toast.error(message, { duration: 6000 });
	},
	info(message: string) {
		return toast.info(message, { duration: 4000 });
	},
	dismiss(id?: string | number) {
		toast.dismiss(id);
	}
};

/** Tauri komut hataları string olarak reddedilir; Error nesnelerini de düz metne çevirir. */
export function errorText(err: unknown): string {
	if (err instanceof Error) return err.message;
	return String(err);
}
