// Bul ve değiştir çubuğunun açık/kapalı durumu. Arama ve eşleşmeler editör eklentisindedir
// (src/lib/editor/arama.ts).
class AramaStore {
	acik = $state(false);
	/** Değiştirme satırı da görünsün mü */
	degistir = $state(false);
	/** Her açılışta artar; çubuk arama kutusuna yeniden odaklanır */
	acilis = $state(0);

	ac(degistir = false) {
		this.acik = true;
		this.degistir = degistir || this.degistir;
		this.acilis++;
	}

	kapat() {
		this.acik = false;
	}
}

export const aramaStore = new AramaStore();
