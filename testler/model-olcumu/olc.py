# -*- coding: utf-8 -*-
"""Katalog adayı GGUF modellerini Katip'in gerçek düzeltme isteğiyle ölçer.

Kullanım:
    python testler/model-olcumu/olc.py

Gerekenler: Python 3, curl ve bir llama-server. llama-server yolu KATIP_LLAMA_SERVER
ortam değişkeniyle verilir; verilmezse Katip'in indirdiği sunucu aranır. Modeller sırayla
indirilir, ölçülür ve silinir (aynı anda en çok 7 GB disk gerekir). İndirme klasörü
KATIP_OLCUM_DIZINI ile değiştirilebilir. Sonuçlar olcum.json dosyasına her modelden sonra
yazılır; yarıda kesilirse yeniden çalıştırınca kaldığı modelden sürer. Bir modeli yeniden
ölçmek için olcum.json içindeki kaydını silin.
"""
import io, json, os, re, subprocess, sys, tempfile, time, urllib.request

KOK = os.path.dirname(os.path.abspath(__file__))
DEPO = os.path.dirname(os.path.dirname(KOK))


def sunucu_yolu():
    yol = os.environ.get('KATIP_LLAMA_SERVER')
    if yol:
        return yol
    if os.name == 'nt':
        return os.path.join(os.environ['APPDATA'], 'Katip', 'llama-server', 'llama-server.exe')
    return 'llama-server'


# Sistem istemi koddan okunur: ölçüm her zaman uygulamanın o günkü istemiyle yapılır.
_cfg = io.open(os.path.join(DEPO, 'src-tauri', 'src', 'config.rs'), encoding='utf-8').read()
SISTEM = re.search(
    r'DEFAULT_SYSTEM_PROMPT: &str =\s*"(.*?)";', _cfg.replace('\r\n', '\n'), re.S
).group(1)

# (ad, adres, bayt). Boyut indirmenin tamamlandığını anlamak için kullanılır.
HF = 'https://huggingface.co/'
MODELLER = [
    ('kumru-2b', HF + 'icecubetr/Kumru-2B-GGUF/resolve/main/kumru-2b-Q4_K_M.gguf', 1458558528),
    ('qwen25-3b', HF + 'Qwen/Qwen2.5-3B-Instruct-GGUF/resolve/main/qwen2.5-3b-instruct-q4_k_m.gguf', 2104932768),
    ('gemma4-e4b', HF + 'unsloth/gemma-4-E4B-it-GGUF/resolve/main/gemma-4-E4B-it-Q4_K_M.gguf', 4977171584),
    ('turkcell-7b', HF + 'QuantFactory/Turkcell-LLM-7b-v1-GGUF/resolve/main/Turkcell-LLM-7b-v1.Q4_K_M.gguf', 4461475520),
    ('openr1-qwen-7b', HF + 'mradermacher/OpenR1-Qwen-7B-Turkish-GGUF/resolve/main/OpenR1-Qwen-7B-Turkish.Q4_K_M.gguf', 4683074592),
    ('trendyol-8b-t1', HF + 'DevQuasar/Trendyol.Trendyol-LLM-8B-T1-GGUF/resolve/main/Trendyol.Trendyol-LLM-8B-T1.Q4_K_M.gguf', 5027783584),
    ('gemma4-12b', HF + 'google/gemma-4-12B-it-qat-q4_0-gguf/resolve/main/gemma-4-12b-it-qat-q4_0.gguf', 6975879296),
]
IS_PARCACIGI = os.environ.get('KATIP_OLCUM_IS_PARCACIGI', '6')
ORNEKLER = json.load(io.open(os.path.join(KOK, 'ornekler.json'), encoding='utf-8'))


def indir(url, yol, boyut):
    for _ in range(60):
        subprocess.call(['curl', '-sL', '-C', '-', '-A', 'curl/8', '-o', yol, url])
        if os.path.exists(yol) and os.path.getsize(yol) == boyut:
            return True
        time.sleep(3)
    return False


def sor(port, metin):
    # Uygulamanın düzeltme isteğiyle aynı: sistem istemi, <DÜZELT> sarmalı, sıcaklık 0,15.
    istek = {
        'messages': [
            {'role': 'system', 'content': SISTEM},
            {'role': 'user', 'content': '<DÜZELT>\n' + metin + '\n</DÜZELT>'},
        ],
        'temperature': 0.15,
        'top_p': 0.9,
        'max_tokens': 600,
    }
    t = time.time()
    r = json.load(
        urllib.request.urlopen(
            urllib.request.Request(
                f'http://127.0.0.1:{port}/v1/chat/completions',
                json.dumps(istek).encode(),
                {'Content-Type': 'application/json'},
            ),
            timeout=900,
        )
    )
    return (
        r['choices'][0]['message'].get('content') or '',
        time.time() - t,
        r['usage']['completion_tokens'],
        r.get('timings', {}).get('predicted_per_second', 0),
    )


def main():
    exe = sunucu_yolu()
    dizin = os.environ.get('KATIP_OLCUM_DIZINI') or tempfile.mkdtemp(prefix='katip-olcum-')
    os.makedirs(dizin, exist_ok=True)
    sonuc_yolu = os.path.join(KOK, 'olcum.json')
    sonuc = json.load(io.open(sonuc_yolu, encoding='utf-8')) if os.path.exists(sonuc_yolu) else {}
    port = 18700
    for ad, url, boyut in MODELLER:
        if ad in sonuc and len(sonuc[ad].get('yanitlar', [])) == len(ORNEKLER):
            continue
        port += 1
        yol = os.path.join(dizin, ad + '.gguf')
        print(ad, 'indiriliyor', flush=True)
        if not indir(url, yol, boyut):
            sonuc[ad] = {'hata': 'indirilemedi'}
            continue
        log = open(os.path.join(dizin, f'olc-{ad}.log'), 'w')
        # Katip sunucuyu aynı seçeneklerle başlatır (bkz. src-tauri/src/llm/manager.rs).
        p = subprocess.Popen(
            [exe, '-m', yol, '--host', '127.0.0.1', '--port', str(port), '-c', '4096',
             '-t', IS_PARCACIGI, '--reasoning-budget', '0'],
            stdout=log, stderr=log,
        )
        kayit = {'yanitlar': []}
        try:
            t0 = time.time()
            hazir = False
            while time.time() - t0 < 300 and p.poll() is None:
                try:
                    if urllib.request.urlopen(f'http://127.0.0.1:{port}/health', timeout=2).status == 200:
                        hazir = True
                        break
                except Exception:
                    pass
                time.sleep(1)
            if not hazir:
                kayit['hata'] = 'sunucu baslamadi'
            else:
                kayit['yukleme_sn'] = round(time.time() - t0, 1)
                for o in ORNEKLER:
                    try:
                        y, s, tok, hiz = sor(port, o['girdi'])
                        kayit['yanitlar'].append(
                            {'yanit': y, 'sn': round(s, 1), 'token': tok, 'hiz': round(hiz, 2)}
                        )
                    except Exception as e:
                        kayit['yanitlar'].append({'yanit': '', 'hata': str(e)})
                    print(ad, len(kayit['yanitlar']), flush=True)
        finally:
            p.terminate()
            try:
                p.wait(15)
            except Exception:
                p.kill()
            log.close()
            try:
                os.remove(yol)
            except Exception as e:
                print('silinemedi', e)
        sonuc[ad] = kayit
        json.dump(sonuc, io.open(sonuc_yolu, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    print('BITTI')


if __name__ == '__main__':
    sys.exit(main())
