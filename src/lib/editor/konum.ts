// Belgeyi düz metne çevirir ve metindeki konumları belge konumlarına geri eşler.
// Rust tarafının döndürdüğü aralıklar (istatistik, tekrar, zor cümle) böyle seçilir.
import type { Node as PMNode } from '@tiptap/pm/model';
import type { Gecis } from './kelime';

interface Parca {
	/** Parçanın düz metindeki başlangıcı */
	ofset: number;
	/** Belgedeki başlangıcı */
	pos: number;
	uzunluk: number;
}

export interface KonumluMetin {
	metin: string;
	parcalar: Parca[];
}

export interface Bolum extends KonumluMetin {
	baslik: string;
	from: number;
}

/** Satır içi düğümler (görsel, satır sonu) bir karakter yer tutar; konumlar kaymaz. */
function yaprakMetni(dugum: PMNode): string {
	return dugum.type.name === 'hardBreak' ? '\n' : '￼';
}

/** Belgenin [from, to) bölümünün metni; bloklar satır sonuyla ayrılır. */
export function konumluMetin(doc: PMNode, from = 0, to = doc.content.size): KonumluMetin {
	const parcalar: Parca[] = [];
	let metin = '';
	doc.nodesBetween(from, to, (dugum, pos) => {
		if (!dugum.isTextblock) return true;
		const bas = Math.max(from, pos + 1);
		const son = Math.min(to, pos + 1 + dugum.content.size);
		if (son > bas) {
			if (parcalar.length > 0) metin += '\n';
			const parca = dugum.textBetween(bas - pos - 1, son - pos - 1, undefined, yaprakMetni);
			parcalar.push({ ofset: metin.length, pos: bas, uzunluk: parca.length });
			metin += parca;
		}
		return false;
	});
	return { metin, parcalar };
}

/** Düz metindeki [bas, son) aralığının belgedeki yeri. */
export function belgeAraligi({ parcalar }: KonumluMetin, bas: number, son: number): Gecis | null {
	const bul = (ofset: number) => {
		const p = parcalar.find((p) => ofset >= p.ofset && ofset <= p.ofset + p.uzunluk);
		return p ? p.pos + ofset - p.ofset : null;
	};
	const from = bul(bas);
	const to = bul(son);
	return from === null || to === null ? null : { from, to };
}

/** Belgeyi üst düzey başlıklardan bölümlere ayırır; başlıksız giriş ayrı bölümdür. */
export function bolumler(doc: PMNode): Bolum[] {
	const sinirlar: { baslik: string; bas: number; icerik: number }[] = [];
	doc.forEach((dugum, pos) => {
		if (dugum.type.name === 'heading') {
			sinirlar.push({ baslik: dugum.textContent.trim(), bas: pos, icerik: pos + dugum.nodeSize });
		} else if (sinirlar.length === 0) {
			sinirlar.push({ baslik: 'Giriş', bas: pos, icerik: pos });
		}
	});
	return sinirlar
		.map((s, i) => ({
			baslik: s.baslik || 'Adsız bölüm',
			from: s.bas,
			...konumluMetin(doc, s.icerik, sinirlar[i + 1]?.bas ?? doc.content.size)
		}))
		.filter((b) => b.metin.trim() !== '');
}
