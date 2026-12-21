// Dipnot listesinde hangi dipnotun metin kutusuna odaklanılacağı (ekleme ya da
// metindeki numaraya tıklama sonrası). Dipnotların kendisi belgededir.
class DipnotStore {
	/** Odaklanılacak dipnotun sırası (0'dan); yoksa null */
	odak = $state<number | null>(null);
	/** Aynı dipnota yeniden odaklanabilmek için her istekte artar */
	istek = $state(0);

	odakla(sira: number) {
		if (sira < 0) return;
		this.odak = sira;
		this.istek++;
	}
}

export const dipnotStore = new DipnotStore();
