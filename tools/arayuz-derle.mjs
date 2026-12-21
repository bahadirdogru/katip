#!/usr/bin/env node
// Arayüz testleri için uygulamayı derler (kurulum paketi olmadan) ve ayrı bir adla kopyalar.
//
// Neden kopya: `cargo test`, `target/release/katip.exe` dosyasını arayüzü gömülü olmayan
// bir derlemeyle değiştirir. Testler bu yüzden yanındaki `katip-e2e.exe` kopyasını açar;
// kopya aynı dizinde durur ki uygulama sözlüğünü (resources/) bulabilsin.
import { spawnSync } from 'node:child_process';
import { copyFileSync, existsSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const DEPO = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const uzanti = process.platform === 'win32' ? '.exe' : '';
const dizin = join(DEPO, 'src-tauri', 'target', 'release');

const s = spawnSync('npx', ['tauri', 'build', '--no-bundle'], {
	cwd: DEPO,
	stdio: 'inherit',
	shell: process.platform === 'win32'
});
if (s.status !== 0) process.exit(s.status ?? 1);

const kaynak = join(dizin, `katip${uzanti}`);
if (!existsSync(kaynak)) {
	console.error(`${kaynak} yok: derleme çıktısı bulunamadı.`);
	process.exit(1);
}
const hedef = join(dizin, `katip-e2e${uzanti}`);
copyFileSync(kaynak, hedef);
console.log(`Arayüz testleri için kopyalandı: ${hedef}`);
